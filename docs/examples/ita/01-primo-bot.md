# 01 · Il primo bot: raccogliere energia e potenziare il controller

## Cosa ottieni

Alla fine di questo esempio il bot fa questo, da solo, a ogni tick:

1. se hai meno di 3 creep, ne fa creare uno nuovo allo spawn;
2. ogni creep va alla source più vicina e raccoglie energia finché è pieno;
3. poi porta l'energia al controller e la usa per potenziarlo;
4. quando è vuoto torna alla source, e il giro ricomincia.

È il ciclo base di ogni bot di Screeps: potenziando il controller la stanza sale di livello
e sblocchi edifici nuovi.

## Prima di iniziare

- Hai letto [00 · Concetti di base](00-concetti.md).
- Hai fatto i passi di "Getting started" del [README](../../../README.md#getting-started): `cargo test` funziona e sai caricare il bot.
- Nel gioco hai una stanza con uno spawn.

Tutto il codice di questo esempio va in un file nuovo, `src/systems/harvesters.rs`. Prima
lo leggiamo un pezzo alla volta. Alla fine trovi il file completo da copiare e i passi per
metterlo nel progetto.

## Il piano, in parole

Prima di scrivere codice, ecco cosa deve fare il bot, in italiano:

```text
Se ho meno di 3 creep:
    cerco uno spawn che non sta già lavorando e ha 200 di energia;
    se lo trovo, gli ordino di creare un creep [WORK, CARRY, MOVE].

Per ogni creep:
    se sta ancora nascendo, lo salto (non può fare niente);
    se è vuoto, oppure è vicino alla source e ha ancora spazio:
        se è accanto alla source, raccoglie;
        altrimenti cammina verso la source;
    altrimenti (ha energia ed è lontano dalla source):
        se è entro 3 caselle dal controller, lo potenzia;
        altrimenti cammina verso il controller.
```

Le distanze vengono dalle regole del gioco: per raccogliere il creep deve essere **accanto**
alla source (distanza 1); per potenziare il controller basta essere a **distanza 3** o meno.

Da dove arriva l'energia per creare i creep? In questo esempio i creep non la portano allo
spawn: la usano tutta per il controller. Lo spawn però si ricarica da solo di 1 energia per
tick, finché la stanza ne ha meno di 300. Così ogni 200 tick circa può creare un creep nuovo.

---

## Il codice, pezzo per pezzo

### 1. Prendere gli strumenti: `use`

```rust
use crate::{
    api::{body_cost, creep, spawn, MoveToOpt, Part},
    engine::{Ctx, System},
    world::{closest, Section},
};
```

`use` dice a Rust quali cose di altri file vuoi usare in questo file. `crate` vuol dire "questo
progetto". Le parentesi graffe `{ }` raggruppano più cose dallo stesso posto.

| Cosa | Da dove | A cosa serve |
|---|---|---|
| `body_cost` | `api` | calcola quanta energia costa un corpo |
| `creep` | `api` | le azioni dei creep: `harvest`, `move_to`, `upgrade_controller`... |
| `spawn` | `api` | le azioni degli spawn: `spawn_creep`... |
| `MoveToOpt` | `api` | le opzioni di `move_to`, per esempio `MoveToOpt::Range(1)` (vedi il punto 8) |
| `Part` | `api` | le parti del corpo: `Part::Work`, `Part::Carry`, `Part::Move`... |
| `Ctx`, `System` | `engine` | il contesto del tick e il "contratto" di un system (vedi il punto 3) |
| `closest` | `world` | trova l'elemento più vicino di una lista |
| `Section` | `world` | i nomi delle liste dello snapshot: `Section::Creeps`... |

### 2. Le costanti

```rust
const MAX_CREEPS: usize = 3;
const BODY: [Part; 3] = [Part::Work, Part::Carry, Part::Move];
```

- `const` crea una **costante**: un valore fisso, deciso quando scrivi il codice. Per
  convenzione il nome è tutto in maiuscolo.
- `MAX_CREEPS: usize = 3`: dopo i due punti c'è il **tipo** del valore. `usize` è un numero
  intero senza segno (0, 1, 2...): è il tipo che Rust usa per contare e per le posizioni nelle liste.
- `BODY: [Part; 3]` è un **array**: una lista di lunghezza fissa. `[Part; 3]` vuol dire
  "esattamente 3 elementi di tipo `Part`".
- Il corpo è `WORK` (raccoglie e potenzia), `CARRY` (trasporta fino a 50 di energia) e
  `MOVE` (si muove). Costa 100 + 50 + 50 = 200 di energia.

Se un giorno vuoi 5 creep, ti basta cambiare `3` in `5` in `MAX_CREEPS`.

### 3. Il system: `struct` e `impl`

```rust
pub struct Harvesters;

impl System for Harvesters {
    fn run(&self, ctx: &mut Ctx) {
        let world = ctx.world;

        // ... the code of points 4-9 goes here
    }
}
```

- `pub struct Harvesters;` crea un tipo nuovo che si chiama `Harvesters`. Una `struct` di
  solito contiene dei dati; questa no, perché serve solo come nome a cui attaccare il codice.
  `pub` (pubblico) vuol dire che anche gli altri file lo possono usare: ne avrà bisogno `mod.rs`.
- `impl System for Harvesters` vuol dire "Harvesters è un system". `System` è un **trait**:
  un elenco di funzioni che un tipo promette di avere. Il trait `System` ne chiede una sola, `run`.
- `fn run(&self, ctx: &mut Ctx)` è la funzione che lo starter chiama a ogni tick. `fn` serve a
  definire una funzione. Tra parentesi ci sono i suoi **parametri**:
  - `&self` è il system stesso: qui non serve, ma il trait lo richiede;
  - `ctx: &mut Ctx` è il contesto del tick, con `ctx.world` (leggere), `ctx.state` (ricordare)
    e `ctx.out` (agire). `&mut` vuol dire che la funzione può modificarlo: è così che aggiunge
    ordini a `ctx.out`.
- `let world = ctx.world;` crea una **variabile**: un nome per un valore. Da qui in poi
  scriviamo `world` invece di `ctx.world`, solo per comodità.
- Le righe che iniziano con `//` sono **commenti**: Rust le ignora, servono a chi legge.

### 4. Creare i creep

```rust
// Spawn: the first free spawn makes a creep, while there are fewer than MAX_CREEPS.
// Spawning creeps are in the snapshot too, so the same creep is not ordered twice.
if world.creeps.len() < MAX_CREEPS {
    let free = world
        .spawns
        .iter()
        .position(|s| !s.spawning && s.energy_available >= body_cost(&BODY));
    if let Some(i) = free {
        let name = format!("harvester-{}", world.time);
        ctx.out
            .push(spawn::spawn_creep(Section::Spawns.at(i), &BODY, &name, &[]));
    }
}
```

Riga per riga:

- `if world.creeps.len() < MAX_CREEPS {`: `.len()` dà il numero di elementi della lista.
  Quindi: "se ho meno di 3 creep". La lista contiene anche i creep che stanno nascendo: così,
  mentre un creep nasce, il bot non ne ordina un altro al suo posto.
- `let free = world.spawns.iter().position(|s| ...);`: cerca il primo spawn adatto. Il codice
  è su più righe solo per leggerlo meglio: è un'unica istruzione, che finisce con `;`.
  - `world.spawns` è la lista dei tuoi spawn.
  - `.iter()` la scorre un elemento alla volta.
  - `.position(|s| condizione)` restituisce la posizione del primo spawn per cui la condizione è vera.
  - `|s| ...` è una **closure**: una piccola funzione senza nome, scritta al volo. `s` è lo
    spawn che si sta guardando in quel momento.
  - `!s.spawning`: `!` vuol dire "non". Quindi: lo spawn non sta già creando un creep.
  - `&&` vuol dire "e": devono essere vere tutte e due le condizioni.
  - `s.energy_available >= body_cost(&BODY)`: la stanza ha almeno l'energia che serve per il
    corpo (200). `&BODY` passa `BODY` **in prestito**: la funzione lo legge senza prenderselo.
    In Rust il simbolo `&` si usa così, ovunque passi qualcosa solo da leggere.
- Cosa c'è in `free`? Può darsi che nessuno spawn vada bene, quindi `free` è un **`Option`**:
  `Some(posizione)` se lo spawn c'è, `None` se non c'è. Rust usa `Option` ogni volta che un
  valore potrebbe mancare, e ti obbliga a gestire tutti e due i casi.
- `if let Some(i) = free {`: "se in `free` c'è una posizione, chiamala `i` ed esegui il
  blocco". Se `free` è `None`, il blocco viene saltato.
- `let name = format!("harvester-{}", world.time);`: `format!` costruisce un testo. Le
  graffe `{}` vengono sostituite dal valore che segue, il numero del tick. Il risultato è per
  esempio `"harvester-12345"`. Ogni creep deve avere un nome unico: il numero del tick lo
  garantisce, perché qui si crea al massimo un creep per tick.
- `ctx.out.push(spawn::spawn_creep(Section::Spawns.at(i), &BODY, &name, &[]));`:
  - `spawn::spawn_creep(...)` costruisce l'ordine "spawn, crea un creep con questo corpo e
    questo nome". Nel gioco è la funzione `spawnCreep(body, name, opts)`.
  - `Section::Spawns.at(i)` è lo spawn in posizione `i` nella lista degli spawn.
  - `&[]` vuol dire "nessuna opzione": `[]` è una lista vuota, e `&` la passa in prestito, come
    con `&BODY`. Le opzioni di `spawnCreep` sono facoltative, e una lista vuota le omette. Come
    si scrivono le opzioni lo vedi al punto 8.
  - `ctx.out.push(...)` mette l'ordine in coda. JS lo eseguirà alla fine del tick.
- `ctx.out` e `.push(...)` sono su due righe solo perché la riga era lunga: è la stessa cosa
  di `ctx.out.push(...)`.

### 5. Scorrere i creep

```rust
for (i, c) in world.creeps.iter().enumerate() {
    if c.spawning {
        continue; // it exists, but cannot act yet
    }
    let me = Section::Creeps.at(i);

    // ... points 6-9
}
```

- `for ... in ...` è un **ciclo**: ripete il blocco una volta per ogni elemento.
- `world.creeps.iter()` scorre la lista dei tuoi creep; `.enumerate()` dà anche la
  posizione di ogni elemento.
- A ogni giro `i` è la posizione (0, 1, 2...) e `c` è il creep, con i suoi dati: `c.name`,
  `c.pos`, `c.energy_used`, `c.energy_free`, `c.spawning`.
- `if c.spawning { continue; }`: se il creep sta ancora nascendo, `continue` salta subito al
  creep successivo. Un creep che nasce non può ricevere ordini: il gioco risponderebbe `ERR_BUSY`.
- `let me = Section::Creeps.at(i);` vuol dire "questo creep, quello in posizione `i`". Lo
  mettiamo in una variabile perché ci serve per ogni ordine. Ricorda: vale solo in questo tick.

### 6. Dov'è la source più vicina?

```rust
let source = closest(c.pos, &world.sources);
let at_source = source.is_some_and(|s| c.pos.is_near_to(&world.sources[s].pos));
```

- `closest(posizione, &lista)` restituisce la posizione nella lista dell'elemento più vicino,
  cercando **solo nella stessa stanza**. È un `Option`: `None` se nella stanza non c'è
  nessuna source.
- `c.pos` è la posizione del creep: `x`, `y` e stanza.
- `world.sources[s]` è l'elemento in posizione `s` della lista delle source; `.pos` è la sua posizione.
- `c.pos.is_near_to(...)` è vero se il creep è **accanto** a quella posizione (distanza 1,
  diagonali comprese). In Screeps la distanza è il numero di passi, e un passo in diagonale vale 1.
- `source.is_some_and(|s| ...)` è vero se c'è una source **e** il creep le è accanto.
- Il risultato, `at_source`, è un **`bool`**: un valore che può essere solo `true` (vero) o `false` (falso).

### 7. Raccogliere o potenziare?

```rust
// Harvest when empty, and keep harvesting at the source until full.
if c.energy_used == 0 || (at_source && c.energy_free > 0) {
    // point 8: harvest
} else {
    // point 9: upgrade
}
```

- `c.energy_used` è l'energia che il creep porta; `c.energy_free` è lo spazio che gli resta.
- `==` vuol dire "uguale a" (un solo `=` serve invece a dare un valore a una variabile).
  `||` vuol dire "oppure". `>` vuol dire "maggiore di".
- In parole: "se è vuoto, oppure è già alla source e ha ancora spazio, raccoglie; altrimenti potenzia".

Perché la seconda condizione? Senza, un creep che ha appena raccolto la prima energia non
sarebbe più vuoto, e partirebbe subito verso il controller quasi scarico. Con la seconda
condizione resta alla source finché è pieno. Quando si allontana non è più "alla source",
quindi continua verso il controller finché non si svuota.

### 8. Raccogliere

```rust
let Some(s) = source else { continue };
if at_source {
    ctx.out.push(creep::harvest(me, Section::Sources.at(s)));
} else {
    let opts = [MoveToOpt::Range(1)];
    ctx.out
        .push(creep::move_to(me, Section::Sources.at(s), &opts));
}
```

- `let Some(s) = source else { continue };`: "se c'è una source, chiamala `s`; altrimenti
  salta questo creep". È come `if let`, ma si usa quando nel caso `None` vuoi uscire subito.
- `if at_source { ... } else { ... }`: se è accanto alla source, esegue il primo blocco;
  altrimenti esegue il blocco dopo `else`.
- `creep::harvest(me, Section::Sources.at(s))`: ordina al creep di raccogliere dalla source
  `s`. Nel gioco è `creep.harvest(source)`. Ogni parte `WORK` raccoglie 2 di energia per tick.
- `creep::move_to(me, bersaglio, &opts)`: ordina al creep di camminare verso il
  bersaglio. Nel gioco è `creep.moveTo(target, opts)`: il gioco calcola la strada e a ogni
  tick fa fare un passo al creep.
- `let opts = [MoveToOpt::Range(1)];` costruisce le opzioni di `moveTo`. In JavaScript
  sarebbe `{ range: 1 }`: "fermati quando sei a distanza 1", cioè accanto.
  - Le parentesi quadre `[ ]` creano un array, come `BODY` al punto 2: qui, una lista con
    un'opzione sola.
  - `MoveToOpt::Range(1)` è un'opzione. `MoveToOpt` contiene tutte le opzioni di `moveTo`, con
    i nomi della documentazione ufficiale del gioco: `Range` è `range`, `ReusePath` è
    `reusePath`... Tra parentesi va il valore, del tipo che vuole quell'opzione: un numero per
    `Range`, `true` o `false` per `IgnoreCreeps`.
  - Più opzioni vanno nella stessa lista, separate da virgole:
    `[MoveToOpt::Range(1), MoveToOpt::IgnoreCreeps(true)]`.
  - Un'opzione che non esiste, o un valore del tipo sbagliato, non compila: te ne accorgi
    subito. Con rust-analyzer, quando scrivi `MoveToOpt::` l'editor te le elenca tutte.
- `&opts` passa la lista in prestito a `move_to`, come fa `&BODY` al punto 4. Senza opzioni
  sarebbe `&[]`.

### 9. Potenziare il controller

```rust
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
```

È lo stesso schema del punto 8:

- cerca il controller più vicino nella stessa stanza (`world.controllers` contiene solo i
  controller delle tue stanze); se non c'è, salta il creep;
- `in_range_to(posizione, 3)` è vero se il creep è a distanza 3 o meno;
- se è abbastanza vicino, `upgrade_controller`: usa 1 di energia per parte `WORK`, a ogni tick;
- altrimenti cammina verso il controller e si ferma a distanza 3.

### 10. Il test

Un test prova il system senza il gioco: costruisce un mondo finto, esegue il system e
controlla gli ordini che escono. Si mette in fondo al file:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        engine::run,
        state::BotState,
        world::{Creep, Pos, Source, World},
    };

    fn harvester(x: u32, y: u32, used: u32, free: u32) -> Creep<'static> {
        Creep {
            name: "h",
            pos: Pos::new(x, y, "W1N1"),
            energy_used: used,
            energy_free: free,
            spawning: false,
        }
    }

    #[test]
    fn empty_creep_harvests_the_closest_source() {
        let world = World {
            creeps: vec![harvester(10, 10, 0, 50)],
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
        let out = run(&[&Harvesters], &world, &mut BotState::default());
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

- `#[cfg(test)]` dice a Rust di compilare questa parte **solo** quando esegui `cargo test`.
  Nel bot caricato sul gioco non c'è.
- `mod tests { ... }` crea un **modulo**: un blocco di codice con un nome suo. `use super::*;`
  prende tutto quello che c'è nel resto del file (`Harvesters`, `creep`, `Section`...).
- `fn harvester(...) -> Creep<'static>` è una funzione di aiuto che costruisce un creep finto.
  `-> Creep<'static>` dice che restituisce un `Creep`. `u32` è un numero intero senza segno.
  `'static` è un dettaglio di Rust sulla durata dei testi (`"h"`, `"W1N1"`): nei test si scrive
  sempre così, puoi ignorarlo.
- `Creep { name: "h", ... }` costruisce una `struct` scrivendo un valore per ogni campo.
- `#[test]` segna la funzione come un test: `cargo test` le esegue tutte.
- `World { creeps: ..., sources: ..., ..Default::default() }` costruisce uno snapshot finto:
  - un creep vuoto in (10, 10);
  - due source, una lontana in (40, 40) e una accanto in (11, 11);
  - `vec![...]` costruisce una lista (`Vec`);
  - `..Default::default()` mette tutti gli altri campi al valore vuoto: niente spawn,
    niente controller, tick 0.
- `run(&[&Harvesters], &world, &mut BotState::default())` esegue solo questo system, su questo
  mondo, con una memoria vuota, e restituisce gli ordini prodotti.
- `assert_eq!(a, b)` controlla che `a` e `b` siano uguali. Se sono diversi il test fallisce,
  e `cargo test` mostra tutti e due i valori.
- Cosa ci aspettiamo: un solo ordine, "raccogli dalla source in posizione 1", cioè quella
  accanto. Non c'è nessun ordine di spawn perché nel mondo finto non ci sono spawn.

---

## Mettilo nel progetto

### Passo 1: crea il file del system

Crea il file `src/systems/harvesters.rs` e incollaci tutto questo. È il codice dei punti 1-10,
messo insieme:

```rust
// src/systems/harvesters.rs
//! The simplest bot: creeps harvest energy and bring it to the controller.
//! No state: every decision comes from this tick's snapshot.

use crate::{
    api::{body_cost, creep, spawn, MoveToOpt, Part},
    engine::{Ctx, System},
    world::{closest, Section},
};

const MAX_CREEPS: usize = 3;
const BODY: [Part; 3] = [Part::Work, Part::Carry, Part::Move];

pub struct Harvesters;

impl System for Harvesters {
    fn run(&self, ctx: &mut Ctx) {
        let world = ctx.world;

        // Spawn: the first free spawn makes a creep, while there are fewer than MAX_CREEPS.
        // Spawning creeps are in the snapshot too, so the same creep is not ordered twice.
        if world.creeps.len() < MAX_CREEPS {
            let free = world
                .spawns
                .iter()
                .position(|s| !s.spawning && s.energy_available >= body_cost(&BODY));
            if let Some(i) = free {
                let name = format!("harvester-{}", world.time);
                ctx.out
                    .push(spawn::spawn_creep(Section::Spawns.at(i), &BODY, &name, &[]));
            }
        }

        for (i, c) in world.creeps.iter().enumerate() {
            if c.spawning {
                continue; // it exists, but cannot act yet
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
    use crate::{
        engine::run,
        state::BotState,
        world::{Creep, Pos, Source, World},
    };

    fn harvester(x: u32, y: u32, used: u32, free: u32) -> Creep<'static> {
        Creep {
            name: "h",
            pos: Pos::new(x, y, "W1N1"),
            energy_used: used,
            energy_free: free,
            spawning: false,
        }
    }

    #[test]
    fn empty_creep_harvests_the_closest_source() {
        let world = World {
            creeps: vec![harvester(10, 10, 0, 50)],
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
        let out = run(&[&Harvesters], &world, &mut BotState::default());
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

Le righe che iniziano con `//!` all'inizio del file sono commenti di documentazione: dicono a
cosa serve il file.

### Passo 2: aggiungi il system alla lista

Apri `src/systems/mod.rs` e sostituisci tutto il contenuto con questo:

```rust
// src/systems/mod.rs
//! Your bot logic: one `System` per file, listed in `ALL`.

mod harvesters;

use crate::engine::System;

/// Execution order for every tick. Earlier systems push their intents first.
pub const ALL: &[&dyn System] = &[&harvesters::Harvesters];
```

- `mod harvesters;` dice a Rust: "esiste il file `harvesters.rs` in questa cartella, compilalo".
  Senza questa riga Rust ignora il file.
- `ALL` è la lista dei system che girano a ogni tick, nell'ordine in cui sono scritti.
- `&harvesters::Harvesters` vuol dire "il system `Harvesters` che sta nel file `harvesters`".
  I due punti doppi `::` servono a dire "dentro".
- `&[&dyn System]` è il tipo di `ALL`: una lista di cose che sono dei system. `dyn` permette
  di mettere nella stessa lista system diversi. Non serve capirlo a fondo: si scrive sempre così.

### Passo 3: prova con `cargo test`

Nel terminale, dentro la cartella del progetto:

```text
cargo test
```

Tra le righe deve comparire:

```text
test systems::harvesters::tests::empty_creep_harvests_the_closest_source ... ok
```

e alla fine `test result: ok.` senza nessun `FAILED`. Se invece compare un errore, guarda
"Se non funziona" più sotto.

### Passo 4: carica il bot nel gioco

```text
npm run deploy -- --server mmo
```

Al posto di `mmo` scrivi il server che usi.

### Passo 5: guarda cosa succede

Nel gioco, apri la console:

1. compaiono alcune righe `startup deferred...` e poi `WASM loaded...`;
2. appena lo spawn ha 200 di energia, inizia a creare un creep di nome `harvester-` seguito
   dal numero del tick (ci mette 9 tick);
3. il creep va alla source, raccoglie, poi va verso il controller e lo potenzia;
4. a poco a poco arrivano gli altri due creep.

Nella console vedrai anche delle righe `[intents]` con `ERR_TIRED`: sono normali (vedi sotto).

---

## Stampare qualcosa in console

Per vedere cosa sta facendo il bot puoi stampare dei messaggi con `log!`. Per esempio, nel
punto 3, subito dopo `let world = ctx.world;`:

```rust
if world.time.is_multiple_of(100) {
    log!("tick {}: {} creeps", world.time, world.creeps.len());
}
```

- `log!` funziona come `format!`: ogni `{}` viene sostituito dal valore successivo. Qui il
  primo `{}` diventa il numero del tick e il secondo il numero dei creep, per esempio
  `tick 1200: 3 creeps`.
- `world.time.is_multiple_of(100)` è vero quando il numero del tick è un multiplo di 100
  (100, 200, 300...), quindi il messaggio compare una volta ogni 100 tick. Se stampi a ogni
  tick, la console si riempie subito.
- I messaggi compaiono in console alla fine del tick.

---

## Se non funziona

### Errori di `cargo test`

| Cosa vedi | Cosa vuol dire | Cosa fare |
|---|---|---|
| `cannot find ... in this scope` | Rust non trova un nome | controlla di aver copiato anche gli `use` in cima al file, e di aver scritto bene il nome |
| `file not found for module` | `mod.rs` cita un file che non esiste | controlla il nome e la cartella del file: deve essere `src/systems/harvesters.rs` |
| `expected ...` con una riga indicata | manca o avanza una parentesi, una graffa o un `;` | confronta quella riga con il file completo qui sopra |
| `test ... FAILED` | il codice compila, ma il test dà un risultato diverso da quello atteso | leggi i due valori stampati sotto `assertion` (`left` e `right`): quello che è uscito e quello atteso |

### Nel gioco

| Cosa vedi | Cosa vuol dire | Cosa fare |
|---|---|---|
| solo `startup deferred...` per molti tick | lo starter aspetta di avere 1500 di CPU di riserva (bucket) | aspetta: si sblocca da solo |
| `WASM loaded`, ma non succede niente | il system non gira, oppure lo spawn non ha ancora 200 di energia | controlla `ALL` in `mod.rs`; guarda l'energia dello spawn nel gioco |
| `moveTo(...) returned ERR_TIRED` | il creep è stanco: con una sola parte `MOVE`, quando porta energia deve fermarsi un tick ogni tanto | niente, è normale |
| `harvest(...) returned ERR_NOT_ENOUGH_ENERGY / RESOURCES / EXTENSIONS` | la source è vuota | niente: si ricarica da sola |
| `returned ERR_NOT_IN_RANGE` | l'ordine è partito con il creep troppo lontano | controlla le condizioni sulla distanza (punti 8 e 9) |
| `ERROR: Rust panic at src\systems\harvesters.rs:...` | il codice Rust si è bloccato a quella riga | leggi il motivo sotto al messaggio; il bot riparte da solo al tick dopo |

Come leggere una riga `[intents]`:

```text
creeps[0] [creep harvester-1200].moveTo([source #5bbc...], {range: 1}) returned ERR_TIRED
```

- `creeps[0]` è il riferimento che hai usato in Rust: `Section::Creeps.at(0)`;
- `[creep harvester-1200]` è il creep che c'era in quella posizione;
- `.moveTo(...)` è la funzione del gioco chiamata, con i suoi argomenti;
- `returned ERR_TIRED` è l'errore restituito dal gioco (la tabella degli errori è in
  [00 · Concetti](00-concetti.md)).

Se le righe `[intents]` sono troppe, in `js_src/bridge.js` metti `LOG_FAILED_INTENTS = false`.

---

## Riepilogo

- Un system è una `struct` con `impl System`, e la sua funzione `run` gira a ogni tick.
- Per farlo girare, aggiungilo alla lista `ALL` in `src/systems/mod.rs`, con `mod nome_file;`.
- Si legge da `ctx.world`; si agisce con `ctx.out.push(...)` e le funzioni di `api`.
- `Section::Creeps.at(i)` indica l'elemento `i` di una lista, e vale solo in questo tick.
- Quando un valore può mancare, Rust usa `Option` (`Some` oppure `None`); `if let` e
  `let ... else` servono a gestirlo.

Nel prossimo esempio il bot impara a ricordare: [02 · Stato e ruoli](02-stato-e-ruoli.md).
