# 04 · Difesa: torri e defender

## Cosa ottieni

Alla fine di questo esempio, quando nella stanza entra un nemico:

- ogni **torre** con abbastanza energia gli spara. Se i nemici sono più di uno, sceglie quello
  con meno punti vita: così ne elimina uno alla volta;
- i **defender** (il ruolo creato da `Spawns` nell'esempio 02) inseguono il nemico più
  vicino e lo attaccano.

Imparerai anche come si decide **chi ha la precedenza** quando più system vogliono dare
ordini allo stesso creep.

## Prima di iniziare

- Hai completato l'[esempio 03](03-macchina-a-stati.md) e funziona.
- Per le torri serve una stanza di livello 3 (RCL 3) con almeno una torre costruita. Senza
  torri quel system semplicemente non fa niente.

## Il piano

| Pezzo | File | Cosa fa |
|---|---|---|
| `Towers` | `src/bot/towers.rs` | per ogni torre: trova il nemico più debole nella sua stanza e gli spara |
| `Defenders` | `src/bot/defenders.rs` | per ogni defender: trova il nemico più vicino; se è accanto lo attacca, altrimenti lo raggiunge |

---

## Il codice, pezzo per pezzo

### 1. Towers

```rust
const TOWER_ENERGY_COST: u32 = 10;
```

Ogni azione di una torre costa 10 di energia: con meno di 10 la torre non può sparare.

```rust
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
```

Ogni torre con almeno 10 di energia guarda i nemici nella sua stanza e sceglie quello con meno punti
vita. La catena di passaggi sulla lista dei nemici fa proprio questo: tiene la posizione di ogni
nemico (serve per l'ordine), lascia fuori quelli delle altre stanze e prende quello con `hits` più
basso. Se c'è, la torre gli spara: nel gioco è `tower.attack(target)`, e una torre colpisce in tutta
la stanza, più forte da vicino.

Perché il più debole? Un nemico ferito ma vivo combatte ancora: concentrare i colpi su uno alla
volta toglie di mezzo i nemici prima.

### 2. Defenders

```rust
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
```

Ogni defender (il ruolo che `Spawns` salva nella memoria) che non sta nascendo e non ha ancora un
ordine cerca il nemico più vicino nella sua stanza; se non ce ne sono, resta fermo. Se il nemico gli
è accanto, lo attacca con `creep::attack`, l'attacco corpo a corpo: ogni parte `ATTACK` fa 30 danni
per tick. Altrimenti cammina verso il nemico e si ferma a distanza 1; i nemici si muovono, quindi la
strada viene ricalcolata a ogni tick.

### 3. I test

Sono nei file completi, più sotto. `shoots_the_weakest_hostile_in_its_room` mette una torre in W1N1
e tre nemici: uno forte (1000 punti vita) e uno debole (200) nella sua stanza, e uno debolissimo
(10) in un'altra stanza. La torre deve sparare a quello debole della sua stanza, in posizione 2, e
ignorare l'altra stanza. `moves_then_attacks` controlla che un defender lontano dal nemico riceva
`move_to`, e che uno accanto riceva `attack`.

---

## Chi ha la precedenza

Adesso ci sono più system che possono dare ordini ai creep. Le regole sono due.

**1. I system girano nell'ordine di `ALL`, e JS esegue gli ordini nello stesso ordine.**
Un system che viene prima mette i suoi ordini prima nella coda.

**2. `ctx.out.is_busy(&creep)` dice se un system precedente ha già dato un ordine a quel creep.**
`Workers` e `Defenders` lo controllano all'inizio, e saltano i creep già impegnati.

Per esempio, se un giorno aggiungi un system `Flee` (fuga) che allontana i creep feriti,
mettilo in `ALL` **prima** di `Workers` e `Defenders`: i creep che scappano avranno già un
ordine, `is_busy` sarà vero, e gli altri system non li manderanno a lavorare o a combattere.

Un dettaglio su `is_busy`: confronta il **modo** in cui hai indicato l'oggetto, non l'oggetto
del gioco. `Section::Creeps.at(0)` e `ObjRef::creep("Bob")` sono diversi per `is_busy`, anche
se indicano lo stesso creep. Usa sempre lo stesso modo: in questi esempi `Section::Creeps.at(i)`.

Nel gioco, alcune azioni dello stesso creep nello stesso tick si escludono a vicenda (per
esempio `attack` e `rangedAttack`), mentre altre si possono combinare (`move` insieme a
un'azione). Le regole sono nella
[documentazione ufficiale](https://docs.screeps.com/simultaneous-actions.html). Lo starter
non le controlla: se dai due ordini incompatibili, il gioco ne esegue uno solo.

---

## Mettilo nel progetto

### Passo 1: Towers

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

### Passo 2: Defenders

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

### Passo 3: l'ordine dei system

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
```

Le righe `mod ...;` sono in ordine alfabetico solo per abitudine: l'ordine che conta è quello di `ALL`.

### Passo 4: prova e carica

1. `cargo test`: devono passare i test nuovi di `towers` e `defenders`. Alla fine `test result: ok.`
2. `npm run deploy -- --server mmo` (o il tuo server).
3. Nel gioco, quando entra un nemico (per esempio un Invader):
   - nello stesso tick le torri sparano;
   - `Spawns` crea un defender (vedi l'esempio 02), che appena nato va verso il nemico.

Non serve aspettare un nemico vero per sapere se la difesa funziona: i test di `cargo test`
costruiscono proprio dei nemici finti e controllano gli ordini delle torri e dei defender.

---

## Se non funziona

| Cosa vedi | Cosa vuol dire | Cosa fare |
|---|---|---|
| le torri non sparano | la torre ha meno di 10 di energia, oppure il nemico è in un'altra stanza | in questi esempi nessun creep porta energia alle torri: riempile a mano, o aggiungi un ruolo che lo faccia |
| `attack(...) returned ERR_NOT_IN_RANGE` | il defender ha attaccato da troppo lontano | controlla la condizione `is_near_to` |
| `attack(...) returned ERR_NO_BODYPART` | il creep non ha parti `ATTACK` | controlla `body_for` in `spawns.rs` |
| il defender non si muove | non è registrato come defender nella memoria, oppure il nemico è in un'altra stanza | stampa il ruolo con `log!`, come nell'esempio 03 |

## Riepilogo

- Le catene `.iter().enumerate().filter(...).min_by_key(...)` trovano "il migliore" di una
  lista, tenendo anche la sua posizione.
- L'ordine di `ALL` è la priorità: chi viene prima mette i suoi ordini prima.
- `is_busy` permette a un system di non toccare i creep che un system precedente ha già comandato.
- Usa sempre lo stesso modo per indicare lo stesso tipo di oggetto (`Section::Creeps.at(i)`),
  altrimenti `is_busy` non riconosce il creep.

Nel prossimo esempio impari a far arrivare a Rust più dati dal gioco:
[05 · Accendere i dati del gioco](05-accendere-i-dati-del-gioco.md).
