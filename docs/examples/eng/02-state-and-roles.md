# 02 · State and roles: remembering who each creep is

## What you get

At the end of this example:

- the bot has two kinds of creeps, that is two **roles**: **workers**, which harvest and upgrade
  the controller as in example 01, and **defenders**, which fight;
- the bot **remembers** the role of every creep from one tick to the next;
- a new system, `Spawns`, decides what to make: 4 workers per room, and a defender when
  enemies arrive; bodies are bigger when the room has more energy.

For now the defenders stand still: they learn to fight in example 04.

## Before you start

- You have finished [example 01](01-first-bot.md) and it works.

## The problem: the snapshot remembers nothing

For every creep, `world.creeps` gives name, position and energy. It does not say "this is a
defender", and at the end of the tick everything is forgotten.

To remember things between ticks there is `BotState`, in the file `src/bot/state.rs`
(see [00 · Basic concepts](00-concepts.md), "BotState: the memory"). We will store the role of
every creep in it, using its name as the key.

As an extra safety net, we also write the role in the creep's name: `worker-1234-0`,
`defender-1300-0`. So, if the memory is lost, the bot can rebuild it by reading the names.

## The plan

| Piece | File | What it does |
|---|---|---|
| the memory | `src/bot/state.rs` | for every creep name, remembers its role |
| `Bookkeeping` | `src/bot/bookkeeping.rs` | keeps the memory tidy: removes dead creeps, adds the missing ones |
| `Spawns` | `src/bot/spawns.rs` | decides which role to make and with which body |
| `Harvesters`, changed | `src/bot/harvesters.rs` | no longer makes creeps (now `Spawns` does) and commands only the workers |

---

## The code, piece by piece

### 1. The memory: `src/bot/state.rs`

#### The `use` lines

```rust
use std::collections::HashMap;

use serde::{Deserialize, Serialize};
```

`HashMap` comes from `std`, the standard library of Rust. `serde` is a library, already in the
project, that turns the memory into JSON to save it in the memory segment, and back into Rust to
load it.

#### `BotState`

```rust
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BotState {
    /// What each creep must remember, by creep name.
    pub creeps: HashMap<String, CreepMem>,
}
```

`BotState` is the whole memory of the bot. For now it holds only `creeps`, a `HashMap`: a dictionary
that links a key to a value, here the name of every creep to what that creep must remember.
`state.creeps.get("Bob")` finds Bob's memory. The keys are `String`, texts that the program owns and
can keep: the memory must outlive the tick, while the names in `world` are `&str` borrowed from the
snapshot, and they disappear at the end of it.

The `derive` line gives the type some standard abilities: it can be printed, it has an empty value,
and it can be turned into JSON and back. `#[serde(default)]` lets a memory saved by an older version
of the bot load even when a field is missing: you will see it in example 03.

#### `CreepMem`: the memory of a creep

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreepMem {
    pub role: Role,
}

impl CreepMem {
    pub fn new(role: Role) -> Self {
        Self { role }
    }
}
```

For now a creep remembers only its role. `CreepMem::new(Role::Worker)` builds the memory of a new
creep. Using `new` everywhere, instead of writing `CreepMem { role }` by hand, pays off in example
03: when a field is added, only `new` changes. `Clone` in the `derive` lets you copy it with
`.clone()`.

#### `Role`: the roles

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    #[default]
    Worker,
    Defender,
}
```

`Role` is an `enum`: a type whose value can be only one of the listed choices, here `Role::Worker`
or `Role::Defender`. The `derive` lets a role be copied like a number, compared with `==` and used
as a dictionary key, which `Spawns` needs; `#[default]` makes `Worker` the default role.

#### The functions of `Role`

```rust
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

`ALL` lists every role. `prefix` gives the word that the names of that role's creeps start with:
`match` picks the answer for each role, and if you add a role and forget it here, the code does not
compile. `from_name` does the opposite: it takes the piece of the name before the first `-` and
looks for the role with that prefix, so `"worker-1234-0"` gives `Some(Role::Worker)`, while a name
like `"Bob"` gives `None`. The `?` leaves the function right away, with `None`, if the name is
empty.

### 2. Bookkeeping: keeping the memory tidy

`Bookkeeping` must run **first**: so all the other systems find the memory of every creep
already ready.

```rust
let world = ctx.world;
let creeps = &mut ctx.state.creeps;
```

`creeps` is a shorter name for the memory dictionary, which this system changes (`&mut`).

#### Removing dead creeps

```rust
// Dead creeps. A creep ordered last tick is already in the snapshot (spawning).
let alive: HashSet<&str> = world.creeps.iter().map(|c| c.name).collect();
creeps.retain(|name, _| alive.contains(name.as_str()));
```

First the bot builds `alive`, the set (`HashSet`) of the names of the creeps in the snapshot; then
`retain` keeps in the memory only the names that are in that set. So the memory of a dead creep is
deleted, and old names never pile up. A creep ordered at tick 100 is already in `world.creeps` at
tick 101, with `spawning` true, so its memory is not deleted while it is being born. Like `HashMap`,
`HashSet` comes from the standard library: at the top of the file there is
`use std::collections::HashSet;`.

#### Adding creeps without memory

```rust
// Creeps without memory: state lost after a VM restart, or a creep spawned by hand.
// The name tells the role.
for c in &world.creeps {
    creeps
        .entry(c.name.to_owned())
        .or_insert_with(|| CreepMem::new(Role::from_name(c.name).unwrap_or_default()));
}
```

Then every creep without memory gets one, with the role written in its name; if the name holds no
known role, the creep becomes a `Worker`, the default role. Creeps that already have a memory are
left as they are.

When does a creep have no memory? The memory is saved every 10 ticks: if the bot restarts, it starts
again from the last save, and the creeps born after it are not there. Or you made a creep by hand
from the game interface.

### 3. Spawns: what to make

#### The constants

```rust
const WORKERS_PER_ROOM: usize = 4;
const MAX_PARTS: usize = 50; // MAX_CREEP_SIZE
```

`MAX_PARTS` is the game limit: a creep has at most 50 parts.

#### Counting creeps per room and role

```rust
// creeps per (room, role)
let mut count: HashMap<(&str, Role), usize> = HashMap::new();
for c in &world.creeps {
    if let Some(m) = ctx.state.creeps.get(c.name) {
        *count.entry((c.pos.room, m.role)).or_default() += 1;
    }
}
```

Before deciding, the bot counts the creeps of each role in every room. The key of the dictionary is
a pair of values, a **tuple** (room, role): at the key `("W1N1", Role::Worker)` there is the number
of workers in W1N1. Creeps without memory are not counted. `count` is declared with `let mut`
because it changes (in Rust a variable cannot change otherwise), and
`*count.entry(key).or_default() += 1` adds 1 to a counter, creating it at 0 the first time: just
remember the pattern.

#### Rooms under attack and energy already spent

```rust
let under_attack: HashSet<&str> = world.hostiles.iter().map(|h| h.pos.room).collect();
// energy already spent this tick, per room: spawns in the same room share it
let mut spent: HashMap<&str, u32> = HashMap::new();
```

`under_attack` is the set of the rooms with at least one enemy. `spent` will keep, for every room,
the energy already used in this tick: all the spawns of a room share the same energy, and two spawns
must not both spend it.

#### For every spawn: which role is needed?

```rust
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
    // ... next pieces
}
```

Every spawn that is not already busy decides what its room needs. If there are enemies in the room
and no defender, it makes a defender; otherwise, if there are fewer than 4 workers, a worker;
otherwise nothing, and `continue` moves on to the next spawn. `n` is a small closure that counts the
creeps of a role in the spawn's room (0 if there are none), and the `if` gives its result straight
to `role`: in Rust an `if` can have a value.

#### How much energy to use

```rust
let available = sp
    .energy_available
    .saturating_sub(spent.get(room).copied().unwrap_or(0));
let body = body_for(role, available);
if body.is_empty() {
    continue; // not enough energy yet: try again next tick
}
```

The energy the spawn can use is the room's energy minus what other spawns of the same room already
spent in this tick; `saturating_sub` stops at 0 instead of going below zero. `body_for` builds the
biggest body that this energy pays for. If the body is empty, there is not even enough for the
smallest one, and the spawn tries again next tick.

#### Giving the order and remembering the role

```rust
let name = format!("{}-{}-{}", role.prefix(), world.time, i);
ctx.out
    .push(spawn::spawn_creep(Section::Spawns.at(i), &body, &name, &[]));
ctx.state.creeps.insert(name, CreepMem::new(role));
*count.entry((room, role)).or_default() += 1;
*spent.entry(room).or_default() += body_cost(&body);
```

The name is made of role, tick and spawn position, for example `worker-1234-0`: it is unique,
because every spawn makes at most one creep per tick. Together with the order, the bot saves the
role in the memory right away, under the name of the new creep: the next tick the creep is in
`world.creeps`, and Bookkeeping finds its memory ready. If instead the spawning fails, the creep
never shows up and Bookkeeping deletes the entry. Last, the counts are updated, so the next spawns
of the same room know there is one more creep and less energy.

#### Building the body

```rust
/// The role's unit of parts, repeated as many times as `budget` pays for.
pub fn body_for(role: Role, budget: u32) -> Vec<Part> {
    let unit: &[Part] = match role {
        Role::Worker => &[Part::Work, Part::Carry, Part::Move],
        Role::Defender => &[Part::Attack, Part::Move],
    };
    let repeats = (budget / body_cost(unit)) as usize;
    unit.repeat(repeats.min(MAX_PARTS / unit.len()))
}
```

Every role has a **unit** of parts: the worker `[WORK, CARRY, MOVE]` (200 energy), the defender
`[ATTACK, MOVE]` (130). `body_for` repeats the unit as many times as the energy pays for, without
going past the 50 parts of the game. With 450 energy the worker gets 2 units, 6 parts, because a
division between whole numbers drops the decimals (450 / 200 = 2); with a lot of energy it stops at
16 units, 48 parts. The result is a `Vec<Part>`, a list whose length can change.

> **Why not wait for a full room?** Many bots wait until spawns and extensions are full
> (`energy_capacity`) to make bigger creeps. But in these examples no creep brings energy to
> the extensions: energy comes only from the spawn's automatic refill, which stops at 300. With
> 2 or more extensions the room would never be full, and `Spawns` would wait forever. That is
> why here we use the energy there is.

#### The tests of Spawns

The tests are in the complete file, below. They check four things:

- `body_grows_with_the_budget`: with 450 energy the worker has 6 parts; with a huge amount of
  energy it stops at 48; with 150 nothing can be built;
- `first_worker_uses_the_energy_there_is`: with no workers, with 300 energy out of 800, it
  makes a 200 worker right away and saves its role in the memory;
- `two_spawns_do_not_spend_the_same_energy`: two spawns in the same room with 300 energy
  give only one order;
- `hostiles_call_a_defender_first`: with an enemy in the room, the first creep is a defender.

### 4. Harvesters commands only the workers

Compared to example 01, `Harvesters` changes in two places:

- it no longer makes creeps: the "Spawn" block and the constants `MAX_CREEPS` and `BODY` are gone;
- right after the check on `c.spawning` it skips the creeps that are not workers:

```rust
if ctx.state.creeps.get(c.name).map(|m| m.role) != Some(Role::Worker) {
    continue; // other roles have their own systems
}
```

It reads the role of the creep from the memory and skips every creep that is not a worker: the
defenders, which will have their own system, and the creeps without memory.

The test changes too: the fake creep must have the `Worker` role in the memory, otherwise it
would be skipped.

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

### Step 2: Bookkeeping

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

`CreepMem` and `Role` are your own types, in `src/bot/state.rs`. The prelude does not have
them, so the file imports them from their file: `use crate::bot::state::{CreepMem, Role};`.

### Step 3: Spawns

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

In the tests you find two new things: `assert!(condition)` fails if the condition is false, and
`state.creeps["worker-77-0"]` reads from the dictionary the entry with that key.

### Step 4: Harvesters for workers only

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

`"h".into()` turns the text `"h"` into a `String`, the type the dictionary wants as a key.

### Step 5: the order of the systems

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
```

The order matters: `Bookkeeping` first, so the others find the memory already tidy.

### Step 6: test and upload

1. `cargo test`: the new tests of `spawns` and `harvesters` must pass too
   (`bookkeeping` has none). At the end `test result: ok.`
2. `npm run deploy -- --server mmo` (or your server).
3. In the game, the new creeps are called `worker-...`. The creeps of example 01 (`harvester-...`)
   have no known role: Bookkeeping marks them as workers, because `Worker` is the default
   role, so they keep working.

---

## Memory rules

- **Stable keys.** In the memory use names or `id`s, never positions in the lists: those
  change from one tick to the next.
- **Every field with a default.** With `#[serde(default)]` the memory saved by an earlier
  version of the bot still loads even after you add a field. You will see it in example 03.
- **If the memory does not load** (for example you changed the type of a field), the console shows:

  ```text
  BotState: segment 0 could not be loaded, the bot starts with an empty state (...). Reason: ...
  ```

  The bot starts again with an empty memory, and Bookkeeping rebuilds the roles from the names.
- **At most 100 KB.** If the memory is bigger it is not saved, and the console says so.

## If it does not work

| What you see | What it means | What to do |
|---|---|---|
| `cargo test` says `unresolved import` or `cannot find` for `CreepMem` or `Role` | `src/bot/state.rs` was not replaced, or a piece is missing | copy step 1 again |
| warnings (`warning`) like `unused import` or `constant MAX_CREEPS is never used` | a piece of example 01 is still in `harvesters.rs` | replace the whole file with the one of step 4 |
| in the game, `harvester-...` creeps are still born | `harvesters.rs` is still the one of example 01, which makes creeps on its own | replace the whole file with the one of step 4 |
| in the game, the creeps stand still | `Harvesters` does not see them as workers | check that `Bookkeeping` is in `ALL`, before the others |
| `spawnCreep(...) returned ERR_NAME_EXISTS` | a creep with that name already exists | it only happens if you make creeps by hand with names like `worker-1234-0` |

## Summary

- What must last longer than a tick goes in `BotState`, with names or `id`s as keys.
- `HashMap` is a key → value dictionary; `HashSet` is a set without duplicates.
- `enum` is a type that can be only one of a few choices; `match` chooses based on the value.
- `#[derive(...)]` adds standard abilities to a type; `Serialize`/`Deserialize` are for saving it.
- The order in `ALL` matters: whoever prepares data for the others goes first.

In the next example the worker also learns to remember what it is doing:
[03 · State machine](03-state-machine.md).
