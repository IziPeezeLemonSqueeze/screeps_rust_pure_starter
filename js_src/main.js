"use strict";
import 'fastestsmallesttextencoderdecoder-encodeinto/EncoderDecoderTogether.min.js';

import * as bot from '../pkg/screeps_rust_pure_starter.js';
import { applyIntents, buildSnapshot, SnapshotError } from './bridge.js';
import * as persistence from './persistence.js';

// MUST match the crate name in Cargo.toml and package.json, with '-' replaced by '_'
const MODULE_NAME = "screeps_rust_pure_starter";
// Loading the WASM module costs a lot of CPU: wait for this much bucket first.
const BUCKET_BOOT_THRESHOLD = 1500;
// Error emails (Game.notify) are grouped: at most one email every this many minutes.
const NOTIFY_INTERVAL = 60;
// Intent problems listed per tick; the others are only counted.
const MAX_PROBLEMS_SHOWN = 10;

// Errors go to the console and to your email. The Rust panic hook (src/engine_not_touch/wasm.rs)
// and wasm-bindgen print through console.error, which points here.
function reportError(...args) {
    const text = args.map((a) => (a instanceof Error ? a.stack : String(a))).join(" ");
    console.log(`ERROR: ${text}`);
    Game.notify(text, NOTIFY_INTERVAL);
}

// true while a call into Rust runs. If it is still true at the start of a tick, the call
// never returned: Rust panicked (the message is printed above) or the tick ran out of CPU
// inside Rust. The WASM instance can be broken after that, so the VM is restarted.
let wasmBusy = false;

function callWasm(fn) {
    wasmBusy = true;
    const result = fn();
    wasmBusy = false;
    return result;
}

// One tick: snapshot -> Rust -> intents. Rust never calls back into JS.
function runTick() {
    if (!persistence.boot(bot, callWasm)) return;
    persistence.sendToRust(bot, callWasm); // segments and Memory that changed

    const snap = buildSnapshot();
    const out = callWasm(() => bot.tick(snap.buf, snap.strings.join("\0")));
    const outStrings = callWasm(() => bot.tickStrings()).split("\0");
    const log = callWasm(() => bot.takeLog()); // lines written with log! in Rust
    if (log) console.log(log);

    persistence.writeFromRust(bot, callWasm); // before the intents: see persistence.js
    const { count, problems } = applyIntents(out, outStrings, snap);
    if (problems.length > 0) {
        const shown = problems.slice(0, MAX_PROBLEMS_SHOWN);
        const more = problems.length - shown.length;
        console.log(
            `[intents] ${problems.length} problem(s) in ${count} intent(s):\n  ${shown.join("\n  ")}` +
            (more > 0 ? `\n  ...and ${more} more` : ""));
    }

    persistence.maybeSave(bot, callWasm);

    // moveTo caches paths in Memory.creeps: drop the entries of dead creeps.
    if (Game.time % 100 === 0) {
        for (const name in Memory.creeps) if (!Game.creeps[name]) delete Memory.creeps[name];
    }
}

function loadedLoop() {
    // the console object is new every tick
    console.error = reportError;
    if (wasmBusy) {
        console.log("The last call into Rust did not finish (Rust panic or CPU timeout, see above). " +
            "Restarting the VM: the bot runs again next tick, with the state last saved in the memory segment.");
        // a fresh VM is the only safe way on, see https://github.com/rustwasm/wasm-bindgen/issues/3130
        Game.cpu.halt();
        return;
    }
    try {
        runTick();
    } catch (e) {
        if (wasmBusy) {
            // the panic hook already printed the panic message: this is just how it ends in JS
            console.log(`Rust stopped (${e}). The VM restarts next tick.`);
        } else if (e instanceof SnapshotError) {
            reportError(`snapshot not built, tick skipped. Check SECTIONS in js_src/protocol.js. ${e.message}`);
        } else {
            reportError("JS error, tick skipped:", e);
        }
    }
}

// each step of the WASM load is cached, so a load cut short by the CPU limit resumes next tick
let wasmBytes, wasmModule, wasmInstance;

module.exports.loop = function () {
    console.error = reportError;

    if (Game.cpu.bucket < BUCKET_BOOT_THRESHOLD) {
        console.log(`startup deferred: bucket ${Game.cpu.bucket} of ${BUCKET_BOOT_THRESHOLD} needed`);
        return;
    }

    if (!wasmBytes) wasmBytes = require(MODULE_NAME);
    if (!wasmModule) wasmModule = new WebAssembly.Module(wasmBytes);
    // also runs `start` in src/engine_not_touch/wasm.rs, which installs the panic hook
    if (!wasmInstance) wasmInstance = bot.initSync({ module: wasmModule });

    // free the bytes, they are not needed anymore
    wasmBytes = null;
    delete require.cache[MODULE_NAME];
    // from next tick on, run the bot
    module.exports.loop = loadedLoop;
    console.log(`WASM loaded, CPU used: ${Game.cpu.getUsed()}`);
};
