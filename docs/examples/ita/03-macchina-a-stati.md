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

In `src/bot/state.rs` aggiungiamo un nuovo tipo, `Task`:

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

`Task` è un `enum`, come `Role` nell'esempio 02, con una novità: una variante può **contenere dei
dati**. `Harvest` contiene `source_id`, l'`id` della source scelta. Perché l'`id` e non la posizione
nella lista? Perché le posizioni cambiano da un tick all'altro, mentre l'`id` di un oggetto non
cambia mai. Il compito di default è `Idle`.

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

Il nuovo campo `task` ha bisogno di `#[serde(default)]` sopra. La memoria salvata dall'esempio 02 è
così: `{"creeps":{"worker-1-0":{"role":"Worker"}}}`, senza `task`. Grazie a `#[serde(default)]` si
carica lo stesso, e ogni creep riceve il compito di default, `Idle`. Senza, il caricamento
fallirebbe: in console comparirebbe `BotState: segment 0 could not be loaded...` e il bot
ripartirebbe con la memoria vuota. Ora `new` imposta anche il compito, e visto che è l'unico posto
che costruisce una `CreepMem`, il codice di `Bookkeeping` e `Spawns` non cambia.

### 2. Ritrovare una source dal suo id

Inizia il system `Workers`, nel file nuovo `src/bot/workers.rs`:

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

La memoria contiene l'`id` della source, ma per dare un ordine il bot ha bisogno della sua posizione
nella lista di questo tick (`Section::Sources.at(posizione)`). Così, all'inizio di ogni tick, il
system scorre le source dello snapshot e costruisce un dizionario dall'`id` alla posizione. Poi
`source_index.get("5bbc...")` dà la posizione della source con quell'`id`, oppure `None` se non è
nello snapshot di questo tick, per esempio perché la sua stanza non è più visibile.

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

Il ciclo salta i creep che stanno nascendo, quelli senza memoria e quelli che non sono worker. Salta
anche i creep a cui un system precedente ha già dato un ordine (`ctx.out.is_busy`): per ora nessuno
lo fa, ma nell'esempio 04 servirà. `get_mut` dà la memoria del creep in una forma che si può
modificare (`get` serve solo per leggerla), perché il punto successivo aggiorna il suo compito.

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

Qui il creep passa da uno stato all'altro, come nella tabella all'inizio. Un creep che sta
raccogliendo ed è pieno va a potenziare. Un creep inattivo o che sta potenziando, se è vuoto,
sceglie la source più vicina e va a raccogliere lì, ricordandone l'`id` (`to_owned()` lo copia in
una `String` per la memoria); se nella stanza non ci sono source, resta `Idle`. Un creep inattivo
che non è vuoto ha energia, quindi va a potenziare. In tutti gli altri casi il compito resta lo
stesso. Il risultato viene salvato nella memoria.

Rust controlla i rami del `match` (le righe con `=>`) dall'alto verso il basso, e usa il primo che
corrisponde. `|` vuol dire "oppure", un `if` dopo il caso aggiunge una condizione, `{ .. }` vuol
dire "qualunque cosa contenga", e un nome semplice come `task` va bene per qualunque valore: è
l'ultimo ramo, "tutti gli altri casi".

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

Ora il creep fa quello che dice il suo compito. Un creep `Idle` non fa niente. Un creep che
raccoglie cerca la sua source nel dizionario del punto 2: se le è accanto, raccoglie; se è lontano,
ci cammina. Se la source non è nello snapshot di questo tick (la sua stanza non è più visibile), il
compito torna `Idle`, e al tick dopo il creep sceglie un'altra source. Un creep che potenzia fa
quello che faceva nell'esempio 01.

### 6. I test

Sono nel file completo, più sotto. Il primo è il più interessante:
`a_worker_keeps_its_source_when_the_snapshot_order_changes`.

- Tick 1: le source sono in ordine `[near, far]`. Il worker è vuoto e sceglie `near`, la più
  vicina. Il test controlla che nella memoria ci sia `Harvest { source_id: "near" }`.
- Tick 2: JS manda le source in ordine inverso, `[far, near]`. Ora `near` è in posizione 1.
  Il test controlla che l'ordine sia "raccogli dalla source in posizione 1": il worker ha
  ritrovato la sua source grazie all'`id`, anche se la posizione è cambiata.

Il secondo test, `a_full_worker_goes_upgrading`, parte da un worker pieno che sta raccogliendo
e controlla che passi a `Upgrade` e dia l'ordine `upgrade_controller`.

---

## Mettilo nel progetto

### Passo 1: la memoria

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

### Passo 2: il system Workers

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

### Passo 3: Workers al posto di Harvesters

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
```

Poi **cancella** il file `src/bot/harvesters.rs`: non serve più, e `mod.rs` non lo cita più.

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
