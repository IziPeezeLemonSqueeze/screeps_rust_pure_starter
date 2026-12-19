# 04 · Difesa: torri e defender

## Cosa ottieni

In questo esempio il bot impara a difendersi. Alla fine, quando nella stanza entra un nemico:

- ogni **torre** con abbastanza energia gli spara. Se i nemici sono più di uno, sceglie quello con
  meno punti vita: così ne elimina uno alla volta;
- i **defender**, il ruolo che `Spawns` crea dall'esempio 02, inseguono il nemico più vicino e lo
  attaccano;
- senza nemici, torri e defender non girano proprio: `systems`, in `src/bot/mod.rs`, sceglie a
  ogni tick quali system eseguire.

## Prima di iniziare

- Hai finito l'[esempio 03](03-macchina-a-stati.md) e funziona.
- Per le torri serve una stanza di livello 3 (RCL 3) con almeno una torre costruita. Senza torri
  quel system semplicemente non fa niente.

## Il piano

| Pezzo | File | Cosa fa |
|---|---|---|
| `Towers` | `src/bot/towers.rs` | per ogni torre: trova il nemico più debole nella sua stanza e gli spara |
| `Defenders` | `src/bot/defenders.rs` | per ogni defender: trova il nemico più vicino; se è accanto lo attacca, altrimenti lo raggiunge |
| `systems` | `src/bot/mod.rs` | fa girare torri e defender solo quando si vede un nemico |

---

## Passo 1: Towers

Crea `src/bot/towers.rs`:

```rust
// src/bot/towers.rs
use crate::prelude::*;

const TOWER_ENERGY_COST: u32 = 10;

/// Every tower shoots the weakest hostile in its room.
pub struct Towers;

impl System for Towers {
    fn run(&self, ctx: &mut Ctx) {
        let world = ctx.world;
        for (i, t) in world.towers.iter().enumerate() {
            if t.energy < TOWER_ENERGY_COST {
                continue;
            }
            let weakest = world
                .hostiles
                .iter()
                .enumerate()
                .filter(|(_, h)| h.pos.room == t.pos.room)
                .min_by_key(|(_, h)| h.hits);
            if let Some((h, _)) = weakest {
                ctx.out.push(tower::attack(
                    Section::Towers.at(i),
                    Section::Hostiles.at(h),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shoots_the_weakest_hostile_in_its_room() {
        let at = |room| Pos::new(25, 25, room);
        let world = World {
            towers: vec![Tower {
                id: "t",
                pos: at("W1N1"),
                energy: 500,
            }],
            hostiles: vec![
                Hostile {
                    id: "strong",
                    pos: at("W1N1"),
                    hits: 1000,
                },
                Hostile {
                    id: "elsewhere",
                    pos: at("W2N1"),
                    hits: 10,
                },
                Hostile {
                    id: "weak",
                    pos: at("W1N1"),
                    hits: 200,
                },
            ],
            ..Default::default()
        };
        let out = run(&[&Towers], &world, &mut BotState::default());
        assert_eq!(
            out,
            vec![tower::attack(
                Section::Towers.at(0),
                Section::Hostiles.at(2)
            )]
        );
    }
}
```

Ogni azione di una torre costa 10 di energia, quindi una torre con meno di 10 non fa niente. Le
altre guardano i nemici nella loro stanza e scelgono quello con meno punti vita (`hits`): la catena
`.iter().enumerate().filter(...).min_by_key(...)` tiene la posizione di ogni nemico, lascia fuori
quelli delle altre stanze e prende il più debole. Poi la torre gli spara con `tower::attack`: una
torre colpisce in tutta la stanza, più forte da vicino. Concentrare i colpi su un nemico alla volta
lo toglie di mezzo prima.

Il test mette una torre e tre nemici: uno forte e uno debole nella sua stanza, e uno debolissimo in
un'altra stanza. La torre deve sparare a quello debole della sua stanza.

## Passo 2: Defenders

Crea `src/bot/defenders.rs`:

```rust
// src/bot/defenders.rs
use crate::bot::state::Role;
use crate::prelude::*;

/// Defenders chase and hit the closest hostile in their room.
pub struct Defenders;

impl System for Defenders {
    fn run(&self, ctx: &mut Ctx) {
        let world = ctx.world;
        for (i, c) in world.creeps.iter().enumerate() {
            let me = Section::Creeps.at(i);
            let is_defender = ctx.state.creeps.get(c.name).map(|m| m.role) == Some(Role::Defender);
            if !is_defender || c.spawning || ctx.out.is_busy(&me) {
                continue;
            }
            let Some(h) = closest(c.pos, &world.hostiles) else {
                continue;
            };
            if c.pos.is_near_to(&world.hostiles[h].pos) {
                ctx.out.push(creep::attack(me, Section::Hostiles.at(h)));
            } else {
                let opts = [MoveToOpt::Range(1)];
                ctx.out
                    .push(creep::move_to(me, Section::Hostiles.at(h), &opts));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bot::state::CreepMem;

    fn world_with_defender_at(x: u32, y: u32) -> World<'static> {
        World {
            creeps: vec![Creep {
                name: "d",
                pos: Pos::new(x, y, "W1N1"),
                energy_used: 0,
                energy_free: 0,
                spawning: false,
            }],
            hostiles: vec![Hostile {
                id: "h",
                pos: Pos::new(20, 20, "W1N1"),
                hits: 100,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn moves_then_attacks() {
        let mut state = BotState::default();
        state
            .creeps
            .insert("d".into(), CreepMem::new(Role::Defender));
        let me = Section::Creeps.at(0);
        let enemy = Section::Hostiles.at(0);

        let far = run(&[&Defenders], &world_with_defender_at(10, 10), &mut state);
        assert_eq!(
            far,
            vec![creep::move_to(
                me.clone(),
                enemy.clone(),
                &[MoveToOpt::Range(1)]
            )]
        );

        let near = run(&[&Defenders], &world_with_defender_at(19, 20), &mut state);
        assert_eq!(near, vec![creep::attack(me, enemy)]);
    }
}
```

Ogni defender che non sta nascendo e non ha già un ordine cerca il nemico più vicino nella sua
stanza; se non ce ne sono, resta fermo. Se il nemico è accanto lo attacca con `creep::attack`,
l'attacco corpo a corpo; altrimenti gli cammina incontro e si ferma a distanza 1. I nemici si
muovono, quindi la strada viene ricalcolata a ogni tick.

Il test controlla che un defender lontano dal nemico riceva `move_to`, e uno accanto `attack`.

## Passo 3: l'ordine dei system

Sostituisci tutto il contenuto di `src/bot/mod.rs` con questo:

```rust
// src/bot/mod.rs
//! Your bot: one `System` per file in this folder, listed in `ALL`.

pub mod state;

mod bookkeeping;
mod defenders;
mod spawns;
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

Ora più system possono dare ordini agli stessi creep, e l'ordine di `ALL` decide chi ha la
precedenza. I system girano in quell'ordine, e JS esegue gli ordini nello stesso ordine.
`Workers` e `Defenders` controllano `ctx.out.is_busy(&me)` e saltano i creep che un system
precedente ha già comandato. Così, se un giorno aggiungi un system che fa scappare i creep feriti,
ti basta metterlo prima di loro. Le righe `mod ...;` invece sono in ordine alfabetico solo per
abitudine.

`systems`, subito sotto `ALL`, per ora restituisce tutta la lista: lo cambiamo nel passo 6.

## Passo 4: prova con `cargo test`

```powershell
cargo test
```

Tra le righe ci sono i test nuovi:

```text
test bot::defenders::tests::moves_then_attacks ... ok
test bot::towers::tests::shoots_the_weakest_hostile_in_its_room ... ok
```

e alla fine `test result: ok.` con `0 failed`.

## Passo 5: carica e aspetta un nemico

```powershell
npm run deploy -- --server mmo
```

(o il tuo server). Nel gioco, quando entra un nemico, per esempio un Invader:

- nello stesso tick le torri sparano;
- `Spawns` crea un defender, che appena nato va verso il nemico e lo attacca.

I nemici non arrivano a comando. Per sapere già adesso che la difesa funziona ci sono i test del
passo 4: costruiscono dei nemici finti e controllano gli ordini delle torri e dei defender.

## Passo 6: la difesa solo quando serve

Senza nemici, `Towers` e `Defenders` non fanno niente, ma girano lo stesso a ogni tick. Quali
system girano lo decide `systems`, in `src/bot/mod.rs`: il motore la chiama a ogni tick, prima dei
system. In `src/bot/mod.rs` sostituisci la funzione `systems` con questa:

```rust
/// The systems to run this tick: without enemies, Towers and Defenders would do nothing.
pub fn systems(_state: &BotState, world: &World) -> Vec<&'static dyn System> {
    if world.hostiles.is_empty() {
        return vec![
            &bookkeeping::Bookkeeping,
            &spawns::Spawns,
            &workers::Workers,
        ];
    }
    log!("enemies in sight: {}", world.hostiles.len());
    ALL.to_vec()
}
```

Se non si vede nessun nemico, `systems` restituisce una lista senza `Towers` e `Defenders`, nello
stesso ordine di `ALL`. Altrimenti scrive in console quanti nemici vede e restituisce tutta `ALL`.
`_state`, la memoria del bot, comincia con il trattino basso perché qui non serve: si può decidere
anche in base a quella.

Da qui in poi la lista senza nemici è scritta a mano: quando aggiungi un system, mettilo in `ALL` e
anche lì, altrimenti senza nemici non gira.

## Passo 7: prova e carica

```powershell
cargo test
```

Alla fine deve esserci `test result: ok.` con `0 failed`, come nel passo 4. Poi:

```powershell
npm run deploy -- --server mmo
```

(o il tuo server). Finché non ci sono nemici non cambia niente. Quando ne arriva uno, a ogni tick la
console mostra:

```text
enemies in sight: 1
```

e nello stesso tick le torri sparano: `systems` guarda lo snapshot del tick, che contiene già il
nemico.

---

## Se non funziona

| Cosa vedi | Cosa vuol dire | Cosa fare |
|---|---|---|
| le torri non sparano | la torre ha meno di 10 di energia, oppure il nemico è in un'altra stanza | in questi esempi nessun creep porta energia alle torri: riempile a mano, o aggiungi un ruolo che lo faccia |
| `attack(...) returned ERR_NOT_IN_RANGE` | il defender ha attaccato da troppo lontano | controlla la condizione `is_near_to` |
| `attack(...) returned ERR_NO_BODYPART` | il creep non ha parti `ATTACK` | controlla `body_for` in `spawns.rs` |
| il defender non si muove | non è registrato come defender nella memoria, oppure il nemico è in un'altra stanza | stampa il ruolo con `log!`, come nel passo 6 dell'esempio 03 |
| un system nuovo non gira quando non ci sono nemici | è in `ALL`, ma non nella lista senza nemici di `systems` | aggiungilo anche lì, nello stesso ordine |

## Riepilogo

Ora il tuo bot si difende: le torri sparano e i defender attaccano.

- Le catene `.iter().enumerate().filter(...).min_by_key(...)` trovano "il migliore" di una
  lista, tenendo anche la sua posizione.
- L'ordine di `ALL` è la priorità: chi viene prima mette i suoi ordini prima.
- `is_busy` permette a un system di non toccare i creep che un system precedente ha già comandato.
- `systems`, in `src/bot/mod.rs`, sceglie a ogni tick quali system girano: di default tutti
  quelli di `ALL`. Cosa può leggere e i suoi limiti sono nel
  [riferimento](../../riferimento.md#scegliere-i-system-systems).

`is_busy` confronta il modo in cui hai indicato il creep: usa sempre `Section::Creeps.at(i)`. I
dettagli, e cosa succede con due ordini incompatibili allo stesso creep, sono nei
[limiti noti](../../riferimento.md#limiti-noti).

Nel prossimo esempio facciamo arrivare a Rust più dati dal gioco:
[05 · Accendere i dati del gioco](05-accendere-i-dati-del-gioco.md).
