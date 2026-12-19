# 03 · Workers with a state machine

## What you get

In this example the workers learn to remember what they are doing. At the end:

- every worker remembers its **task**: nothing, harvesting from a specific source, or upgrading
  the controller;
- every worker picks a source and stays with it until it is full, even if in the meantime the
  order of the snapshot lists changes;
- a new system, `Workers`, takes the place of `Harvesters`.

`Harvesters` decides everything from scratch every tick, looking only at where the creep is. With
a task in memory, instead, the creep moves from one state to another only when something
happens: it is a **state machine**.

## Before you start

You have finished [example 02](02-state-and-roles.md) and it works.

## The plan

| Task | What it does | When it changes |
|---|---|---|
| `Idle` | nothing | if it is empty it moves to `Harvest`, if it has energy it moves to `Upgrade` |
| `Harvest` | goes to **its** source and harvests | when it is full it moves to `Upgrade`; if the source is no longer visible, it goes back to `Idle` |
| `Upgrade` | goes to the controller and upgrades it | when it is empty it moves to `Harvest` |

```text
            empty                     full
   Idle  ───────────►  Harvest  ───────────►  Upgrade
                          ▲                       │
                          └─────── empty ─────────┘
```

---

## Step 1: the task in the memory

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

Compared with example 02 there are two new things. `Task` is the task: an `enum`, like `Role`,
but the `Harvest` variant holds a value, `source_id`, the `id` of the chosen source. We remember
the `id` and not the position in the list, because positions change from one tick to the next,
while the `id` of an object never changes.

Then `CreepMem` has the `task` field, with `#[serde(default)]` above it. The memory saved by
example 02 has no `task`: thanks to `#[serde(default)]` it loads anyway, and every creep gets the
default task, `Idle`. `new` now sets the task too, and since it is the only place that builds a
`CreepMem`, `Bookkeeping` and `Spawns` do not change.

## Step 2: the Workers system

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

At the start of every tick, `Workers` builds `source_index`, a dictionary from the `id` of every
source to its position in this tick's list: it is needed to give orders, which want
`Section::Sources.at(position)`. Then, for every worker, it does two things.

First it updates the task, as in the table of the plan. The `match` looks at its arms from top to
bottom and uses the first that fits: `|` means "or", an `if` after the case adds a condition, and
the last arm, `task`, covers all the other cases. When the creep goes to harvest, it picks the
closest source and remembers its `id`.

Then it acts according to the task: it harvests or walks to its source, found again with
`source_index`, or it upgrades the controller as in example 01. If the source is not in this
tick's snapshot, because its room is no longer visible, the task goes back to `Idle` and the next
tick the creep picks another one.

`ctx.out.is_busy(&me)` skips the creeps that an earlier system already gave an order to: none for
now, but it will be needed in example 04.

The first test runs two ticks with the sources in a different order, and checks that the worker
finds its own thanks to the `id`. The second checks that a full worker moves to `Upgrade`.

## Step 3: Workers instead of Harvesters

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

Then **delete** the file `src/bot/harvesters.rs`: it is no longer needed, and `mod.rs` no longer
names it.

## Step 4: test with `cargo test`

```powershell
cargo test
```

Among the lines there are the two new tests:

```text
test bot::workers::tests::a_full_worker_goes_upgrading ... ok
test bot::workers::tests::a_worker_keeps_its_source_when_the_snapshot_order_changes ... ok
```

and at the end `test result: ok.` with `0 failed`.

## Step 5: upload and watch

```powershell
npm run deploy -- --server mmo
```

(or your server). In the game the behavior looks the same as in example 02. The console does not
show `BotState: segment 0 could not be loaded`: the memory of example 02 loaded, thanks to
`#[serde(default)]`. The difference is in the memory: every worker now remembers its task and its
source. The next step shows it to you.

## Step 6: see the task of every worker

In `src/bot/workers.rs`, right after `mem.task = match ... ;`, that is after the `};` line that
closes that `match`, add:

```rust
if world.time.is_multiple_of(10) {
    log!("{}: {:?}", c.name, mem.task);
}
```

Upload the bot again. Every 10 ticks the console shows a line per worker, for example:

```text
worker-1234-0: Harvest { source_id: "5bbcaa9a9099fc012e6313e8" }
worker-1240-0: Upgrade
```

Watch a worker that harvests: it stays `Harvest`, with the same source, until it is full, then it
moves to `Upgrade`. `{:?}` prints a value in its debug form: that is why `Task` has `Debug` in
its `derive`.

When you have seen enough, remove these three lines: with many workers they fill the console.

---

## If it does not work

| What you see | What it means | What to do |
|---|---|---|
| `cargo test`: `missing field task in initializer of CreepMem` | somewhere a `CreepMem` is built with `CreepMem { role }` | use `CreepMem::new(role)` |
| `cargo test`: `file not found for module harvesters` | you deleted `harvesters.rs` but `mod.rs` is still the old one | replace `mod.rs` with the one of step 3 |
| in the console, after the upload: `BotState: segment 0 could not be loaded...` | `#[serde(default)]` is missing above `task`, and the old memory does not load | add it. The memory has already restarted empty, but Bookkeeping rebuilds the roles from the names |
| a worker stands still | it is `Idle`: there are no sources in its room, or it has energy but there is no controller of yours | check with the `log!` of step 6 |

## Summary

Now every worker knows what it is doing, and stays with its source.

- A state machine: the creep has a task, and changes it only when something happens (full,
  empty, source gone).
- The memory holds `id`s, never positions in the lists. To find an object again, look up its `id`
  in the tick's snapshot, here with the `source_index` dictionary.
- A new field in the memory wants `#[serde(default)]`, so the memory saved before still loads.
- `match` picks the first arm that fits; `|` joins several cases, `if` adds a condition,
  `{ .. }` ignores the content of a variant.

In the next example the bot learns to defend itself: [04 · Defense](04-defense.md).
