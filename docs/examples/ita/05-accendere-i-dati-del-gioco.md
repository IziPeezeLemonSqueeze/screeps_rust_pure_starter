# 05 · Accendere i dati del gioco: i cantieri

## Cosa ottieni

Rust vede del gioco solo quello che JS mette nello snapshot. Lo starter contiene già ogni tipo di
oggetto del gioco con tutti i suoi campi, ma quasi tutto è **spento**, perché ogni dato costa un
po' di CPU a ogni tick.

In questo esempio accendiamo i **cantieri** (construction site: il posto dove sta nascendo una
struttura), con il lavoro fatto e il lavoro totale, e li stampiamo in console. Alla fine Rust ha
la lista `world.construction_sites`. Con gli stessi passi si accende qualunque altro dato del
gioco: cambiano solo i nomi.

## Prima di iniziare

- Hai finito l'[esempio 04](04-difesa.md) e funziona.
- Nel gioco piazza un cantiere, per esempio una strada: senza cantieri non c'è niente da vedere.

## Il piano

Ogni campo è scritto in due file: in `js_src/protocol.js`, dove JS lo scrive nello snapshot, e in
`src/world/objects.rs`, dove Rust lo legge. Quando è spento è un commento. Accenderlo vuol dire
togliere `// ` all'inizio della riga, senza spostarla: JS scrive e Rust legge nello stesso ordine.

| Passo | File | Cosa fai |
|---|---|---|
| 1 | `js_src/protocol.js` | accendi la sezione `construction_sites` |
| 2 | `js_src/protocol.js` | accendi i campi `progress` e `progress_total` |
| 3 | `src/world/objects.rs` | accendi gli stessi due campi nel tipo `ConstructionSite` |
| 4 | `src/world/objects.rs` | accendi gli stessi due campi nel suo `Decode`, subito sotto il tipo |
| 5 | `src/bot/workers.rs` | stampa i cantieri in console |
| 6 | | prova e carica |

Nei passi 1–4 trovi il pezzo com'è **prima** e come deve diventare **dopo**: cerca il "prima" nel
file e sostituiscilo con il "dopo".

---

## Passo 1: accendi la sezione

Apri `js_src/protocol.js`. Verso la fine del file, nella lista `SECTIONS`, cerca la voce con
`key: "construction_sites"`.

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

`enabled: true` accende la sezione. A ogni tick JS chiama `collect`, che dà tutti i tuoi cantieri,
e poi `write` per scrivere ognuno nello snapshot. In Rust diventa la lista
`world.construction_sites`, per ora con i soli campi accesi fin dall'inizio: `id` e `pos`.

## Passo 2: accendi i campi in JS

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

`writeConstructionSite` scrive un cantiere, un `w(...)` per ogni valore. Ora scrive anche
`progress`, il lavoro fatto, e `progressTotal`, il lavoro che serve in tutto: sono i nomi della
documentazione ufficiale. Il commento in fondo alla riga, `// progress`, è il nome del campo in
Rust: ti serve nel passo dopo.

## Passo 3: accendi i campi nel tipo

Apri `src/world/objects.rs` e cerca `pub struct ConstructionSite`.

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

Togli il commento anche alla descrizione sopra ogni campo (`/// Work done.`): diventa la
documentazione che il tuo editor mostra quando ci passi sopra con il mouse. In Rust i nomi usano il
trattino basso, quindi `progressTotal` diventa `progress_total`.

## Passo 4: accendi i campi nel `Decode`

Nello stesso file, subito sotto il tipo, c'è `impl<'a> Decode<'a> for ConstructionSite<'a>`.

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

`decode` legge un cantiere dallo snapshot, un valore alla volta, dall'alto in basso: l'ordine delle
righe è lo stesso dei `w(...)` del passo 2. Per questo togli il commento alle righe dove sono,
senza spostarle.

## Passo 5: stampa i cantieri

In `src/bot/workers.rs`, subito dopo `let world = ctx.world;`, aggiungi:

```rust
if world.time.is_multiple_of(10) {
    for site in &world.construction_sites {
        log!("{}: {}/{}", site.id, site.progress, site.progress_total);
    }
}
```

## Passo 6: prova e carica

```powershell
cargo test
```

Alla fine deve esserci `test result: ok.` con `0 failed`. Se invece compare un errore, cercalo in
[Se non funziona](#se-non-funziona). Poi carica il bot:

```powershell
npm run deploy -- --server mmo
```

(o il tuo server). Ogni 10 tick la console mostra una riga per cantiere, come questa:

```text
5f3a...: 0/300
```

Prima c'è l'id del cantiere, poi il lavoro fatto e il lavoro che serve in tutto. Il lavoro fatto
resta 0, perché nessun creep costruisce; per una strada su terreno normale, il lavoro totale è 300.
Piazza un altro cantiere: dopo qualche tick compare una riga in più.

Quando hai visto che funziona, togli la stampa.

---

## Se non funziona

### Errori di `cargo test`

Di solito vuol dire che hai tolto il commento a un campo in un posto ma non in un altro. Il
compilatore può dare più errori insieme: guarda il primo.

| Il messaggio contiene | Cosa manca |
|---|---|
| ``struct `objects::ConstructionSite<'_>` has no field named `progress` `` | il passo 3: il campo nel tipo |
| ``missing fields `progress` and `progress_total` in initializer of `objects::ConstructionSite<'_>` `` | il passo 4: il campo nel `Decode`, sotto il tipo |
| ``no field `progress` on type `&objects::ConstructionSite<'_>` `` | la stampa del passo 5 usa un campo ancora spento: accendilo (passi 2–4) |

`objects::` davanti a un nome indica solo il file dove si trova (`src/world/objects.rs`).

### Errori nel gioco: Rust e JS non sono d'accordo

Se JS e Rust non hanno lo stesso numero di campi, Rust si ferma con un panic. Per esempio, se
accendi i campi in JS (passo 2) ma non in Rust:

```text
Rust panic at src\world\mod.rs:246:35:
snapshot error (section "construction_sites", record 0): JS writes 6 values per record but Rust reads 4. `write` in js_src/protocol.js and `Decode` in src/world/objects.rs must read the same fields
```

| Cosa è successo | La frase in console |
|---|---|
| un campo è acceso in JS ma non in Rust | `JS writes 6 values per record but Rust reads 4` |
| un campo è acceso in Rust ma non in JS | `Rust reads more than the 4 values that JS writes per record` |

L'errore compare solo quando c'è almeno un cantiere: con zero cantieri non c'è niente da
confrontare. Il bot riparte da solo al tick dopo. Correggi, ricompila e ricarica.

### Nessuna riga in console

- La sezione è ancora spenta: controlla `enabled: true` (passo 1).
- Nel gioco non hai cantieri.
- Non sono ancora passati 10 tick.

---

## Riepilogo

Ora Rust vede i tuoi cantieri, con il lavoro fatto e il lavoro totale.

- Una sezione si accende con `enabled: true` in `js_src/protocol.js`, e diventa una lista di
  `World`.
- Un campo si accende togliendo `// ` in tre righe: in `js_src/protocol.js` (JS lo scrive), e in
  `src/world/objects.rs` nel tipo e nel suo `Decode` (Rust lo legge). Non spostare le righe.
- Accendi solo quello che usi: ogni sezione e ogni campo costano CPU a ogni tick.
- `Section::ConstructionSites.at(k)` indica un cantiere negli ordini, per esempio `creep::build`.
  Per far costruire i worker, il posto giusto è un nuovo compito, `Task::Build`, nella macchina a
  stati dell'esempio 03.

Tutte le sezioni, i tipi di campo, le liste come store e body, e cosa fare se il gioco aggiunge
qualcosa: [Accendere i dati del gioco](../../riferimento.md#accendere-i-dati-del-gioco), nel
riferimento.

Nel prossimo esempio il bot tiene i suoi dati nella memoria del gioco:
[06 · Memoria: un segment e `Memory`](06-memoria.md).
