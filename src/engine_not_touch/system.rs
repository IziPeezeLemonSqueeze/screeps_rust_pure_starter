//! Runs your systems in order on the same tick context.

use std::collections::HashSet;

use crate::{
    bot::state::BotState,
    engine_not_touch::{
        intent::{Intent, ObjRef},
        storage::{Memory, Segments, Storage},
    },
    world::World,
};

/// A piece of bot logic. List it in `ALL` (src/bot/mod.rs); `systems` there picks, every tick,
/// which ones run.
pub trait System {
    fn run(&self, ctx: &mut Ctx);
}

/// Everything a system can see or change during one tick.
pub struct Ctx<'w, 'a> {
    /// This tick's snapshot. Read only.
    pub world: &'w World<'a>,
    /// State kept across ticks and global resets.
    pub state: &'w mut BotState,
    /// The memory segments loaded this tick, as JSON: `ctx.segments.get_mut(7)`.
    /// You choose them in `load_segments` (src/bot/mod.rs).
    pub segments: &'w mut Segments,
    /// The game's `Memory`, as JSON: `ctx.memory.read()`, `ctx.memory.save(&value)`.
    /// Reading needs `LOAD_MEMORY = true` (src/bot/mod.rs).
    pub memory: &'w mut Memory,
    /// Intents for JS to run at the end of the tick.
    pub out: Intents,
}

/// The intents of this tick, in the order JS runs them.
#[derive(Debug, Default)]
pub struct Intents {
    list: Vec<Intent>,
    busy: HashSet<ObjRef>,
}

impl Intents {
    pub fn push(&mut self, intent: Intent) {
        self.busy.insert(intent.target.clone());
        self.list.push(intent);
    }

    /// `true` when an earlier push already gave an order to `target`.
    /// A later system can check it to leave earlier (higher priority) orders alone.
    /// It compares references: `Section::Creeps.at(0)` and `ObjRef::creep("Bob")` are
    /// different targets even when they are the same creep, so use one form per kind of object.
    pub fn is_busy(&self, target: &ObjRef) -> bool {
        self.busy.contains(target)
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn into_vec(self) -> Vec<Intent> {
        self.list
    }
}

/// Runs `systems` in order and returns their intents. This is what tests call:
/// no segment is loaded and `Memory` is empty. For those, use `run_with`.
pub fn run(systems: &[&dyn System], world: &World, state: &mut BotState) -> Vec<Intent> {
    run_with(systems, world, state, &mut Storage::default())
}

/// Like `run`, with segments and `Memory`. In a test:
///
/// ```ignore
/// let mut storage = Storage::default().with_segment(7, r#"{"ticks":4}"#);
/// let out = run_with(&[&MySystem], &world, &mut state, &mut storage);
/// ```
pub fn run_with(
    systems: &[&dyn System],
    world: &World,
    state: &mut BotState,
    storage: &mut Storage,
) -> Vec<Intent> {
    let mut ctx = Ctx {
        world,
        state,
        segments: &mut storage.segments,
        memory: &mut storage.memory,
        out: Intents::default(),
    };
    for system in systems {
        system.run(&mut ctx);
    }
    ctx.out.into_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Section;

    struct Say(&'static str);

    impl System for Say {
        fn run(&self, ctx: &mut Ctx) {
            let creep = Section::Creeps.at(0);
            if !ctx.out.is_busy(&creep) {
                ctx.out.push(Intent::new(creep, "say", vec![self.0.into()]));
            }
        }
    }

    #[test]
    fn earlier_systems_go_first() {
        let out = run(
            &[&Say("first"), &Say("second")],
            &World::default(),
            &mut BotState::default(),
        );
        assert_eq!(
            out,
            vec![Intent::new(
                Section::Creeps.at(0),
                "say",
                vec!["first".into()]
            )]
        );
    }

    struct CountTicks;

    impl System for CountTicks {
        fn run(&self, ctx: &mut Ctx) {
            if let Some(seg) = ctx.segments.get_mut(7) {
                let ticks: u32 = seg.read().unwrap_or_default();
                seg.save(&(ticks + 1));
            }
        }
    }

    #[test]
    fn systems_save_segments() {
        let mut storage = Storage::default().with_segment(7, "41");
        run_with(
            &[&CountTicks],
            &World::default(),
            &mut BotState::default(),
            &mut storage,
        );
        assert_eq!(storage.take_segment_saves(), vec![(7, "42".to_owned())]);
    }
}
