//! Structure actions, one module per structure class of the official API.
//! The first argument is the structure: `Section::Towers.at(i)`, `ObjRef::id(id)`...

/// Actions of every structure: <https://docs.screeps.com/api/#Structure>.
pub mod structure {
    use crate::engine_not_touch::intent::{Intent, ObjRef};

    /// `structure.destroy()`: destroy this structure immediately.
    /// <https://docs.screeps.com/api/#Structure.destroy>
    pub fn destroy(structure: ObjRef) -> Intent {
        Intent::new(structure, "destroy", vec![])
    }

    /// `structure.notifyWhenAttacked(enabled)`: toggle the email notification when attacked.
    /// <https://docs.screeps.com/api/#Structure.notifyWhenAttacked>
    pub fn notify_when_attacked(structure: ObjRef, enabled: bool) -> Intent {
        Intent::new(structure, "notifyWhenAttacked", vec![enabled.into()])
    }
}

/// `StructureController`: <https://docs.screeps.com/api/#StructureController>.
pub mod controller {
    use crate::engine_not_touch::intent::{Intent, ObjRef};

    /// `controller.activateSafeMode()`: activate safe mode if available.
    /// <https://docs.screeps.com/api/#StructureController.activateSafeMode>
    pub fn activate_safe_mode(controller: ObjRef) -> Intent {
        Intent::new(controller, "activateSafeMode", vec![])
    }

    /// `controller.unclaim()`: make your claimed controller neutral again.
    /// <https://docs.screeps.com/api/#StructureController.unclaim>
    pub fn unclaim(controller: ObjRef) -> Intent {
        Intent::new(controller, "unclaim", vec![])
    }
}

/// `StructureSpawn`: <https://docs.screeps.com/api/#StructureSpawn>.
pub mod spawn {
    use crate::{
        engine_not_touch::api::{
            constants::{Direction, Part},
            optional, JsOpt,
        },
        engine_not_touch::intent::{Arg, Intent, ObjRef},
    };

    /// `spawn.spawnCreep(body, name, [opts])`: start spawning a creep. `name` must be unique.
    /// `opts` is a list of `SpawnOpt`, for example
    /// `&[SpawnOpt::Directions(vec![Direction::Top])]`; `&[]` for none.
    /// <https://docs.screeps.com/api/#StructureSpawn.spawnCreep>
    pub fn spawn_creep(spawn: ObjRef, body: &[Part], name: &str, opts: &[SpawnOpt]) -> Intent {
        let body: Vec<Arg> = body.iter().map(|&p| p.into()).collect();
        Intent::new(
            spawn,
            "spawnCreep",
            vec![Arg::List(body), name.into(), optional(opts)],
        )
    }

    /// One option of `spawn_creep` (the `opts` of `spawnCreep`): each variant is a key of the
    /// official docs, with the type of value it wants.
    ///
    /// `memory` is left out: the bot's memory is `BotState`, not `Memory`.
    /// <https://docs.screeps.com/api/#StructureSpawn.spawnCreep>
    #[derive(Debug, Clone, PartialEq)]
    pub enum SpawnOpt {
        /// `energyStructures`: the spawns and extensions to take the energy from, in this
        /// order. Without it, the game takes it from all of them in the room.
        EnergyStructures(Vec<ObjRef>),
        /// `dryRun`: only check if the creep could be spawned. Nothing is spawned, and the
        /// result code says why not.
        DryRun(bool),
        /// `directions`: where the new creep may step when it leaves the spawn.
        /// Example: `vec![Direction::Top, Direction::TopRight]`.
        Directions(Vec<Direction>),
    }

    impl JsOpt for SpawnOpt {
        fn entry(&self) -> (&'static str, Arg) {
            match self {
                SpawnOpt::EnergyStructures(list) => ("energyStructures", list.clone().into()),
                SpawnOpt::DryRun(v) => ("dryRun", (*v).into()),
                SpawnOpt::Directions(list) => ("directions", list.clone().into()),
            }
        }
    }

    /// `spawn.recycleCreep(target)`: kill an adjacent creep and drop part of the resources spent on it.
    /// <https://docs.screeps.com/api/#StructureSpawn.recycleCreep>
    pub fn recycle_creep(spawn: ObjRef, creep: ObjRef) -> Intent {
        Intent::new(spawn, "recycleCreep", vec![creep.into()])
    }

    /// `spawn.renewCreep(target)`: increase the time to live of an adjacent creep.
    /// <https://docs.screeps.com/api/#StructureSpawn.renewCreep>
    pub fn renew_creep(spawn: ObjRef, creep: ObjRef) -> Intent {
        Intent::new(spawn, "renewCreep", vec![creep.into()])
    }
}

/// `StructureSpawn.Spawning`, reached through its spawn (`spawn.spawning`):
/// <https://docs.screeps.com/api/#StructureSpawn-Spawning>.
pub mod spawning {
    use crate::{
        engine_not_touch::api::constants::Direction,
        engine_not_touch::intent::{Intent, ObjRef},
    };

    /// `spawn.spawning.cancel()`: cancel spawning immediately. The energy is not returned.
    /// <https://docs.screeps.com/api/#StructureSpawn.Spawning.cancel>
    pub fn cancel(spawn: ObjRef) -> Intent {
        Intent::new(spawn, "spawning.cancel", vec![])
    }

    /// `spawn.spawning.setDirections(directions)`: where the new creep should move when spawned.
    /// <https://docs.screeps.com/api/#StructureSpawn.Spawning.setDirections>
    pub fn set_directions(spawn: ObjRef, directions: &[Direction]) -> Intent {
        Intent::new(
            spawn,
            "spawning.setDirections",
            vec![directions.to_vec().into()],
        )
    }
}

/// `StructureTower`: <https://docs.screeps.com/api/#StructureTower>.
pub mod tower {
    use crate::engine_not_touch::intent::{Intent, ObjRef};

    /// `tower.attack(target)`: attack any creep, power creep or structure in the room.
    /// <https://docs.screeps.com/api/#StructureTower.attack>
    pub fn attack(tower: ObjRef, target: ObjRef) -> Intent {
        Intent::new(tower, "attack", vec![target.into()])
    }

    /// `tower.heal(target)`: heal any creep or power creep in the room.
    /// <https://docs.screeps.com/api/#StructureTower.heal>
    pub fn heal(tower: ObjRef, target: ObjRef) -> Intent {
        Intent::new(tower, "heal", vec![target.into()])
    }

    /// `tower.repair(target)`: repair any structure in the room.
    /// <https://docs.screeps.com/api/#StructureTower.repair>
    pub fn repair(tower: ObjRef, target: ObjRef) -> Intent {
        Intent::new(tower, "repair", vec![target.into()])
    }
}

/// `StructureLink`: <https://docs.screeps.com/api/#StructureLink>.
pub mod link {
    use crate::engine_not_touch::intent::{Intent, ObjRef};

    /// `link.transferEnergy(target, [amount])`: send energy to another link in the same room.
    /// `amount: None` sends all of it. <https://docs.screeps.com/api/#StructureLink.transferEnergy>
    pub fn transfer_energy(link: ObjRef, target: ObjRef, amount: Option<u32>) -> Intent {
        Intent::new(link, "transferEnergy", vec![target.into(), amount.into()])
    }
}

/// `StructureLab`: <https://docs.screeps.com/api/#StructureLab>.
pub mod lab {
    use crate::engine_not_touch::intent::{Intent, ObjRef};

    /// `lab.boostCreep(creep, [bodyPartsCount])`: boost an adjacent creep's body parts.
    /// <https://docs.screeps.com/api/#StructureLab.boostCreep>
    pub fn boost_creep(lab: ObjRef, creep: ObjRef, body_parts_count: Option<u32>) -> Intent {
        Intent::new(
            lab,
            "boostCreep",
            vec![creep.into(), body_parts_count.into()],
        )
    }

    /// `lab.reverseReaction(lab1, lab2)`: break compounds back into reagents, into `lab1` and `lab2`.
    /// <https://docs.screeps.com/api/#StructureLab.reverseReaction>
    pub fn reverse_reaction(lab: ObjRef, lab1: ObjRef, lab2: ObjRef) -> Intent {
        Intent::new(lab, "reverseReaction", vec![lab1.into(), lab2.into()])
    }

    /// `lab.runReaction(lab1, lab2)`: produce a compound from the reagents in `lab1` and `lab2`.
    /// <https://docs.screeps.com/api/#StructureLab.runReaction>
    pub fn run_reaction(lab: ObjRef, lab1: ObjRef, lab2: ObjRef) -> Intent {
        Intent::new(lab, "runReaction", vec![lab1.into(), lab2.into()])
    }

    /// `lab.unboostCreep(creep)`: remove the boosts of an adjacent creep.
    /// <https://docs.screeps.com/api/#StructureLab.unboostCreep>
    pub fn unboost_creep(lab: ObjRef, creep: ObjRef) -> Intent {
        Intent::new(lab, "unboostCreep", vec![creep.into()])
    }
}

/// `StructureTerminal`: <https://docs.screeps.com/api/#StructureTerminal>.
pub mod terminal {
    use crate::{
        engine_not_touch::api::constants::ResourceType,
        engine_not_touch::intent::{Intent, ObjRef},
    };

    /// `terminal.send(resourceType, amount, destination, [description])`: send a resource
    /// to the terminal in room `destination`. The two rooms must be connected this tick:
    /// neighbouring rooms always are, distant ones need a chain of active terminal nodes
    /// (`Game.map.hasTerminalConnection`); otherwise the game returns `ERR_NO_PATH`.
    /// <https://docs.screeps.com/api/#StructureTerminal.send>
    pub fn send(
        terminal: ObjRef,
        resource: ResourceType,
        amount: u32,
        destination: &str,
        description: Option<&str>,
    ) -> Intent {
        Intent::new(
            terminal,
            "send",
            vec![
                resource.into(),
                amount.into(),
                destination.into(),
                description.into(),
            ],
        )
    }
}

/// `StructureFactory`: <https://docs.screeps.com/api/#StructureFactory>.
pub mod factory {
    use crate::{
        engine_not_touch::api::constants::ResourceType,
        engine_not_touch::intent::{Intent, ObjRef},
    };

    /// `factory.produce(resourceType)`: produce a commodity from the ingredients in the factory.
    /// <https://docs.screeps.com/api/#StructureFactory.produce>
    pub fn produce(factory: ObjRef, resource: ResourceType) -> Intent {
        Intent::new(factory, "produce", vec![resource.into()])
    }
}

/// `StructureNuker`: <https://docs.screeps.com/api/#StructureNuker>.
pub mod nuker {
    use crate::{
        engine_not_touch::intent::{Intent, ObjRef},
        world::Pos,
    };

    /// `nuker.launchNuke(pos)`: launch a nuke to the given position.
    /// <https://docs.screeps.com/api/#StructureNuker.launchNuke>
    pub fn launch_nuke(nuker: ObjRef, pos: Pos<'_>) -> Intent {
        Intent::new(nuker, "launchNuke", vec![pos.into()])
    }
}

/// `StructureObserver`: <https://docs.screeps.com/api/#StructureObserver>.
pub mod observer {
    use crate::engine_not_touch::intent::{Intent, ObjRef};

    /// `observer.observeRoom(roomName)`: the room becomes visible on the next tick.
    /// <https://docs.screeps.com/api/#StructureObserver.observeRoom>
    pub fn observe_room(observer: ObjRef, room_name: &str) -> Intent {
        Intent::new(observer, "observeRoom", vec![room_name.into()])
    }
}

/// `StructurePowerSpawn`: <https://docs.screeps.com/api/#StructurePowerSpawn>.
pub mod power_spawn {
    use crate::engine_not_touch::intent::{Intent, ObjRef};

    /// `powerSpawn.processPower()`: register power resource units into your account.
    /// <https://docs.screeps.com/api/#StructurePowerSpawn.processPower>
    pub fn process_power(power_spawn: ObjRef) -> Intent {
        Intent::new(power_spawn, "processPower", vec![])
    }
}

/// `StructureRampart`: <https://docs.screeps.com/api/#StructureRampart>.
pub mod rampart {
    use crate::engine_not_touch::intent::{Intent, ObjRef};

    /// `rampart.setPublic(isPublic)`: let other players' creeps pass through, or not.
    /// <https://docs.screeps.com/api/#StructureRampart.setPublic>
    pub fn set_public(rampart: ObjRef, is_public: bool) -> Intent {
        Intent::new(rampart, "setPublic", vec![is_public.into()])
    }
}
