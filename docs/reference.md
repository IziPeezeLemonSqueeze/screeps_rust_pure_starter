# Reference

How the starter works inside, and everything you can use from Rust. For a step-by-step
introduction, start with the [examples](examples/eng/00-concepts.md).

- [How a tick works](#how-a-tick-works)
- [Project layout](#project-layout)
- [Writing the bot](#writing-the-bot)
- [Errors and diagnostics](#errors-and-diagnostics)
- [The snapshot (JS → Rust)](#the-snapshot-js--rust)
- [The intents (Rust → JS)](#the-intents-rust--js)
- [Persistence and global resets](#persistence-and-global-resets)
- [Known limits](#known-limits)

---

## How a tick works

```text
                 JS                                        Rust (WASM)
 ┌───────────────────────────────┐
 │ 1. collect: Game -> arrays    │
 │ 2. write:   arrays ->         │
 │             Uint32Array       │
 │             + string table    │
 └───────────────┬───────────────┘
                 │ bot.tick(buf, strings)        ┌──────────────────────────────┐
                 └─────────────────────────────▶ │ 3. decode  -> World          │
                                                 │    (checks JS and Rust agree)│
                                                 │ 4. systems -> Vec<Intent>    │
                 ┌────────────────────────────── │ 5. encode  -> Vec<u32>       │
                 │ intents, tickStrings, takeLog │              + strings       │
 ┌───────────────▼───────────────┐               └──────────────────────────────┘
 │ 6. print the log! lines       │
 │ 7. run each intent:           │
 │    target[method](...args)    │
 │    and report the failures    │
 │ 8. every 10 ticks: save state │
 │    to a memory segment        │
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

Everything else goes through the two buffers above: the snapshot in, the intents out.

---

## Project layout

```text
screeps_rust_pure_starter/
├── Cargo.toml
├── package.json
├── .example-screeps.yaml   # copy to .screeps.yaml and add your token
├── docs/
│   ├── reference.md        # this file
│   └── examples/           # example bots, step by step: eng/ (English), ita/ (Italian)
├── js_src/
│   ├── main.js             # WASM loader, tick, error handling
│   ├── protocol.js         # SECTIONS: what JS reads from the game (on/off); argument TAGs
│   ├── bridge.js           # generic: buildSnapshot(), applyIntents(), LOG_FAILED_INTENTS
│   └── persistence.js      # BotState <-> memory segment
├── js_tools/
│   └── deploy.js           # build + upload (from the original starter)
└── src/
    ├── lib.rs              # the crate root: the three folders below, and `prelude`
    ├── bot/                # YOUR BOT
    │   ├── mod.rs          # ALL: your systems, in execution order (empty)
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
        ├── system.rs       # System trait, Ctx, Intents, run
        ├── log.rs          # log! macro, panic report
        └── api/            # one function per action of the official API
            ├── constants.rs    # Part, ResourceType, StructureType... (generated)
            ├── creep.rs, power_creep.rs, room.rs, flag.rs, construction_site.rs, game.rs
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

A system is a struct that implements `System`, registered in `src/bot/mod.rs`:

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

```rust
pub const ALL: &[&dyn System] = &[&hello::Hello];
```

Systems run in the order of `ALL`, every tick. `ctx` has three parts: `ctx.world` (read),
`ctx.state` (remember) and `ctx.out` (act).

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
transactions (43 in all: extensions, containers, labs, dropped resources, tombstones, flags,
rooms, account...), and every type has all the fields of the game, but most of them are off, to
save CPU:

- a section that is off (`enabled: false` in `js_src/protocol.js`) is always empty, and JS does
  not even collect its objects;
- a field that is off is a comment in two files: its `w(...)` in `js_src/protocol.js`, and in
  `src/world/objects.rs` the field of the type and its line in the `Decode` right below.
  Uncomment all three lines.

Fields that are lists travel as one string and are read with the types of `src/world/lists.rs`:
`Store` (`get(ResourceType)`, `used()`, `iter()`), `Body` (`count(Part)`, `active(Part)`,
`parts()`), `Effects`, `Powers`, `Directions` and `ShardLimits`. Numbers that can pass
4294967295 (GCL progress, credits) are `u64`; credits and prices are in thousandths
(`credits_milli`). A number the game does not give is 0, a string is `""`.
[Example 05](examples/eng/05-turn-on-game-data.md) shows how to turn things on, step by step,
and lists all the sections.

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
`Memory`/`RawMemory` and `Game.cpu.halt`. The list and the reasons are in
`src/engine_not_touch/api/mod.rs`.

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

### Remembering: `BotState`

What must survive from one tick to the next goes in `BotState` (`src/bot/state.rs`):

- use names and ids as keys, never snapshot indexes;
- give every field a default (`#[serde(default)]`), so the state saved by an earlier version
  still loads;
- keep it small: it is saved as JSON in a memory segment, which holds at most 100 KB.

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
by hand and calling `run(&[&MySystem], &world, &mut state)`, as the examples do.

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
section has at least one record. [Example 05](examples/eng/05-turn-on-game-data.md) walks through
turning on a section and its fields, and lists the messages.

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

## Persistence and global resets

- `BotState` lives in a `thread_local!` in the WASM heap. Between ticks it is neither read
  again nor serialized again.
- Every 10 ticks `persistence.js` saves `bot.save()` in segment 0 of `RawMemory`
  (`SAVE_EVERY`, `STATE_SEGMENT`).
- After a global reset the heap is empty. `boot()` activates segment 0 and, as soon as it can
  be read (the next tick at the latest), passes it to `bot.init()`.
- If your code calls `RawMemory.setActiveSegments`, include segment 0 in the list.

The bot does not use `Memory` for its own state. `Memory` is used by `moveTo` for paths, and
every 100 ticks `main.js` removes the entries of dead creeps.

---

## Known limits

- **Action results.** The code a call returns does not come back to Rust: it is only printed
  in the console. Check the conditions in Rust before you give an order, as the examples do:
  range with `in_range_to` / `is_near_to`, energy with `energy_used`, and so on.
- **Simultaneous actions.** The starter does not apply the
  [game rules](https://docs.screeps.com/simultaneous-actions.html). Two incompatible intents on
  the same creep are both sent, and the game runs one of them.
- **`is_busy` compares references as written.** It tells a later system that an earlier one has
  already given an order to a creep, so the order of `ALL` works as a priority (see
  [example 04](examples/eng/04-defense.md)). It compares the way you pointed at the object:
  `Section::Creeps.at(0)` and `ObjRef::creep("Bob")` are different even if they are the same
  creep. Always use the same form, `Section::X.at(i)` for snapshot objects.
- **Pathfinding.** `moveTo` uses the game's pathfinding, in JS.
- **State format.** The state is JSON (`serde_json`): readable, and new fields with
  `#[serde(default)]` load from older saves. With the memory of example 03, 500 creeps take about
  33 KB of the 100 KB segment. A binary format would be about half the size, but it fails to
  load as soon as a struct changes.
- **CPU.** `world.cpu` gives the account limit, the bucket and the CPU used before Rust started.
  Rust cannot read the clock while it runs (WASM has no clock without calling JS), so it cannot
  time its own systems. To measure Rust, compare `Game.cpu.getUsed()` in `js_src/main.js` before
  and after `bot.tick()`.
- **Snapshot cost.** Every section that is on, and every field, costs JS CPU every tick, more
  with more objects. Turn on only what Rust uses: a section that is off costs nothing.
