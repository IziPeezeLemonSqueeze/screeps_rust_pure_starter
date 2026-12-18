// Keeps BotState (src/bot/state.rs) across global resets, as JSON in one memory segment.
// If your own code calls RawMemory.setActiveSegments, include STATE_SEGMENT in the list.

const STATE_SEGMENT = 0;
const SAVE_EVERY = 10; // ticks: after a VM restart the bot loses at most this many ticks of state
const SEGMENT_LIMIT = 100 * 1024; // the game refuses longer segments

let booted = false;

// After a global reset the WASM heap is empty: restore the state from the segment.
// Returns false while the segment is not readable yet (one tick after a reset, at most).
export function boot(bot, callWasm) {
    if (booted) return true;
    RawMemory.setActiveSegments([STATE_SEGMENT]);
    const blob = RawMemory.segments[STATE_SEGMENT];
    if (blob === undefined) return false; // requested now, readable next tick
    const error = callWasm(() => bot.init(blob));
    if (error) {
        console.log(
            `BotState: segment ${STATE_SEGMENT} could not be loaded, the bot starts with an empty state ` +
            `(saved over the old one in ${SAVE_EVERY} ticks at most). Reason: ${error}`);
    }
    booted = true;
    return true;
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
    RawMemory.segments[STATE_SEGMENT] = json;
}
