# 05 · Più dati: accendere sezioni e campi

## Cosa ottieni

Rust vede del gioco solo quello che JS mette nello snapshot (vedi [00 · Concetti](00-concetti.md)).
Lo starter contiene già **tutto quello che il gioco offre**: tutte le strutture, i cantieri, le
risorse a terra, le tombe, le bandiere... e tutti i loro campi. Quasi tutto è **spento**, perché
ogni dato costa un po' di CPU a ogni tick: accendi solo quello che ti serve.

In questo esempio accendi i **cantieri** (construction site: il posto dove sta nascendo una
struttura), con il lavoro fatto e il lavoro totale. Alla fine:

- in Rust avrai la lista `world.construction_sites`, con id, posizione, lavoro fatto e lavoro
  totale di ogni cantiere;
- potrai dare ordini che riguardano un cantiere, per esempio "costruisci qui" (`creep::build`).

Lo stesso procedimento vale per qualunque altro dato: cambiano solo i nomi. In fondo trovi
[l'elenco di tutte le sezioni](#tutte-le-sezioni).

## Prima di iniziare

- Hai letto [00 · Concetti](00-concetti.md), in particolare le parti su `World` e `Section`.
- Non serve aver fatto gli esempi 01–04: qui si modificano solo file dello starter.
- Per vedere qualcosa nel gioco ti serve almeno un cantiere: piazzane uno dal gioco (per
  esempio una strada).

---

## Che cos'è una sezione

Lo snapshot è una lunga fila di numeri interi. Una **sezione** è il pezzo di quella fila che
contiene una lista di oggetti dello stesso tipo: tutti i creep, tutte le source, eccetera.
Ogni lista di `World` (`world.creeps`, `world.sources`...) viene da una sezione.

Ogni oggetto della lista è un **record**: un gruppo di numeri, sempre lo stesso numero di
valori e sempre nello stesso ordine. Un cantiere, per esempio, diventa 6 numeri:

```text
id      x    y    stanza   lavoro fatto   lavoro totale
 7     12   30      2          100             300
```

I testi (l'id `"5f3a..."`, il nome della stanza `"W1N1"`) non sono numeri: JS li mette in
una **tabella dei testi** a parte, e nel record scrive solo la loro posizione nella tabella.
Qui sopra, `7` vuol dire "il testo numero 7 della tabella" e `2` "il testo numero 2".

Prima dei record, ogni sezione ha un'intestazione di tre valori: il nome della sezione, quanti
valori ha ogni record (li conta JS da solo) e quanti record ci sono. Con due cantieri la sezione
intera è:

```text
"construction_sites"   6   2   [6 numeri del primo cantiere]   [6 numeri del secondo]
```

Rust legge questi numeri **nello stesso ordine** in cui JS li ha scritti. Per questo JS e Rust
devono essere d'accordo su due cose:

1. quali sezioni ci sono e in che ordine. Questo è già fatto: ogni sezione del gioco c'è in JS e
   in Rust, nello stesso ordine. Tu la accendi o la spegni e basta;
2. quali campi ha ogni record, e in che ordine. È quello che cambi quando accendi un campo: lo fai
   nello stesso modo in JS e in Rust.

Se il **numero** di campi è diverso, Rust se ne accorge a ogni tick e ti dice cosa correggere
(vedi [Se non funziona](#se-non-funziona)). Se invece il numero torna ma l'**ordine** è diverso
(in JS prima il lavoro totale, in Rust prima quello fatto), i numeri finiscono nel campo
sbagliato e nessuno se ne accorge. Per questo i campi sono già nell'ordine giusto in tutti i
file: devi solo togliere il commento, senza spostarli.

## I due interruttori

**1. La sezione, accesa o spenta.** Ogni sezione in `js_src/protocol.js` ha `enabled: true` o
`enabled: false`. Quando è `false`, JS non cerca nemmeno gli oggetti (nessuna CPU) e in Rust la
lista è sempre vuota.

**2. Il campo, acceso o spento.** Ogni campo è scritto in tre posti, e quando è spento è un
commento (comincia con `//`). Per accenderlo togli `// ` all'inizio della riga, in tutti e tre i
posti:

| File | Cosa fa | Il campo spento | Il campo acceso |
|---|---|---|---|
| `js_src/protocol.js` | JS scrive il valore | `// w(num(cs.progress)); // progress` | `w(num(cs.progress)); // progress` |
| `src/world.rs` | il campo del tipo in Rust | `// pub progress: u32,` | `pub progress: u32,` |
| `src/protocol.rs` | Rust legge il valore (`Decode`) | `// progress: r.u32(),` | `progress: r.u32(),` |

Il commento che resta in fondo alla riga JS (`// progress`) è il nome del campo in Rust: usalo
per trovare lo stesso campo negli altri due file.

In `src/world.rs` ogni campo ha anche, sulla riga sopra, la sua descrizione: `// /// Work done.`
Toglile il commento insieme al campo: diventa la documentazione del campo, che il tuo editor
mostra quando ci passi sopra con il mouse.

I campi accesi fin dall'inizio (per esempio `id` e `pos`) non sono commenti.

## Il piano

| Passo | File | Cosa fai |
|---|---|---|
| 1 | `js_src/protocol.js` | accendi la sezione `construction_sites` |
| 2 | `js_src/protocol.js` | accendi i campi `progress` e `progress_total` |
| 3 | `src/world.rs` | gli stessi due campi nel tipo `ConstructionSite` |
| 4 | `src/protocol.rs` | gli stessi due campi nel `Decode` di `ConstructionSite` |
| 5 | | compila e prova |

Per ogni passo trovi il pezzo com'è **prima** e come deve diventare **dopo**: cerca il "prima"
nel file e sostituiscilo con il "dopo".

---

## Passo 1: accendere la sezione

Apri `js_src/protocol.js`. La lista `SECTIONS`, verso la fine del file, contiene una voce per
ogni sezione, nello stesso ordine di Rust. Cerca quella con `key: "construction_sites"`.

**Prima:**

```js
        key: "construction_sites",
        enabled: false,
        collect: () => Object.values(Game.constructionSites),
        write: writeConstructionSite,
```

**Dopo:**

```js
        key: "construction_sites",
        enabled: true,
        collect: () => Object.values(Game.constructionSites),
        write: writeConstructionSite,
```

Ogni voce è un **oggetto** JavaScript, un gruppo di coppie `nome: valore`:

- `key: "construction_sites"` è il nome della sezione. In Rust è la lista
  `world.construction_sites` e `Section::ConstructionSites`.
- `enabled: true` accende la sezione. Con `false` la lista in Rust resta vuota.
- `collect: () => Object.values(Game.constructionSites)`: `() => ...` è una **funzione** senza
  parametri che restituisce quello che c'è dopo la freccia. JS la chiama una volta per tick per
  avere la lista degli oggetti.
  - `Game.constructionSites` contiene i tuoi cantieri, in tutte le stanze, in questa forma:
    `{ "id1": cantiere1, "id2": cantiere2 }`.
  - `Object.values(...)` ne prende solo i valori, in una lista: `[cantiere1, cantiere2]`.
  - L'ordine di questa lista è quello che in Rust diventa la posizione: `cantiere1` sarà
    `world.construction_sites[0]`.
- `write: writeConstructionSite` è la funzione che scrive **un** record. JS la chiama una volta
  per ogni oggetto della lista. Quasi tutte le sezioni ce l'hanno lì, come
  `write: (c, w, s) => { ... }`; questa invece usa una funzione scritta più in alto nel file,
  perché i cantieri degli altri giocatori (`hostile_construction_sites`) hanno gli stessi campi.

Già solo con questo passo hai `world.construction_sites` con l'`id` e la `pos` di ogni cantiere,
i campi accesi fin dall'inizio. Se ti serve solo la posizione, puoi saltare al
[passo 5](#passo-5-compila-e-prova).

---

## Passo 2: i campi in JS

Sempre in `js_src/protocol.js`, più in alto, cerca `function writeConstructionSite`.

**Prima:**

```js
function writeConstructionSite(cs, w, s) {
    w(s(cs.id));
    pos(cs.pos, w, s);
    // w(s(cs.structureType)); // structure_type
    // w(num(cs.progress)); // progress
    // w(num(cs.progressTotal)); // progress_total
    // w(cs.my ? 1 : 0); // my
    // w(s(cs.owner ? cs.owner.username : "")); // owner
    // w(s(effectsText(cs.effects))); // effects
}
```

**Dopo:**

```js
function writeConstructionSite(cs, w, s) {
    w(s(cs.id));
    pos(cs.pos, w, s);
    // w(s(cs.structureType)); // structure_type
    w(num(cs.progress)); // progress
    w(num(cs.progressTotal)); // progress_total
    // w(cs.my ? 1 : 0); // my
    // w(s(cs.owner ? cs.owner.username : "")); // owner
    // w(s(effectsText(cs.effects))); // effects
}
```

Riga per riga:

- `function writeConstructionSite(cs, w, s)` ha tre parametri:
  - `cs` è il cantiere da scrivere (`cs` sta per *construction site*);
  - `w` scrive un valore nel record;
  - `s` mette un testo nella tabella dei testi e restituisce la sua posizione.
- `w(s(cs.id))`: mette l'id nella tabella e scrive la sua posizione. **1 valore.**
- `pos(cs.pos, w, s)`: `pos` è una funzione che trovi all'inizio del file. Scrive x, y e il
  nome della stanza. **3 valori.**
- `w(num(cs.progress))`: il lavoro già fatto sul cantiere. **1 valore.**
- `w(num(cs.progressTotal))`: il lavoro che serve in tutto per finirlo. **1 valore.**
- `num(...)` trasforma quello che dà il gioco in un numero che `w` accetta: un intero da 0 in su.
  Se il gioco non dà niente (`undefined`), diventa 0.

I nomi `progress` e `progressTotal` sono quelli della documentazione ufficiale di
`ConstructionSite`. Le altre righe restano commenti: quei campi non vengono inviati.

### Cosa può scrivere `w`

`w` accetta solo numeri interi da 0 a 4294967295. Tutto il resto va trasformato prima, e le
righe del file lo fanno già. Per leggerle:

| Il dato è... | In JS | Valori | In Rust il campo è | e si legge con |
|---|---|---|---|---|
| un testo (id, nome) | `w(s(testo))` | 1 | `&'a str` | `r.str()` |
| un numero | `w(num(numero))` | 1 | `u32` | `r.u32()` |
| vero/falso | `w(condizione ? 1 : 0)` | 1 | `bool` | `r.bool()` |
| una posizione | `pos(oggetto.pos, w, s)` | 3 | `Pos<'a>` | `r.pos()` |
| una lista (uno store, un corpo...) | `w(s(storeText(...)))` | 1 | `Store<'a>`, `Body<'a>`... | `Store(r.str())` |

`condizione ? 1 : 0` vuol dire "1 se la condizione è vera, altrimenti 0". Le liste sono spiegate
in [Liste: store, body e altre](#liste-store-body-e-altre).

---

## Passo 3: i campi nel tipo

Ora Rust deve sapere che anche un cantiere ha questi due campi. Apri `src/world.rs` e cerca
`pub struct ConstructionSite`.

**Prima:**

```rust
pub struct ConstructionSite<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// What it builds: compare with `StructureType::Road.value()`.
    // pub structure_type: &'a str,
    // /// Work done.
    // pub progress: u32,
    // /// Work needed in total.
    // pub progress_total: u32,
    // /// It is yours.
    // pub my: bool,
    // /// The player who owns it, "" if none.
    // pub owner: &'a str,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}
```

**Dopo:**

```rust
pub struct ConstructionSite<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// What it builds: compare with `StructureType::Road.value()`.
    // pub structure_type: &'a str,
    /// Work done.
    pub progress: u32,
    /// Work needed in total.
    pub progress_total: u32,
    // /// It is yours.
    // pub my: bool,
    // /// The player who owns it, "" if none.
    // pub owner: &'a str,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}
```

Riga per riga:

- `pub struct ConstructionSite<'a> { ... }` definisce il tipo: un gruppo di campi con un nome.
  `pub` vuol dire "pubblico": lo possono usare anche gli altri file, come i tuoi system.
- Subito sopra c'è `#[derive(Debug, Clone, Default)]`, che chiede a Rust di scrivere da solo tre
  capacità: `Debug` permette di stampare un cantiere con `{:?}` (come nell'esempio 03), `Clone` di
  copiarlo con `.clone()`, `Default` di crearne uno con tutti i campi vuoti (0, `""`, `false`): ti
  servirà [nei test](#i-tuoi-test-e-default).
- `/// Work done.` è un commento di documentazione: descrive il campo che viene subito dopo.
- Un campo per ogni valore scritto da JS, **nello stesso ordine**:
  - `id: &'a str` è un testo (l'id del cantiere);
  - `pos: Pos<'a>` è una posizione: x, y e stanza;
  - `progress: u32` e `progress_total: u32` sono numeri interi da 0 in su. In Rust i nomi si
    scrivono con il trattino basso: `progressTotal` diventa `progress_total`.

### Che cos'è `'a`

Il testo dell'id non viene copiato: il campo `id` "punta" al testo che JS ha passato a Rust
per questo tick. `&'a str` vuol dire proprio questo: "un testo preso in prestito, che vive
quanto lo snapshot". `'a` (si legge "a") è solo il nome di quella durata.

Per te le conseguenze pratiche sono due:

1. Non devi scriverlo tu: i campi nel file ce l'hanno già dove serve.
2. Questi valori valgono solo durante il tick. Se vuoi ricordare un testo nella memoria
   (`BotState`), salvalo come `String`, con `.to_string()` (vedi l'esempio 02).

---

## Passo 4: leggere i campi

Ora apri `src/protocol.rs` e cerca `impl<'a> Decode<'a> for ConstructionSite<'a>`.

**Prima:**

```rust
impl<'a> Decode<'a> for ConstructionSite<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        ConstructionSite {
            id: r.str(),
            pos: r.pos(),
            // structure_type: r.str(),
            // progress: r.u32(),
            // progress_total: r.u32(),
            // my: r.bool(),
            // owner: r.str(),
            // effects: Effects(r.str()),
        }
    }
}
```

**Dopo:**

```rust
impl<'a> Decode<'a> for ConstructionSite<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        ConstructionSite {
            id: r.str(),
            pos: r.pos(),
            // structure_type: r.str(),
            progress: r.u32(),
            progress_total: r.u32(),
            // my: r.bool(),
            // owner: r.str(),
            // effects: Effects(r.str()),
        }
    }
}
```

Riga per riga:

- `impl<'a> Decode<'a> for ConstructionSite<'a>`: "ecco come si legge un `ConstructionSite`
  dallo snapshot". `Decode` è un trait, come `System` nell'esempio 01: una capacità con delle
  funzioni da scrivere.
- `fn decode(r: &mut Reader<'_, 'a>) -> Self`: `r` è il **lettore**. Tiene il segno di dove è
  arrivato nella fila di numeri, e ogni lettura lo fa avanzare. `-> Self` vuol dire "restituisce
  un valore del tipo stesso", cioè un `ConstructionSite`.
- `ConstructionSite { ... }` costruisce il cantiere, un campo alla volta:
  - `id: r.str()` legge 1 valore e lo cerca nella tabella dei testi;
  - `pos: r.pos()` legge 3 valori: x, y e il nome della stanza;
  - `progress: r.u32()` e `progress_total: r.u32()` leggono un numero ciascuno.

Rust esegue queste righe dall'alto in basso, quindi **l'ordine delle righe è l'ordine di
lettura**, ed è lo stesso dei `w(...)` del passo 2. Per questo togli il commento alle righe dove
sono, senza spostarle.

---

## Passo 5: compila e prova

1. Nella cartella del progetto:

   ```text
   cargo test
   ```

   Alla fine deve comparire `test result: ok.` Se invece compare un errore, cercalo nella
   tabella di [Se non funziona](#se-non-funziona).

2. Carica il bot nel gioco (`npm run deploy -- --server mmo`, o il tuo server).

3. Se nel gioco non vedi nessun messaggio di errore, JS e Rust sono d'accordo: a ogni tick
   `world.construction_sites` contiene i tuoi cantieri.

Per vederli davvero, stampali con `log!` all'inizio del `run` di un tuo system, subito dopo
`let world = ctx.world;`:

```rust
if world.time.is_multiple_of(20) {
    for site in &world.construction_sites {
        log!("{}: {}/{}", site.id, site.progress, site.progress_total);
    }
}
```

- `for site in &world.construction_sites` scorre la lista. `&` vuol dire che la guarda
  senza prenderla per sé: dopo il ciclo la lista è ancora usabile.
- Ogni 20 tick, nella console compare una riga per cantiere, per esempio `5f3a...: 100/300`.

Quando hai visto che funziona, togli la stampa.

---

## Usare la sezione in un system

Ora la sezione si usa come quelle dello starter:

- `world.construction_sites` è la lista dei cantieri di questo tick;
- `Section::ConstructionSites.at(k)` indica il cantiere in posizione `k`, come bersaglio di un ordine;
- `closest(c.pos, &world.construction_sites)` trova il cantiere più vicino al creep `c`.

Per esempio, dentro il `for` sui creep di un system (come nell'esempio 01, dove `c` è il creep
e `me` è `Section::Creeps.at(i)`):

```rust
let Some(k) = closest(c.pos, &world.construction_sites) else {
    continue;
};
let site = Section::ConstructionSites.at(k);
if c.pos.in_range_to(&world.construction_sites[k].pos, 3) {
    ctx.out.push(creep::build(me, site));
} else {
    let opts = [MoveToOpt::Range(3)];
    ctx.out.push(creep::move_to(me, site, &opts));
}
```

È lo stesso schema del controller nell'esempio 01:

- cerca il cantiere più vicino nella stessa stanza; se non ce n'è, salta il creep;
- `creep::build(me, site)` è `creep.build(site)` del gioco. Funziona fino a distanza 3. Ogni
  parte `WORK` aggiunge 5 di lavoro al cantiere a ogni tick, e consuma 5 di energia del creep;
- se è più lontano di 3, il creep cammina verso il cantiere e si ferma a distanza 3.

Due cose da sapere:

- Un creep senza energia non può costruire: il gioco risponde `ERR_NOT_ENOUGH_RESOURCES`.
  Prima deve raccogliere, come i worker degli esempi 01 e 03.
- Se usi gli esempi 02–04, i worker sono già comandati da `Workers`. Il posto giusto per
  farli costruire è la macchina a stati dell'esempio 03: un nuovo stato `Task::Build`, che
  sceglie un cantiere quando il creep è pieno e torna a `Task::Harvest` quando è vuoto.

---

## Liste: store, body e altre

Alcuni dati sono una lista: cosa contiene un container, le parti del corpo di un creep, gli
effetti su un oggetto. JS li invia come **un solo testo**, per esempio `"energy:300,H:500"`, e in
Rust li leggi con i piccoli tipi di `src/world/lists.rs`:

| Tipo del campo | Il testo inviato da JS | Cosa puoi chiedere |
|---|---|---|
| `Store` | `"energy:300,H:500"` | `store.get(ResourceType::Energy)` dà 300; `store.used()` dà 800; `store.iter()` dà ogni risorsa con la sua quantità |
| `Body` | `"work:100,move:100"` | `body.count(Part::Work)` conta le parti `WORK`; `body.active(Part::Work)` solo quelle che funzionano ancora; `body.parts()` dà ogni parte |
| `Effects` | `"6:3:20"` | `effects.get(Power::OperateExtension.value())` dà l'effetto, se c'è |
| `Powers` | `"1:2:0"` | `powers.get(Power::GenerateOps)` dà livello e cooldown |
| `Directions` | `"1,3"` | `directions.iter()` dà `Direction::Top`, poi `Direction::Right` |

Un campo lista si accende come gli altri, nei tre posti. Per esempio lo `store` dei container
(dopo aver acceso la sezione `containers`, come nel passo 1):

| File | La riga a cui togliere il commento |
|---|---|
| `js_src/protocol.js` | `w(s(storeText(ct.store))); // store` |
| `src/world.rs` | `pub store: Store<'a>,` (e la sua descrizione sopra) |
| `src/protocol.rs` | `store: Store(r.str()),` |

Poi, in un system:

```rust
for ct in &world.containers {
    let energy = ct.store.get(ResourceType::Energy);
    log!("container {}: {} energy", ct.id, energy);
}
```

`ResourceType`, `Part`, `Power` e `Direction` vengono da `crate::api`: aggiungili alle righe
`use` all'inizio del file, come hai fatto con `Part` nell'esempio 01.

---

## Tutte le sezioni

Ogni sezione è una lista di `World`, del tipo nella seconda colonna. Per vedere quali campi ha un
tipo, apri `src/world.rs`: ogni tipo li elenca tutti, quelli spenti come commenti con una breve
descrizione. I commenti all'inizio di `js_src/protocol.js` riassumono gli interruttori.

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

Due cose da sapere:

- Un numero che il gioco non dà diventa 0, e un testo diventa `""`. Per esempio
  `reservation_ticks_to_end` di un controller è 0 se nessuno l'ha prenotato.
- Tipi e nomi come `structure_type` o `mineral_type` sono testi così come li scrive il gioco.
  Confrontali con gli enum di `crate::api`, per esempio
  `site.structure_type == StructureType::Road.value()`.

---

## I tuoi test e `Default`

Se nei tuoi test costruisci oggetti a mano, come negli esempi 01–04:

```rust
let bob = Creep {
    name: "Bob",
    pos: Pos::new(10, 10, "W1N1"),
    energy_used: 0,
    energy_free: 50,
    spawning: false,
};
```

dopo che accendi un campo di `Creep` (per esempio `hits`) il test non compila più:
``missing field `hits` in initializer of `world::Creep<'_>` ``. Ogni campo deve avere un valore.
Aggiungi `..Default::default()` come ultima riga, come fai già con `World` nell'esempio 01: vuol
dire "tutti gli altri campi con il loro valore vuoto" (0, `""`, `false`).

```rust
let bob = Creep {
    name: "Bob",
    pos: Pos::new(10, 10, "W1N1"),
    energy_used: 0,
    energy_free: 50,
    spawning: false,
    ..Default::default()
};
```

I test dello starter (in fondo a `src/protocol.rs`) non ne hanno bisogno: continuano a funzionare
qualunque campo accendi.

## Se il gioco aggiunge qualcosa di nuovo

Tutto quello che il gioco ha oggi è già nello starter. Se un aggiornamento del gioco aggiunge:

- **un campo** a un oggetto: aggiungilo nei tre posti dei [due interruttori](#i-due-interruttori),
  in fondo alla lista dei campi, nella stessa posizione in tutti e tre;
- **un nuovo tipo di oggetto**: aggiungi una sezione. Copiane una che c'è già, per esempio
  `flags`, e cambia i nomi. I posti sono: la voce in `SECTIONS` (`js_src/protocol.js`); in
  `src/world.rs` il tipo, il campo in `World`, la voce in `Section`, in `Section::ALL` e in
  `Section::key`, e il nome in `impl_has_pos!` se il tipo ha una `pos`; in `src/protocol.rs` il
  `Decode` e la riga in `decode()`. Mettila in fondo a ogni lista, così l'ordine resta uguale
  dappertutto. Se dimentichi un posto, il compilatore o i controlli di Rust ti dicono quale.

---

## Se non funziona

### Errori di `cargo test` o di compilazione

Di solito vuol dire che hai tolto il commento a un campo in un posto ma non in un altro. Il
compilatore può dare più errori insieme: guarda il primo.

| Il messaggio contiene | Cosa manca |
|---|---|
| ``struct `world::ConstructionSite<'_>` has no field named `progress` `` | il passo 3: il campo nel tipo (`src/world.rs`) |
| ``missing field `progress` in initializer of `world::ConstructionSite<'_>` `` | il passo 4: il campo nel `Decode` (`src/protocol.rs`) |
| ``no field `progress` on type `&world::ConstructionSite<'_>` `` | un tuo system usa un campo ancora spento: accendilo (passi 2–4) |
| ``missing field `hits` in initializer of `world::Creep<'_>` `` in un tuo test | `..Default::default()`, vedi [I tuoi test e `Default`](#i-tuoi-test-e-default) |

`world::` davanti a un nome indica solo il file dove si trova (`src/world.rs`).

### Errori nel gioco: Rust e JS non sono d'accordo

Rust controlla lo snapshot a ogni tick. Se i campi di JS e di Rust non sono lo stesso numero, si
ferma con un panic. In console vedi il file e la riga di Rust dove si è accorto del problema, e
poi una frase che dice cosa non va. Per esempio, se accendi i campi in JS (passo 2) ma non in
Rust:

```text
Rust panic at src\protocol.rs:796:31:
snapshot error (section "construction_sites", record 0): JS writes 6 values per record but Rust reads 4. `write` in js_src/protocol.js and `Decode` in src/protocol.rs must read the same fields
```

(I numeri dopo il nome del file sono la riga e la colonna: nel tuo file possono essere diversi.)

| Cosa è successo | La frase in console |
|---|---|
| un campo è acceso in JS ma non in Rust | `(section "construction_sites", record 0): JS writes 6 values per record but Rust reads 4. ...` |
| un campo è acceso in Rust ma non in JS | `(section "construction_sites", record 0): Rust reads more than the 4 values that JS writes per record. ...` |

Rust confronta i campi sugli oggetti che riceve: con zero cantieri non c'è niente da
confrontare, e l'errore compare solo quando arriva il primo. Per provare, piazza un cantiere.

Dopo un panic il bot viene riavviato al tick successivo (vedi [Errors and diagnostics](../../reference.md#errors-and-diagnostics), in inglese).
Correggi, ricompila e ricarica.

### Errori nel gioco: JS non riesce a scrivere lo snapshot

Questi errori vengono dalla parte JS: per esempio un nome di campo sbagliato. Non fermano il
bot: quel tick viene saltato, e la console dice dove guardare. Per esempio, con `cs.structureTyp`
al posto di `cs.structureType`:

```text
ERROR: snapshot not built, tick skipped. Check SECTIONS in js_src/protocol.js. section "construction_sites", record 0 [construction site ...], value 4: s() expects a string, got undefined
```

- `record 0` è il primo cantiere della lista; tra parentesi quadre c'è il cantiere stesso;
- `value 4` è il quinto valore del record (si conta da 0): qui `structure_type`;
- `got undefined` vuol dire che il campo non esiste: controlla come l'hai scritto.

Un numero invece passa per `num(...)`, che trasforma un valore mancante in 0: un campo numerico
scritto male non dà errore, vale sempre 0. Se un campo vale sempre 0, controlla come l'hai
scritto.

Un altro errore che puoi vedere: `write() wrote 5 values, but 4 for record 0. Every record must
write the same values: no w() inside an if`. Ogni record deve scrivere gli stessi campi: non
mettere un `w(...)` dentro un `if`. Se un valore non c'è sempre, scrivi 0 (o `""`) quando manca,
come fanno già le righe del file.

### `world.construction_sites` è sempre vuota

- La sezione è ancora spenta: controlla `enabled: true` (passo 1).
- Nel gioco non hai cantieri.

Se dai un ordine a un oggetto di una sezione spenta, la console dice
`the section is off (enabled: false in js_src/protocol.js)`.

---

## Quanto costa

Ogni sezione accesa, e ogni campo, costa un po' di CPU a ogni tick, in JS, per raccogliere gli
oggetti e scrivere i numeri. Per pochi oggetti è pochissimo, ma una sezione con migliaia di
oggetti (per esempio tutte le strade di tutte le stanze) si sente. Le liste (`Store`, `Body`...)
costano un po' più dei numeri, perché JS deve trasformarle in testo.

Accendi solo quello che Rust usa davvero. Se un oggetto ti serve solo ogni tanto, e ne conosci
l'id, puoi dargli un ordine senza nessuna sezione, con `ObjRef::id(id)` (vedi
[00 · Concetti](00-concetti.md)).

## Riepilogo

- Una sezione è una lista di oggetti dello stesso tipo, scritta da JS come numeri e letta da
  Rust nello stesso ordine. Tutte le sezioni del gioco ci sono già: le accendi con
  `enabled: true` in `js_src/protocol.js`.
- Un campo si accende togliendo `// ` in tre posti: `js_src/protocol.js` (JS lo scrive),
  `src/world.rs` (il campo del tipo) e `src/protocol.rs` (Rust lo legge). Non spostare le righe:
  il loro ordine è l'ordine di lettura.
- Le liste (store, body, effetti...) viaggiano come testo e si leggono con `Store`, `Body` e gli
  altri tipi di `src/world/lists.rs`.
- I testi sono `&'a str` e valgono solo per il tick: per ricordarli, salvali come `String`.
- Nei tuoi test, `..Default::default()` riempie i campi che non scrivi.
- Accendi solo quello che usi: ogni campo costa CPU a ogni tick.
