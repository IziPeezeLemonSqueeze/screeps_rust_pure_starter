# 05 · Turning on game data: construction sites

## What you get

Rust sees of the game only what JS puts in the snapshot. The starter already holds every kind of
object of the game with all its fields, but almost everything is **off**, because every piece of
data costs a little CPU every tick.

In this example we turn on the **construction sites** (the place where a structure is being
built), with the work done and the total work, and print them to the console. At the end Rust has
the `world.construction_sites` list. With the same steps you turn on any other data of the game:
only the names change.

## Before you start

- You have finished [example 04](04-defense.md) and it works.
- In the game, place a construction site, for example a road: without construction sites there
  is nothing to see.

## The plan

Every field is written in two files: in `js_src/protocol.js`, where JS writes it into the
snapshot, and in `src/world/objects.rs`, where Rust reads it. When it is off it is a comment.
Turning it on means removing `// ` at the start of the line, without moving it: JS writes and
Rust reads in the same order.

| Step | File | What you do |
|---|---|---|
| 1 | `js_src/protocol.js` | turn on the `construction_sites` section |
| 2 | `js_src/protocol.js` | turn on the `progress` and `progress_total` fields |
| 3 | `src/world/objects.rs` | turn on the same two fields in the `ConstructionSite` type |
| 4 | `src/world/objects.rs` | turn on the same two fields in its `Decode`, right below the type |
| 5 | `src/bot/workers.rs` | print the construction sites to the console |
| 6 | | test and upload |

In steps 1–4 you find the piece as it is **before** and as it must become **after**: look for the
"before" in the file and replace it with the "after".

---

## Step 1: turn on the section

Open `js_src/protocol.js`. Toward the end of the file, in the `SECTIONS` list, look for the entry
with `key: "construction_sites"`.

**Before:**

```js
        key: "construction_sites",
        enabled: false,
        collect: () => Object.values(Game.constructionSites),
        write: writeConstructionSite,
```

**After:**

```js
        key: "construction_sites",
        enabled: true,
        collect: () => Object.values(Game.constructionSites),
        write: writeConstructionSite,
```

`enabled: true` turns on the section. Every tick JS calls `collect`, which gives all your
construction sites, and then `write` to write each of them into the snapshot. In Rust it becomes
the `world.construction_sites` list, for now with only the fields that are on from the start:
`id` and `pos`.

## Step 2: turn on the fields in JS

Still in `js_src/protocol.js`, higher up, look for `function writeConstructionSite`.

**Before:**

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

**After:**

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

`writeConstructionSite` writes a construction site, one `w(...)` for every value. Now it also
writes `progress`, the work done, and `progressTotal`, the work needed in all: they are the names
of the official documentation. The comment at the end of the line, `// progress`, is the name of
the field in Rust: you need it in the next step.

## Step 3: turn on the fields in the type

Open `src/world/objects.rs` and look for `pub struct ConstructionSite`.

**Before:**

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

**After:**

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

Uncomment the description above every field too (`/// Work done.`): it becomes the documentation
your editor shows when you move the mouse over it. Rust names use the underscore, so
`progressTotal` becomes `progress_total`.

## Step 4: turn on the fields in the `Decode`

In the same file, right below the type, there is `impl<'a> Decode<'a> for ConstructionSite<'a>`.

**Before:**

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

**After:**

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

`decode` reads a construction site from the snapshot, one value at a time, from top to bottom:
the order of the lines is the same as the `w(...)` of step 2. That is why you uncomment the lines
where they are, without moving them.

## Step 5: print the construction sites

In `src/bot/workers.rs`, right after `let world = ctx.world;`, add:

```rust
if world.time.is_multiple_of(10) {
    for site in &world.construction_sites {
        log!("{}: {}/{}", site.id, site.progress, site.progress_total);
    }
}
```

## Step 6: test and upload

```powershell
cargo test
```

At the end there must be `test result: ok.` with `0 failed`. If you see an error instead, look
for it in [If it does not work](#if-it-does-not-work). Then upload the bot:

```powershell
npm run deploy -- --server mmo
```

(or your server). Every 10 ticks the console shows a line per construction site, like this one:

```text
5f3a...: 0/300
```

First comes the id of the construction site, then the work done and the work needed in all. The
work done stays 0, because no creep builds; for a road on plain terrain, the total work is 300.
Place another construction site: after a few ticks one more line shows up.

When you have seen that it works, remove the print.

---

## If it does not work

### `cargo test` errors

It usually means you uncommented a field in one place but not in another. The compiler can give
several errors at once: look at the first one.

| The message contains | What is missing |
|---|---|
| ``struct `objects::ConstructionSite<'_>` has no field named `progress` `` | step 3: the field in the type |
| ``missing fields `progress` and `progress_total` in initializer of `objects::ConstructionSite<'_>` `` | step 4: the field in the `Decode`, below the type |
| ``no field `progress` on type `&objects::ConstructionSite<'_>` `` | the print of step 5 uses a field that is still off: turn it on (steps 2–4) |

`objects::` in front of a name only tells the file where it is (`src/world/objects.rs`).

### Errors in the game: Rust and JS do not agree

If JS and Rust do not have the same number of fields, Rust stops with a panic. For example, if
you turn on the fields in JS (step 2) but not in Rust:

```text
Rust panic at src\world\mod.rs:246:35:
snapshot error (section "construction_sites", record 0): JS writes 6 values per record but Rust reads 4. `write` in js_src/protocol.js and `Decode` in src/world/objects.rs must read the same fields
```

| What happened | The sentence in the console |
|---|---|
| a field is on in JS but not in Rust | `JS writes 6 values per record but Rust reads 4` |
| a field is on in Rust but not in JS | `Rust reads more than the 4 values that JS writes per record` |

The error shows up only when there is at least one construction site: with zero construction
sites there is nothing to compare. The bot restarts by itself the next tick. Fix it, rebuild and
upload again.

### No lines in the console

- The section is still off: check `enabled: true` (step 1).
- You have no construction sites in the game.
- 10 ticks have not passed yet.

---

## Summary

Now Rust sees your construction sites, with the work done and the total work.

- A section is turned on with `enabled: true` in `js_src/protocol.js`, and becomes a list of
  `World`.
- A field is turned on by removing `// ` in three lines: in `js_src/protocol.js` (JS writes it),
  and in `src/world/objects.rs` in the type and in its `Decode` (Rust reads it). Do not move the
  lines.
- Turn on only what you use: every section and every field costs CPU every tick.
- `Section::ConstructionSites.at(k)` points at a construction site in orders, for example
  `creep::build`. To make the workers build, the right place is a new task, `Task::Build`, in the
  state machine of example 03.

All the sections, the field kinds, lists such as store and body, and what to do if the game adds
something: [Turning on game data](../../reference.md#turning-on-game-data), in the reference.

In the next example the bot keeps its data in the game's memory:
[06 · Memory: a segment and `Memory`](06-memory.md).
