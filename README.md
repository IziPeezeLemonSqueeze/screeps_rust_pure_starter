<div align="center">

# Screeps Rust Pure Starter

**Write your whole [Screeps: World](https://screeps.com/) bot in Rust.<br>
JS only reads the game and carries out your orders.**

[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-pure-orange?logo=rust)](https://www.rust-lang.org/)
[![WebAssembly](https://img.shields.io/badge/WebAssembly-wasm32-654FF0?logo=webassembly&logoColor=white)](https://webassembly.org/)
[![Node.js 24](https://img.shields.io/badge/Node.js-24-339933?logo=node.js&logoColor=white)](https://nodejs.org/)
[![Docs: EN | IT](https://img.shields.io/badge/docs-EN%20%7C%20IT-informational)](#documentation)

[Getting started](#getting-started) ·
[Examples](#examples) ·
[Reference](docs/reference.md) ·
[Riferimento](docs/riferimento.md)

</div>

---

## At a glance

One rule: **Rust decides, JS executes.**

```text
   Game ──JS reads──▶ snapshot ──▶ Rust: your systems ──▶ intents ──JS runs──▶ Game
                                        │        ▲
                                        ▼        │
                                       BotState (memory, saved every 10 ticks)
```

1. **JS reads the game** and packs it into one compact *snapshot*.
2. **Rust makes every decision** and returns a list of *intents*: the method calls to make.
3. **JS runs the intents** as they are. It holds no game logic.

The starter is the foundation for your bot, not a bot: `ALL` in `src/bot/mod.rs` starts empty
and no creep moves. [Seven step-by-step examples](#examples) take you from zero to a small bot
that harvests, upgrades, defends itself and keeps its data in the game's memory.

Built on [rustyscreeps/screeps-starter-rust](https://github.com/rustyscreeps/screeps-starter-rust),
with the same build and deploy, but without the `screeps-game-api` crate.

---

## Why pure Rust

In Screeps your code runs inside V8, and the game API exists only in JS. With classic bindings,
every `creep.pos()` or `room.find()` called from Rust crosses the WASM ↔ JS boundary, and every
crossing costs CPU.

Here the boundary is crossed a handful of times per tick, always in bulk, whatever your bot does:

| Direction | What crosses | When |
|---|---|---|
| JS → Rust | the snapshot: a `Uint32Array` plus a string table | every tick |
| Rust → JS | the intents: a `Uint32Array` plus their strings | every tick |
| Rust → JS | `BotState`, as JSON | every 10 ticks |
| both ways | memory segments and `Memory`, as text | only when they change |

Everything in between is plain Rust: no garbage collector, compact data, and code you can test on
your own computer.

---

## Highlights

### Fast

- **Bulk transfers only.** The cost of the boundary does not grow with the number of actions.
- **Pay only for what you use.** Every game object is ready in the snapshot, but off until you
  turn it on: a section that is off costs nothing.
- **Native tests.** `cargo test` runs your systems on fake worlds in milliseconds: no server, no
  WASM, no waiting for ticks.

### Complete

- **The whole action API.** One Rust function for every action of the
  [official API](https://docs.screeps.com/api/), each documented with its JS call and a link to
  the official docs. Game constants are Rust enums, and room and map visuals are included.
- **Every game object.** 43 sections, covering every structure and object of the game, your
  account and your market orders, with every field already written in JS and in Rust.
- **The whole memory.** `BotState` survives global resets. Memory segments and `Memory` are read
  and saved as your own Rust types, and you can read other players' public segments too.
- **Generic intents.** A new action needs no JS change: an intent is "call this method on this
  object with these arguments".
- **Systems chosen every tick.** `systems` in `src/bot/mod.rs` decides which systems run in each
  tick, with your own logic: for example defense only when an enemy is in sight.

### Robust

- **A checked snapshot.** Every tick Rust checks that JS and Rust agree on sections, order and
  record size. If they do not, the message says what differs and which file to fix.
- **Readable errors.** Rust panics show file, line and the `log!` lines before them. Failed
  intents show the object, the call and the game's result. Serious errors are also emailed,
  grouped.
- **Self-recovery.** After a panic the VM restarts by itself and reloads the last saved state. A
  JS error skips only that tick.

### Easy to learn

- **Step-by-step examples** in English and Italian, from the first creep to defense and memory.
  They assume no Rust knowledge.
- **A full reference** in both languages, plus `cargo doc` for the API.

---

## Getting started

You need a [Screeps: World](https://screeps.com/) account or a private server. The steps are the
ones of the original starter. The commands are for PowerShell on Windows; on Linux or macOS use
`cp` instead of `copy`.

```powershell
# 1. Rust: https://rustup.rs/
rustup target add wasm32-unknown-unknown

# 2. Build tools
cargo install wasm-pack
cargo install wasm-opt

# 3. Node.js 24, the version of the official server (for example with nvm or nvm-windows)
nvm install 24
nvm use 24

# 4. JS dependencies
npm install

# 5. Server configuration
copy .example-screeps.yaml .screeps.yaml
# edit .screeps.yaml: add your token from https://screeps.com/a/#!/account/auth-tokens

# 6. Run the tests
cargo test

# 7. Build only (no upload)
npm run deploy -- --server ptr --dryrun

# 8. Build and upload
npm run deploy -- --server mmo
```

> [!IMPORTANT]
> `.screeps.yaml` holds your token. It is already in `.gitignore`: never commit it.

> [!NOTE]
> On the first start the loader waits for at least 1500 CPU in the bucket before loading the
> WASM. Seeing `startup deferred` for a few ticks is normal.

### Your first system

A system is a struct that implements `System`: it reads `ctx.world`, acts with `ctx.out` and
remembers in `ctx.state` (or in the game's memory, with `ctx.segments` and `ctx.memory`). Create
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

`use crate::prelude::*;` brings in everything a system needs: the world, the actions, the game
constants. Then, in `src/bot/mod.rs`, add `mod hello;` at the top and list the system in `ALL`:

```rust
pub const ALL: &[&dyn System] = &[&hello::Hello];
```

Upload it, and every creep says "hello".

---

## Examples

The examples build on each other: in each one you write some code, test it with `cargo test` and
watch it work in the game. Start from 00.

| # | English | Italiano | What you build |
|---|---|---|---|
| 00 | [Basic concepts](docs/examples/eng/00-concepts.md) | [Concetti di base](docs/examples/ita/00-concetti.md) | read first: tick, snapshot, intents, systems, memory, game words |
| 01 | [The first bot](docs/examples/eng/01-first-bot.md) | [Il primo bot](docs/examples/ita/01-primo-bot.md) | creeps that harvest energy and upgrade the controller; `log!` and tests |
| 02 | [State and roles](docs/examples/eng/02-state-and-roles.md) | [Stato e ruoli](docs/examples/ita/02-stato-e-ruoli.md) | a memory with `BotState`: workers and defenders, spawned with bodies and names |
| 03 | [State machine](docs/examples/eng/03-state-machine.md) | [Macchina a stati](docs/examples/ita/03-macchina-a-stati.md) | workers that remember their task and their source, by id |
| 04 | [Defense](docs/examples/eng/04-defense.md) | [Difesa](docs/examples/ita/04-difesa.md) | towers and defenders against enemies; the order and priority of systems; defense that runs only when it is needed |
| 05 | [Turning on game data](docs/examples/eng/05-turn-on-game-data.md) | [Accendere i dati del gioco](docs/examples/ita/05-accendere-i-dati-del-gioco.md) | a section of the snapshot and two of its fields: your construction sites, in the console |
| 06 | [Memory: a segment and `Memory`](docs/examples/eng/06-memory.md) | [Memoria: un segment e `Memory`](docs/examples/ita/06-memoria.md) | statistics in a memory segment that survive an upload; a message from the game console through `Memory`; tests with `Storage` |

---

## Project layout

```text
src/bot/                your bot: one System per file, listed in ALL (mod.rs)
                        mod.rs also has systems(), which picks them every tick,
                        and the settings of the game's memory
src/bot/state.rs        BotState: what your bot remembers
src/world/              the data of this tick
  mod.rs                World, Section, Pos, closest
  objects.rs            one type per game object (Creep, Spawn...) with its Decode
  lists.rs              Store, Body and the other list fields
src/engine_not_touch/   the machinery: you do not need to change it
  api/                  one function per action of the official API
  prelude.rs            what `use crate::prelude::*;` brings in
  protocol.rs, intent.rs, system.rs, storage.rs, wasm.rs, log.rs
js_src/                 the bridge: snapshot, intents, loader, persistence
js_tools/deploy.js      build and upload
docs/                   reference (also in Italian) and examples
```

You write the bot in `src/bot/`. You touch `js_src/protocol.js` and `src/world/objects.rs` only
to turn on more data from the game.

---

## Trade-offs

Every design has a price. With this one:

- **Rust sees only the snapshot.** Data that is off must be turned on, in JS and in Rust
  ([example 05](docs/examples/eng/05-turn-on-game-data.md) shows how).
- **No read-only game calls from Rust**: no `find`, `lookAt`, `PathFinder`, `Game.map`. You
  compute from the snapshot, or turn on a section.
- **Results do not come back to Rust.** You check the conditions before giving an order; a failed
  order (`ERR_NOT_IN_RANGE`...) is reported in the console.
- **Pathfinding is the game's `moveTo`**, which runs in JS.
- **The snapshot costs JS CPU** every tick, and it grows with what you turn on.
- **Rust cannot time its own code**: WASM has no clock without calling JS. Measure from JS, with
  `Game.cpu.getUsed()` around `bot.tick()`.

If you would rather call the game API directly from Rust, use the original
[screeps-starter-rust](https://github.com/rustyscreeps/screeps-starter-rust) with
[screeps-game-api](https://github.com/rustyscreeps/screeps-game-api). The full list of limits is
in the [reference](docs/reference.md#known-limits).

---

## Documentation

| | English | Italiano |
|---|---|---|
| Step-by-step examples | [docs/examples/eng](docs/examples/eng/00-concepts.md) | [docs/examples/ita](docs/examples/ita/00-concetti.md) |
| Reference | [docs/reference.md](docs/reference.md) | [docs/riferimento.md](docs/riferimento.md) |

The reference covers how a tick works, everything in `World` and `api`,
[the memory](docs/reference.md#memory) (`BotState`, memory segments, `Memory`),
[errors and diagnostics](docs/reference.md#errors-and-diagnostics), the snapshot and intent
formats and the known limits. Run `cargo doc --open` for the API documentation.

---

## Credits

- [rustyscreeps/screeps-starter-rust](https://github.com/rustyscreeps/screeps-starter-rust): this
  project started from it. The build, the deploy script and the WASM loader come from there
  (MIT). Thanks to its authors and to the [rustyscreeps](https://github.com/rustyscreeps)
  community.
- [screeps/common](https://github.com/screeps/common/blob/master/lib/constants.js): the game
  constants in `src/engine_not_touch/api/constants.rs` are generated from its constants file.
- [Screeps documentation](https://docs.screeps.com/api/): the source for every function in
  `src/engine_not_touch/api`.

## License

MIT, see [LICENSE](LICENSE). The original starter's copyright notice is kept, as the license
requires.
