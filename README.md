# screeps_rust_pure_starter

A starter for [Screeps: World](https://screeps.com/) where the whole bot is written in **pure
Rust**, compiled to WebAssembly.

One rule: **Rust decides, JS executes.**

- JS reads the game and hands it to Rust as one compact *snapshot*.
- Rust makes every decision and returns a list of *intents*: method calls to make.
- JS runs the intents without interpreting them. It holds no game logic.

The starter is **not a bot**: `ALL` in `src/bot/mod.rs` is empty and no creep moves. It gives
you the tools to write your own, and [step-by-step examples](#examples) that build a small bot
from zero.

Based on [rustyscreeps/screeps-starter-rust](https://github.com/rustyscreeps/screeps-starter-rust):
same build, same deploy. It does not use the `screeps-game-api` crate.

---

## Why

In Screeps your code runs inside V8. Rust is compiled to WebAssembly and loaded by JS, and the
game API exists **only** in JS.

With classic bindings, every `creep.pos()` or `room.find()` called from Rust crosses the
WASM ↔ JS boundary, and every crossing costs CPU. Here the boundary is crossed a few times per
tick, always in bulk:

1. JS → Rust: the snapshot (a `Uint32Array` plus a string table).
2. Rust → JS: the intents (a `Uint32Array`) plus their strings.

In between there is only Rust: no garbage collector, compact data, and code you can test on your
own computer.

```text
   Game ──JS reads──▶ snapshot ──▶ Rust: your systems ──▶ intents ──JS runs──▶ Game
                                        │        ▲
                                        ▼        │
                                       BotState (memory, saved every 10 ticks)
```

---

## What you get

- **Every game object in the snapshot, off until you need it.** Every structure and object of
  the game, your account and your market orders (43 sections), with every field, are already
  written in JS and in Rust. A section is turned on with `enabled: true`, a field by
  uncommenting it: you pay CPU only for what you use.
- **A checked snapshot.** Every tick Rust checks that JS and Rust agree on sections, order and
  record size. If they do not, the message says what differs and which file to fix.
- **The whole action API in Rust.** One function for every action of the
  [official API](https://docs.screeps.com/api/) (`src/engine_not_touch/api`), each documented
  with its JS call and a link to the official docs. Game constants are Rust enums. Room and map
  visuals too, for drawing debug info.
- **Generic intents.** A new action needs no JS change: an intent is "call this method on this
  object with these arguments".
- **Readable errors.** Rust panics show file, line and the `log!` lines before them; failed
  intents show the object, the call and the result; serious errors are also emailed, grouped.
- **Recovery.** After a panic the VM restarts by itself the next tick; a JS error skips only
  that tick.
- **State that survives.** `BotState` is kept across ticks and global resets, as JSON in a
  memory segment.
- **CPU info.** `world.cpu` gives the account limit, the bucket and the CPU used before Rust
  started.
- **`log!`** to print to the console, and **native tests** with `cargo test`: no server, no WASM.

---

## Pros and cons

**Pros**

- Little CPU spent on the WASM ↔ JS boundary: two bulk transfers per tick, whatever the bot does.
- Your bot is plain Rust: no JS bindings in your code, the compiler checks everything.
- Fast feedback: you test systems on your computer with fake worlds, in milliseconds.
- Small and readable: the bridge is a few hundred lines of JS, and you rarely need to touch it.
- Every game action is already there, with links to the official documentation.

**Cons**

- Rust sees only what is in the snapshot. Data that is off must be turned on, in JS and in Rust
  ([example 05](docs/examples/eng/05-turn-on-game-data.md) shows how).
- No read-only game calls from Rust: no `find`, `lookAt`, `PathFinder`, `Game.map`. You
  compute from the snapshot, or turn on a section.
- The result of an action (`ERR_NOT_IN_RANGE`...) does not come back to Rust: you check the
  conditions before giving the order.
- Pathfinding is the game's `moveTo`, which runs in JS.
- Building the snapshot costs JS CPU every tick, and it grows with what you put in it.
- Rust cannot time its own code: WASM has no clock without calling JS.

If you would rather call the game API directly from Rust, use the original
[screeps-starter-rust](https://github.com/rustyscreeps/screeps-starter-rust) with
[screeps-game-api](https://github.com/rustyscreeps/screeps-game-api).

The full list of limits is in the [reference](docs/reference.md#known-limits).

---

## Getting started

The steps are the ones of the original starter. The commands are for PowerShell on Windows;
on Linux or macOS use `cp` instead of `copy`.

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

Notes:

- `.screeps.yaml` holds your token. It is already in `.gitignore`: never commit it.
- On the first start the loader waits for at least 1500 CPU in the bucket before loading the
  WASM. Seeing `startup deferred` for a few ticks is normal.

### Your first system

A system is a struct that implements `System`. It reads `ctx.world`, acts with `ctx.out` and
remembers in `ctx.state`:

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
constants. Then list the system in `src/bot/mod.rs`:

```rust
pub const ALL: &[&dyn System] = &[&hello::Hello];
```

---

## Examples

The examples build a small bot step by step, explaining every line. They assume no Rust
knowledge. Start from 00.

| # | English | Italiano | What it shows |
|---|---|---|---|
| 00 | [Basic concepts](docs/examples/eng/00-concepts.md) | [Concetti di base](docs/examples/ita/00-concetti.md) | read first: tick, snapshot, intents, systems, memory, game words |
| 01 | [The first bot](docs/examples/eng/01-first-bot.md) | [Il primo bot](docs/examples/ita/01-primo-bot.md) | a system, the snapshot, intents, `log!`, tests |
| 02 | [State and roles](docs/examples/eng/02-state-and-roles.md) | [Stato e ruoli](docs/examples/ita/02-stato-e-ruoli.md) | `BotState`, roles, spawning with bodies and names |
| 03 | [State machine](docs/examples/eng/03-state-machine.md) | [Macchina a stati](docs/examples/ita/03-macchina-a-stati.md) | tasks kept in the state, ids instead of indexes |
| 04 | [Defense](docs/examples/eng/04-defense.md) | [Difesa](docs/examples/ita/04-difesa.md) | towers, defenders, order and priority of systems |
| 05 | [Turning on game data](docs/examples/eng/05-turn-on-game-data.md) | [Accendere i dati del gioco](docs/examples/ita/05-accendere-i-dati-del-gioco.md) | turning on sections and fields of the snapshot, lists such as stores and bodies, your account |

---

## Project layout

```text
src/bot/                your bot: one System per file, listed in ALL (mod.rs)
src/bot/state.rs        BotState: what your bot remembers
src/world/              the data of this tick
  mod.rs                World, Section, Pos, closest
  objects.rs            one type per game object (Creep, Spawn...) with its Decode
  lists.rs              Store, Body and the other list fields
src/engine_not_touch/   the machinery: you do not need to change it
  api/                  one function per action of the official API
  prelude.rs            what `use crate::prelude::*;` brings in
  protocol.rs, intent.rs, system.rs, wasm.rs, log.rs
js_src/                 the bridge: snapshot, intents, loader, persistence
docs/                   reference and examples
```

You write the bot in `src/bot/`. You touch `js_src/protocol.js` and `src/world/objects.rs` only
to turn on more data from the game.

## Documentation

[docs/reference.md](docs/reference.md) covers how a tick works, the project layout, everything
in `World` and `api`, [errors and diagnostics](docs/reference.md#errors-and-diagnostics), the
snapshot and intent formats, persistence and the known limits. Run `cargo doc --open` for the
API documentation.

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
