//! Game constants used as intent arguments.
//!
//! GENERATED from the official `constants.js` of screeps/common
//! (<https://github.com/screeps/common/blob/master/lib/constants.js>).
//! Do not edit by hand: values must stay identical to the game's.

use crate::engine_not_touch::intent::Arg;

/// Body part (`BODYPART_COST` gives the price).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    /// `MOVE` = `"move"`
    Move,
    /// `WORK` = `"work"`
    Work,
    /// `CARRY` = `"carry"`
    Carry,
    /// `ATTACK` = `"attack"`
    Attack,
    /// `RANGED_ATTACK` = `"ranged_attack"`
    RangedAttack,
    /// `TOUGH` = `"tough"`
    Tough,
    /// `HEAL` = `"heal"`
    Heal,
    /// `CLAIM` = `"claim"`
    Claim,
}

impl Part {
    /// The value of the game constant.
    pub const fn value(self) -> &'static str {
        match self {
            Part::Move => "move",
            Part::Work => "work",
            Part::Carry => "carry",
            Part::Attack => "attack",
            Part::RangedAttack => "ranged_attack",
            Part::Tough => "tough",
            Part::Heal => "heal",
            Part::Claim => "claim",
        }
    }

    /// The variant whose game value is `value`, e.g. a string read from the snapshot.
    pub fn from_value(value: &str) -> Option<Self> {
        Some(match value {
            "move" => Part::Move,
            "work" => Part::Work,
            "carry" => Part::Carry,
            "attack" => Part::Attack,
            "ranged_attack" => Part::RangedAttack,
            "tough" => Part::Tough,
            "heal" => Part::Heal,
            "claim" => Part::Claim,
            _ => return None,
        })
    }
}

impl From<Part> for Arg {
    fn from(v: Part) -> Arg {
        Arg::Str(v.value().to_owned())
    }
}

impl Part {
    /// `BODYPART_COST[part]`.
    pub const fn cost(self) -> u32 {
        match self {
            Part::Move => 50,
            Part::Work => 100,
            Part::Carry => 50,
            Part::Attack => 80,
            Part::RangedAttack => 150,
            Part::Tough => 10,
            Part::Heal => 250,
            Part::Claim => 600,
        }
    }
}

/// Energy needed to spawn `body`: the sum of `BODYPART_COST`.
pub fn body_cost(body: &[Part]) -> u32 {
    body.iter().map(|p| p.cost()).sum()
}

/// Direction for `move`, spawn `directions` and `setDirections`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    /// `TOP` = `1`
    Top = 1,
    /// `TOP_RIGHT` = `2`
    TopRight = 2,
    /// `RIGHT` = `3`
    Right = 3,
    /// `BOTTOM_RIGHT` = `4`
    BottomRight = 4,
    /// `BOTTOM` = `5`
    Bottom = 5,
    /// `BOTTOM_LEFT` = `6`
    BottomLeft = 6,
    /// `LEFT` = `7`
    Left = 7,
    /// `TOP_LEFT` = `8`
    TopLeft = 8,
}

impl Direction {
    /// The value of the game constant.
    pub const fn value(self) -> u32 {
        self as u32
    }

    /// The variant whose game value is `value`.
    pub fn from_value(value: u32) -> Option<Self> {
        Some(match value {
            1 => Direction::Top,
            2 => Direction::TopRight,
            3 => Direction::Right,
            4 => Direction::BottomRight,
            5 => Direction::Bottom,
            6 => Direction::BottomLeft,
            7 => Direction::Left,
            8 => Direction::TopLeft,
            _ => return None,
        })
    }
}

impl From<Direction> for Arg {
    fn from(v: Direction) -> Arg {
        Arg::Num(v.value() as f64)
    }
}

/// Flag color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    /// `COLOR_RED` = `1`
    Red = 1,
    /// `COLOR_PURPLE` = `2`
    Purple = 2,
    /// `COLOR_BLUE` = `3`
    Blue = 3,
    /// `COLOR_CYAN` = `4`
    Cyan = 4,
    /// `COLOR_GREEN` = `5`
    Green = 5,
    /// `COLOR_YELLOW` = `6`
    Yellow = 6,
    /// `COLOR_ORANGE` = `7`
    Orange = 7,
    /// `COLOR_BROWN` = `8`
    Brown = 8,
    /// `COLOR_GREY` = `9`
    Grey = 9,
    /// `COLOR_WHITE` = `10`
    White = 10,
}

impl Color {
    /// The value of the game constant.
    pub const fn value(self) -> u32 {
        self as u32
    }

    /// The variant whose game value is `value`.
    pub fn from_value(value: u32) -> Option<Self> {
        Some(match value {
            1 => Color::Red,
            2 => Color::Purple,
            3 => Color::Blue,
            4 => Color::Cyan,
            5 => Color::Green,
            6 => Color::Yellow,
            7 => Color::Orange,
            8 => Color::Brown,
            9 => Color::Grey,
            10 => Color::White,
            _ => return None,
        })
    }
}

impl From<Color> for Arg {
    fn from(v: Color) -> Arg {
        Arg::Num(v.value() as f64)
    }
}

/// Structure type, e.g. for `createConstructionSite`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureType {
    /// `STRUCTURE_SPAWN` = `"spawn"`
    Spawn,
    /// `STRUCTURE_EXTENSION` = `"extension"`
    Extension,
    /// `STRUCTURE_ROAD` = `"road"`
    Road,
    /// `STRUCTURE_WALL` = `"constructedWall"`
    Wall,
    /// `STRUCTURE_RAMPART` = `"rampart"`
    Rampart,
    /// `STRUCTURE_KEEPER_LAIR` = `"keeperLair"`
    KeeperLair,
    /// `STRUCTURE_PORTAL` = `"portal"`
    Portal,
    /// `STRUCTURE_CONTROLLER` = `"controller"`
    Controller,
    /// `STRUCTURE_LINK` = `"link"`
    Link,
    /// `STRUCTURE_STORAGE` = `"storage"`
    Storage,
    /// `STRUCTURE_TOWER` = `"tower"`
    Tower,
    /// `STRUCTURE_OBSERVER` = `"observer"`
    Observer,
    /// `STRUCTURE_POWER_BANK` = `"powerBank"`
    PowerBank,
    /// `STRUCTURE_POWER_SPAWN` = `"powerSpawn"`
    PowerSpawn,
    /// `STRUCTURE_EXTRACTOR` = `"extractor"`
    Extractor,
    /// `STRUCTURE_LAB` = `"lab"`
    Lab,
    /// `STRUCTURE_TERMINAL` = `"terminal"`
    Terminal,
    /// `STRUCTURE_CONTAINER` = `"container"`
    Container,
    /// `STRUCTURE_NUKER` = `"nuker"`
    Nuker,
    /// `STRUCTURE_FACTORY` = `"factory"`
    Factory,
    /// `STRUCTURE_INVADER_CORE` = `"invaderCore"`
    InvaderCore,
    /// `STRUCTURE_TERMINAL_NODE` = `"terminalNode"`
    TerminalNode,
}

impl StructureType {
    /// The value of the game constant.
    pub const fn value(self) -> &'static str {
        match self {
            StructureType::Spawn => "spawn",
            StructureType::Extension => "extension",
            StructureType::Road => "road",
            StructureType::Wall => "constructedWall",
            StructureType::Rampart => "rampart",
            StructureType::KeeperLair => "keeperLair",
            StructureType::Portal => "portal",
            StructureType::Controller => "controller",
            StructureType::Link => "link",
            StructureType::Storage => "storage",
            StructureType::Tower => "tower",
            StructureType::Observer => "observer",
            StructureType::PowerBank => "powerBank",
            StructureType::PowerSpawn => "powerSpawn",
            StructureType::Extractor => "extractor",
            StructureType::Lab => "lab",
            StructureType::Terminal => "terminal",
            StructureType::Container => "container",
            StructureType::Nuker => "nuker",
            StructureType::Factory => "factory",
            StructureType::InvaderCore => "invaderCore",
            StructureType::TerminalNode => "terminalNode",
        }
    }

    /// The variant whose game value is `value`, e.g. a string read from the snapshot.
    pub fn from_value(value: &str) -> Option<Self> {
        Some(match value {
            "spawn" => StructureType::Spawn,
            "extension" => StructureType::Extension,
            "road" => StructureType::Road,
            "constructedWall" => StructureType::Wall,
            "rampart" => StructureType::Rampart,
            "keeperLair" => StructureType::KeeperLair,
            "portal" => StructureType::Portal,
            "controller" => StructureType::Controller,
            "link" => StructureType::Link,
            "storage" => StructureType::Storage,
            "tower" => StructureType::Tower,
            "observer" => StructureType::Observer,
            "powerBank" => StructureType::PowerBank,
            "powerSpawn" => StructureType::PowerSpawn,
            "extractor" => StructureType::Extractor,
            "lab" => StructureType::Lab,
            "terminal" => StructureType::Terminal,
            "container" => StructureType::Container,
            "nuker" => StructureType::Nuker,
            "factory" => StructureType::Factory,
            "invaderCore" => StructureType::InvaderCore,
            "terminalNode" => StructureType::TerminalNode,
            _ => return None,
        })
    }
}

impl From<StructureType> for Arg {
    fn from(v: StructureType) -> Arg {
        Arg::Str(v.value().to_owned())
    }
}

/// Resource type: every `RESOURCE_*` constant, plus the account-bound `INTERSHARD_RESOURCES`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceType {
    /// `RESOURCE_ENERGY` = `"energy"`
    Energy,
    /// `RESOURCE_POWER` = `"power"`
    Power,
    /// `RESOURCE_HYDROGEN` = `"H"`
    Hydrogen,
    /// `RESOURCE_OXYGEN` = `"O"`
    Oxygen,
    /// `RESOURCE_UTRIUM` = `"U"`
    Utrium,
    /// `RESOURCE_LEMERGIUM` = `"L"`
    Lemergium,
    /// `RESOURCE_KEANIUM` = `"K"`
    Keanium,
    /// `RESOURCE_ZYNTHIUM` = `"Z"`
    Zynthium,
    /// `RESOURCE_CATALYST` = `"X"`
    Catalyst,
    /// `RESOURCE_GHODIUM` = `"G"`
    Ghodium,
    /// `RESOURCE_SILICON` = `"silicon"`
    Silicon,
    /// `RESOURCE_METAL` = `"metal"`
    Metal,
    /// `RESOURCE_BIOMASS` = `"biomass"`
    Biomass,
    /// `RESOURCE_MIST` = `"mist"`
    Mist,
    /// `RESOURCE_HYDROXIDE` = `"OH"`
    Hydroxide,
    /// `RESOURCE_ZYNTHIUM_KEANITE` = `"ZK"`
    ZynthiumKeanite,
    /// `RESOURCE_UTRIUM_LEMERGITE` = `"UL"`
    UtriumLemergite,
    /// `RESOURCE_UTRIUM_HYDRIDE` = `"UH"`
    UtriumHydride,
    /// `RESOURCE_UTRIUM_OXIDE` = `"UO"`
    UtriumOxide,
    /// `RESOURCE_KEANIUM_HYDRIDE` = `"KH"`
    KeaniumHydride,
    /// `RESOURCE_KEANIUM_OXIDE` = `"KO"`
    KeaniumOxide,
    /// `RESOURCE_LEMERGIUM_HYDRIDE` = `"LH"`
    LemergiumHydride,
    /// `RESOURCE_LEMERGIUM_OXIDE` = `"LO"`
    LemergiumOxide,
    /// `RESOURCE_ZYNTHIUM_HYDRIDE` = `"ZH"`
    ZynthiumHydride,
    /// `RESOURCE_ZYNTHIUM_OXIDE` = `"ZO"`
    ZynthiumOxide,
    /// `RESOURCE_GHODIUM_HYDRIDE` = `"GH"`
    GhodiumHydride,
    /// `RESOURCE_GHODIUM_OXIDE` = `"GO"`
    GhodiumOxide,
    /// `RESOURCE_UTRIUM_ACID` = `"UH2O"`
    UtriumAcid,
    /// `RESOURCE_UTRIUM_ALKALIDE` = `"UHO2"`
    UtriumAlkalide,
    /// `RESOURCE_KEANIUM_ACID` = `"KH2O"`
    KeaniumAcid,
    /// `RESOURCE_KEANIUM_ALKALIDE` = `"KHO2"`
    KeaniumAlkalide,
    /// `RESOURCE_LEMERGIUM_ACID` = `"LH2O"`
    LemergiumAcid,
    /// `RESOURCE_LEMERGIUM_ALKALIDE` = `"LHO2"`
    LemergiumAlkalide,
    /// `RESOURCE_ZYNTHIUM_ACID` = `"ZH2O"`
    ZynthiumAcid,
    /// `RESOURCE_ZYNTHIUM_ALKALIDE` = `"ZHO2"`
    ZynthiumAlkalide,
    /// `RESOURCE_GHODIUM_ACID` = `"GH2O"`
    GhodiumAcid,
    /// `RESOURCE_GHODIUM_ALKALIDE` = `"GHO2"`
    GhodiumAlkalide,
    /// `RESOURCE_CATALYZED_UTRIUM_ACID` = `"XUH2O"`
    CatalyzedUtriumAcid,
    /// `RESOURCE_CATALYZED_UTRIUM_ALKALIDE` = `"XUHO2"`
    CatalyzedUtriumAlkalide,
    /// `RESOURCE_CATALYZED_KEANIUM_ACID` = `"XKH2O"`
    CatalyzedKeaniumAcid,
    /// `RESOURCE_CATALYZED_KEANIUM_ALKALIDE` = `"XKHO2"`
    CatalyzedKeaniumAlkalide,
    /// `RESOURCE_CATALYZED_LEMERGIUM_ACID` = `"XLH2O"`
    CatalyzedLemergiumAcid,
    /// `RESOURCE_CATALYZED_LEMERGIUM_ALKALIDE` = `"XLHO2"`
    CatalyzedLemergiumAlkalide,
    /// `RESOURCE_CATALYZED_ZYNTHIUM_ACID` = `"XZH2O"`
    CatalyzedZynthiumAcid,
    /// `RESOURCE_CATALYZED_ZYNTHIUM_ALKALIDE` = `"XZHO2"`
    CatalyzedZynthiumAlkalide,
    /// `RESOURCE_CATALYZED_GHODIUM_ACID` = `"XGH2O"`
    CatalyzedGhodiumAcid,
    /// `RESOURCE_CATALYZED_GHODIUM_ALKALIDE` = `"XGHO2"`
    CatalyzedGhodiumAlkalide,
    /// `RESOURCE_OPS` = `"ops"`
    Ops,
    /// `RESOURCE_UTRIUM_BAR` = `"utrium_bar"`
    UtriumBar,
    /// `RESOURCE_LEMERGIUM_BAR` = `"lemergium_bar"`
    LemergiumBar,
    /// `RESOURCE_ZYNTHIUM_BAR` = `"zynthium_bar"`
    ZynthiumBar,
    /// `RESOURCE_KEANIUM_BAR` = `"keanium_bar"`
    KeaniumBar,
    /// `RESOURCE_GHODIUM_MELT` = `"ghodium_melt"`
    GhodiumMelt,
    /// `RESOURCE_OXIDANT` = `"oxidant"`
    Oxidant,
    /// `RESOURCE_REDUCTANT` = `"reductant"`
    Reductant,
    /// `RESOURCE_PURIFIER` = `"purifier"`
    Purifier,
    /// `RESOURCE_BATTERY` = `"battery"`
    Battery,
    /// `RESOURCE_COMPOSITE` = `"composite"`
    Composite,
    /// `RESOURCE_CRYSTAL` = `"crystal"`
    Crystal,
    /// `RESOURCE_LIQUID` = `"liquid"`
    Liquid,
    /// `RESOURCE_WIRE` = `"wire"`
    Wire,
    /// `RESOURCE_SWITCH` = `"switch"`
    Switch,
    /// `RESOURCE_TRANSISTOR` = `"transistor"`
    Transistor,
    /// `RESOURCE_MICROCHIP` = `"microchip"`
    Microchip,
    /// `RESOURCE_CIRCUIT` = `"circuit"`
    Circuit,
    /// `RESOURCE_DEVICE` = `"device"`
    Device,
    /// `RESOURCE_CELL` = `"cell"`
    Cell,
    /// `RESOURCE_PHLEGM` = `"phlegm"`
    Phlegm,
    /// `RESOURCE_TISSUE` = `"tissue"`
    Tissue,
    /// `RESOURCE_MUSCLE` = `"muscle"`
    Muscle,
    /// `RESOURCE_ORGANOID` = `"organoid"`
    Organoid,
    /// `RESOURCE_ORGANISM` = `"organism"`
    Organism,
    /// `RESOURCE_ALLOY` = `"alloy"`
    Alloy,
    /// `RESOURCE_TUBE` = `"tube"`
    Tube,
    /// `RESOURCE_FIXTURES` = `"fixtures"`
    Fixtures,
    /// `RESOURCE_FRAME` = `"frame"`
    Frame,
    /// `RESOURCE_HYDRAULICS` = `"hydraulics"`
    Hydraulics,
    /// `RESOURCE_MACHINE` = `"machine"`
    Machine,
    /// `RESOURCE_CONDENSATE` = `"condensate"`
    Condensate,
    /// `RESOURCE_CONCENTRATE` = `"concentrate"`
    Concentrate,
    /// `RESOURCE_EXTRACT` = `"extract"`
    Extract,
    /// `RESOURCE_SPIRIT` = `"spirit"`
    Spirit,
    /// `RESOURCE_EMANATION` = `"emanation"`
    Emanation,
    /// `RESOURCE_ESSENCE` = `"essence"`
    Essence,
    /// `SUBSCRIPTION_TOKEN` = `"token"` (account-bound, `INTERSHARD_RESOURCES`)
    SubscriptionToken,
    /// `CPU_UNLOCK` = `"cpuUnlock"` (account-bound, `INTERSHARD_RESOURCES`)
    CpuUnlock,
    /// `PIXEL` = `"pixel"` (account-bound, `INTERSHARD_RESOURCES`)
    Pixel,
    /// `ACCESS_KEY` = `"accessKey"` (account-bound, `INTERSHARD_RESOURCES`)
    AccessKey,
}

impl ResourceType {
    /// The value of the game constant.
    pub const fn value(self) -> &'static str {
        match self {
            ResourceType::Energy => "energy",
            ResourceType::Power => "power",
            ResourceType::Hydrogen => "H",
            ResourceType::Oxygen => "O",
            ResourceType::Utrium => "U",
            ResourceType::Lemergium => "L",
            ResourceType::Keanium => "K",
            ResourceType::Zynthium => "Z",
            ResourceType::Catalyst => "X",
            ResourceType::Ghodium => "G",
            ResourceType::Silicon => "silicon",
            ResourceType::Metal => "metal",
            ResourceType::Biomass => "biomass",
            ResourceType::Mist => "mist",
            ResourceType::Hydroxide => "OH",
            ResourceType::ZynthiumKeanite => "ZK",
            ResourceType::UtriumLemergite => "UL",
            ResourceType::UtriumHydride => "UH",
            ResourceType::UtriumOxide => "UO",
            ResourceType::KeaniumHydride => "KH",
            ResourceType::KeaniumOxide => "KO",
            ResourceType::LemergiumHydride => "LH",
            ResourceType::LemergiumOxide => "LO",
            ResourceType::ZynthiumHydride => "ZH",
            ResourceType::ZynthiumOxide => "ZO",
            ResourceType::GhodiumHydride => "GH",
            ResourceType::GhodiumOxide => "GO",
            ResourceType::UtriumAcid => "UH2O",
            ResourceType::UtriumAlkalide => "UHO2",
            ResourceType::KeaniumAcid => "KH2O",
            ResourceType::KeaniumAlkalide => "KHO2",
            ResourceType::LemergiumAcid => "LH2O",
            ResourceType::LemergiumAlkalide => "LHO2",
            ResourceType::ZynthiumAcid => "ZH2O",
            ResourceType::ZynthiumAlkalide => "ZHO2",
            ResourceType::GhodiumAcid => "GH2O",
            ResourceType::GhodiumAlkalide => "GHO2",
            ResourceType::CatalyzedUtriumAcid => "XUH2O",
            ResourceType::CatalyzedUtriumAlkalide => "XUHO2",
            ResourceType::CatalyzedKeaniumAcid => "XKH2O",
            ResourceType::CatalyzedKeaniumAlkalide => "XKHO2",
            ResourceType::CatalyzedLemergiumAcid => "XLH2O",
            ResourceType::CatalyzedLemergiumAlkalide => "XLHO2",
            ResourceType::CatalyzedZynthiumAcid => "XZH2O",
            ResourceType::CatalyzedZynthiumAlkalide => "XZHO2",
            ResourceType::CatalyzedGhodiumAcid => "XGH2O",
            ResourceType::CatalyzedGhodiumAlkalide => "XGHO2",
            ResourceType::Ops => "ops",
            ResourceType::UtriumBar => "utrium_bar",
            ResourceType::LemergiumBar => "lemergium_bar",
            ResourceType::ZynthiumBar => "zynthium_bar",
            ResourceType::KeaniumBar => "keanium_bar",
            ResourceType::GhodiumMelt => "ghodium_melt",
            ResourceType::Oxidant => "oxidant",
            ResourceType::Reductant => "reductant",
            ResourceType::Purifier => "purifier",
            ResourceType::Battery => "battery",
            ResourceType::Composite => "composite",
            ResourceType::Crystal => "crystal",
            ResourceType::Liquid => "liquid",
            ResourceType::Wire => "wire",
            ResourceType::Switch => "switch",
            ResourceType::Transistor => "transistor",
            ResourceType::Microchip => "microchip",
            ResourceType::Circuit => "circuit",
            ResourceType::Device => "device",
            ResourceType::Cell => "cell",
            ResourceType::Phlegm => "phlegm",
            ResourceType::Tissue => "tissue",
            ResourceType::Muscle => "muscle",
            ResourceType::Organoid => "organoid",
            ResourceType::Organism => "organism",
            ResourceType::Alloy => "alloy",
            ResourceType::Tube => "tube",
            ResourceType::Fixtures => "fixtures",
            ResourceType::Frame => "frame",
            ResourceType::Hydraulics => "hydraulics",
            ResourceType::Machine => "machine",
            ResourceType::Condensate => "condensate",
            ResourceType::Concentrate => "concentrate",
            ResourceType::Extract => "extract",
            ResourceType::Spirit => "spirit",
            ResourceType::Emanation => "emanation",
            ResourceType::Essence => "essence",
            ResourceType::SubscriptionToken => "token",
            ResourceType::CpuUnlock => "cpuUnlock",
            ResourceType::Pixel => "pixel",
            ResourceType::AccessKey => "accessKey",
        }
    }

    /// The variant whose game value is `value`, e.g. a string read from the snapshot.
    pub fn from_value(value: &str) -> Option<Self> {
        Some(match value {
            "energy" => ResourceType::Energy,
            "power" => ResourceType::Power,
            "H" => ResourceType::Hydrogen,
            "O" => ResourceType::Oxygen,
            "U" => ResourceType::Utrium,
            "L" => ResourceType::Lemergium,
            "K" => ResourceType::Keanium,
            "Z" => ResourceType::Zynthium,
            "X" => ResourceType::Catalyst,
            "G" => ResourceType::Ghodium,
            "silicon" => ResourceType::Silicon,
            "metal" => ResourceType::Metal,
            "biomass" => ResourceType::Biomass,
            "mist" => ResourceType::Mist,
            "OH" => ResourceType::Hydroxide,
            "ZK" => ResourceType::ZynthiumKeanite,
            "UL" => ResourceType::UtriumLemergite,
            "UH" => ResourceType::UtriumHydride,
            "UO" => ResourceType::UtriumOxide,
            "KH" => ResourceType::KeaniumHydride,
            "KO" => ResourceType::KeaniumOxide,
            "LH" => ResourceType::LemergiumHydride,
            "LO" => ResourceType::LemergiumOxide,
            "ZH" => ResourceType::ZynthiumHydride,
            "ZO" => ResourceType::ZynthiumOxide,
            "GH" => ResourceType::GhodiumHydride,
            "GO" => ResourceType::GhodiumOxide,
            "UH2O" => ResourceType::UtriumAcid,
            "UHO2" => ResourceType::UtriumAlkalide,
            "KH2O" => ResourceType::KeaniumAcid,
            "KHO2" => ResourceType::KeaniumAlkalide,
            "LH2O" => ResourceType::LemergiumAcid,
            "LHO2" => ResourceType::LemergiumAlkalide,
            "ZH2O" => ResourceType::ZynthiumAcid,
            "ZHO2" => ResourceType::ZynthiumAlkalide,
            "GH2O" => ResourceType::GhodiumAcid,
            "GHO2" => ResourceType::GhodiumAlkalide,
            "XUH2O" => ResourceType::CatalyzedUtriumAcid,
            "XUHO2" => ResourceType::CatalyzedUtriumAlkalide,
            "XKH2O" => ResourceType::CatalyzedKeaniumAcid,
            "XKHO2" => ResourceType::CatalyzedKeaniumAlkalide,
            "XLH2O" => ResourceType::CatalyzedLemergiumAcid,
            "XLHO2" => ResourceType::CatalyzedLemergiumAlkalide,
            "XZH2O" => ResourceType::CatalyzedZynthiumAcid,
            "XZHO2" => ResourceType::CatalyzedZynthiumAlkalide,
            "XGH2O" => ResourceType::CatalyzedGhodiumAcid,
            "XGHO2" => ResourceType::CatalyzedGhodiumAlkalide,
            "ops" => ResourceType::Ops,
            "utrium_bar" => ResourceType::UtriumBar,
            "lemergium_bar" => ResourceType::LemergiumBar,
            "zynthium_bar" => ResourceType::ZynthiumBar,
            "keanium_bar" => ResourceType::KeaniumBar,
            "ghodium_melt" => ResourceType::GhodiumMelt,
            "oxidant" => ResourceType::Oxidant,
            "reductant" => ResourceType::Reductant,
            "purifier" => ResourceType::Purifier,
            "battery" => ResourceType::Battery,
            "composite" => ResourceType::Composite,
            "crystal" => ResourceType::Crystal,
            "liquid" => ResourceType::Liquid,
            "wire" => ResourceType::Wire,
            "switch" => ResourceType::Switch,
            "transistor" => ResourceType::Transistor,
            "microchip" => ResourceType::Microchip,
            "circuit" => ResourceType::Circuit,
            "device" => ResourceType::Device,
            "cell" => ResourceType::Cell,
            "phlegm" => ResourceType::Phlegm,
            "tissue" => ResourceType::Tissue,
            "muscle" => ResourceType::Muscle,
            "organoid" => ResourceType::Organoid,
            "organism" => ResourceType::Organism,
            "alloy" => ResourceType::Alloy,
            "tube" => ResourceType::Tube,
            "fixtures" => ResourceType::Fixtures,
            "frame" => ResourceType::Frame,
            "hydraulics" => ResourceType::Hydraulics,
            "machine" => ResourceType::Machine,
            "condensate" => ResourceType::Condensate,
            "concentrate" => ResourceType::Concentrate,
            "extract" => ResourceType::Extract,
            "spirit" => ResourceType::Spirit,
            "emanation" => ResourceType::Emanation,
            "essence" => ResourceType::Essence,
            "token" => ResourceType::SubscriptionToken,
            "cpuUnlock" => ResourceType::CpuUnlock,
            "pixel" => ResourceType::Pixel,
            "accessKey" => ResourceType::AccessKey,
            _ => return None,
        })
    }
}

impl From<ResourceType> for Arg {
    fn from(v: ResourceType) -> Arg {
        Arg::Str(v.value().to_owned())
    }
}

/// Market order type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OrderType {
    /// `ORDER_SELL` = `"sell"`
    Sell,
    /// `ORDER_BUY` = `"buy"`
    Buy,
}

impl OrderType {
    /// The value of the game constant.
    pub const fn value(self) -> &'static str {
        match self {
            OrderType::Sell => "sell",
            OrderType::Buy => "buy",
        }
    }

    /// The variant whose game value is `value`, e.g. a string read from the snapshot.
    pub fn from_value(value: &str) -> Option<Self> {
        Some(match value {
            "sell" => OrderType::Sell,
            "buy" => OrderType::Buy,
            _ => return None,
        })
    }
}

impl From<OrderType> for Arg {
    fn from(v: OrderType) -> Arg {
        Arg::Str(v.value().to_owned())
    }
}

/// Power creep ability (`PWR_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Power {
    /// `PWR_GENERATE_OPS` = `1`
    GenerateOps = 1,
    /// `PWR_OPERATE_SPAWN` = `2`
    OperateSpawn = 2,
    /// `PWR_OPERATE_TOWER` = `3`
    OperateTower = 3,
    /// `PWR_OPERATE_STORAGE` = `4`
    OperateStorage = 4,
    /// `PWR_OPERATE_LAB` = `5`
    OperateLab = 5,
    /// `PWR_OPERATE_EXTENSION` = `6`
    OperateExtension = 6,
    /// `PWR_OPERATE_OBSERVER` = `7`
    OperateObserver = 7,
    /// `PWR_OPERATE_TERMINAL` = `8`
    OperateTerminal = 8,
    /// `PWR_DISRUPT_SPAWN` = `9`
    DisruptSpawn = 9,
    /// `PWR_DISRUPT_TOWER` = `10`
    DisruptTower = 10,
    /// `PWR_DISRUPT_SOURCE` = `11`
    DisruptSource = 11,
    /// `PWR_SHIELD` = `12`
    Shield = 12,
    /// `PWR_REGEN_SOURCE` = `13`
    RegenSource = 13,
    /// `PWR_REGEN_MINERAL` = `14`
    RegenMineral = 14,
    /// `PWR_DISRUPT_TERMINAL` = `15`
    DisruptTerminal = 15,
    /// `PWR_OPERATE_POWER` = `16`
    OperatePower = 16,
    /// `PWR_FORTIFY` = `17`
    Fortify = 17,
    /// `PWR_OPERATE_CONTROLLER` = `18`
    OperateController = 18,
    /// `PWR_OPERATE_FACTORY` = `19`
    OperateFactory = 19,
}

impl Power {
    /// The value of the game constant.
    pub const fn value(self) -> u32 {
        self as u32
    }

    /// The variant whose game value is `value`.
    pub fn from_value(value: u32) -> Option<Self> {
        Some(match value {
            1 => Power::GenerateOps,
            2 => Power::OperateSpawn,
            3 => Power::OperateTower,
            4 => Power::OperateStorage,
            5 => Power::OperateLab,
            6 => Power::OperateExtension,
            7 => Power::OperateObserver,
            8 => Power::OperateTerminal,
            9 => Power::DisruptSpawn,
            10 => Power::DisruptTower,
            11 => Power::DisruptSource,
            12 => Power::Shield,
            13 => Power::RegenSource,
            14 => Power::RegenMineral,
            15 => Power::DisruptTerminal,
            16 => Power::OperatePower,
            17 => Power::Fortify,
            18 => Power::OperateController,
            19 => Power::OperateFactory,
            _ => return None,
        })
    }
}

impl From<Power> for Arg {
    fn from(v: Power) -> Arg {
        Arg::Num(v.value() as f64)
    }
}

/// Power creep class (`POWER_CLASS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PowerClass {
    /// `POWER_CLASS.OPERATOR` = `"operator"`
    Operator,
}

impl PowerClass {
    /// The value of the game constant.
    pub const fn value(self) -> &'static str {
        match self {
            PowerClass::Operator => "operator",
        }
    }

    /// The variant whose game value is `value`, e.g. a string read from the snapshot.
    pub fn from_value(value: &str) -> Option<Self> {
        Some(match value {
            "operator" => PowerClass::Operator,
            _ => return None,
        })
    }
}

impl From<PowerClass> for Arg {
    fn from(v: PowerClass) -> Arg {
        Arg::Str(v.value().to_owned())
    }
}
