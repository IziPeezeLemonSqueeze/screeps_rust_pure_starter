# 02 · State and roles: remember who every creep is

## What you get

In this example we give the bot a memory. At the end:

- the bot has two kinds of creeps, that is two **roles**: **workers**, which harvest and upgrade
  the controller as in example 01, and **defenders**, which fight;
- the bot **remembers** the role of every creep from one tick to the next;
- a new system, `Spawns`, decides what to create: 4 workers per room, and a defender when enemies
  arrive. Bodies are bigger when the room has more energy.

For now defenders stand still: they fight in example 04.

The snapshot remembers nothing: for every creep it gives name, position and energy, not "this is
a defender", and at the end of the tick it is gone. What must last goes in `BotState`, in the file
`src/bot/state.rs`: we save the role of every creep there, with its name as the key. We also write
the role in the creep's name (`worker-1234-0`), so the bot can rebuild the memory if it is lost.

## Before you start

You have finished [example 01](01-first-bot.md) and it works.

## The plan

| Piece | File | What it does |
|---|---|---|
| the memory | `src/bot/state.rs` | for every creep name, remembers its role |
| `Bookkeeping` | `src/bot/bookkeeping.rs` | keeps the memory in order: removes dead creeps, adds the missing ones |
| `Spawns` | `src/bot/spawns.rs` | decides which role to create and with what body |
| `Harvesters`, changed | `src/bot/harvesters.rs` | no longer creates creeps (`Spawns` does it now) and commands only workers |

---

## Step 1: the memory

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
}

impl CreepMem {
    pub fn new(role: Role) -> Self {
        Self { role }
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
```

`BotState` is the whole memory of the bot. For now it has only `creeps`, a `HashMap`: a
dictionary that maps the name of every creep to its memory, a `CreepMem`. The keys are `String`,
texts that stay after the end of the tick; the names in `world` instead are valid only for the
tick. For now `CreepMem` remembers only the role, and it is always built with
`CreepMem::new(role)`: in example 03 we add a field, and only `new` will change.

`Role` is an `enum`: a type that can be only one of the listed choices, `Role::Worker` or
`Role::Defender`. `prefix` gives the word that starts the names of the creeps of that role, and
`from_name` does the opposite: from `"worker-1234-0"` it gets `Some(Role::Worker)`, from `"Bob"`
it gets `None`.

The `#[derive(...)]` lines give the types standard abilities. `Serialize` and `Deserialize` let
the starter save the memory as JSON and read it back. `#[serde(default)]` lets a memory saved
before you added a field load anyway: we use it in example 03.

## Step 2: Bookkeeping

Create `src/bot/bookkeeping.rs`:

```rust
// src/bot/bookkeeping.rs
use std::collections::HashSet;

use crate::bot::state::{CreepMem, Role};
use crate::prelude::*;

/// Keeps `state.creeps` in step with the creeps that exist.
/// First in `ALL`: every later system finds a `CreepMem` for every creep.
pub struct Bookkeeping;

impl System for Bookkeeping {
    fn run(&self, ctx: &mut Ctx) {
        let world = ctx.world;
        let creeps = &mut ctx.state.creeps;

        // Dead creeps. A creep ordered last tick is already in the snapshot (spawning).
        let alive: HashSet<&str> = world.creeps.iter().map(|c| c.name).collect();
        creeps.retain(|name, _| alive.contains(name.as_str()));

        // Creeps without memory: state lost after a VM restart, or a creep spawned by hand.
        // The name tells the role.
        for c in &world.creeps {
            creeps
                .entry(c.name.to_owned())
                .or_insert_with(|| CreepMem::new(Role::from_name(c.name).unwrap_or_default()));
        }
    }
}
```

`Bookkeeping` keeps the memory in order, and runs first: so the other systems find it ready.
First it removes the memory of dead creeps: `retain` keeps only the names that are in the
snapshot. A creep just ordered is already in the snapshot, with `spawning` true, so its memory
stays. Then it gives a memory to every creep that has none, with the role written in its name, or
`Worker` if the name has none. This happens after a restart, because the memory is saved every 10
ticks, or with a creep created by hand.

`CreepMem` and `Role` are your own types: the file takes them from `src/bot/state.rs` with
`use crate::bot::state::{CreepMem, Role};`.

## Step 3: Spawns

Create `src/bot/spawns.rs`:

```rust
// src/bot/spawns.rs
use std::collections::{HashMap, HashSet};

use crate::bot::state::{CreepMem, Role};
use crate::prelude::*;

const WORKERS_PER_ROOM: usize = 4;
const MAX_PARTS: usize = 50; // MAX_CREEP_SIZE

/// For each free spawn, picks the role its room needs most and spawns it.
pub struct Spawns;

impl System for Spawns {
    fn run(&self, ctx: &mut Ctx) {
        let world = ctx.world;

        // creeps per (room, role)
        let mut count: HashMap<(&str, Role), usize> = HashMap::new();
        for c in &world.creeps {
            if let Some(m) = ctx.state.creeps.get(c.name) {
                *count.entry((c.pos.room, m.role)).or_default() += 1;
            }
        }
        let under_attack: HashSet<&str> = world.hostiles.iter().map(|h| h.pos.room).collect();
        // energy already spent this tick, per room: spawns in the same room share it
        let mut spent: HashMap<&str, u32> = HashMap::new();

        for (i, sp) in world.spawns.iter().enumerate() {
            if sp.spawning {
                continue;
            }
            let room = sp.pos.room;
            let n = |role| count.get(&(room, role)).copied().unwrap_or(0);
            let role = if under_attack.contains(room) && n(Role::Defender) == 0 {
                Role::Defender
            } else if n(Role::Worker) < WORKERS_PER_ROOM {
                Role::Worker
            } else {
                continue;
            };

            let available = sp
                .energy_available
                .saturating_sub(spent.get(room).copied().unwrap_or(0));
            let body = body_for(role, available);
            if body.is_empty() {
                continue; // not enough energy yet: try again next tick
            }

            let name = format!("{}-{}-{}", role.prefix(), world.time, i);
            ctx.out
                .push(spawn::spawn_creep(Section::Spawns.at(i), &body, &name, &[]));
            ctx.state.creeps.insert(name, CreepMem::new(role));
            *count.entry((room, role)).or_default() += 1;
            *spent.entry(room).or_default() += body_cost(&body);
        }
    }
}

/// The role's unit of parts, repeated as many times as `budget` pays for.
pub fn body_for(role: Role, budget: u32) -> Vec<Part> {
    let unit: &[Part] = match role {
        Role::Worker => &[Part::Work, Part::Carry, Part::Move],
        Role::Defender => &[Part::Attack, Part::Move],
    };
    let repeats = (budget / body_cost(unit)) as usize;
    unit.repeat(repeats.min(MAX_PARTS / unit.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spawn_with(available: u32, capacity: u32) -> Spawn<'static> {
        Spawn {
            name: "Spawn1",
            pos: Pos::new(25, 25, "W1N1"),
            energy_available: available,
            energy_capacity: capacity,
            spawning: false,
        }
    }

    #[test]
    fn body_grows_with_the_budget() {
        assert_eq!(body_for(Role::Worker, 450).len(), 6);
        assert_eq!(body_for(Role::Worker, 100_000).len(), 48);
        assert!(body_for(Role::Worker, 150).is_empty());
    }

    #[test]
    fn first_worker_uses_the_energy_there_is() {
        let world = World {
            time: 77,
            spawns: vec![spawn_with(300, 800)],
            ..Default::default()
        };
        let mut state = BotState::default();
        let out = run(&[&Spawns], &world, &mut state);
        let body = [Part::Work, Part::Carry, Part::Move];
        assert_eq!(
            out,
            vec![spawn::spawn_creep(
                Section::Spawns.at(0),
                &body,
                "worker-77-0",
                &[]
            )]
        );
        assert_eq!(state.creeps["worker-77-0"].role, Role::Worker);
    }

    #[test]
    fn two_spawns_do_not_spend_the_same_energy() {
        let world = World {
            spawns: vec![spawn_with(300, 300), spawn_with(300, 300)],
            ..Default::default()
        };
        assert_eq!(run(&[&Spawns], &world, &mut BotState::default()).len(), 1);
    }

    #[test]
    fn hostiles_call_a_defender_first() {
        let world = World {
            time: 5,
            spawns: vec![spawn_with(260, 260)],
            hostiles: vec![Hostile {
                id: "h",
                pos: Pos::new(9, 9, "W1N1"),
                hits: 100,
            }],
            ..Default::default()
        };
        let mut state = BotState::default();
        run(&[&Spawns], &world, &mut state);
        assert_eq!(state.creeps["defender-5-0"].role, Role::Defender);
    }
}
```

For every free spawn, `Spawns` picks the role its room needs: a defender if there are enemies and
no defender, otherwise a worker if there are fewer than 4, otherwise nothing. To decide, it first
counts the creeps of every room and role, in a dictionary whose key is the pair (room, role).

The body is built by `body_for`. It repeats the role's unit, `[WORK, CARRY, MOVE]` for the worker
(200 energy) and `[ATTACK, MOVE]` for the defender (130), as many times as the room's energy can
pay, up to the game's limit of 50 parts. It uses the energy there is now, without waiting for the
room to be full: in these examples no creep fills the extensions. Spawns in the same room use the
same energy, and `spent` keeps track of what was already spent in this tick.

Together with the order, `Spawns` saves the role in the memory right away, under the new creep's
name: role, tick and position of the spawn, for example `worker-1234-0`. The next tick the creep
is in the snapshot, and Bookkeeping finds its memory already there.

The four tests check the bodies, the first worker, two spawns in the same room and the defender
when an enemy arrives. `assert!(condition)` fails if the condition is false.

## Step 4: Harvesters for workers only

Replace all the content of `src/bot/harvesters.rs` with this:

```rust
// src/bot/harvesters.rs
//! Example 01 for workers only: spawning moved to `Spawns`.

use crate::bot::state::Role;
use crate::prelude::*;

pub struct Harvesters;

impl System for Harvesters {
    fn run(&self, ctx: &mut Ctx) {
        let world = ctx.world;
        for (i, c) in world.creeps.iter().enumerate() {
            if c.spawning {
                continue; // it exists, but cannot act yet
            }
            if ctx.state.creeps.get(c.name).map(|m| m.role) != Some(Role::Worker) {
                continue; // other roles have their own systems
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
    use crate::bot::state::CreepMem;

    #[test]
    fn empty_worker_harvests_the_closest_source() {
        let world = World {
            creeps: vec![Creep {
                name: "h",
                pos: Pos::new(10, 10, "W1N1"),
                energy_used: 0,
                energy_free: 50,
                spawning: false,
            }],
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
        let mut state = BotState::default();
        state.creeps.insert("h".into(), CreepMem::new(Role::Worker));
        let out = run(&[&Harvesters], &world, &mut state);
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

Compared with example 01, `Harvesters` no longer creates creeps, because `Spawns` does it now,
and it skips every creep that is not a worker: it reads its role from the memory with
`ctx.state.creeps.get(c.name)`. The test changes too: the fake creep has the `Worker` role in the
memory. `"h".into()` turns the text `"h"` into a `String`.

## Step 5: the order of the systems

Replace all the content of `src/bot/mod.rs` with this:

```rust
// src/bot/mod.rs
//! Your bot: one `System` per file in this folder, listed in `ALL`.

pub mod state;

mod bookkeeping;
mod harvesters;
mod spawns;

use crate::prelude::*;

/// Execution order for every tick. Earlier systems push their intents first.
pub const ALL: &[&dyn System] = &[
    &bookkeeping::Bookkeeping, // first: the others rely on state.creeps
    &spawns::Spawns,
    &harvesters::Harvesters,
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

The order matters: `Bookkeeping` first, so the others find the memory already in order.

## Step 6: test with `cargo test`

```powershell
cargo test
```

Among the lines there are the new tests (the order of the lines may change):

```text
test bot::harvesters::tests::empty_worker_harvests_the_closest_source ... ok
test bot::spawns::tests::body_grows_with_the_budget ... ok
test bot::spawns::tests::first_worker_uses_the_energy_there_is ... ok
test bot::spawns::tests::hostiles_call_a_defender_first ... ok
test bot::spawns::tests::two_spawns_do_not_spend_the_same_energy ... ok
```

and at the end `test result: ok.` with `0 failed`.

## Step 7: upload and watch

```powershell
npm run deploy -- --server mmo
```

(or your server). In the game:

- the new creeps are named `worker-` followed by the tick and a number, for example
  `worker-1300-0`, until there are 4 workers in the room;
- the creeps of example 01, `harvester-...`, keep working: their names have no role, so
  Bookkeeping marks them as workers, the default role, and they count among the 4;
- click a new worker: it has 3 parts, `WORK`, `CARRY` and `MOVE`. `Spawns` creates it as soon as
  the room has 200 energy, and in these examples the energy comes only from the spawn, which
  refills by itself. A bigger body comes when the room has more energy, for example with full
  extensions.

---

## If it does not work

| What you see | What it means | What to do |
|---|---|---|
| `cargo test` says `unresolved import` or `cannot find` for `CreepMem` or `Role` | `src/bot/state.rs` was not replaced, or a piece is missing | copy step 1 again |
| warnings such as `unused import` or `constant MAX_CREEPS is never used` | a piece of example 01 is left in `harvesters.rs` | replace the whole file with the one of step 4 |
| in the game `harvester-...` creeps are still born | `harvesters.rs` is still the one of example 01, which creates creeps on its own | replace the whole file with the one of step 4 |
| in the game the creeps stand still | `Harvesters` does not recognize them as workers | check that `Bookkeeping` is in `ALL`, before the others |
| `BotState: segment 0 could not be loaded...` | the saved memory no longer fits `BotState`, for example because you changed the type of a field | nothing: the bot restarts with an empty memory, and Bookkeeping rebuilds the roles from the names |
| `spawnCreep(...) returned ERR_NAME_EXISTS` | a creep with that name already exists | it happens only if you create creeps by hand with names like `worker-1234-0` |

## Summary

Now your bot remembers who every creep is, and decides by itself what to create.

- What must last more than one tick goes in `BotState`, with names or `id`s as keys.
- `HashMap` is a key → value dictionary; `HashSet` is a set without duplicates.
- `enum` is a type that can be only one of a few choices; `match` picks based on the value.
- `#[derive(...)]` adds standard abilities to a type; `Serialize` and `Deserialize` are needed to
  save it.
- The order in `ALL` matters: whoever prepares data for the others goes first.

The rules for the memory (stable keys, a default for every field, at most 100 KB) are in the
[reference](../../reference.md#botstate-ctxstate).

In the next example the worker learns to remember what it is doing too:
[03 · State machine](03-state-machine.md).
