# 01 · The first bot: harvest energy and upgrade the controller

## What you get

At the end of this example the bot does this, on its own, every tick:

1. if you have fewer than 3 creeps, it has the spawn make a new one;
2. every creep goes to the closest source and harvests energy until it is full;
3. then it brings the energy to the controller and uses it to upgrade it;
4. when it is empty it goes back to the source, and the loop starts again.

This is the basic loop of every Screeps bot: upgrading the controller makes the room level up,
and that unlocks new buildings.

## Before you start

- You have read [00 · Basic concepts](00-concepts.md).
- You have done the "Getting started" steps of the [README](../../../README.md#getting-started): `cargo test` works and you know how to upload the bot.
- In the game you have a room with a spawn.

All the code of this example goes in a new file, `src/systems/harvesters.rs`. First we read
it one piece at a time. At the end you find the complete file to copy and the steps to put it
in the project.

## The plan, in words

Before writing code, here is what the bot must do, in plain English:

```text
If I have fewer than 3 creeps:
    I look for a spawn that is not already working and has 200 energy;
    if I find one, I order it to make a creep [WORK, CARRY, MOVE].

For every creep:
    if it is still being born, I skip it (it cannot do anything);
    if it is empty, or it is next to the source and still has room:
        if it is next to the source, it harvests;
        otherwise it walks to the source;
    otherwise (it has energy and is away from the source):
        if it is within 3 tiles of the controller, it upgrades it;
        otherwise it walks to the controller.
```

The distances come from the rules of the game: to harvest, the creep must be **next to** the
source (distance 1); to upgrade the controller, **distance 3** or less is enough.

Where does the energy to make creeps come from? In this example the creeps do not bring it to
the spawn: they use all of it on the controller. But the spawn refills by itself, 1 energy per
tick, as long as the room has less than 300. So about every 200 ticks it can make a new creep.

---

## The code, piece by piece

### 1. Getting the tools: `use`

```rust
use crate::{
    api::{body_cost, creep, spawn, MoveToOpt, Part},
    engine::{Ctx, System},
    world::{closest, Section},
};
```

`use` tells Rust which things from other files you want to use in this file. `crate` means
"this project". The braces `{ }` group several things from the same place.

| What | From | What it is for |
|---|---|---|
| `body_cost` | `api` | computes how much energy a body costs |
| `creep` | `api` | creep actions: `harvest`, `move_to`, `upgrade_controller`... |
| `spawn` | `api` | spawn actions: `spawn_creep`... |
| `MoveToOpt` | `api` | the options of `move_to`, for example `MoveToOpt::Range(1)` (see point 8) |
| `Part` | `api` | body parts: `Part::Work`, `Part::Carry`, `Part::Move`... |
| `Ctx`, `System` | `engine` | the context of the tick and the "contract" of a system (see point 3) |
| `closest` | `world` | finds the closest element of a list |
| `Section` | `world` | the names of the snapshot lists: `Section::Creeps`... |

### 2. The constants

```rust
const MAX_CREEPS: usize = 3;
const BODY: [Part; 3] = [Part::Work, Part::Carry, Part::Move];
```

- `const` creates a **constant**: a fixed value, decided when you write the code. By
  convention the name is all uppercase.
- `MAX_CREEPS: usize = 3`: after the colon comes the **type** of the value. `usize` is an
  unsigned whole number (0, 1, 2...): it is the type Rust uses for counting and for positions in lists.
- `BODY: [Part; 3]` is an **array**: a list with a fixed length. `[Part; 3]` means
  "exactly 3 elements of type `Part`".
- The body is `WORK` (harvests and upgrades), `CARRY` (carries up to 50 energy) and
  `MOVE` (moves). It costs 100 + 50 + 50 = 200 energy.

If one day you want 5 creeps, just change `3` to `5` in `MAX_CREEPS`.

### 3. The system: `struct` and `impl`

```rust
pub struct Harvesters;

impl System for Harvesters {
    fn run(&self, ctx: &mut Ctx) {
        let world = ctx.world;

        // ... the code of points 4-9 goes here
    }
}
```

- `pub struct Harvesters;` creates a new type called `Harvesters`. A `struct` usually holds
  data; this one does not, because it is only a name to attach the code to. `pub` (public)
  means that other files can use it too: `mod.rs` will need it.
- `impl System for Harvesters` means "Harvesters is a system". `System` is a **trait**: a list
  of functions that a type promises to have. The `System` trait asks for only one, `run`.
- `fn run(&self, ctx: &mut Ctx)` is the function the starter calls every tick. `fn` defines a
  function. Between the parentheses are its **parameters**:
  - `&self` is the system itself: it is not needed here, but the trait requires it;
  - `ctx: &mut Ctx` is the context of the tick, with `ctx.world` (read), `ctx.state` (remember)
    and `ctx.out` (act). `&mut` means the function can change it: that is how it adds orders
    to `ctx.out`.
- `let world = ctx.world;` creates a **variable**: a name for a value. From here on we write
  `world` instead of `ctx.world`, just because it is shorter.
- Lines that start with `//` are **comments**: Rust ignores them, they are for the reader.

### 4. Making creeps

```rust
// Spawn: the first free spawn makes a creep, while there are fewer than MAX_CREEPS.
// Spawning creeps are in the snapshot too, so the same creep is not ordered twice.
if world.creeps.len() < MAX_CREEPS {
    let free = world
        .spawns
        .iter()
        .position(|s| !s.spawning && s.energy_available >= body_cost(&BODY));
    if let Some(i) = free {
        let name = format!("harvester-{}", world.time);
        ctx.out
            .push(spawn::spawn_creep(Section::Spawns.at(i), &BODY, &name, &[]));
    }
}
```

Line by line:

- `if world.creeps.len() < MAX_CREEPS {`: `.len()` gives the number of elements of the list.
  So: "if I have fewer than 3 creeps". The list also holds the creeps that are being born: so,
  while a creep is being born, the bot does not order another one in its place.
- `let free = world.spawns.iter().position(|s| ...);`: looks for the first suitable spawn. The
  code is on several lines only to make it easier to read: it is one statement, ending with `;`.
  - `world.spawns` is the list of your spawns.
  - `.iter()` goes through it one element at a time.
  - `.position(|s| condition)` returns the position of the first spawn for which the condition is true.
  - `|s| ...` is a **closure**: a small function with no name, written on the spot. `s` is the
    spawn being looked at in that moment.
  - `!s.spawning`: `!` means "not". So: the spawn is not already making a creep.
  - `&&` means "and": both conditions must be true.
  - `s.energy_available >= body_cost(&BODY)`: the room has at least the energy the body needs
    (200). `&BODY` **lends** `BODY`: the function reads it without taking it. In Rust the `&`
    symbol is used like this, everywhere you pass something only to be read.
- What is in `free`? Maybe no spawn is suitable, so `free` is an **`Option`**:
  `Some(position)` if there is a spawn, `None` if there is not. Rust uses `Option` every time a
  value could be missing, and it forces you to handle both cases.
- `if let Some(i) = free {`: "if there is a position in `free`, call it `i` and run the
  block". If `free` is `None`, the block is skipped.
- `let name = format!("harvester-{}", world.time);`: `format!` builds a text. The braces `{}`
  are replaced by the value that follows, the tick number. The result is for example
  `"harvester-12345"`. Every creep must have a unique name: the tick number guarantees it,
  because here at most one creep is made per tick.
- `ctx.out.push(spawn::spawn_creep(Section::Spawns.at(i), &BODY, &name, &[]));`:
  - `spawn::spawn_creep(...)` builds the order "spawn, make a creep with this body and this
    name". In the game it is the function `spawnCreep(body, name, opts)`.
  - `Section::Spawns.at(i)` is the spawn at position `i` in the list of spawns.
  - `&[]` means "no options": `[]` is an empty list, and `&` lends it, as with `&BODY`. The
    options of `spawnCreep` are optional, and an empty list leaves them out. Point 8 shows how
    to write options.
  - `ctx.out.push(...)` puts the order in the queue. JS will run it at the end of the tick.
- `ctx.out` and `.push(...)` are on two lines only because the line was long: it is the same as
  `ctx.out.push(...)`.

### 5. Going through the creeps

```rust
for (i, c) in world.creeps.iter().enumerate() {
    if c.spawning {
        continue; // it exists, but cannot act yet
    }
    let me = Section::Creeps.at(i);

    // ... points 6-9
}
```

- `for ... in ...` is a **loop**: it repeats the block once for every element.
- `world.creeps.iter()` goes through the list of your creeps; `.enumerate()` also gives the
  position of every element.
- At every turn `i` is the position (0, 1, 2...) and `c` is the creep, with its data: `c.name`,
  `c.pos`, `c.energy_used`, `c.energy_free`, `c.spawning`.
- `if c.spawning { continue; }`: if the creep is still being born, `continue` jumps straight to
  the next creep. A creep that is being born cannot take orders: the game would answer `ERR_BUSY`.
- `let me = Section::Creeps.at(i);` means "this creep, the one at position `i`". We put it in a
  variable because every order needs it. Remember: it is valid only in this tick.

### 6. Where is the closest source?

```rust
let source = closest(c.pos, &world.sources);
let at_source = source.is_some_and(|s| c.pos.is_near_to(&world.sources[s].pos));
```

- `closest(position, &list)` returns the position in the list of the closest element,
  searching **only in the same room**. It is an `Option`: `None` if there is no source in
  the room.
- `c.pos` is the position of the creep: `x`, `y` and room.
- `world.sources[s]` is the element at position `s` of the list of sources; `.pos` is its position.
- `c.pos.is_near_to(...)` is true if the creep is **next to** that position (distance 1,
  diagonals included). In Screeps the distance is the number of steps, and a diagonal step counts as 1.
- `source.is_some_and(|s| ...)` is true if there is a source **and** the creep is next to it.
- The result, `at_source`, is a **`bool`**: a value that can only be `true` or `false`.

### 7. Harvest or upgrade?

```rust
// Harvest when empty, and keep harvesting at the source until full.
if c.energy_used == 0 || (at_source && c.energy_free > 0) {
    // point 8: harvest
} else {
    // point 9: upgrade
}
```

- `c.energy_used` is the energy the creep carries; `c.energy_free` is the room it has left.
- `==` means "equal to" (a single `=` instead gives a value to a variable).
  `||` means "or". `>` means "greater than".
- In words: "if it is empty, or it is already at the source and still has room, it harvests;
  otherwise it upgrades".

Why the second condition? Without it, a creep that has just harvested its first energy would no
longer be empty, and it would leave for the controller almost empty. With the second condition
it stays at the source until it is full. Once it walks away it is no longer "at the source", so
it keeps going to the controller until it is empty.

### 8. Harvesting

```rust
let Some(s) = source else { continue };
if at_source {
    ctx.out.push(creep::harvest(me, Section::Sources.at(s)));
} else {
    let opts = [MoveToOpt::Range(1)];
    ctx.out
        .push(creep::move_to(me, Section::Sources.at(s), &opts));
}
```

- `let Some(s) = source else { continue };`: "if there is a source, call it `s`; otherwise
  skip this creep". It is like `if let`, but you use it when you want to leave right away in
  the `None` case.
- `if at_source { ... } else { ... }`: if it is next to the source, it runs the first block;
  otherwise it runs the block after `else`.
- `creep::harvest(me, Section::Sources.at(s))`: orders the creep to harvest from source `s`.
  In the game it is `creep.harvest(source)`. Every `WORK` part harvests 2 energy per tick.
- `creep::move_to(me, target, &opts)`: orders the creep to walk to the target. In the
  game it is `creep.moveTo(target, opts)`: the game computes the path and moves the creep one
  step every tick.
- `let opts = [MoveToOpt::Range(1)];` builds the options of `moveTo`. In JavaScript it would
  be `{ range: 1 }`: "stop when you are at distance 1", that is next to it.
  - The square brackets `[ ]` make an array, like `BODY` in point 2: here, a list with one option.
  - `MoveToOpt::Range(1)` is one option. `MoveToOpt` holds all the options of `moveTo`, with
    the names of the official game documentation: `Range` is `range`, `ReusePath` is
    `reusePath`... In parentheses goes the value, of the type that option wants: a number for
    `Range`, `true` or `false` for `IgnoreCreeps`.
  - More options go in the same list, separated by commas:
    `[MoveToOpt::Range(1), MoveToOpt::IgnoreCreeps(true)]`.
  - An option that does not exist, or a value of the wrong type, does not compile: you find
    out right away. With rust-analyzer, when you type `MoveToOpt::` the editor lists them all.
- `&opts` lends the list to `move_to`, as `&BODY` does in point 4. With no options it would be
  `&[]`.

### 9. Upgrading the controller

```rust
let Some(k) = closest(c.pos, &world.controllers) else {
    continue;
};
if c.pos.in_range_to(&world.controllers[k].pos, 3) {
    ctx.out
        .push(creep::upgrade_controller(me, Section::Controllers.at(k)));
} else {
    let opts = [MoveToOpt::Range(3)];
    ctx.out
        .push(creep::move_to(me, Section::Controllers.at(k), &opts));
}
```

It is the same pattern as point 8:

- it looks for the closest controller in the same room (`world.controllers` holds only the
  controllers of your rooms); if there is none, it skips the creep;
- `in_range_to(position, 3)` is true if the creep is at distance 3 or less;
- if it is close enough, `upgrade_controller`: it uses 1 energy per `WORK` part, every tick;
- otherwise it walks to the controller and stops at distance 3.

### 10. The test

A test tries the system without the game: it builds a fake world, runs the system and checks the
orders that come out. It goes at the bottom of the file:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        engine::run,
        state::BotState,
        world::{Creep, Pos, Source, World},
    };

    fn harvester(x: u32, y: u32, used: u32, free: u32) -> Creep<'static> {
        Creep {
            name: "h",
            pos: Pos::new(x, y, "W1N1"),
            energy_used: used,
            energy_free: free,
            spawning: false,
        }
    }

    #[test]
    fn empty_creep_harvests_the_closest_source() {
        let world = World {
            creeps: vec![harvester(10, 10, 0, 50)],
            sources: vec![
                Source {
                    id: "far",
                    pos: Pos::new(40, 40, "W1N1"),
                },
                Source {
                    id: "near",
                    pos: Pos::new(11, 11, "W1N1"),
                },
            ],
            ..Default::default()
        };
        let out = run(&[&Harvesters], &world, &mut BotState::default());
        assert_eq!(
            out,
            vec![creep::harvest(
                Section::Creeps.at(0),
                Section::Sources.at(1)
            )]
        );
    }
}
```

- `#[cfg(test)]` tells Rust to compile this part **only** when you run `cargo test`. It is not
  in the bot you upload to the game.
- `mod tests { ... }` creates a **module**: a block of code with its own name. `use super::*;`
  takes everything in the rest of the file (`Harvesters`, `creep`, `Section`...).
- `fn harvester(...) -> Creep<'static>` is a helper function that builds a fake creep.
  `-> Creep<'static>` says it returns a `Creep`. `u32` is an unsigned whole number. `'static`
  is a Rust detail about how long texts (`"h"`, `"W1N1"`) live: in tests you always write it
  like this, you can ignore it.
- `Creep { name: "h", ... }` builds a `struct` by writing a value for every field.
- `#[test]` marks the function as a test: `cargo test` runs them all.
- `World { creeps: ..., sources: ..., ..Default::default() }` builds a fake snapshot:
  - an empty creep at (10, 10);
  - two sources, a far one at (40, 40) and a near one at (11, 11);
  - `vec![...]` builds a list (`Vec`);
  - `..Default::default()` sets all the other fields to the empty value: no spawns,
    no controllers, tick 0.
- `run(&[&Harvesters], &world, &mut BotState::default())` runs only this system, on this
  world, with an empty memory, and returns the orders it made.
- `assert_eq!(a, b)` checks that `a` and `b` are equal. If they differ the test fails,
  and `cargo test` shows both values.
- What we expect: a single order, "harvest from the source at position 1", that is the near
  one. There is no spawn order because there are no spawns in the fake world.

---

## Put it in the project

### Step 1: create the system file

Create the file `src/systems/harvesters.rs` and paste all of this into it. It is the code of
points 1-10, put together:

```rust
// src/systems/harvesters.rs
//! The simplest bot: creeps harvest energy and bring it to the controller.
//! No state: every decision comes from this tick's snapshot.

use crate::{
    api::{body_cost, creep, spawn, MoveToOpt, Part},
    engine::{Ctx, System},
    world::{closest, Section},
};

const MAX_CREEPS: usize = 3;
const BODY: [Part; 3] = [Part::Work, Part::Carry, Part::Move];

pub struct Harvesters;

impl System for Harvesters {
    fn run(&self, ctx: &mut Ctx) {
        let world = ctx.world;

        // Spawn: the first free spawn makes a creep, while there are fewer than MAX_CREEPS.
        // Spawning creeps are in the snapshot too, so the same creep is not ordered twice.
        if world.creeps.len() < MAX_CREEPS {
            let free = world
                .spawns
                .iter()
                .position(|s| !s.spawning && s.energy_available >= body_cost(&BODY));
            if let Some(i) = free {
                let name = format!("harvester-{}", world.time);
                ctx.out
                    .push(spawn::spawn_creep(Section::Spawns.at(i), &BODY, &name, &[]));
            }
        }

        for (i, c) in world.creeps.iter().enumerate() {
            if c.spawning {
                continue; // it exists, but cannot act yet
            }
            let me = Section::Creeps.at(i);
            let source = closest(c.pos, &world.sources);
            let at_source = source.is_some_and(|s| c.pos.is_near_to(&world.sources[s].pos));

            // Harvest when empty, and keep harvesting at the source until full.
            if c.energy_used == 0 || (at_source && c.energy_free > 0) {
                let Some(s) = source else { continue };
                if at_source {
                    ctx.out.push(creep::harvest(me, Section::Sources.at(s)));
                } else {
                    let opts = [MoveToOpt::Range(1)];
                    ctx.out
                        .push(creep::move_to(me, Section::Sources.at(s), &opts));
                }
            } else {
                let Some(k) = closest(c.pos, &world.controllers) else {
                    continue;
                };
                if c.pos.in_range_to(&world.controllers[k].pos, 3) {
                    ctx.out
                        .push(creep::upgrade_controller(me, Section::Controllers.at(k)));
                } else {
                    let opts = [MoveToOpt::Range(3)];
                    ctx.out
                        .push(creep::move_to(me, Section::Controllers.at(k), &opts));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        engine::run,
        state::BotState,
        world::{Creep, Pos, Source, World},
    };

    fn harvester(x: u32, y: u32, used: u32, free: u32) -> Creep<'static> {
        Creep {
            name: "h",
            pos: Pos::new(x, y, "W1N1"),
            energy_used: used,
            energy_free: free,
            spawning: false,
        }
    }

    #[test]
    fn empty_creep_harvests_the_closest_source() {
        let world = World {
            creeps: vec![harvester(10, 10, 0, 50)],
            sources: vec![
                Source {
                    id: "far",
                    pos: Pos::new(40, 40, "W1N1"),
                },
                Source {
                    id: "near",
                    pos: Pos::new(11, 11, "W1N1"),
                },
            ],
            ..Default::default()
        };
        let out = run(&[&Harvesters], &world, &mut BotState::default());
        assert_eq!(
            out,
            vec![creep::harvest(
                Section::Creeps.at(0),
                Section::Sources.at(1)
            )]
        );
    }
}
```

The lines that start with `//!` at the top of the file are documentation comments: they say
what the file is for.

### Step 2: add the system to the list

Open `src/systems/mod.rs` and replace all its content with this:

```rust
// src/systems/mod.rs
//! Your bot logic: one `System` per file, listed in `ALL`.

mod harvesters;

use crate::engine::System;

/// Execution order for every tick. Earlier systems push their intents first.
pub const ALL: &[&dyn System] = &[&harvesters::Harvesters];
```

- `mod harvesters;` tells Rust: "there is a file `harvesters.rs` in this folder, compile it".
  Without this line Rust ignores the file.
- `ALL` is the list of systems that run every tick, in the order they are written.
- `&harvesters::Harvesters` means "the system `Harvesters` that is in the file `harvesters`".
  The double colon `::` means "inside".
- `&[&dyn System]` is the type of `ALL`: a list of things that are systems. `dyn` lets you put
  different systems in the same list. You do not need to understand it fully: you always write
  it like this.

### Step 3: try it with `cargo test`

In the terminal, inside the project folder:

```text
cargo test
```

Among the lines you must see:

```text
test systems::harvesters::tests::empty_creep_harvests_the_closest_source ... ok
```

and at the end `test result: ok.` with no `FAILED`. If an error shows up instead, look at
"If it does not work" below.

### Step 4: upload the bot to the game

```text
npm run deploy -- --server mmo
```

Instead of `mmo`, write the server you use.

### Step 5: watch what happens

In the game, open the console:

1. a few `startup deferred...` lines show up, then `WASM loaded...`;
2. as soon as the spawn has 200 energy, it starts making a creep named `harvester-` followed by
   the tick number (it takes 9 ticks);
3. the creep goes to the source, harvests, then walks to the controller and upgrades it;
4. little by little the other two creeps arrive.

In the console you will also see some `[intents]` lines with `ERR_TIRED`: they are normal (see below).

---

## Printing something to the console

To see what the bot is doing you can print messages with `log!`. For example, in point 3,
right after `let world = ctx.world;`:

```rust
if world.time.is_multiple_of(100) {
    log!("tick {}: {} creeps", world.time, world.creeps.len());
}
```

- `log!` works like `format!`: every `{}` is replaced by the next value. Here the first `{}`
  becomes the tick number and the second the number of creeps, for example
  `tick 1200: 3 creeps`.
- `world.time.is_multiple_of(100)` is true when the tick number is a multiple of 100
  (100, 200, 300...), so the message shows up once every 100 ticks. If you print every tick,
  the console fills up right away.
- The messages show up in the console at the end of the tick.

---

## If it does not work

### `cargo test` errors

| What you see | What it means | What to do |
|---|---|---|
| `cannot find ... in this scope` | Rust cannot find a name | check that you also copied the `use` lines at the top of the file, and that you spelled the name right |
| `file not found for module` | `mod.rs` names a file that does not exist | check the name and folder of the file: it must be `src/systems/harvesters.rs` |
| `expected ...` with a line shown | a parenthesis, a brace or a `;` is missing or extra | compare that line with the complete file above |
| `test ... FAILED` | the code compiles, but the test gives a different result from the expected one | read the two values printed under `assertion` (`left` and `right`): what came out and what was expected |

### In the game

| What you see | What it means | What to do |
|---|---|---|
| only `startup deferred...` for many ticks | the starter waits until it has 1500 CPU saved up (bucket) | wait: it unlocks by itself |
| `WASM loaded`, but nothing happens | the system does not run, or the spawn does not have 200 energy yet | check `ALL` in `mod.rs`; look at the spawn energy in the game |
| `moveTo(...) returned ERR_TIRED` | the creep is tired: with only one `MOVE` part, when it carries energy it has to stop for a tick now and then | nothing, it is normal |
| `harvest(...) returned ERR_NOT_ENOUGH_ENERGY / RESOURCES / EXTENSIONS` | the source is empty | nothing: it refills by itself |
| `returned ERR_NOT_IN_RANGE` | the order was sent with the creep too far away | check the distance conditions (points 8 and 9) |
| `ERROR: Rust panic at src\systems\harvesters.rs:...` | the Rust code stopped at that line | read the reason under the message; the bot restarts by itself the next tick |

How to read an `[intents]` line:

```text
creeps[0] [creep harvester-1200].moveTo([source #5bbc...], {range: 1}) returned ERR_TIRED
```

- `creeps[0]` is the reference you used in Rust: `Section::Creeps.at(0)`;
- `[creep harvester-1200]` is the creep that was at that position;
- `.moveTo(...)` is the game function that was called, with its arguments;
- `returned ERR_TIRED` is the error the game returned (the table of errors is in
  [00 · Basic concepts](00-concepts.md)).

If there are too many `[intents]` lines, set `LOG_FAILED_INTENTS = false` in `js_src/bridge.js`.

---

## Summary

- A system is a `struct` with `impl System`, and its `run` function runs every tick.
- To make it run, add it to the `ALL` list in `src/systems/mod.rs`, with `mod file_name;`.
- You read from `ctx.world`; you act with `ctx.out.push(...)` and the `api` functions.
- `Section::Creeps.at(i)` points at element `i` of a list, and it is valid only in this tick.
- When a value can be missing, Rust uses `Option` (`Some` or `None`); `if let` and
  `let ... else` are how you handle it.

In the next example the bot learns to remember: [02 · State and roles](02-state-and-roles.md).
