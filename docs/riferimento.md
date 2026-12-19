# Riferimento

Come funziona lo starter dentro, e tutto quello che puoi usare da Rust. Per un'introduzione passo
passo, parti dagli [esempi](examples/ita/00-concetti.md).
English version: [reference.md](reference.md).

- [Come funziona un tick](#come-funziona-un-tick)
- [Struttura del progetto](#struttura-del-progetto)
- [Scrivere il bot](#scrivere-il-bot)
  - [Scegliere i system: `systems`](#scegliere-i-system-systems)
  - [Leggere: `ctx.world`](#leggere-ctxworld)
  - [Accendere i dati del gioco](#accendere-i-dati-del-gioco)
  - [Agire: le funzioni delle azioni](#agire-le-funzioni-delle-azioni)
  - [Disegnare: `visual`](#disegnare-visual)
  - [Stampare in console: `log!`](#stampare-in-console-log)
  - [Test](#test)
- [Memoria](#memoria)
  - [`BotState`: `ctx.state`](#botstate-ctxstate)
  - [Memory segment: `ctx.segments`](#memory-segment-ctxsegments)
  - [La `Memory` del gioco: `ctx.memory`](#la-memory-del-gioco-ctxmemory)
  - [Salvataggio, caricamento e riavvii](#salvataggio-caricamento-e-riavvii)
- [Errori e diagnostica](#errori-e-diagnostica)
  - [Intent falliti](#intent-falliti)
  - [Errori dello snapshot](#errori-dello-snapshot)
- [Lo snapshot (JS → Rust)](#lo-snapshot-js--rust)
- [Gli intent (Rust → JS)](#gli-intent-rust--js)
- [Limiti noti](#limiti-noti)

---

## Come funziona un tick

```text
                 JS                                        Rust (WASM)
 ┌───────────────────────────────┐
 │ 1. segment e Memory cambiati  │
 │    -> Rust                    │
 │ 2. raccoglie: Game -> array   │
 │ 3. scrive:    array ->        │
 │               Uint32Array     │
 │               + stringhe      │
 └───────────────┬───────────────┘
                 │ bot.tick(buf, strings)        ┌──────────────────────────────┐
                 └─────────────────────────────▶ │ 4. decode  -> World          │
                                                 │    (controlla che JS e Rust  │
                                                 │    siano d'accordo)          │
                                                 │ 5. system  -> Vec<Intent>,   │
                                                 │    poi load_segments         │
                 ┌────────────────────────────── │ 6. encode  -> Vec<u32>       │
                 │ intents, tickStrings, takeLog │              + stringhe      │
 ┌───────────────▼───────────────┐               └──────────────────────────────┘
 │ 7. stampa le righe di log!    │
 │ 8. scrive i segment e Memory  │
 │    salvati da Rust; carica    │
 │    per il tick dopo i segment │
 │    di load_segments           │
 │ 9. esegue ogni intent:        │
 │    target[method](...args)    │
 │    e segnala i fallimenti     │
 │10. ogni 10 tick: salva        │
 │    BotState nel suo segment   │
 └───────────────────────────────┘
```

Due idee chiave:

- **Gli indici sono gli id di questo tick.** JS tiene i veri oggetti del gioco in array, uno per
  sezione. Rust indica un oggetto con "sezione, indice": `Section::Creeps.at(0)`. Un indice vale
  solo nel tick in cui è stato creato.
- **Un intent è una chiamata di metodo generica.** Rust dice "su `creeps[0]` chiama `harvest` con
  l'argomento `sources[2]`". JS esegue `target[method](...args)` senza sapere cosa significa. Una
  nuova azione richiede solo Rust: JS non cambia.

### Cosa importa Rust da JS

Rust non chiama mai le API del gioco. Il modulo WASM importa una sola funzione JS,
`console.error`, usata solo dal panic hook in `src/engine_not_touch/wasm.rs`: dopo un panic Rust
non può tornare normalmente, quindi è l'hook a stampare il report. `js_src/main.js` fa puntare
`console.error` a una sua funzione, che scrive il report in console e lo invia con `Game.notify`.

Tutto il resto passa dai due buffer qui sopra, lo snapshot in entrata e gli intent in uscita, e
dalle funzioni che `js_src/persistence.js` chiama attorno a `bot.tick()`, che passano i memory
segment e `Memory` come testo (vedi
[Salvataggio, caricamento e riavvii](#salvataggio-caricamento-e-riavvii)).

---

## Struttura del progetto

```text
screeps_rust_pure_starter/
├── Cargo.toml
├── package.json
├── .example-screeps.yaml   # copialo in .screeps.yaml e aggiungi il tuo token
├── docs/
│   ├── reference.md        # in inglese (riferimento.md: questo file)
│   └── examples/           # bot di esempio, passo passo: eng/ (inglese), ita/ (italiano)
├── js_src/
│   ├── main.js             # caricamento del WASM, tick, gestione degli errori
│   ├── protocol.js         # SECTIONS: cosa JS legge dal gioco (on/off); i TAG degli argomenti
│   ├── bridge.js           # generico: buildSnapshot(), applyIntents(), LOG_FAILED_INTENTS
│   └── persistence.js      # BotState, memory segment e Memory <-> il gioco
├── js_tools/
│   └── deploy.js           # build + upload (dallo starter originale)
└── src/
    ├── lib.rs              # la radice del crate: le tre cartelle qui sotto, e `prelude`
    ├── bot/                # IL TUO BOT
    │   ├── mod.rs          # ALL e systems: i tuoi system; le impostazioni della memoria del gioco
    │   └── state.rs        # BotState: resta tra i tick e i riavvii (vuoto)
    ├── world/              # i dati di questo tick
    │   ├── mod.rs          # World, World::read, Cpu, Pos, Section, closest()
    │   ├── objects.rs      # Creep, Spawn, Source...: un tipo per oggetto, con il suo Decode
    │   └── lists.rs        # Store, Body, Effects, Powers, Directions, ShardLimits: campi lista
    └── engine_not_touch/   # il motore: non serve cambiarlo
        ├── prelude.rs      # cosa porta `use crate::prelude::*;`
        ├── wasm.rs         # entry point #[wasm_bindgen], panic hook
        ├── protocol.rs     # Reader, Decode, controlli dello snapshot, codifica degli intent
        ├── intent.rs       # Intent, ObjRef, Arg, Opts, codifica
        ├── system.rs       # trait System, Ctx, Intents, run, run_with
        ├── storage.rs      # ctx.segments, ctx.memory: memory segment e Memory come JSON
        ├── log.rs          # macro log!, report dei panic
        └── api/            # una funzione per ogni azione delle API ufficiali
            ├── constants.rs    # Part, ResourceType, StructureType... (generato)
            ├── creep.rs, power_creep.rs, room.rs, flag.rs, construction_site.rs, game.rs
            ├── raw_memory.rs   # segment pubblici, tuoi e di altri giocatori
            ├── structures.rs   # spawn, tower, link, lab, terminal...
            └── visual.rs       # disegni nelle stanze e sulla mappa
```

| Livello | File | Lo modifichi? |
|---|---|---|
| Il tuo bot | `src/bot/*` | **sì, è qui che scrivi il bot** |
| Dati letti dal gioco | `js_src/protocol.js`, `src/world/objects.rs` | per accendere dati spenti |
| Nuovi tipi di oggetto | anche `src/world/mod.rs` | solo se il gioco ne aggiunge uno |
| Motore | `src/engine_not_touch/*`, `src/lib.rs` | no |
| Ponte | `js_src/main.js`, `bridge.js`, `persistence.js` | no |

I tuoi file iniziano con `use crate::prelude::*;`: porta i tipi del mondo, le azioni, le costanti
del gioco, `System`, `Ctx` e il resto, elencati in `src/engine_not_touch/prelude.rs`. I tuoi tipi
si importano dal loro file, come `use crate::bot::state::Role;`.

Se rinomini il crate, cambia insieme `name` in `Cargo.toml`, `name` in `package.json`,
`MODULE_NAME` e l'`import` in `js_src/main.js`.

---

## Scrivere il bot

Un system è una struct che implementa `System`, in un suo file in `src/bot/`, per esempio
`src/bot/hello.rs`:

```rust
use crate::prelude::*;

pub struct Hello;

impl System for Hello {
    fn run(&self, ctx: &mut Ctx) {
        for (i, _) in ctx.world.creeps.iter().enumerate() {
            ctx.out
                .push(creep::say(Section::Creeps.at(i), "hello", None));
        }
    }
}
```

In `src/bot/mod.rs` lo registri con `mod hello;` in cima e una voce in `ALL`:

```rust
pub const ALL: &[&dyn System] = &[&hello::Hello];
```

I system girano nell'ordine di `ALL`, ogni tick (puoi sceglierli a ogni tick con
[`systems`](#scegliere-i-system-systems)). `ctx` ha cinque parti: `ctx.world` (leggere),
`ctx.out` (agire) e, per ricordare, `ctx.state`, `ctx.segments` e `ctx.memory` (vedi
[Memoria](#memoria)).

### Scegliere i system: `systems`

A ogni tick, prima dei system, il motore chiama `systems` in `src/bot/mod.rs` e fa girare i system
che restituisce, in quell'ordine. Di default restituisce tutti quelli di `ALL`:

```rust
pub fn systems(_state: &BotState, _world: &World) -> Vec<&'static dyn System> {
    ALL.to_vec()
}
```

Per scegliere i system con della logica, cambia il suo corpo. Per esempio, torri e defender solo
quando si vede un nemico (l'[esempio 04](examples/ita/04-difesa.md) lo fa passo passo):

```rust
pub fn systems(_state: &BotState, world: &World) -> Vec<&'static dyn System> {
    if world.hostiles.is_empty() {
        return vec![
            &bookkeeping::Bookkeeping,
            &spawns::Spawns,
            &workers::Workers,
        ];
    }
    ALL.to_vec()
}
```

- Legge `BotState` e lo snapshot del tick, come `load_segments`. I segment e `Memory` no: se una
  scelta dipende da loro, mettila dentro il system.
- La lista si decide prima che giri qualunque system. Una scelta che dipende da cosa fa un system
  nello stesso tick va dentro un system che viene dopo.
- L'ordine della lista è la priorità, come in `ALL` (vedi `is_busy` nei
  [limiti noti](#limiti-noti)).
- Un system che non è nella lista, in quel tick non gira proprio.
- `ALL` resta la lista di tutti i system. Una lista scritta a mano dentro `systems` va tenuta
  allineata ad `ALL`: un system aggiunto solo ad `ALL` non gira quando si usa quella lista.
- Costruire la lista a ogni tick costa pochissimo.

### Leggere: `ctx.world`

| Campo | Contenuto | Campi del record |
|---|---|---|
| `time` | `Game.time` | |
| `cpu` | `Game.cpu`, letto da JS appena prima che parta Rust (un valore, non una lista) | `limit, tick_limit, bucket, used` |
| `creeps` | i tuoi creep, compresi quelli in spawning | `name, pos, energy_used, energy_free, spawning` |
| `spawns` | i tuoi spawn | `name, pos, energy_available, energy_capacity, spawning` |
| `sources` | le source delle stanze visibili | `id, pos` |
| `controllers` | i tuoi controller | `id, pos` |
| `towers` | le tue tower | `id, pos, energy` |
| `hostiles` | i creep nemici nelle stanze visibili | `id, pos, hits` |

- `energy_available` e `energy_capacity` sono quelli della stanza dello spawn.
- `cpu.used` è in millisecondi: la CPU che questo tick aveva usato prima che partisse Rust (JS
  che carica il bot e legge il gioco). Un valore che il gioco dà come `Infinity`, o che non dà, è
  `u32::MAX`.
- `Pos` ha `x, y, room` e i metodi `range_to`, `in_range_to` e `is_near_to`, come
  `RoomPosition`. Tra stanze diverse `range_to` restituisce `u32::MAX` (il gioco dà `Infinity`).
- `closest(pos, &list)` trova l'elemento più vicino nella stessa stanza.

Queste sono le sezioni accese all'inizio, con i loro campi accesi. `World` ha una lista per ogni
struttura e oggetto del gioco, più il tuo account, i tuoi ordini di mercato e le transazioni (43
in tutto), e ogni tipo ha tutti i campi del gioco, ma quasi tutti sono spenti, per risparmiare CPU:
vedi [Accendere i dati del gioco](#accendere-i-dati-del-gioco).

### Accendere i dati del gioco

L'[esempio 05](examples/ita/05-accendere-i-dati-del-gioco.md) accende passo passo una sezione e
due dei suoi campi.

- **Una sezione** si accende e si spegne con `enabled` nella sua voce di `SECTIONS`
  (`js_src/protocol.js`). Una sezione spenta è sempre vuota, e JS non raccoglie nemmeno i suoi
  oggetti. Un ordine a un oggetto di una sezione spenta fallisce con
  `the section is off (enabled: false in js_src/protocol.js)`.
- **Un campo** spento è un commento in tre righe, che si accendono togliendo `// `:

  | File | Cosa fa | Il campo spento | Il campo acceso |
  |---|---|---|---|
  | `js_src/protocol.js`, il `write` della sezione | JS scrive il valore | `// w(num(cs.progress)); // progress` | `w(num(cs.progress)); // progress` |
  | `src/world/objects.rs`, il tipo | il campo del tipo in Rust | `// pub progress: u32,` | `pub progress: u32,` |
  | `src/world/objects.rs`, il suo `Decode` | Rust legge il valore | `// progress: r.u32(),` | `progress: r.u32(),` |

  Il commento in fondo alla riga JS è il nome del campo in Rust. Sopra ogni campo del tipo,
  `// /// ...` è la sua descrizione: toglile il commento insieme al campo.
- **L'ordine** dei campi è lo stesso nei tre posti, perché JS scrive i valori e Rust li legge uno
  dopo l'altro. Togli il commento alle righe dove sono, senza spostarle. Se il numero di valori è
  diverso, Rust si ferma con un panic (vedi [Errori dello snapshot](#errori-dello-snapshot)); se è
  diverso solo l'ordine, i valori finiscono nel campo sbagliato e nessuno se ne accorge.
- Un numero che il gioco non dà è 0, un testo è `""`. I testi (`&'a str`) sono presi in prestito
  dallo snapshot e valgono solo per il tick: per tenerne uno in `BotState`, salvalo come `String`
  (`.to_string()`).
- Ogni sezione accesa, e ogni campo, costa CPU di JS a ogni tick: accendi solo quello che Rust usa.

#### I tipi di campo

`w` accetta solo numeri interi da 0 a 4294967295. Ogni riga del file trasforma già il suo valore:

| Il dato è... | In JS | Valori | In Rust il campo è | e si legge con |
|---|---|---|---|---|
| un testo (id, nome) | `w(s(testo))` | 1 | `&'a str` | `r.str()` |
| un numero | `w(num(numero))` | 1 | `u32` | `r.u32()` |
| vero/falso | `w(condizione ? 1 : 0)` | 1 | `bool` | `r.bool()` |
| una posizione | `pos(oggetto.pos, w, s)` | 3 | `Pos<'a>` | `r.pos()` |
| una lista (uno store, un corpo...) | `w(s(storeText(...)))` | 1 | `Store<'a>`, `Body<'a>`... | `Store(r.str())` |
| un numero grande (crediti, GCL) | `big(numero, w)` | 2 | `u64` | `r.u64()` |

`num(...)` trasforma un valore mancante in 0. `big` scrive i pochi numeri che possono superare
4294967295, come il progresso del GCL, come due valori.

#### I campi lista

Alcuni dati sono una lista: cosa contiene un container, le parti del corpo di un creep, gli effetti
su un oggetto. JS li invia come un solo testo, per esempio `"energy:300,H:500"`, e in Rust si
leggono con i tipi di `src/world/lists.rs`:

| Tipo del campo | Il testo inviato da JS | Cosa puoi chiedere |
|---|---|---|
| `Store` | `"energy:300,H:500"` | `store.get(ResourceType::Energy)` dà 300; `store.used()` dà 800; `store.iter()` dà ogni risorsa con la sua quantità |
| `Body` | `"work:100,move:100"` | `body.count(Part::Work)` conta le parti `WORK`; `body.active(Part::Work)` solo quelle che funzionano ancora; `body.parts()` dà ogni parte |
| `Effects` | `"6:3:20"` | `effects.get(Power::OperateExtension.value())` dà l'effetto, se c'è |
| `Powers` | `"1:2:0"` | `powers.get(Power::GenerateOps)` dà livello e cooldown |
| `Directions` | `"1,3"` | `directions.iter()` dà `Direction::Top`, poi `Direction::Right` |
| `ShardLimits` | `"shard0:20,shard3:10"` | `limits.get("shard3")` dà 10 |

Un campo lista si accende come gli altri. Per esempio lo `store` dei container, dopo aver acceso
la sezione `containers`:

| File | La riga a cui togliere il commento |
|---|---|
| `js_src/protocol.js` | `w(s(storeText(ct.store))); // store` |
| `src/world/objects.rs`, in `pub struct Container` | `pub store: Store<'a>,` (e la sua descrizione sopra) |
| `src/world/objects.rs`, nel suo `Decode` | `store: Store(r.str()),` |

```rust
for ct in &world.containers {
    let energy = ct.store.get(ResourceType::Energy);
    log!("container {}: {} energy", ct.id, energy);
}
```

`ResourceType`, `Part`, `Power` e `Direction` sono nel prelude.

#### Tutte le sezioni

Ogni sezione è una lista di `World`, del tipo nella seconda colonna. I campi di ogni tipo sono in
`src/world/objects.rs`, quelli spenti come commenti con una breve descrizione.

| Sezione (`world.` ...) | Tipo | Cosa contiene | All'inizio |
|---|---|---|---|
| `creeps` | `Creep` | i tuoi creep (`Game.creeps`), anche quelli che stanno nascendo | **accesa** |
| `spawns` | `Spawn` | i tuoi spawn (`Game.spawns`) | **accesa** |
| `sources` | `Source` | le source delle stanze visibili | **accesa** |
| `controllers` | `Controller` | i controller delle stanze visibili che sono tuoi | **accesa** |
| `towers` | `Tower` | le tue torri | **accesa** |
| `hostiles` | `Hostile` | i creep nemici delle stanze visibili | **accesa** |
| `extensions` | `Extension` | le tue extension | spenta |
| `storages` | `Storage` | i tuoi storage | spenta |
| `links` | `Link` | i tuoi link | spenta |
| `labs` | `Lab` | i tuoi laboratori | spenta |
| `terminals` | `Terminal` | i tuoi terminal | spenta |
| `factories` | `Factory` | le tue factory | spenta |
| `extractors` | `Extractor` | i tuoi extractor | spenta |
| `observers` | `Observer` | i tuoi observer | spenta |
| `power_spawns` | `PowerSpawn` | i tuoi power spawn | spenta |
| `nukers` | `Nuker` | i tuoi nuker | spenta |
| `ramparts` | `Rampart` | i tuoi rampart | spenta |
| `containers` | `Container` | i container delle stanze visibili | spenta |
| `roads` | `Road` | le strade delle stanze visibili | spenta |
| `walls` | `Wall` | i muri delle stanze visibili | spenta |
| `terminal_nodes` | `TerminalNode` | i terminal node delle stanze visibili | spenta |
| `portals` | `Portal` | i portali delle stanze visibili | spenta |
| `keeper_lairs` | `KeeperLair` | le tane dei keeper delle stanze visibili | spenta |
| `power_banks` | `PowerBank` | i power bank delle stanze visibili | spenta |
| `invader_cores` | `InvaderCore` | gli invader core delle stanze visibili | spenta |
| `hostile_structures` | `HostileStructure` | le strutture degli altri giocatori e degli NPC del gioco, di ogni tipo, nelle stanze visibili | spenta |
| `other_controllers` | `Controller` | i controller delle stanze visibili che non sono tuoi | spenta |
| `minerals` | `Mineral` | i minerali delle stanze visibili | spenta |
| `deposits` | `Deposit` | i deposit delle stanze visibili | spenta |
| `dropped_resources` | `DroppedResource` | le risorse a terra nelle stanze visibili | spenta |
| `tombstones` | `Tombstone` | le tombe delle stanze visibili | spenta |
| `ruins` | `Ruin` | le rovine delle stanze visibili | spenta |
| `construction_sites` | `ConstructionSite` | i tuoi cantieri (`Game.constructionSites`), in tutte le stanze | spenta |
| `hostile_construction_sites` | `ConstructionSite` | i cantieri degli altri giocatori nelle stanze visibili | spenta |
| `flags` | `Flag` | le tue bandiere (`Game.flags`), in tutte le stanze | spenta |
| `nukes` | `Nuke` | le nuke in arrivo nelle stanze visibili | spenta |
| `power_creeps` | `PowerCreep` | i tuoi power creep (`Game.powerCreeps`), in gioco o no | spenta |
| `hostile_power_creeps` | `PowerCreep` | i power creep degli altri giocatori nelle stanze visibili | spenta |
| `rooms` | `Room` | le stanze visibili (`Game.rooms`) | spenta |
| `account` | `Account` | il tuo account: GCL, GPL, shard, crediti, pixel, sblocco della CPU | spenta |
| `market_orders` | `MarketOrder` | i tuoi ordini di mercato (`Game.market.orders`) | spenta |
| `incoming_transactions` | `Transaction` | le tue ultime 100 transazioni in arrivo | spenta |
| `outgoing_transactions` | `Transaction` | le tue ultime 100 transazioni in uscita | spenta |

- Tipi e nomi come `structure_type` o `mineral_type` sono testi così come li scrive il gioco.
  Confrontali con gli enum del prelude, per esempio
  `site.structure_type == StructureType::Road.value()`.
- Le tue strutture hanno anche il campo `is_active` (spento): `false` quando il livello della
  stanza è troppo basso per usare quella struttura. Chiama `isActive()` del gioco, che costa più
  CPU degli altri campi.
- Le ore del mondo reale (non in tick) sono in secondi dal 1970, come `sign_datetime`.
- Non sono nello snapshot: il terreno delle stanze, il registro degli eventi (`room.getEventLog`)
  e gli ordini degli altri giocatori sul mercato. Sono dati grandi, troppo pesanti da inviare a
  ogni tick.

#### Il tuo account e il mercato

`account` è una lista con un solo record: `world.account.first()` lo dà, se la sezione è accesa.

```rust
if let Some(account) = world.account.first() {
    log!("shard {}", account.shard_name);
}
```

`shard_name` è acceso fin dall'inizio; gli altri campi (`gcl_level`, `credits_milli`,
`resources`...) si accendono come tutti gli altri. Crediti e prezzi hanno i decimali, ma lo
snapshot porta solo numeri interi: arrivano moltiplicati per 1000, nei campi il cui nome finisce in
`_milli`. `credits_milli: 1500` vuol dire 1,5 crediti; per riavere i crediti,
`account.credits_milli as f64 / 1000.0`.

#### I tuoi test

Dopo che accendi un campo di un tipo che i tuoi test costruiscono a mano, come `Creep` negli
esempi, quei test non compilano più:
``missing field `hits` in initializer of `objects::Creep<'_>` ``. Aggiungi
`..Default::default()` come ultima riga: vuol dire "tutti gli altri campi con il loro valore
vuoto" (0, `""`, `false`).

```rust
let bob = Creep {
    name: "Bob",
    pos: Pos::new(10, 10, "W1N1"),
    ..Default::default()
};
```

I test dello starter (in `src/engine_not_touch/protocol.rs`) continuano a funzionare qualunque
campo accendi.

#### Se il gioco aggiunge qualcosa di nuovo

Ogni tipo di oggetto che il gioco ha oggi è già nello starter. Se un aggiornamento del gioco
aggiunge:

- **un campo** a un oggetto: aggiungilo nelle tre righe di un campo, in fondo alla lista dei campi,
  nella stessa posizione in JS, nel tipo e nel `Decode`;
- **un nuovo tipo di oggetto**: aggiungi una sezione. Copiane una che c'è già, per esempio `flags`,
  e cambia i nomi. I posti sono: la voce in `SECTIONS` (`js_src/protocol.js`); in
  `src/world/objects.rs` il tipo e il suo `Decode`; in `src/world/mod.rs` il campo in `World`, la
  sua riga in `World::read`, la voce in `Section`, in `Section::ALL` e in `Section::key`, e il nome
  in `impl_has_pos!` se il tipo ha una `pos`. Mettila in fondo a ogni lista, così l'ordine resta
  uguale dappertutto. Se dimentichi un posto, il compilatore o i controlli di Rust ti dicono quale.

I file in `src/engine_not_touch/` non cambiano mai.

### Agire: le funzioni delle azioni

Ogni azione delle API ufficiali ha una funzione che costruisce l'`Intent`. Ha il nome JS in
snake_case, e prende come primo argomento l'oggetto che agisce:

| Modulo | Funzioni |
|---|---|
| `creep` | `attack, attack_controller, build, cancel_order, claim_controller, dismantle, drop, generate_safe_mode, harvest, heal, move_dir, move_toward_creep, move_by_path, move_by_serialized_path, move_to, notify_when_attacked, pickup, pull, ranged_attack, ranged_heal, ranged_mass_attack, repair, reserve_controller, say, sign_controller, suicide, transfer, upgrade_controller, withdraw` |
| `power_creep` | le azioni comuni di `creep`, più `create, delete, enable_room, rename, renew, spawn, upgrade, use_power` |
| `spawn` / `spawning` | `spawn_creep, recycle_creep, renew_creep` / `cancel, set_directions` |
| `tower` | `attack, heal, repair` |
| `link`, `lab` | `transfer_energy` / `boost_creep, reverse_reaction, run_reaction, unboost_creep` |
| `terminal`, `factory` | `send` / `produce` |
| `nuker`, `observer`, `power_spawn` | `launch_nuke` / `observe_room` / `process_power` |
| `controller`, `rampart`, `structure` | `activate_safe_mode, unclaim` / `set_public` / `destroy, notify_when_attacked` |
| `room`, `flag`, `construction_site` | `create_construction_site, create_flag` / `remove, set_color, set_position` / `remove` |
| `raw_memory` | `set_active_foreign_segment, clear_foreign_segment, set_public_segments, set_default_public_segment` (il resto di `RawMemory` è `ctx.segments` e `ctx.memory`) |
| `game`, `game::cpu`, `game::market`, `game::shard` | `notify` / `generate_pixel, set_shard_limits, unlock` / `cancel_order, change_order_price, create_order, deal, extend_order` / `activate_access` |
| `visual`, `visual::map` | `circle, clear, line, poly, rect, text`: in una stanza (nome della stanza e x, y) / sulla mappa del mondo (posizioni) |

La documentazione di ogni funzione mostra la chiamata JS corrispondente e il link alla
documentazione ufficiale (`cargo doc --open`).

- **Gli oggetti** (`ObjRef`) sono `Section::Creeps.at(i)` per un oggetto dello snapshot,
  `ObjRef::id(id)` per qualsiasi oggetto con un id (`Game.getObjectById`), oppure
  `ObjRef::creep(name)`, `ObjRef::spawn(name)`, `ObjRef::room(name)`, `ObjRef::flag(name)`,
  `ObjRef::power_creep(name)`.
- **Gli argomenti facoltativi** sono `Option`: con `None` vengono omessi, come in JS.
- **Le opzioni** (`opts`, `style`) sono liste di opzioni tipizzate, un enum per funzione, con le
  chiavi della documentazione ufficiale: `&[MoveToOpt::Range(1), MoveToOpt::ReusePath(10)]` è
  `{ range: 1, reusePath: 10 }`, e `&[]` le omette. Gli enum sono `MoveToOpt` (`move_to`),
  `SpawnOpt` (`spawn_creep`) e gli stili di disegno di `visual`. Una chiave che non esiste, o un
  valore del tipo sbagliato, non compila.
- **Le costanti** (`RESOURCE_*`, `STRUCTURE_*`, parti del corpo...) sono gli enum di
  `constants`, generati dal file delle costanti del gioco. `body_cost` calcola il costo di un
  corpo.
- **Qualsiasi altro metodo** si può chiamare senza `api`: `Intent::new(target, "methodName",
  args)`. Funzionano anche i metodi annidati: `"spawning.cancel"` chiama
  `target.spawning.cancel()`. Un oggetto di opzioni con chiavi libere è
  `Opts::new().set("key", value)`.

`api` lascia fuori apposta i metodi che leggono soltanto (`find`, `look*`, `PathFinder`...),
`Memory` e i segment (sono `ctx.memory` e `ctx.segments`), `InterShardMemory` e `Game.cpu.halt`.
L'elenco e i motivi sono in `src/engine_not_touch/api/mod.rs`.

### Disegnare: `visual`

```rust
use crate::prelude::*; // visual, CircleOpt, LineStyle...

// h is an enemy, sp a spawn, c a creep
let style = [
    CircleOpt::Radius(0.5),
    CircleOpt::Stroke("#ff0000"),
    CircleOpt::LineStyle(LineStyle::Dashed),
];
ctx.out.push(visual::circle(h.pos.room, h.pos.x, h.pos.y, &style));
ctx.out.push(visual::text(c.pos.room, c.name, c.pos.x, f64::from(c.pos.y) - 0.6, &[]));
ctx.out.push(visual::map::line(sp.pos, c.pos, &[]));
```

- Un disegno dura un tick: ridisegnalo ogni tick in cui vuoi vederlo.
- I disegni nelle stanze richiedono una stanza visibile. Per le stanze che non vedi, disegna sulla
  mappa (`visual::map`).
- Le coordinate nella stanza accettano numeri interi e frazioni: `f64::from(c.pos.y) - 0.6` è
  appena sopra un creep.
- Il gioco non aggiunge costi di CPU oltre a serializzare le forme, fino a 500 KB per stanza (1000
  KB sulla mappa) per tick. Ogni forma è un intent.
- Ogni forma ha il suo enum di stile: `LineOpt`, `CircleOpt`, `RectOpt`, `PolyOpt`, `TextOpt`
  (`map::TextOpt` sulla mappa), con `LineStyle` e `Align` per i valori fissi. Ogni variante mostra
  la sua chiave e il suo default (`cargo doc --open`). `&[]` disegna con i default.
- I colori sono testo, come `"#ff0000"`; dimensioni e opacità sono `f64`: scrivi `1.0`, non `1`.

Il risultato di una chiamata (`OK`, `ERR_NOT_IN_RANGE`...) **non torna a Rust**: JS lo stampa in
console quando è un errore (vedi [Intent falliti](#intent-falliti)).

### Stampare in console: `log!`

```rust
log!("spawn {} has {} energy", spawn.name, spawn.energy_available);
```

Le righe vengono stampate alla fine del tick. Se Rust va in panic, le righe di quel tick vengono
stampate insieme al panic.

### Test

```powershell
cargo test
```

I test girano in modo nativo, senza Screeps e senza WASM. Testi un system costruendo un `World` a
mano e chiamando `run(&[&MySystem], &world, &mut state)`, come fanno gli esempi. Per i segment e
`Memory`, chiama `run_with` con uno `Storage` che li contiene:

```rust
let mut storage = Storage::default().with_segment(7, r#"{"ticks":4}"#).with_memory("{}");
let out = run_with(&[&MySystem], &world, &mut state, &mut storage);
let saved_segments = storage.take_segment_saves(); // [(7, "...json...")]
let saved_memory = storage.take_memory_save(); // Some("...json...") if a system saved it
```

---

## Memoria

Lo snapshot si perde alla fine di ogni tick. Quello che il bot deve ricordare va in uno di tre
posti, e tutti e tre sopravvivono ai riavvii:

| | `BotState` | memory segment | `Memory` |
|---|---|---|---|
| In un system | `ctx.state` | `ctx.segments` | `ctx.memory` |
| Dimensione | 100 KB | 100 KB l'uno, id da 0 a 99 | 2 MB |
| Caricata | sempre | quelli di `load_segments`, dal tick dopo | ogni tick, con `LOAD_MEMORY = true` |
| Salvata | da sola, ogni 10 tick | alla fine del tick, quando chiami `save` | alla fine del tick, quando chiami `save` |
| Usala per | quello che serve al bot ogni tick per decidere | i dati che tieni per te: statistiche, piani delle stanze | quello che vuoi leggere o cambiare dalla console del gioco |

Le tre impostazioni sono in fondo a `src/bot/mod.rs`: `STATE_SEGMENT`, `LOAD_MEMORY` e
`load_segments`. L'[esempio 06](examples/ita/06-memoria.md) usa un segment e `Memory`, passo
passo.

### `BotState`: `ctx.state`

Quello che serve al bot da un tick all'altro va in `BotState` (`src/bot/state.rs`):

- usa nomi e id come chiavi, mai gli indici dello snapshot;
- dai un default a ogni campo (`#[serde(default)]`), così lo stato salvato da una versione
  precedente si carica ancora;
- tienilo piccolo: è salvato come JSON in un memory segment, che tiene al massimo 100 KB.

`BotState` vive nell'heap di WASM: tra un tick e l'altro non viene né riletto né serializzato di
nuovo. Ogni 10 tick viene salvato nel segment `STATE_SEGMENT` (0 se non lo cambi), e dopo un
riavvio viene ricaricato da lì, quindi si perdono al massimo gli ultimi 10 tick. Se cambi
`STATE_SEGMENT`, il bot riparte con uno stato vuoto (quello vecchio resta nel segment vecchio):
scegli un segment che non usi per nient'altro.

### Memory segment: `ctx.segments`

Oltre a `Memory`, il gioco tiene 100 memory segment, id da 0 a 99, da 100 KB l'uno. Lo starter li
usa come JSON. In `src/bot/mod.rs` scegli quali caricare:

```rust
// the segments to load, besides the one of BotState: at most 9
pub fn load_segments(_state: &BotState, _world: &World) -> Vec<u8> {
    vec![7]
}
```

e un system li legge e li salva come tipi tuoi:

```rust
if let Some(seg) = ctx.segments.get_mut(7) {
    let mut stats: Stats = seg.read().unwrap_or_default();
    stats.ticks += 1;
    seg.save(&stats); // written at the end of the tick
}
```

- Il motore chiama `load_segments` ogni tick, dopo i system. Un segment che aggiungi è in
  `ctx.segments` dal tick dopo, perché il gioco lo carica un tick dopo; uno che togli ne esce.
  `load_segments` riceve lo stato e il mondo, così la lista può cambiare.
- `read` trasforma il JSON nel tuo tipo: `None` quando il segment è vuoto o contiene altro. `save`
  lo riscrive alla fine del tick. Si possono salvare solo i segment caricati.
- Il segment di `BotState` (`STATE_SEGMENT`) è sempre caricato e non è in `ctx.segments`.
- Al massimo 9 segment oltre a quello di `BotState`: gli id sopra 99, e quelli dopo il nono,
  restano fuori con una riga in console. Un segment più lungo di 100 KB non viene salvato: `save`
  restituisce `false` e il motivo è in console.
- Costo: JS manda un segment a Rust solo nei tick in cui il suo contenuto cambia, ma ogni `read`
  decodifica di nuovo il JSON. Leggi una volta per tick.
- Segment di altri giocatori: `raw_memory::set_active_foreign_segment("Name", None)`, poi
  `ctx.segments.foreign()` dal tick dopo. I tuoi segment pubblici:
  `raw_memory::set_public_segments` e `raw_memory::set_default_public_segment`.

### La `Memory` del gioco: `ctx.memory`

`Memory` è spenta: accendila in `src/bot/mod.rs` con `pub const LOAD_MEMORY: bool = true;`.

```rust
let mut mem: MyMemory = ctx.memory.read().unwrap_or_default();
mem.stats.ticks += 1;
ctx.memory.save(&mem);
```

- `read` dà tutta `Memory` come tuo tipo. Con `LOAD_MEMORY = false` restituisce `None`, e JS non
  legge mai `Memory`.
- `save` sostituisce tutta `Memory`, dopo i system e prima che girino gli intent. Quello che il
  gioco scrive in `Memory` durante gli intent, come i percorsi di `moveTo`, resta. `save`
  funziona anche con `LOAD_MEMORY = false`.
- Le chiavi che il tuo tipo non ha si perdono con `save`, anche `Memory.creeps`, dove `moveTo`
  tiene i suoi percorsi. Per tenerle, leggi e salva un tipo che tiene tutto, come
  `serde_json::Map<String, serde_json::Value>`, oppure aggiungi alla tua struct
  `#[serde(flatten)] other: serde_json::Map<String, serde_json::Value>`.
- Costo: JS manda `Memory` a Rust solo nei tick in cui cambia, ma ogni `read` la decodifica
  tutta. Leggi una volta per tick. `Memory` tiene al massimo 2 MB.

### Salvataggio, caricamento e riavvii

Un riavvio (global reset) succede quando il gioco ricrea l'ambiente del bot, per esempio dopo un
nuovo upload: l'heap di WASM riparte vuoto. Ecco come `js_src/persistence.js` sposta le tre
memorie tra il gioco e Rust:

- **`BotState`.** Ogni 10 tick (`SAVE_EVERY` in `persistence.js`) JS salva `bot.save()` nel
  segment `STATE_SEGMENT`. Dopo un riavvio `boot()` chiede a Rust `STATE_SEGMENT`, lo carica e,
  appena si può leggere (al più tardi il tick dopo), lo passa a `bot.init()`.
- **Prima di `bot.tick()`** JS manda a Rust ogni segment caricato, il segment dell'altro
  giocatore e, con `LOAD_MEMORY`, `Memory`, ma solo quando il testo è cambiato dall'ultima volta.
  Rust tiene la sua copia nell'heap di WASM. Dopo un riavvio entrambe le parti ripartono vuote e
  JS rimanda tutto.
- **Dopo `bot.tick()`**, prima degli intent, JS scrive `Memory` con `RawMemory.set`, poi i segment
  che Rust ha salvato. `RawMemory.set` perde quello che era già stato scritto in `Memory` nello
  stesso tick, per questo gira prima che qualcosa tocchi `Memory`.
- **Poi** JS chiama `RawMemory.setActiveSegments` con `STATE_SEGMENT` e gli id di
  `load_segments`, ogni tick. Non chiamarla da altro codice: ogni chiamata sostituisce la lista
  precedente.
- Alla fine del tick il gioco rifiuta più di 10 segment in `RawMemory.segments`, caricati e
  scritti insieme, e con loro butta via tutto il tick. Per questo Rust salva solo segment
  caricati, e ne carica al massimo 10, compreso quello di `BotState`.

`Memory` è usata anche da `moveTo` per i percorsi, e ogni 100 tick `main.js` toglie le voci dei
creep morti.

---

## Errori e diagnostica

Ogni errore è segnalato in console con il punto da correggere. Gli errori gravi (`ERROR:`)
vengono anche mandati per email con `Game.notify`, raggruppati: al massimo una email ogni 60
minuti.

| Cosa succede | Cosa vedi | Cosa fa il bot |
|---|---|---|
| **Panic di Rust** (`unwrap` su `None`, indice fuori range, `panic!`...) | `ERROR: Rust panic at src\bot\my.rs:17:13:` con il messaggio e le righe di `log!` scritte prima | gli intent del tick si perdono; al tick dopo la VM viene riavviata (`Game.cpu.halt`) e lo stato viene ricaricato dal segment |
| **JS e Rust non sono d'accordo sullo snapshot** | un panic che inizia con `snapshot error`, dice cosa è diverso e quale file correggere | come sopra |
| **Errore JS mentre scrive lo snapshot** (un campo che non esiste, un valore che non è un numero intero) | `ERROR: snapshot not built, tick skipped...` con sezione, record e posizione del valore | salta il tick e va avanti |
| **Un intent fallisce** | una riga sotto `[intents] N problem(s) in M intent(s):` | gli altri intent girano lo stesso |
| **La CPU finisce dentro Rust** | l'errore di timeout del gioco | al tick dopo la VM viene riavviata |
| **Lo stato non si può caricare** | `BotState: segment 0 could not be loaded...` con il motivo | riparte con uno stato vuoto |
| **Stato troppo grande** | `BotState NOT saved: N characters...` | non salva finché lo stato non torna sotto 100 KB |
| **Un segment o `Memory` troppo lunghi** | `segment 7 not saved: N characters, the game takes at most 102400` | `save` restituisce `false`, resta il contenuto vecchio |
| **`load_segments` chiede troppo** | `load_segments: segment N left out...` | carica gli altri |
| **Altri errori JS** | `ERROR: JS error, tick skipped:` con lo stack | salta il tick e va avanti |

Esempio di panic:

```text
ERROR: Rust panic at src\bot\workers.rs:42:31:
called `Option::unwrap()` on a `None` value
log! lines before the panic:
  tick 1234: 5 creeps
```

Dopo un panic l'istanza WASM può essere in uno stato incoerente, quindi `main.js` non la riusa: al
tick dopo chiede una VM nuova. Lo stato viene salvato ogni 10 tick, quindi si perdono al massimo
gli ultimi 10 tick di stato.

### Intent falliti

`applyIntents` segnala un problema per intent, con il riferimento usato da Rust, l'oggetto che ha
trovato, gli argomenti e il motivo:

```text
[intents] 3 problem(s) in 15 intent(s):
  creeps[1] [creep Bob].moveTo([source #srcA], {range: 1}) returned ERR_TIRED
  creeps[99].say(): not run, creeps[99] is past the end of the snapshot (3 creeps)
  Game.rooms.W1N1.createFlag(undefined): not run, new RoomPosition(60, 1, "W1N1") threw Error: ...
```

Ci sono due tipi di problemi:

- **errori nel codice**: un metodo che non esiste, un metodo che lancia un'eccezione, un indice
  oltre la fine dello snapshot, una `RoomPosition` non valida, intent illeggibili. Sono segnalati
  **sempre**;
- **risultati del gioco**: un codice di errore negativo (`ERR_NOT_IN_RANGE`...) o un oggetto che
  non esiste più o non è visibile. Sono segnalati solo con `LOG_FAILED_INTENTS = true` (in
  `js_src/bridge.js`). È il default, utile mentre scrivi il bot. Mettilo a `false` quando questi
  messaggi diventano rumore.

Ogni tick mostra al massimo 10 problemi; gli altri vengono solo contati.

### Errori dello snapshot

**JS e Rust non sono d'accordo.** Rust controlla lo snapshot a ogni tick. Se i campi di JS e di
Rust non sono lo stesso numero, si ferma con un panic che dice cosa non va:

```text
Rust panic at src\world\mod.rs:246:35:
snapshot error (section "construction_sites", record 0): JS writes 6 values per record but Rust reads 4. `write` in js_src/protocol.js and `Decode` in src/world/objects.rs must read the same fields
```

| Cosa è successo | La frase in console |
|---|---|
| un campo è acceso in JS ma non in Rust | `JS writes 6 values per record but Rust reads 4` |
| un campo è acceso in Rust ma non in JS | `Rust reads more than the 4 values that JS writes per record` |

Il numero di valori si può controllare solo sugli oggetti che arrivano: con una sezione vuota
l'errore compare solo quando arriva il primo oggetto.

**JS non riesce a scrivere lo snapshot.** Per esempio un nome di campo sbagliato,
`cs.structureTyp` al posto di `cs.structureType`. Il bot non si ferma: quel tick viene saltato, e
la console dice dove guardare:

```text
ERROR: snapshot not built, tick skipped. Check SECTIONS in js_src/protocol.js. section "construction_sites", record 0 [construction site ...], value 4: s() expects a string, got undefined
```

- `record 0` è il primo oggetto della lista; tra parentesi quadre c'è l'oggetto stesso;
- `value 4` è il quinto valore del record (si conta da 0): qui `structure_type`;
- `got undefined` vuol dire che il campo non esiste: controlla come l'hai scritto.

Un numero invece passa per `num(...)`, che trasforma un valore mancante in 0: un campo numerico
scritto male non dà errore, vale sempre 0.

`write() wrote 5 values, but 4 for record 0` vuol dire che due record hanno scritto un numero
diverso di valori. Ogni record deve scrivere gli stessi campi: non mettere un `w(...)` dentro un
`if`, e scrivi 0 (o `""`) quando un valore manca, come fanno già le righe del file.

---

## Lo snapshot (JS → Rust)

Un `Uint32Array` più una tabella di stringhe (unite con `'\0'`):

```text
[Game.time, cpu.limit, cpu.tickLimit, cpu.bucket, cpu.getUsed() in µs]
[key, len, n, record × n]   // un blocco per sezione, nell'ordine di Section
```

L'intestazione è `Game.time` e quattro valori di `Game.cpu`, letti come `World::time` e
`World::cpu`. JS scrive `Infinity` o un valore mancante come `4294967295`.

In ogni sezione, `key` è il nome della sezione (una stringa) e `len` il numero di valori per
record. JS conta `len` sul primo record e controlla che ogni altro record ne scriva altrettanti.
Una sezione spenta viene mandata con `n` = 0 e `len` = 0. Una stringa è il suo indice nella
tabella. Le stringhe sono *internate*: la stessa stringa ha sempre lo stesso indice.

Le sezioni accese all'inizio, con i loro campi di default:

| # | Sezione | Campi (`*` = stringa) |
|---|---|---|
| 0 | creeps | `name*, x, y, room*, energy_used, energy_free, spawning` |
| 1 | spawns | `name*, x, y, room*, energy_available, energy_capacity, spawning` |
| 2 | sources | `id*, x, y, room*` |
| 3 | controllers | `id*, x, y, room*` |
| 4 | towers | `id*, x, y, room*, energy` |
| 5 | hostiles | `id*, x, y, room*, hits` |

Le altre 37 sezioni seguono, fino a `outgoing_transactions`, nell'ordine di `Section::ALL`. Le
sezioni sono definite in tre posti, che devono restare allineati:

- `SECTIONS` in `js_src/protocol.js`;
- `World`, `World::read` e `Section` in `src/world/mod.rs`;
- i tipi e il loro `Decode` in `src/world/objects.rs`.

Tutte le sezioni sono già in tutti e tre, nello stesso ordine, e così i loro campi (come commenti
quando sono spenti). Un campo lista (uno store, un body...) è una stringa come
`"energy:300,H:500"`, scritta da `storeText`, `bodyText`, `effectsText`, `powersText`,
`directionsText` o `shardLimitsText` in `js_src/protocol.js`. Un campo `u64` sono due valori, i 32
bit alti e i 32 bit bassi, scritti da `big`.

Non c'è un numero di versione: ogni tick Rust controlla le chiavi e l'ordine delle sezioni, il
numero di valori per record, gli indici delle stringhe e i booleani. Se qualcosa non torna, il
panic spiega cosa è diverso e dove correggerlo. Il numero di valori si può controllare solo quando
una sezione ha almeno un record. Come accendere una sezione e i suoi campi è in
[Accendere i dati del gioco](#accendere-i-dati-del-gioco); i messaggi sono in
[Errori dello snapshot](#errori-dello-snapshot).

I creep in spawning **sono** nello snapshot, con `spawning = true`: così Rust li conta e non perde
la loro memoria.

---

## Gli intent (Rust → JS)

Un intent è una chiamata di metodo: **target, metodo, argomenti**.

```text
intent:     target (un argomento oggetto), metodo (stringa), argc, arg × argc
argomento:  tag, payload
```

Le stringhe (nomi dei metodi, nomi dei creep, chiavi delle opzioni...) vanno in una tabella di
uscita, che JS legge con `bot.tickStrings()` subito dopo `bot.tick()`.

| Tag | Nome | Payload | In JS diventa |
|---|---|---|---|
| 0 | `UNDEFINED` | | `undefined` |
| 1 | `NUM` | f64 in due u32 (prima la metà bassa) | numero |
| 2 | `BOOL` | 0 \| 1 | booleano |
| 3 | `STR` | stringa | stringa |
| 4 | `SNAP` | sezione, indice | un oggetto dello snapshot di questo tick |
| 5 | `ID` | stringa | `Game.getObjectById(id)` |
| 6 | `PATH` | n, stringa × n | `globalThis[k0][k1]...`, per esempio `Game.rooms.W1N1` |
| 7 | `POS` | x, y, room | `new RoomPosition(x, y, room)` |
| 8 | `LIST` | n, arg × n | array |
| 9 | `MAP` | n, (chiave, arg) × n | oggetto |
| 10 | `NULL` | | `null` |

I tag sono fissi: aggiungere un'azione non richiede tag nuovi. Il target usa lo stesso formato
(`SNAP`, `ID` o `PATH`). Gli argomenti `UNDEFINED` in coda non vengono mandati, quindi un
parametro facoltativo lasciato a `None`, o una lista di opzioni vuota `&[]`, viene davvero omesso.

Esempio:

```rust
spawn::spawn_creep(Section::Spawns.at(0), &[Part::Attack, Part::Move], "defender-100-0", &[])
```

in JS diventa:

```js
spawns[0].spawnCreep(["attack", "move"], "defender-100-0")
```

`applyIntents` in `bridge.js` è l'unico codice JS che esegue azioni. Esegue gli intent nell'ordine
in cui Rust li ha aggiunti, ognuno nel suo `try/catch`: un intent che fallisce non ferma gli
altri.

---

## Limiti noti

- **Risultati delle azioni.** Il codice restituito da una chiamata non torna a Rust: viene solo
  stampato in console. Controlla le condizioni in Rust prima di dare un ordine, come fanno gli
  esempi: la distanza con `in_range_to` / `is_near_to`, l'energia con `energy_used`, e così via.
- **Azioni simultanee.** Lo starter non applica le
  [regole del gioco](https://docs.screeps.com/simultaneous-actions.html). Due intent incompatibili
  sullo stesso creep vengono mandati entrambi, e il gioco ne esegue uno.
- **`is_busy` confronta i riferimenti come sono scritti.** Dice a un system successivo che uno
  precedente ha già dato un ordine a un creep, così l'ordine dei system fa da priorità (vedi
  l'[esempio 04](examples/ita/04-difesa.md)). Confronta il modo in cui hai indicato l'oggetto:
  `Section::Creeps.at(0)` e `ObjRef::creep("Bob")` sono diversi anche se sono lo stesso creep.
  Usa sempre la stessa forma, `Section::X.at(i)` per gli oggetti dello snapshot.
- **Pathfinding.** `moveTo` usa il pathfinding del gioco, in JS.
- **`InterShardMemory`.** Non supportata: lo starter legge e scrive solo la memoria del suo
  shard.
- **Formato dello stato.** Lo stato è JSON (`serde_json`): leggibile, e i campi nuovi con
  `#[serde(default)]` si caricano dai salvataggi vecchi. Con la memoria dell'esempio 03, 500 creep
  occupano circa 33 KB dei 100 KB del segment. Un formato binario occuperebbe circa la metà, ma
  non si carica più appena cambia una struct.
- **CPU.** `world.cpu` dà il limite dell'account, il bucket e la CPU usata prima che partisse
  Rust. Rust non può leggere l'orologio mentre gira (WASM non ha un orologio senza chiamare JS),
  quindi non può misurare i suoi system. Per misurare Rust, confronta `Game.cpu.getUsed()` in
  `js_src/main.js` prima e dopo `bot.tick()`.
- **Costo dello snapshot.** Ogni sezione accesa, e ogni campo, costa CPU di JS ogni tick, di più
  con più oggetti. Accendi solo quello che usa Rust: una sezione spenta non costa niente. Se un
  oggetto ti serve solo ogni tanto e ne conosci l'id, puoi dargli ordini con `ObjRef::id(id)`,
  senza nessuna sezione.
