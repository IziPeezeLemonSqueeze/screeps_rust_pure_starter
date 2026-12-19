# 03 · Worker con una macchina a stati

## Cosa ottieni

In questo esempio i worker imparano a ricordare cosa stanno facendo. Alla fine:

- ogni worker ricorda il suo **compito**: niente, raccogliere da una source precisa, oppure
  potenziare il controller;
- ogni worker sceglie una source e ci resta fedele finché non è pieno, anche se nel frattempo
  l'ordine delle liste dello snapshot cambia;
- un system nuovo, `Workers`, prende il posto di `Harvesters`.

`Harvesters` decide tutto da capo a ogni tick, guardando solo dove si trova il creep. Con un
compito in memoria, invece, il creep passa da uno stato all'altro solo quando succede qualcosa:
è una **macchina a stati**.

## Prima di iniziare

Hai finito l'[esempio 02](02-stato-e-ruoli.md) e funziona.

## Il piano

| Compito | Cosa fa | Quando cambia |
|---|---|---|
| `Idle` (inattivo) | niente | se è vuoto passa a `Harvest`, se ha energia passa a `Upgrade` |
| `Harvest` (raccogliere) | va alla **sua** source e raccoglie | quando è pieno passa a `Upgrade`; se la source non si vede più, torna `Idle` |
| `Upgrade` (potenziare) | va al controller e lo potenzia | quando è vuoto passa a `Harvest` |

```text
            vuoto                     pieno
   Idle  ───────────►  Harvest  ───────────►  Upgrade
                          ▲                       │
                          └─────── vuoto ─────────┘
```

---

## Passo 1: il compito nella memoria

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

Rispetto all'esempio 02 ci sono due cose nuove. `Task` è il compito: un `enum`, come `Role`, ma la
variante `Harvest` contiene un dato, `source_id`, l'`id` della source scelta. Si ricorda l'`id` e
non la posizione nella lista, perché le posizioni cambiano da un tick all'altro, mentre l'`id` di
un oggetto non cambia mai.

Poi `CreepMem` ha il campo `task`, con `#[serde(default)]` sopra. La memoria salvata dall'esempio
02 non ha `task`: grazie a `#[serde(default)]` si carica lo stesso, e ogni creep riceve il compito
di default, `Idle`. `new` ora imposta anche il compito, e visto che è l'unico posto che costruisce
una `CreepMem`, `Bookkeeping` e `Spawns` non cambiano.

## Passo 2: il system Workers

Crea `src/bot/workers.rs`:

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

All'inizio di ogni tick, `Workers` costruisce `source_index`, un dizionario dall'`id` di ogni source
alla sua posizione nella lista di questo tick: serve per dare gli ordini, che vogliono
`Section::Sources.at(posizione)`. Poi, per ogni worker, fa due cose.

Prima aggiorna il compito, come nella tabella del piano. Il `match` guarda i suoi rami dall'alto in
basso e usa il primo che va bene: `|` vuol dire "oppure", un `if` dopo il caso aggiunge una
condizione, e l'ultimo ramo, `task`, vale per tutti gli altri casi. Quando il creep va a
raccogliere, sceglie la source più vicina e ne ricorda l'`id`.

Poi agisce secondo il compito: raccoglie o cammina verso la sua source, ritrovata con
`source_index`, oppure potenzia il controller come nell'esempio 01. Se la source non è nello
snapshot di questo tick, perché la sua stanza non si vede più, il compito torna `Idle` e al tick
dopo il creep ne sceglie un'altra.

`ctx.out.is_busy(&me)` salta i creep a cui un system precedente ha già dato un ordine: per ora
nessuno, ma nell'esempio 04 servirà.

Il primo test fa due tick con le source in ordine diverso, e controlla che il worker ritrovi la
sua grazie all'`id`. Il secondo controlla che un worker pieno passi a `Upgrade`.

## Passo 3: Workers al posto di Harvesters

Sostituisci tutto il contenuto di `src/bot/mod.rs` con questo:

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

Poi **cancella** il file `src/bot/harvesters.rs`: non serve più, e `mod.rs` non lo cita più.

## Passo 4: prova con `cargo test`

```powershell
cargo test
```

Tra le righe ci sono i due test nuovi:

```text
test bot::workers::tests::a_full_worker_goes_upgrading ... ok
test bot::workers::tests::a_worker_keeps_its_source_when_the_snapshot_order_changes ... ok
```

e alla fine `test result: ok.` con `0 failed`.

## Passo 5: carica e guarda

```powershell
npm run deploy -- --server mmo
```

(o il tuo server). Nel gioco il comportamento sembra lo stesso dell'esempio 02. In console non
compare `BotState: segment 0 could not be loaded`: la memoria dell'esempio 02 si è caricata, grazie
a `#[serde(default)]`. La differenza è nella memoria: ogni worker ora ricorda il suo compito e la
sua source. Il passo dopo te la fa vedere.

## Passo 6: guarda il compito di ogni worker

In `src/bot/workers.rs`, subito dopo `mem.task = match ... ;`, cioè dopo la riga `};` che chiude
quel `match`, aggiungi:

```rust
if world.time.is_multiple_of(10) {
    log!("{}: {:?}", c.name, mem.task);
}
```

Ricarica il bot. Ogni 10 tick la console mostra una riga per worker, per esempio:

```text
worker-1234-0: Harvest { source_id: "5bbcaa9a9099fc012e6313e8" }
worker-1240-0: Upgrade
```

Guarda un worker che raccoglie: resta `Harvest`, con la stessa source, finché non è pieno, poi
passa a `Upgrade`. `{:?}` stampa un valore nella forma di debug: per questo `Task` ha `Debug` nel
`derive`.

Quando hai visto abbastanza, togli queste tre righe: con molti worker riempiono la console.

---

## Se non funziona

| Cosa vedi | Cosa vuol dire | Cosa fare |
|---|---|---|
| `cargo test`: `missing field task in initializer of CreepMem` | da qualche parte una `CreepMem` è costruita con `CreepMem { role }` | usa `CreepMem::new(role)` |
| `cargo test`: `file not found for module harvesters` | hai cancellato `harvesters.rs` ma `mod.rs` è ancora quello vecchio | sostituisci `mod.rs` con quello del passo 3 |
| in console, dopo il caricamento: `BotState: segment 0 could not be loaded...` | manca `#[serde(default)]` sopra `task`, e la memoria vecchia non si carica | aggiungilo. La memoria è già ripartita vuota, ma Bookkeeping ricostruisce i ruoli dai nomi |
| un worker resta fermo | è `Idle`: nella sua stanza non ci sono source, oppure ha energia ma non c'è un controller tuo | controlla con il `log!` del passo 6 |

## Riepilogo

Ora ogni worker sa cosa sta facendo, e resta fedele alla sua source.

- Una macchina a stati: il creep ha un compito, e lo cambia solo quando succede qualcosa (pieno,
  vuoto, source sparita).
- Nella memoria vanno gli `id`, mai le posizioni nelle liste. Per ritrovare un oggetto, si cerca il
  suo `id` nello snapshot del tick, qui con il dizionario `source_index`.
- Un campo nuovo nella memoria vuole `#[serde(default)]`, così la memoria salvata prima si carica
  ancora.
- `match` sceglie il primo ramo che va bene; `|` unisce più casi, `if` aggiunge una condizione,
  `{ .. }` ignora il contenuto di una variante.

Nel prossimo esempio il bot impara a difendersi: [04 · Difesa](04-difesa.md).
