# 03 · Workers with a state machine

## What you get

At the end of this example:

- every worker remembers **what it is doing**: nothing, harvesting from one specific source, or
  upgrading the controller;
- every worker picks a source and sticks with it until it is full, even if in the meantime the
  order of the snapshot lists changes;
- a new system, `Workers`, takes the place of `Harvesters`.

You will also learn to add a field to the memory without losing the one already saved, and to
find an object again from its `id`.

## Before you start

- You have finished [example 02](02-state-and-roles.md) and it works.

## Why you need it

`Harvesters` decides everything from scratch every tick, looking only at where the creep is. For
a simple bot that is fine, but it has limits:

- every tick it picks the closest source again: you cannot, for example, send two workers to
  one source and two to another;
- every new rule has to work out from the position what the creep was doing, and the conditions
  get more and more complicated.

The classic solution is a **state machine**: the creep is always in one precise state (its
**task**), and it moves from one state to another only when something happens.

| Task | What it does | When it changes |
|---|---|---|
| `Idle` | nothing | if it is empty it moves to `Harvest`, if it has energy it moves to `Upgrade` |
| `Harvest` | goes to **its** source and harvests | when it is full it moves to `Upgrade`; if the source is not visible anymore, it goes back to `Idle` |
| `Upgrade` | goes to the controller and upgrades it | when it is empty it moves to `Harvest` |

```text
            empty                     full
   Idle  ───────────►  Harvest  ───────────►  Upgrade
                          ▲                       │
                          └─────── empty ─────────┘
```

The task goes in the memory, because it must last from one tick to the next.

---

## The code, piece by piece

### 1. The task in the memory

In `src/bot/state.rs` we add a new type, `Task`:

```rust
/// What a worker is doing.
/// The source is kept by id: snapshot indexes change from one tick to the next.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Task {
    #[default]
    Idle,
    Harvest {
        source_id: String,
    },
    Upgrade,
}
```

`Task` is an `enum`, like `Role` in example 02, with something new: a variant can **hold data**.
`Harvest` holds `source_id`, the `id` of the chosen source. Why the `id` and not the position in the
list? Because positions change from one tick to the next, while the `id` of an object never changes.
The default task is `Idle`.

Then we add the `task` field to `CreepMem`, and update `new`:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreepMem {
    pub role: Role,
    /// Added after the first version: `default` lets the state saved before load.
    #[serde(default)]
    pub task: Task,
}

impl CreepMem {
    pub fn new(role: Role) -> Self {
        Self {
            role,
            task: Task::default(),
        }
    }
}
```

The new `task` field needs `#[serde(default)]` above it. The memory saved by example 02 looks like
this: `{"creeps":{"worker-1-0":{"role":"Worker"}}}`, with no `task`. Thanks to `#[serde(default)]`
it still loads, and every creep gets the default task, `Idle`. Without it the loading would fail:
the console would show `BotState: segment 0 could not be loaded...` and the bot would start again
with an empty memory. `new` now also sets the task, and since it is the only place that builds a
`CreepMem`, the code of `Bookkeeping` and `Spawns` does not change.

### 2. Finding a source from its id

The `Workers` system starts, in the new file `src/bot/workers.rs`:

```rust
let world = ctx.world;
// source id -> index in this tick's snapshot
let source_index: HashMap<&str, usize> = world
    .sources
    .iter()
    .enumerate()
    .map(|(i, s)| (s.id, i))
    .collect();
```

The memory holds the `id` of the source, but to give an order the bot needs its position in this
tick's list (`Section::Sources.at(position)`). So, at the start of every tick, the system goes
through the sources of the snapshot and builds a dictionary from `id` to position. Then
`source_index.get("5bbc...")` gives the position of the source with that `id`, or `None` if it is
not in this tick's snapshot, for example because its room is no longer visible.

### 3. Picking the workers

```rust
for (i, c) in world.creeps.iter().enumerate() {
    let me = Section::Creeps.at(i);
    if c.spawning || ctx.out.is_busy(&me) {
        continue;
    }
    let Some(mem) = ctx.state.creeps.get_mut(c.name) else {
        continue;
    };
    if mem.role != Role::Worker {
        continue;
    }
    // ... points 4 and 5
}
```

The loop skips the creeps that are being born, those without memory and those that are not workers.
It also skips the creeps that an earlier system has already given an order to (`ctx.out.is_busy`):
nobody does it yet, but in example 04 it will be needed. `get_mut` gives the memory of the creep in
a form that can be changed (`get` is only for reading it), because the next point updates its task.

### 4. Updating the task

```rust
// 1. update the task
let empty = c.energy_used == 0;
let full = c.energy_free == 0;
mem.task = match &mem.task {
    Task::Harvest { .. } if full => Task::Upgrade,
    Task::Idle | Task::Upgrade if empty => match closest(c.pos, &world.sources) {
        Some(s) => Task::Harvest {
            source_id: world.sources[s].id.to_owned(),
        },
        None => Task::Idle,
    },
    Task::Idle => Task::Upgrade,
    task => task.clone(),
};
```

Here the creep moves from one state to the next, as in the table at the start. A harvesting creep
that is full goes upgrading. An idle or upgrading creep that is empty picks the closest source and
starts harvesting it, remembering its `id` (`to_owned()` copies it into a `String` for the memory);
if there are no sources in the room, it stays `Idle`. An idle creep that is not empty has energy, so
it goes upgrading. In every other case the task stays the same. The result is saved in the memory.

Rust checks the arms of the `match` (the lines with `=>`) from top to bottom, and uses the first one
that matches. `|` means "or", an `if` after the case adds a condition, `{ .. }` means "whatever it
holds", and a plain name such as `task` matches anything: that is the last arm, "every other case".

### 5. Acting on the task

```rust
// 2. act on it
match &mem.task {
    Task::Idle => {}
    Task::Harvest { source_id } => match source_index.get(source_id.as_str()) {
        Some(&s) if c.pos.is_near_to(&world.sources[s].pos) => {
            ctx.out.push(creep::harvest(me, Section::Sources.at(s)));
        }
        Some(&s) => {
            let opts = [MoveToOpt::Range(1)];
            ctx.out
                .push(creep::move_to(me, Section::Sources.at(s), &opts));
        }
        // the source is not visible anymore: choose again next tick
        None => mem.task = Task::Idle,
    },
    Task::Upgrade => {
        if let Some(k) = closest(c.pos, &world.controllers) {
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
```

Now the creep does what its task says. An `Idle` creep does nothing. A harvesting creep looks up its
source in the dictionary of point 2: if it is next to it, it harvests; if it is far away, it walks
to it. If the source is not in this tick's snapshot (its room is no longer visible), the task goes
back to `Idle`, and the next tick the creep picks another source. An upgrading creep does what it
did in example 01.

### 6. The tests

They are in the complete file, below. The first one is the most interesting:
`a_worker_keeps_its_source_when_the_snapshot_order_changes`.

- Tick 1: the sources are in the order `[near, far]`. The worker is empty and picks `near`, the
  closest. The test checks that the memory holds `Harvest { source_id: "near" }`.
- Tick 2: JS sends the sources in the opposite order, `[far, near]`. Now `near` is at position 1.
  The test checks that the order is "harvest from the source at position 1": the worker found
  its source again thanks to the `id`, even though the position changed.

The second test, `a_full_worker_goes_upgrading`, starts from a full worker that is harvesting
and checks that it moves to `Upgrade` and gives the `upgrade_controller` order.

---

## Put it in the project

### Step 1: the memory

Replace all the content of `src/bot/state.rs` with this:

```rust
// src/bot/state.rs
//! State that survives across ticks and global resets (see the rules in the starter's version).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BotState {
    /// What each creep must remember, by creep name.
    pub creeps: HashMap<String, CreepMem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreepMem {
    pub role: Role,
    /// Added after the first version: `default` lets the state saved before load.
    #[serde(default)]
    pub task: Task,
}

impl CreepMem {
    pub fn new(role: Role) -> Self {
        Self {
            role,
            task: Task::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    #[default]
    Worker,
    Defender,
}

impl Role {
    pub const ALL: [Role; 2] = [Role::Worker, Role::Defender];

    /// Creep names start with it: "worker-1234-0".
    pub fn prefix(self) -> &'static str {
        match self {
            Role::Worker => "worker",
            Role::Defender => "defender",
        }
    }

    /// The role written at the start of a creep name, if any.
    pub fn from_name(name: &str) -> Option<Role> {
        let prefix = name.split('-').next()?;
        Role::ALL.into_iter().find(|r| r.prefix() == prefix)
    }
}

/// What a worker is doing.
/// The source is kept by id: snapshot indexes change from one tick to the next.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Task {
    #[default]
    Idle,
    Harvest {
        source_id: String,
    },
    Upgrade,
}
```

### Step 2: the Workers system

Create `src/bot/workers.rs`:

```rust
// src/bot/workers.rs
use std::collections::HashMap;

use crate::bot::state::{Role, Task};
use crate::prelude::*;

/// Workers: harvest until full, then upgrade the controller until empty.
pub struct Workers;

impl System for Workers {
    fn run(&self, ctx: &mut Ctx) {
        let world = ctx.world;
        // source id -> index in this tick's snapshot
        let source_index: HashMap<&str, usize> = world
            .sources
            .iter()
            .enumerate()
            .map(|(i, s)| (s.id, i))
            .collect();

        for (i, c) in world.creeps.iter().enumerate() {
            let me = Section::Creeps.at(i);
            if c.spawning || ctx.out.is_busy(&me) {
                continue;
            }
            let Some(mem) = ctx.state.creeps.get_mut(c.name) else {
                continue;
            };
            if mem.role != Role::Worker {
                continue;
            }

            // 1. update the task
            let empty = c.energy_used == 0;
            let full = c.energy_free == 0;
            mem.task = match &mem.task {
                Task::Harvest { .. } if full => Task::Upgrade,
                Task::Idle | Task::Upgrade if empty => match closest(c.pos, &world.sources) {
                    Some(s) => Task::Harvest {
                        source_id: world.sources[s].id.to_owned(),
                    },
                    None => Task::Idle,
                },
                Task::Idle => Task::Upgrade,
                task => task.clone(),
            };

            // 2. act on it
            match &mem.task {
                Task::Idle => {}
                Task::Harvest { source_id } => match source_index.get(source_id.as_str()) {
                    Some(&s) if c.pos.is_near_to(&world.sources[s].pos) => {
                        ctx.out.push(creep::harvest(me, Section::Sources.at(s)));
                    }
                    Some(&s) => {
                        let opts = [MoveToOpt::Range(1)];
                        ctx.out
                            .push(creep::move_to(me, Section::Sources.at(s), &opts));
                    }
                    // the source is not visible anymore: choose again next tick
                    None => mem.task = Task::Idle,
                },
                Task::Upgrade => {
                    if let Some(k) = closest(c.pos, &world.controllers) {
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bot::state::CreepMem;

    fn worker(x: u32, y: u32, used: u32, free: u32) -> Creep<'static> {
        Creep {
            name: "w",
            pos: Pos::new(x, y, "W1N1"),
            energy_used: used,
            energy_free: free,
            spawning: false,
        }
    }

    fn worker_state(task: Task) -> BotState {
        let mut state = BotState::default();
        state.creeps.insert(
            "w".into(),
            CreepMem {
                role: Role::Worker,
                task,
            },
        );
        state
    }

    #[test]
    fn a_worker_keeps_its_source_when_the_snapshot_order_changes() {
        let near = Source {
            id: "near",
            pos: Pos::new(12, 12, "W1N1"),
        };
        let far = Source {
            id: "far",
            pos: Pos::new(40, 40, "W1N1"),
        };
        let mut state = worker_state(Task::Idle);

        let tick1 = World {
            creeps: vec![worker(10, 10, 0, 50)],
            sources: vec![near.clone(), far.clone()],
            ..Default::default()
        };
        run(&[&Workers], &tick1, &mut state);
        assert_eq!(
            state.creeps["w"].task,
            Task::Harvest {
                source_id: "near".into()
            }
        );

        // next tick JS lists the sources in the other order: the id still finds "near"
        let tick2 = World {
            creeps: vec![worker(11, 11, 10, 40)],
            sources: vec![far, near],
            ..Default::default()
        };
        let out = run(&[&Workers], &tick2, &mut state);
        assert_eq!(
            out,
            vec![creep::harvest(
                Section::Creeps.at(0),
                Section::Sources.at(1)
            )]
        );
    }

    #[test]
    fn a_full_worker_goes_upgrading() {
        let mut state = worker_state(Task::Harvest {
            source_id: "s".into(),
        });
        let world = World {
            creeps: vec![worker(38, 38, 50, 0)],
            sources: vec![Source {
                id: "s",
                pos: Pos::new(20, 20, "W1N1"),
            }],
            controllers: vec![Controller {
                id: "c",
                pos: Pos::new(40, 40, "W1N1"),
            }],
            ..Default::default()
        };
        let out = run(&[&Workers], &world, &mut state);
        assert_eq!(
            out,
            vec![creep::upgrade_controller(
                Section::Creeps.at(0),
                Section::Controllers.at(0)
            )]
        );
        assert_eq!(state.creeps["w"].task, Task::Upgrade);
    }
}
```

### Step 3: Workers instead of Harvesters

Replace all the content of `src/bot/mod.rs` with this:

```rust
// src/bot/mod.rs
//! Your bot: one `System` per file in this folder, listed in `ALL`.

pub mod state;

mod bookkeeping;
mod spawns;
mod workers;

use crate::prelude::*;

/// Execution order for every tick. Earlier systems push their intents first.
pub const ALL: &[&dyn System] = &[
    &bookkeeping::Bookkeeping, // first: the others rely on state.creeps
    &spawns::Spawns,
    &workers::Workers,
];
```

Then **delete** the file `src/bot/harvesters.rs`: it is no longer needed, and `mod.rs` no
longer names it.

### Step 4: test and upload

1. `cargo test`: the two new tests of `workers` must pass. At the end `test result: ok.`
2. `npm run deploy -- --server mmo` (or your server).
3. In the game the behaviour looks the same as in example 02. The difference is in the memory:
   every worker now remembers its task and its source.

### Seeing the task of every worker

To check what every worker remembers, in point 4, right after `mem.task = match ... ;`, add:

```rust
if world.time.is_multiple_of(50) {
    log!("{}: {:?}", c.name, mem.task);
}
```

Every 50 ticks the console shows one line per worker, for example:

```text
worker-1234-0: Harvest { source_id: "5bbcaa9a9099fc012e6313e8" }
worker-1240-0: Upgrade
```

`{:?}` prints a value in its debug form: that is why `Task` has `Debug` in the `derive`.

---

## If it does not work

| What you see | What it means | What to do |
|---|---|---|
| `cargo test`: `missing field task in initializer of CreepMem` | somewhere a `CreepMem` is built with `CreepMem { role }` | use `CreepMem::new(role)` |
| `cargo test`: `file not found for module harvesters` | you deleted `harvesters.rs` but `mod.rs` is still the old one | replace `mod.rs` with the one of step 3 |
| in the console, after loading: `BotState: segment 0 could not be loaded...` | `#[serde(default)]` is missing above `task`, and the old memory does not load | add it. The memory has already started again empty, but Bookkeeping rebuilds the roles from the names |
| a worker stands still | it is `Idle`: there are no sources in its room, or it has energy but there is no controller of yours | check with the `log!` above |

## Summary

- A state machine: the creep has a task, and changes it only when something happens (full, empty, source gone).
- The memory holds `id`s, never positions in the lists. To find an object again, look up its
  `id` in the tick's snapshot (here with the `source_index` dictionary).
- A new field in the memory needs `#[serde(default)]`, so the memory saved before still loads.
- `match` picks the first arm that matches; `|` joins several cases, `if` adds a condition,
  `{ .. }` ignores the content of a variant.
- If the object is not in the snapshot, you can also point at it with `ObjRef::id(id)`: JS looks
  it up with `Game.getObjectById`.

In the next example the bot learns to defend itself: [04 · Defense](04-defense.md).
