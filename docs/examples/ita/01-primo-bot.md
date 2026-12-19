# 01 · Il primo bot: raccogliere energia e potenziare il controller

## Cosa ottieni

In questo esempio scriviamo il primo system del bot. Alla fine il bot fa questo, da solo, a ogni
tick:

1. se hai meno di 3 creep, ne fa creare uno nuovo allo spawn;
2. ogni creep va alla source più vicina e raccoglie energia finché è pieno;
3. poi porta l'energia al controller e la usa per potenziarlo;
4. quando è vuoto torna alla source, e il giro ricomincia.

È il ciclo base di ogni bot di Screeps: potenziando il controller la stanza sale di livello e
sblocchi edifici nuovi.

## Prima di iniziare

- Hai letto [00 · Concetti di base](00-concetti.md).
- Hai fatto i passi di "Getting started" del [README](../../../README.md#getting-started):
  `cargo test` funziona e sai caricare il bot.
- Nel gioco hai una stanza con uno spawn.

## Il piano

Ecco cosa deve fare il bot, in italiano:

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

Le distanze vengono dalle regole del gioco: per raccogliere il creep deve essere **accanto** alla
source (distanza 1); per potenziare il controller basta essere a **distanza 3** o meno.

---

## Passo 1: crea il system

Crea il file `src/bot/harvesters.rs` e incollaci tutto questo:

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

`use crate::prelude::*;` porta nel file tutti gli strumenti dello starter. Le due costanti sono
quanti creep vuole il bot e il corpo di ogni creep: una parte `WORK` per raccogliere e potenziare,
una `CARRY` per portare fino a 50 di energia e una `MOVE` per camminare, per 200 di energia in
tutto. `Harvesters` è il system: lo starter chiama la sua funzione `run` una volta per tick.

`run` fa due cose. Prima, se i creep sono meno di 3, cerca uno spawn libero con abbastanza energia
e gli ordina di creare un creep di nome `harvester-` seguito dal numero del tick. `free` è un
`Option`: `Some(posizione)` se lo spawn c'è, `None` se non c'è, e `if let Some(i)` esegue il
blocco solo nel primo caso. Poi guarda i creep uno alla volta, salta quelli che stanno nascendo, e
per ogni creep decide: se è vuoto, o è alla source e ha ancora spazio, raccoglie o cammina verso
la source; altrimenti potenzia il controller o ci cammina. `MoveToOpt::Range(1)` è l'opzione
`{ range: 1 }` del gioco: fermati a distanza 1.

Gli ordini non vengono eseguiti subito: `ctx.out.push` li mette in coda, e JS li esegue alla fine
del tick. `Section::Creeps.at(i)` indica il creep in posizione `i` della lista, e vale solo in
questo tick.

Il test in fondo costruisce un mondo finto, con un creep vuoto e due source, ci esegue
`Harvesters` e controlla che esca un solo ordine: raccogliere dalla source accanto.
`#[cfg(test)]` tiene il test fuori dal bot che carichi nel gioco.

## Passo 2: aggiungi il system alla lista

Apri `src/bot/mod.rs` e sostituisci tutto il contenuto con questo:

```rust
// src/bot/mod.rs
//! Your bot: one `System` per file in this folder, listed in `ALL`.

pub mod state;

mod harvesters;

use crate::prelude::*;

/// Execution order for every tick. Earlier systems push their intents first.
pub const ALL: &[&dyn System] = &[&harvesters::Harvesters];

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

`mod harvesters;` dice a Rust di compilare il file nuovo. `ALL` è la lista dei system che girano a
ogni tick, nell'ordine in cui sono scritti. Il resto c'era già: `systems` sceglie quali system di
`ALL` girano in ogni tick (per ora tutti, lo cambiamo nell'esempio 04), `pub mod state;` è la
memoria del bot, che usa l'esempio 02, e le ultime righe sono le impostazioni della memoria del
gioco, che gli esempi lasciano come sono.

## Passo 3: prova con `cargo test`

Nel terminale, dentro la cartella del progetto:

```powershell
cargo test
```

Tra le righe deve comparire:

```text
test bot::harvesters::tests::empty_creep_harvests_the_closest_source ... ok
```

e alla fine `test result: ok.` con `0 failed`. Se invece compare un errore, guarda
[Se non funziona](#se-non-funziona).

## Passo 4: carica il bot e guardalo lavorare

```powershell
npm run deploy -- --server mmo
```

(o il tuo server). Nel gioco, apri la console e guarda la stanza:

1. compaiono alcune righe `startup deferred...` e poi `WASM loaded...`;
2. appena lo spawn ha 200 di energia, crea un creep di nome `harvester-` seguito dal numero del
   tick (ci mette 9 tick);
3. il creep va alla source, raccoglie finché è pieno, poi va verso il controller e lo potenzia;
4. gli altri due creep arrivano piano piano: lo spawn si ricarica da solo di 1 energia per tick,
   quindi può creare un creep ogni 200 tick circa.

In console compaiono anche delle righe `[intents]` con `ERR_TIRED`: sono normali. Un creep con una
sola parte `MOVE`, quando porta energia, ogni tanto deve fermarsi un tick.

## Passo 5: stampa qualcosa in console

In `src/bot/harvesters.rs`, subito dopo `let world = ctx.world;`, aggiungi:

```rust
if world.time.is_multiple_of(10) {
    log!("tick {}: {} creeps", world.time, world.creeps.len());
}
```

Ricarica il bot con lo stesso comando del passo 4. Ogni 10 tick la console mostra una riga come
questa:

```text
tick 1230: 3 creeps
```

`log!` costruisce il testo come `format!`: ogni `{}` viene sostituito dal valore dopo, qui il numero
del tick e quello dei creep. Prova a cambiare il testo e a ricaricare: `log!` è il modo più
semplice per vedere cosa sta facendo il bot.

---

## Se non funziona

### Errori di `cargo test`

| Cosa vedi | Cosa vuol dire | Cosa fare |
|---|---|---|
| `cannot find ... in this scope` | Rust non trova un nome | controlla di aver copiato anche gli `use` in cima al file, e di aver scritto bene il nome |
| `file not found for module` | `mod.rs` cita un file che non esiste | controlla il nome e la cartella del file: deve essere `src/bot/harvesters.rs` |
| `expected ...` con una riga indicata | manca o avanza una parentesi, una graffa o un `;` | confronta quella riga con il file del passo 1 |
| `test ... FAILED` | il codice compila, ma il test dà un risultato diverso da quello atteso | leggi i due valori stampati sotto `assertion` (`left` e `right`): quello che è uscito e quello atteso |

### Nel gioco

| Cosa vedi | Cosa vuol dire | Cosa fare |
|---|---|---|
| solo `startup deferred...` per molti tick | lo starter aspetta di avere 1500 di CPU di riserva (bucket) | aspetta: si sblocca da solo |
| `WASM loaded`, ma non succede niente | il system non gira, oppure lo spawn non ha ancora 200 di energia | controlla `ALL` in `mod.rs`; guarda l'energia dello spawn nel gioco |
| `moveTo(...) returned ERR_TIRED` | il creep è stanco: con una sola parte `MOVE`, quando porta energia deve fermarsi un tick ogni tanto | niente, è normale |
| `harvest(...) returned ERR_NOT_ENOUGH_ENERGY / RESOURCES / EXTENSIONS` | la source è vuota | niente: si ricarica da sola |
| `returned ERR_NOT_IN_RANGE` | l'ordine è partito con il creep troppo lontano | controlla le condizioni sulla distanza, `is_near_to` e `in_range_to` |
| `ERROR: Rust panic at src\bot\harvesters.rs:...` | il codice Rust si è bloccato a quella riga | leggi il motivo sotto al messaggio; il bot riparte da solo al tick dopo |

Come leggere una riga `[intents]`:

```text
creeps[0] [creep harvester-1200].moveTo([source #5bbc...], {range: 1}) returned ERR_TIRED
```

- `creeps[0]` è il riferimento che hai usato in Rust: `Section::Creeps.at(0)`;
- `[creep harvester-1200]` è il creep che c'era in quella posizione;
- `.moveTo(...)` è la funzione del gioco chiamata, con i suoi argomenti;
- `returned ERR_TIRED` è l'errore restituito dal gioco: cosa vogliono dire i codici è in
  [00 · Concetti](00-concetti.md#gli-errori-degli-ordini).

Se le righe `[intents]` sono troppe, in `js_src/bridge.js` metti `LOG_FAILED_INTENTS = false`.

---

## Riepilogo

Ora il tuo bot crea i suoi creep e potenzia il controller da solo.

- Un system è una `struct` con `impl System`, e la sua funzione `run` gira a ogni tick.
- Per farlo girare, aggiungilo alla lista `ALL` in `src/bot/mod.rs`, con `mod nome_file;`.
- Si legge da `ctx.world`; si agisce con `ctx.out.push(...)` e le funzioni delle azioni
  (`creep::harvest`, `spawn::spawn_creep`...).
- `Section::Creeps.at(i)` indica l'elemento `i` di una lista, e vale solo in questo tick.
- Quando un valore può mancare, Rust usa `Option` (`Some` oppure `None`); `if let` e
  `let ... else` servono a gestirlo.
- `log!` stampa in console.

Nel prossimo esempio il bot impara a ricordare: [02 · Stato e ruoli](02-stato-e-ruoli.md).
