# 00 · Basic concepts

Read this file before the examples. There is no code to copy here: it explains the ideas and
the words that the examples use. If an example uses a word you don't know, come back here.

---

## 1. Screeps in a few lines

In Screeps you don't move units with the mouse: you write a **program** that commands them.
The program runs on the game server, even while you are offline.

- The world is split into **rooms**. Each room is a grid of 50 × 50 tiles and has a name
  like `W1N1`.
- A **position** has three parts: `x` (0 to 49), `y` (0 to 49) and the room name.
- The game moves forward in **ticks**. Every tick the server runs your program once,
  collects the orders you gave and applies them all together. Then it moves on to the next
  tick. A tick lasts a few seconds.
- Every tick your program has a **CPU** limit: the computing time you can use. The CPU you
  don't use is saved in a reserve, the **bucket**.

### Game words

| Word | What it is |
|---|---|
| **creep** | A unit you command. It lives 1500 ticks, then dies. |
| **body part** | Every creep is made of parts, and each part gives it an ability. `WORK` harvests energy, builds and upgrades the controller. `CARRY` carries things: 50 energy per part. `MOVE` lets it move. `ATTACK` attacks at close range. There are more: `RANGED_ATTACK`, `HEAL`, `TOUGH`, `CLAIM`. |
| **energy** | The main resource. It is harvested from sources and spent to create creeps and to build. |
| **source** | A source of energy inside a room. When a creep empties it, it refills by itself every 300 ticks. |
| **spawn** | The building that creates creeps. It uses the room's energy: the spawn's own (300 at most) plus the energy in the **extensions**, if you built any. |
| **spawn refill** | If the room has less than 300 energy in total, the spawn gains 1 energy per tick by itself. |
| **controller** | The "heart" of the room: if you own it, the room is yours. Every energy you bring to it **upgrades** it and raises its level (**RCL**, 1 to 8). Each level unlocks new buildings. If you don't upgrade it for too long, it loses levels. |
| **tower** | A building that attacks, heals and repairs anywhere in the room. Each action costs 10 energy. |
| **hostile** | A creep of another player, or an **Invader**, an enemy controlled by the game. |
| **construction site** | A building you decided to build that is not finished yet. Creeps with `WORK` parts complete it. |
| **console** | The panel at the bottom of the game client. Your program's messages appear there. |

The energy cost of body parts:

| Part | Cost |
|---|---|
| `MOVE`, `CARRY` | 50 |
| `WORK` | 100 |
| `ATTACK` | 80 |
| `RANGED_ATTACK` | 150 |
| `HEAL` | 250 |
| `TOUGH` | 10 |
| `CLAIM` | 600 |

So a `[WORK, CARRY, MOVE]` creep costs 100 + 50 + 50 = 200. The spawn takes 3 ticks per part to
build it: 9 ticks.

---

## 2. JS and Rust: who does what

Screeps only runs **JavaScript** (JS). The bot of this starter is written in **Rust**, which
is compiled to **WebAssembly** (WASM): a format that JavaScript can load and run.

The jobs are split like this:

- **JS reads the game and carries out the orders.** It decides nothing. You will almost never
  need to touch it.
- **Rust decides.** This is where you write your bot.

Every tick four things happen, always in this order:

```text
1. JS takes a "photo" of the game: your creeps, your spawns, the sources...
   and hands it to Rust. This photo is called the SNAPSHOT.

2. Rust turns the snapshot into a structure that is easy to read: World.

3. Rust runs your SYSTEMS. Each system looks at World and decides some orders.
   An order is called an INTENT.

4. JS receives the list of intents and runs them one by one on the real game.
```

Why doesn't Rust call the game directly? Because every crossing between Rust and JS costs CPU.
This way there are few crossings: one to bring the snapshot to Rust, one to bring the intents
back to JS.

---

## 3. The starter's words

### World: the snapshot

`World` holds the data of this tick. It is split into lists:

| List | What it holds | Data of each item |
|---|---|---|
| `world.time` | the tick number (not a list) | |
| `world.cpu` | the CPU of this tick (not a list) | `bucket` (saved CPU), `limit` (CPU per tick of your account), `tick_limit` (the most this tick can use), `used` (milliseconds already used by JS before Rust) |
| `world.creeps` | your creeps, including the ones still being born | `name`, `pos`, `energy_used` (energy it carries), `energy_free` (free space), `spawning` (still being born?) |
| `world.spawns` | your spawns | `name`, `pos`, `energy_available` (room energy right now), `energy_capacity` (room's maximum energy), `spawning` (creating a creep?) |
| `world.sources` | the sources in the rooms you can see | `id`, `pos` |
| `world.controllers` | the controllers of your rooms | `id`, `pos` |
| `world.towers` | your towers | `id`, `pos`, `energy` |
| `world.hostiles` | the enemy creeps in the rooms you can see | `id`, `pos`, `hits` (hit points) |

Every `pos` has `x`, `y` and `room` (the room name).

The snapshot is a photo: you can only read it, and it is only valid for this tick. On the next
tick JS takes a new one.

It only holds the data that JS puts in it. Everything else of the game (construction sites,
containers, resources on the ground...) is already prepared, but off: you turn on what you need,
and example 05 shows how.

### Positions in the lists and `Section`

Each list keeps its items in a row, numbered from 0. Say you have three creeps:

```text
world.creeps[0]  ->  the creep "Alice"
world.creeps[1]  ->  the creep "Bob"
world.creeps[2]  ->  the creep "Carla"
```

The number in square brackets is the **position** (or **index**) in the list. The first item
is always number 0.

`Section` is the name of each list: `Section::Creeps`, `Section::Spawns`,
`Section::Sources`, `Section::Controllers`, `Section::Towers`, `Section::Hostiles`.

`Section::Creeps.at(1)` means "the item in position 1 of the creep list", that is Bob. You use
it to tell JS **who** gets an order.

**Careful:** positions are only valid in the tick where you use them. On the next tick the order
can change: if Alice dies, Bob becomes number 0. That is why positions must never be saved for
later ticks. To remember an object you use its name (for creeps and spawns) or its `id`.

`Section` is not JavaScript's `Game`. `Game.creeps.Bob` looks Bob up by name. Also, `Game` has
no `sources`, `towers` or `hostiles`: those are lists that JS prepares for the snapshot.

### Intent: the orders

An intent is an order for the game: "on this object, call this function with these
arguments". For example:

```rust
creep::harvest(Section::Creeps.at(1), Section::Sources.at(0))
```

means "Bob, harvest energy from source number 0". In JavaScript it would be
`bob.harvest(source0)`.

- Intents are built with the functions in `api`. They have the same names as the game's
  functions, written with underscores: `harvest`, `moveTo` → `move_to`,
  `upgradeController` → `upgrade_controller`.
- You queue them with `ctx.out.push(...)`.
- Nothing happens right away: JS runs them all at the end of the tick, in the order you queued them.
- The result (success, or an error such as "too far") does not come back to Rust. When it is
  an error, JS writes it in the console.

### How to point at an object

The first argument of every `api` function is the object that receives the order. There are
several ways to point at it, and they all mean "that object there":

| You write | It means | When to use it |
|---|---|---|
| `Section::Creeps.at(i)` | item `i` of this tick's creep list | while you go through a list of `world`: the normal case |
| `ObjRef::creep("Bob")` | the creep called Bob (`Game.creeps.Bob`) | when you know the name but not the position |
| `ObjRef::spawn("Spawn1")` | the spawn called Spawn1 | same as above |
| `ObjRef::id("5bbc...")` | the object with that `id` | for objects that are not in the snapshot |
| `ObjRef::room("W1N1")` | the room W1N1 | for orders about a room |

### System: a piece of your bot

A **system** is a piece of the bot that runs every tick and takes care of one thing only. For
example "make the workers work", "create the missing creeps", "make the towers shoot".

- Each system lives in its own file inside `src/bot/`.
- To make it run, add it to the `ALL` list in `src/bot/mod.rs`.
- Systems run in the order of `ALL`, one after the other.
- If you want, `systems`, also in `src/bot/mod.rs`, picks every tick which systems of `ALL` run:
  for example defense only when there are enemies (example 04).

Inside a system you have `ctx`, the context of the tick, with three things:

| | What it is | What it is for |
|---|---|---|
| `ctx.world` | the snapshot | **reading** what the game looks like now |
| `ctx.state` | the bot's memory | **remembering** things from one tick to the next |
| `ctx.out` | the intent queue | **acting**: giving orders |

There are also `ctx.segments` and `ctx.memory`, the game's memory: example 06 shows them.

### BotState: the memory

The snapshot is lost at the end of every tick. What the bot must remember (for example
"Bob is a defender") goes in `BotState`, in the file `src/bot/state.rs`.

- In the starter `BotState` is empty: you add the fields (example 02 does).
- The keys are names or `id`s, never positions in the lists.
- Every 10 ticks the starter saves `BotState` in a **memory segment**, a game memory area of
  100 KB at most. After a restart it loads it back from there.
- It is not the JavaScript `Memory` that many bots use: it is a memory that belongs to Rust only.
  `Memory` is there too, if you want it: example 06 shows it.

### The three things, together

This piece of code shows the three things in the same loop. Every example is built on it.

```rust
for (i, c) in ctx.world.creeps.iter().enumerate() {
    // read: c is the creep in position i. c.name, c.pos, c.energy_used...

    // act: give an order to "the creep in position i"
    ctx.out.push(creep::say(Section::Creeps.at(i), "hello", None));

    // remember: memory is found by name (after example 02, where `creeps` is added)
    // let memory = ctx.state.creeps.get(c.name);
}
```

---

## 4. Which files you touch

| File | What you write there | When |
|---|---|---|
| `src/bot/*.rs` | your systems | always |
| `src/bot/mod.rs` | the `ALL` list of systems, `systems` that picks which ones run, and at the bottom the settings of the game's memory | when you add or remove a system; `systems` in example 04, the settings in example 06 |
| `src/bot/state.rs` | the bot's memory | when the bot must remember something |
| `js_src/protocol.js`, `src/world/objects.rs` | the data in the snapshot | only to turn on data that is off (example 05) |

All the other files are the starter's tools, most of them in `src/engine_not_touch/` ("engine,
do not touch"): you don't need to change them.

---

## 5. Build, test, upload

You type the commands in the terminal, inside the project folder. The first-time setup is in
the [README](../../../README.md#getting-started), section "Getting started".

| Command | What it does |
|---|---|
| `cargo test` | Compiles the code and runs the **tests** on your computer, without the game. It is fast: use it often. If there is an error in the code, it tells you here. |
| `npm run deploy -- --server mmo --dryrun` | Builds the bot for the game without uploading it. Use it to check that everything compiles. |
| `npm run deploy -- --server mmo` | Builds the bot and uploads it to the server. Instead of `mmo`, write the server you set up in `.screeps.yaml`. |

A **test** is a piece of code that tries a system on a fake world, built by hand, and checks
that it gives the right orders. The examples contain one for each system.

After the upload, the game console shows:

```text
startup deferred: bucket 900 of 1500 needed
```

for a few ticks: the starter waits until it has enough CPU in reserve. Then you see:

```text
WASM loaded, CPU used: ...
```

From then on the bot runs every tick.

---

## 6. Reading the console

| Message | What it means |
|---|---|
| any line you wrote | you printed it with `log!` in your Rust code |
| `[intents] N problem(s) in M intent(s):` followed by lines | some orders failed; each line says which one and why |
| `ERROR: Rust panic at src\...:12:5:` | the Rust code stopped at that line (file:line:column). The reason is below. The bot starts again on the next tick. |
| `ERROR: snapshot not built, tick skipped...` | an error in the JS code that builds the snapshot (only if you changed it, example 05) |

### Order errors

When an order fails, the game returns an error code. JS writes it with its name:

| Code | What it means | Is it serious? |
|---|---|---|
| `ERR_NOT_IN_RANGE` | the target is too far for this action | check the distance before giving the order |
| `ERR_TIRED` | the creep is tired (fatigue) and cannot move this tick | no, it is normal: it moves next tick |
| `ERR_NOT_ENOUGH_ENERGY / RESOURCES / EXTENSIONS` | not enough energy: the spawn doesn't have enough, or the source is empty | usually not: just wait |
| `ERR_BUSY` | the creep is still being born, or the spawn is already creating a creep | check `spawning` before giving the order |
| `ERR_FULL` | the target is full | no |
| `ERR_INVALID_TARGET` | the target is not valid for this action | yes: check which order you gave to whom |
| `ERR_NO_BODYPART` | the creep lacks the body part it needs (for example `WORK` to harvest) | yes: check the body |
| `ERR_NAME_EXISTS` | there is already a creep with that name | yes: names must be unique |
| `ERR_NO_PATH` | there is no path to the target | it depends |
| `ERR_NOT_OWNER` | the object is not yours | yes |

If there are too many messages about failed orders, you can turn them off: in
`js_src/bridge.js` change `LOG_FAILED_INTENTS = true` to `false`. Code errors are still shown.

Every kind of error is explained in
[Errors and diagnostics](../../reference.md#errors-and-diagnostics).

---

## 7. What about Rust?

You don't need to know Rust in depth. Each example explains the syntax the first time it appears.

If you want a more solid base, the official book is
[The Rust Programming Language](https://doc.rust-lang.org/book/). For these examples chapters 3
(variables, functions, `if`, loops), 5 (structs), 6 (enums and `match`), 8 (`Vec` and
`HashMap`), 10 (traits and the `'a` of example 05) and 13 (closures and iterators, such as
`.iter().enumerate()`) are enough.

Now you can start with [example 01](01-first-bot.md).
