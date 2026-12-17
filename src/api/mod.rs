//! Ready-made intents: one function for every action of the official API,
//! <https://docs.screeps.com/api/>. Each returns an `Intent`: push it with `ctx.out.push(...)`.
//!
//! - Names are the JS ones in snake_case: `upgradeController` -> `upgrade_controller`.
//!   `Creep.move` is `move_dir` (`move` is a Rust keyword).
//! - The first argument is the object that acts: `Section::Creeps.at(i)`, `ObjRef::creep(name)`,
//!   `ObjRef::id(id)`... See `crate::intent::ObjRef`.
//! - Optional JS arguments are `Option`s: `None` leaves them out.
//! - Constant arguments (`RESOURCE_*`, `STRUCTURE_*`...) are the enums in `constants`,
//!   generated from the game's own constants file.
//!
//! The intent runs at the end of the tick. Its result code is not sent back to Rust:
//! with `LOG_FAILED_INTENTS` (js_src/bridge.js) JS logs every call that returns an error.
//!
//! Not here, on purpose:
//! - methods that only read (`find`, `look*`, `PathFinder`, `Game.map`...): the snapshot is how Rust reads;
//! - `Memory`, `RawMemory`, `InterShardMemory`: the state lives in `BotState`;
//! - `Game.cpu.halt`: the bridge uses it to restart after a Rust panic;
//! - `StructureSpawn.createCreep`: deprecated, use `spawn::spawn_creep`;
//! - `RoomPosition.createConstructionSite` / `createFlag`: same calls as `room::create_construction_site`
//!   and `room::create_flag` with a position.
//!
//! Drawing (`RoomVisual`, `Game.map.visual`) is in `visual`.

pub mod constants;
pub mod construction_site;
pub mod creep;
pub mod flag;
pub mod game;
pub mod power_creep;
pub mod room;
mod structures;
pub mod visual;

pub use constants::*;
pub use structures::{
    controller, factory, lab, link, nuker, observer, power_spawn, rampart, spawn, spawning,
    structure, terminal, tower,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        intent::{Arg, Intent, ObjRef, Opts},
        world::{Pos, Section},
    };

    #[test]
    fn optional_arguments_left_out_are_undefined() {
        let i = creep::transfer(
            Section::Creeps.at(0),
            Section::Spawns.at(1),
            ResourceType::Energy,
            None,
        );
        assert_eq!(i.method, "transfer");
        assert_eq!(
            i.args,
            vec![
                Section::Spawns.at(1).into(),
                "energy".into(),
                Arg::Undefined
            ]
        );
    }

    #[test]
    fn spawn_creep_sends_part_names() {
        let i = spawn::spawn_creep(Section::Spawns.at(0), &[Part::Work, Part::Move], "w1", None);
        assert_eq!(
            i,
            Intent::new(
                Section::Spawns.at(0),
                "spawnCreep",
                vec![vec!["work", "move"].into(), "w1".into(), Arg::Undefined]
            )
        );
        assert_eq!(body_cost(&[Part::Work, Part::Move]), 150);
    }

    #[test]
    fn nested_and_static_targets() {
        assert_eq!(
            spawning::cancel(ObjRef::spawn("Spawn1")).method,
            "spawning.cancel"
        );
        let i = power_creep::create("pc", PowerClass::Operator);
        assert_eq!(i.target, ObjRef::path(&["PowerCreep"]));
        assert_eq!(i.args, vec!["pc".into(), "operator".into()]);
        let i = game::market::deal("order1", 100, Some("W1N1"));
        assert_eq!(i.target, ObjRef::path(&["Game", "market"]));
    }

    #[test]
    fn create_order_builds_the_params_object() {
        let i =
            game::market::create_order(OrderType::Sell, ResourceType::Hydrogen, 0.5, 1000, None);
        assert_eq!(
            i.args,
            vec![Opts::new()
                .set("type", "sell")
                .set("resourceType", "H")
                .set("price", 0.5)
                .set("totalAmount", 1000u32)
                .into()]
        );
    }

    #[test]
    fn places_are_positions_or_objects() {
        let at = Pos::new(10, 12, "W1N1");
        let i = room::create_construction_site(ObjRef::room("W1N1"), at, StructureType::Road, None);
        assert_eq!(
            i.args[0],
            Arg::Pos {
                x: 10,
                y: 12,
                room: "W1N1".into()
            }
        );
        assert_eq!(i.args[1], "road".into());
        let i = creep::move_to(
            Section::Creeps.at(0),
            Section::Sources.at(2),
            Some(Opts::new().set("range", 1u32)),
        );
        assert_eq!(i.args[0], Section::Sources.at(2).into());
    }

    #[test]
    fn visuals_draw_in_the_room_or_on_the_map() {
        let style = Opts::new().set("radius", 0.5);
        let i = visual::circle("W1N1", 10u32, 20.5, Some(style.clone()));
        assert_eq!(
            i,
            Intent::new(
                ObjRef::room("W1N1"),
                "visual.circle",
                vec![10.0.into(), 20.5.into(), style.into()]
            )
        );
        let i = visual::poly("W1N1", &[(1.0, 2.0), (3.0, 4.5)], None);
        assert_eq!(
            i.args,
            vec![
                Arg::List(vec![vec![1.0, 2.0].into(), vec![3.0, 4.5].into()]),
                Arg::Undefined
            ]
        );
        let from = Pos::new(1, 2, "W1N1");
        let i = visual::map::line(from, Pos::new(3, 4, "W2N1"), None);
        assert_eq!(i.target, ObjRef::path(&["Game", "map", "visual"]));
        assert_eq!(i.method, "line");
        assert_eq!(i.args[0], from.into());
    }

    #[test]
    fn constants_round_trip() {
        for r in [
            ResourceType::Energy,
            ResourceType::CatalyzedGhodiumAlkalide,
            ResourceType::Pixel,
        ] {
            assert_eq!(ResourceType::from_value(r.value()), Some(r));
        }
        assert_eq!(StructureType::Wall.value(), "constructedWall");
        assert_eq!(Direction::TopLeft.value(), 8);
        assert_eq!(Color::White.value(), 10);
        assert_eq!(Power::OperateFactory.value(), 19);
    }
}
