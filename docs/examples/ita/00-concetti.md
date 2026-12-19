# 00 · Concetti di base

Leggi questo file prima degli esempi. Non c'è codice da copiare: spiega le idee e le parole
che gli esempi usano. Se negli esempi trovi una parola che non capisci, torna qui.

---

## 1. Screeps in poche righe

In Screeps non muovi le unità con il mouse: scrivi un **programma** che le comanda. Il
programma gira sul server del gioco, anche quando sei offline.

- Il mondo è diviso in **stanze** (room). Ogni stanza è una griglia di 50 × 50 caselle e ha
  un nome come `W1N1`.
- Una **posizione** è fatta di tre cose: `x` (da 0 a 49), `y` (da 0 a 49) e il nome della stanza.
- Il gioco va avanti a **tick**. A ogni tick il server esegue il tuo programma una volta,
  raccoglie gli ordini che hai dato e li applica tutti insieme. Poi passa al tick successivo.
  Un tick dura qualche secondo.
- A ogni tick il programma ha un limite di **CPU**: il tempo di calcolo che puoi usare. La CPU
  che non usi si accumula in una riserva, il **bucket**.

### Le parole del gioco

| Parola | Cosa è |
|---|---|
| **creep** | Un'unità che comandi. Vive 1500 tick, poi muore. |
| **parte del corpo** (body part) | Ogni creep è fatto di parti, e ogni parte gli dà una capacità. `WORK` raccoglie energia, costruisce e potenzia il controller. `CARRY` trasporta: 50 di energia per parte. `MOVE` serve a muoversi. `ATTACK` attacca da vicino. Ce ne sono altre: `RANGED_ATTACK`, `HEAL`, `TOUGH`, `CLAIM`. |
| **energia** | La risorsa principale. Si raccoglie dalle source e si spende per creare creep e costruire. |
| **source** | Una fonte di energia dentro una stanza. Quando un creep la svuota, si ricarica da sola ogni 300 tick. |
| **spawn** | L'edificio che crea i creep. Usa l'energia della stanza: quella dello spawn stesso (al massimo 300) più quella delle **extension**, se ne hai costruite. |
| **ricarica dello spawn** | Se nella stanza ci sono meno di 300 di energia in totale, lo spawn guadagna da solo 1 energia per tick. |
| **controller** | Il "cuore" della stanza: se lo possiedi, la stanza è tua. Ogni energia che gli porti lo potenzia (**upgrade**) e lo fa salire di livello (**RCL**, da 1 a 8). Ogni livello sblocca edifici nuovi. Se non lo potenzi per troppo tempo, perde livelli. |
| **tower** (torre) | Un edificio che attacca, cura e ripara in tutta la stanza. Ogni azione costa 10 di energia. |
| **hostile** (nemico) | Un creep di un altro giocatore, o un **Invader**, cioè un nemico controllato dal gioco. |
| **construction site** (cantiere) | Un edificio che hai deciso di costruire ma che non è ancora finito. Lo completano i creep con parti `WORK`. |
| **console** | Il pannello in basso nel client di gioco. Lì compaiono i messaggi del tuo programma. |

Il costo in energia delle parti del corpo:

| Parte | Costo |
|---|---|
| `MOVE`, `CARRY` | 50 |
| `WORK` | 100 |
| `ATTACK` | 80 |
| `RANGED_ATTACK` | 150 |
| `HEAL` | 250 |
| `TOUGH` | 10 |
| `CLAIM` | 600 |

Un creep `[WORK, CARRY, MOVE]` costa quindi 100 + 50 + 50 = 200. Per costruirlo lo spawn
impiega 3 tick per ogni parte: 9 tick.

---

## 2. JS e Rust: chi fa cosa

Screeps esegue solo **JavaScript** (JS). Il bot di questo starter è scritto in **Rust**, che
viene compilato in **WebAssembly** (WASM): un formato che JavaScript sa caricare ed eseguire.

I compiti sono divisi così:

- **JS legge il gioco ed esegue gli ordini.** Non decide niente. Non dovrai quasi mai toccarlo.
- **Rust decide.** Qui scrivi il tuo bot.

A ogni tick succedono quattro cose, sempre in questo ordine:

```text
1. JS fa una "fotografia" del gioco: i tuoi creep, i tuoi spawn, le source...
   e la passa a Rust. Questa fotografia si chiama SNAPSHOT.

2. Rust trasforma lo snapshot in una struttura comoda da leggere: World.

3. Rust esegue i tuoi SYSTEM. Ogni system guarda World e decide degli ordini.
   Un ordine si chiama INTENT.

4. JS riceve la lista degli intent e li esegue uno per uno sul gioco vero.
```

Perché non far chiamare il gioco direttamente a Rust? Perché ogni passaggio tra Rust e JS
costa CPU. Così i passaggi sono pochi: uno per portare lo snapshot a Rust, uno per riportare
gli intent a JS.

---

## 3. Le parole dello starter

### World: lo snapshot

`World` contiene i dati di questo tick. È diviso in liste:

| Lista | Cosa contiene | Dati di ogni elemento |
|---|---|---|
| `world.time` | il numero del tick (non è una lista) | |
| `world.cpu` | la CPU di questo tick (non è una lista) | `bucket` (CPU risparmiata), `limit` (CPU per tick del tuo account), `tick_limit` (il massimo per questo tick), `used` (millisecondi già usati da JS prima di Rust) |
| `world.creeps` | i tuoi creep, anche quelli che stanno ancora nascendo | `name`, `pos`, `energy_used` (energia che porta), `energy_free` (spazio libero), `spawning` (sta nascendo?) |
| `world.spawns` | i tuoi spawn | `name`, `pos`, `energy_available` (energia della stanza adesso), `energy_capacity` (energia massima della stanza), `spawning` (sta creando un creep?) |
| `world.sources` | le source delle stanze che vedi | `id`, `pos` |
| `world.controllers` | i controller delle tue stanze | `id`, `pos` |
| `world.towers` | le tue torri | `id`, `pos`, `energy` |
| `world.hostiles` | i creep nemici nelle stanze che vedi | `id`, `pos`, `hits` (punti vita) |

Ogni `pos` ha `x`, `y` e `room` (il nome della stanza).

Lo snapshot è una fotografia: si può solo leggere, e vale solo per questo tick. Al tick dopo
JS ne fa una nuova.

Contiene solo i dati che JS ci mette. Tutto il resto del gioco (cantieri, container, risorse a
terra...) è già pronto, ma spento: accendi quello che ti serve, e l'esempio 05 spiega come.

### Le posizioni nelle liste e `Section`

Ogni lista ha i suoi elementi in fila, numerati da 0. Supponi di avere tre creep:

```text
world.creeps[0]  ->  il creep "Alice"
world.creeps[1]  ->  il creep "Bob"
world.creeps[2]  ->  il creep "Carla"
```

Il numero tra parentesi quadre è la **posizione** (o **indice**) nella lista. Il primo
elemento è sempre lo 0.

`Section` è il nome di ogni lista: `Section::Creeps`, `Section::Spawns`,
`Section::Sources`, `Section::Controllers`, `Section::Towers`, `Section::Hostiles`.

`Section::Creeps.at(1)` vuol dire "l'elemento in posizione 1 della lista dei creep",
cioè Bob. Si usa per dire a JS **a chi** dare un ordine.

**Attenzione:** le posizioni valgono solo per il tick in cui le usi. Al tick dopo l'ordine
può cambiare: se Alice muore, Bob diventa il numero 0. Per questo le posizioni non vanno
mai salvate per usarle nei tick successivi. Per ricordare un oggetto si usa il suo nome
(per creep e spawn) o il suo `id`.

`Section` non è `Game` di JavaScript. `Game.creeps.Bob` cerca Bob per nome. In più, in
`Game` non esistono `sources`, `towers` o `hostiles`: sono liste che JS prepara per lo snapshot.

### Intent: gli ordini

Un intent è un ordine per il gioco: "su questo oggetto chiama questa funzione con questi
argomenti". Per esempio:

```rust
creep::harvest(Section::Creeps.at(1), Section::Sources.at(0))
```

vuol dire "Bob, raccogli energia dalla source numero 0". In JavaScript sarebbe
`bob.harvest(source0)`.

- Gli intent si costruiscono con le funzioni di `api`. Hanno lo stesso nome delle funzioni
  del gioco, scritto con il trattino basso: `harvest`, `moveTo` → `move_to`,
  `upgradeController` → `upgrade_controller`.
- Si mettono in coda con `ctx.out.push(...)`.
- Non succede niente subito: JS li esegue tutti alla fine del tick, nell'ordine in cui li hai messi in coda.
- Il risultato (riuscito, oppure un errore come "troppo lontano") non torna a Rust. Quando
  è un errore, JS lo scrive nella console.

### Come indicare un oggetto

Il primo argomento di ogni funzione di `api` è l'oggetto che riceve l'ordine. Ci sono vari
modi per indicarlo, e tutti indicano "quell'oggetto lì":

| Scrivi | Vuol dire | Quando usarlo |
|---|---|---|
| `Section::Creeps.at(i)` | l'elemento `i` della lista dei creep di questo tick | quando stai scorrendo una lista di `world`: è il caso normale |
| `ObjRef::creep("Bob")` | il creep che si chiama Bob (`Game.creeps.Bob`) | quando conosci il nome ma non la posizione |
| `ObjRef::spawn("Spawn1")` | lo spawn che si chiama Spawn1 | come sopra |
| `ObjRef::id("5bbc...")` | l'oggetto con quell'`id` | per oggetti che non sono nello snapshot |
| `ObjRef::room("W1N1")` | la stanza W1N1 | per gli ordini che riguardano una stanza |

### System: un pezzo del tuo bot

Un **system** è un pezzo del bot che gira a ogni tick e si occupa di una cosa sola. Per
esempio "fai lavorare i worker", "crea i creep che mancano", "fai sparare le torri".

- Ogni system sta in un suo file dentro `src/bot/`.
- Per farlo girare va aggiunto alla lista `ALL` in `src/bot/mod.rs`.
- I system girano nell'ordine di `ALL`, uno dopo l'altro.
- Se vuoi, `systems`, sempre in `src/bot/mod.rs`, sceglie a ogni tick quali system di `ALL` far
  girare: per esempio la difesa solo quando ci sono nemici (esempio 04).

Dentro un system hai `ctx`, il contesto del tick, con tre cose:

| | Cosa è | A cosa serve |
|---|---|---|
| `ctx.world` | lo snapshot | **leggere** com'è il gioco adesso |
| `ctx.state` | la memoria del bot | **ricordare** cose da un tick all'altro |
| `ctx.out` | la coda degli intent | **agire**: dare ordini |

Ci sono anche `ctx.segments` e `ctx.memory`, la memoria del gioco: li mostra l'esempio 06.

### BotState: la memoria

Lo snapshot si perde alla fine di ogni tick. Quello che il bot deve ricordare (per esempio
"Bob è un defender") va in `BotState`, nel file `src/bot/state.rs`.

- Nello starter `BotState` è vuoto: i campi li aggiungi tu (lo fa l'esempio 02).
- Le chiavi sono nomi o `id`, mai posizioni nelle liste.
- Ogni 10 tick lo starter salva `BotState` in un **memory segment**, un'area di memoria
  del gioco da 100 KB al massimo. Dopo un riavvio lo ricarica da lì.
- Non è la `Memory` di JavaScript che usano molti bot: è una memoria tutta di Rust.
  Anche `Memory` c'è, se la vuoi: la mostra l'esempio 06.

### Le tre cose, insieme

Questo pezzo di codice mostra le tre cose nello stesso ciclo. Ogni esempio è costruito così.

```rust
for (i, c) in ctx.world.creeps.iter().enumerate() {
    // read: c is the creep in position i. c.name, c.pos, c.energy_used...

    // act: give an order to "the creep in position i"
    ctx.out.push(creep::say(Section::Creeps.at(i), "ciao", None));

    // remember: memory is found by name (after example 02, where `creeps` is added)
    // let memory = ctx.state.creeps.get(c.name);
}
```

---

## 4. Quali file si toccano

| File | Cosa ci scrivi | Quando |
|---|---|---|
| `src/bot/*.rs` | i tuoi system | sempre |
| `src/bot/mod.rs` | la lista `ALL` dei system, `systems` che sceglie quali girano, e in fondo le impostazioni della memoria del gioco | quando aggiungi o togli un system; `systems` nell'esempio 04, le impostazioni nell'esempio 06 |
| `src/bot/state.rs` | la memoria del bot | quando il bot deve ricordare qualcosa |
| `js_src/protocol.js`, `src/world/objects.rs` | i dati nello snapshot | solo per accendere dati spenti (esempio 05) |

Tutti gli altri file sono gli strumenti dello starter, quasi tutti in `src/engine_not_touch/`
("motore, non toccare"): non serve modificarli.

---

## 5. Compilare, provare, caricare

I comandi si scrivono nel terminale, dentro la cartella del progetto. La prima
configurazione è nel [README](../../../README.md#getting-started) (in inglese), alla sezione "Getting started".

| Comando | Cosa fa |
|---|---|
| `cargo test` | Compila il codice ed esegue i **test** sul tuo computer, senza il gioco. È veloce: usalo spesso. Se c'è un errore nel codice, te lo dice qui. |
| `npm run deploy -- --server mmo --dryrun` | Prepara il bot per il gioco senza caricarlo. Serve a controllare che tutto compili. |
| `npm run deploy -- --server mmo` | Prepara il bot e lo carica sul server. Al posto di `mmo` scrivi il server che hai configurato in `.screeps.yaml`. |

Un **test** è un pezzo di codice che prova un system su un mondo finto, costruito a mano, e
controlla che dia gli ordini giusti. Gli esempi ne contengono uno per ogni system.

Dopo il caricamento, nella console del gioco compare:

```text
startup deferred: bucket 900 of 1500 needed
```

per qualche tick: lo starter aspetta di avere abbastanza CPU di riserva. Poi compare:

```text
WASM loaded, CPU used: ...
```

Da quel momento il bot gira a ogni tick.

---

## 6. Leggere la console

| Messaggio | Cosa vuol dire |
|---|---|
| una riga qualsiasi scritta da te | l'hai stampata con `log!` nel tuo codice Rust |
| `[intents] N problem(s) in M intent(s):` seguito da righe | alcuni ordini non sono riusciti; ogni riga dice quale e perché |
| `ERROR: Rust panic at src\...:12:5:` | il codice Rust si è bloccato a quella riga (file:riga:colonna). Sotto c'è il motivo. Il bot riparte al tick successivo. |
| `ERROR: snapshot not built, tick skipped...` | errore nel codice JS che prepara lo snapshot (solo se l'hai modificato, esempio 05) |

### Gli errori degli ordini

Quando un ordine non riesce, il gioco restituisce un codice d'errore. JS lo scrive con il suo nome:

| Codice | Cosa vuol dire | È grave? |
|---|---|---|
| `ERR_NOT_IN_RANGE` | il bersaglio è troppo lontano per questa azione | controlla la distanza prima di dare l'ordine |
| `ERR_TIRED` | il creep è stanco (fatica) e non può muoversi in questo tick | no, è normale: si muove al tick dopo |
| `ERR_NOT_ENOUGH_ENERGY / RESOURCES / EXTENSIONS` | manca energia: lo spawn non ne ha abbastanza, o la source è vuota | di solito no: basta aspettare |
| `ERR_BUSY` | il creep sta ancora nascendo, o lo spawn sta già creando un creep | controlla `spawning` prima di dare l'ordine |
| `ERR_FULL` | il bersaglio è pieno | no |
| `ERR_INVALID_TARGET` | il bersaglio non va bene per questa azione | sì: controlla che ordine hai dato a chi |
| `ERR_NO_BODYPART` | al creep manca la parte del corpo necessaria (per esempio `WORK` per raccogliere) | sì: controlla il corpo |
| `ERR_NAME_EXISTS` | c'è già un creep con quel nome | sì: i nomi devono essere unici |
| `ERR_NO_PATH` | non c'è una strada per arrivare al bersaglio | dipende |
| `ERR_NOT_OWNER` | l'oggetto non è tuo | sì |

Se i messaggi sugli ordini falliti diventano troppi, puoi spegnerli: in `js_src/bridge.js`
cambia `LOG_FAILED_INTENTS = true` in `false`. Gli errori del codice si vedono comunque.

Tutti i tipi di errore sono spiegati in
[Errori e diagnostica](../../riferimento.md#errori-e-diagnostica).

---

## 7. E il Rust?

Non serve conoscere Rust a fondo. Ogni esempio spiega la sintassi la prima volta che compare.

Se vuoi una base più solida, il libro ufficiale è
[The Rust Programming Language](https://doc.rust-lang.org/book/) (in inglese). Per questi
esempi bastano i capitoli 3 (variabili, funzioni, `if`, cicli), 5 (struct), 6 (enum e `match`),
8 (`Vec` e `HashMap`), 10 (trait e le `'a` dell'esempio 05) e 13 (closure e iteratori, come
`.iter().enumerate()`).

Adesso puoi iniziare dall'[esempio 01](01-primo-bot.md).
