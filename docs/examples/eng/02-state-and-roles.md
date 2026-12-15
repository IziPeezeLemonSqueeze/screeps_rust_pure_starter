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

To remember things between ticks there is `BotState`, in the file `src/state.rs`
(see [00 · Basic concepts](00-concepts.md), "BotState: the memory"). We will store the role of
every creep in it, using its name as the key.

As an extra safety net, we also write the role in the creep's name: `worker-1234-0`,
`defender-1300-0`. So, if the memory is lost, the bot can rebuild it by reading the names.

## The plan

| Piece | File | What it does |
|---|---|---|
| the memory | `src/state.rs` | for every creep name, remembers its role |
| `Bookkeeping` | `src/systems/bookkeeping.rs` | keeps the memory tidy: removes dead creeps, adds the missing ones |
| `Spawns` | `src/systems/spawns.rs` | decides which role to make and with which body |
| `Harvesters`, changed | `src/systems/harvesters.rs` | no longer makes creeps (now `Spawns` does) and commands only the workers |

---

## The code, piece by piece

### 1. The memory: `src/state.rs`

#### The `use` lines

```rust
use std::collections::HashMap;

use serde::{Deserialize, Serialize};
```

- `std` is the Rust standard library: the things Rust already has ready. `HashMap` is explained below.
- `serde` is a library (already in the project) that converts data to JSON and back.
  It is used to save the memory in the memory segment and to load it again.

#### `BotState`

```rust
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BotState {
    /// What each creep must remember, by creep name.
    pub creeps: HashMap<String, CreepMem>,
}
```

- `pub struct BotState { ... }` is a `struct` with fields. Here there is only one field, `creeps`.
- `HashMap<String, CreepMem>` is a **dictionary**: it links a **key** to a **value**.
  Here the key is the creep name and the value is its memory (`CreepMem`). With
  `state.creeps.get("Bob")` you find Bob's memory.
- `String` is a text that the program owns and can keep as long as it wants. The names in
  `world` instead are `&str`, texts borrowed from the snapshot, which disappear at the end of the
  tick. The memory must last longer than a tick, so it uses `String`.
- `#[derive(...)]` asks Rust to write some standard abilities of the type by itself:
  - `Debug`: it can be printed to check it;
  - `Default`: it has an "empty" value (here: an empty dictionary);
  - `Serialize`, `Deserialize`: it can be turned into JSON and rebuilt from JSON.
- `#[serde(default)]`: if a field is missing in the saved JSON, use its empty value. This is
  what lets you add new fields without losing the saved memory (you will see it in example 03).
- Lines with `///` are documentation comments, like `//!` but for the line below.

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

- For now a creep remembers only its role, in the `role` field.
- `Clone` (in the `derive`) lets you make a copy with `.clone()`.
- `impl CreepMem { ... }` adds functions to the `CreepMem` type.
- `pub fn new(role: Role) -> Self` is a function that builds a `CreepMem`. You use it like this:
  `CreepMem::new(Role::Worker)`. `-> Self` means "returns a value of this same type".
- `Self { role }` builds the struct: it is a short way to write `Self { role: role }`.
  In Rust the last expression of a function, without `;`, is the returned value.
- Why a `new` function instead of writing `CreepMem { role }` everywhere? In example 03 we
  will add a field: changing `new` will be enough, and the code that uses it stays the same.

#### `Role`: the roles

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    #[default]
    Worker,
    Defender,
}
```

- `enum` creates a type that can be **only one** of the listed choices. A `Role` is either
  `Role::Worker` or `Role::Defender`, nothing else.
- What the `derive` adds:
  - `Copy`: it copies itself, like a number, without `.clone()`;
  - `PartialEq`, `Eq`: it can be compared with `==`;
  - `Hash`: it can be used as a dictionary key (`Spawns` needs this);
  - `Default`, together with `#[default]` on `Worker`: the "empty" role is `Worker`.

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

- `ALL` is the list of all the roles.
- `prefix` returns the word that the names of that role's creeps start with.
  - `match self { ... }` chooses based on the value: for every possible case (`=>`) it says what
    to return. Rust checks that you wrote all the cases: if you add a role and forget to add it
    here, it does not compile.
  - `&'static str` is a text written directly in the code, so it always exists.
- `from_name` does the opposite: from `"worker-1234-0"` it gets `Role::Worker`.
  - `name.split('-')` cuts the text at every `-`: `"worker"`, `"1234"`, `"0"`.
  - `.next()` takes the first piece. It is an `Option`, because the text could be empty.
  - The final `?` means: "if it is `None`, leave the function right away, returning `None`".
  - `Role::ALL.into_iter().find(|r| r.prefix() == prefix)` goes through all the roles and returns
    the first one whose prefix equals the first piece of the name. `find` also returns an
    `Option`: `None` if no role matches, for example for a creep called "Bob".

### 2. Bookkeeping: keeping the memory tidy

`Bookkeeping` must run **first**: so all the other systems find the memory of every creep
already ready.

```rust
let world = ctx.world;
let creeps = &mut ctx.state.creeps;
```

`creeps` is a shortcut for `ctx.state.creeps`, that is the memory dictionary. `&mut` because we
will change it.

#### Removing dead creeps

```rust
// Dead creeps. A creep ordered last tick is already in the snapshot (spawning).
let alive: HashSet<&str> = world.creeps.iter().map(|c| c.name).collect();
creeps.retain(|name, _| alive.contains(name.as_str()));
```

- `HashSet` is a **set**: a collection without duplicates, where asking "is this element
  there?" is very fast. Like `HashMap`, it comes from the standard library: at the top of the
  file there is `use std::collections::HashSet;`.
- `world.creeps.iter().map(|c| c.name)` goes through the creeps and turns each one into its name.
- `.collect()` gathers the results into the type written on the left, `HashSet<&str>`. At the end
  `alive` is the set of the names of the living creeps.
- `creeps.retain(|name, _| condition)` keeps in the dictionary only the entries for which the
  condition is true, and deletes the others. Here it keeps only the names that are among the
  living: dead creeps disappear from the memory.
- `_` means "I do not care about this parameter" (it is the memory of the creep).
- `name.as_str()` turns the `String` into a `&str`, so it can be looked up in `alive`.

A detail: when you order a creep to be made at tick 100, at tick 101 that creep is already in
`world.creeps`, with `spawning` true. So its memory is not deleted while it is being born.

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

- `for c in &world.creeps` goes through the creeps. The position is not needed here, so no `enumerate`.
- `creeps.entry(key)` is the "slot" of that key in the dictionary, whether it is full or empty.
  `c.name.to_owned()` copies the name from `&str` to `String`, because the dictionary holds `String`.
- `.or_insert_with(|| ...)`: if the slot is empty, it fills it with the result of the closure; if
  there is already a memory, it does nothing. `||` is a closure with no parameters.
- `Role::from_name(c.name).unwrap_or_default()`: the role read from the name; if the name does
  not hold a known role (`None`), it uses the default role, `Worker`.

When does a creep have no memory? The memory is saved every 10 ticks. If the bot restarts, it
starts again from the last save, and the creeps born after it are not there. Or you made a creep
by hand from the game interface.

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

- `let mut`: in Rust a variable cannot change, unless it is declared with `mut`.
  `count` changes (we add the counts to it), so it needs `mut`.
- The key `(&str, Role)` is a **tuple**: a pair of values. Here it is (room name, role). So in
  `count`, at the key `("W1N1", Role::Worker)`, there is the number of workers in W1N1.
- `HashMap::new()` creates an empty dictionary.
- `ctx.state.creeps.get(c.name)` looks for the memory of the creep: it is an `Option`.
- `*count.entry(key).or_default() += 1;` takes the counter of that key (if it is not there, it
  creates it at 0) and adds 1 to it. The asterisk `*` means "the value it points to": it is needed
  because `entry` returns a reference to the number, not the number. Just remember the pattern.

#### Rooms under attack and energy already spent

```rust
let under_attack: HashSet<&str> = world.hostiles.iter().map(|h| h.pos.room).collect();
// energy already spent this tick, per room: spawns in the same room share it
let mut spent: HashMap<&str, u32> = HashMap::new();
```

- `under_attack` is the set of the rooms with at least one enemy.
- `spent` keeps, for every room, the energy already used in this tick. It is needed because all
  the spawns of the same room use the same energy: if two spawns see it, they must not both
  spend it. `u32` is an unsigned whole number.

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

- A spawn that is already making a creep is skipped.
- `n` is a closure stored in a variable: `n(Role::Worker)` says how many workers there are in
  the spawn's room. `.copied()` turns the reference to the number into the number;
  `.unwrap_or(0)` means "if the entry is not there, 0".
- `let role = if ... { A } else if ... { B } else { continue };`: in Rust an `if` can give a
  value. Here `role` becomes `Role::Defender` or `Role::Worker`. In the last case `continue`
  moves on to the next spawn, because the room needs nothing.
- The rule, in words: if there are enemies in the room and no defender, make a defender;
  otherwise, if there are fewer than 4 workers, make a worker; otherwise nothing.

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

- `available` is the room energy minus what other spawns already used in this tick.
  `saturating_sub` is a subtraction that stops at 0 instead of going below zero (a `u32`
  cannot be negative).
- `body_for(role, available)` builds the biggest body that the energy there is now can pay for
  (see below).
- If the body is empty, the energy is not enough even for the smallest body: `continue`, try
  again the next tick, when there will be more energy.

#### Giving the order and remembering the role

```rust
let name = format!("{}-{}-{}", role.prefix(), world.time, i);
ctx.out.push(spawn::spawn_creep(
    Section::Spawns.at(i),
    &body,
    &name,
    None,
));
ctx.state.creeps.insert(name, CreepMem::new(role));
*count.entry((room, role)).or_default() += 1;
*spent.entry(room).or_default() += body_cost(&body);
```

- The name is role, tick and spawn position: for example `worker-1234-0`. It is unique,
  because in the same tick every spawn makes at most one creep.
- `spawn_creep` is the same order as in example 01.
- `ctx.state.creeps.insert(name, ...)` saves the role in the memory right away, under the name
  of the new creep. The creep does not exist yet, but the next tick it will be in
  `world.creeps` and Bookkeeping will find its memory. If instead the spawning fails, the creep
  never shows up and Bookkeeping deletes the entry.
- The last two lines update the counts for the next spawns of the same room: one more creep of
  that role, and the energy spent.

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

- Every role has a **unit**: worker `[WORK, CARRY, MOVE]` (200), defender `[ATTACK, MOVE]` (130).
- `budget / body_cost(unit)`: how many units can be paid for. Division between whole numbers
  drops the decimals: with 450 energy, 450 / 200 = 2.
- `as usize` converts the number to the `usize` type.
- `repeats.min(MAX_PARTS / unit.len())` does not go past the limit of 50 parts: for workers at
  most 16 units (48 parts).
- `unit.repeat(n)` repeats the list `n` times: with 2 units, `[WORK, CARRY, MOVE, WORK, CARRY, MOVE]`.
- `Vec<Part>` is a list of parts with a variable length.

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

- `ctx.state.creeps.get(c.name)` looks for the memory of the creep (an `Option<&CreepMem>`).
- `.map(|m| m.role)` transforms the content of the `Option`: from memory to role. If it was `None`, it stays `None`.
- `!= Some(Role::Worker)` means "different from: it is there, and it is a worker". So it skips
  defenders and creeps without memory.

The test changes too: the fake creep must have the `Worker` role in the memory, otherwise it
would be skipped.

---

## Put it in the project

### Step 1: the memory

Replace all the content of `src/state.rs` with this:

```rust
// src/state.rs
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

Create `src/systems/bookkeeping.rs`:

```rust
// src/systems/bookkeeping.rs
use std::collections::HashSet;

use crate::{
    engine::{Ctx, System},
    state::{CreepMem, Role},
};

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

### Step 3: Spawns

Create `src/systems/spawns.rs`:

```rust
// src/systems/spawns.rs
use std::collections::{HashMap, HashSet};

use crate::{
    api::{body_cost, spawn, Part},
    engine::{Ctx, System},
    state::{CreepMem, Role},
    world::Section,
};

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
            ctx.out.push(spawn::spawn_creep(
                Section::Spawns.at(i),
                &body,
                &name,
                None,
            ));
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
    use crate::{
        engine::run,
        state::BotState,
        world::{Hostile, Pos, Spawn, World},
    };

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
                None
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

Replace all the content of `src/systems/harvesters.rs` with this:

```rust
// src/systems/harvesters.rs
//! Example 01 for workers only: spawning moved to `Spawns`.

use crate::{
    api::creep,
    engine::{Ctx, System},
    intent::Opts,
    state::Role,
    world::{closest, Section},
};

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
                    let opts = Opts::new().set("range", 1);
                    ctx.out
                        .push(creep::move_to(me, Section::Sources.at(s), Some(opts)));
                }
            } else {
                let Some(k) = closest(c.pos, &world.controllers) else {
                    continue;
                };
                if c.pos.in_range_to(&world.controllers[k].pos, 3) {
                    ctx.out
                        .push(creep::upgrade_controller(me, Section::Controllers.at(k)));
                } else {
                    let opts = Opts::new().set("range", 3);
                    ctx.out
                        .push(creep::move_to(me, Section::Controllers.at(k), Some(opts)));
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
        state::{BotState, CreepMem},
        world::{Creep, Pos, Source, World},
    };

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

Replace all the content of `src/systems/mod.rs` with this:

```rust
// src/systems/mod.rs
//! Your bot logic: one `System` per file, listed in `ALL`.

mod bookkeeping;
mod harvesters;
mod spawns;

use crate::engine::System;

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
| `cargo test` says `unresolved import` or `cannot find` for `CreepMem` or `Role` | `src/state.rs` was not replaced, or a piece is missing | copy step 1 again |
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
