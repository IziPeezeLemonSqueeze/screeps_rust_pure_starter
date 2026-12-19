// Moves the game's memory between the game and Rust. Rust decides, this file only carries:
// - BotState (src/bot/state.rs): as JSON in segment STATE_SEGMENT, saved every SAVE_EVERY ticks;
// - the segments of load_segments, which systems use as ctx.segments;
// - Memory, which systems use as ctx.memory (read only with LOAD_MEMORY).
// STATE_SEGMENT, load_segments and LOAD_MEMORY are in src/bot/mod.rs.
// Do not call RawMemory.setActiveSegments in other code: this file calls it every tick.

const SAVE_EVERY = 10; // ticks: after a VM restart the bot loses at most this many ticks of state
// Characters. A longer segment would make the game throw away the whole tick.
const SEGMENT_LIMIT = 100 * 1024;

// Read from Rust at boot.
let stateSegment;
let loadMemory;
let booted = false;

// What Rust already has, so only changes are sent. Rust keeps it in the WASM heap: after a
// global reset both are empty and everything is sent again.
const sentSegments = new Map(); // id -> text
let sentForeign = null; // { username, id, data }
let sentMemory;

// After a global reset the WASM heap is empty: restore the state from its segment.
// Returns false while the segment is not readable yet (one tick after a reset, at most).
export function boot(bot, callWasm) {
    if (booted) return true;
    stateSegment = callWasm(() => bot.stateSegment());
    loadMemory = callWasm(() => bot.loadMemory());
    RawMemory.setActiveSegments([stateSegment]);
    const blob = RawMemory.segments[stateSegment];
    if (blob === undefined) return false; // requested now, readable next tick
    const error = callWasm(() => bot.init(blob));
    if (error) {
        console.log(
            `BotState: segment ${stateSegment} could not be loaded, the bot starts with an empty state ` +
            `(saved over the old one in ${SAVE_EVERY} ticks at most). Reason: ${error}`);
    }
    booted = true;
    return true;
}

// Before bot.tick(): the segments, the foreign segment and Memory, when they changed.
export function sendToRust(bot, callWasm) {
    const loaded = [];
    for (const key in RawMemory.segments) {
        const id = Number(key);
        const text = RawMemory.segments[key];
        if (id === stateSegment || typeof text !== "string") continue;
        loaded.push(id);
        if (sentSegments.get(id) !== text) {
            callWasm(() => bot.segmentIn(id, text));
            sentSegments.set(id, text);
        }
    }
    for (const id of sentSegments.keys()) if (!loaded.includes(id)) sentSegments.delete(id);
    callWasm(() => bot.segmentsLoaded(Uint8Array.from(loaded)));

    const f = RawMemory.foreignSegment;
    const foreign = f
        ? { username: String(f.username), id: Number(f.id), data: String(f.data ?? "") }
        : null;
    const old = sentForeign;
    const same = foreign && old
        ? foreign.username === old.username && foreign.id === old.id && foreign.data === old.data
        : foreign === old;
    if (!same) {
        if (foreign) callWasm(() => bot.foreignIn(foreign.username, foreign.id, foreign.data));
        else callWasm(() => bot.foreignIn(undefined, 0, ""));
        sentForeign = foreign;
    }

    if (loadMemory) {
        const text = RawMemory.get(); // the text: this does not parse Memory
        if (text !== sentMemory) {
            callWasm(() => bot.memoryIn(text));
            sentMemory = text;
        }
    }
}

// After bot.tick(), before the intents: what the systems saved, then the segments for next tick.
// Memory goes first: RawMemory.set loses what was already written in Memory during this tick,
// so it must run before anything touches Memory (moveTo does, in the intents).
export function writeFromRust(bot, callWasm) {
    const memory = callWasm(() => bot.takeMemory());
    if (memory !== undefined) {
        try {
            RawMemory.set(memory);
        } catch (e) {
            console.log(`Memory NOT saved: ${e}`);
        }
    }

    const saves = callWasm(() => bot.takeSegments());
    if (saves) {
        const parts = saves.split("\0"); // id, json, id, json...
        for (let i = 0; i < parts.length; i += 2) {
            const id = Number(parts[i]);
            const text = parts[i + 1];
            // the game counts the segments in RawMemory.segments: writing one that is not loaded
            // could pass 10 and make it throw away the whole tick
            if (id === stateSegment || !(id in RawMemory.segments)) {
                console.log(`segment ${id} NOT saved: it is not loaded this tick`);
            } else if (text.length > SEGMENT_LIMIT) {
                console.log(
                    `segment ${id} NOT saved: ${text.length} characters, a segment holds ${SEGMENT_LIMIT}`);
            } else {
                RawMemory.segments[id] = text;
            }
        }
    }

    RawMemory.setActiveSegments(Array.from(callWasm(() => bot.segmentsToLoad())));
}

export function maybeSave(bot, callWasm) {
    if (Game.time % SAVE_EVERY !== 0) return;
    const json = callWasm(() => bot.save());
    if (json.length > SEGMENT_LIMIT) {
        console.log(
            `BotState NOT saved: ${json.length} characters, a memory segment holds ${SEGMENT_LIMIT}. ` +
            `Keep less data in BotState (src/bot/state.rs).`);
        return;
    }
    RawMemory.segments[stateSegment] = json;
}
