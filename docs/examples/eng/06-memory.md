# 06 · Memory: a segment and `Memory`

## What you get

In this example we add two things to the bot:

- **statistics** that stay even when you upload the code again: how many ticks the bot has
  counted, and the most creeps it had at the same time. We keep them in a **memory segment**, one
  of the 100 memory spaces of 100 KB that the game gives every player;
- a way to **talk to the bot from the game console**: type `Memory.say = "hello"` and all your
  creeps say "hello". For this we use `Memory`, the memory that bots written in JavaScript use.

We do it in two parts. At the end of each one you upload the bot and see the result in the game.

## Before you start

You have finished [example 04](04-defense.md) and it works. Example 05 is not needed.

---

## Part 1: statistics in a segment

### Step 1: create the Statistics system

Create `src/bot/statistics.rs`:

```rust
// src/bot/statistics.rs
use serde::{Deserialize, Serialize};

use crate::prelude::*;

/// The memory segment of the statistics: `load_segments` (mod.rs) loads it.
pub const SEGMENT: u8 = 1;

/// What the segment holds, as JSON.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    pub ticks: u32,
    pub most_creeps: usize,
}

/// Counts the ticks and the most creeps seen together, in segment `SEGMENT`.
pub struct Statistics;

impl System for Statistics {
    fn run(&self, ctx: &mut Ctx) {
        if let Some(seg) = ctx.segments.get_mut(SEGMENT) {
            let mut stats: Stats = seg.read().unwrap_or_default();
            stats.ticks += 1;
            stats.most_creeps = stats.most_creeps.max(ctx.world.creeps.len());
            seg.save(&stats);
            if ctx.world.time.is_multiple_of(10) {
                log!(
                    "stats: {} ticks, at most {} creeps",
                    stats.ticks,
                    stats.most_creeps
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_in_the_segment() {
        let world = World {
            creeps: vec![
                Creep {
                    name: "a",
                    ..Default::default()
                },
                Creep {
                    name: "b",
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let mut storage =
            Storage::default().with_segment(SEGMENT, r#"{"ticks":4,"most_creeps":1}"#);
        run_with(
            &[&Statistics],
            &world,
            &mut BotState::default(),
            &mut storage,
        );
        assert_eq!(
            storage.take_segment_saves(),
            vec![(SEGMENT, r#"{"ticks":5,"most_creeps":2}"#.to_string())]
        );
    }

    #[test]
    fn waits_for_the_segment() {
        let mut storage = Storage::default();
        run_with(
            &[&Statistics],
            &World::default(),
            &mut BotState::default(),
            &mut storage,
        );
        assert!(storage.take_segment_saves().is_empty());
    }
}
```

`SEGMENT` is the number of the segment we use: 1, because 0 is already used by `BotState`.
`Stats` is what we keep in it, saved as JSON. Every tick the system takes the segment with
`ctx.segments.get_mut`, reads it with `read`, counts the tick, updates the most creeps and writes
it back with `save`. The first time the segment is empty: `read` finds nothing and
`unwrap_or_default` starts from zero. Every 10 ticks the system prints the numbers in the console.

The two tests at the bottom use `run_with` instead of `run`, with a `Storage`: a fake memory,
holding the segments you want. The first checks that the system counts, the second that it does
nothing when the segment is not there.

### Step 2: ask the game for the segment

Replace the whole content of `src/bot/mod.rs` with this:

```rust
// src/bot/mod.rs
//! Your bot: one `System` per file in this folder, listed in `ALL`.

pub mod state;

mod bookkeeping;
mod defenders;
mod spawns;
mod statistics;
mod towers;
mod workers;

use crate::prelude::*;

/// Execution order for every tick. Earlier systems push their intents first.
pub const ALL: &[&dyn System] = &[
    &bookkeeping::Bookkeeping, // first: the others rely on state.creeps
    &spawns::Spawns,
    &towers::Towers,
    &defenders::Defenders,
    &workers::Workers,
    &statistics::Statistics,
];

/// The systems to run this tick: without enemies, Towers and Defenders would do nothing.
pub fn systems(_state: &BotState, world: &World) -> Vec<&'static dyn System> {
    if world.hostiles.is_empty() {
        return vec![
            &bookkeeping::Bookkeeping,
            &spawns::Spawns,
            &workers::Workers,
            &statistics::Statistics,
        ];
    }
    log!("enemies in sight: {}", world.hostiles.len());
    ALL.to_vec()
}

// ---- The game's memory: example 06 uses it.
pub const STATE_SEGMENT: u8 = 0;
pub const LOAD_MEMORY: bool = false;

pub fn load_segments(_state: &BotState, _world: &World) -> Vec<u8> {
    vec![statistics::SEGMENT]
}
```

Compared with example 04, two things change: `Statistics` is at the end of `ALL` and of the list
without enemies of `systems`, and `load_segments` returns `vec![statistics::SEGMENT]`. It is the
list of the segments the game must load: the starter asks for it every tick, and the game loads the
segments for the next tick. So on the first tick the system does not find the segment and does
nothing.

### Step 3: test with `cargo test`

```powershell
cargo test
```

Among the lines there are the two new tests:

```text
test bot::statistics::tests::counts_in_the_segment ... ok
test bot::statistics::tests::waits_for_the_segment ... ok
```

and at the end there must be `test result: ok.` with `0 failed`.

### Step 4: upload and watch the console

```powershell
npm run deploy -- --server mmo
```

(or your server). Open the game console. Within about ten ticks a line like this appears, then a
new one every 10 ticks:

```text
stats: 8 ticks, at most 3 creeps
```

The first number grows by 10 on every line. The second grows only when you have more creeps than
ever.

### Step 5: upload the code again

Upload again, with the same command, and look at the next line: the count **does not start again
from zero**, it goes on from where it was. The data is in the segment, that is in the game, not in
the bot: that is why it survives when the bot restarts.

---

## Part 2: a message from the console with `Memory`

### Step 6: create the Messages system

Create `src/bot/messages.rs`:

```rust
// src/bot/messages.rs
use serde_json::{Map, Value};

use crate::prelude::*;

/// Type `Memory.say = "hello"` in the game console: every creep says it, once.
pub struct Messages;

impl System for Messages {
    fn run(&self, ctx: &mut Ctx) {
        let mut memory: Map<String, Value> = ctx.memory.read().unwrap_or_default();
        if let Some(Value::String(text)) = memory.remove("say") {
            for (i, c) in ctx.world.creeps.iter().enumerate() {
                if !c.spawning {
                    ctx.out
                        .push(creep::say(Section::Creeps.at(i), &text, Some(true)));
                }
            }
            ctx.memory.save(&memory);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creeps_say_the_message_once() {
        let world = World {
            creeps: vec![Creep {
                name: "a",
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut storage = Storage::default().with_memory(r#"{"creeps":{},"say":"hello"}"#);
        let out = run_with(&[&Messages], &world, &mut BotState::default(), &mut storage);
        assert_eq!(
            out,
            vec![creep::say(Section::Creeps.at(0), "hello", Some(true))]
        );
        assert_eq!(
            storage.take_memory_save().as_deref(),
            Some(r#"{"creeps":{}}"#)
        );
    }

    #[test]
    fn no_message_no_change() {
        let mut storage = Storage::default().with_memory(r#"{"creeps":{}}"#);
        let out = run_with(
            &[&Messages],
            &World::default(),
            &mut BotState::default(),
            &mut storage,
        );
        assert!(out.is_empty());
        assert_eq!(storage.take_memory_save(), None);
    }
}
```

`Memory` is a JSON object with keys and values, like `{"creeps": {...}, "say": "hello"}`. The
system reads all of it as a `Map<String, Value>`, a map of `serde_json` that holds any key. If
there is a `say` key with a text, it takes it out of the map, makes every creep that is not being
born say the text, and saves the map: so `say` disappears from `Memory` and the message is said
only once. `Some(true)` makes the message visible to the other players too.

`save` writes **all** of `Memory` again. That is why the system reads all the keys and puts them
all back, except `say`: the others, like `Memory.creeps`, stay as they were.

The two tests put a fake `Memory` in a `Storage`. With `say`, the creep must say it and `Memory`
must be saved without `say`; without `say`, nothing must happen.

### Step 7: turn on `Memory`

Replace the whole content of `src/bot/mod.rs` again:

```rust
// src/bot/mod.rs
//! Your bot: one `System` per file in this folder, listed in `ALL`.

pub mod state;

mod bookkeeping;
mod defenders;
mod messages;
mod spawns;
mod statistics;
mod towers;
mod workers;

use crate::prelude::*;

/// Execution order for every tick. Earlier systems push their intents first.
pub const ALL: &[&dyn System] = &[
    &bookkeeping::Bookkeeping, // first: the others rely on state.creeps
    &spawns::Spawns,
    &towers::Towers,
    &defenders::Defenders,
    &workers::Workers,
    &statistics::Statistics,
    &messages::Messages,
];

/// The systems to run this tick: without enemies, Towers and Defenders would do nothing.
pub fn systems(_state: &BotState, world: &World) -> Vec<&'static dyn System> {
    if world.hostiles.is_empty() {
        return vec![
            &bookkeeping::Bookkeeping,
            &spawns::Spawns,
            &workers::Workers,
            &statistics::Statistics,
            &messages::Messages,
        ];
    }
    log!("enemies in sight: {}", world.hostiles.len());
    ALL.to_vec()
}

// ---- The game's memory: example 06 uses it.
pub const STATE_SEGMENT: u8 = 0;
pub const LOAD_MEMORY: bool = true;

pub fn load_segments(_state: &BotState, _world: &World) -> Vec<u8> {
    vec![statistics::SEGMENT]
}
```

Compared with step 2, two things change: `Messages` is at the end of `ALL` and of the list without
enemies of `systems`, and `LOAD_MEMORY` is `true`. The starter keeps `Memory` off until you turn it
on, because reading it costs CPU: while it is off, `ctx.memory.read()` always gives `None`.

### Step 8: test and talk to the bot

1. `cargo test`: among the results there are `creeps_say_the_message_once` and
   `no_message_no_change`, and at the end `test result: ok.`
2. `npm run deploy -- --server mmo` (or your server).
3. In the game console type `Memory.say = "hello"`. A tick or two later, a speech bubble with
   "hello" appears above every creep. The game shows at most 10 characters.
4. Now type `Memory.say` in the console: it answers `undefined`, because the bot took the message
   away.
5. Try another word: every time you set `Memory.say`, the creeps say it once.

---

## If it does not work

| What you see | What it means | What to do |
|---|---|---|
| `stats:` never appears | segment 1 is not loaded, or `Statistics` does not run | check that `mod.rs` is the one of step 2: `load_segments` must return `vec![statistics::SEGMENT]`, and `Statistics` must be in `ALL` and in the list without enemies of `systems` |
| the creeps say nothing, and `Memory.say` stays there | the bot does not read `Memory`: `LOAD_MEMORY` is still `false`, or `Messages` is not in `ALL` or in the list without enemies of `systems` | check that `mod.rs` is the one of step 7 |
| the console answers `ReferenceError: hello is not defined` | you wrote the text without quotes | write `Memory.say = "hello"`, with the quotes |
| one creep says nothing | it is being born | that is normal: it will say the next message |

## Summary

Now your bot remembers its statistics even when you upload it again, and listens to you from the
console.

- `load_segments`, in `src/bot/mod.rs`, tells the game which segments to load. A segment arrives
  the next tick, and in a system you take it with `ctx.segments.get_mut(number)`.
- `read` turns the JSON of the segment into your type, `save` writes it back at the end of the
  tick.
- `Memory` is turned on with `LOAD_MEMORY = true` and used with `ctx.memory.read()` and
  `ctx.memory.save(...)`. `save` writes all of it again: read it as a `Map<String, Value>` so you
  do not lose the other keys.
- In the tests, `run_with` and `Storage` give the systems the segments and the `Memory` you want.

When to use `BotState`, a segment or `Memory`, and all the limits (how many segments, how much
space): [Memory in the reference](../../reference.md#memory).
