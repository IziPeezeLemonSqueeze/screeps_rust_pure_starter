# 04 · Defense: towers and defenders

## What you get

At the end of this example, when an enemy enters the room:

- every **tower** with enough energy shoots it. If there is more than one enemy, it picks the one
  with the fewest hit points: so it takes them out one at a time;
- the **defenders** (the role made by `Spawns` in example 02) chase the closest enemy and
  attack it.

You will also learn how to decide **who goes first** when several systems want to give orders
to the same creep.

## Before you start

- You have finished [example 03](03-state-machine.md) and it works.
- Towers need a level 3 room (RCL 3) with at least one tower built. Without towers that system
  simply does nothing.

## The plan

| Piece | File | What it does |
|---|---|---|
| `Towers` | `src/bot/towers.rs` | for every tower: finds the weakest enemy in its room and shoots it |
| `Defenders` | `src/bot/defenders.rs` | for every defender: finds the closest enemy; if it is next to it, attacks it, otherwise walks to it |

---

## The code, piece by piece

### 1. Towers

```rust
const TOWER_ENERGY_COST: u32 = 10;
```

Every tower action costs 10 energy: with less than 10 the tower cannot shoot.

```rust
let world = ctx.world;
for (i, t) in world.towers.iter().enumerate() {
    if t.energy < TOWER_ENERGY_COST {
        continue;
    }
    let weakest = world
        .hostiles
        .iter()
        .enumerate()
        .filter(|(_, h)| h.pos.room == t.pos.room)
        .min_by_key(|(_, h)| h.hits);
    if let Some((h, _)) = weakest {
        ctx.out.push(tower::attack(
            Section::Towers.at(i),
            Section::Hostiles.at(h),
        ));
    }
}
```

Every tower with at least 10 energy looks at the enemies in its own room and picks the one with the
fewest hit points. The chain of steps on the list of enemies does exactly this: it keeps the
position of every enemy (the order needs it), leaves out those in other rooms, and takes the one
with the lowest `hits`. If there is one, the tower shoots it: in the game it is
`tower.attack(target)`, and a tower hits anywhere in the room, harder at close range.

Why the weakest? A wounded enemy that is still alive still fights: focusing the shots on one at a
time gets rid of the enemies sooner.

### 2. Defenders

```rust
let world = ctx.world;
for (i, c) in world.creeps.iter().enumerate() {
    let me = Section::Creeps.at(i);
    let is_defender = ctx.state.creeps.get(c.name).map(|m| m.role) == Some(Role::Defender);
    if !is_defender || c.spawning || ctx.out.is_busy(&me) {
        continue;
    }
    let Some(h) = closest(c.pos, &world.hostiles) else {
        continue;
    };
    if c.pos.is_near_to(&world.hostiles[h].pos) {
        ctx.out.push(creep::attack(me, Section::Hostiles.at(h)));
    } else {
        let opts = [MoveToOpt::Range(1)];
        ctx.out
            .push(creep::move_to(me, Section::Hostiles.at(h), &opts));
    }
}
```

Every defender (the role that `Spawns` saves in the memory) that is not being born and has no order
yet looks for the closest enemy in its room; if there is none, it stands still. If the enemy is next
to it, it attacks with `creep::attack`, the melee attack: every `ATTACK` part does 30 damage per
tick. Otherwise it walks to the enemy and stops at distance 1; enemies move, so the path is computed
again every tick.

### 3. The tests

They are in the complete files, below. `shoots_the_weakest_hostile_in_its_room` puts a tower in W1N1
and three enemies: a strong one (1000 hit points) and a weak one (200) in its room, and a very weak
one (10) in another room. The tower must shoot the weak one in its room, at position 2, and ignore
the other room. `moves_then_attacks` checks that a defender far from the enemy gets `move_to`, and
that one next to it gets `attack`.

---

## Who goes first

Now there are several systems that can give orders to creeps. There are two rules.

**1. Systems run in the order of `ALL`, and JS runs the orders in the same order.**
A system that comes first puts its orders earlier in the queue.

**2. `ctx.out.is_busy(&creep)` says whether an earlier system has already given an order to that creep.**
`Workers` and `Defenders` check it at the start, and skip the creeps that are already busy.

For example, if one day you add a `Flee` system that moves wounded creeps away, put it in `ALL`
**before** `Workers` and `Defenders`: the creeps that run away will already have an order,
`is_busy` will be true, and the other systems will not send them to work or to fight.

A detail about `is_busy`: it compares the **way** you pointed at the object, not the game
object. `Section::Creeps.at(0)` and `ObjRef::creep("Bob")` are different for `is_busy`, even if
they point at the same creep. Always use the same way: in these examples `Section::Creeps.at(i)`.

In the game, some actions of the same creep in the same tick exclude each other (for example
`attack` and `rangedAttack`), while others can be combined (`move` together with an action). The
rules are in the [official documentation](https://docs.screeps.com/simultaneous-actions.html).
The starter does not check them: if you give two incompatible orders, the game runs only one.

---

## Put it in the project

### Step 1: Towers

Create `src/bot/towers.rs`:

```rust
// src/bot/towers.rs
use crate::prelude::*;

const TOWER_ENERGY_COST: u32 = 10;

/// Every tower shoots the weakest hostile in its room.
pub struct Towers;

impl System for Towers {
    fn run(&self, ctx: &mut Ctx) {
        let world = ctx.world;
        for (i, t) in world.towers.iter().enumerate() {
            if t.energy < TOWER_ENERGY_COST {
                continue;
            }
            let weakest = world
                .hostiles
                .iter()
                .enumerate()
                .filter(|(_, h)| h.pos.room == t.pos.room)
                .min_by_key(|(_, h)| h.hits);
            if let Some((h, _)) = weakest {
                ctx.out.push(tower::attack(
                    Section::Towers.at(i),
                    Section::Hostiles.at(h),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shoots_the_weakest_hostile_in_its_room() {
        let at = |room| Pos::new(25, 25, room);
        let world = World {
            towers: vec![Tower {
                id: "t",
                pos: at("W1N1"),
                energy: 500,
            }],
            hostiles: vec![
                Hostile {
                    id: "strong",
                    pos: at("W1N1"),
                    hits: 1000,
                },
                Hostile {
                    id: "elsewhere",
                    pos: at("W2N1"),
                    hits: 10,
                },
                Hostile {
                    id: "weak",
                    pos: at("W1N1"),
                    hits: 200,
                },
            ],
            ..Default::default()
        };
        let out = run(&[&Towers], &world, &mut BotState::default());
        assert_eq!(
            out,
            vec![tower::attack(
                Section::Towers.at(0),
                Section::Hostiles.at(2)
            )]
        );
    }
}
```

### Step 2: Defenders

Create `src/bot/defenders.rs`:

```rust
// src/bot/defenders.rs
use crate::bot::state::Role;
use crate::prelude::*;

/// Defenders chase and hit the closest hostile in their room.
pub struct Defenders;

impl System for Defenders {
    fn run(&self, ctx: &mut Ctx) {
        let world = ctx.world;
        for (i, c) in world.creeps.iter().enumerate() {
            let me = Section::Creeps.at(i);
            let is_defender = ctx.state.creeps.get(c.name).map(|m| m.role) == Some(Role::Defender);
            if !is_defender || c.spawning || ctx.out.is_busy(&me) {
                continue;
            }
            let Some(h) = closest(c.pos, &world.hostiles) else {
                continue;
            };
            if c.pos.is_near_to(&world.hostiles[h].pos) {
                ctx.out.push(creep::attack(me, Section::Hostiles.at(h)));
            } else {
                let opts = [MoveToOpt::Range(1)];
                ctx.out
                    .push(creep::move_to(me, Section::Hostiles.at(h), &opts));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bot::state::CreepMem;

    fn world_with_defender_at(x: u32, y: u32) -> World<'static> {
        World {
            creeps: vec![Creep {
                name: "d",
                pos: Pos::new(x, y, "W1N1"),
                energy_used: 0,
                energy_free: 0,
                spawning: false,
            }],
            hostiles: vec![Hostile {
                id: "h",
                pos: Pos::new(20, 20, "W1N1"),
                hits: 100,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn moves_then_attacks() {
        let mut state = BotState::default();
        state
            .creeps
            .insert("d".into(), CreepMem::new(Role::Defender));
        let me = Section::Creeps.at(0);
        let enemy = Section::Hostiles.at(0);

        let far = run(&[&Defenders], &world_with_defender_at(10, 10), &mut state);
        assert_eq!(
            far,
            vec![creep::move_to(
                me.clone(),
                enemy.clone(),
                &[MoveToOpt::Range(1)]
            )]
        );

        let near = run(&[&Defenders], &world_with_defender_at(19, 20), &mut state);
        assert_eq!(near, vec![creep::attack(me, enemy)]);
    }
}
```

### Step 3: the order of the systems

Replace all the content of `src/bot/mod.rs` with this:

```rust
// src/bot/mod.rs
//! Your bot: one `System` per file in this folder, listed in `ALL`.

pub mod state;

mod bookkeeping;
mod defenders;
mod spawns;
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
];
```

The `mod ...;` lines are in alphabetical order only out of habit: the order that matters is the one of `ALL`.

### Step 4: test and upload

1. `cargo test`: the new tests of `towers` and `defenders` must pass. At the end `test result: ok.`
2. `npm run deploy -- --server mmo` (or your server).
3. In the game, when an enemy enters (for example an Invader):
   - in the same tick the towers shoot;
   - `Spawns` makes a defender (see example 02), which walks to the enemy as soon as it is born.

You do not need to wait for a real enemy to know whether the defense works: the tests of
`cargo test` build fake enemies and check the orders of the towers and the defenders.

---

## If it does not work

| What you see | What it means | What to do |
|---|---|---|
| the towers do not shoot | the tower has less than 10 energy, or the enemy is in another room | in these examples no creep brings energy to the towers: fill them by hand, or add a role that does it |
| `attack(...) returned ERR_NOT_IN_RANGE` | the defender attacked from too far away | check the `is_near_to` condition |
| `attack(...) returned ERR_NO_BODYPART` | the creep has no `ATTACK` parts | check `body_for` in `spawns.rs` |
| the defender does not move | it is not registered as a defender in the memory, or the enemy is in another room | print the role with `log!`, as in example 03 |

## Summary

- Chains like `.iter().enumerate().filter(...).min_by_key(...)` find "the best one" of a list,
  keeping its position too.
- The order of `ALL` is the priority: whoever comes first puts its orders first.
- `is_busy` lets a system leave alone the creeps that an earlier system has already commanded.
- Always use the same way to point at the same kind of object (`Section::Creeps.at(i)`),
  otherwise `is_busy` does not recognize the creep.

In the next example you learn to bring more data from the game to Rust:
[05 · Turning on game data](05-turn-on-game-data.md).
