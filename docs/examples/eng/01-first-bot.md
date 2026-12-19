# 01 · The first bot: harvest energy and upgrade the controller

## What you get

In this example we write the first system of the bot. At the end the bot does this, by itself,
every tick:

1. if you have fewer than 3 creeps, it has the spawn create a new one;
2. every creep goes to the closest source and harvests energy until it is full;
3. then it carries the energy to the controller and uses it to upgrade it;
4. when it is empty it goes back to the source, and the loop starts again.

It is the basic loop of every Screeps bot: upgrading the controller raises the room's level and
unlocks new buildings.

## Before you start

- You have read [00 · Basic concepts](00-concepts.md).
- You have done the steps of "Getting started" in the [README](../../../README.md#getting-started):
  `cargo test` works and you know how to upload the bot.
- In the game you have a room with a spawn.

## The plan

This is what the bot must do, in plain words:

```text
If I have fewer than 3 creeps:
    look for a spawn that is not already working and has 200 energy;
    if there is one, order it to create a creep [WORK, CARRY, MOVE].

For every creep:
    if it is still being born, skip it (it cannot do anything);
    if it is empty, or it is next to the source and still has room:
        if it is next to the source, harvest;
        otherwise walk to the source;
    otherwise (it has energy and is away from the source):
        if it is within 3 squares of the controller, upgrade it;
        otherwise walk to the controller.
```

The distances come from the rules of the game: to harvest, the creep must be **next to** the
source (range 1); to upgrade the controller, **range 3** or less is enough.

---

## Step 1: create the system

Create the file `src/bot/harvesters.rs` and paste all of this into it:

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

`use crate::prelude::*;` brings all the tools of the starter into the file. The two constants are
how many creeps the bot wants and the body of every creep: a `WORK` part to harvest and upgrade, a
`CARRY` part to carry up to 50 energy and a `MOVE` part to walk, for 200 energy in all.
`Harvesters` is the system: the starter calls its `run` function once per tick.

`run` does two things. First, if there are fewer than 3 creeps, it looks for a free spawn with
enough energy and orders it to create a creep named `harvester-` followed by the tick number.
`free` is an `Option`: `Some(position)` if there is a spawn, `None` if there is not, and
`if let Some(i)` runs the block only in the first case. Then it looks at the creeps one at a
time, skips those being born, and for every creep decides: if it is empty, or at the source with
room left, it harvests or walks to the source; otherwise it upgrades the controller or walks to
it. `MoveToOpt::Range(1)` is the game's `{ range: 1 }` option: stop at range 1.

Orders do not run right away: `ctx.out.push` queues them, and JS runs them at the end of the
tick. `Section::Creeps.at(i)` points at the creep in position `i` of the list, and is valid only
in this tick.

The test at the bottom builds a fake world, with an empty creep and two sources, runs
`Harvesters` on it and checks that exactly one order comes out: harvest from the source next to
the creep. `#[cfg(test)]` keeps the test out of the bot you upload to the game.

## Step 2: add the system to the list

Open `src/bot/mod.rs` and replace all of its content with this:

```rust
// src/bot/mod.rs
//! Your bot: one `System` per file in this folder, listed in `ALL`.

pub mod state;

mod harvesters;

use crate::prelude::*;

/// Execution order for every tick. Earlier systems push their intents first.
pub const ALL: &[&dyn System] = &[&harvesters::Harvesters];

/// The systems to run this tick: for now all of `ALL`.
pub fn systems(_state: &BotState, _world: &World) -> Vec<&'static dyn System> {
    ALL.to_vec()
}

// ---- The game's memory: leave it as it is (docs/reference.md).
pub const STATE_SEGMENT: u8 = 0;
pub const LOAD_MEMORY: bool = false;

pub fn load_segments(_state: &BotState, _world: &World) -> Vec<u8> {
    vec![]
}
```

`mod harvesters;` tells Rust to compile the new file. `ALL` is the list of systems that run every
tick, in the order they are written. The rest was already there: `systems` picks which systems of
`ALL` run in each tick (for now all of them, we change it in example 04), `pub mod state;` is the
bot's memory, which example 02 uses, and the last lines are the settings of the game's memory,
which the examples leave as they are.

## Step 3: test with `cargo test`

In the terminal, inside the project folder:

```powershell
cargo test
```

Among the lines you must see:

```text
test bot::harvesters::tests::empty_creep_harvests_the_closest_source ... ok
```

and at the end `test result: ok.` with `0 failed`. If you see an error instead, look at
[If it does not work](#if-it-does-not-work).

## Step 4: upload the bot and watch it work

```powershell
npm run deploy -- --server mmo
```

(or your server). In the game, open the console and look at the room:

1. a few `startup deferred...` lines show up, and then `WASM loaded...`;
2. as soon as the spawn has 200 energy, it creates a creep named `harvester-` followed by the
   tick number (it takes 9 ticks);
3. the creep goes to the source, harvests until it is full, then goes to the controller and
   upgrades it;
4. the other two creeps come slowly: the spawn refills by itself by 1 energy per tick, so it can
   create a creep about every 200 ticks.

The console also shows some `[intents]` lines with `ERR_TIRED`: they are normal. A creep with a
single `MOVE` part, when it carries energy, now and then has to stop for a tick.

## Step 5: print something to the console

In `src/bot/harvesters.rs`, right after `let world = ctx.world;`, add:

```rust
if world.time.is_multiple_of(10) {
    log!("tick {}: {} creeps", world.time, world.creeps.len());
}
```

Upload the bot again with the same command as in step 4. Every 10 ticks the console shows a line
like this one:

```text
tick 1230: 3 creeps
```

`log!` builds the text like `format!`: every `{}` is replaced by the next value, here the tick
number and the number of creeps. Try changing the text and uploading again: `log!` is the
simplest way to see what the bot is doing.

---

## If it does not work

### `cargo test` errors

| What you see | What it means | What to do |
|---|---|---|
| `cannot find ... in this scope` | Rust cannot find a name | check that you also copied the `use` lines at the top of the file, and that you spelled the name right |
| `file not found for module` | `mod.rs` names a file that does not exist | check the name and the folder of the file: it must be `src/bot/harvesters.rs` |
| `expected ...` with a line shown | a bracket, a brace or a `;` is missing or extra | compare that line with the file of step 1 |
| `test ... FAILED` | the code compiles, but the test gives a different result than expected | read the two values printed under `assertion` (`left` and `right`): what came out and what was expected |

### In the game

| What you see | What it means | What to do |
|---|---|---|
| only `startup deferred...` for many ticks | the starter waits until it has 1500 CPU in reserve (bucket) | wait: it unlocks by itself |
| `WASM loaded`, but nothing happens | the system does not run, or the spawn does not have 200 energy yet | check `ALL` in `mod.rs`; look at the spawn's energy in the game |
| `moveTo(...) returned ERR_TIRED` | the creep is tired: with a single `MOVE` part, when it carries energy it has to stop for a tick now and then | nothing, it is normal |
| `harvest(...) returned ERR_NOT_ENOUGH_ENERGY / RESOURCES / EXTENSIONS` | the source is empty | nothing: it refills by itself |
| `returned ERR_NOT_IN_RANGE` | the order was sent with the creep too far away | check the distance conditions, `is_near_to` and `in_range_to` |
| `ERROR: Rust panic at src\bot\harvesters.rs:...` | the Rust code stopped at that line | read the reason under the message; the bot restarts by itself the next tick |

How to read an `[intents]` line:

```text
creeps[0] [creep harvester-1200].moveTo([source #5bbc...], {range: 1}) returned ERR_TIRED
```

- `creeps[0]` is the reference you used in Rust: `Section::Creeps.at(0)`;
- `[creep harvester-1200]` is the creep that was in that position;
- `.moveTo(...)` is the game function that was called, with its arguments;
- `returned ERR_TIRED` is the error the game returned: what the codes mean is in
  [00 · Basic concepts](00-concepts.md#order-errors).

If there are too many `[intents]` lines, set `LOG_FAILED_INTENTS = false` in `js_src/bridge.js`.

---

## Summary

Now your bot creates its own creeps and upgrades the controller by itself.

- A system is a `struct` with `impl System`, and its `run` function runs every tick.
- To make it run, add it to the `ALL` list in `src/bot/mod.rs`, with `mod file_name;`.
- You read from `ctx.world`; you act with `ctx.out.push(...)` and the action functions
  (`creep::harvest`, `spawn::spawn_creep`...).
- `Section::Creeps.at(i)` points at element `i` of a list, and is valid only in this tick.
- When a value may be missing, Rust uses `Option` (`Some` or `None`); `if let` and
  `let ... else` handle it.
- `log!` prints to the console.

In the next example the bot learns to remember: [02 · State and roles](02-state-and-roles.md).
