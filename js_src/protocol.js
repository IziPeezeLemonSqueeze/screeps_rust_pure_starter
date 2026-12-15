// What JS reads from the game: the only JS file to edit when Rust needs new data.
// SECTIONS MUST list the same sections, in the same order, as `Section` in src/world.rs,
// and each `write` MUST write the fields that `Decode` in src/protocol.rs reads.
// Rust checks keys, order and record length every tick and explains any mismatch.

// Argument tags of Rust intents. MUST match `tag` in src/intent.rs.
// Fixed: a new action needs no new tag and no JS change.
export const TAG = { UNDEFINED: 0, NUM: 1, BOOL: 2, STR: 3, SNAP: 4, ID: 5, PATH: 6, POS: 7, LIST: 8, MAP: 9 };

// Objects found in every visible room.
function inRooms(find) {
    const out = [];
    for (const room of Object.values(Game.rooms)) out.push(...find(room));
    return out;
}

function myStructures(type) {
    return inRooms((r) => r.find(FIND_MY_STRUCTURES, { filter: { structureType: type } }));
}

// Writes x, y, room: 3 values. Matches `Reader::pos` in src/protocol.rs.
function pos(p, w, s) {
    w(p.x);
    w(p.y);
    w(s(p.roomName));
}

// key:     section name, the same as `Section::key` in src/world.rs.
// len:     values written per record (pos counts 3).
// collect: the objects of this tick. Rust refers to them by index: `Section::Creeps.at(i)`.
// write:   one record. w(n) writes an integer from 0 to 4294967295 (booleans as 1/0);
//          s(str) returns the index of a string in the string table, to pass to w.
export const SECTIONS = [
    {
        key: "creeps",
        len: 7,
        collect: () => Object.values(Game.creeps),
        write: (c, w, s) => {
            w(s(c.name));
            pos(c.pos, w, s);
            w(c.store.getUsedCapacity(RESOURCE_ENERGY));
            w(c.store.getFreeCapacity(RESOURCE_ENERGY));
            w(c.spawning ? 1 : 0);
        },
    },
    {
        key: "spawns",
        len: 7,
        collect: () => Object.values(Game.spawns),
        write: (sp, w, s) => {
            w(s(sp.name));
            pos(sp.pos, w, s);
            w(sp.room.energyAvailable);
            w(sp.room.energyCapacityAvailable);
            w(sp.spawning ? 1 : 0);
        },
    },
    {
        key: "sources",
        len: 4,
        collect: () => inRooms((r) => r.find(FIND_SOURCES)),
        write: (src, w, s) => {
            w(s(src.id));
            pos(src.pos, w, s);
        },
    },
    {
        key: "controllers",
        len: 4,
        collect: () => inRooms((r) => (r.controller && r.controller.my ? [r.controller] : [])),
        write: (c, w, s) => {
            w(s(c.id));
            pos(c.pos, w, s);
        },
    },
    {
        key: "towers",
        len: 5,
        collect: () => myStructures(STRUCTURE_TOWER),
        write: (t, w, s) => {
            w(s(t.id));
            pos(t.pos, w, s);
            w(t.store.getUsedCapacity(RESOURCE_ENERGY));
        },
    },
    {
        key: "hostiles",
        len: 5,
        collect: () => inRooms((r) => r.find(FIND_HOSTILE_CREEPS)),
        write: (h, w, s) => {
            w(s(h.id));
            pos(h.pos, w, s);
            w(h.hits);
        },
    },
];
