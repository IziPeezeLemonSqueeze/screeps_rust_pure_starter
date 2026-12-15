# 05 · Dati nuovi: aggiungere una sezione allo snapshot

## Cosa ottieni

Rust vede del gioco solo quello che JS mette nello snapshot (vedi [00 · Concetti](00-concetti.md)).
Lo starter contiene creep, spawn, source, controller, torri e nemici. Tutto il resto
(cantieri, container, risorse a terra, laboratori...) Rust non lo vede finché non lo aggiungi tu.

In questo esempio aggiungi i **cantieri** (construction site: il posto dove sta nascendo una
struttura). Alla fine:

- in Rust avrai la lista `world.construction_sites`, con id, posizione, lavoro fatto e lavoro
  totale di ogni cantiere;
- potrai dare ordini che riguardano un cantiere, per esempio "costruisci qui" (`creep::build`).

Lo stesso procedimento vale per qualunque altro dato: cambiano solo i nomi e i campi.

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
valori ha ogni record e quanti record ci sono. Con due cantieri la sezione intera è:

```text
"construction_sites"   6   2   [6 numeri del primo cantiere]   [6 numeri del secondo]
```

Rust legge questi numeri **nello stesso ordine** in cui JS li ha scritti. Per questo JS e Rust
devono essere d'accordo su tre cose:

1. quali sezioni ci sono e in che ordine;
2. quanti valori ha ogni record;
3. cosa vuol dire ogni valore (il primo è l'id, poi la posizione, eccetera).

Sulle prime due, se non sono d'accordo, Rust se ne accorge a ogni tick e ti dice cosa
correggere (vedi [Se non funziona](#se-non-funziona)). Sulla terza no: se in JS scrivi prima il
lavoro totale e poi quello fatto, e in Rust li leggi al contrario, i numeri finiscono nel campo
sbagliato e nessuno se ne accorge. Quindi controlla sempre l'ordine a occhio.

## Il piano

Si toccano tre file, in otto punti:

| Passo | File | Cosa aggiungi |
|---|---|---|
| 1 | `js_src/protocol.js` | la sezione in `SECTIONS`: quali oggetti prendere e quali valori scrivere |
| 2 | `src/world.rs` | il tipo `ConstructionSite`: come è fatto un cantiere in Rust |
| 3 | `src/world.rs` | il campo `construction_sites` in `World` |
| 4 | `src/world.rs` | la voce `ConstructionSites` in `Section` (in tre posti) |
| 5 | `src/world.rs` | `ConstructionSite` nella lista di `impl_has_pos!`, per poter usare `closest` |
| 6 | `src/protocol.rs` | come si legge un cantiere dai numeri (`Decode`) |
| 7 | `src/protocol.rs` | la riga che legge la sezione in `decode()` |
| 8 | `src/protocol.rs` | la sezione nel test `decodes_every_section` |

Non c'è un file completo da copiare, perché modifichi file dello starter che contengono anche
altro. Per ogni passo trovi il pezzo com'è **prima** e come deve diventare **dopo**: cerca il
"prima" nel file e sostituiscilo con il "dopo".

---

## Passo 1: JS, cosa raccogliere e cosa scrivere

Apri `js_src/protocol.js`. La lista `SECTIONS` contiene una voce per ogni sezione. La nuova va
in fondo, dopo `hostiles`.

**Prima** (la fine di `SECTIONS`):

```js
    {
        key: "hostiles",
        len: 5,
        collect: () => inRooms((r) => r.find(FIND_HOSTILE_CREEPS)),
        write: (h, w, s) => {
            w(s(h.id));
            pos(h.pos, w, s);
            w(h.hits);
        },
    },
];
```

**Dopo:**

```js
    {
        key: "hostiles",
        len: 5,
        collect: () => inRooms((r) => r.find(FIND_HOSTILE_CREEPS)),
        write: (h, w, s) => {
            w(s(h.id));
            pos(h.pos, w, s);
            w(h.hits);
        },
    },
    {
        key: "construction_sites",
        len: 6,
        collect: () => Object.values(Game.constructionSites),
        write: (cs, w, s) => {
            w(s(cs.id));
            pos(cs.pos, w, s);
            w(cs.progress);
            w(cs.progressTotal);
        },
    },
];
```

Riga per riga:

- `{ ... },` è un **oggetto** JavaScript: un gruppo di coppie `nome: valore`. Ogni sezione è
  un oggetto con quattro valori: `key`, `len`, `collect` e `write`. La virgola dopo `}` separa
  questa voce dalla successiva; `];` chiude la lista.
- `key: "construction_sites"` è il nome della sezione. In Rust dovrai scrivere lo stesso nome,
  lettera per lettera (passo 4).
- `len: 6` è il numero di valori di ogni record. Va contato a mano, vedi sotto.
- `collect: () => Object.values(Game.constructionSites)`: `() => ...` è una **funzione** senza
  parametri che restituisce quello che c'è dopo la freccia. JS la chiama una volta per tick
  per avere la lista degli oggetti.
  - `Game.constructionSites` contiene i tuoi cantieri, in tutte le stanze, in questa forma:
    `{ "id1": cantiere1, "id2": cantiere2 }`.
  - `Object.values(...)` ne prende solo i valori, in una lista: `[cantiere1, cantiere2]`.
  - L'ordine di questa lista è quello che in Rust diventa la posizione: `cantiere1` sarà
    `world.construction_sites[0]`.
- `write: (cs, w, s) => { ... }` è la funzione che scrive **un** record. JS la chiama una volta
  per ogni oggetto della lista. Ha tre parametri:
  - `cs` è il cantiere da scrivere. Il nome lo scegli tu: `cs` sta per *construction site*;
  - `w` scrive un valore nel record;
  - `s` mette un testo nella tabella dei testi e restituisce la sua posizione.
- `w(s(cs.id))`: mette l'id nella tabella e scrive la sua posizione. **1 valore.**
- `pos(cs.pos, w, s)`: `pos` è una funzione che trovi all'inizio del file. Scrive x, y e il
  nome della stanza. **3 valori.**
- `w(cs.progress)`: il lavoro già fatto sul cantiere. **1 valore.**
- `w(cs.progressTotal)`: il lavoro che serve in tutto per finirlo. **1 valore.**

Totale: 1 + 3 + 1 + 1 = **6**, ed è il numero da scrivere in `len`.

I nomi `id`, `pos`, `progress` e `progressTotal` sono quelli della documentazione ufficiale di
`ConstructionSite`. Se ti serve un altro campo, cercalo lì e aggiungi un `w(...)` (e aumenta `len`).

### Cosa può scrivere `w`

`w` accetta solo numeri interi da 0 a 4294967295. Tutto il resto va trasformato prima:

| Il dato è... | In JS scrivi | Valori | In Rust il campo è | e si legge con |
|---|---|---|---|---|
| un testo (id, nome) | `w(s(testo))` | 1 | `&'a str` | `r.str()` |
| un numero intero da 0 in su | `w(numero)` | 1 | `u32` | `r.u32()` |
| vero/falso | `w(condizione ? 1 : 0)` | 1 | `bool` | `r.bool()` |
| una posizione | `pos(oggetto.pos, w, s)` | 3 | `Pos<'a>` | `r.pos()` |

`condizione ? 1 : 0` vuol dire "1 se la condizione è vera, altrimenti 0". Numeri negativi, con
la virgola, `undefined` o testi passati a `w` senza `s` fanno fallire lo snapshot, con un
messaggio che dice quale sezione, quale record e quale valore.

---

## Passo 2: il tipo del record

Ora Rust deve sapere com'è fatto un cantiere. Apri `src/world.rs` e cerca queste righe:

```text
/// The snapshot: one vector per section. Indexes into these vectors are what
/// `Section::at` turns into intent targets.
#[derive(Debug, Default)]
pub struct World<'a> {
```

Subito **sopra** la prima di queste righe, aggiungi:

```rust
/// One of your construction sites (`Game.constructionSites`).
#[derive(Debug, Clone)]
pub struct ConstructionSite<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    pub progress: u32,
    pub progress_total: u32,
}
```

Riga per riga:

- `/// ...` è un commento di documentazione: descrive la cosa che viene subito dopo.
- `#[derive(Debug, Clone)]` chiede a Rust di scrivere da solo due capacità: `Debug` permette di
  stampare un cantiere con `{:?}` (come nell'esempio 03), `Clone` di copiarlo con `.clone()`.
  Tutti gli altri tipi di `world.rs` hanno la stessa riga.
- `pub struct ConstructionSite<'a> { ... }` definisce il tipo: un gruppo di campi con un nome.
  `pub` vuol dire "pubblico": lo possono usare anche gli altri file, come i tuoi system.
- Un campo per ogni dato scritto da JS, **nello stesso ordine**:
  - `id: &'a str` è un testo (l'id del cantiere);
  - `pos: Pos<'a>` è una posizione: x, y e stanza;
  - `progress: u32` e `progress_total: u32` sono numeri interi da 0 in su. In Rust i nomi si
    scrivono con il trattino basso: `progressTotal` diventa `progress_total`.

### Che cos'è `'a`

Il testo dell'id non viene copiato: il campo `id` "punta" al testo che JS ha passato a Rust
per questo tick. `&'a str` vuol dire proprio questo: "un testo preso in prestito, che vive
quanto lo snapshot". `'a` (si legge "a") è solo il nome di quella durata.

Per te le conseguenze pratiche sono due:

1. Copia lo schema degli altri tipi: `<'a>` dopo il nome del tipo, `&'a str` per i testi,
   `Pos<'a>` per le posizioni. I numeri (`u32`) e i `bool` non hanno bisogno di `'a`.
2. Questi valori valgono solo durante il tick. Se vuoi ricordare un testo nella memoria
   (`BotState`), salvalo come `String`, con `.to_string()` (vedi l'esempio 02).

---

## Passo 3: il campo in `World`

Sempre in `src/world.rs`, aggiungi la lista dei cantieri in fondo a `World`.

**Prima:**

```rust
pub struct World<'a> {
    /// `Game.time`.
    pub time: u32,
    pub cpu: Cpu,
    pub creeps: Vec<Creep<'a>>,
    pub spawns: Vec<Spawn<'a>>,
    pub sources: Vec<Source<'a>>,
    pub controllers: Vec<Controller<'a>>,
    pub towers: Vec<Tower<'a>>,
    pub hostiles: Vec<Hostile<'a>>,
}
```

**Dopo:**

```rust
pub struct World<'a> {
    /// `Game.time`.
    pub time: u32,
    pub cpu: Cpu,
    pub creeps: Vec<Creep<'a>>,
    pub spawns: Vec<Spawn<'a>>,
    pub sources: Vec<Source<'a>>,
    pub controllers: Vec<Controller<'a>>,
    pub towers: Vec<Tower<'a>>,
    pub hostiles: Vec<Hostile<'a>>,
    pub construction_sites: Vec<ConstructionSite<'a>>,
}
```

`Vec<ConstructionSite<'a>>` è una lista di cantieri. Il nome del campo (`construction_sites`)
è quello che userai nei system: `world.construction_sites`.

---

## Passo 4: la voce in `Section`

`Section` è l'elenco dei nomi delle sezioni (vedi [00 · Concetti](00-concetti.md)). Il nome
nuovo va aggiunto in tre posti, tutti in `src/world.rs` e tutti **in fondo**, per restare
nello stesso ordine di `SECTIONS` in JS.

### 4a. L'elenco dei nomi

**Prima:**

```rust
pub enum Section {
    Creeps,
    Spawns,
    Sources,
    Controllers,
    Towers,
    Hostiles,
}
```

**Dopo:**

```rust
pub enum Section {
    Creeps,
    Spawns,
    Sources,
    Controllers,
    Towers,
    Hostiles,
    ConstructionSites,
}
```

Da qui in poi puoi scrivere `Section::ConstructionSites`. L'ordine delle voci è l'ordine delle
sezioni nello snapshot.

### 4b. `ALL`, la lista di tutte le sezioni

**Prima:**

```rust
    pub const ALL: &[Section] = &[
        Section::Creeps,
        Section::Spawns,
        Section::Sources,
        Section::Controllers,
        Section::Towers,
        Section::Hostiles,
    ];
```

**Dopo:**

```rust
    pub const ALL: &[Section] = &[
        Section::Creeps,
        Section::Spawns,
        Section::Sources,
        Section::Controllers,
        Section::Towers,
        Section::Hostiles,
        Section::ConstructionSites,
    ];
```

`ALL` è la lista di tutte le sezioni, in ordine. La usano i test per costruire snapshot finti.
Se la dimentichi, il codice compila lo stesso, ma alcuni test falliscono (vedi
[Se non funziona](#se-non-funziona)).

### 4c. Il nome della sezione

**Prima:**

```rust
    pub const fn key(self) -> &'static str {
        match self {
            Section::Creeps => "creeps",
            Section::Spawns => "spawns",
            Section::Sources => "sources",
            Section::Controllers => "controllers",
            Section::Towers => "towers",
            Section::Hostiles => "hostiles",
        }
    }
```

**Dopo:**

```rust
    pub const fn key(self) -> &'static str {
        match self {
            Section::Creeps => "creeps",
            Section::Spawns => "spawns",
            Section::Sources => "sources",
            Section::Controllers => "controllers",
            Section::Towers => "towers",
            Section::Hostiles => "hostiles",
            Section::ConstructionSites => "construction_sites",
        }
    }
```

`key` collega ogni voce di `Section` al nome che JS scrive in `key` (passo 1). A ogni tick
Rust confronta i due nomi: se sono diversi, si ferma e te lo dice.

Il `match` deve avere un ramo per ogni voce di `Section`: se questo manca, il codice non compila.

---

## Passo 5: `impl_has_pos!`

Sempre in `src/world.rs`, verso la fine, trovi questa riga.

**Prima:**

```rust
impl_has_pos!(Creep, Spawn, Source, Controller, Tower, Hostile);
```

**Dopo:**

```rust
impl_has_pos!(
    Creep,
    Spawn,
    Source,
    Controller,
    Tower,
    Hostile,
    ConstructionSite
);
```

È la stessa riga con un nome in più. È scritta su più righe solo perché è diventata lunga:
`cargo fmt` (il comando che mette in ordine gli spazi del codice) la scrive così.

`impl_has_pos!` è una **macro** (le macro si riconoscono dal `!`, come `log!` e `format!`).
Per ogni tipo della lista dice a Rust: "questo tipo ha una posizione, nel campo `pos`".
Serve a `closest`, che cerca l'oggetto più vicino in una lista di cose con una posizione.

Funziona solo con tipi che hanno un campo che si chiama proprio `pos`.

---

## Passo 6: leggere un cantiere

Ora apri `src/protocol.rs` e cerca la riga `pub fn decode<'a>(`. Subito **sopra** (dopo la `}`
che chiude il `Decode` di `Hostile`), aggiungi:

```rust
impl<'a> Decode<'a> for ConstructionSite<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        ConstructionSite {
            id: r.str(),
            pos: r.pos(),
            progress: r.u32(),
            progress_total: r.u32(),
        }
    }
}
```

Riga per riga:

- `impl<'a> Decode<'a> for ConstructionSite<'a>`: "ecco come si legge un `ConstructionSite`
  dallo snapshot". `Decode` è un trait, come `System` nell'esempio 01: una capacità con delle
  funzioni da scrivere. Le varie `'a` sono le stesse del passo 2: copiale così come sono, come
  nei `Decode` degli altri tipi.
- `fn decode(r: &mut Reader<'_, 'a>) -> Self`: `r` è il **lettore**. Tiene il segno di dove è
  arrivato nella fila di numeri, e ogni lettura lo fa andare avanti. `-> Self` vuol dire
  "restituisce un valore del tipo stesso", cioè un `ConstructionSite`.
- `ConstructionSite { ... }` costruisce il cantiere, un campo alla volta:
  - `id: r.str()` legge 1 valore e lo cerca nella tabella dei testi;
  - `pos: r.pos()` legge 3 valori: x, y e il nome della stanza;
  - `progress: r.u32()` e `progress_total: r.u32()` leggono 1 numero ciascuno.

Rust esegue queste righe dall'alto in basso, quindi **l'ordine delle righe è l'ordine di
lettura**. Deve essere lo stesso dei `w(...)` del passo 1. Se scambi due righe con lo stesso
tipo (qui `progress` e `progress_total`) il codice funziona lo stesso, ma i due numeri finiscono
nel campo sbagliato.

Qui non serve aggiungere `ConstructionSite` agli `use` all'inizio del file: `world::*` prende già
tutto quello che c'è in `src/world.rs`.

---

## Passo 7: la riga in `decode()`

Subito sotto c'è la funzione `decode()`, che legge lo snapshot intero.

**Prima:**

```rust
pub fn decode<'a>(buf: &[u32], strings: &[&'a str]) -> World<'a> {
    let mut r = Reader::new(buf, strings);
    // Struct fields are evaluated top to bottom: this IS the section order.
    let world = World {
        time: r.u32(),
        cpu: Cpu {
            limit: r.u32(),
            tick_limit: r.u32(),
            bucket: r.u32(),
            used: f64::from(r.u32()) / 1000.0, // JS writes microseconds
        },
        creeps: r.section(Section::Creeps),
        spawns: r.section(Section::Spawns),
        sources: r.section(Section::Sources),
        controllers: r.section(Section::Controllers),
        towers: r.section(Section::Towers),
        hostiles: r.section(Section::Hostiles),
    };
    r.finish();
    world
}
```

**Dopo:**

```rust
pub fn decode<'a>(buf: &[u32], strings: &[&'a str]) -> World<'a> {
    let mut r = Reader::new(buf, strings);
    // Struct fields are evaluated top to bottom: this IS the section order.
    let world = World {
        time: r.u32(),
        cpu: Cpu {
            limit: r.u32(),
            tick_limit: r.u32(),
            bucket: r.u32(),
            used: f64::from(r.u32()) / 1000.0, // JS writes microseconds
        },
        creeps: r.section(Section::Creeps),
        spawns: r.section(Section::Spawns),
        sources: r.section(Section::Sources),
        controllers: r.section(Section::Controllers),
        towers: r.section(Section::Towers),
        hostiles: r.section(Section::Hostiles),
        construction_sites: r.section(Section::ConstructionSites),
    };
    r.finish();
    world
}
```

- `r.section(Section::ConstructionSites)` legge l'intestazione della sezione (nome, valori per
  record, numero di record), controlla che sia quella giusta, e poi legge tutti i record con il
  `decode` del passo 6. Il risultato è la lista che finisce in `world.construction_sites`.
- Anche qui l'ordine delle righe è l'ordine di lettura: la nuova riga va in fondo, come in JS.
- `r.finish()` controlla che JS non abbia mandato altro dopo l'ultima sezione.

---

## Passo 8: il test

In fondo a `src/protocol.rs` c'è il test `decodes_every_section`. Costruisce uno snapshot
finto con tutte le sezioni e controlla che Rust lo legga. Senza la sezione nuova fallisce,
perché lo snapshot finto non ce l'ha.

**Prima:**

```rust
            .section("hostiles", 5, &[&[enemy, 40, 40, room, 900]]);
```

**Dopo:**

```rust
            .section("hostiles", 5, &[&[enemy, 40, 40, room, 900]])
            .section("construction_sites", 6, &[]);
```

- `.section(nome, valori per record, record)` aggiunge una sezione allo snapshot finto.
- `&[]` è una lista vuota: zero cantieri. Basta per dire al test che la sezione esiste.
- Il `;` si sposta in fondo all'ultima riga: chiude tutta la catena di `.section(...)`.

---

## Passo 9: compila e prova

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
    let opts = Opts::new().set("range", 3);
    ctx.out.push(creep::move_to(me, site, Some(opts)));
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

## Se non funziona

### Errori di `cargo test` o di compilazione

Di solito vuol dire che hai saltato un passo. Il compilatore può dare più errori insieme:
guarda il primo. Il messaggio dice quale passo manca:

| Il messaggio contiene | Hai dimenticato |
|---|---|
| ``cannot find type `ConstructionSite` in this scope`` | il passo 2 (il tipo) |
| `` has no field named `construction_sites` `` oppure ``no field `construction_sites` on type`` | il passo 3 (il campo in `World`) |
| ``no variant, associated function, or constant named `ConstructionSites` found for enum`` | il passo 4a (la voce in `Section`) |
| ``non-exhaustive patterns: `world::Section::ConstructionSites` not covered`` | il passo 4c (il ramo in `key`) |
| ``the trait bound `world::ConstructionSite<'_>: world::HasPos<'_>` is not satisfied`` | il passo 5 (`impl_has_pos!`). Compare solo se usi `closest` sui cantieri |
| ``the trait bound `ConstructionSite<'_>: Decode<'_>` is not satisfied`` | il passo 6 (il `Decode`) |
| ``missing field `construction_sites` in initializer of`` | il passo 7 (la riga in `decode()`) |
| il test `decodes_every_section` fallisce con `JS sent 6 sections, but Rust expects section "construction_sites" next` | il passo 8 (il test) |
| falliscono i test `full_tick_through_buffers` e `rejects_extra_section` | il passo 4b (`ALL`) |

`world::` davanti a un nome indica solo il file dove si trova (`src/world.rs`).

### Errori nel gioco: Rust e JS non sono d'accordo

Rust controlla lo snapshot a ogni tick. Se non torna, si ferma con un panic. In console vedi
il file e la riga di Rust dove si è accorto del problema, e poi una frase che dice cosa non va e
cosa correggere. Per esempio, se aggiungi la sezione in JS ma non in Rust:

```text
Rust panic at src\protocol.rs:273:7:
snapshot error: JS sends section "construction_sites" that Rust does not decode: add it to `World`, `Section` and decode(), or remove it from SECTIONS in js_src/protocol.js
```

(I numeri dopo il nome del file sono la riga e la colonna: nel tuo file possono essere diversi.)

Le frasi possibili:

| Cosa è successo | La frase in console |
|---|---|
| la sezione c'è in JS ma non in Rust | `JS sends section "construction_sites" that Rust does not decode: ...` |
| la sezione c'è in Rust ma non in JS | `JS sent 6 sections, but Rust expects section "construction_sites" next: add it to SECTIONS in js_src/protocol.js` |
| l'ordine delle sezioni è diverso | `JS sends section "construction_sites" where Rust expects "hostiles". ...` |
| JS scrive più valori di quelli che Rust legge | `(section "construction_sites", record 0): JS writes 7 values per record but Rust reads 6. ...` |
| Rust legge più valori di quelli che JS scrive | `(section "construction_sites", record 0): Rust reads more than the 5 values that JS writes per record. ...` |

Dopo un panic il bot viene riavviato al tick successivo (vedi [Errors and diagnostics](../../reference.md#errors-and-diagnostics), in inglese).
Correggi, ricompila e ricarica.

### Errori nel gioco: JS non riesce a scrivere lo snapshot

Questi errori vengono dalla parte JS (passo 1): per esempio un nome di campo sbagliato, o `len`
che non corrisponde ai `w(...)`. Non fermano il bot: quel tick viene saltato, e la console
dice dove guardare. Per esempio, con `cs.progressTotall` (una `l` di troppo):

```text
ERROR: snapshot not built, tick skipped. Check SECTIONS in js_src/protocol.js. section "construction_sites", record 0 [construction site ...], value 5: w() expects an integer from 0 to 4294967295, got undefined (write booleans as 1 or 0)
```

- `record 0` è il primo cantiere della lista; tra parentesi quadre c'è il cantiere stesso;
- `value 5` è il sesto valore del record (si conta da 0): qui `progressTotal`;
- `got undefined` vuol dire che il campo non esiste: controlla come l'hai scritto.

Se invece `len` non corrisponde al numero di `w(...)`, la frase è
`write() wrote 5 values but len is 6. len must count the w() calls of one record`.

---

## Quanto costa

Ogni sezione costa un po' di CPU a ogni tick, in JS, per raccogliere gli oggetti e scrivere i
numeri. Per pochi oggetti è pochissimo, ma una sezione con migliaia di oggetti (per esempio
tutte le strade di tutte le stanze) si sente.

Metti nello snapshot solo quello che Rust usa davvero. Se un oggetto ti serve solo ogni tanto,
e ne conosci l'id, puoi dargli un ordine senza nessuna sezione, con `ObjRef::id(id)` (vedi
[00 · Concetti](00-concetti.md)).

## Riepilogo

- Una sezione è una lista di oggetti dello stesso tipo, scritta da JS come numeri e letta da
  Rust nello stesso ordine.
- Per aggiungerne una: la voce in `SECTIONS` (JS); il tipo, il campo in `World` e la voce in
  `Section` (`src/world.rs`); il `Decode`, la riga in `decode()` e il test (`src/protocol.rs`).
- `len` conta i `w(...)` di un record: una posizione vale 3.
- I testi sono `&'a str` e valgono solo per il tick: per ricordarli, salvali come `String`.
- Rust controlla a ogni tick nomi, ordine e numero di valori, ma non il significato: l'ordine
  dei campi controllalo tu.
