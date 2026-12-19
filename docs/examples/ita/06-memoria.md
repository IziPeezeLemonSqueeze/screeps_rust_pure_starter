# 06 · Memoria: un segment e `Memory`

## Cosa ottieni

In questo esempio aggiungiamo al bot due cose:

- delle **statistiche** che restano anche quando ricarichi il codice: quanti tick ha contato il
  bot e il massimo di creep avuti insieme. Le teniamo in un **memory segment**, uno dei 100 spazi
  di memoria da 100 KB che il gioco dà a ogni giocatore;
- un modo per **parlare al bot dalla console del gioco**: scrivi `Memory.say = "ciao"` e tutti i
  tuoi creep dicono "ciao". Per questo usiamo `Memory`, la memoria che usano i bot scritti in
  JavaScript.

Lo facciamo in due parti. Alla fine di ognuna carichi il bot e vedi il risultato nel gioco.

## Prima di iniziare

Hai finito l'[esempio 04](04-difesa.md) e funziona. L'esempio 05 non serve.

---

## Parte 1: le statistiche in un segment

### Passo 1: crea il system Statistics

Crea `src/bot/statistics.rs`:

```rust
// src/bot/statistics.rs
use serde::{Deserialize, Serialize};

use crate::prelude::*;

/// The memory segment of the statistics: `load_segments` (mod.rs) loads it.
pub const SEGMENT: u8 = 1;

/// What the segment holds, as JSON.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    pub ticks: u32,
    pub most_creeps: usize,
}

/// Counts the ticks and the most creeps seen together, in segment `SEGMENT`.
pub struct Statistics;

impl System for Statistics {
    fn run(&self, ctx: &mut Ctx) {
        if let Some(seg) = ctx.segments.get_mut(SEGMENT) {
            let mut stats: Stats = seg.read().unwrap_or_default();
            stats.ticks += 1;
            stats.most_creeps = stats.most_creeps.max(ctx.world.creeps.len());
            seg.save(&stats);
            if ctx.world.time.is_multiple_of(10) {
                log!(
                    "stats: {} ticks, at most {} creeps",
                    stats.ticks,
                    stats.most_creeps
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_in_the_segment() {
        let world = World {
            creeps: vec![
                Creep {
                    name: "a",
                    ..Default::default()
                },
                Creep {
                    name: "b",
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let mut storage =
            Storage::default().with_segment(SEGMENT, r#"{"ticks":4,"most_creeps":1}"#);
        run_with(
            &[&Statistics],
            &world,
            &mut BotState::default(),
            &mut storage,
        );
        assert_eq!(
            storage.take_segment_saves(),
            vec![(SEGMENT, r#"{"ticks":5,"most_creeps":2}"#.to_string())]
        );
    }

    #[test]
    fn waits_for_the_segment() {
        let mut storage = Storage::default();
        run_with(
            &[&Statistics],
            &World::default(),
            &mut BotState::default(),
            &mut storage,
        );
        assert!(storage.take_segment_saves().is_empty());
    }
}
```

`SEGMENT` è il numero del segment che usiamo: l'1, perché lo 0 lo usa già `BotState`. `Stats` è
quello che ci teniamo dentro, salvato come JSON. A ogni tick il system prende il segment con
`ctx.segments.get_mut`, lo legge con `read`, conta il tick, aggiorna il massimo di creep e lo
riscrive con `save`. La prima volta il segment è vuoto: `read` non trova niente e
`unwrap_or_default` parte da zero. Ogni 10 tick il system stampa i numeri in console.

I due test in fondo usano `run_with` al posto di `run`, con uno `Storage`: è una memoria finta,
con dentro i segment che vuoi. Il primo controlla che il system conti, il secondo che non faccia
niente se il segment non c'è.

### Passo 2: chiedi il segment al gioco

Sostituisci tutto il contenuto di `src/bot/mod.rs` con questo:

```rust
// src/bot/mod.rs
//! Your bot: one `System` per file in this folder, listed in `ALL`.

pub mod state;

mod bookkeeping;
mod defenders;
mod spawns;
mod statistics;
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
    &statistics::Statistics,
];

/// The systems to run this tick: without enemies, Towers and Defenders would do nothing.
pub fn systems(_state: &BotState, world: &World) -> Vec<&'static dyn System> {
    if world.hostiles.is_empty() {
        return vec![
            &bookkeeping::Bookkeeping,
            &spawns::Spawns,
            &workers::Workers,
            &statistics::Statistics,
        ];
    }
    log!("enemies in sight: {}", world.hostiles.len());
    ALL.to_vec()
}

// ---- The game's memory: example 06 uses it.
pub const STATE_SEGMENT: u8 = 0;
pub const LOAD_MEMORY: bool = false;

pub fn load_segments(_state: &BotState, _world: &World) -> Vec<u8> {
    vec![statistics::SEGMENT]
}
```

Rispetto all'esempio 04 cambiano due cose: `Statistics` è in fondo ad `ALL` e alla lista senza
nemici di `systems`, e `load_segments` restituisce `vec![statistics::SEGMENT]`. È la lista dei
segment che il gioco deve caricare: lo starter la chiede a ogni tick, e il gioco carica i segment
per il tick dopo. Per questo, al primo tick, il system non trova il segment e non fa niente.

### Passo 3: prova con `cargo test`

```powershell
cargo test
```

Tra le righe ci sono i due test nuovi:

```text
test bot::statistics::tests::counts_in_the_segment ... ok
test bot::statistics::tests::waits_for_the_segment ... ok
```

e alla fine deve esserci `test result: ok.` con `0 failed`.

### Passo 4: carica e guarda la console

```powershell
npm run deploy -- --server mmo
```

(o il tuo server). Apri la console del gioco. Entro una decina di tick compare una riga come
questa, e poi una nuova ogni 10 tick:

```text
stats: 8 ticks, at most 3 creeps
```

Il primo numero cresce di 10 a ogni riga. Il secondo cresce solo quando hai più creep che mai.

### Passo 5: ricarica il codice

Rifai il deploy, con lo stesso comando, e guarda la riga dopo: il conto **non riparte da zero**,
continua da dove era. I dati sono nel segment, cioè nel gioco, e non nel bot: per questo
sopravvivono quando il bot riparte.

---

## Parte 2: un messaggio dalla console con `Memory`

### Passo 6: crea il system Messages

Crea `src/bot/messages.rs`:

```rust
// src/bot/messages.rs
use serde_json::{Map, Value};

use crate::prelude::*;

/// Type `Memory.say = "hello"` in the game console: every creep says it, once.
pub struct Messages;

impl System for Messages {
    fn run(&self, ctx: &mut Ctx) {
        let mut memory: Map<String, Value> = ctx.memory.read().unwrap_or_default();
        if let Some(Value::String(text)) = memory.remove("say") {
            for (i, c) in ctx.world.creeps.iter().enumerate() {
                if !c.spawning {
                    ctx.out
                        .push(creep::say(Section::Creeps.at(i), &text, Some(true)));
                }
            }
            ctx.memory.save(&memory);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creeps_say_the_message_once() {
        let world = World {
            creeps: vec![Creep {
                name: "a",
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut storage = Storage::default().with_memory(r#"{"creeps":{},"say":"hello"}"#);
        let out = run_with(&[&Messages], &world, &mut BotState::default(), &mut storage);
        assert_eq!(
            out,
            vec![creep::say(Section::Creeps.at(0), "hello", Some(true))]
        );
        assert_eq!(
            storage.take_memory_save().as_deref(),
            Some(r#"{"creeps":{}}"#)
        );
    }

    #[test]
    fn no_message_no_change() {
        let mut storage = Storage::default().with_memory(r#"{"creeps":{}}"#);
        let out = run_with(
            &[&Messages],
            &World::default(),
            &mut BotState::default(),
            &mut storage,
        );
        assert!(out.is_empty());
        assert_eq!(storage.take_memory_save(), None);
    }
}
```

`Memory` è un oggetto JSON con chiavi e valori, come `{"creeps": {...}, "say": "ciao"}`. Il system
lo legge tutto come `Map<String, Value>`, una mappa di `serde_json` che tiene qualsiasi chiave. Se
c'è la chiave `say` con un testo, la toglie dalla mappa, fa dire il testo a ogni creep che non sta
nascendo, e salva la mappa: così `say` sparisce da `Memory` e il messaggio viene detto una volta
sola. `Some(true)` rende il messaggio visibile anche agli altri giocatori.

`save` riscrive **tutta** `Memory`. Per questo il system legge tutte le chiavi e le rimette tutte,
tranne `say`: le altre, come `Memory.creeps`, restano com'erano.

I due test mettono una `Memory` finta in uno `Storage`. Con `say`, il creep deve dirlo e `Memory`
va salvata senza `say`; senza `say` non deve succedere niente.

### Passo 7: accendi `Memory`

Sostituisci di nuovo tutto il contenuto di `src/bot/mod.rs`:

```rust
// src/bot/mod.rs
//! Your bot: one `System` per file in this folder, listed in `ALL`.

pub mod state;

mod bookkeeping;
mod defenders;
mod messages;
mod spawns;
mod statistics;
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
    &statistics::Statistics,
    &messages::Messages,
];

/// The systems to run this tick: without enemies, Towers and Defenders would do nothing.
pub fn systems(_state: &BotState, world: &World) -> Vec<&'static dyn System> {
    if world.hostiles.is_empty() {
        return vec![
            &bookkeeping::Bookkeeping,
            &spawns::Spawns,
            &workers::Workers,
            &statistics::Statistics,
            &messages::Messages,
        ];
    }
    log!("enemies in sight: {}", world.hostiles.len());
    ALL.to_vec()
}

// ---- The game's memory: example 06 uses it.
pub const STATE_SEGMENT: u8 = 0;
pub const LOAD_MEMORY: bool = true;

pub fn load_segments(_state: &BotState, _world: &World) -> Vec<u8> {
    vec![statistics::SEGMENT]
}
```

Rispetto al passo 2 cambiano due cose: `Messages` è in fondo ad `ALL` e alla lista senza nemici di
`systems`, e `LOAD_MEMORY` è `true`. Lo starter tiene `Memory` spenta finché non la accendi, perché
leggerla costa CPU: da spenta, `ctx.memory.read()` dà sempre `None`.

### Passo 8: prova e parla al bot

1. `cargo test`: tra i risultati ci sono `creeps_say_the_message_once` e `no_message_no_change`,
   e alla fine `test result: ok.`
2. `npm run deploy -- --server mmo` (o il tuo server).
3. Nella console del gioco scrivi `Memory.say = "ciao"`. Uno o due tick dopo, sopra ogni creep
   compare un fumetto con "ciao". Il gioco mostra al massimo 10 caratteri.
4. Ora scrivi `Memory.say` nella console: risponde `undefined`, perché il bot ha tolto il
   messaggio.
5. Prova con un'altra parola: ogni volta che scrivi `Memory.say`, i creep la dicono una volta.

---

## Se non funziona

| Cosa vedi | Cosa vuol dire | Cosa fare |
|---|---|---|
| `stats:` non compare mai | il segment 1 non viene caricato, oppure `Statistics` non gira | controlla che `mod.rs` sia quello del passo 2: `load_segments` deve restituire `vec![statistics::SEGMENT]`, e `Statistics` deve essere in `ALL` e nella lista senza nemici di `systems` |
| i creep non dicono niente, e `Memory.say` resta lì | il bot non legge `Memory`: `LOAD_MEMORY` è ancora `false`, oppure `Messages` non è in `ALL` o nella lista senza nemici di `systems` | controlla che `mod.rs` sia quello del passo 7 |
| la console risponde `ReferenceError: ciao is not defined` | hai scritto il testo senza virgolette | scrivi `Memory.say = "ciao"`, con le virgolette |
| un creep non dice niente | sta nascendo | è normale: dirà il prossimo messaggio |

## Riepilogo

Ora il tuo bot ricorda le statistiche anche quando lo ricarichi, e ti ascolta dalla console.

- `load_segments`, in `src/bot/mod.rs`, dice al gioco quali segment caricare. Un segment arriva il
  tick dopo, e in un system lo prendi con `ctx.segments.get_mut(numero)`.
- `read` trasforma il JSON del segment nel tuo tipo, `save` lo riscrive alla fine del tick.
- `Memory` si accende con `LOAD_MEMORY = true` e si usa con `ctx.memory.read()` e
  `ctx.memory.save(...)`. `save` la riscrive tutta: leggila come `Map<String, Value>` per non
  perdere le altre chiavi.
- Nei test, `run_with` e `Storage` danno ai system i segment e la `Memory` che vuoi.

Quando usare `BotState`, un segment o `Memory`, e tutti i limiti (quanti segment, quanto spazio):
[Memoria nel riferimento](../../riferimento.md#memoria).
