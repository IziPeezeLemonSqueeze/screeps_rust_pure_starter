# 05 · More data: turning on sections and fields

## What you get

Rust sees of the game only what JS puts in the snapshot (see [00 · Basic concepts](00-concepts.md)).
The starter already contains **everything the game offers**: all the structures, construction
sites, resources on the ground, tombstones, flags... and all their fields. Most of it is **off**,
because every piece of data costs a little CPU every tick: you turn on only what you need.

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

**2. The field, on or off.** Every field is written in three places, and when it is off it is a
comment (it starts with `//`). To turn it on, remove `// ` at the start of the line, in all three
places:

| File | What it does | The field off | The field on |
|---|---|---|---|
| `js_src/protocol.js` | JS writes the value | `// w(num(cs.progress)); // progress` | `w(num(cs.progress)); // progress` |
| `src/world.rs` | the field of the type in Rust | `// pub progress: u32,` | `pub progress: u32,` |
| `src/protocol.rs` | Rust reads the value (`Decode`) | `// progress: r.u32(),` | `progress: r.u32(),` |

The comment that stays at the end of the JS line (`// progress`) is the name of the field in
Rust: use it to find the same field in the other two files.

In `src/world.rs` every field also has, on the line above, its description: `// /// Work done.`
Uncomment it together with the field: it becomes the documentation of the field, which your
editor shows when you move the mouse over it.

The fields that are on from the start (for example `id` and `pos`) are not comments.

## The plan

| Step | File | What you do |
|---|---|---|
| 1 | `js_src/protocol.js` | turn on the `construction_sites` section |
| 2 | `js_src/protocol.js` | turn on the `progress` and `progress_total` fields |
| 3 | `src/world.rs` | the same two fields in the `ConstructionSite` type |
| 4 | `src/protocol.rs` | the same two fields in the `Decode` of `ConstructionSite` |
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

Every entry is a JavaScript **object**, a group of `name: value` pairs:

- `key: "construction_sites"` is the name of the section. In Rust it is the list
  `world.construction_sites` and `Section::ConstructionSites`.
- `enabled: true` turns the section on. With `false` the list in Rust stays empty.
- `collect: () => Object.values(Game.constructionSites)`: `() => ...` is a **function** with no
  parameters that returns what comes after the arrow. JS calls it once per tick to get the list
  of objects.
  - `Game.constructionSites` holds your construction sites, in all rooms, in this form:
    `{ "id1": site1, "id2": site2 }`.
  - `Object.values(...)` takes only the values, in a list: `[site1, site2]`.
  - The order of this list is what becomes the position in Rust: `site1` will be
    `world.construction_sites[0]`.
- `write: writeConstructionSite` is the function that writes **one** record. JS calls it once for
  every object of the list. Most sections have it right there, as `write: (c, w, s) => { ... }`;
  this one instead uses a function written higher up in the file, because the construction sites
  of the other players (`hostile_construction_sites`) have the same fields.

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

Line by line:

- `function writeConstructionSite(cs, w, s)` has three parameters:
  - `cs` is the construction site to write (`cs` stands for *construction site*);
  - `w` writes one value in the record;
  - `s` puts a text in the text table and returns its position.
- `w(s(cs.id))`: puts the id in the table and writes its position. **1 value.**
- `pos(cs.pos, w, s)`: `pos` is a function you find at the start of the file. It writes x, y and
  the room name. **3 values.**
- `w(num(cs.progress))`: the work already done on the site. **1 value.**
- `w(num(cs.progressTotal))`: the work needed in total to finish it. **1 value.**
- `num(...)` turns what the game gives into a number that `w` accepts: a whole number from 0 up.
  If the game gives nothing (`undefined`), it becomes 0.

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

`condition ? 1 : 0` means "1 if the condition is true, otherwise 0". Lists are explained in
[Lists: store, body and others](#lists-store-body-and-others).

---

## Step 3: the fields in the type

Now Rust must know that a construction site has these two fields too. Open `src/world.rs` and
look for `pub struct ConstructionSite`.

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

Line by line:

- `pub struct ConstructionSite<'a> { ... }` defines the type: a group of named fields. `pub`
  means "public": other files can use it too, like your systems.
- Right above it there is `#[derive(Debug, Clone, Default)]`, which asks Rust to write three
  abilities by itself: `Debug` lets you print a construction site with `{:?}` (as in example 03),
  `Clone` lets you copy it with `.clone()`, `Default` builds one with every field empty (0, `""`,
  `false`): you will need it [in the tests](#your-tests-and-default).
- `/// Work done.` is a documentation comment: it describes the field that comes right after it.
- One field for every value written by JS, **in the same order**:
  - `id: &'a str` is a text (the id of the site);
  - `pos: Pos<'a>` is a position: x, y and room;
  - `progress: u32` and `progress_total: u32` are whole numbers from 0 up. In Rust names are
    written with an underscore: `progressTotal` becomes `progress_total`.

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

Now open `src/protocol.rs` and look for `impl<'a> Decode<'a> for ConstructionSite<'a>`.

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

Line by line:

- `impl<'a> Decode<'a> for ConstructionSite<'a>`: "here is how a `ConstructionSite` is read from
  the snapshot". `Decode` is a trait, like `System` in example 01: an ability with functions to
  write.
- `fn decode(r: &mut Reader<'_, 'a>) -> Self`: `r` is the **reader**. It keeps track of where it
  got to in the row of numbers, and every read moves it forward. `-> Self` means "returns a value
  of the type itself", that is a `ConstructionSite`.
- `ConstructionSite { ... }` builds the construction site, one field at a time:
  - `id: r.str()` reads 1 value and looks it up in the text table;
  - `pos: r.pos()` reads 3 values: x, y and the room name;
  - `progress: r.u32()` and `progress_total: r.u32()` read 1 number each.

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

- `for site in &world.construction_sites` goes through the list. `&` means it looks at it
  without taking it: after the loop the list can still be used.
- Every 20 ticks, the console shows one line per construction site, for example `5f3a...: 100/300`.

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

It is the same pattern as the controller in example 01:

- it looks for the closest construction site in the same room; if there is none, it skips the creep;
- `creep::build(me, site)` is the game's `creep.build(site)`. It works up to distance 3. Every
  `WORK` part adds 5 work to the site every tick, and uses 5 of the creep's energy;
- if it is farther than 3, the creep walks to the site and stops at distance 3.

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

A list field is turned on like the others, in the three places. For example the `store` of
containers (after turning on the `containers` section, as in step 1):

| File | The line to uncomment |
|---|---|
| `js_src/protocol.js` | `w(s(storeText(ct.store))); // store` |
| `src/world.rs` | `pub store: Store<'a>,` (and its description above) |
| `src/protocol.rs` | `store: Store(r.str()),` |

Then, in a system:

```rust
for ct in &world.containers {
    let energy = ct.store.get(ResourceType::Energy);
    log!("container {}: {} energy", ct.id, energy);
}
```

`ResourceType`, `Part`, `Power` and `Direction` come from `crate::api`: add them to the `use`
lines at the start of the file, as you did with `Part` in example 01.

---

## All the sections

Every section is a list of `World`, of the type in the second column. To see which fields a type
has, open `src/world.rs`: every type lists all of them, those that are off as comments with a
short description. The comments at the start of `js_src/protocol.js` sum up the switches.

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

Two things to know:

- A number the game does not give becomes 0, and a text becomes `""`. For example
  `reservation_ticks_to_end` of a controller is 0 if nobody reserved it.
- Types and strings such as `structure_type` or `mineral_type` are texts as the game writes them.
  Compare them with the enums of `crate::api`, for example
  `site.structure_type == StructureType::Road.value()`.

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
``missing field `hits` in initializer of `world::Creep<'_>` ``. Every field must have a value.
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

The starter's tests (at the bottom of `src/protocol.rs`) do not need it: they keep working
whatever fields you turn on.

## If the game adds something new

Everything the game has today is already in the starter. If an update of the game adds:

- **a field** to an object: add it in the three places of [the two switches](#the-two-switches),
  at the end of the list of fields, in the same position in all three;
- **a new kind of object**: add a section. Copy an existing one, for example `flags`, and change
  the names. The places are: the entry in `SECTIONS` (`js_src/protocol.js`); in `src/world.rs`
  the type, the field in `World`, the entry in `Section`, in `Section::ALL` and in
  `Section::key`, and the name in `impl_has_pos!` if the type has a `pos`; in `src/protocol.rs`
  the `Decode` and the line in `decode()`. Put it at the end of every list, so the order stays
  the same everywhere. If you forget a place, the compiler or Rust's checks tell you which.

---

## If it does not work

### `cargo test` or compile errors

It usually means you uncommented a field in one place but not in another. The compiler can give
several errors at once: look at the first one.

| The message contains | What is missing |
|---|---|
| ``struct `world::ConstructionSite<'_>` has no field named `progress` `` | step 3: the field in the type (`src/world.rs`) |
| ``missing field `progress` in initializer of `world::ConstructionSite<'_>` `` | step 4: the field in the `Decode` (`src/protocol.rs`) |
| ``no field `progress` on type `&world::ConstructionSite<'_>` `` | your system uses a field that is still off: turn it on (steps 2–4) |
| ``missing field `hits` in initializer of `world::Creep<'_>` `` in one of your tests | `..Default::default()`, see [Your tests and `Default`](#your-tests-and-default) |

`world::` in front of a name only tells the file where it is (`src/world.rs`).

### Errors in the game: Rust and JS do not agree

Rust checks the snapshot every tick. If the fields of JS and Rust are not the same number, it
stops with a panic. In the console you see the Rust file and line where it noticed the problem,
and then a sentence that says what is wrong. For example, if you turn on the fields in JS (step 2)
but not in Rust:

```text
Rust panic at src\protocol.rs:796:31:
snapshot error (section "construction_sites", record 0): JS writes 6 values per record but Rust reads 4. `write` in js_src/protocol.js and `Decode` in src/protocol.rs must read the same fields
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
- A field is turned on by removing `// ` in three places: `js_src/protocol.js` (JS writes it),
  `src/world.rs` (the field of the type) and `src/protocol.rs` (Rust reads it). Do not move the
  lines: their order is the order of reading.
- Lists (store, body, effects...) travel as text and are read with `Store`, `Body` and the other
  types of `src/world/lists.rs`.
- Texts are `&'a str` and are valid only for the tick: to remember them, save them as `String`.
- In your tests, `..Default::default()` fills the fields you do not write.
- Turn on only what you use: every field costs CPU every tick.
