# Reference

How the starter works inside, and everything you can use from Rust. For a step-by-step
introduction, start with the [examples](examples/eng/00-concepts.md).
Versione italiana: [riferimento.md](riferimento.md).

- [How a tick works](#how-a-tick-works)
- [Project layout](#project-layout)
- [Writing the bot](#writing-the-bot)
  - [Choosing the systems: `systems`](#choosing-the-systems-systems)
  - [Reading: `ctx.world`](#reading-ctxworld)
  - [Turning on game data](#turning-on-game-data)
  - [Acting: the action functions](#acting-the-action-functions)
  - [Drawing: `visual`](#drawing-visual)
  - [Printing to the console: `log!`](#printing-to-the-console-log)
  - [Tests](#tests)
- [Memory](#memory)
  - [`BotState`: `ctx.state`](#botstate-ctxstate)
  - [Memory segments: `ctx.segments`](#memory-segments-ctxsegments)
  - [The game's `Memory`: `ctx.memory`](#the-games-memory-ctxmemory)
  - [Saving, loading and global resets](#saving-loading-and-global-resets)
- [Errors and diagnostics](#errors-and-diagnostics)
  - [Failed intents](#failed-intents)
  - [Snapshot errors](#snapshot-errors)
- [The snapshot (JS → Rust)](#the-snapshot-js--rust)
- [The intents (Rust → JS)](#the-intents-rust--js)
- [Known limits](#known-limits)

---

## How a tick works

```text
                 JS                                        Rust (WASM)
 ┌───────────────────────────────┐
 │ 1. segments and Memory that   │
 │    changed -> Rust            │
 │ 2. collect: Game -> arrays    │
 │ 3. write:   arrays ->         │
 │             Uint32Array       │
 │             + string table    │
 └───────────────┬───────────────┘
                 │ bot.tick(buf, strings)        ┌──────────────────────────────┐
                 └─────────────────────────────▶ │ 4. decode  -> World          │
                                                 │    (checks JS and Rust agree)│
                                                 │ 5. systems -> Vec<Intent>,   │
                                                 │    then load_segments        │
                 ┌────────────────────────────── │ 6. encode  -> Vec<u32>       │
                 │ intents, tickStrings, takeLog │              + strings       │
 ┌───────────────▼───────────────┐               └──────────────────────────────┘
 │ 7. print the log! lines       │
 │ 8. write the segments and     │
 │    Memory that Rust saved;    │
 │    load the segments of       │
 │    load_segments next tick    │
 │ 9. run each intent:           │
 │    target[method](...args)    │
 │    and report the failures    │
 │10. every 10 ticks: save       │
 │    BotState to its segment    │
 └───────────────────────────────┘
```

Two key ideas:

- **Indexes are this tick's ids.** JS keeps the real game objects in arrays, one per section.
  Rust points at an object with "section, index": `Section::Creeps.at(0)`. An index is valid
  only in the tick it was made in.
- **An intent is a generic method call.** Rust says "on `creeps[0]` call `harvest` with the
  argument `sources[2]`". JS runs `target[method](...args)` without knowing what it means. A new
  action needs only Rust: JS does not change.

### What Rust imports from JS

Rust never calls the game API. The WASM module imports a single JS function, `console.error`,
used only by the panic hook in `src/engine_not_touch/wasm.rs`: after a panic Rust cannot return
normally, so the hook prints the report itself. `js_src/main.js` points `console.error` to its own
function, which writes the report to the console and sends it with `Game.notify`.

Everything else goes through the two buffers above, the snapshot in and the intents out, and
through the functions that `js_src/persistence.js` calls around `bot.tick()`, which pass the memory
segments and `Memory` as text (see
[Saving, loading and global resets](#saving-loading-and-global-resets)).

---

## Project layout

```text
screeps_rust_pure_starter/
├── Cargo.toml
├── package.json
├── .example-screeps.yaml   # copy to .screeps.yaml and add your token
├── docs/
│   ├── reference.md        # this file (riferimento.md: in Italian)
│   └── examples/           # example bots, step by step: eng/ (English), ita/ (Italian)
├── js_src/
│   ├── main.js             # WASM loader, tick, error handling
│   ├── protocol.js         # SECTIONS: what JS reads from the game (on/off); argument TAGs
│   ├── bridge.js           # generic: buildSnapshot(), applyIntents(), LOG_FAILED_INTENTS
│   └── persistence.js      # BotState, memory segments and Memory <-> the game
├── js_tools/
│   └── deploy.js           # build + upload (from the original starter)
└── src/
    ├── lib.rs              # the crate root: the three folders below, and `prelude`
    ├── bot/                # YOUR BOT
    │   ├── mod.rs          # ALL and systems: your systems; the settings of the game's memory
    │   └── state.rs        # BotState: kept across ticks and resets (empty)
    ├── world/              # this tick's data
    │   ├── mod.rs          # World, World::read, Cpu, Pos, Section, closest()
    │   ├── objects.rs      # Creep, Spawn, Source...: one type per game object, with its Decode
    │   └── lists.rs        # Store, Body, Effects, Powers, Directions, ShardLimits: list fields
    └── engine_not_touch/   # the machinery: you do not need to change it
        ├── prelude.rs      # what `use crate::prelude::*;` brings in
        ├── wasm.rs         # #[wasm_bindgen] entry points, panic hook
        ├── protocol.rs     # Reader, Decode, snapshot checks, intent encoding
        ├── intent.rs       # Intent, ObjRef, Arg, Opts, encoding
        ├── system.rs       # System trait, Ctx, Intents, run, run_with
        ├── storage.rs      # ctx.segments, ctx.memory: memory segments and Memory as JSON
        ├── log.rs          # log! macro, panic report
        └── api/            # one function per action of the official API
            ├── constants.rs    # Part, ResourceType, StructureType... (generated)
            ├── creep.rs, power_creep.rs, room.rs, flag.rs, construction_site.rs, game.rs
            ├── raw_memory.rs   # public segments, yours and of other players
            ├── structures.rs   # spawn, tower, link, lab, terminal...
            └── visual.rs       # room and map visuals
```

| Layer | Files | Do you edit it? |
|---|---|---|
| Your bot | `src/bot/*` | **yes, this is where you write the bot** |
| Data read from the game | `js_src/protocol.js`, `src/world/objects.rs` | to turn on data that is off |
| New kinds of object | also `src/world/mod.rs` | only if the game adds one |
| Engine | `src/engine_not_touch/*`, `src/lib.rs` | no |
| Bridge | `js_src/main.js`, `bridge.js`, `persistence.js` | no |

Your files start with `use crate::prelude::*;`: it brings in the world types, the actions, the
game constants, `System`, `Ctx` and the rest, listed in `src/engine_not_touch/prelude.rs`. Your
own types are imported from their file, such as `use crate::bot::state::Role;`.

If you rename the crate, change together `name` in `Cargo.toml`, `name` in `package.json`,
`MODULE_NAME` and the `import` in `js_src/main.js`.

---

## Writing the bot

A system is a struct that implements `System`, in its own file in `src/bot/`, for example
`src/bot/hello.rs`:

```rust
use crate::prelude::*;

pub struct Hello;

impl System for Hello {
    fn run(&self, ctx: &mut Ctx) {
        for (i, _) in ctx.world.creeps.iter().enumerate() {
            ctx.out
                .push(creep::say(Section::Creeps.at(i), "hello", None));
        }
    }
}
```

In `src/bot/mod.rs` you register it with `mod hello;` at the top and an entry in `ALL`:

```rust
pub const ALL: &[&dyn System] = &[&hello::Hello];
```

Systems run in the order of `ALL`, every tick (you can choose them every tick with
[`systems`](#choosing-the-systems-systems)). `ctx` has five parts: `ctx.world` (read),
`ctx.out` (act) and, to remember, `ctx.state`, `ctx.segments` and `ctx.memory` (see
[Memory](#memory)).

### Choosing the systems: `systems`

Every tick, before the systems, the engine calls `systems` in `src/bot/mod.rs` and runs the
systems it returns, in that order. By default it returns all of `ALL`:

```rust
pub fn systems(_state: &BotState, _world: &World) -> Vec<&'static dyn System> {
    ALL.to_vec()
}
```

To choose the systems with some logic, change its body. For example, towers and defenders only
when an enemy is in sight ([example 04](examples/eng/04-defense.md) does it step by step):

```rust
pub fn systems(_state: &BotState, world: &World) -> Vec<&'static dyn System> {
    if world.hostiles.is_empty() {
        return vec![
            &bookkeeping::Bookkeeping,
            &spawns::Spawns,
            &workers::Workers,
        ];
    }
    ALL.to_vec()
}
```

- It reads `BotState` and the tick's snapshot, like `load_segments`. Not the segments or
  `Memory`: if a choice depends on them, put it inside the system.
- The list is decided before any system runs. A choice that depends on what a system does in the
  same tick goes inside a system that comes after.
- The order of the list is the priority, as in `ALL` (see `is_busy` in
  [Known limits](#known-limits)).
- A system that is not in the list does not run at all in that tick.
- `ALL` stays the list of every system. A list written by hand inside `systems` must be kept in
  line with `ALL`: a system added only to `ALL` does not run when that list is used.
- Building the list every tick costs very little.

### Reading: `ctx.world`

| Field | Content | Record fields |
|---|---|---|
| `time` | `Game.time` | |
| `cpu` | `Game.cpu`, read by JS just before Rust runs (one value, not a list) | `limit, tick_limit, bucket, used` |
| `creeps` | your creeps, spawning ones included | `name, pos, energy_used, energy_free, spawning` |
| `spawns` | your spawns | `name, pos, energy_available, energy_capacity, spawning` |
| `sources` | the sources of the visible rooms | `id, pos` |
| `controllers` | your controllers | `id, pos` |
| `towers` | your towers | `id, pos, energy` |
| `hostiles` | enemy creeps in the visible rooms | `id, pos, hits` |

- `energy_available` and `energy_capacity` are those of the spawn's room.
- `cpu.used` is in milliseconds: the CPU this tick had used before Rust started (JS loading
  the bot and reading the game). A value the game gives as `Infinity`, or does not give, is
  `u32::MAX`.
- `Pos` has `x, y, room` and the methods `range_to`, `in_range_to` and `is_near_to`, like
  `RoomPosition`. Between different rooms `range_to` returns `u32::MAX` (the game gives `Infinity`).
- `closest(pos, &list)` finds the closest element in the same room.

These are the sections that are on at the start, with their fields that are on. `World` has a
list for every structure and object of the game, plus your account, your market orders and
transactions (43 in all), and every type has all the fields of the game, but most of them are
off, to save CPU: see [Turning on game data](#turning-on-game-data).

### Turning on game data

[Example 05](examples/eng/05-turn-on-game-data.md) turns on a section and two of its fields, step
by step.

- **A section** is turned on and off with `enabled` in its entry of `SECTIONS`
  (`js_src/protocol.js`). A section that is off is always empty, and JS does not even collect its
  objects. An order to an object of a section that is off fails with
  `the section is off (enabled: false in js_src/protocol.js)`.
- **A field** that is off is a comment in three lines, turned on by removing `// `:

  | File | What it does | The field off | The field on |
  |---|---|---|---|
  | `js_src/protocol.js`, the section's `write` | JS writes the value | `// w(num(cs.progress)); // progress` | `w(num(cs.progress)); // progress` |
  | `src/world/objects.rs`, the type | the field of the type in Rust | `// pub progress: u32,` | `pub progress: u32,` |
  | `src/world/objects.rs`, its `Decode` | Rust reads the value | `// progress: r.u32(),` | `progress: r.u32(),` |

  The comment at the end of the JS line is the name of the field in Rust. Above every field of
  the type, `// /// ...` is its description: uncomment it together with the field.
- **The order** of the fields is the same in the three places, because JS writes the values and
  Rust reads them one after the other. Uncomment the lines where they are, without moving them. If
  the number of values differs, Rust stops with a panic (see [Snapshot errors](#snapshot-errors));
  if only the order differs, the values end up in the wrong field and nobody notices.
- A number the game does not give is 0, a text is `""`. Texts (`&'a str`) are borrowed from the
  snapshot and are valid only for the tick: to keep one in `BotState`, save it as a `String`
  (`.to_string()`).
- Every section that is on, and every field, costs JS CPU every tick: turn on only what Rust uses.

#### Field kinds

`w` accepts only whole numbers from 0 to 4294967295. Every line of the file already converts its
value:

| The data is... | In JS | Values | In Rust the field is | and is read with |
|---|---|---|---|---|
| a text (id, name) | `w(s(text))` | 1 | `&'a str` | `r.str()` |
| a number | `w(num(number))` | 1 | `u32` | `r.u32()` |
| true/false | `w(condition ? 1 : 0)` | 1 | `bool` | `r.bool()` |
| a position | `pos(object.pos, w, s)` | 3 | `Pos<'a>` | `r.pos()` |
| a list (a store, a body...) | `w(s(storeText(...)))` | 1 | `Store<'a>`, `Body<'a>`... | `Store(r.str())` |
| a big number (credits, GCL) | `big(number, w)` | 2 | `u64` | `r.u64()` |

`num(...)` turns a missing value into 0. `big` writes the few numbers that can go beyond
4294967295, such as the progress of your GCL, as two values.

#### List fields

Some data is a list: what a container holds, the parts of a creep's body, the effects on an
object. JS sends it as one text, for example `"energy:300,H:500"`, and in Rust you read it with
the types of `src/world/lists.rs`:

| Type of the field | The text sent by JS | What you can ask |
|---|---|---|
| `Store` | `"energy:300,H:500"` | `store.get(ResourceType::Energy)` gives 300; `store.used()` gives 800; `store.iter()` gives every resource with its amount |
| `Body` | `"work:100,move:100"` | `body.count(Part::Work)` counts the `WORK` parts; `body.active(Part::Work)` only those still working; `body.parts()` gives every part |
| `Effects` | `"6:3:20"` | `effects.get(Power::OperateExtension.value())` gives the effect, if it is there |
| `Powers` | `"1:2:0"` | `powers.get(Power::GenerateOps)` gives level and cooldown |
| `Directions` | `"1,3"` | `directions.iter()` gives `Direction::Top`, then `Direction::Right` |
| `ShardLimits` | `"shard0:20,shard3:10"` | `limits.get("shard3")` gives 10 |

A list field is turned on like the others. For example the `store` of containers, after turning
on the `containers` section:

| File | The line to uncomment |
|---|---|
| `js_src/protocol.js` | `w(s(storeText(ct.store))); // store` |
| `src/world/objects.rs`, in `pub struct Container` | `pub store: Store<'a>,` (and its description above) |
| `src/world/objects.rs`, in its `Decode` | `store: Store(r.str()),` |

```rust
for ct in &world.containers {
    let energy = ct.store.get(ResourceType::Energy);
    log!("container {}: {} energy", ct.id, energy);
}
```

`ResourceType`, `Part`, `Power` and `Direction` are in the prelude.

#### All the sections

Every section is a list of `World`, of the type in the second column. The fields of every type
are in `src/world/objects.rs`, those that are off as comments with a short description.

| Section (`world.` ...) | Type | What it holds | At the start |
|---|---|---|---|
| `creeps` | `Creep` | your creeps (`Game.creeps`), spawning ones included | **on** |
| `spawns` | `Spawn` | your spawns (`Game.spawns`) | **on** |
| `sources` | `Source` | the sources of the visible rooms | **on** |
| `controllers` | `Controller` | the controllers of the visible rooms that you own | **on** |
| `towers` | `Tower` | your towers | **on** |
| `hostiles` | `Hostile` | the hostile creeps of the visible rooms | **on** |
| `extensions` | `Extension` | your extensions | off |
| `storages` | `Storage` | your storages | off |
| `links` | `Link` | your links | off |
| `labs` | `Lab` | your labs | off |
| `terminals` | `Terminal` | your terminals | off |
| `factories` | `Factory` | your factories | off |
| `extractors` | `Extractor` | your extractors | off |
| `observers` | `Observer` | your observers | off |
| `power_spawns` | `PowerSpawn` | your power spawns | off |
| `nukers` | `Nuker` | your nukers | off |
| `ramparts` | `Rampart` | your ramparts | off |
| `containers` | `Container` | the containers of the visible rooms | off |
| `roads` | `Road` | the roads of the visible rooms | off |
| `walls` | `Wall` | the walls of the visible rooms | off |
| `terminal_nodes` | `TerminalNode` | the terminal nodes of the visible rooms | off |
| `portals` | `Portal` | the portals of the visible rooms | off |
| `keeper_lairs` | `KeeperLair` | the keeper lairs of the visible rooms | off |
| `power_banks` | `PowerBank` | the power banks of the visible rooms | off |
| `invader_cores` | `InvaderCore` | the invader cores of the visible rooms | off |
| `hostile_structures` | `HostileStructure` | the structures of other players and of the game's NPCs, of any type, in the visible rooms | off |
| `other_controllers` | `Controller` | the controllers of the visible rooms that you do not own | off |
| `minerals` | `Mineral` | the minerals of the visible rooms | off |
| `deposits` | `Deposit` | the deposits of the visible rooms | off |
| `dropped_resources` | `DroppedResource` | the resources on the ground in the visible rooms | off |
| `tombstones` | `Tombstone` | the tombstones of the visible rooms | off |
| `ruins` | `Ruin` | the ruins of the visible rooms | off |
| `construction_sites` | `ConstructionSite` | your construction sites (`Game.constructionSites`), in all rooms | off |
| `hostile_construction_sites` | `ConstructionSite` | the construction sites of other players in the visible rooms | off |
| `flags` | `Flag` | your flags (`Game.flags`), in all rooms | off |
| `nukes` | `Nuke` | the nukes landing in the visible rooms | off |
| `power_creeps` | `PowerCreep` | your power creeps (`Game.powerCreeps`), spawned or not | off |
| `hostile_power_creeps` | `PowerCreep` | the power creeps of other players in the visible rooms | off |
| `rooms` | `Room` | the visible rooms (`Game.rooms`) | off |
| `account` | `Account` | your account: GCL, GPL, shard, credits, pixels, CPU unlock | off |
| `market_orders` | `MarketOrder` | your market orders (`Game.market.orders`) | off |
| `incoming_transactions` | `Transaction` | your last 100 incoming transactions | off |
| `outgoing_transactions` | `Transaction` | your last 100 outgoing transactions | off |

- Types and strings such as `structure_type` or `mineral_type` are texts as the game writes them.
  Compare them with the enums of the prelude, for example
  `site.structure_type == StructureType::Road.value()`.
- Your structures also have the `is_active` field (off): `false` when the room level is too low
  to use that structure. It calls the game's `isActive()`, which costs more CPU than the other
  fields.
- Times in real time (not in ticks) are in seconds since 1970, such as `sign_datetime`.
- Not in the snapshot: the terrain of the rooms, the event log (`room.getEventLog`) and the
  orders of the other players on the market. They are big data, too heavy to send every tick.

#### Your account and the market

`account` is a list with one record: `world.account.first()` gives it, if the section is on.

```rust
if let Some(account) = world.account.first() {
    log!("shard {}", account.shard_name);
}
```

`shard_name` is on from the start; the other fields (`gcl_level`, `credits_milli`,
`resources`...) are turned on like any other. Credits and prices have decimals, but the snapshot
carries only whole numbers: they arrive multiplied by 1000, in the fields whose name ends in
`_milli`. `credits_milli: 1500` means 1.5 credits; to get credits back,
`account.credits_milli as f64 / 1000.0`.

#### Your tests

After you turn on a field of a type that your tests build by hand, such as `Creep` in the
examples, those tests no longer compile:
``missing field `hits` in initializer of `objects::Creep<'_>` ``. Add `..Default::default()` as
the last line: it means "all the other fields with their empty value" (0, `""`, `false`).

```rust
let bob = Creep {
    name: "Bob",
    pos: Pos::new(10, 10, "W1N1"),
    ..Default::default()
};
```

The starter's tests (in `src/engine_not_touch/protocol.rs`) keep working whatever fields you turn
on.

#### If the game adds something new

Every kind of object the game has today is already in the starter. If an update of the game adds:

- **a field** to an object: add it in the three lines of a field, at the end of the list of
  fields, in the same position in JS, in the type and in the `Decode`;
- **a new kind of object**: add a section. Copy an existing one, for example `flags`, and change
  the names. The places are: the entry in `SECTIONS` (`js_src/protocol.js`); in
  `src/world/objects.rs` the type and its `Decode`; in `src/world/mod.rs` the field in `World`,
  its line in `World::read`, the entry in `Section`, in `Section::ALL` and in `Section::key`, and
  the name in `impl_has_pos!` if the type has a `pos`. Put it at the end of every list, so the
  order stays the same everywhere. If you forget a place, the compiler or Rust's checks tell you
  which.

The files in `src/engine_not_touch/` never change.

### Acting: the action functions

Every action of the official API has a function that builds the `Intent`. It has the JS name
in snake_case, and takes the acting object as its first argument:

| Module | Functions |
|---|---|
| `creep` | `attack, attack_controller, build, cancel_order, claim_controller, dismantle, drop, generate_safe_mode, harvest, heal, move_dir, move_toward_creep, move_by_path, move_by_serialized_path, move_to, notify_when_attacked, pickup, pull, ranged_attack, ranged_heal, ranged_mass_attack, repair, reserve_controller, say, sign_controller, suicide, transfer, upgrade_controller, withdraw` |
| `power_creep` | the common `creep` actions, plus `create, delete, enable_room, rename, renew, spawn, upgrade, use_power` |
| `spawn` / `spawning` | `spawn_creep, recycle_creep, renew_creep` / `cancel, set_directions` |
| `tower` | `attack, heal, repair` |
| `link`, `lab` | `transfer_energy` / `boost_creep, reverse_reaction, run_reaction, unboost_creep` |
| `terminal`, `factory` | `send` / `produce` |
| `nuker`, `observer`, `power_spawn` | `launch_nuke` / `observe_room` / `process_power` |
| `controller`, `rampart`, `structure` | `activate_safe_mode, unclaim` / `set_public` / `destroy, notify_when_attacked` |
| `room`, `flag`, `construction_site` | `create_construction_site, create_flag` / `remove, set_color, set_position` / `remove` |
| `raw_memory` | `set_active_foreign_segment, clear_foreign_segment, set_public_segments, set_default_public_segment` (the rest of `RawMemory` is `ctx.segments` and `ctx.memory`) |
| `game`, `game::cpu`, `game::market`, `game::shard` | `notify` / `generate_pixel, set_shard_limits, unlock` / `cancel_order, change_order_price, create_order, deal, extend_order` / `activate_access` |
| `visual`, `visual::map` | `circle, clear, line, poly, rect, text`: in a room (room name and x, y) / on the world map (positions) |

The documentation of every function shows the matching JS call and links the official
documentation (`cargo doc --open`).

- **Objects** (`ObjRef`) are `Section::Creeps.at(i)` for a snapshot object, `ObjRef::id(id)` for
  any object with an id (`Game.getObjectById`), or `ObjRef::creep(name)`, `ObjRef::spawn(name)`,
  `ObjRef::room(name)`, `ObjRef::flag(name)`, `ObjRef::power_creep(name)`.
- **Optional arguments** are `Option`: with `None` they are left out, as in JS.
- **Options** (`opts`, `style`) are lists of typed options, one enum per function, with the
  keys of the official documentation: `&[MoveToOpt::Range(1), MoveToOpt::ReusePath(10)]` is
  `{ range: 1, reusePath: 10 }`, and `&[]` leaves them out. The enums are `MoveToOpt`
  (`move_to`), `SpawnOpt` (`spawn_creep`) and the drawing styles of `visual`. A key that does
  not exist, or a value of the wrong type, does not compile.
- **Constants** (`RESOURCE_*`, `STRUCTURE_*`, body parts...) are the enums of `constants`,
  generated from the game's constants file. `body_cost` computes the cost of a body.
- **Any other method** can be called without `api`: `Intent::new(target, "methodName", args)`.
  Nested methods work too: `"spawning.cancel"` calls `target.spawning.cancel()`. An options
  object with free keys is `Opts::new().set("key", value)`.

`api` leaves out on purpose the methods that only read (`find`, `look*`, `PathFinder`...),
`Memory` and the segments (they are `ctx.memory` and `ctx.segments`), `InterShardMemory` and
`Game.cpu.halt`. The list and the reasons are in `src/engine_not_touch/api/mod.rs`.

### Drawing: `visual`

```rust
use crate::prelude::*; // visual, CircleOpt, LineStyle...

// h is an enemy, sp a spawn, c a creep
let style = [
    CircleOpt::Radius(0.5),
    CircleOpt::Stroke("#ff0000"),
    CircleOpt::LineStyle(LineStyle::Dashed),
];
ctx.out.push(visual::circle(h.pos.room, h.pos.x, h.pos.y, &style));
ctx.out.push(visual::text(c.pos.room, c.name, c.pos.x, f64::from(c.pos.y) - 0.6, &[]));
ctx.out.push(visual::map::line(sp.pos, c.pos, &[]));
```

- A drawing lasts one tick: draw it again every tick you want to see it.
- Room drawings need a visible room. For rooms you cannot see, draw on the map (`visual::map`).
- Room coordinates take whole numbers and fractions: `f64::from(c.pos.y) - 0.6` is just above
  a creep.
- The game adds no CPU cost besides serializing the shapes, up to 500 KB per room (1000 KB on
  the map) per tick. Each shape is one intent.
- Every shape has its style enum: `LineOpt`, `CircleOpt`, `RectOpt`, `PolyOpt`, `TextOpt`
  (`map::TextOpt` on the map), with `LineStyle` and `Align` for the fixed values. Each variant
  shows its key and its default (`cargo doc --open`). `&[]` draws with the defaults.
- Colors are text, such as `"#ff0000"`; sizes and opacity are `f64`: write `1.0`, not `1`.

The result of a call (`OK`, `ERR_NOT_IN_RANGE`...) **does not come back to Rust**: JS prints it
in the console when it is an error (see [Failed intents](#failed-intents)).

### Printing to the console: `log!`

```rust
log!("spawn {} has {} energy", spawn.name, spawn.energy_available);
```

The lines are printed at the end of the tick. If Rust panics, the lines of that tick are
printed with the panic.

### Tests

```powershell
cargo test
```

Tests run natively, without Screeps and without WASM. You test a system by building a `World`
by hand and calling `run(&[&MySystem], &world, &mut state)`, as the examples do. For segments and
`Memory`, call `run_with` with a `Storage` that holds them:

```rust
let mut storage = Storage::default().with_segment(7, r#"{"ticks":4}"#).with_memory("{}");
let out = run_with(&[&MySystem], &world, &mut state, &mut storage);
let saved_segments = storage.take_segment_saves(); // [(7, "...json...")]
let saved_memory = storage.take_memory_save(); // Some("...json...") if a system saved it
```

---

## Memory

The snapshot is lost at the end of every tick. What the bot must remember goes in one of three
places, and all three survive global resets:

| | `BotState` | memory segments | `Memory` |
|---|---|---|---|
| In a system | `ctx.state` | `ctx.segments` | `ctx.memory` |
| Size | 100 KB | 100 KB each, ids 0 to 99 | 2 MB |
| Loaded | always | the ones of `load_segments`, from the next tick | every tick, with `LOAD_MEMORY = true` |
| Saved | by itself, every 10 ticks | at the end of the tick, when you call `save` | at the end of the tick, when you call `save` |
| Good for | what the bot needs every tick to decide | data you keep for yourself: statistics, room plans | what you want to read or change from the game console |

The three settings are at the bottom of `src/bot/mod.rs`: `STATE_SEGMENT`, `LOAD_MEMORY` and
`load_segments`. [Example 06](examples/eng/06-memory.md) uses a segment and `Memory`, step by step.

### `BotState`: `ctx.state`

What the bot needs from one tick to the next goes in `BotState` (`src/bot/state.rs`):

- use names and ids as keys, never snapshot indexes;
- give every field a default (`#[serde(default)]`), so the state saved by an earlier version
  still loads;
- keep it small: it is saved as JSON in a memory segment, which holds at most 100 KB.

`BotState` lives in the WASM heap: between ticks it is neither read again nor serialized again.
Every 10 ticks it is saved in the segment `STATE_SEGMENT` (0 unless you change it), and after a
global reset it is loaded back from there, so at most the last 10 ticks are lost. If you change
`STATE_SEGMENT`, the bot starts with an empty state (the old one stays in the old segment):
choose a segment you use for nothing else.

### Memory segments: `ctx.segments`

Besides `Memory`, the game keeps 100 memory segments, ids 0 to 99, of 100 KB each. The starter
uses them as JSON. You choose in `src/bot/mod.rs` which ones to load:

```rust
// the segments to load, besides the one of BotState: at most 9
pub fn load_segments(_state: &BotState, _world: &World) -> Vec<u8> {
    vec![7]
}
```

and a system reads and saves them as your own types:

```rust
if let Some(seg) = ctx.segments.get_mut(7) {
    let mut stats: Stats = seg.read().unwrap_or_default();
    stats.ticks += 1;
    seg.save(&stats); // written at the end of the tick
}
```

- The engine calls `load_segments` every tick, after the systems. A segment you add is in
  `ctx.segments` from the next tick on, because the game loads it one tick later; one you take
  out leaves it. `load_segments` gets the state and the world, so the list can change.
- `read` turns the JSON into your type: `None` when the segment is empty or holds something
  else. `save` writes it back at the end of the tick. Only loaded segments can be saved.
- The segment of `BotState` (`STATE_SEGMENT`) is always loaded and is not in `ctx.segments`.
- At most 9 segments besides the one of `BotState`: ids over 99, and ids past the ninth, are
  left out with a line in the console. A segment longer than 100 KB is not saved: `save`
  returns `false` and the reason is in the console.
- Cost: JS sends a segment to Rust only on the ticks its content changes, but every `read`
  decodes the JSON again. Read once per tick.
- Segments of other players: `raw_memory::set_active_foreign_segment("Name", None)`, then
  `ctx.segments.foreign()` from the next tick. Your public segments:
  `raw_memory::set_public_segments` and `raw_memory::set_default_public_segment`.

### The game's `Memory`: `ctx.memory`

`Memory` is off: turn it on in `src/bot/mod.rs` with `pub const LOAD_MEMORY: bool = true;`.

```rust
let mut mem: MyMemory = ctx.memory.read().unwrap_or_default();
mem.stats.ticks += 1;
ctx.memory.save(&mem);
```

- `read` gives all of `Memory` as your type. With `LOAD_MEMORY = false` it returns `None`, and
  JS never reads `Memory`.
- `save` replaces all of `Memory`, after the systems and before the intents run. What the game
  writes in `Memory` during the intents, such as the paths of `moveTo`, is kept. `save` works
  also with `LOAD_MEMORY = false`.
- The keys your type does not have are lost on `save`, `Memory.creeps` too, where `moveTo`
  keeps its paths. To keep them, read and save a type that holds everything, such as
  `serde_json::Map<String, serde_json::Value>`, or add to your struct
  `#[serde(flatten)] other: serde_json::Map<String, serde_json::Value>`.
- Cost: JS sends `Memory` to Rust only on the ticks it changes, but every `read` decodes all of
  it. Read once per tick. `Memory` holds at most 2 MB.

### Saving, loading and global resets

A global reset happens when the game recreates the bot's environment, for example after a new
upload: the WASM heap starts empty. This is how `js_src/persistence.js` moves the three memories
between the game and Rust:

- **`BotState`.** Every 10 ticks (`SAVE_EVERY` in `persistence.js`) JS saves `bot.save()` in the
  segment `STATE_SEGMENT`. After a global reset `boot()` asks Rust for `STATE_SEGMENT`, loads it
  and, as soon as it can be read (the next tick at the latest), passes it to `bot.init()`.
- **Before `bot.tick()`** JS sends Rust each loaded segment, the foreign segment and, with
  `LOAD_MEMORY`, `Memory`, but only when the text changed since the last time. Rust keeps its
  copy in the WASM heap. After a global reset both sides start empty and JS sends everything
  again.
- **After `bot.tick()`**, before the intents, JS writes `Memory` with `RawMemory.set`, then the
  segments that Rust saved. `RawMemory.set` loses what was already written in `Memory` in the
  same tick, so it runs before anything touches `Memory`.
- **Then** JS calls `RawMemory.setActiveSegments` with `STATE_SEGMENT` and the ids of
  `load_segments`, every tick. Do not call it in other code: each call replaces the previous
  list.
- At the end of the tick the game refuses more than 10 segments in `RawMemory.segments`, loaded
  and written together, and throws away the whole tick with them. So Rust saves only loaded
  segments, and loads at most 10, the one of `BotState` included.

`Memory` is used also by `moveTo` for paths, and every 100 ticks `main.js` removes the entries of
dead creeps.

---

## Errors and diagnostics

Every error is reported in the console with the place to fix. Serious errors (`ERROR:`) are
also emailed with `Game.notify`, grouped: at most one email every 60 minutes.

| What happens | What you see | What the bot does |
|---|---|---|
| **Rust panic** (`unwrap` on `None`, index out of range, `panic!`...) | `ERROR: Rust panic at src\bot\my.rs:17:13:` with the message and the `log!` lines written before it | the tick's intents are lost; the next tick the VM is restarted (`Game.cpu.halt`) and the state is reloaded from the segment |
| **JS and Rust disagree about the snapshot** | a panic that starts with `snapshot error`, says what differs and which file to fix | as above |
| **JS error while writing the snapshot** (a field that does not exist, a value that is not a whole number) | `ERROR: snapshot not built, tick skipped...` with section, record and position of the value | skips the tick and goes on |
| **An intent fails** | a line under `[intents] N problem(s) in M intent(s):` | the other intents still run |
| **CPU runs out inside Rust** | the game's timeout error | the next tick the VM is restarted |
| **State cannot be loaded** | `BotState: segment 0 could not be loaded...` with the reason | starts again with an empty state |
| **State too big** | `BotState NOT saved: N characters...` | does not save until the state is back under 100 KB |
| **A segment or `Memory` too long** | `segment 7 not saved: N characters, the game takes at most 102400` | `save` returns `false`, the old content stays |
| **`load_segments` asks for too much** | `load_segments: segment N left out...` | loads the others |
| **Other JS errors** | `ERROR: JS error, tick skipped:` with the stack | skips the tick and goes on |

Example of a panic:

```text
ERROR: Rust panic at src\bot\workers.rs:42:31:
called `Option::unwrap()` on a `None` value
log! lines before the panic:
  tick 1234: 5 creeps
```

After a panic the WASM instance may be in an inconsistent state, so `main.js` does not reuse
it: the next tick it asks for a new VM. The state is saved every 10 ticks, so at most the last
10 ticks of state are lost.

### Failed intents

`applyIntents` reports one problem per intent, with the reference Rust used, the object it
found, the arguments and the reason:

```text
[intents] 3 problem(s) in 15 intent(s):
  creeps[1] [creep Bob].moveTo([source #srcA], {range: 1}) returned ERR_TIRED
  creeps[99].say(): not run, creeps[99] is past the end of the snapshot (3 creeps)
  Game.rooms.W1N1.createFlag(undefined): not run, new RoomPosition(60, 1, "W1N1") threw Error: ...
```

There are two kinds of problems:

- **code errors**: a method that does not exist, a method that throws, an index past the end of
  the snapshot, an invalid `RoomPosition`, unreadable intents. They are **always** reported;
- **game results**: a negative error code (`ERR_NOT_IN_RANGE`...) or an object that no longer
  exists or is not visible. They are reported only with `LOG_FAILED_INTENTS = true` (in
  `js_src/bridge.js`). That is the default, useful while you write the bot. Set it to `false`
  when these messages become noise.

Each tick shows at most 10 problems; the others are only counted.

### Snapshot errors

**JS and Rust do not agree.** Rust checks the snapshot every tick. If the fields of JS and Rust
are not the same number, it stops with a panic that says what is wrong:

```text
Rust panic at src\world\mod.rs:246:35:
snapshot error (section "construction_sites", record 0): JS writes 6 values per record but Rust reads 4. `write` in js_src/protocol.js and `Decode` in src/world/objects.rs must read the same fields
```

| What happened | The sentence in the console |
|---|---|
| a field is on in JS but not in Rust | `JS writes 6 values per record but Rust reads 4` |
| a field is on in Rust but not in JS | `Rust reads more than the 4 values that JS writes per record` |

The number of values can only be checked on the objects that arrive: with an empty section the
error shows up only when the first object arrives.

**JS cannot write the snapshot.** For example a wrong field name, `cs.structureTyp` instead of
`cs.structureType`. The bot does not stop: that tick is skipped, and the console says where to
look:

```text
ERROR: snapshot not built, tick skipped. Check SECTIONS in js_src/protocol.js. section "construction_sites", record 0 [construction site ...], value 4: s() expects a string, got undefined
```

- `record 0` is the first object of the list; between square brackets there is the object itself;
- `value 4` is the fifth value of the record (counting from 0): here `structure_type`;
- `got undefined` means the field does not exist: check how you spelled it.

A number, instead, goes through `num(...)`, which turns a missing value into 0: a misspelled
number field gives no error, it is always 0.

`write() wrote 5 values, but 4 for record 0` means two records wrote a different number of
values. Every record must write the same fields: do not put a `w(...)` inside an `if`, and write
0 (or `""`) when a value is missing, as the lines of the file already do.

---

## The snapshot (JS → Rust)

A `Uint32Array` plus a string table (joined with `'\0'`):

```text
[Game.time, cpu.limit, cpu.tickLimit, cpu.bucket, cpu.getUsed() in µs]
[key, len, n, record × n]   // one block per section, in Section order
```

The header is `Game.time` and four `Game.cpu` values, read as `World::time` and `World::cpu`.
JS writes `Infinity` or a missing value as `4294967295`.

In each section, `key` is the name of the section (a string) and `len` the number of values per
record. JS counts `len` on the first record and checks that every other record writes as many.
A section that is off is sent with `n` = 0 and `len` = 0. A string is its index in the table.
Strings are *interned*: the same string always has the same index.

The sections that are on at the start, with their default fields:

| # | Section | Fields (`*` = string) |
|---|---|---|
| 0 | creeps | `name*, x, y, room*, energy_used, energy_free, spawning` |
| 1 | spawns | `name*, x, y, room*, energy_available, energy_capacity, spawning` |
| 2 | sources | `id*, x, y, room*` |
| 3 | controllers | `id*, x, y, room*` |
| 4 | towers | `id*, x, y, room*, energy` |
| 5 | hostiles | `id*, x, y, room*, hits` |

The other 37 sections follow, up to `outgoing_transactions`, in the order of `Section::ALL`.
Sections are defined in three places, which must stay in step:

- `SECTIONS` in `js_src/protocol.js`;
- `World`, `World::read` and `Section` in `src/world/mod.rs`;
- the types and their `Decode` in `src/world/objects.rs`.

All the sections are already in all three, in the same order, and so are their fields (as
comments when they are off). A list field (a store, a body...) is one string such as
`"energy:300,H:500"`, written by `storeText`, `bodyText`, `effectsText`, `powersText`,
`directionsText` or `shardLimitsText` in `js_src/protocol.js`. A `u64` field is two values, the
high and the low 32 bits, written by `big`.

There is no version number: every tick Rust checks the section keys and order, the number of
values per record, string indexes and booleans. If something does not add up, the panic
explains what differs and where to fix it. The number of values can only be checked when a
section has at least one record. How to turn on a section and its fields is in
[Turning on game data](#turning-on-game-data); the messages are in
[Snapshot errors](#snapshot-errors).

Spawning creeps **are** in the snapshot, with `spawning = true`: so Rust counts them and does
not lose their memory.

---

## The intents (Rust → JS)

An intent is a method call: **target, method, arguments**.

```text
intent:   target (an object argument), method (string), argc, arg × argc
argument: tag, payload
```

Strings (method names, creep names, option keys...) go in an output table, which JS reads with
`bot.tickStrings()` right after `bot.tick()`.

| Tag | Name | Payload | In JS it becomes |
|---|---|---|---|
| 0 | `UNDEFINED` | | `undefined` |
| 1 | `NUM` | f64 in two u32 (low half first) | number |
| 2 | `BOOL` | 0 \| 1 | boolean |
| 3 | `STR` | string | string |
| 4 | `SNAP` | section, index | an object of this tick's snapshot |
| 5 | `ID` | string | `Game.getObjectById(id)` |
| 6 | `PATH` | n, string × n | `globalThis[k0][k1]...`, for example `Game.rooms.W1N1` |
| 7 | `POS` | x, y, room | `new RoomPosition(x, y, room)` |
| 8 | `LIST` | n, arg × n | array |
| 9 | `MAP` | n, (key, arg) × n | object |
| 10 | `NULL` | | `null` |

The tags are fixed: adding an action needs no new tags. The target uses the same format
(`SNAP`, `ID` or `PATH`). Trailing `UNDEFINED` arguments are not sent, so an optional parameter
left as `None`, or an empty options list `&[]`, is really left out.

Example:

```rust
spawn::spawn_creep(Section::Spawns.at(0), &[Part::Attack, Part::Move], "defender-100-0", &[])
```

becomes in JS:

```js
spawns[0].spawnCreep(["attack", "move"], "defender-100-0")
```

`applyIntents` in `bridge.js` is the only JS code that performs actions. It runs the intents in
the order Rust pushed them, each one in its own `try/catch`: an intent that fails does not stop
the others.

---

## Known limits

- **Action results.** The code a call returns does not come back to Rust: it is only printed
  in the console. Check the conditions in Rust before you give an order, as the examples do:
  range with `in_range_to` / `is_near_to`, energy with `energy_used`, and so on.
- **Simultaneous actions.** The starter does not apply the
  [game rules](https://docs.screeps.com/simultaneous-actions.html). Two incompatible intents on
  the same creep are both sent, and the game runs one of them.
- **`is_busy` compares references as written.** It tells a later system that an earlier one has
  already given an order to a creep, so the order of the systems works as a priority (see
  [example 04](examples/eng/04-defense.md)). It compares the way you pointed at the object:
  `Section::Creeps.at(0)` and `ObjRef::creep("Bob")` are different even if they are the same
  creep. Always use the same form, `Section::X.at(i)` for snapshot objects.
- **Pathfinding.** `moveTo` uses the game's pathfinding, in JS.
- **`InterShardMemory`.** Not supported: the starter reads and writes only the memory of its own
  shard.
- **State format.** The state is JSON (`serde_json`): readable, and new fields with
  `#[serde(default)]` load from older saves. With the memory of example 03, 500 creeps take about
  33 KB of the 100 KB segment. A binary format would be about half the size, but it fails to
  load as soon as a struct changes.
- **CPU.** `world.cpu` gives the account limit, the bucket and the CPU used before Rust started.
  Rust cannot read the clock while it runs (WASM has no clock without calling JS), so it cannot
  time its own systems. To measure Rust, compare `Game.cpu.getUsed()` in `js_src/main.js` before
  and after `bot.tick()`.
- **Snapshot cost.** Every section that is on, and every field, costs JS CPU every tick, more
  with more objects. Turn on only what Rust uses: a section that is off costs nothing. If you
  need an object only now and then and you know its id, you can give it orders with
  `ObjRef::id(id)`, without any section.
