//! Lists that JS sends as one text field, such as a store: `"energy:300,H:500"`.
//!
//! Each type below holds that text and reads it only when you ask. JS writes the
//! text with `storeText`, `bodyText`, `effectsText`, `powersText`, `directionsText`
//! and `shardLimitsText` in js_src/protocol.js. Items the game has but Rust does not know (a resource
//! added by a game update, say) are skipped.

use crate::engine_not_touch::api::{Direction, Part, Power, ResourceType};

/// The items of `text` ("a:1,b:2"), each split at ':'.
fn items<'a>(text: &'a str) -> impl Iterator<Item = std::str::Split<'a, char>> + 'a {
    text.split(',')
        .filter(|item| !item.is_empty())
        .map(|item| item.split(':'))
}

/// A number of the text, 0 if missing.
fn number(text: Option<&str>) -> u32 {
    text.and_then(|t| t.parse().ok()).unwrap_or(0)
}

/// What a store holds: every resource with its amount, such as `"energy:300,H:500"`.
/// Resources at 0 are not listed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Store<'a>(pub &'a str);

impl<'a> Store<'a> {
    /// How much of `resource` it holds, 0 if none. Like `store.getUsedCapacity(resource)`.
    pub fn get(self, resource: ResourceType) -> u32 {
        self.iter()
            .find(|(r, _)| *r == resource)
            .map_or(0, |(_, amount)| amount)
    }

    /// Every resource it holds, with its amount.
    pub fn iter(self) -> impl Iterator<Item = (ResourceType, u32)> + 'a {
        items(self.0).filter_map(|mut item| {
            let resource = ResourceType::from_value(item.next()?)?;
            Some((resource, number(item.next())))
        })
    }

    /// How much it holds in total. Like `store.getUsedCapacity()`.
    pub fn used(self) -> u32 {
        items(self.0).map(|mut item| number(item.nth(1))).sum()
    }
}

/// One body part of a creep.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyPart {
    pub part: Part,
    /// 0 to 100. A part at 0 hits does nothing.
    pub hits: u32,
    /// The compound that boosts it, if any.
    pub boost: Option<ResourceType>,
}

/// The body of a creep, part by part, such as `"tough:100:XGHO2,move:100"`
/// (type, hits, boost if any).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Body<'a>(pub &'a str);

impl<'a> Body<'a> {
    /// Every part, in body order.
    pub fn parts(self) -> impl Iterator<Item = BodyPart> + 'a {
        items(self.0).filter_map(|mut item| {
            let part = Part::from_value(item.next()?)?;
            let hits = number(item.next());
            let boost = item.next().and_then(ResourceType::from_value);
            Some(BodyPart { part, hits, boost })
        })
    }

    /// How many parts of this type, working or not.
    pub fn count(self, part: Part) -> u32 {
        self.parts().filter(|p| p.part == part).count() as u32
    }

    /// How many parts of this type still work (hits above 0).
    /// Like `creep.getActiveBodyparts(part)`.
    pub fn active(self, part: Part) -> u32 {
        self.parts()
            .filter(|p| p.part == part && p.hits > 0)
            .count() as u32
    }
}

/// One effect on an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Effect {
    /// What it is: a power (`Power::from_value`), or 1001 (`EFFECT_INVULNERABILITY`)
    /// or 1002 (`EFFECT_COLLAPSE_TIMER`).
    pub effect: u32,
    /// The power level, 0 for effects that are not powers.
    pub level: u32,
    pub ticks_remaining: u32,
}

/// The effects on an object, such as `"6:3:20"`: effect, level, ticks left.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Effects<'a>(pub &'a str);

impl<'a> Effects<'a> {
    /// Every effect.
    pub fn iter(self) -> impl Iterator<Item = Effect> + 'a {
        items(self.0).map(|mut item| Effect {
            effect: number(item.next()),
            level: number(item.next()),
            ticks_remaining: number(item.next()),
        })
    }

    /// The effect `effect`, if it is on. For a power: `get(Power::OperateSpawn.value())`.
    pub fn get(self, effect: u32) -> Option<Effect> {
        self.iter().find(|e| e.effect == effect)
    }
}

/// One power of a power creep.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowerInfo {
    pub power: Power,
    pub level: u32,
    /// Ticks before it can be used again, 0 if it can.
    pub cooldown: u32,
}

/// The powers of a power creep, such as `"1:2:0"`: power, level, cooldown.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Powers<'a>(pub &'a str);

impl<'a> Powers<'a> {
    /// Every power it has.
    pub fn iter(self) -> impl Iterator<Item = PowerInfo> + 'a {
        items(self.0).filter_map(|mut item| {
            let power = Power::from_value(number(item.next()))?;
            Some(PowerInfo {
                power,
                level: number(item.next()),
                cooldown: number(item.next()),
            })
        })
    }

    /// The power `power`, if it has it.
    pub fn get(self, power: Power) -> Option<PowerInfo> {
        self.iter().find(|p| p.power == power)
    }
}

/// A list of directions, such as `"1,3"`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Directions<'a>(pub &'a str);

impl<'a> Directions<'a> {
    /// Every direction, in order.
    pub fn iter(self) -> impl Iterator<Item = Direction> + 'a {
        items(self.0).filter_map(|mut item| Direction::from_value(number(item.next())))
    }
}

/// The CPU limit of every shard (`Game.cpu.shardLimits`), such as `"shard0:20,shard3:10"`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShardLimits<'a>(pub &'a str);

impl<'a> ShardLimits<'a> {
    /// The CPU limit of `shard`, 0 if it is not listed.
    pub fn get(self, shard: &str) -> u32 {
        self.iter()
            .find(|(name, _)| *name == shard)
            .map_or(0, |(_, cpu)| cpu)
    }

    /// Every shard with its CPU limit.
    pub fn iter(self) -> impl Iterator<Item = (&'a str, u32)> + 'a {
        items(self.0).filter_map(|mut item| Some((item.next()?, number(item.next()))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_reads_amounts() {
        let store = Store("energy:300,H:50,newstuff:7");
        assert_eq!(store.get(ResourceType::Energy), 300);
        assert_eq!(store.get(ResourceType::Hydrogen), 50);
        assert_eq!(store.get(ResourceType::Oxygen), 0);
        let known: Vec<_> = store.iter().collect();
        assert_eq!(
            known,
            [(ResourceType::Energy, 300), (ResourceType::Hydrogen, 50)]
        );
        assert_eq!(store.used(), 357, "unknown resources count in the total");
        assert_eq!(Store("").used(), 0);
        assert_eq!(Store::default().iter().count(), 0);
    }

    #[test]
    fn body_counts_working_parts() {
        let body = Body("tough:0:XGHO2,work:100,work:0,move:100");
        let first = body.parts().next().unwrap();
        assert_eq!(first.part, Part::Tough);
        assert_eq!(first.boost, Some(ResourceType::CatalyzedGhodiumAlkalide));
        assert_eq!(body.count(Part::Work), 2);
        assert_eq!(body.active(Part::Work), 1);
        assert_eq!(body.active(Part::Tough), 0);
        assert_eq!(body.count(Part::Claim), 0);
    }

    #[test]
    fn effects_and_powers() {
        let effects = Effects("6:3:20,1001:0:5");
        assert_eq!(
            effects.get(Power::OperateExtension.value()).unwrap().level,
            3
        );
        assert_eq!(effects.get(1001).unwrap().ticks_remaining, 5);
        assert_eq!(effects.get(1002), None);

        let powers = Powers("1:2:0,99:1:0");
        assert_eq!(powers.iter().count(), 1, "unknown powers are skipped");
        assert_eq!(powers.get(Power::GenerateOps).unwrap().level, 2);
        assert_eq!(powers.get(Power::Shield), None);
    }

    #[test]
    fn directions_in_order() {
        let dirs: Vec<_> = Directions("1,3").iter().collect();
        assert_eq!(dirs, [Direction::Top, Direction::Right]);
        assert_eq!(Directions("").iter().count(), 0);
    }

    #[test]
    fn shard_limits_by_name() {
        let limits = ShardLimits("shard0:20,shard3:10");
        assert_eq!(limits.get("shard3"), 10);
        assert_eq!(limits.get("shard9"), 0);
        assert_eq!(limits.iter().count(), 2);
    }
}
