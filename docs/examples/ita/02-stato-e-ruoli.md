# 02 · Stato e ruoli: ricordarsi chi è ogni creep

## Cosa ottieni

Alla fine di questo esempio:

- il bot ha due tipi di creep, cioè due **ruoli**: i **worker**, che raccolgono e potenziano
  il controller come nell'esempio 01, e i **defender**, che combattono;
- il bot **ricorda** il ruolo di ogni creep da un tick all'altro;
- un system nuovo, `Spawns`, decide cosa creare: 4 worker per stanza, e un defender quando
  arrivano dei nemici; i corpi sono più grandi se la stanza ha più energia.

I defender per ora restano fermi: imparano a combattere nell'esempio 04.

## Prima di iniziare

- Hai completato l'[esempio 01](01-primo-bot.md) e funziona.

## Il problema: lo snapshot non ricorda niente

Per ogni creep `world.creeps` dice nome, posizione ed energia. Non dice "questo è un
defender", e alla fine del tick tutto viene dimenticato.

Per ricordare le cose tra un tick e l'altro c'è `BotState`, nel file `src/bot/state.rs`
(vedi [00 · Concetti](00-concetti.md), "BotState: la memoria"). Ci salveremo il ruolo di
ogni creep, usando il suo nome come chiave.

Come protezione in più, il ruolo lo scriviamo anche nel nome del creep: `worker-1234-0`,
`defender-1300-0`. Così, se la memoria va persa, il bot può ricostruirla leggendo i nomi.

## Il piano

| Pezzo | File | Cosa fa |
|---|---|---|
| la memoria | `src/bot/state.rs` | per ogni nome di creep, ricorda il suo ruolo |
| `Bookkeeping` (contabilità) | `src/bot/bookkeeping.rs` | tiene in ordine la memoria: toglie i creep morti, aggiunge quelli che mancano |
| `Spawns` | `src/bot/spawns.rs` | decide quale ruolo creare e con che corpo |
| `Harvesters`, modificato | `src/bot/harvesters.rs` | non crea più creep (ora lo fa `Spawns`) e comanda solo i worker |

---

## Il codice, pezzo per pezzo

### 1. La memoria: `src/bot/state.rs`

#### Gli `use`

```rust
use std::collections::HashMap;

use serde::{Deserialize, Serialize};
```

`HashMap` viene da `std`, la libreria standard di Rust. `serde` è una libreria, già inclusa nel
progetto, che trasforma la memoria in JSON per salvarla nel memory segment, e di nuovo in Rust per
ricaricarla.

#### `BotState`

```rust
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BotState {
    /// What each creep must remember, by creep name.
    pub creeps: HashMap<String, CreepMem>,
}
```

`BotState` è tutta la memoria del bot. Per ora contiene solo `creeps`, un `HashMap`: un dizionario
che associa una chiave a un valore, qui il nome di ogni creep a quello che quel creep deve
ricordare. `state.creeps.get("Bob")` trova la memoria di Bob. Le chiavi sono `String`, testi che il
programma possiede e può tenere: la memoria deve durare più del tick, mentre i nomi in `world` sono
`&str` presi in prestito dallo snapshot, e spariscono alla fine del tick.

La riga `derive` dà al tipo alcune capacità standard: si può stampare, ha un valore vuoto e si può
trasformare in JSON e viceversa. `#[serde(default)]` permette di caricare una memoria salvata da una
versione precedente del bot anche quando manca un campo: lo vedrai nell'esempio 03.

#### `CreepMem`: la memoria di un creep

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

Per ora un creep ricorda solo il suo ruolo. `CreepMem::new(Role::Worker)` costruisce la memoria di
un creep nuovo. Usare `new` dappertutto, invece di scrivere `CreepMem { role }` a mano, torna utile
nell'esempio 03: quando si aggiunge un campo, cambia solo `new`. `Clone` nel `derive` permette di
copiarla con `.clone()`.

#### `Role`: i ruoli

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    #[default]
    Worker,
    Defender,
}
```

`Role` è un `enum`: un tipo il cui valore può essere solo una tra le scelte elencate, qui
`Role::Worker` o `Role::Defender`. Il `derive` permette di copiare un ruolo come un numero, di
confrontarlo con `==` e di usarlo come chiave di un dizionario, cosa che serve a `Spawns`;
`#[default]` fa di `Worker` il ruolo di default.

#### Le funzioni di `Role`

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

`ALL` elenca tutti i ruoli. `prefix` dà la parola con cui inizia il nome dei creep di quel ruolo:
`match` sceglie la risposta per ogni ruolo, e se aggiungi un ruolo e ti dimentichi di metterlo qui,
il codice non compila. `from_name` fa il contrario: prende il pezzo del nome prima del primo `-` e
cerca il ruolo con quel prefisso, quindi `"worker-1234-0"` dà `Some(Role::Worker)`, mentre un nome
come `"Bob"` dà `None`. Il `?` esce subito dalla funzione, con `None`, se il nome è vuoto.

### 2. Bookkeeping: tenere in ordine la memoria

`Bookkeeping` deve girare **per primo**: così tutti gli altri system trovano la memoria di
ogni creep già pronta.

```rust
let world = ctx.world;
let creeps = &mut ctx.state.creeps;
```

`creeps` è un nome più corto per il dizionario della memoria, che questo system modifica (`&mut`).

#### Togliere i creep morti

```rust
// Dead creeps. A creep ordered last tick is already in the snapshot (spawning).
let alive: HashSet<&str> = world.creeps.iter().map(|c| c.name).collect();
creeps.retain(|name, _| alive.contains(name.as_str()));
```

Prima il bot costruisce `alive`, l'insieme (`HashSet`) dei nomi dei creep che sono nello snapshot;
poi `retain` tiene nella memoria solo i nomi che sono in quell'insieme. Così la memoria di un creep
morto viene cancellata, e i nomi vecchi non si accumulano. Un creep ordinato al tick 100 è già in
`world.creeps` al tick 101, con `spawning` vero, quindi la sua memoria non viene cancellata mentre
nasce. Come `HashMap`, `HashSet` viene dalla libreria standard: in cima al file c'è
`use std::collections::HashSet;`.

#### Aggiungere i creep senza memoria

```rust
// Creeps without memory: state lost after a VM restart, or a creep spawned by hand.
// The name tells the role.
for c in &world.creeps {
    creeps
        .entry(c.name.to_owned())
        .or_insert_with(|| CreepMem::new(Role::from_name(c.name).unwrap_or_default()));
}
```

Poi ogni creep senza memoria ne riceve una, con il ruolo scritto nel suo nome; se il nome non
contiene un ruolo conosciuto, il creep diventa un `Worker`, il ruolo di default. I creep che hanno
già una memoria restano come sono.

Quando succede che un creep non abbia memoria? La memoria viene salvata ogni 10 tick: se il bot si
riavvia, riparte dall'ultimo salvataggio, e i creep nati dopo non ci sono. Oppure hai creato un
creep a mano dall'interfaccia del gioco.

### 3. Spawns: cosa creare

#### Le costanti

```rust
const WORKERS_PER_ROOM: usize = 4;
const MAX_PARTS: usize = 50; // MAX_CREEP_SIZE
```

`MAX_PARTS` è il limite del gioco: un creep ha al massimo 50 parti.

#### Contare i creep per stanza e ruolo

```rust
// creeps per (room, role)
let mut count: HashMap<(&str, Role), usize> = HashMap::new();
for c in &world.creeps {
    if let Some(m) = ctx.state.creeps.get(c.name) {
        *count.entry((c.pos.room, m.role)).or_default() += 1;
    }
}
```

Prima di decidere, il bot conta i creep di ogni ruolo in ogni stanza. La chiave del dizionario è una
coppia di valori, una **tupla** (stanza, ruolo): alla chiave `("W1N1", Role::Worker)` c'è il numero
di worker in W1N1. I creep senza memoria non vengono contati. `count` è dichiarato con `let mut`
perché cambia (in Rust, altrimenti, una variabile non si può cambiare), e
`*count.entry(chiave).or_default() += 1` aggiunge 1 a un contatore, creandolo a 0 la prima volta:
basta ricordare lo schema.

#### Stanze attaccate ed energia già spesa

```rust
let under_attack: HashSet<&str> = world.hostiles.iter().map(|h| h.pos.room).collect();
// energy already spent this tick, per room: spawns in the same room share it
let mut spent: HashMap<&str, u32> = HashMap::new();
```

`under_attack` è l'insieme delle stanze in cui c'è almeno un nemico. `spent` terrà, per ogni stanza,
l'energia già usata in questo tick: tutti gli spawn di una stanza usano la stessa energia, e due
spawn non devono spenderla tutti e due.

#### Per ogni spawn: quale ruolo serve?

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

Ogni spawn che non è già occupato decide di cosa ha bisogno la sua stanza. Se nella stanza ci sono
nemici e nessun defender, crea un defender; altrimenti, se ci sono meno di 4 worker, un worker;
altrimenti niente, e `continue` passa allo spawn successivo. `n` è una piccola closure che conta i
creep di un ruolo nella stanza dello spawn (0 se non ce ne sono), e l'`if` dà il suo risultato
direttamente a `role`: in Rust un `if` può avere un valore.

#### Quanta energia usare

```rust
let available = sp
    .energy_available
    .saturating_sub(spent.get(room).copied().unwrap_or(0));
let body = body_for(role, available);
if body.is_empty() {
    continue; // not enough energy yet: try again next tick
}
```

L'energia che lo spawn può usare è quella della stanza meno quella che gli altri spawn della stessa
stanza hanno già speso in questo tick; `saturating_sub` si ferma a 0 invece di andare sotto zero.
`body_for` costruisce il corpo più grande che quell'energia può pagare. Se il corpo è vuoto,
l'energia non basta neanche per il più piccolo, e lo spawn riprova al tick successivo.

#### Dare l'ordine e ricordare il ruolo

```rust
let name = format!("{}-{}-{}", role.prefix(), world.time, i);
ctx.out
    .push(spawn::spawn_creep(Section::Spawns.at(i), &body, &name, &[]));
ctx.state.creeps.insert(name, CreepMem::new(role));
*count.entry((room, role)).or_default() += 1;
*spent.entry(room).or_default() += body_cost(&body);
```

Il nome è fatto di ruolo, tick e posizione dello spawn, per esempio `worker-1234-0`: è unico, perché
ogni spawn crea al massimo un creep per tick. Insieme all'ordine, il bot salva subito il ruolo nella
memoria, sotto il nome del nuovo creep: al tick dopo il creep è in `world.creeps`, e Bookkeeping
trova la sua memoria già pronta. Se invece la creazione fallisce, il creep non compare mai e
Bookkeeping cancella la voce. Infine si aggiornano i conti, così gli spawn successivi della stessa
stanza sanno che c'è un creep in più e meno energia.

#### Costruire il corpo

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

Ogni ruolo ha un'**unità** di parti: il worker `[WORK, CARRY, MOVE]` (200 di energia), il defender
`[ATTACK, MOVE]` (130). `body_for` ripete l'unità tante volte quante l'energia riesce a pagare,
senza superare le 50 parti del gioco. Con 450 di energia il worker riceve 2 unità, 6 parti, perché
la divisione tra numeri interi taglia i decimali (450 / 200 = 2); con tanta energia si ferma a 16
unità, 48 parti. Il risultato è un `Vec<Part>`, una lista la cui lunghezza può cambiare.

> **Perché non aspettare la stanza piena?** Molti bot aspettano che spawn ed extension
> siano pieni (`energy_capacity`) per creare creep più grandi. Ma in questi esempi nessun
> creep porta energia alle extension: l'energia arriva solo dalla ricarica automatica dello
> spawn, che si ferma a 300. Con 2 o più extension la stanza non sarebbe mai piena, e
> `Spawns` aspetterebbe per sempre. Per questo qui si usa l'energia che c'è.

#### I test di Spawns

I test sono nel file completo, più sotto. Controllano quattro cose:

- `body_grows_with_the_budget`: con 450 di energia il worker ha 6 parti; con tantissima
  energia si ferma a 48; con 150 non si può costruire niente;
- `first_worker_uses_the_energy_there_is`: senza worker, con 300 di energia su 800, crea
  subito un worker da 200 e ne salva il ruolo nella memoria;
- `two_spawns_do_not_spend_the_same_energy`: due spawn nella stessa stanza con 300 di energia
  danno un solo ordine;
- `hostiles_call_a_defender_first`: con un nemico nella stanza, il primo creep è un defender.

### 4. Harvesters comanda solo i worker

Rispetto all'esempio 01, `Harvesters` cambia in due punti:

- non crea più creep: tolti il blocco "Spawn" e le costanti `MAX_CREEPS` e `BODY`;
- subito dopo il controllo su `c.spawning` salta i creep che non sono worker:

```rust
if ctx.state.creeps.get(c.name).map(|m| m.role) != Some(Role::Worker) {
    continue; // other roles have their own systems
}
```

Legge dalla memoria il ruolo del creep e salta ogni creep che non è un worker: i defender, che
avranno un system loro, e i creep senza memoria.

Anche il test cambia: il creep finto deve avere il ruolo `Worker` nella memoria, altrimenti
verrebbe saltato.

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

### Passo 2: Bookkeeping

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

`CreepMem` e `Role` sono tipi tuoi, in `src/bot/state.rs`. Il prelude non li ha, quindi il
file li prende dal loro file: `use crate::bot::state::{CreepMem, Role};`.

### Passo 3: Spawns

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

Nei test trovi due cose nuove: `assert!(condizione)` fallisce se la condizione è falsa, e
`state.creeps["worker-77-0"]` legge dal dizionario la voce con quella chiave.

### Passo 4: Harvesters per i soli worker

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

`"h".into()` trasforma il testo `"h"` in una `String`, il tipo che il dizionario vuole come chiave.

### Passo 5: l'ordine dei system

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
```

L'ordine conta: `Bookkeeping` per primo, così gli altri trovano la memoria già in ordine.

### Passo 6: prova e carica

1. `cargo test`: devono passare anche i test nuovi di `spawns` e di `harvesters`
   (`bookkeeping` non ne ha). Alla fine `test result: ok.`
2. `npm run deploy -- --server mmo` (o il tuo server).
3. Nel gioco, i nuovi creep si chiamano `worker-...`. I creep dell'esempio 01 (`harvester-...`)
   restano senza ruolo riconosciuto: Bookkeeping li segna come worker, perché `Worker` è il
   ruolo di default, quindi continuano a lavorare.

---

## Regole della memoria

- **Chiavi stabili.** Nella memoria usa nomi o `id`, mai posizioni nelle liste: quelle
  cambiano da un tick all'altro.
- **Ogni campo con un default.** Con `#[serde(default)]` la memoria salvata da una versione
  precedente del bot si carica ancora anche dopo che hai aggiunto un campo. Lo vedrai nell'esempio 03.
- **Se la memoria non si carica** (per esempio hai cambiato il tipo di un campo), in console compare:

  ```text
  BotState: segment 0 could not be loaded, the bot starts with an empty state (...). Reason: ...
  ```

  Il bot riparte con la memoria vuota, e Bookkeeping ricostruisce i ruoli dai nomi.
- **Al massimo 100 KB.** Se la memoria li supera non viene salvata, e la console lo dice.

## Se non funziona

| Cosa vedi | Cosa vuol dire | Cosa fare |
|---|---|---|
| `cargo test` dice `unresolved import` o `cannot find` per `CreepMem` o `Role` | `src/bot/state.rs` non è stato sostituito, o manca un pezzo | ricopia il passo 1 |
| avvisi (`warning`) come `unused import` o `constant MAX_CREEPS is never used` | in `harvesters.rs` è rimasto un pezzo dell'esempio 01 | sostituisci tutto il file con quello del passo 4 |
| nel gioco nascono ancora creep `harvester-...` | `harvesters.rs` è ancora quello dell'esempio 01, che crea creep per conto suo | sostituisci tutto il file con quello del passo 4 |
| nel gioco i creep restano fermi | `Harvesters` non li riconosce come worker | controlla che `Bookkeeping` sia in `ALL`, prima degli altri |
| `spawnCreep(...) returned ERR_NAME_EXISTS` | esiste già un creep con quel nome | succede solo se crei creep a mano con nomi come `worker-1234-0` |

## Riepilogo

- Quello che deve durare più di un tick va in `BotState`, con nomi o `id` come chiavi.
- `HashMap` è un dizionario chiave → valore; `HashSet` è un insieme senza doppioni.
- `enum` è un tipo che può essere una sola tra alcune scelte; `match` sceglie in base al valore.
- `#[derive(...)]` aggiunge capacità standard a un tipo; `Serialize`/`Deserialize` servono per salvarlo.
- L'ordine in `ALL` conta: chi prepara i dati per gli altri va per primo.

Nel prossimo esempio il worker impara a ricordare anche cosa sta facendo:
[03 · Macchina a stati](03-macchina-a-stati.md).
