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

Tutto il codice di questo esempio va in un file nuovo, `src/bot/harvesters.rs`. Prima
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
use crate::prelude::*;
```

Questa riga porta nel file tutti gli strumenti dello starter: i tipi dello snapshot (`World`,
`Creep`, `Source`...), le funzioni delle azioni (`creep::harvest`, `spawn::spawn_creep`...),
`Section` per indicare gli oggetti, `closest` per trovare il più vicino, e `Ctx` e `System` per
scrivere un system. `crate` vuol dire "questo progetto" e l'`*` finale vuol dire "tutto": basta
questa sola riga in cima a ogni file del tuo bot. La lista completa è in
`src/engine_not_touch/prelude.rs`.

### 2. Le costanti

```rust
const MAX_CREEPS: usize = 3;
const BODY: [Part; 3] = [Part::Work, Part::Carry, Part::Move];
```

Due valori fissi, scritti una volta sola in cima al file così è facile trovarli e cambiarli: quanti
creep vuole il bot, e il corpo che riceve ogni creep. Il corpo è una parte `WORK` per raccogliere e
potenziare, una parte `CARRY` per trasportare fino a 50 di energia e una parte `MOVE` per camminare,
per 100 + 50 + 50 = 200 di energia. Se un giorno vuoi 5 creep, ti basta cambiare `3` in `5` in
`MAX_CREEPS`.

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

`Harvesters` è il system: un tipo vuoto che esiste solo per contenere la funzione `run`.
`impl System for Harvesters` è la promessa che quella funzione c'è, e lo starter la chiama una volta
per tick passandole `ctx`, con le tre cose di ogni tick: `ctx.world` per leggere lo snapshot,
`ctx.state` per ricordare e `ctx.out` per dare ordini. La prima riga dà solo a `ctx.world` il nome
più corto `world`. Tutto il codice dei punti successivi va dentro `run`; le righe che iniziano con
`//` sono commenti, e Rust le ignora.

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

Finché ci sono meno di 3 creep, il bot cerca il primo spawn che non sta già creando un creep e la
cui stanza ha i 200 di energia che costa il corpo. La risposta, `free`, è un `Option`:
`Some(posizione)` se uno spawn così c'è, `None` se non c'è. Rust usa `Option` ogni volta che un
valore potrebbe mancare, e `if let Some(i) = free` esegue il blocco solo quando lo spawn c'è.

In quel caso il bot ordina allo spawn di creare un creep il cui nome, costruito con `format!`, è
`harvester-` seguito dal numero del tick, per esempio `harvester-12345`: il nome è unico perché si
crea al massimo un creep per tick. L'ordine non viene eseguito subito: `ctx.out.push` lo mette in
coda, e JS lo esegue alla fine del tick. I creep che stanno nascendo sono già in `world.creeps`,
quindi il bot non ordina un secondo creep mentre il primo sta nascendo.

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

Ora il bot guarda i suoi creep uno alla volta: `i` è la posizione nella lista e `c` è il creep, con
i suoi dati (`c.name`, `c.pos`, `c.energy_used`...). Un creep che sta ancora nascendo viene saltato
con `continue`: non può ancora ricevere ordini, e il gioco risponderebbe `ERR_BUSY`. Per tutti gli
altri, `me` è il modo di indicare il creep negli ordini, "il creep in posizione `i`", e vale solo in
questo tick.

### 6. Dov'è la source più vicina?

```rust
let source = closest(c.pos, &world.sources);
let at_source = source.is_some_and(|s| c.pos.is_near_to(&world.sources[s].pos));
```

Per ogni creep il bot trova la source più vicina e controlla se il creep le è già accanto. `closest`
cerca solo nella stanza del creep, e dà `None` se lì non c'è nessuna source. "Accanto" vuol dire a
distanza 1, diagonali comprese: in Screeps la distanza è il numero di passi, e un passo in diagonale
vale 1. La risposta, `at_source`, è un `bool`: `true` (vero) o `false` (falso).

### 7. Raccogliere o potenziare?

```rust
// Harvest when empty, and keep harvesting at the source until full.
if c.energy_used == 0 || (at_source && c.energy_free > 0) {
    // point 8: harvest
} else {
    // point 9: upgrade
}
```

Questa è la decisione del bot: il creep raccoglie se è vuoto, oppure se è già alla source e ha
ancora spazio; altrimenti va a potenziare il controller. La seconda condizione è importante. Senza,
un creep che ha appena raccolto la prima energia non sarebbe più vuoto, e partirebbe verso il
controller quasi scarico. Con la seconda condizione resta alla source finché è pieno; quando si
allontana non è più "alla source", quindi continua verso il controller finché non ha usato tutta la
sua energia.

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

Se nella stanza non c'è nessuna source, `let ... else` salta il creep. Se il creep è accanto alla
source raccoglie (ogni parte `WORK` raccoglie 2 di energia per tick); altrimenti ci cammina con
`move_to`, il `moveTo` del gioco, che calcola la strada e a ogni tick fa fare un passo al creep.

`MoveToOpt::Range(1)` è l'opzione `{ range: 1 }` di JavaScript: "fermati a distanza 1", cioè accanto
alla source. Le opzioni hanno i nomi della documentazione ufficiale (`Range` è `range`, `ReusePath`
è `reusePath`...), se sono più di una vanno nella stessa lista separate da virgole, e senza opzioni
si scrive `&[]`. Un'opzione che non esiste, o un valore del tipo sbagliato, non compila; con
rust-analyzer, quando scrivi `MoveToOpt::` l'editor te le elenca tutte.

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

È lo stesso schema del punto 8, con il controller. Il bot cerca il tuo controller più vicino nella
stanza del creep (se non c'è, il creep viene saltato). Se il creep è entro 3 caselle lo potenzia,
usando 1 di energia per parte `WORK` a ogni tick; altrimenti cammina verso il controller e si ferma
a distanza 3.

### 10. Il test

Un test prova il system senza il gioco: costruisce un mondo finto, esegue il system e
controlla gli ordini che escono. Si mette in fondo al file:

```rust
#[cfg(test)]
mod tests {
    use super::*;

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

Il test costruisce un mondo finto con un creep vuoto in (10, 10) e due source, una lontana in (40,
40) e una accanto in (11, 11), e ci esegue solo `Harvesters`, con una memoria vuota. Con
`assert_eq!` controlla che esca un solo ordine: "raccogli dalla source in posizione 1", cioè quella
accanto. Non c'è nessun ordine di spawn, perché nel mondo finto non ci sono spawn.
`..Default::default()` riempie tutti i campi di `World` che il test non scrive (niente spawn, niente
controller, tick 0), e `#[cfg(test)]` tiene tutto questo codice fuori dal bot che carichi nel gioco.

---

## Mettilo nel progetto

### Passo 1: crea il file del system

Crea il file `src/bot/harvesters.rs` e incollaci tutto questo. È il codice dei punti 1-10,
messo insieme:

```rust
// src/bot/harvesters.rs
//! The simplest bot: creeps harvest energy and bring it to the controller.
//! No state: every decision comes from this tick's snapshot.

use crate::prelude::*;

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

Apri `src/bot/mod.rs` e sostituisci tutto il contenuto con questo:

```rust
// src/bot/mod.rs
//! Your bot: one `System` per file in this folder, listed in `ALL`.

pub mod state;

mod harvesters;

use crate::prelude::*;

/// Execution order for every tick. Earlier systems push their intents first.
pub const ALL: &[&dyn System] = &[&harvesters::Harvesters];
```

`mod harvesters;` dice a Rust di compilare il file nuovo: senza questa riga il file viene ignorato.
`ALL` è la lista dei system che girano a ogni tick, nell'ordine in cui sono scritti, e
`&harvesters::Harvesters` è il system `Harvesters` del file `harvesters`. `pub mod state;` c'era
già: è la memoria del bot, che usa l'esempio 02.

### Passo 3: prova con `cargo test`

Nel terminale, dentro la cartella del progetto:

```text
cargo test
```

Tra le righe deve comparire:

```text
test bot::harvesters::tests::empty_creep_harvests_the_closest_source ... ok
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

Ogni 100 tick in console compare una riga come `tick 1200: 3 creeps`. `log!` costruisce il testo
come fa `format!` al punto 4: ogni `{}` viene sostituito dal valore successivo, qui il numero del
tick e il numero dei creep. Stampare solo una volta ogni 100 tick tiene la console leggibile; i
messaggi compaiono alla fine del tick.

---

## Se non funziona

### Errori di `cargo test`

| Cosa vedi | Cosa vuol dire | Cosa fare |
|---|---|---|
| `cannot find ... in this scope` | Rust non trova un nome | controlla di aver copiato anche gli `use` in cima al file, e di aver scritto bene il nome |
| `file not found for module` | `mod.rs` cita un file che non esiste | controlla il nome e la cartella del file: deve essere `src/bot/harvesters.rs` |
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
| `ERROR: Rust panic at src\bot\harvesters.rs:...` | il codice Rust si è bloccato a quella riga | leggi il motivo sotto al messaggio; il bot riparte da solo al tick dopo |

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
- Per farlo girare, aggiungilo alla lista `ALL` in `src/bot/mod.rs`, con `mod nome_file;`.
- `use crate::prelude::*;` in cima al file ti dà tutti gli strumenti dello starter.
- Si legge da `ctx.world`; si agisce con `ctx.out.push(...)` e le funzioni delle azioni
  (`creep::harvest`, `spawn::spawn_creep`...).
- `Section::Creeps.at(i)` indica l'elemento `i` di una lista, e vale solo in questo tick.
- Quando un valore può mancare, Rust usa `Option` (`Some` oppure `None`); `if let` e
  `let ... else` servono a gestirlo.

Nel prossimo esempio il bot impara a ricordare: [02 · Stato e ruoli](02-stato-e-ruoli.md).
