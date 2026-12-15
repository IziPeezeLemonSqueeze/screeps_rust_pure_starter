# 05 · New data: adding a section to the snapshot

## What you get

Rust sees of the game only what JS puts in the snapshot (see [00 · Basic concepts](00-concepts.md)).
The starter has creeps, spawns, sources, controllers, towers and enemies. Everything else
(construction sites, containers, dropped resources, labs...) Rust does not see until you add it.

In this example you add **construction sites** (the place where a structure is being built). At
the end:

- in Rust you will have the list `world.construction_sites`, with id, position, work done and
  total work of every construction site;
- you will be able to give orders about a construction site, for example "build here"
  (`creep::build`).

The same steps work for any other data: only the names and the fields change.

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
many values each record has and how many records there are. With two construction sites the
whole section is:

```text
"construction_sites"   6   2   [6 numbers of the first site]   [6 numbers of the second]
```

Rust reads these numbers **in the same order** JS wrote them. That is why JS and Rust must agree
on three things:

1. which sections there are and in which order;
2. how many values each record has;
3. what every value means (the first is the id, then the position, and so on).

On the first two, if they do not agree, Rust notices every tick and tells you what to fix (see
[If it does not work](#if-it-does-not-work)). On the third it does not: if in JS you write the
total work first and then the work done, and in Rust you read them the other way round, the
numbers end up in the wrong field and nobody notices. So always check the order by eye.

## The plan

You touch three files, in eight points:

| Step | File | What you add |
|---|---|---|
| 1 | `js_src/protocol.js` | the section in `SECTIONS`: which objects to take and which values to write |
| 2 | `src/world.rs` | the `ConstructionSite` type: what a construction site looks like in Rust |
| 3 | `src/world.rs` | the `construction_sites` field in `World` |
| 4 | `src/world.rs` | the `ConstructionSites` entry in `Section` (in three places) |
| 5 | `src/world.rs` | `ConstructionSite` in the list of `impl_has_pos!`, to be able to use `closest` |
| 6 | `src/protocol.rs` | how a construction site is read from the numbers (`Decode`) |
| 7 | `src/protocol.rs` | the line that reads the section in `decode()` |
| 8 | `src/protocol.rs` | the section in the `decodes_every_section` test |

There is no complete file to copy, because you change starter files that also hold other things.
For every step you find the piece as it is **before** and as it must become **after**: look for
the "before" in the file and replace it with the "after".

---

## Step 1: JS, what to collect and what to write

Open `js_src/protocol.js`. The `SECTIONS` list has one entry per section. The new one goes at the
end, after `hostiles`.

**Before** (the end of `SECTIONS`):

```js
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
```

**After:**

```js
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
    {
        key: "construction_sites",
        len: 6,
        collect: () => Object.values(Game.constructionSites),
        write: (cs, w, s) => {
            w(s(cs.id));
            pos(cs.pos, w, s);
            w(cs.progress);
            w(cs.progressTotal);
        },
    },
];
```

Line by line:

- `{ ... },` is a JavaScript **object**: a group of `name: value` pairs. Every section is an
  object with four values: `key`, `len`, `collect` and `write`. The comma after `}` separates
  this entry from the next one; `];` closes the list.
- `key: "construction_sites"` is the name of the section. In Rust you will have to write the
  same name, letter by letter (step 4).
- `len: 6` is the number of values of every record. You count it by hand, see below.
- `collect: () => Object.values(Game.constructionSites)`: `() => ...` is a **function** with no
  parameters that returns what comes after the arrow. JS calls it once per tick to get the list
  of objects.
  - `Game.constructionSites` holds your construction sites, in all rooms, in this form:
    `{ "id1": site1, "id2": site2 }`.
  - `Object.values(...)` takes only the values, in a list: `[site1, site2]`.
  - The order of this list is what becomes the position in Rust: `site1` will be
    `world.construction_sites[0]`.
- `write: (cs, w, s) => { ... }` is the function that writes **one** record. JS calls it once
  for every object of the list. It has three parameters:
  - `cs` is the construction site to write. You choose the name: `cs` stands for *construction site*;
  - `w` writes one value in the record;
  - `s` puts a text in the text table and returns its position.
- `w(s(cs.id))`: puts the id in the table and writes its position. **1 value.**
- `pos(cs.pos, w, s)`: `pos` is a function you find at the start of the file. It writes x, y and
  the room name. **3 values.**
- `w(cs.progress)`: the work already done on the site. **1 value.**
- `w(cs.progressTotal)`: the work needed in total to finish it. **1 value.**

Total: 1 + 3 + 1 + 1 = **6**, and that is the number to write in `len`.

The names `id`, `pos`, `progress` and `progressTotal` are the ones of the official
`ConstructionSite` documentation. If you need another field, look it up there and add a `w(...)`
(and raise `len`).

### What `w` can write

`w` accepts only whole numbers from 0 to 4294967295. Everything else must be converted first:

| The data is... | In JS you write | Values | In Rust the field is | and is read with |
|---|---|---|---|---|
| a text (id, name) | `w(s(text))` | 1 | `&'a str` | `r.str()` |
| a whole number from 0 up | `w(number)` | 1 | `u32` | `r.u32()` |
| true/false | `w(condition ? 1 : 0)` | 1 | `bool` | `r.bool()` |
| a position | `pos(object.pos, w, s)` | 3 | `Pos<'a>` | `r.pos()` |

`condition ? 1 : 0` means "1 if the condition is true, otherwise 0". Negative numbers, numbers
with decimals, `undefined` or texts passed to `w` without `s` make the snapshot fail, with a
message that says which section, which record and which value.

---

## Step 2: the record type

Now Rust must know what a construction site looks like. Open `src/world.rs` and look for these
lines:

```text
/// The snapshot: one vector per section. Indexes into these vectors are what
/// `Section::at` turns into intent targets.
#[derive(Debug, Default)]
pub struct World<'a> {
```

Right **above** the first of these lines, add:

```rust
/// One of your construction sites (`Game.constructionSites`).
#[derive(Debug, Clone)]
pub struct ConstructionSite<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    pub progress: u32,
    pub progress_total: u32,
}
```

Line by line:

- `/// ...` is a documentation comment: it describes the thing that comes right after it.
- `#[derive(Debug, Clone)]` asks Rust to write two abilities by itself: `Debug` lets you print a
  construction site with `{:?}` (as in example 03), `Clone` lets you copy it with `.clone()`.
  All the other types of `world.rs` have the same line.
- `pub struct ConstructionSite<'a> { ... }` defines the type: a group of named fields.
  `pub` means "public": other files can use it too, like your systems.
- One field for every piece of data written by JS, **in the same order**:
  - `id: &'a str` is a text (the id of the site);
  - `pos: Pos<'a>` is a position: x, y and room;
  - `progress: u32` and `progress_total: u32` are whole numbers from 0 up. In Rust names are
    written with an underscore: `progressTotal` becomes `progress_total`.

### What `'a` is

The text of the id is not copied: the `id` field "points" at the text that JS passed to Rust
for this tick. `&'a str` means exactly this: "a borrowed text, which lives as long as the
snapshot". `'a` (read "a") is just the name of that lifetime.

For you there are two practical consequences:

1. Copy the pattern of the other types: `<'a>` after the type name, `&'a str` for texts,
   `Pos<'a>` for positions. Numbers (`u32`) and `bool`s do not need `'a`.
2. These values are valid only during the tick. If you want to remember a text in the memory
   (`BotState`), save it as a `String`, with `.to_string()` (see example 02).

---

## Step 3: the field in `World`

Still in `src/world.rs`, add the list of construction sites at the end of `World`.

**Before:**

```rust
pub struct World<'a> {
    /// `Game.time`.
    pub time: u32,
    pub cpu: Cpu,
    pub creeps: Vec<Creep<'a>>,
    pub spawns: Vec<Spawn<'a>>,
    pub sources: Vec<Source<'a>>,
    pub controllers: Vec<Controller<'a>>,
    pub towers: Vec<Tower<'a>>,
    pub hostiles: Vec<Hostile<'a>>,
}
```

**After:**

```rust
pub struct World<'a> {
    /// `Game.time`.
    pub time: u32,
    pub cpu: Cpu,
    pub creeps: Vec<Creep<'a>>,
    pub spawns: Vec<Spawn<'a>>,
    pub sources: Vec<Source<'a>>,
    pub controllers: Vec<Controller<'a>>,
    pub towers: Vec<Tower<'a>>,
    pub hostiles: Vec<Hostile<'a>>,
    pub construction_sites: Vec<ConstructionSite<'a>>,
}
```

`Vec<ConstructionSite<'a>>` is a list of construction sites. The field name
(`construction_sites`) is what you will use in your systems: `world.construction_sites`.

---

## Step 4: the entry in `Section`

`Section` is the list of section names (see [00 · Basic concepts](00-concepts.md)). The new name
must be added in three places, all in `src/world.rs` and all **at the end**, to keep the same
order as `SECTIONS` in JS.

### 4a. The list of names

**Before:**

```rust
pub enum Section {
    Creeps,
    Spawns,
    Sources,
    Controllers,
    Towers,
    Hostiles,
}
```

**After:**

```rust
pub enum Section {
    Creeps,
    Spawns,
    Sources,
    Controllers,
    Towers,
    Hostiles,
    ConstructionSites,
}
```

From here on you can write `Section::ConstructionSites`. The order of the entries is the order
of the sections in the snapshot.

### 4b. `ALL`, the list of all sections

**Before:**

```rust
    pub const ALL: &[Section] = &[
        Section::Creeps,
        Section::Spawns,
        Section::Sources,
        Section::Controllers,
        Section::Towers,
        Section::Hostiles,
    ];
```

**After:**

```rust
    pub const ALL: &[Section] = &[
        Section::Creeps,
        Section::Spawns,
        Section::Sources,
        Section::Controllers,
        Section::Towers,
        Section::Hostiles,
        Section::ConstructionSites,
    ];
```

`ALL` is the list of all sections, in order. The tests use it to build fake snapshots. If you
forget it, the code still compiles, but some tests fail (see
[If it does not work](#if-it-does-not-work)).

### 4c. The name of the section

**Before:**

```rust
    pub const fn key(self) -> &'static str {
        match self {
            Section::Creeps => "creeps",
            Section::Spawns => "spawns",
            Section::Sources => "sources",
            Section::Controllers => "controllers",
            Section::Towers => "towers",
            Section::Hostiles => "hostiles",
        }
    }
```

**After:**

```rust
    pub const fn key(self) -> &'static str {
        match self {
            Section::Creeps => "creeps",
            Section::Spawns => "spawns",
            Section::Sources => "sources",
            Section::Controllers => "controllers",
            Section::Towers => "towers",
            Section::Hostiles => "hostiles",
            Section::ConstructionSites => "construction_sites",
        }
    }
```

`key` links every `Section` entry to the name that JS writes in `key` (step 1). Every tick Rust
compares the two names: if they differ, it stops and tells you.

The `match` must have an arm for every `Section` entry: if this one is missing, the code does
not compile.

---

## Step 5: `impl_has_pos!`

Still in `src/world.rs`, near the end, you find this line.

**Before:**

```rust
impl_has_pos!(Creep, Spawn, Source, Controller, Tower, Hostile);
```

**After:**

```rust
impl_has_pos!(
    Creep,
    Spawn,
    Source,
    Controller,
    Tower,
    Hostile,
    ConstructionSite
);
```

It is the same line with one more name. It is written on several lines only because it got
long: `cargo fmt` (the command that tidies up the spacing of the code) writes it like this.

`impl_has_pos!` is a **macro** (you recognize macros by the `!`, like `log!` and `format!`).
For every type in the list it tells Rust: "this type has a position, in the `pos` field".
`closest` needs it, because it looks for the closest object in a list of things with a position.

It only works with types that have a field called exactly `pos`.

---

## Step 6: reading a construction site

Now open `src/protocol.rs` and look for the line `pub fn decode<'a>(`. Right **above** it (after
the `}` that closes the `Decode` of `Hostile`), add:

```rust
impl<'a> Decode<'a> for ConstructionSite<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        ConstructionSite {
            id: r.str(),
            pos: r.pos(),
            progress: r.u32(),
            progress_total: r.u32(),
        }
    }
}
```

Line by line:

- `impl<'a> Decode<'a> for ConstructionSite<'a>`: "here is how a `ConstructionSite` is read from
  the snapshot". `Decode` is a trait, like `System` in example 01: an ability with functions to
  write. The various `'a` are the same as in step 2: copy them as they are, as in the `Decode`
  of the other types.
- `fn decode(r: &mut Reader<'_, 'a>) -> Self`: `r` is the **reader**. It keeps track of where it
  got to in the row of numbers, and every read moves it forward. `-> Self` means "returns a value
  of the type itself", that is a `ConstructionSite`.
- `ConstructionSite { ... }` builds the construction site, one field at a time:
  - `id: r.str()` reads 1 value and looks it up in the text table;
  - `pos: r.pos()` reads 3 values: x, y and the room name;
  - `progress: r.u32()` and `progress_total: r.u32()` read 1 number each.

Rust runs these lines from top to bottom, so **the order of the lines is the order of
reading**. It must be the same as the `w(...)` of step 1. If you swap two lines of the same type
(here `progress` and `progress_total`) the code still works, but the two numbers end up in the
wrong field.

Here you do not need to add `ConstructionSite` to the `use` lines at the start of the file:
`world::*` already takes everything in `src/world.rs`.

---

## Step 7: the line in `decode()`

Right below is the `decode()` function, which reads the whole snapshot.

**Before:**

```rust
pub fn decode<'a>(buf: &[u32], strings: &[&'a str]) -> World<'a> {
    let mut r = Reader::new(buf, strings);
    // Struct fields are evaluated top to bottom: this IS the section order.
    let world = World {
        time: r.u32(),
        cpu: Cpu {
            limit: r.u32(),
            tick_limit: r.u32(),
            bucket: r.u32(),
            used: f64::from(r.u32()) / 1000.0, // JS writes microseconds
        },
        creeps: r.section(Section::Creeps),
        spawns: r.section(Section::Spawns),
        sources: r.section(Section::Sources),
        controllers: r.section(Section::Controllers),
        towers: r.section(Section::Towers),
        hostiles: r.section(Section::Hostiles),
    };
    r.finish();
    world
}
```

**After:**

```rust
pub fn decode<'a>(buf: &[u32], strings: &[&'a str]) -> World<'a> {
    let mut r = Reader::new(buf, strings);
    // Struct fields are evaluated top to bottom: this IS the section order.
    let world = World {
        time: r.u32(),
        cpu: Cpu {
            limit: r.u32(),
            tick_limit: r.u32(),
            bucket: r.u32(),
            used: f64::from(r.u32()) / 1000.0, // JS writes microseconds
        },
        creeps: r.section(Section::Creeps),
        spawns: r.section(Section::Spawns),
        sources: r.section(Section::Sources),
        controllers: r.section(Section::Controllers),
        towers: r.section(Section::Towers),
        hostiles: r.section(Section::Hostiles),
        construction_sites: r.section(Section::ConstructionSites),
    };
    r.finish();
    world
}
```

- `r.section(Section::ConstructionSites)` reads the header of the section (name, values per
  record, number of records), checks that it is the right one, and then reads all the records
  with the `decode` of step 6. The result is the list that ends up in `world.construction_sites`.
- Here too the order of the lines is the order of reading: the new line goes at the end, as in JS.
- `r.finish()` checks that JS did not send anything else after the last section.

---

## Step 8: the test

At the bottom of `src/protocol.rs` there is the `decodes_every_section` test. It builds a fake
snapshot with all the sections and checks that Rust reads it. Without the new section it fails,
because the fake snapshot does not have it.

**Before:**

```rust
            .section("hostiles", 5, &[&[enemy, 40, 40, room, 900]]);
```

**After:**

```rust
            .section("hostiles", 5, &[&[enemy, 40, 40, room, 900]])
            .section("construction_sites", 6, &[]);
```

- `.section(name, values per record, records)` adds a section to the fake snapshot.
- `&[]` is an empty list: zero construction sites. It is enough to tell the test that the
  section exists.
- The `;` moves to the end of the last line: it closes the whole chain of `.section(...)`.

---

## Step 9: compile and try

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
    let opts = Opts::new().set("range", 3);
    ctx.out.push(creep::move_to(me, site, Some(opts)));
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

## If it does not work

### `cargo test` or compile errors

It usually means you skipped a step. The compiler can give several errors at once: look at the
first one. The message tells you which step is missing:

| The message contains | You forgot |
|---|---|
| ``cannot find type `ConstructionSite` in this scope`` | step 2 (the type) |
| `` has no field named `construction_sites` `` or ``no field `construction_sites` on type`` | step 3 (the field in `World`) |
| ``no variant, associated function, or constant named `ConstructionSites` found for enum`` | step 4a (the entry in `Section`) |
| ``non-exhaustive patterns: `world::Section::ConstructionSites` not covered`` | step 4c (the arm in `key`) |
| ``the trait bound `world::ConstructionSite<'_>: world::HasPos<'_>` is not satisfied`` | step 5 (`impl_has_pos!`). It shows up only if you use `closest` on construction sites |
| ``the trait bound `ConstructionSite<'_>: Decode<'_>` is not satisfied`` | step 6 (the `Decode`) |
| ``missing field `construction_sites` in initializer of`` | step 7 (the line in `decode()`) |
| the `decodes_every_section` test fails with `JS sent 6 sections, but Rust expects section "construction_sites" next` | step 8 (the test) |
| the tests `full_tick_through_buffers` and `rejects_extra_section` fail | step 4b (`ALL`) |

`world::` in front of a name only tells the file where it is (`src/world.rs`).

### Errors in the game: Rust and JS do not agree

Rust checks the snapshot every tick. If it does not add up, it stops with a panic. In the
console you see the Rust file and line where it noticed the problem, and then a sentence that
says what is wrong and what to fix. For example, if you add the section in JS but not in Rust:

```text
Rust panic at src\protocol.rs:273:7:
snapshot error: JS sends section "construction_sites" that Rust does not decode: add it to `World`, `Section` and decode(), or remove it from SECTIONS in js_src/protocol.js
```

(The numbers after the file name are the line and the column: in your file they may differ.)

The possible sentences:

| What happened | The sentence in the console |
|---|---|
| the section is in JS but not in Rust | `JS sends section "construction_sites" that Rust does not decode: ...` |
| the section is in Rust but not in JS | `JS sent 6 sections, but Rust expects section "construction_sites" next: add it to SECTIONS in js_src/protocol.js` |
| the order of the sections differs | `JS sends section "construction_sites" where Rust expects "hostiles". ...` |
| JS writes more values than Rust reads | `(section "construction_sites", record 0): JS writes 7 values per record but Rust reads 6. ...` |
| Rust reads more values than JS writes | `(section "construction_sites", record 0): Rust reads more than the 5 values that JS writes per record. ...` |

After a panic the bot is restarted the next tick (see [Errors and diagnostics](../../reference.md#errors-and-diagnostics)).
Fix it, rebuild and upload again.

### Errors in the game: JS cannot write the snapshot

These errors come from the JS part (step 1): for example a wrong field name, or a `len` that
does not match the `w(...)` calls. They do not stop the bot: that tick is skipped, and the
console says where to look. For example, with `cs.progressTotall` (one `l` too many):

```text
ERROR: snapshot not built, tick skipped. Check SECTIONS in js_src/protocol.js. section "construction_sites", record 0 [construction site ...], value 5: w() expects an integer from 0 to 4294967295, got undefined (write booleans as 1 or 0)
```

- `record 0` is the first construction site of the list; between square brackets there is the
  site itself;
- `value 5` is the sixth value of the record (counting from 0): here `progressTotal`;
- `got undefined` means the field does not exist: check how you spelled it.

If instead `len` does not match the number of `w(...)` calls, the sentence is
`write() wrote 5 values but len is 6. len must count the w() calls of one record`.

---

## What it costs

Every section costs a little CPU every tick, in JS, to collect the objects and write the
numbers. For a few objects it is very little, but a section with thousands of objects (for
example all the roads of all the rooms) is noticeable.

Put in the snapshot only what Rust really uses. If you need an object only now and then, and you
know its id, you can give it an order without any section, with `ObjRef::id(id)` (see
[00 · Basic concepts](00-concepts.md)).

## Summary

- A section is a list of objects of the same kind, written by JS as numbers and read by Rust in
  the same order.
- To add one: the entry in `SECTIONS` (JS); the type, the field in `World` and the entry in
  `Section` (`src/world.rs`); the `Decode`, the line in `decode()` and the test (`src/protocol.rs`).
- `len` counts the `w(...)` calls of one record: a position counts as 3.
- Texts are `&'a str` and are valid only for the tick: to remember them, save them as `String`.
- Every tick Rust checks names, order and number of values, but not their meaning: you check the
  order of the fields yourself.
