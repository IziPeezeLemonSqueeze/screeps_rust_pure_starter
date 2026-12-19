# 02 · Stato e ruoli: ricordarsi chi è ogni creep

## Cosa ottieni

In questo esempio diamo al bot una memoria. Alla fine:

- il bot ha due tipi di creep, cioè due **ruoli**: i **worker**, che raccolgono e potenziano il
  controller come nell'esempio 01, e i **defender**, che combattono;
- il bot **ricorda** il ruolo di ogni creep da un tick all'altro;
- un system nuovo, `Spawns`, decide cosa creare: 4 worker per stanza, e un defender quando
  arrivano dei nemici. I corpi sono più grandi se la stanza ha più energia.

I defender per ora restano fermi: combattono nell'esempio 04.

Lo snapshot non ricorda niente: per ogni creep dice nome, posizione ed energia, non "questo è un
defender", e alla fine del tick si perde. Quello che deve durare va in `BotState`, nel file
`src/bot/state.rs`: ci salviamo il ruolo di ogni creep, con il suo nome come chiave. Il ruolo lo
scriviamo anche nel nome del creep (`worker-1234-0`), così il bot può ricostruire la memoria se va
persa.

## Prima di iniziare

Hai finito l'[esempio 01](01-primo-bot.md) e funziona.

## Il piano

| Pezzo | File | Cosa fa |
|---|---|---|
| la memoria | `src/bot/state.rs` | per ogni nome di creep, ricorda il suo ruolo |
| `Bookkeeping` (contabilità) | `src/bot/bookkeeping.rs` | tiene in ordine la memoria: toglie i creep morti, aggiunge quelli che mancano |
| `Spawns` | `src/bot/spawns.rs` | decide quale ruolo creare e con che corpo |
| `Harvesters`, modificato | `src/bot/harvesters.rs` | non crea più creep (ora lo fa `Spawns`) e comanda solo i worker |

---

## Passo 1: la memoria

Sostituisci tutto il contenuto di `src/bot/state.rs` con questo:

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

`BotState` è tutta la memoria del bot. Per ora ha solo `creeps`, un `HashMap`: un dizionario che
associa il nome di ogni creep alla sua memoria, una `CreepMem`. Le chiavi sono `String`, testi che
restano dopo la fine del tick; i nomi in `world` invece valgono solo per il tick. `CreepMem` per
ora ricorda solo il ruolo, e si costruisce sempre con `CreepMem::new(ruolo)`: nell'esempio 03
aggiungiamo un campo, e cambierà solo `new`.

`Role` è un `enum`: un tipo che può valere solo una delle scelte elencate, `Role::Worker` o
`Role::Defender`. `prefix` dà la parola con cui inizia il nome dei creep di quel ruolo, e
`from_name` fa il contrario: da `"worker-1234-0"` ricava `Some(Role::Worker)`, da `"Bob"` ricava
`None`.

Le righe `#[derive(...)]` danno ai tipi delle capacità standard. `Serialize` e `Deserialize`
servono allo starter per salvare la memoria come JSON e per rileggerla. `#[serde(default)]` fa
caricare anche una memoria salvata prima di aggiungere un campo: lo usiamo nell'esempio 03.

## Passo 2: Bookkeeping

Crea `src/bot/bookkeeping.rs`:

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

`Bookkeeping` tiene la memoria in ordine, e gira per primo: così gli altri system la trovano già
pronta. Prima toglie la memoria dei creep morti: `retain` tiene solo i nomi che sono nello
snapshot. Un creep appena ordinato è già nello snapshot, con `spawning` vero, quindi la sua memoria
resta. Poi dà una memoria a ogni creep che non ce l'ha, con il ruolo scritto nel nome, oppure
`Worker` se il nome non ne ha uno. Succede dopo un riavvio, perché la memoria viene salvata ogni 10
tick, o con un creep creato a mano.

`CreepMem` e `Role` sono tipi tuoi: il file li prende da `src/bot/state.rs` con
`use crate::bot::state::{CreepMem, Role};`.

## Passo 3: Spawns

Crea `src/bot/spawns.rs`:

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

Per ogni spawn libero, `Spawns` sceglie il ruolo che serve alla sua stanza: un defender se ci sono
nemici e nessun defender, altrimenti un worker se sono meno di 4, altrimenti niente. Per deciderlo
conta prima i creep di ogni stanza e ruolo, in un dizionario la cui chiave è la coppia (stanza,
ruolo).

Il corpo lo costruisce `body_for`. Ripete l'unità del ruolo, `[WORK, CARRY, MOVE]` per il worker
(200 di energia) e `[ATTACK, MOVE]` per il defender (130), tante volte quante l'energia della
stanza riesce a pagare, fino al limite di 50 parti del gioco. Usa l'energia che c'è adesso, senza
aspettare che la stanza sia piena: in questi esempi nessun creep riempie le extension. Gli spawn
della stessa stanza usano la stessa energia, e `spent` tiene il conto di quella già spesa in questo
tick.

Insieme all'ordine, `Spawns` salva subito il ruolo nella memoria, sotto il nome del nuovo creep:
ruolo, tick e posizione dello spawn, per esempio `worker-1234-0`. Al tick dopo il creep è nello
snapshot, e Bookkeeping trova la sua memoria già pronta.

I quattro test controllano i corpi, il primo worker, due spawn nella stessa stanza e il defender
quando arriva un nemico. `assert!(condizione)` fallisce se la condizione è falsa.

## Passo 4: Harvesters per i soli worker

Sostituisci tutto il contenuto di `src/bot/harvesters.rs` con questo:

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

Rispetto all'esempio 01, `Harvesters` non crea più creep, perché ora lo fa `Spawns`, e salta ogni
creep che non è un worker: legge il suo ruolo dalla memoria con `ctx.state.creeps.get(c.name)`.
Anche il test cambia: il creep finto ha il ruolo `Worker` nella memoria. `"h".into()` trasforma il
testo `"h"` in una `String`.

## Passo 5: l'ordine dei system

Sostituisci tutto il contenuto di `src/bot/mod.rs` con questo:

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

L'ordine conta: `Bookkeeping` per primo, così gli altri trovano la memoria già in ordine.

## Passo 6: prova con `cargo test`

```powershell
cargo test
```

Tra le righe ci sono i test nuovi (l'ordine delle righe può cambiare):

```text
test bot::harvesters::tests::empty_worker_harvests_the_closest_source ... ok
test bot::spawns::tests::body_grows_with_the_budget ... ok
test bot::spawns::tests::first_worker_uses_the_energy_there_is ... ok
test bot::spawns::tests::hostiles_call_a_defender_first ... ok
test bot::spawns::tests::two_spawns_do_not_spend_the_same_energy ... ok
```

e alla fine `test result: ok.` con `0 failed`.

## Passo 7: carica e guarda

```powershell
npm run deploy -- --server mmo
```

(o il tuo server). Nel gioco:

- i creep nuovi si chiamano `worker-` seguito dal tick e da un numero, per esempio
  `worker-1300-0`, finché nella stanza non ci sono 4 worker;
- i creep dell'esempio 01, `harvester-...`, continuano a lavorare: nel nome non hanno un ruolo,
  quindi Bookkeeping li segna come worker, il ruolo di default, e contano tra i 4;
- clicca un worker nuovo: ha 3 parti, `WORK`, `CARRY` e `MOVE`. `Spawns` lo crea appena la stanza
  ha 200 di energia, e in questi esempi l'energia viene solo dallo spawn, che si ricarica da solo.
  Un corpo più grande arriva quando la stanza ha più energia, per esempio con le extension piene.

---

## Se non funziona

| Cosa vedi | Cosa vuol dire | Cosa fare |
|---|---|---|
| `cargo test` dice `unresolved import` o `cannot find` per `CreepMem` o `Role` | `src/bot/state.rs` non è stato sostituito, o manca un pezzo | ricopia il passo 1 |
| avvisi (`warning`) come `unused import` o `constant MAX_CREEPS is never used` | in `harvesters.rs` è rimasto un pezzo dell'esempio 01 | sostituisci tutto il file con quello del passo 4 |
| nel gioco nascono ancora creep `harvester-...` | `harvesters.rs` è ancora quello dell'esempio 01, che crea creep per conto suo | sostituisci tutto il file con quello del passo 4 |
| nel gioco i creep restano fermi | `Harvesters` non li riconosce come worker | controlla che `Bookkeeping` sia in `ALL`, prima degli altri |
| `BotState: segment 0 could not be loaded...` | la memoria salvata non va più bene per `BotState`, per esempio perché hai cambiato il tipo di un campo | niente: il bot riparte con la memoria vuota, e Bookkeeping ricostruisce i ruoli dai nomi |
| `spawnCreep(...) returned ERR_NAME_EXISTS` | esiste già un creep con quel nome | succede solo se crei creep a mano con nomi come `worker-1234-0` |

## Riepilogo

Ora il tuo bot ricorda chi è ogni creep, e decide da solo cosa creare.

- Quello che deve durare più di un tick va in `BotState`, con nomi o `id` come chiavi.
- `HashMap` è un dizionario chiave → valore; `HashSet` è un insieme senza doppioni.
- `enum` è un tipo che può essere una sola tra alcune scelte; `match` sceglie in base al valore.
- `#[derive(...)]` aggiunge capacità standard a un tipo; `Serialize` e `Deserialize` servono per
  salvarlo.
- L'ordine in `ALL` conta: chi prepara i dati per gli altri va per primo.

Le regole per la memoria (chiavi stabili, un default per ogni campo, al massimo 100 KB) sono nel
[riferimento](../../riferimento.md#botstate-ctxstate).

Nel prossimo esempio il worker impara a ricordare anche cosa sta facendo:
[03 · Macchina a stati](03-macchina-a-stati.md).
