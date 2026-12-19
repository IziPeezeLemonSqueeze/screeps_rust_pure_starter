// What JS reads from the game: the only JS file to edit when Rust needs new data.
// SECTIONS MUST list the same sections, in the same order, as `Section` in src/world/mod.rs,
// and each `write` MUST write the fields that `Decode` in src/world/objects.rs reads.
// Rust checks keys, order and record length every tick and explains any mismatch.
//
// Every section and field of the game is already here, most of them switched off:
// - `enabled: false`: the section is sent empty and its collect() does not run.
//   Set it to true to fill its vector in `World`.
// - a field in a comment, such as `// w(num(c.fatigue)); // fatigue`, is not sent.
//   To send it, uncomment it here and in src/world/objects.rs (the struct and its
//   `Decode`, right below): the comment at the end is the field name in Rust.
// Each field sent costs CPU every tick: turn on only what your bot uses.
// docs/examples/eng/05-turn-on-game-data.md shows how, step by step.

// Argument tags of Rust intents. MUST match `tag` in src/engine_not_touch/intent.rs.
// Fixed: a new action needs no new tag and no JS change.
export const TAG = { UNDEFINED: 0, NUM: 1, BOOL: 2, STR: 3, SNAP: 4, ID: 5, PATH: 6, POS: 7, LIST: 8, MAP: 9, NULL: 10 };

// ---- Helpers for collect()

// Objects found in every visible room.
function inRooms(find) {
    const out = [];
    for (const room of Object.values(Game.rooms)) out.push(...find(room));
    return out;
}

// Your structures of this type, in every visible room.
function myStructures(type) {
    return inRooms((r) => r.find(FIND_MY_STRUCTURES, { filter: { structureType: type } }));
}

// Every structure of this type in the visible rooms, whoever owns it.
function structures(type) {
    return inRooms((r) => r.find(FIND_STRUCTURES, { filter: { structureType: type } }));
}

// ---- Helpers for write()

// The largest number w() accepts.
const MAX = 4294967295;

// A number as w() wants it: whole, from 0 to MAX. Gives `missing` when the game
// gives nothing (undefined or null).
function num(n, missing = 0) {
    if (n === undefined || n === null || Number.isNaN(Number(n))) return missing;
    return Math.min(Math.max(Math.round(Number(n)), 0), MAX);
}

// A string as s() wants it: "" when the game gives nothing.
function str(x) {
    return x === undefined || x === null ? "" : String(x);
}

// Writes x, y, room: 3 values. Matches `Reader::pos` in src/engine_not_touch/protocol.rs.
function pos(p, w, s) {
    w(p.x);
    w(p.y);
    w(s(p.roomName));
}

// Writes a number too big for w() (up to 2^53, such as credits) as 2 values: the high
// and the low 32 bits. Missing or not a number: 0. Matches `Reader::u64`.
function big(n, w) {
    const v = Number.isFinite(Number(n)) ? Math.max(Math.round(Number(n)), 0) : 0;
    w(Math.floor(v / 4294967296));
    w(v % 4294967296);
}

// The position of a power creep that is not spawned: room "".
const NOWHERE = { x: 0, y: 0, roomName: "" };

// Lists travel as one string, such as "energy:300,H:500".
// Rust reads them with `Store`, `Body`, `Effects`, `Powers`, `Directions` and `ShardLimits`
// (src/world/lists.rs).

// Every resource with its amount: "energy:300,H:500". The game lists only resources above 0.
function storeText(store) {
    return store ? Object.keys(store).map((r) => `${r}:${store[r]}`).join(",") : "";
}

// Every body part: type, hits and boost if any. "tough:100:XGHO2,move:100".
function bodyText(body) {
    return body.map((p) => (p.boost ? `${p.type}:${p.hits}:${p.boost}` : `${p.type}:${p.hits}`)).join(",");
}

// Every effect: effect, level (0 if none), ticks left. "6:3:20".
function effectsText(effects) {
    return effects ? effects.map((e) => `${e.effect}:${e.level || 0}:${e.ticksRemaining}`).join(",") : "";
}

// Every power of a power creep: power, level, cooldown. "1:2:0".
function powersText(powers) {
    if (!powers) return "";
    return Object.keys(powers).map((p) => `${p}:${powers[p].level}:${powers[p].cooldown || 0}`).join(",");
}

// Directions, 1 (top) to 8 (top left): "1,3".
function directionsText(directions) {
    return directions ? directions.join(",") : "";
}

// The CPU limit of every shard: "shard0:20,shard3:10".
function shardLimitsText(limits) {
    return limits ? Object.keys(limits).map((s) => `${s}:${limits[s]}`).join(",") : "";
}

// ---- Records written by two sections

// write() of "controllers" and "other_controllers": `Controller`.
function writeController(ctrl, w, s) {
    w(s(ctrl.id));
    pos(ctrl.pos, w, s);
    // w(num(ctrl.level)); // level
    // w(num(ctrl.progress)); // progress
    // w(num(ctrl.progressTotal)); // progress_total
    // w(num(ctrl.ticksToDowngrade)); // ticks_to_downgrade
    // w(num(ctrl.upgradeBlocked)); // upgrade_blocked
    // w(num(ctrl.safeMode)); // safe_mode
    // w(num(ctrl.safeModeAvailable)); // safe_mode_available
    // w(num(ctrl.safeModeCooldown)); // safe_mode_cooldown
    // w(ctrl.isPowerEnabled ? 1 : 0); // is_power_enabled
    // w(s(ctrl.reservation ? ctrl.reservation.username : "")); // reservation_username
    // w(num(ctrl.reservation && ctrl.reservation.ticksToEnd)); // reservation_ticks_to_end
    // w(s(ctrl.sign ? ctrl.sign.username : "")); // sign_username
    // w(s(ctrl.sign ? ctrl.sign.text : "")); // sign_text
    // w(num(ctrl.sign && ctrl.sign.time)); // sign_time
    // w(num(ctrl.sign && Number(ctrl.sign.datetime) / 1000)); // sign_datetime
    // w(ctrl.my ? 1 : 0); // my
    // w(s(ctrl.owner ? ctrl.owner.username : "")); // owner
    // w(s(effectsText(ctrl.effects))); // effects
}

// write() of "construction_sites" and "hostile_construction_sites": `ConstructionSite`.
function writeConstructionSite(cs, w, s) {
    w(s(cs.id));
    pos(cs.pos, w, s);
    // w(s(cs.structureType)); // structure_type
    // w(num(cs.progress)); // progress
    // w(num(cs.progressTotal)); // progress_total
    // w(cs.my ? 1 : 0); // my
    // w(s(cs.owner ? cs.owner.username : "")); // owner
    // w(s(effectsText(cs.effects))); // effects
}

// write() of "power_creeps" and "hostile_power_creeps": `PowerCreep`.
function writePowerCreep(pc, w, s) {
    w(s(pc.name));
    pos(pc.pos || NOWHERE, w, s);
    // w(s(pc.id)); // id
    // w(s(pc.className)); // class_name
    // w(num(pc.level)); // level
    // w(num(pc.hits)); // hits
    // w(num(pc.hitsMax)); // hits_max
    // w(s(storeText(pc.store))); // store
    // w(num(pc.store && pc.store.getCapacity())); // store_capacity
    // w(s(powersText(pc.powers))); // powers
    // w(s(str(pc.saying))); // saying
    // w(s(str(pc.shard))); // shard
    // w(num(pc.ticksToLive)); // ticks_to_live
    // w(num(pc.deleteTime && pc.deleteTime / 1000)); // delete_time
    // w(num(pc.spawnCooldownTime && pc.spawnCooldownTime / 1000)); // spawn_cooldown_time
    // w(pc.my ? 1 : 0); // my
    // w(s(pc.owner ? pc.owner.username : "")); // owner
    // w(s(effectsText(pc.effects))); // effects
}

// write() of "incoming_transactions" and "outgoing_transactions": `Transaction`.
function writeTransaction(tx, w, s) {
    w(s(tx.transactionId));
    // w(num(tx.time)); // time
    // w(s(tx.sender ? tx.sender.username : "")); // sender
    // w(s(tx.recipient ? tx.recipient.username : "")); // recipient
    // w(s(tx.resourceType)); // resource_type
    // w(num(tx.amount)); // amount
    // w(s(str(tx.from))); // from
    // w(s(str(tx.to))); // to
    // w(s(str(tx.description))); // description
    // w(s(tx.order ? tx.order.id : "")); // order_id
    // w(s(tx.order ? tx.order.type : "")); // order_type
    // big(tx.order && tx.order.price * 1000, w); // order_price_milli
}

// key:     section name, the same as `Section::key` in src/world/mod.rs.
// enabled: false sends the section empty, without running collect() (no CPU).
// collect: the objects of this tick. Rust refers to them by index: `Section::Creeps.at(i)`.
// write:   one record. w(n) writes a whole number from 0 to 4294967295 (booleans as 1/0);
//          s(str) returns the index of a string in the string table, to pass to w.
//          big(n, w) writes a number above 4294967295 as 2 values.
//          Every record must write the same number of values: no w() inside an if.
export const SECTIONS = [
    {
        key: "creeps",
        enabled: true,
        collect: () => Object.values(Game.creeps),
        write: (c, w, s) => {
            w(s(c.name));
            pos(c.pos, w, s);
            w(c.store.getUsedCapacity(RESOURCE_ENERGY));
            w(c.store.getFreeCapacity(RESOURCE_ENERGY));
            w(c.spawning ? 1 : 0);
            // w(s(c.id)); // id
            // w(s(bodyText(c.body))); // body
            // w(num(c.fatigue)); // fatigue
            // w(num(c.hits)); // hits
            // w(num(c.hitsMax)); // hits_max
            // w(s(str(c.saying))); // saying
            // w(s(storeText(c.store))); // store
            // w(num(c.store.getCapacity())); // store_capacity
            // w(num(c.ticksToLive)); // ticks_to_live
            // w(s(effectsText(c.effects))); // effects
        },
    },
    {
        key: "spawns",
        enabled: true,
        collect: () => Object.values(Game.spawns),
        write: (sp, w, s) => {
            w(s(sp.name));
            pos(sp.pos, w, s);
            w(sp.room.energyAvailable);
            w(sp.room.energyCapacityAvailable);
            w(sp.spawning ? 1 : 0);
            // w(s(sp.id)); // id
            // w(num(sp.store.getUsedCapacity(RESOURCE_ENERGY))); // store_energy
            // w(num(sp.store.getCapacity(RESOURCE_ENERGY))); // store_energy_capacity
            // w(s(sp.spawning ? sp.spawning.name : "")); // spawning_name
            // w(num(sp.spawning && sp.spawning.needTime)); // spawning_need_time
            // w(num(sp.spawning && sp.spawning.remainingTime)); // spawning_remaining_time
            // w(s(directionsText(sp.spawning && sp.spawning.directions))); // spawning_directions
            // w(num(sp.hits)); // hits
            // w(num(sp.hitsMax)); // hits_max
            // w(s(effectsText(sp.effects))); // effects
            // w(sp.isActive() ? 1 : 0); // is_active
        },
    },
    {
        key: "sources",
        enabled: true,
        collect: () => inRooms((r) => r.find(FIND_SOURCES)),
        write: (src, w, s) => {
            w(s(src.id));
            pos(src.pos, w, s);
            // w(num(src.energy)); // energy
            // w(num(src.energyCapacity)); // energy_capacity
            // w(num(src.ticksToRegeneration)); // ticks_to_regeneration
            // w(s(effectsText(src.effects))); // effects
        },
    },
    {
        key: "controllers",
        enabled: true,
        collect: () => inRooms((r) => (r.controller && r.controller.my ? [r.controller] : [])),
        write: writeController,
    },
    {
        key: "towers",
        enabled: true,
        collect: () => myStructures(STRUCTURE_TOWER),
        write: (t, w, s) => {
            w(s(t.id));
            pos(t.pos, w, s);
            w(t.store.getUsedCapacity(RESOURCE_ENERGY));
            // w(num(t.store.getCapacity(RESOURCE_ENERGY))); // energy_capacity
            // w(num(t.hits)); // hits
            // w(num(t.hitsMax)); // hits_max
            // w(s(effectsText(t.effects))); // effects
            // w(t.isActive() ? 1 : 0); // is_active
        },
    },
    {
        key: "hostiles",
        enabled: true,
        collect: () => inRooms((r) => r.find(FIND_HOSTILE_CREEPS)),
        write: (h, w, s) => {
            w(s(h.id));
            pos(h.pos, w, s);
            w(h.hits);
            // w(s(h.name)); // name
            // w(s(h.owner ? h.owner.username : "")); // owner
            // w(s(bodyText(h.body))); // body
            // w(num(h.fatigue)); // fatigue
            // w(num(h.hitsMax)); // hits_max
            // w(h.spawning ? 1 : 0); // spawning
            // w(s(str(h.saying))); // saying
            // w(s(storeText(h.store))); // store
            // w(num(h.store.getCapacity())); // store_capacity
            // w(num(h.ticksToLive)); // ticks_to_live
            // w(s(effectsText(h.effects))); // effects
        },
    },
    {
        key: "extensions",
        enabled: false,
        collect: () => myStructures(STRUCTURE_EXTENSION),
        write: (e, w, s) => {
            w(s(e.id));
            pos(e.pos, w, s);
            // w(num(e.store.getUsedCapacity(RESOURCE_ENERGY))); // energy
            // w(num(e.store.getCapacity(RESOURCE_ENERGY))); // energy_capacity
            // w(num(e.hits)); // hits
            // w(num(e.hitsMax)); // hits_max
            // w(s(effectsText(e.effects))); // effects
            // w(e.isActive() ? 1 : 0); // is_active
        },
    },
    {
        key: "storages",
        enabled: false,
        collect: () => myStructures(STRUCTURE_STORAGE),
        write: (st, w, s) => {
            w(s(st.id));
            pos(st.pos, w, s);
            // w(s(storeText(st.store))); // store
            // w(num(st.store.getCapacity())); // store_capacity
            // w(num(st.hits)); // hits
            // w(num(st.hitsMax)); // hits_max
            // w(s(effectsText(st.effects))); // effects
            // w(st.isActive() ? 1 : 0); // is_active
        },
    },
    {
        key: "links",
        enabled: false,
        collect: () => myStructures(STRUCTURE_LINK),
        write: (l, w, s) => {
            w(s(l.id));
            pos(l.pos, w, s);
            // w(num(l.store.getUsedCapacity(RESOURCE_ENERGY))); // energy
            // w(num(l.store.getCapacity(RESOURCE_ENERGY))); // energy_capacity
            // w(num(l.cooldown)); // cooldown
            // w(num(l.hits)); // hits
            // w(num(l.hitsMax)); // hits_max
            // w(s(effectsText(l.effects))); // effects
            // w(l.isActive() ? 1 : 0); // is_active
        },
    },
    {
        key: "labs",
        enabled: false,
        collect: () => myStructures(STRUCTURE_LAB),
        write: (lab, w, s) => {
            w(s(lab.id));
            pos(lab.pos, w, s);
            // w(num(lab.store.getUsedCapacity(RESOURCE_ENERGY))); // energy
            // w(num(lab.store.getCapacity(RESOURCE_ENERGY))); // energy_capacity
            // w(s(str(lab.mineralType))); // mineral_type
            // w(num(lab.mineralType && lab.store.getUsedCapacity(lab.mineralType))); // mineral_amount
            // w(num(LAB_MINERAL_CAPACITY)); // mineral_capacity
            // w(num(lab.cooldown)); // cooldown
            // w(num(lab.hits)); // hits
            // w(num(lab.hitsMax)); // hits_max
            // w(s(effectsText(lab.effects))); // effects
            // w(lab.isActive() ? 1 : 0); // is_active
        },
    },
    {
        key: "terminals",
        enabled: false,
        collect: () => myStructures(STRUCTURE_TERMINAL),
        write: (term, w, s) => {
            w(s(term.id));
            pos(term.pos, w, s);
            // w(s(storeText(term.store))); // store
            // w(num(term.store.getCapacity())); // store_capacity
            // w(num(term.cooldown)); // cooldown
            // w(num(term.hits)); // hits
            // w(num(term.hitsMax)); // hits_max
            // w(s(effectsText(term.effects))); // effects
            // w(term.isActive() ? 1 : 0); // is_active
        },
    },
    {
        key: "factories",
        enabled: false,
        collect: () => myStructures(STRUCTURE_FACTORY),
        write: (f, w, s) => {
            w(s(f.id));
            pos(f.pos, w, s);
            // w(s(storeText(f.store))); // store
            // w(num(f.store.getCapacity())); // store_capacity
            // w(num(f.cooldown)); // cooldown
            // w(num(f.level)); // level
            // w(num(f.hits)); // hits
            // w(num(f.hitsMax)); // hits_max
            // w(s(effectsText(f.effects))); // effects
            // w(f.isActive() ? 1 : 0); // is_active
        },
    },
    {
        key: "extractors",
        enabled: false,
        collect: () => myStructures(STRUCTURE_EXTRACTOR),
        write: (x, w, s) => {
            w(s(x.id));
            pos(x.pos, w, s);
            // w(num(x.cooldown)); // cooldown
            // w(num(x.hits)); // hits
            // w(num(x.hitsMax)); // hits_max
            // w(s(effectsText(x.effects))); // effects
            // w(x.isActive() ? 1 : 0); // is_active
        },
    },
    {
        key: "observers",
        enabled: false,
        collect: () => myStructures(STRUCTURE_OBSERVER),
        write: (o, w, s) => {
            w(s(o.id));
            pos(o.pos, w, s);
            // w(num(o.hits)); // hits
            // w(num(o.hitsMax)); // hits_max
            // w(s(effectsText(o.effects))); // effects
            // w(o.isActive() ? 1 : 0); // is_active
        },
    },
    {
        key: "power_spawns",
        enabled: false,
        collect: () => myStructures(STRUCTURE_POWER_SPAWN),
        write: (ps, w, s) => {
            w(s(ps.id));
            pos(ps.pos, w, s);
            // w(num(ps.store.getUsedCapacity(RESOURCE_ENERGY))); // energy
            // w(num(ps.store.getCapacity(RESOURCE_ENERGY))); // energy_capacity
            // w(num(ps.store.getUsedCapacity(RESOURCE_POWER))); // power
            // w(num(ps.store.getCapacity(RESOURCE_POWER))); // power_capacity
            // w(num(ps.hits)); // hits
            // w(num(ps.hitsMax)); // hits_max
            // w(s(effectsText(ps.effects))); // effects
            // w(ps.isActive() ? 1 : 0); // is_active
        },
    },
    {
        key: "nukers",
        enabled: false,
        collect: () => myStructures(STRUCTURE_NUKER),
        write: (n, w, s) => {
            w(s(n.id));
            pos(n.pos, w, s);
            // w(num(n.store.getUsedCapacity(RESOURCE_ENERGY))); // energy
            // w(num(n.store.getCapacity(RESOURCE_ENERGY))); // energy_capacity
            // w(num(n.store.getUsedCapacity(RESOURCE_GHODIUM))); // ghodium
            // w(num(n.store.getCapacity(RESOURCE_GHODIUM))); // ghodium_capacity
            // w(num(n.cooldown)); // cooldown
            // w(num(n.hits)); // hits
            // w(num(n.hitsMax)); // hits_max
            // w(s(effectsText(n.effects))); // effects
            // w(n.isActive() ? 1 : 0); // is_active
        },
    },
    {
        key: "ramparts",
        enabled: false,
        collect: () => myStructures(STRUCTURE_RAMPART),
        write: (rp, w, s) => {
            w(s(rp.id));
            pos(rp.pos, w, s);
            // w(rp.isPublic ? 1 : 0); // is_public
            // w(num(rp.ticksToDecay)); // ticks_to_decay
            // w(num(rp.hits)); // hits
            // w(num(rp.hitsMax)); // hits_max
            // w(s(effectsText(rp.effects))); // effects
            // w(rp.isActive() ? 1 : 0); // is_active
        },
    },
    {
        key: "containers",
        enabled: false,
        collect: () => structures(STRUCTURE_CONTAINER),
        write: (ct, w, s) => {
            w(s(ct.id));
            pos(ct.pos, w, s);
            // w(s(storeText(ct.store))); // store
            // w(num(ct.store.getCapacity())); // store_capacity
            // w(num(ct.ticksToDecay)); // ticks_to_decay
            // w(num(ct.hits)); // hits
            // w(num(ct.hitsMax)); // hits_max
            // w(s(effectsText(ct.effects))); // effects
        },
    },
    {
        key: "roads",
        enabled: false,
        collect: () => structures(STRUCTURE_ROAD),
        write: (rd, w, s) => {
            w(s(rd.id));
            pos(rd.pos, w, s);
            // w(num(rd.ticksToDecay)); // ticks_to_decay
            // w(num(rd.hits)); // hits
            // w(num(rd.hitsMax)); // hits_max
            // w(s(effectsText(rd.effects))); // effects
        },
    },
    {
        key: "walls",
        enabled: false,
        collect: () => structures(STRUCTURE_WALL),
        write: (wl, w, s) => {
            w(s(wl.id));
            pos(wl.pos, w, s);
            // w(num(wl.hits)); // hits
            // w(num(wl.hitsMax)); // hits_max
            // w(s(effectsText(wl.effects))); // effects
        },
    },
    {
        key: "terminal_nodes",
        enabled: false,
        collect: () => structures(STRUCTURE_TERMINAL_NODE),
        write: (tn, w, s) => {
            w(s(tn.id));
            pos(tn.pos, w, s);
            // w(num(tn.hits)); // hits
            // w(num(tn.hitsMax)); // hits_max
            // w(s(effectsText(tn.effects))); // effects
        },
    },
    {
        key: "portals",
        enabled: false,
        collect: () => structures(STRUCTURE_PORTAL),
        write: (p, w, s) => {
            w(s(p.id));
            pos(p.pos, w, s);
            // w(num(p.destination.x)); // destination_x
            // w(num(p.destination.y)); // destination_y
            // w(s(str(p.destination.roomName || p.destination.room))); // destination_room
            // w(s(str(p.destination.shard))); // destination_shard
            // w(num(p.ticksToDecay, MAX)); // ticks_to_decay
            // w(s(effectsText(p.effects))); // effects
        },
    },
    {
        key: "keeper_lairs",
        enabled: false,
        collect: () => structures(STRUCTURE_KEEPER_LAIR),
        write: (kl, w, s) => {
            w(s(kl.id));
            pos(kl.pos, w, s);
            // w(num(kl.ticksToSpawn)); // ticks_to_spawn
            // w(num(kl.hits)); // hits
            // w(num(kl.hitsMax)); // hits_max
            // w(s(effectsText(kl.effects))); // effects
        },
    },
    {
        key: "power_banks",
        enabled: false,
        collect: () => structures(STRUCTURE_POWER_BANK),
        write: (pb, w, s) => {
            w(s(pb.id));
            pos(pb.pos, w, s);
            // w(num(pb.power)); // power
            // w(num(pb.ticksToDecay)); // ticks_to_decay
            // w(num(pb.hits)); // hits
            // w(num(pb.hitsMax)); // hits_max
            // w(s(effectsText(pb.effects))); // effects
        },
    },
    {
        key: "invader_cores",
        enabled: false,
        collect: () => structures(STRUCTURE_INVADER_CORE),
        write: (ic, w, s) => {
            w(s(ic.id));
            pos(ic.pos, w, s);
            // w(num(ic.level)); // level
            // w(num(ic.ticksToDeploy)); // ticks_to_deploy
            // w(ic.spawning ? 1 : 0); // spawning
            // w(s(ic.spawning ? ic.spawning.name : "")); // spawning_name
            // w(num(ic.spawning && ic.spawning.needTime)); // spawning_need_time
            // w(num(ic.spawning && ic.spawning.remainingTime)); // spawning_remaining_time
            // w(num(ic.hits)); // hits
            // w(num(ic.hitsMax)); // hits_max
            // w(s(effectsText(ic.effects))); // effects
        },
    },
    {
        key: "hostile_structures",
        enabled: false,
        collect: () => inRooms((r) => r.find(FIND_HOSTILE_STRUCTURES)),
        write: (hs, w, s) => {
            w(s(hs.id));
            pos(hs.pos, w, s);
            w(s(hs.structureType));
            // w(s(hs.owner ? hs.owner.username : "")); // owner
            // w(num(hs.hits)); // hits
            // w(num(hs.hitsMax)); // hits_max
            // w(s(effectsText(hs.effects))); // effects
        },
    },
    {
        key: "other_controllers",
        enabled: false,
        collect: () => inRooms((r) => (r.controller && !r.controller.my ? [r.controller] : [])),
        write: writeController,
    },
    {
        key: "minerals",
        enabled: false,
        collect: () => inRooms((r) => r.find(FIND_MINERALS)),
        write: (m, w, s) => {
            w(s(m.id));
            pos(m.pos, w, s);
            // w(s(m.mineralType)); // mineral_type
            // w(num(m.mineralAmount)); // mineral_amount
            // w(num(m.density)); // density
            // w(num(m.ticksToRegeneration)); // ticks_to_regeneration
            // w(s(effectsText(m.effects))); // effects
        },
    },
    {
        key: "deposits",
        enabled: false,
        collect: () => inRooms((r) => r.find(FIND_DEPOSITS)),
        write: (d, w, s) => {
            w(s(d.id));
            pos(d.pos, w, s);
            // w(s(d.depositType)); // deposit_type
            // w(num(d.cooldown)); // cooldown
            // w(num(d.lastCooldown)); // last_cooldown
            // w(num(d.ticksToDecay)); // ticks_to_decay
            // w(s(effectsText(d.effects))); // effects
        },
    },
    {
        key: "dropped_resources",
        enabled: false,
        collect: () => inRooms((r) => r.find(FIND_DROPPED_RESOURCES)),
        write: (res, w, s) => {
            w(s(res.id));
            pos(res.pos, w, s);
            // w(s(res.resourceType)); // resource_type
            // w(num(res.amount)); // amount
        },
    },
    {
        key: "tombstones",
        enabled: false,
        collect: () => inRooms((r) => r.find(FIND_TOMBSTONES)),
        write: (tb, w, s) => {
            w(s(tb.id));
            pos(tb.pos, w, s);
            // w(s(tb.creep.id)); // creep_id
            // w(s(tb.creep.name)); // creep_name
            // w(s(tb.creep.owner ? tb.creep.owner.username : "")); // creep_owner
            // w(num(tb.deathTime)); // death_time
            // w(s(storeText(tb.store))); // store
            // w(num(tb.ticksToDecay)); // ticks_to_decay
            // w(s(effectsText(tb.effects))); // effects
        },
    },
    {
        key: "ruins",
        enabled: false,
        collect: () => inRooms((r) => r.find(FIND_RUINS)),
        write: (ruin, w, s) => {
            w(s(ruin.id));
            pos(ruin.pos, w, s);
            // w(s(ruin.structure.id)); // structure_id
            // w(s(ruin.structure.structureType)); // structure_type
            // w(s(ruin.structure.owner ? ruin.structure.owner.username : "")); // structure_owner
            // w(num(ruin.destroyTime)); // destroy_time
            // w(s(storeText(ruin.store))); // store
            // w(num(ruin.ticksToDecay)); // ticks_to_decay
            // w(s(effectsText(ruin.effects))); // effects
        },
    },
    {
        key: "construction_sites",
        enabled: false,
        collect: () => Object.values(Game.constructionSites),
        write: writeConstructionSite,
    },
    {
        key: "hostile_construction_sites",
        enabled: false,
        collect: () => inRooms((r) => r.find(FIND_HOSTILE_CONSTRUCTION_SITES)),
        write: writeConstructionSite,
    },
    {
        key: "flags",
        enabled: false,
        collect: () => Object.values(Game.flags),
        write: (fl, w, s) => {
            w(s(fl.name));
            pos(fl.pos, w, s);
            // w(num(fl.color)); // color
            // w(num(fl.secondaryColor)); // secondary_color
        },
    },
    {
        key: "nukes",
        enabled: false,
        collect: () => inRooms((r) => r.find(FIND_NUKES)),
        write: (nk, w, s) => {
            w(s(nk.id));
            pos(nk.pos, w, s);
            // w(s(nk.launchRoomName)); // launch_room_name
            // w(num(nk.timeToLand)); // time_to_land
            // w(s(effectsText(nk.effects))); // effects
        },
    },
    {
        key: "power_creeps",
        enabled: false,
        collect: () => Object.values(Game.powerCreeps),
        write: writePowerCreep,
    },
    {
        key: "hostile_power_creeps",
        enabled: false,
        collect: () => inRooms((r) => r.find(FIND_HOSTILE_POWER_CREEPS)),
        write: writePowerCreep,
    },
    {
        key: "rooms",
        enabled: false,
        collect: () => Object.values(Game.rooms),
        write: (room, w, s) => {
            w(s(room.name));
            // w(num(room.energyAvailable)); // energy_available
            // w(num(room.energyCapacityAvailable)); // energy_capacity_available
            // w(room.controller && room.controller.my ? 1 : 0); // my
        },
    },
    {
        key: "account",
        enabled: false,
        collect: () => [Game],
        write: (game, w, s) => {
            w(s(game.shard.name));
            // w(s(str(game.shard.type))); // shard_type
            // w(game.shard.ptr ? 1 : 0); // shard_ptr
            // w(game.shard.access ? 1 : 0); // shard_access
            // w(num(game.shard.accessTime && game.shard.accessTime / 1000)); // shard_access_time
            // w(num(game.gcl.level)); // gcl_level
            // big(game.gcl.progress, w); // gcl_progress
            // big(game.gcl.progressTotal, w); // gcl_progress_total
            // w(num(game.gpl && game.gpl.level)); // gpl_level
            // big(game.gpl && game.gpl.progress, w); // gpl_progress
            // big(game.gpl && game.gpl.progressTotal, w); // gpl_progress_total
            // big(game.market.credits * 1000, w); // credits_milli
            // w(s(storeText(game.resources))); // resources
            // w(game.cpu.unlocked ? 1 : 0); // cpu_unlocked
            // w(num(game.cpu.unlockedTime && game.cpu.unlockedTime / 1000)); // cpu_unlocked_time
            // w(s(shardLimitsText(game.cpu.shardLimits))); // cpu_shard_limits
        },
    },
    {
        key: "market_orders",
        enabled: false,
        collect: () => Object.values(Game.market.orders),
        write: (o, w, s) => {
            w(s(o.id));
            // w(num(o.created)); // created
            // w(o.active ? 1 : 0); // active
            // w(s(o.type)); // order_type
            // w(s(o.resourceType)); // resource_type
            // w(s(str(o.roomName))); // room_name
            // w(num(o.amount)); // amount
            // w(num(o.remainingAmount)); // remaining_amount
            // w(num(o.totalAmount)); // total_amount
            // big(o.price * 1000, w); // price_milli
        },
    },
    {
        key: "incoming_transactions",
        enabled: false,
        collect: () => Game.market.incomingTransactions,
        write: writeTransaction,
    },
    {
        key: "outgoing_transactions",
        enabled: false,
        collect: () => Game.market.outgoingTransactions,
        write: writeTransaction,
    },
];
