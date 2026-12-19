# 04 · Defense: towers and defenders

## What you get

In this example the bot learns to defend itself. At the end, when an enemy enters the room:

- every **tower** with enough energy shoots it. If there is more than one enemy, it picks the one
  with the fewest hit points: so it takes them out one at a time;
- the **defenders**, the role that `Spawns` creates since example 02, chase the closest enemy and
  attack it;
- without enemies, towers and defenders do not run at all: `systems`, in `src/bot/mod.rs`,
  picks every tick which systems to run.

## Before you start

- You have finished [example 03](03-state-machine.md) and it works.
- Towers need a room of level 3 (RCL 3) with at least one tower built. Without towers that system
  simply does nothing.

## The plan

| Piece | File | What it does |
|---|---|---|
| `Towers` | `src/bot/towers.rs` | for every tower: finds the weakest enemy in its room and shoots it |
| `Defenders` | `src/bot/defenders.rs` | for every defender: finds the closest enemy; if it is next to it, attacks it, otherwise reaches it |
| `systems` | `src/bot/mod.rs` | runs towers and defenders only when an enemy is in sight |

---

## Step 1: Towers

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

Every action of a tower costs 10 energy, so a tower with less than 10 does nothing. The others
look at the enemies in their room and pick the one with the fewest hit points (`hits`): the chain
`.iter().enumerate().filter(...).min_by_key(...)` keeps the position of every enemy, leaves out
those of other rooms and takes the weakest. Then the tower shoots it with `tower::attack`: a tower
hits anywhere in the room, harder up close. Focusing the shots on one enemy at a time takes it out
sooner.

The test places a tower and three enemies: a strong one and a weak one in its room, and a very
weak one in another room. The tower must shoot the weak one in its room.

## Step 2: Defenders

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

Every defender that is not being born and has no order yet looks for the closest enemy in its
room; if there is none, it stays still. If the enemy is next to it, it attacks with
`creep::attack`, the melee attack; otherwise it walks toward it and stops at range 1. Enemies
move, so the path is computed again every tick.

The test checks that a defender far from the enemy gets `move_to`, and one next to it `attack`.

## Step 3: the order of the systems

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

Now more systems can give orders to the same creeps, and the order of `ALL` decides who comes
first. Systems run in that order, and JS runs the orders in the same order. `Workers` and
`Defenders` check `ctx.out.is_busy(&me)` and skip the creeps that an earlier system already
commanded. So, if one day you add a system that makes wounded creeps flee, you only need to put
it before them. The `mod ...;` lines, instead, are in alphabetical order just by habit.

`systems`, right below `ALL`, returns the whole list for now: we change it in step 6.

## Step 4: test with `cargo test`

```powershell
cargo test
```

Among the lines there are the new tests:

```text
test bot::defenders::tests::moves_then_attacks ... ok
test bot::towers::tests::shoots_the_weakest_hostile_in_its_room ... ok
```

and at the end `test result: ok.` with `0 failed`.

## Step 5: upload and wait for an enemy

```powershell
npm run deploy -- --server mmo
```

(or your server). In the game, when an enemy enters, for example an Invader:

- in the same tick the towers shoot;
- `Spawns` creates a defender, which goes toward the enemy as soon as it is born and attacks it.

Enemies do not come on command. To know right now that the defense works there are the tests of
step 4: they build fake enemies and check the orders of the towers and the defenders.

## Step 6: defense only when it is needed

Without enemies, `Towers` and `Defenders` do nothing, but they run every tick anyway. Which
systems run is decided by `systems`, in `src/bot/mod.rs`: the engine calls it every tick, before
the systems. In `src/bot/mod.rs` replace the `systems` function with this one:

```rust
/// The systems to run this tick: without enemies, Towers and Defenders would do nothing.
pub fn systems(_state: &BotState, world: &World) -> Vec<&'static dyn System> {
    if world.hostiles.is_empty() {
        return vec![
            &bookkeeping::Bookkeeping,
            &spawns::Spawns,
            &workers::Workers,
        ];
    }
    log!("enemies in sight: {}", world.hostiles.len());
    ALL.to_vec()
}
```

If no enemy is in sight, `systems` returns a list without `Towers` and `Defenders`, in the same
order as `ALL`. Otherwise it writes to the console how many enemies it sees and returns the whole
of `ALL`. `_state`, the bot's memory, starts with an underscore because it is not needed here:
you can decide based on it too.

From now on the list without enemies is written by hand: when you add a system, put it in `ALL`
and there too, otherwise it does not run without enemies.

## Step 7: test and upload

```powershell
cargo test
```

At the end there must be `test result: ok.` with `0 failed`, as in step 4. Then:

```powershell
npm run deploy -- --server mmo
```

(or your server). As long as there are no enemies nothing changes. When one arrives, every tick
the console shows:

```text
enemies in sight: 1
```

and in the same tick the towers shoot: `systems` looks at the tick's snapshot, which already
holds the enemy.

---

## If it does not work

| What you see | What it means | What to do |
|---|---|---|
| the towers do not shoot | the tower has less than 10 energy, or the enemy is in another room | in these examples no creep carries energy to the towers: fill them by hand, or add a role that does it |
| `attack(...) returned ERR_NOT_IN_RANGE` | the defender attacked from too far | check the `is_near_to` condition |
| `attack(...) returned ERR_NO_BODYPART` | the creep has no `ATTACK` parts | check `body_for` in `spawns.rs` |
| the defender does not move | it is not registered as a defender in the memory, or the enemy is in another room | print the role with `log!`, as in step 6 of example 03 |
| a new system does not run when there are no enemies | it is in `ALL`, but not in the list without enemies of `systems` | add it there too, in the same order |

## Summary

Now your bot defends itself: the towers shoot and the defenders attack.

- Chains like `.iter().enumerate().filter(...).min_by_key(...)` find "the best" of a list, while
  keeping its position too.
- The order of `ALL` is the priority: whoever comes first puts its orders first.
- `is_busy` lets a system leave alone the creeps that an earlier system already commanded.
- `systems`, in `src/bot/mod.rs`, picks every tick which systems run: by default all of `ALL`.
  What it can read and its limits are in the
  [reference](../../reference.md#choosing-the-systems-systems).

`is_busy` compares the way you pointed at the creep: always use `Section::Creeps.at(i)`. The
details, and what happens with two conflicting orders to the same creep, are in the
[known limits](../../reference.md#known-limits).

In the next example we bring more data from the game to Rust:
[05 · Turning on game data](05-turn-on-game-data.md).
