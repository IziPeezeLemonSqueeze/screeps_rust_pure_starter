// Generic snapshot writer and intent runner. Knows nothing about specific actions:
// the data comes from SECTIONS (protocol.js), the actions from Rust (src/engine_not_touch/api).

import { SECTIONS, TAG } from "./protocol.js";

// true: also report intents that fail for game reasons (negative result code, target
// gone or not visible). Useful while writing the bot; set to false to quiet the console.
// Bugs (unknown method, a method that throws, protocol errors) are always reported.
export const LOG_FAILED_INTENTS = true;

// Names of the game's result codes, for messages.
const RESULT_NAMES = {
    [-1]: "ERR_NOT_OWNER",
    [-2]: "ERR_NO_PATH",
    [-3]: "ERR_NAME_EXISTS",
    [-4]: "ERR_BUSY",
    [-5]: "ERR_NOT_FOUND",
    [-6]: "ERR_NOT_ENOUGH_ENERGY / RESOURCES / EXTENSIONS",
    [-7]: "ERR_INVALID_TARGET",
    [-8]: "ERR_FULL",
    [-9]: "ERR_NOT_IN_RANGE",
    [-10]: "ERR_INVALID_ARGS",
    [-11]: "ERR_TIRED",
    [-12]: "ERR_NO_BODYPART",
    [-14]: "ERR_RCL_NOT_ENOUGH",
    [-15]: "ERR_GCL_NOT_ENOUGH",
    [-16]: "ERR_ACCESS_DENIED",
};

// A snapshot that cannot be built: a mistake in SECTIONS (protocol.js).
export class SnapshotError extends Error {}

// Intent data that JS cannot read: JS and Rust disagree on the format.
class ProtocolError extends Error {}

// Short readable text of any JS value, for messages.
export function show(v, depth = 0) {
    if (v === undefined || v === null) return String(v);
    if (typeof v === "string") return JSON.stringify(v);
    if (typeof v === "function") return "function";
    if (typeof v !== "object") return String(v);
    if (depth > 2) return "...";
    const items = (list) => (list.length > 10 ? [...list.slice(0, 10), "..."] : list).join(", ");
    if (Array.isArray(v)) return `[${items(v.map((x) => show(x, depth + 1)))}]`;
    if (Object.getPrototypeOf(v) === Object.prototype) {
        return `{${items(Object.entries(v).map(([k, x]) => `${k}: ${show(x, depth + 1)}`))}}`;
    }
    return String(v); // game objects print as "[creep Bob]", "[room W1N1 pos 5,6]"...
}

const clip = (text, max = 300) => (text.length > max ? `${text.slice(0, max)}...` : text);

// Collects every section into one Uint32Array plus one string table.
// Layout: [Game.time, CPU × 4] then, per section, [key, len, count, record × count].
// len (values per record) is counted on the first record: every record must write as many.
// A section with `enabled: false` is sent with no records, and its collect() does not run.
// `objects[i]` holds the objects of section i: intents refer to them by (section, index).
export function buildSnapshot() {
    const objects = SECTIONS.map((sec, si) => {
        if (typeof sec.enabled !== "boolean") {
            throw new SnapshotError(
                `SECTIONS[${si}] (key ${show(sec.key)}): enabled must be true or false, got ${show(sec.enabled)}`);
        }
        if (!sec.enabled) return [];
        let list;
        try {
            list = sec.collect();
        } catch (e) {
            throw new SnapshotError(`section "${sec.key}": collect() threw ${e && e.stack ? e.stack : e}`);
        }
        if (!Array.isArray(list)) {
            throw new SnapshotError(`section "${sec.key}": collect() must return an array, got ${show(list)}`);
        }
        return list;
    });

    // Values are pushed here, then copied into a Uint32Array at the end.
    const buf = [];

    // What is being written, for error messages.
    let header = "Game.time";
    let section = null;
    let record = 0;
    let obj = null;
    let start = 0;
    const fail = (problem) => {
        const place = section
            ? `section "${section.key}", record ${record} ${show(obj)}, value ${buf.length - start}`
            : header;
        throw new SnapshotError(`${place}: ${problem}`);
    };

    // Interned: the same string always gets the same index.
    const strings = [];
    const index = new Map();
    const s = (str) => {
        if (typeof str !== "string") fail(`s() expects a string, got ${show(str)}`);
        let at = index.get(str);
        if (at === undefined) {
            at = strings.length;
            strings.push(str);
            index.set(str, at);
        }
        return at;
    };
    const w = (n) => {
        if (n !== n >>> 0) {
            fail(`w() expects an integer from 0 to 4294967295, got ${show(n)} ` +
                `(write booleans as 1 or 0, other numbers through num())`);
        }
        buf.push(n);
    };

    w(Game.time);
    // CPU, read as `Cpu` in src/world/mod.rs. Infinity or a missing value becomes 4294967295.
    header = "Game.cpu";
    const whole = (n) => (Number.isFinite(n) ? Math.min(Math.max(Math.round(n), 0), 4294967295) : 4294967295);
    w(whole(Game.cpu.limit));
    w(whole(Game.cpu.tickLimit));
    w(whole(Game.cpu.bucket));
    w(whole(Game.cpu.getUsed() * 1000)); // microseconds
    SECTIONS.forEach((sec, si) => {
        const list = objects[si];
        section = null;
        header = `header of SECTIONS[${si}] (key ${show(sec.key)})`;
        w(s(sec.key));
        const lenAt = buf.length;
        w(0); // len, set after the first record
        w(list.length);
        section = sec;
        list.forEach((o, r) => {
            record = r;
            obj = o;
            start = buf.length;
            try {
                sec.write(o, w, s);
            } catch (e) {
                if (e instanceof SnapshotError) throw e;
                fail(`write() threw ${e && e.stack ? e.stack : e}`);
            }
            const wrote = buf.length - start;
            if (r === 0) {
                buf[lenAt] = wrote;
            } else if (wrote !== buf[lenAt]) {
                throw new SnapshotError(
                    `section "${sec.key}", record ${r} ${show(o)}: write() wrote ${wrote} values, ` +
                    `but ${buf[lenAt]} for record 0. Every record must write the same values: no w() inside an if`);
            }
        });
    });

    return { buf: Uint32Array.from(buf), strings, objects };
}

// Reads f64 values sent by Rust as two u32 words, low word first.
const f64 = new Float64Array(1);
const f64Words = new Uint32Array(f64.buffer);

// Runs every intent of Rust as `target[method](...args)`, in order.
// `out`: the intent values. `strings`: Rust's string table. `snap`: this tick's snapshot.
// Returns how many intents ran and the problems to report (strings).
export function applyIntents(out, strings, snap) {
    const problems = [];
    let count = 0;
    let k = 0;
    // The first argument of the current intent that could not be built.
    let badArg = null;

    const next = () => {
        if (k >= out.length) throw new ProtocolError("the intent list ends in the middle of an intent");
        return out[k++];
    };
    const str = () => {
        const at = next();
        if (at >= strings.length) {
            throw new ProtocolError(`string index ${at} is outside the string table (${strings.length} strings)`);
        }
        return strings[at];
    };

    // An object reference: { obj, desc, bug }. `bug` explains a reference that can never be valid.
    const readRef = (tag) => {
        switch (tag) {
            case TAG.SNAP: {
                const si = next();
                const at = next();
                const sec = SECTIONS[si];
                if (sec === undefined) {
                    throw new ProtocolError(`snapshot section ${si} does not exist (${SECTIONS.length} sections)`);
                }
                const list = snap.objects[si];
                if (at < list.length) return { obj: list[at], desc: `${sec.key}[${at}] ${show(list[at])}` };
                const off = sec.enabled ? "" : `: the section is off (enabled: false in js_src/protocol.js)`;
                return {
                    obj: undefined,
                    desc: `${sec.key}[${at}]`,
                    bug: `${sec.key}[${at}] is past the end of the snapshot (${list.length} ${sec.key})${off}`,
                };
            }
            case TAG.ID: {
                const id = str();
                return { obj: Game.getObjectById(id), desc: `Game.getObjectById(${show(id)})` };
            }
            case TAG.PATH: {
                const n = next();
                let obj = globalThis;
                let desc = "";
                for (let j = 0; j < n; j++) {
                    const key = str();
                    if (j === 0) desc = key;
                    else desc += /^[A-Za-z_$][\w$]*$/.test(key) ? `.${key}` : `[${show(key)}]`;
                    obj = obj == null ? undefined : obj[key];
                }
                return { obj, desc };
            }
            default:
                throw new ProtocolError(`expected an object reference (tag SNAP, ID or PATH), got tag ${tag}`);
        }
    };

    const readArg = () => {
        const tag = next();
        switch (tag) {
            case TAG.UNDEFINED: return undefined;
            case TAG.NULL: return null;
            case TAG.NUM:
                f64Words[0] = next();
                f64Words[1] = next();
                return f64[0];
            case TAG.BOOL: return next() !== 0;
            case TAG.STR: return str();
            case TAG.SNAP:
            case TAG.ID:
            case TAG.PATH: {
                const ref = readRef(tag);
                if (ref.bug) badArg ??= ref.bug;
                return ref.obj;
            }
            case TAG.POS: {
                const x = next();
                const y = next();
                const room = str();
                try {
                    return new RoomPosition(x, y, room);
                } catch (e) {
                    badArg ??= `new RoomPosition(${x}, ${y}, ${show(room)}) threw ${e}`;
                    return undefined;
                }
            }
            case TAG.LIST: {
                const n = next();
                const list = [];
                for (let j = 0; j < n; j++) list.push(readArg());
                return list;
            }
            case TAG.MAP: {
                const n = next();
                const map = {};
                for (let j = 0; j < n; j++) {
                    const key = str();
                    map[key] = readArg();
                }
                return map;
            }
            default:
                throw new ProtocolError(`unknown argument tag ${tag}`);
        }
    };

    try {
        while (k < out.length) {
            badArg = null;
            const target = readRef(next());
            const method = str();
            const argc = next();
            const args = [];
            for (let j = 0; j < argc; j++) args.push(readArg());
            count++;
            const problem = run(target, method, args, badArg);
            if (problem) problems.push(problem);
        }
    } catch (e) {
        if (!(e instanceof ProtocolError)) throw e;
        problems.push(
            `protocol error at value ${k} of ${out.length}: ${e.message}. The rest of this tick's intents are skipped. ` +
            `TAG in js_src/protocol.js must match \`tag\` in src/engine_not_touch/intent.rs`);
    }
    return { count, problems };
}

// Runs one intent. Returns the problem to report, or null.
function run(target, method, args, badArg) {
    const call = () => clip(`${target.desc}.${method}(${args.map((a) => show(a)).join(", ")})`);

    if (target.bug) return `${target.desc}.${method}(): not run, ${target.bug}`;
    if (badArg) return `${call()}: not run, ${badArg}`;
    if (target.obj == null) {
        return LOG_FAILED_INTENTS ? `${target.desc}.${method}(): not run, the target does not exist (gone, or not visible)` : null;
    }

    // "spawning.cancel" calls target.spawning.cancel()
    const keys = method.split(".");
    const name = keys.pop();
    let self = target.obj;
    for (const key of keys) {
        self = self[key];
        if (self == null) {
            return LOG_FAILED_INTENTS ? `${target.desc}.${method}(): not run, ${key} is ${self}` : null;
        }
    }
    if (typeof self[name] !== "function") {
        const owner = [target.desc, ...keys].join(".");
        return `${target.desc}.${method}(): not run, ${owner} has no method "${name}"`;
    }

    let result;
    try {
        result = self[name](...args);
    } catch (e) {
        return `${call()} threw ${e}`;
    }
    if (LOG_FAILED_INTENTS && typeof result === "number" && result < 0) {
        return `${call()} returned ${RESULT_NAMES[result] || result}`;
    }
    return null;
}
