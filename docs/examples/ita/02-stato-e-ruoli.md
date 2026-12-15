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

Per ricordare le cose tra un tick e l'altro c'è `BotState`, nel file `src/state.rs`
(vedi [00 · Concetti](00-concetti.md), "BotState: la memoria"). Ci salveremo il ruolo di
ogni creep, usando il suo nome come chiave.

Come protezione in più, il ruolo lo scriviamo anche nel nome del creep: `worker-1234-0`,
`defender-1300-0`. Così, se la memoria va persa, il bot può ricostruirla leggendo i nomi.

## Il piano

| Pezzo | File | Cosa fa |
|---|---|---|
| la memoria | `src/state.rs` | per ogni nome di creep, ricorda il suo ruolo |
| `Bookkeeping` (contabilità) | `src/systems/bookkeeping.rs` | tiene in ordine la memoria: toglie i creep morti, aggiunge quelli che mancano |
| `Spawns` | `src/systems/spawns.rs` | decide quale ruolo creare e con che corpo |
| `Harvesters`, modificato | `src/systems/harvesters.rs` | non crea più creep (ora lo fa `Spawns`) e comanda solo i worker |

---

## Il codice, pezzo per pezzo

### 1. La memoria: `src/state.rs`

#### Gli `use`

```rust
use std::collections::HashMap;

use serde::{Deserialize, Serialize};
```

- `std` è la libreria standard di Rust: le cose che Rust ha già pronte. `HashMap` è spiegato qui sotto.
- `serde` è una libreria (già inclusa nel progetto) che converte i dati in JSON e da JSON.
  Serve a salvare la memoria nel memory segment e a ricaricarla.

#### `BotState`

```rust
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BotState {
    /// What each creep must remember, by creep name.
    pub creeps: HashMap<String, CreepMem>,
}
```

- `pub struct BotState { ... }` è una `struct` con dei campi. Qui c'è un solo campo, `creeps`.
- `HashMap<String, CreepMem>` è un **dizionario**: associa una **chiave** a un **valore**.
  Qui la chiave è il nome del creep e il valore è la sua memoria (`CreepMem`). Con
  `state.creeps.get("Bob")` trovi la memoria di Bob.
- `String` è un testo che il programma possiede e può tenere quanto vuole. I nomi in `world`
  invece sono `&str`, testi presi in prestito dallo snapshot, che spariscono a fine tick. La
  memoria deve durare più di un tick, quindi usa `String`.
- `#[derive(...)]` chiede a Rust di scrivere da solo alcune capacità standard del tipo:
  - `Debug`: si può stampare per controllarlo;
  - `Default`: ha un valore "vuoto" (qui: un dizionario vuoto);
  - `Serialize`, `Deserialize`: si può convertire in JSON e ricostruire dal JSON.
- `#[serde(default)]`: se nel JSON salvato manca un campo, usa il suo valore vuoto. È quello
  che permette di aggiungere campi nuovi senza perdere la memoria salvata (lo vedrai nell'esempio 03).
- Le righe con `///` sono commenti di documentazione, come `//!` ma per la riga sotto.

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

- Per ora un creep ricorda solo il suo ruolo, nel campo `role`.
- `Clone` (nel `derive`) permette di farne una copia con `.clone()`.
- `impl CreepMem { ... }` aggiunge delle funzioni al tipo `CreepMem`.
- `pub fn new(role: Role) -> Self` è una funzione che costruisce una `CreepMem`. Si usa così:
  `CreepMem::new(Role::Worker)`. `-> Self` vuol dire "restituisce un valore di questo stesso tipo".
- `Self { role }` costruisce la struct: è un modo breve di scrivere `Self { role: role }`.
  In Rust l'ultima espressione di una funzione, senza `;`, è il valore restituito.
- Perché una funzione `new` invece di scrivere `CreepMem { role }` dappertutto? Nell'esempio
  03 aggiungeremo un campo: basterà cambiare `new`, e il codice che la usa resterà uguale.

#### `Role`: i ruoli

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    #[default]
    Worker,
    Defender,
}
```

- `enum` crea un tipo che può essere **una sola** tra le scelte elencate. Un `Role` è o
  `Role::Worker` o `Role::Defender`, niente altro.
- Cosa aggiunge il `derive`:
  - `Copy`: si copia da solo, come un numero, senza `.clone()`;
  - `PartialEq`, `Eq`: si può confrontare con `==`;
  - `Hash`: si può usare come chiave di un dizionario (serve in `Spawns`);
  - `Default`, insieme a `#[default]` su `Worker`: il ruolo "vuoto" è `Worker`.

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

- `ALL` è la lista di tutti i ruoli.
- `prefix` restituisce la parola con cui inizia il nome dei creep di quel ruolo.
  - `match self { ... }` sceglie in base al valore: per ogni caso possibile (`=>`) dice cosa
    restituire. Rust controlla che tu abbia scritto tutti i casi: se aggiungi un ruolo e
    dimentichi di aggiungerlo qui, non compila.
  - `&'static str` è un testo scritto direttamente nel codice, che quindi esiste sempre.
- `from_name` fa il contrario: da `"worker-1234-0"` ricava `Role::Worker`.
  - `name.split('-')` taglia il testo a ogni `-`: `"worker"`, `"1234"`, `"0"`.
  - `.next()` prende il primo pezzo. È un `Option`, perché il testo potrebbe essere vuoto.
  - Il `?` finale vuol dire: "se è `None`, esci subito dalla funzione restituendo `None`".
  - `Role::ALL.into_iter().find(|r| r.prefix() == prefix)` scorre tutti i ruoli e restituisce
    il primo il cui prefisso è uguale al primo pezzo del nome. Anche `find` restituisce un
    `Option`: `None` se nessun ruolo corrisponde, per esempio per un creep chiamato "Bob".

### 2. Bookkeeping: tenere in ordine la memoria

`Bookkeeping` deve girare **per primo**: così tutti gli altri system trovano la memoria di
ogni creep già pronta.

```rust
let world = ctx.world;
let creeps = &mut ctx.state.creeps;
```

`creeps` è una scorciatoia per `ctx.state.creeps`, cioè il dizionario della memoria. `&mut`
perché lo modificheremo.

#### Togliere i creep morti

```rust
// Dead creeps. A creep ordered last tick is already in the snapshot (spawning).
let alive: HashSet<&str> = world.creeps.iter().map(|c| c.name).collect();
creeps.retain(|name, _| alive.contains(name.as_str()));
```

- `HashSet` è un **insieme**: una raccolta senza doppioni, in cui chiedere "c'è questo
  elemento?" è velocissimo. Come `HashMap`, viene dalla libreria standard: in cima al file
  c'è `use std::collections::HashSet;`.
- `world.creeps.iter().map(|c| c.name)` scorre i creep e trasforma ognuno nel suo nome.
- `.collect()` raccoglie i risultati nel tipo scritto a sinistra, `HashSet<&str>`. Alla fine
  `alive` è l'insieme dei nomi dei creep vivi.
- `creeps.retain(|name, _| condizione)` tiene nel dizionario solo le voci per cui la condizione
  è vera, e cancella le altre. Qui tiene solo i nomi che sono tra i vivi: i creep morti
  spariscono dalla memoria.
- `_` vuol dire "questo parametro non mi interessa" (è la memoria del creep).
- `name.as_str()` trasforma la `String` in `&str`, per poterla cercare in `alive`.

Un dettaglio: quando ordini di creare un creep al tick 100, al tick 101 quel creep è già in
`world.creeps`, con `spawning` vero. Quindi la sua memoria non viene cancellata mentre nasce.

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

- `for c in &world.creeps` scorre i creep. Qui non serve la posizione, quindi niente `enumerate`.
- `creeps.entry(chiave)` è il "posto" di quella chiave nel dizionario, che sia pieno o vuoto.
  `c.name.to_owned()` copia il nome da `&str` a `String`, perché il dizionario tiene `String`.
- `.or_insert_with(|| ...)`: se il posto è vuoto, lo riempie con il risultato della closure; se
  c'è già una memoria, non fa niente. `||` è una closure senza parametri.
- `Role::from_name(c.name).unwrap_or_default()`: il ruolo letto dal nome; se il nome non
  contiene un ruolo conosciuto (`None`), usa il ruolo di default, `Worker`.

Quando succede che un creep non abbia memoria? La memoria viene salvata ogni 10 tick. Se il
bot si riavvia, riparte dall'ultimo salvataggio, e i creep nati dopo non ci sono. Oppure hai
creato un creep a mano dall'interfaccia del gioco.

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

- `let mut`: in Rust una variabile non si può cambiare, a meno che non sia dichiarata con `mut`.
  `count` cambia (ci aggiungiamo i conteggi), quindi serve `mut`.
- La chiave `(&str, Role)` è una **tupla**: una coppia di valori. Qui è (nome della stanza,
  ruolo). Quindi in `count` alla chiave `("W1N1", Role::Worker)` c'è il numero di worker in W1N1.
- `HashMap::new()` crea un dizionario vuoto.
- `ctx.state.creeps.get(c.name)` cerca la memoria del creep: è un `Option`.
- `*count.entry(chiave).or_default() += 1;` prende il contatore di quella chiave (se non c'è,
  lo crea a 0) e gli aggiunge 1. L'asterisco `*` vuol dire "il valore a cui punta": serve
  perché `entry` restituisce un riferimento al numero, non il numero. Basta ricordare lo schema.

#### Stanze attaccate ed energia già spesa

```rust
let under_attack: HashSet<&str> = world.hostiles.iter().map(|h| h.pos.room).collect();
// energy already spent this tick, per room: spawns in the same room share it
let mut spent: HashMap<&str, u32> = HashMap::new();
```

- `under_attack` è l'insieme delle stanze in cui c'è almeno un nemico.
- `spent` tiene, per ogni stanza, l'energia già usata in questo tick. Serve perché tutti gli
  spawn della stessa stanza usano la stessa energia: se due spawn la vedono, non devono
  spenderla tutti e due. `u32` è un numero intero senza segno.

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

- Si salta lo spawn che sta già creando un creep.
- `n` è una closure salvata in una variabile: `n(Role::Worker)` dice quanti worker ci sono
  nella stanza dello spawn. `.copied()` trasforma il riferimento al numero nel numero;
  `.unwrap_or(0)` vuol dire "se non c'è la voce, 0".
- `let role = if ... { A } else if ... { B } else { continue };`: in Rust un `if` può dare un
  valore. Qui `role` diventa `Role::Defender` oppure `Role::Worker`. Nell'ultimo caso
  `continue` passa allo spawn successivo, perché la stanza non ha bisogno di niente.
- La regola, in parole: se nella stanza ci sono nemici e nessun defender, crea un defender;
  altrimenti, se ci sono meno di 4 worker, crea un worker; altrimenti niente.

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

- `available` è l'energia della stanza meno quella già usata in questo tick da altri spawn.
  `saturating_sub` è una sottrazione che si ferma a 0 invece di andare sotto zero (un `u32`
  non può essere negativo).
- `body_for(role, available)` costruisce il corpo più grande che si può pagare con l'energia
  che c'è adesso (vedi sotto).
- Se il corpo è vuoto, l'energia non basta neanche per il corpo più piccolo: `continue`, si
  riprova al tick successivo, quando ci sarà più energia.

#### Dare l'ordine e ricordare il ruolo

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

- Il nome è ruolo, tick e posizione dello spawn: per esempio `worker-1234-0`. È unico,
  perché nello stesso tick ogni spawn crea al massimo un creep.
- `spawn_creep` è lo stesso ordine dell'esempio 01.
- `ctx.state.creeps.insert(name, ...)` salva subito il ruolo nella memoria, sotto il nome del
  nuovo creep. Il creep non esiste ancora, ma al tick dopo sarà in `world.creeps` e
  Bookkeeping troverà la sua memoria. Se invece la creazione fallisce, il creep non compare
  mai e Bookkeeping cancella la voce.
- Le ultime due righe aggiornano i conti per gli spawn successivi della stessa stanza: un
  creep in più di quel ruolo, e l'energia spesa.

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

- Ogni ruolo ha un'**unità**: worker `[WORK, CARRY, MOVE]` (200), defender `[ATTACK, MOVE]` (130).
- `budget / body_cost(unit)`: quante unità si possono pagare. La divisione tra interi taglia i
  decimali: con 450 di energia, 450 / 200 = 2.
- `as usize` converte il numero nel tipo `usize`.
- `repeats.min(MAX_PARTS / unit.len())` non supera il limite di 50 parti: per i worker al
  massimo 16 unità (48 parti).
- `unit.repeat(n)` ripete la lista `n` volte: con 2 unità, `[WORK, CARRY, MOVE, WORK, CARRY, MOVE]`.
- `Vec<Part>` è una lista di parti di lunghezza variabile.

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

- `ctx.state.creeps.get(c.name)` cerca la memoria del creep (un `Option<&CreepMem>`).
- `.map(|m| m.role)` trasforma il contenuto dell'`Option`: da memoria a ruolo. Se era `None`, resta `None`.
- `!= Some(Role::Worker)` vuol dire "diverso da: c'è, ed è un worker". Quindi salta i
  defender e i creep senza memoria.

Anche il test cambia: il creep finto deve avere il ruolo `Worker` nella memoria, altrimenti
verrebbe saltato.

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

Crea `src/systems/bookkeeping.rs`:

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

### Passo 3: Spawns

Crea `src/systems/spawns.rs`:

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

Nei test trovi due cose nuove: `assert!(condizione)` fallisce se la condizione è falsa, e
`state.creeps["worker-77-0"]` legge dal dizionario la voce con quella chiave.

### Passo 4: Harvesters per i soli worker

Sostituisci tutto il contenuto di `src/systems/harvesters.rs` con questo:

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

`"h".into()` trasforma il testo `"h"` in una `String`, il tipo che il dizionario vuole come chiave.

### Passo 5: l'ordine dei system

Sostituisci tutto il contenuto di `src/systems/mod.rs` con questo:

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
| `cargo test` dice `unresolved import` o `cannot find` per `CreepMem` o `Role` | `src/state.rs` non è stato sostituito, o manca un pezzo | ricopia il passo 1 |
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
