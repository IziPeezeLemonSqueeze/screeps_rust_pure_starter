# 03 · Worker con una macchina a stati

## Cosa ottieni

Alla fine di questo esempio:

- ogni worker ricorda **cosa sta facendo**: niente, raccogliere da una source precisa, oppure
  potenziare il controller;
- ogni worker sceglie una source e ci resta fedele finché non è pieno, anche se nel
  frattempo l'ordine delle liste dello snapshot cambia;
- un system nuovo, `Workers`, prende il posto di `Harvesters`.

Imparerai anche ad aggiungere un campo alla memoria senza perdere quella già salvata, e a
ritrovare un oggetto dal suo `id`.

## Prima di iniziare

- Hai completato l'[esempio 02](02-stato-e-ruoli.md) e funziona.

## Perché serve

`Harvesters` decide tutto da capo a ogni tick, guardando solo dove si trova il creep. Per un
bot semplice va bene, ma ha dei limiti:

- a ogni tick sceglie di nuovo la source più vicina: non puoi, per esempio, mandare due
  worker a una source e due a un'altra;
- ogni regola nuova deve ricostruire dalla posizione cosa stava facendo il creep, e le
  condizioni diventano sempre più complicate.

La soluzione classica è una **macchina a stati**: il creep è sempre in uno stato preciso (il
suo **compito**), e passa da uno stato all'altro solo quando succede qualcosa.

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

Il compito va nella memoria, perché deve durare da un tick all'altro.

---

## Il codice, pezzo per pezzo

### 1. Il compito nella memoria

In `src/state.rs` aggiungiamo un nuovo tipo, `Task`:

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

- È un `enum`, come `Role` nell'esempio 02. La novità è che una variante può **contenere dei
  dati**: `Harvest` contiene `source_id`, l'`id` della source scelta.
- Perché l'`id` e non la posizione nella lista? Perché le posizioni cambiano da un tick
  all'altro, e l'`id` di un oggetto invece resta sempre lo stesso.
- Il compito di default (`#[default]`) è `Idle`.

Poi aggiungiamo il campo `task` a `CreepMem`, e aggiorniamo `new`:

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

- `#[serde(default)]` sopra il campo è **importante**. La memoria salvata dall'esempio 02 è
  così: `{"creeps":{"worker-1-0":{"role":"Worker"}}}`. Non c'è nessun `task`. Grazie a
  `#[serde(default)]`, quando la carica Rust mette a ogni creep il compito di default, `Idle`.
- Senza `#[serde(default)]` il caricamento fallirebbe: in console comparirebbe
  `BotState: segment 0 could not be loaded...` e il bot ripartirebbe con la memoria vuota.
- `Task::default()` è il valore di default di `Task`, cioè `Idle`. Visto che `new` è l'unico
  posto che costruisce una `CreepMem`, il codice di `Bookkeeping` e `Spawns` non cambia.

### 2. Ritrovare una source dal suo id

Inizia il system `Workers`, nel file nuovo `src/systems/workers.rs`:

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

La memoria contiene l'`id` della source, ma per dare un ordine ci serve la sua posizione
nella lista di questo tick (`Section::Sources.at(posizione)`). Questo dizionario fa da ponte:
dall'`id` alla posizione.

- `.iter().enumerate()` scorre le source con la loro posizione.
- `.map(|(i, s)| (s.id, i))` trasforma ogni coppia (posizione, source) nella coppia (id, posizione).
- `.collect()` raccoglie le coppie nel dizionario: la prima parte diventa la chiave, la seconda il valore.

Ora `source_index.get("5bbc...")` dà la posizione della source con quell'`id`, oppure
`None` se in questo tick non c'è (per esempio perché la sua stanza non è più visibile).

### 3. Scegliere i worker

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

- Si salta il creep che sta nascendo, oppure che ha già ricevuto un ordine.
- `ctx.out.is_busy(&me)` è vero se un system che gira prima di questo ha già dato un ordine a
  questo creep. Per ora nessuno lo fa, ma nell'esempio 04 servirà: così `Workers` non dà
  altri ordini a un creep già impegnato.
- `ctx.state.creeps.get_mut(c.name)` cerca la memoria del creep **per modificarla** (`get`
  serve solo per leggerla). Se il creep non ha memoria, lo si salta.
- `mem.role != Role::Worker`: `!=` vuol dire "diverso da". I non-worker si saltano.

### 4. Aggiornare il compito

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

Prima due variabili di comodo: `empty` (vuoto) e `full` (pieno), tutte e due `bool`.

Poi un `match` che calcola il nuovo compito a partire da quello vecchio. Ogni riga con `=>`
è un **ramo**: a sinistra c'è un **modello** (il caso), a destra il nuovo compito. Rust
controlla i rami dall'alto verso il basso e usa il **primo** che corrisponde:

1. `Task::Harvest { .. } if full => Task::Upgrade`: se sta raccogliendo (da qualunque
   source: `{ .. }` vuol dire "non mi interessa il contenuto") **e** è pieno, passa a potenziare.
   L'`if` dopo il modello si chiama **guardia**: il ramo vale solo se la condizione è vera.
2. `Task::Idle | Task::Upgrade if empty => ...`: se è inattivo **oppure** sta potenziando
   (`|` vuol dire "oppure"), **e** è vuoto, deve andare a raccogliere. Il nuovo compito
   dipende da un altro `match`, sul risultato di `closest`:
   - `Some(s)`: c'è una source vicina. Il compito diventa `Harvest`, con l'`id` di quella source.
     `to_owned()` copia l'`id` da `&str` a `String`, perché la memoria deve tenerlo anche dopo il tick.
   - `None`: nella stanza non ci sono source. Il creep resta `Idle`.
3. `Task::Idle => Task::Upgrade`: è inattivo ma **non** vuoto (il caso "vuoto" l'ha già preso
   il ramo 2), quindi ha energia: va a potenziare.
4. `task => task.clone()`: tutti gli altri casi. Un nome al posto del modello prende
   qualunque valore: qui il compito resta lo stesso. `.clone()` ne fa una copia, perché
   stiamo leggendo il compito tramite un riferimento (`&mem.task`).

`mem.task = match ...;` salva il risultato nella memoria.

### 5. Agire secondo il compito

```rust
// 2. act on it
match &mem.task {
    Task::Idle => {}
    Task::Harvest { source_id } => match source_index.get(source_id.as_str()) {
        Some(&s) if c.pos.is_near_to(&world.sources[s].pos) => {
            ctx.out.push(creep::harvest(me, Section::Sources.at(s)));
        }
        Some(&s) => {
            let opts = Opts::new().set("range", 1);
            ctx.out
                .push(creep::move_to(me, Section::Sources.at(s), Some(opts)));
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
                let opts = Opts::new().set("range", 3);
                ctx.out.push(creep::move_to(
                    me,
                    Section::Controllers.at(k),
                    Some(opts),
                ));
            }
        }
    }
}
```

Un altro `match`, questa volta sul compito appena aggiornato:

- `Task::Idle => {}`: nessun ordine. `{}` è un blocco vuoto.
- `Task::Harvest { source_id }`: il modello "apre" la variante e chiama `source_id` il suo
  contenuto. Poi cerca la source nel dizionario del punto 2:
  - `Some(&s) if ...`: la source c'è e il creep le è accanto, quindi raccoglie. `&s` nel
    modello serve a tirare fuori il numero dal riferimento che restituisce `get`.
  - `Some(&s)`: la source c'è ma è lontana, quindi il creep ci va.
  - `None`: la source non è nello snapshot di questo tick (stanza non più visibile). Il
    compito torna `Idle` e al tick dopo il creep sceglierà un'altra source.
- `Task::Upgrade`: come nell'esempio 01.

### 6. I test

Sono nel file completo, più sotto. Il primo è il più interessante:
`a_worker_keeps_its_source_when_the_snapshot_order_changes`.

- Tick 1: le source sono in ordine `[near, far]`. Il worker è vuoto e sceglie `near`, la più
  vicina. Il test controlla che nella memoria ci sia `Harvest { source_id: "near" }`.
- Tick 2: JS manda le source in ordine inverso, `[far, near]`. Ora `near` è in posizione 1.
  Il test controlla che l'ordine sia "raccogli dalla source in posizione 1": il worker ha
  ritrovato la sua source grazie all'`id`, anche se la posizione è cambiata.

`near.clone()` serve perché `near` viene usata in tutti e due i tick: la prima volta se ne
passa una copia, la seconda l'originale.

Il secondo test, `a_full_worker_goes_upgrading`, parte da un worker pieno che sta raccogliendo
e controlla che passi a `Upgrade` e dia l'ordine `upgrade_controller`.

---

## Mettilo nel progetto

### Passo 1: la memoria

Sostituisci tutto il contenuto di `src/state.rs` con questo:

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

### Passo 2: il system Workers

Crea `src/systems/workers.rs`:

```rust
// src/systems/workers.rs
use std::collections::HashMap;

use crate::{
    api::creep,
    engine::{Ctx, System},
    intent::Opts,
    state::{Role, Task},
    world::{closest, Section},
};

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
                        let opts = Opts::new().set("range", 1);
                        ctx.out
                            .push(creep::move_to(me, Section::Sources.at(s), Some(opts)));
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
                            let opts = Opts::new().set("range", 3);
                            ctx.out.push(creep::move_to(
                                me,
                                Section::Controllers.at(k),
                                Some(opts),
                            ));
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
    use crate::{
        engine::run,
        state::{BotState, CreepMem},
        world::{Controller, Creep, Pos, Source, World},
    };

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

### Passo 3: Workers al posto di Harvesters

Sostituisci tutto il contenuto di `src/systems/mod.rs` con questo:

```rust
// src/systems/mod.rs
//! Your bot logic: one `System` per file, listed in `ALL`.

mod bookkeeping;
mod spawns;
mod workers;

use crate::engine::System;

/// Execution order for every tick. Earlier systems push their intents first.
pub const ALL: &[&dyn System] = &[
    &bookkeeping::Bookkeeping, // first: the others rely on state.creeps
    &spawns::Spawns,
    &workers::Workers,
];
```

Poi **cancella** il file `src/systems/harvesters.rs`: non serve più, e `mod.rs` non lo cita più.

### Passo 4: prova e carica

1. `cargo test`: devono passare i due test nuovi di `workers`. Alla fine `test result: ok.`
2. `npm run deploy -- --server mmo` (o il tuo server).
3. Nel gioco il comportamento sembra lo stesso dell'esempio 02. La differenza è nella
   memoria: ogni worker ora ricorda il suo compito e la sua source.

### Vedere il compito di ogni worker

Per controllare cosa ricorda ogni worker, nel punto 4, subito dopo `mem.task = match ... ;`,
aggiungi:

```rust
if world.time.is_multiple_of(50) {
    log!("{}: {:?}", c.name, mem.task);
}
```

Ogni 50 tick la console mostra una riga per worker, per esempio:

```text
worker-1234-0: Harvest { source_id: "5bbcaa9a9099fc012e6313e8" }
worker-1240-0: Upgrade
```

`{:?}` stampa un valore nella forma di debug: per questo `Task` ha `Debug` nel `derive`.

---

## Se non funziona

| Cosa vedi | Cosa vuol dire | Cosa fare |
|---|---|---|
| `cargo test`: `missing field task in initializer of CreepMem` | da qualche parte una `CreepMem` è costruita con `CreepMem { role }` | usa `CreepMem::new(role)` |
| `cargo test`: `file not found for module harvesters` | hai cancellato `harvesters.rs` ma `mod.rs` è ancora quello vecchio | sostituisci `mod.rs` con quello del passo 3 |
| in console, dopo il caricamento: `BotState: segment 0 could not be loaded...` | manca `#[serde(default)]` sopra `task`, e la memoria vecchia non si carica | aggiungilo. La memoria è già ripartita vuota, ma Bookkeeping ricostruisce i ruoli dai nomi |
| un worker resta fermo | è `Idle`: nella sua stanza non ci sono source, oppure ha energia ma non c'è un controller tuo | controlla con il `log!` qui sopra |

## Riepilogo

- Una macchina a stati: il creep ha un compito, e lo cambia solo quando succede qualcosa (pieno, vuoto, source sparita).
- Nella memoria vanno gli `id`, mai le posizioni nelle liste. Per ritrovare un oggetto, si
  cerca il suo `id` nello snapshot del tick (qui con il dizionario `source_index`).
- Un campo nuovo nella memoria vuole `#[serde(default)]`, così la memoria salvata prima si carica ancora.
- `match` sceglie il primo ramo che corrisponde; `|` unisce più casi, `if` aggiunge una
  condizione, `{ .. }` ignora il contenuto di una variante.
- Se l'oggetto non è nello snapshot, puoi anche indicarlo con `ObjRef::id(id)`: JS lo cerca
  con `Game.getObjectById`.

Nel prossimo esempio il bot impara a difendersi: [04 · Difesa](04-difesa.md).
