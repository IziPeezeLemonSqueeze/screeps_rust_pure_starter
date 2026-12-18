# 05 · Turning on game data: sections and fields

## What you get

Rust sees of the game only what JS puts in the snapshot (see [00 · Basic concepts](00-concepts.md)).
The starter already contains **every kind of game object** with all its fields: structures,
construction sites, resources on the ground, tombstones, flags..., and also your account (GCL,
credits, market orders). Most of it is **off**, because every piece of data costs a little CPU
every tick: you turn on only what you need.

In this example you turn on the **construction sites** (the place where a structure is being
built), with the work done and the total work. At the end:

- in Rust you will have the list `world.construction_sites`, with id, position, work done and
  total work of every construction site;
- you will be able to give orders about a construction site, for example "build here"
  (`creep::build`).

The same steps work for any other data: only the names change. At the end you find
[the list of all the sections](#all-the-sections).

## Before you start

- You have read [00 · Basic concepts](00-concepts.md), especially the parts about `World` and `Section`.
- You do not need to have done examples 01–04: here you only change starter files.
- To see something in the game you need at least one construction site: place one from the game
  (for example a road).

---

## What a section is

The snapshot is a long row of whole numbers. A **section** is the piece of that row that holds a
list of objects of the same kind: all the creeps, all the sources, and so on. Every list of
`World` (`world.creeps`, `world.sources`...) comes from a section.

Every object of the list is a **record**: a group of numbers, always the same number of values
and always in the same order. A construction site, for example, becomes 6 numbers:

```text
id      x    y    room     work done      total work
 7     12   30      2          100             300
```

Texts (the id `"5f3a..."`, the room name `"W1N1"`) are not numbers: JS puts them in a separate
**text table**, and in the record it writes only their position in the table. Above, `7` means
"text number 7 of the table" and `2` "text number 2".

Before the records, every section has a header of three values: the name of the section, how
many values each record has (JS counts them by itself) and how many records there are. With two
construction sites the whole section is:

```text
"construction_sites"   6   2   [6 numbers of the first site]   [6 numbers of the second]
```

Rust reads these numbers **in the same order** JS wrote them. That is why JS and Rust must agree
on two things:

1. which sections there are and in which order. This is already done: every section of the game
   is in JS and in Rust, in the same order. You only turn it on or off;
2. which fields every record has, and in which order. This is what you change when you turn on a
   field: you do it in the same way in JS and in Rust.

If the **number** of fields differs, Rust notices every tick and tells you what to fix (see
[If it does not work](#if-it-does-not-work)). If instead the number is right but the **order**
differs (in JS the total work comes first, in Rust the work done), the numbers end up in the
wrong field and nobody notices. That is why the fields are already in the right order in all the
files: you only have to uncomment them, without moving them.

## The two switches

**1. The section, on or off.** Every section in `js_src/protocol.js` has `enabled: true` or
`enabled: false`. When it is `false`, JS does not even look for the objects (no CPU) and in Rust
the list is always empty.

**2. The field, on or off.** Every field is written in two files: once in JS, and twice in
`src/world/objects.rs`, in the type and in its `Decode`, which is right below the type. When it is
off it is a comment (it starts with `//`). To turn it on, remove `// ` at the start of the line,
in all three lines:

| File | What it does | The field off | The field on |
|---|---|---|---|
| `js_src/protocol.js` | JS writes the value | `// w(num(cs.progress)); // progress` | `w(num(cs.progress)); // progress` |
| `src/world/objects.rs`, the type | the field of the type in Rust | `// pub progress: u32,` | `pub progress: u32,` |
| `src/world/objects.rs`, the `Decode` | Rust reads the value | `// progress: r.u32(),` | `progress: r.u32(),` |

The comment that stays at the end of the JS line (`// progress`) is the name of the field in
Rust: use it to find the same field in `src/world/objects.rs`.

In `src/world/objects.rs` every field of the type also has, on the line above, its description:
`// /// Work done.` Uncomment it together with the field: it becomes the documentation of the
field, which your editor shows when you move the mouse over it.

The fields that are on from the start (for example `id` and `pos`) are not comments.

## The plan

| Step | File | What you do |
|---|---|---|
| 1 | `js_src/protocol.js` | turn on the `construction_sites` section |
| 2 | `js_src/protocol.js` | turn on the `progress` and `progress_total` fields |
| 3 | `src/world/objects.rs` | the same two fields in the `ConstructionSite` type |
| 4 | `src/world/objects.rs` | the same two fields in its `Decode`, right below the type |
| 5 | | compile and try |

For every step you find the piece as it is **before** and as it must become **after**: look for
the "before" in the file and replace it with the "after".

---

## Step 1: turn on the section

Open `js_src/protocol.js`. The `SECTIONS` list near the end of the file has one entry per
section, in the same order as in Rust. Look for the one with `key: "construction_sites"`.

**Before:**

```js
        key: "construction_sites",
        enabled: false,
        collect: () => Object.values(Game.constructionSites),
        write: writeConstructionSite,
```

**After:**

```js
        key: "construction_sites",
        enabled: true,
        collect: () => Object.values(Game.constructionSites),
        write: writeConstructionSite,
```

Every entry of `SECTIONS` is a JavaScript object, a group of `name: value` pairs that describes one
section. `key` is its name: in Rust it becomes the list `world.construction_sites` and
`Section::ConstructionSites`. `enabled` turns it on or off. Every tick JS calls `collect` to get the
objects, here all your construction sites in all rooms (`Object.values` turns
`Game.constructionSites` into a list), and then it calls `write` once for every object, to write its
record. The order of the list becomes the position in Rust: the first site is
`world.construction_sites[0]`.

Most sections have their `write` right there, as `write: (c, w, s) => { ... }`; this one uses
`writeConstructionSite`, written higher up in the file, because the construction sites of the other
players (`hostile_construction_sites`) have the same fields.

This step alone is already enough to have `world.construction_sites` with the `id` and the `pos`
of every site, the fields that are on from the start. If you only need the position, you can
skip to [step 5](#step-5-compile-and-try).

---

## Step 2: the fields in JS

Still in `js_src/protocol.js`, higher up, look for `function writeConstructionSite`.

**Before:**

```js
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
```

**After:**

```js
function writeConstructionSite(cs, w, s) {
    w(s(cs.id));
    pos(cs.pos, w, s);
    // w(s(cs.structureType)); // structure_type
    w(num(cs.progress)); // progress
    w(num(cs.progressTotal)); // progress_total
    // w(cs.my ? 1 : 0); // my
    // w(s(cs.owner ? cs.owner.username : "")); // owner
    // w(s(effectsText(cs.effects))); // effects
}
```

`writeConstructionSite` writes the record of one construction site, `cs`: `w` writes one value in
the record, and `s` puts a text in the text table and gives its position. The record starts with the
id (1 value) and the position, which `pos` writes as x, y and room (3 values). Now it also has the
work done and the work needed in total, 1 value each: 6 values in all. `num(...)` turns what the
game gives into a whole number from 0 up, and something missing (`undefined`) into 0.

The names `progress` and `progressTotal` are the ones of the official `ConstructionSite`
documentation. The other lines stay comments: those fields are not sent.

### What `w` can write

`w` accepts only whole numbers from 0 to 4294967295. Everything else is converted first, and the
lines in the file already do it. To read them:

| The data is... | In JS | Values | In Rust the field is | and is read with |
|---|---|---|---|---|
| a text (id, name) | `w(s(text))` | 1 | `&'a str` | `r.str()` |
| a number | `w(num(number))` | 1 | `u32` | `r.u32()` |
| true/false | `w(condition ? 1 : 0)` | 1 | `bool` | `r.bool()` |
| a position | `pos(object.pos, w, s)` | 3 | `Pos<'a>` | `r.pos()` |
| a list (a store, a body...) | `w(s(storeText(...)))` | 1 | `Store<'a>`, `Body<'a>`... | `Store(r.str())` |
| a big number (credits, GCL) | `big(number, w)` | 2 | `u64` | `r.u64()` |

`condition ? 1 : 0` means "1 if the condition is true, otherwise 0". Lists are explained in
[Lists: store, body and others](#lists-store-body-and-others). `big` is for the few numbers that
can go beyond 4294967295, such as the progress of your GCL: it writes them as two values.

---

## Step 3: the fields in the type

Now Rust must know that a construction site has these two fields too. Open
`src/world/objects.rs` and look for `pub struct ConstructionSite`.

**Before:**

```rust
pub struct ConstructionSite<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// What it builds: compare with `StructureType::Road.value()`.
    // pub structure_type: &'a str,
    // /// Work done.
    // pub progress: u32,
    // /// Work needed in total.
    // pub progress_total: u32,
    // /// It is yours.
    // pub my: bool,
    // /// The player who owns it, "" if none.
    // pub owner: &'a str,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}
```

**After:**

```rust
pub struct ConstructionSite<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// What it builds: compare with `StructureType::Road.value()`.
    // pub structure_type: &'a str,
    /// Work done.
    pub progress: u32,
    /// Work needed in total.
    pub progress_total: u32,
    // /// It is yours.
    // pub my: bool,
    // /// The player who owns it, "" if none.
    // pub owner: &'a str,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}
```

The type has one field for every value JS writes, **in the same order**: the id is a text
(`&'a str`), the position a `Pos`, the work done and the total work are `u32`, whole numbers from 0
up. In Rust names use an underscore, so `progressTotal` becomes `progress_total`. The `///` lines
become the documentation of the fields. Right above the type, `#[derive(Debug, Clone, Default)]`
lets you print a site with `{:?}`, copy it with `.clone()` and build an empty one, which you will
need [in the tests](#your-tests-and-default).

### What `'a` is

The text of the id is not copied: the `id` field "points" at the text that JS passed to Rust
for this tick. `&'a str` means exactly this: "a borrowed text, which lives as long as the
snapshot". `'a` (read "a") is just the name of that lifetime.

For you there are two practical consequences:

1. You do not have to write it: the fields in the file already have it where it is needed.
2. These values are valid only during the tick. If you want to remember a text in the memory
   (`BotState`), save it as a `String`, with `.to_string()` (see example 02).

---

## Step 4: reading the fields

In the same file, right below the type, there is `impl<'a> Decode<'a> for ConstructionSite<'a>`.

**Before:**

```rust
impl<'a> Decode<'a> for ConstructionSite<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        ConstructionSite {
            id: r.str(),
            pos: r.pos(),
            // structure_type: r.str(),
            // progress: r.u32(),
            // progress_total: r.u32(),
            // my: r.bool(),
            // owner: r.str(),
            // effects: Effects(r.str()),
        }
    }
}
```

**After:**

```rust
impl<'a> Decode<'a> for ConstructionSite<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        ConstructionSite {
            id: r.str(),
            pos: r.pos(),
            // structure_type: r.str(),
            progress: r.u32(),
            progress_total: r.u32(),
            // my: r.bool(),
            // owner: r.str(),
            // effects: Effects(r.str()),
        }
    }
}
```

`decode` builds a `ConstructionSite` by reading the snapshot, one field at a time. `r` is the
**reader**: it keeps track of where it got to in the row of numbers, and every read moves it
forward. `r.str()` reads 1 value and looks it up in the text table, `r.pos()` reads 3 values (x, y
and room), and `r.u32()` reads one number.

Rust runs these lines from top to bottom, so **the order of the lines is the order of
reading**, and it is the same as the `w(...)` of step 2. That is why you uncomment the lines
where they are, without moving them.

---

## Step 5: compile and try

1. In the project folder:

   ```text
   cargo test
   ```

   At the end you must see `test result: ok.` If an error shows up instead, look for it in the
   table of [If it does not work](#if-it-does-not-work).

2. Upload the bot to the game (`npm run deploy -- --server mmo`, or your server).

3. If you see no error message in the game, JS and Rust agree: every tick
   `world.construction_sites` holds your construction sites.

To actually see them, print them with `log!` at the start of the `run` of one of your systems,
right after `let world = ctx.world;`:

```rust
if world.time.is_multiple_of(20) {
    for site in &world.construction_sites {
        log!("{}: {}/{}", site.id, site.progress, site.progress_total);
    }
}
```

Every 20 ticks the console shows one line per construction site, with its id, the work done and the
total work, for example `5f3a...: 100/300`.

Once you have seen that it works, remove the print.

---

## Using the section in a system

Now the section is used like the starter's ones:

- `world.construction_sites` is the list of construction sites of this tick;
- `Section::ConstructionSites.at(k)` points at the construction site at position `k`, as the
  target of an order;
- `closest(c.pos, &world.construction_sites)` finds the construction site closest to the creep `c`.

For example, inside the `for` over the creeps of a system (as in example 01, where `c` is the
creep and `me` is `Section::Creeps.at(i)`):

```rust
let Some(k) = closest(c.pos, &world.construction_sites) else {
    continue;
};
let site = Section::ConstructionSites.at(k);
if c.pos.in_range_to(&world.construction_sites[k].pos, 3) {
    ctx.out.push(creep::build(me, site));
} else {
    let opts = [MoveToOpt::Range(3)];
    ctx.out.push(creep::move_to(me, site, &opts));
}
```

It is the same pattern as the controller in example 01. The creep looks for the closest construction
site in its room (if there is none, it is skipped). If the site is within 3 tiles, the creep builds
it: `creep::build` is the game's `creep.build(site)`, and every `WORK` part adds 5 work to the site
every tick, using 5 of the creep's energy. Otherwise the creep walks to the site and stops at
distance 3.

Two things to know:

- A creep with no energy cannot build: the game answers `ERR_NOT_ENOUGH_RESOURCES`.
  It must harvest first, like the workers of examples 01 and 03.
- If you use examples 02–04, the workers are already commanded by `Workers`. The right place to
  make them build is the state machine of example 03: a new state `Task::Build`, which picks a
  construction site when the creep is full and goes back to `Task::Harvest` when it is empty.

---

## Lists: store, body and others

Some data is a list: what a container holds, the parts of a creep's body, the effects on an
object. JS sends it as **one text**, for example `"energy:300,H:500"`, and in Rust you read it
with the small types of `src/world/lists.rs`:

| Type of the field | The text sent by JS | What you can ask |
|---|---|---|
| `Store` | `"energy:300,H:500"` | `store.get(ResourceType::Energy)` gives 300; `store.used()` gives 800; `store.iter()` gives every resource with its amount |
| `Body` | `"work:100,move:100"` | `body.count(Part::Work)` counts the `WORK` parts; `body.active(Part::Work)` only those still working; `body.parts()` gives every part |
| `Effects` | `"6:3:20"` | `effects.get(Power::OperateExtension.value())` gives the effect, if it is there |
| `Powers` | `"1:2:0"` | `powers.get(Power::GenerateOps)` gives level and cooldown |
| `Directions` | `"1,3"` | `directions.iter()` gives `Direction::Top`, then `Direction::Right` |
| `ShardLimits` | `"shard0:20,shard3:10"` | `limits.get("shard3")` gives 10 |

A list field is turned on like the others. For example the `store` of containers (after turning
on the `containers` section, as in step 1):

| File | The line to uncomment |
|---|---|
| `js_src/protocol.js` | `w(s(storeText(ct.store))); // store` |
| `src/world/objects.rs`, in `pub struct Container` | `pub store: Store<'a>,` (and its description above) |
| `src/world/objects.rs`, in its `Decode` | `store: Store(r.str()),` |

Then, in a system:

```rust
for ct in &world.containers {
    let energy = ct.store.get(ResourceType::Energy);
    log!("container {}: {} energy", ct.id, energy);
}
```

`ResourceType`, `Part`, `Power` and `Direction` are in the prelude: with `use crate::prelude::*;`
at the start of the file you already have them.

---

## All the sections

Every section is a list of `World`, of the type in the second column. To see which fields a type
has, open `src/world/objects.rs`: every type lists all of them, those that are off as comments
with a short description. The comments at the start of `js_src/protocol.js` sum up the switches.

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

Things to know:

- A number the game does not give becomes 0, and a text becomes `""`. For example
  `reservation_ticks_to_end` of a controller is 0 if nobody reserved it.
- Types and strings such as `structure_type` or `mineral_type` are texts as the game writes them.
  Compare them with the enums of the prelude, for example
  `site.structure_type == StructureType::Road.value()`.
- Your structures also have the `is_active` field (off): `false` when the room level is too low
  to use that structure. It calls the game's `isActive()`, which costs more CPU than the other
  fields.
- Times in real time (not in ticks) are in seconds since 1970, such as `sign_datetime`.
- Not in the snapshot: the terrain of the rooms, the event log (`room.getEventLog`) and the
  orders of the other players on the market. They are big data, too heavy to send every tick.

### Your account and the market

`account` is a list with **one** record: `world.account.first()` gives it, if the section is on.

```rust
if let Some(account) = world.account.first() {
    log!("shard {}", account.shard_name);
}
```

When the section is on, this prints the name of the shard; when it is off, `first()` gives `None`
and nothing is printed. `shard_name` is on from the start: the other fields (`gcl_level`,
`credits_milli`, `resources`...) are turned on like any other field.

Credits and prices have decimals (an energy can cost 0.5 credits), but the snapshot carries only
whole numbers. So they arrive multiplied by 1000, in the fields whose name ends in `_milli`:
`credits_milli: 1500` means 1.5 credits, `price_milli: 500` means 0.5. To get credits back:
`account.credits_milli as f64 / 1000.0`.

---

## Your tests and `Default`

If in your tests you build objects by hand, as in examples 01–04:

```rust
let bob = Creep {
    name: "Bob",
    pos: Pos::new(10, 10, "W1N1"),
    energy_used: 0,
    energy_free: 50,
    spawning: false,
};
```

after you turn on a field of `Creep` (for example `hits`) the test no longer compiles:
``missing field `hits` in initializer of `objects::Creep<'_>` ``. Every field must have a value.
Add `..Default::default()` as the last line, as you already do with `World` in example 01: it
means "all the other fields with their empty value" (0, `""`, `false`).

```rust
let bob = Creep {
    name: "Bob",
    pos: Pos::new(10, 10, "W1N1"),
    energy_used: 0,
    energy_free: 50,
    spawning: false,
    ..Default::default()
};
```

The starter's tests (in `src/engine_not_touch/protocol.rs`) do not need it: they keep working
whatever fields you turn on.

## If the game adds something new

Every kind of object the game has today is already in the starter. If an update of the game adds:

- **a field** to an object: add it in the three lines of [the two switches](#the-two-switches),
  at the end of the list of fields, in the same position in JS, in the type and in the `Decode`;
- **a new kind of object**: add a section. Copy an existing one, for example `flags`, and change
  the names. The places are: the entry in `SECTIONS` (`js_src/protocol.js`); in
  `src/world/objects.rs` the type and its `Decode`; in `src/world/mod.rs` the field in `World`,
  its line in `World::read`, the entry in `Section`, in `Section::ALL` and in `Section::key`, and
  the name in `impl_has_pos!` if the type has a `pos`. Put it at the end of every list, so the
  order stays the same everywhere. If you forget a place, the compiler or Rust's checks tell you
  which.

The files in `src/engine_not_touch/` never change.

---

## If it does not work

### `cargo test` or compile errors

It usually means you uncommented a field in one place but not in another. The compiler can give
several errors at once: look at the first one.

| The message contains | What is missing |
|---|---|
| ``struct `objects::ConstructionSite<'_>` has no field named `progress` `` | step 3: the field in the type |
| ``missing field `progress` in initializer of `objects::ConstructionSite<'_>` `` | step 4: the field in the `Decode`, below the type |
| ``no field `progress` on type `&objects::ConstructionSite<'_>` `` | your system uses a field that is still off: turn it on (steps 2–4) |
| ``missing field `hits` in initializer of `objects::Creep<'_>` `` in one of your tests | `..Default::default()`, see [Your tests and `Default`](#your-tests-and-default) |

`objects::` in front of a name only tells the file where it is (`src/world/objects.rs`).

### Errors in the game: Rust and JS do not agree

Rust checks the snapshot every tick. If the fields of JS and Rust are not the same number, it
stops with a panic. In the console you see the Rust file and line where it noticed the problem,
and then a sentence that says what is wrong. For example, if you turn on the fields in JS (step 2)
but not in Rust:

```text
Rust panic at src\world\mod.rs:246:35:
snapshot error (section "construction_sites", record 0): JS writes 6 values per record but Rust reads 4. `write` in js_src/protocol.js and `Decode` in src/world/objects.rs must read the same fields
```

(The numbers after the file name are the line and the column: in your file they may differ.)

| What happened | The sentence in the console |
|---|---|
| a field is on in JS but not in Rust | `(section "construction_sites", record 0): JS writes 6 values per record but Rust reads 4. ...` |
| a field is on in Rust but not in JS | `(section "construction_sites", record 0): Rust reads more than the 4 values that JS writes per record. ...` |

Rust compares the fields on the objects it receives: with zero construction sites there is
nothing to compare, and the error shows up only when the first one appears. To try, place a
construction site.

After a panic the bot is restarted the next tick (see [Errors and diagnostics](../../reference.md#errors-and-diagnostics)).
Fix it, rebuild and upload again.

### Errors in the game: JS cannot write the snapshot

These errors come from the JS part: for example a wrong field name. They do not stop the bot:
that tick is skipped, and the console says where to look. For example, with `cs.structureTyp`
instead of `cs.structureType`:

```text
ERROR: snapshot not built, tick skipped. Check SECTIONS in js_src/protocol.js. section "construction_sites", record 0 [construction site ...], value 4: s() expects a string, got undefined
```

- `record 0` is the first construction site of the list; between square brackets there is the
  site itself;
- `value 4` is the fifth value of the record (counting from 0): here `structure_type`;
- `got undefined` means the field does not exist: check how you spelled it.

A number, instead, goes through `num(...)`, which turns a missing value into 0: a misspelled
number field gives no error, it is always 0. If a field is always 0, check how you spelled it.

Another error you may see: `write() wrote 5 values, but 4 for record 0. Every record must write
the same values: no w() inside an if`. Every record must write the same fields: do not put a
`w(...)` inside an `if`. If a value is not always there, write 0 (or `""`) when it is missing, as
the lines of the file already do.

### `world.construction_sites` is always empty

- The section is still off: check `enabled: true` (step 1).
- You have no construction sites in the game.

If you give an order to an object of a section that is off, the console says
`the section is off (enabled: false in js_src/protocol.js)`.

---

## What it costs

Every section that is on, and every field, costs a little CPU every tick, in JS, to collect the
objects and write the numbers. For a few objects it is very little, but a section with thousands
of objects (for example all the roads of all the rooms) is noticeable. Lists (`Store`, `Body`...)
cost a bit more than numbers, because JS has to turn them into text.

Turn on only what Rust really uses. If you need an object only now and then, and you know its
id, you can give it an order without any section, with `ObjRef::id(id)` (see
[00 · Basic concepts](00-concepts.md)).

## Summary

- A section is a list of objects of the same kind, written by JS as numbers and read by Rust in
  the same order. All the sections of the game are already there: you turn them on with
  `enabled: true` in `js_src/protocol.js`.
- A field is turned on by removing `// ` in two files: `js_src/protocol.js` (JS writes it) and
  `src/world/objects.rs`, in the type and in its `Decode` right below (Rust reads it). Do not
  move the lines: their order is the order of reading.
- Lists (store, body, effects...) travel as text and are read with `Store`, `Body` and the other
  types of `src/world/lists.rs`.
- Texts are `&'a str` and are valid only for the tick: to remember them, save them as `String`.
- In your tests, `..Default::default()` fills the fields you do not write.
- Turn on only what you use: every field costs CPU every tick.
