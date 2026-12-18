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

All the code of this example goes in a new file, `src/bot/harvesters.rs`. First we read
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
use crate::prelude::*;
```

This line brings into the file all the tools of the starter: the types of the snapshot (`World`,
`Creep`, `Source`...), the action functions (`creep::harvest`, `spawn::spawn_creep`...), `Section`
to point at objects, `closest` to find the nearest one, and `Ctx` and `System` to write a system.
`crate` means "this project" and the `*` at the end means "all of it": this one line is enough at
the top of every file of your bot. The whole list is in `src/engine_not_touch/prelude.rs`.

### 2. The constants

```rust
const MAX_CREEPS: usize = 3;
const BODY: [Part; 3] = [Part::Work, Part::Carry, Part::Move];
```

Two fixed values, written once at the top of the file so they are easy to find and change: how many
creeps the bot wants, and the body every creep gets. The body is a `WORK` part to harvest and
upgrade, a `CARRY` part to carry up to 50 energy and a `MOVE` part to walk, for 100 + 50 + 50 = 200
energy. If one day you want 5 creeps, just change `3` to `5` in `MAX_CREEPS`.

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

`Harvesters` is the system: an empty type that exists only to hold the `run` function.
`impl System for Harvesters` is the promise that it has that function, and the starter calls it once
per tick, passing `ctx` with the three things of every tick: `ctx.world` to read the snapshot,
`ctx.state` to remember and `ctx.out` to give orders. The first line only gives `ctx.world` the
shorter name `world`. All the code of the next points goes inside `run`; the lines that start with
`//` are comments, and Rust ignores them.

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

While there are fewer than 3 creeps, the bot looks for the first spawn that is not already making a
creep and whose room has the 200 energy the body costs. The answer, `free`, is an `Option`:
`Some(position)` if there is such a spawn, `None` if there is not. Rust uses `Option` every time a
value could be missing, and `if let Some(i) = free` runs the block only when there is a spawn.

In that case the bot orders the spawn to make a creep whose name, built with `format!`, is
`harvester-` followed by the tick number, for example `harvester-12345`: the name is unique because
at most one creep is made per tick. The order is not run right away: `ctx.out.push` puts it in the
queue, and JS runs it at the end of the tick. Creeps that are being born are already in
`world.creeps`, so the bot does not order a second creep while the first one is being born.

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

Now the bot looks at its creeps one at a time: `i` is the position in the list and `c` is the creep,
with its data (`c.name`, `c.pos`, `c.energy_used`...). A creep that is still being born is skipped
with `continue`: it cannot take orders yet, and the game would answer `ERR_BUSY`. For all the
others, `me` is the way to point at the creep in the orders, "the creep at position `i`", and it is
valid only in this tick.

### 6. Where is the closest source?

```rust
let source = closest(c.pos, &world.sources);
let at_source = source.is_some_and(|s| c.pos.is_near_to(&world.sources[s].pos));
```

For every creep the bot finds the closest source and checks whether the creep is already next to it.
`closest` searches only in the creep's room, and gives `None` if there is no source there. "Next to
it" means at distance 1, diagonals included: in Screeps the distance is the number of steps, and a
diagonal step counts as 1. The answer, `at_source`, is a `bool`: `true` or `false`.

### 7. Harvest or upgrade?

```rust
// Harvest when empty, and keep harvesting at the source until full.
if c.energy_used == 0 || (at_source && c.energy_free > 0) {
    // point 8: harvest
} else {
    // point 9: upgrade
}
```

This is the decision of the bot: the creep harvests if it is empty, or if it is already at the
source and still has room; otherwise it goes to upgrade the controller. The second condition
matters. Without it, a creep that has just harvested its first energy would no longer be empty, and
it would leave for the controller almost empty. With it, the creep stays at the source until it is
full; once it walks away it is no longer "at the source", so it keeps going to the controller until
it has used all its energy.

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

If there is no source in the room, `let ... else` skips the creep. If the creep is next to the
source it harvests (every `WORK` part harvests 2 energy per tick); otherwise it walks to it with
`move_to`, the game's `moveTo`, which computes the path and moves the creep one step every tick.

`MoveToOpt::Range(1)` is the JavaScript option `{ range: 1 }`: "stop at distance 1", that is next to
the source. The options have the names of the official documentation (`Range` is `range`,
`ReusePath` is `reusePath`...), more of them go in the same list separated by commas, and with no
options you write `&[]`. An option that does not exist, or a value of the wrong type, does not
compile; with rust-analyzer, when you type `MoveToOpt::` the editor lists them all.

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

It is the same pattern as point 8, with the controller. The bot looks for the closest controller of
yours in the creep's room (if there is none, the creep is skipped). If the creep is within 3 tiles
it upgrades it, using 1 energy per `WORK` part every tick; otherwise it walks to the controller and
stops at distance 3.

### 10. The test

A test tries the system without the game: it builds a fake world, runs the system and checks the
orders that come out. It goes at the bottom of the file:

```rust
#[cfg(test)]
mod tests {
    use super::*;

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

The test builds a fake world with one empty creep at (10, 10) and two sources, a far one at (40, 40)
and a near one at (11, 11), and runs only `Harvesters` on it, with an empty memory. With
`assert_eq!` it checks that a single order comes out: "harvest from the source at position 1", the
near one. There is no spawn order, because the fake world has no spawns. `..Default::default()`
fills all the fields of `World` that the test does not write (no spawns, no controllers, tick 0),
and `#[cfg(test)]` keeps all this code out of the bot you upload to the game.

---

## Put it in the project

### Step 1: create the system file

Create the file `src/bot/harvesters.rs` and paste all of this into it. It is the code of
points 1-10, put together:

```rust
// src/bot/harvesters.rs
//! The simplest bot: creeps harvest energy and bring it to the controller.
//! No state: every decision comes from this tick's snapshot.

use crate::prelude::*;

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

Open `src/bot/mod.rs` and replace all its content with this:

```rust
// src/bot/mod.rs
//! Your bot: one `System` per file in this folder, listed in `ALL`.

pub mod state;

mod harvesters;

use crate::prelude::*;

/// Execution order for every tick. Earlier systems push their intents first.
pub const ALL: &[&dyn System] = &[&harvesters::Harvesters];
```

`mod harvesters;` tells Rust to compile the new file: without it the file is ignored. `ALL` is the
list of the systems that run every tick, in the order they are written, and
`&harvesters::Harvesters` is the system `Harvesters` of the file `harvesters`. `pub mod state;` was
already there: it is the memory of the bot, which example 02 uses.

### Step 3: try it with `cargo test`

In the terminal, inside the project folder:

```text
cargo test
```

Among the lines you must see:

```text
test bot::harvesters::tests::empty_creep_harvests_the_closest_source ... ok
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

Every 100 ticks the console shows a line such as `tick 1200: 3 creeps`. `log!` builds the text as
`format!` does in point 4: every `{}` is replaced by the next value, here the tick number and the
number of creeps. Printing only once every 100 ticks keeps the console readable; the messages show
up at the end of the tick.

---

## If it does not work

### `cargo test` errors

| What you see | What it means | What to do |
|---|---|---|
| `cannot find ... in this scope` | Rust cannot find a name | check that you also copied the `use` lines at the top of the file, and that you spelled the name right |
| `file not found for module` | `mod.rs` names a file that does not exist | check the name and folder of the file: it must be `src/bot/harvesters.rs` |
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
| `ERROR: Rust panic at src\bot\harvesters.rs:...` | the Rust code stopped at that line | read the reason under the message; the bot restarts by itself the next tick |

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
- To make it run, add it to the `ALL` list in `src/bot/mod.rs`, with `mod file_name;`.
- `use crate::prelude::*;` at the top of the file gives you all the starter's tools.
- You read from `ctx.world`; you act with `ctx.out.push(...)` and the action functions
  (`creep::harvest`, `spawn::spawn_creep`...).
- `Section::Creeps.at(i)` points at element `i` of a list, and it is valid only in this tick.
- When a value can be missing, Rust uses `Option` (`Some` or `None`); `if let` and
  `let ... else` are how you handle it.

In the next example the bot learns to remember: [02 · State and roles](02-state-and-roles.md).
