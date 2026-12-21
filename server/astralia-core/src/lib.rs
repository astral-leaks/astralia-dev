pub mod profile {
    use serde::Deserialize;
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::{LazyLock, OnceLock};

    #[derive(Deserialize, PartialEq)]
    pub struct Ornament {
        pub normal: u32,
        pub special: u32,
        pub avatar: u32,
        pub item: u32,
    }

    impl Ornament {
        pub fn contains(&self, id: u32) -> bool {
            id == self.normal || id == self.special
        }
    }

    #[derive(Deserialize, PartialEq)]
    pub struct Scene {
        pub scene: u32,
        pub tags: [u32; 3],
    }

    #[derive(Deserialize, PartialEq)]
    pub struct Story {
        pub source: Scene,
        pub mirror: Scene,
        pub quests: [u32; 12],
        pub groups: Vec<(u32, u32)>,
        pub globals: [u32; 3],
        pub areas: Vec<(u32, bool, bool)>,
        pub cleanup: Vec<(u32, u32)>,
    }

    type Point = [f32; 3];

    #[derive(Deserialize, PartialEq)]
    pub struct Arena {
        pub scene: u32,
        pub dungeon: u32,
        pub entry_quest: u32,
        pub entrance: (u32, u32),
        pub gate: (u32, Point),
        pub opening: [Point; 2],
        pub final_phase: [Point; 2],
        pub zones: [(Point, Point); 5],
        pub blink: [Point; 4],
        pub rip: Point,
        pub stage: Point,
        pub camera: Point,
    }

    #[derive(Deserialize, PartialEq)]
    pub struct Profile {
        pub npcs: Vec<u32>,
        pub aq: Story,
        pub arena: Arena,
        pub ornament: Ornament,
        pub props: BTreeMap<String, u32>,
    }

    impl Profile {
        fn valid(&self) -> bool {
            fn distinct(ids: impl IntoIterator<Item = u32>) -> bool {
                let mut seen = BTreeSet::new();
                ids.into_iter().all(|id| id != 0 && seen.insert(id))
            }
            let aq = &self.aq;
            let a = &self.arena;
            let o = &self.ornament;
            distinct([o.normal, o.special])
                && o.avatar != 0
                && o.item != 0
                && distinct([aq.source.scene, aq.mirror.scene, a.scene])
                && a.dungeon != 0
                && a.entry_quest != 0
                && a.entrance.0 != 0
                && a.entrance.1 != 0
                && a.gate.0 != 0
                && distinct(aq.source.tags.into_iter().chain(aq.mirror.tags))
                && distinct(aq.quests)
                && distinct(aq.globals)
                && !aq.groups.is_empty()
                && distinct(aq.groups.iter().map(|row| row.0))
                && aq.groups.iter().all(|row| row.1 != 0)
                && !aq.areas.is_empty()
                && !aq.cleanup.is_empty()
                && distinct(
                    aq.areas
                        .iter()
                        .map(|row| row.0)
                        .chain(aq.cleanup.iter().map(|row| row.0)),
                )
                && self.npcs.first() != Some(&0)
                && self.npcs.windows(2).all(|w| w[0] < w[1])
                && distinct(self.props.values().copied())
                && a.zones
                    .iter()
                    .flat_map(|(player, boss)| [player, boss])
                    .chain(&a.blink)
                    .chain(&a.opening)
                    .chain(&a.final_phase)
                    .chain([&a.stage, &a.rip, &a.camera, &a.gate.1])
                    .flatten()
                    .all(|x| x.is_finite())
        }
    }

    static ACTIVE: OnceLock<Profile> = OnceLock::new();
    static COMPAT: LazyLock<Profile> = LazyLock::new(|| {
        #[derive(Deserialize)]
        struct Inputs {
            core: Core,
        }
        #[derive(Deserialize)]
        struct Core {
            compat: Profile,
        }
        serde_json::from_str::<Inputs>(include_str!("../../../update/inputs/gameplay.json"))
            .unwrap()
            .core
            .compat
    });

    pub fn current() -> &'static Profile {
        ACTIVE.get().unwrap_or_else(|| &COMPAT)
    }

    fn legacy(dir: &std::path::Path) -> bool {
        let path = dir.join("resource-manifest.json");
        match crate::distribution::try_exists(&path) {
            Ok(false) => true,
            Err(_) => false,
            Ok(true) => crate::distribution::read_scoped(&path, 64 * 1024 * 1024)
                .ok()
                .and_then(|data| serde_json::from_slice::<serde_json::Value>(&data).ok())
                .is_some_and(|manifest| manifest["summary"].get("core").is_none()),
        }
    }

    pub fn install(dir: &std::path::Path) -> bool {
        let path = dir.join("core-profile.json");
        match crate::distribution::try_exists(&path) {
            Err(_) => return false,
            Ok(false) => return ACTIVE.get().is_none() && legacy(dir),
            Ok(true) => {}
        }
        let Ok(data) = crate::distribution::read_scoped(&path, 64 * 1024 * 1024) else {
            return false;
        };
        let Ok(profile) = serde_json::from_slice::<Profile>(&data) else {
            return false;
        };
        if !profile.valid() || !profile.props.keys().eq(COMPAT.props.keys()) {
            return false;
        }
        match ACTIVE.set(profile) {
            Ok(()) => true,
            Err(candidate) => ACTIVE.get() == Some(&candidate),
        }
    }
}

#[path = "."]
pub mod command {
    use crate::domain::TravelerElement;
    pub fn added_npc_ids() -> &'static [u32] {
        &crate::profile::current().npcs
    }
    pub const MAX_LEVEL: u16 = 200;
    pub const MAX_COUNT: u8 = 30;
    #[cfg(any(test, feature = "test-fixtures"))]
    pub const MAX_ORE_COUNT: u8 = 20;
    pub const MAX_TEXT_BYTES: usize = 1000;
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Target {
        Id(u32),
        Slot(u8),
        Random,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum GiveTarget {
        AllCharacters,
        CurrentTeam,
        ActiveCharacter,
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum StatusRequest {
        Set([(u32, f32); MAX_STATUS_STATS], u8),
        Clear,
        Show,
        Buffs,
    }
    pub const MAX_STATUS_STATS: usize = 7;
    fn prop(name: &str) -> u32 {
        crate::profile::current().props[name]
    }
    pub fn status_stat_keys() -> [u32; MAX_STATUS_STATS] {
        [
            "MAX_HP",
            "CUR_ATTACK",
            "CUR_DEFENSE",
            "ELEMENT_MASTERY",
            "CRITICAL",
            "CRITICAL_HURT",
            "CHARGE_EFFICIENCY",
        ]
        .map(prop)
    }
    fn status_percent(key: u32) -> bool {
        status_stat_keys()[4..].contains(&key)
    }
    fn status_prop_alias(base: &str) -> Option<u32> {
        Some(match base {
            "hp" | "ｈｐ" | "体力" => prop("MAX_HP"),
            "atk" | "attack" | "atl" | "攻撃" | "攻撃力" => prop("CUR_ATTACK"),
            "def" | "defense" | "防御" | "防御力" => prop("CUR_DEFENSE"),
            "em" | "mastery" | "element_mastery" | "熟知" | "元素熟知" => {
                prop("ELEMENT_MASTERY")
            }
            "cr" | "crate" | "critrate" | "critical" | "会心" | "会心率" => prop("CRITICAL"),
            "cd" | "cdmg" | "critdmg" | "critdamage" | "会心ダメ" | "会心だめ" | "会心ダメージ" => {
                prop("CRITICAL_HURT")
            }
            "er"
            | "charge"
            | "recharge"
            | "charge_efficiency"
            | "チャージ"
            | "チャージ効率"
            | "元素チャージ効率"
            | "充能" => prop("CHARGE_EFFICIENCY"),
            _ => return None,
        })
    }
    pub fn status_prop_name(key: u32) -> Option<&'static str> {
        let index = status_stat_keys().iter().position(|&id| id == key)?;
        Some(["hp", "atk", "def", "em", "cr", "cd", "charge"][index])
    }
    pub fn describe_status_overrides(values: &[(u32, f32)]) -> String {
        fn render(key: u32, value: f32) -> String {
            let name = status_prop_name(key).unwrap_or("?");
            let value = if status_percent(key) {
                value * 100.0
            } else {
                value
            };
            let rounded = (value * 1000.0).round() / 1000.0;
            if (rounded - rounded.trunc()).abs() < 0.000_5 {
                format!("{name}={}", rounded.trunc() as i64)
            } else {
                format!("{name}={rounded}")
            }
        }
        status_stat_keys()
            .iter()
            .filter_map(|&key| {
                values
                    .iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, value)| render(key, *value))
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
    fn parse_status_token(token: &str) -> Option<(u32, f32)> {
        let end = token.trim_end_matches(['%', '％']);
        let percent = end.len() != token.len();
        let split = end.find(|c: char| c.is_ascii_digit())?;
        let base = end[..split].to_lowercase();
        let raw = end[split..].parse::<f32>().ok()?;
        if !raw.is_finite() || raw < 0.0 {
            return None;
        }
        let key = status_prop_alias(base.as_str())?;
        if status_percent(key) {
            Some((key, raw / 100.0))
        } else if percent {
            None
        } else {
            Some((key, raw))
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Spawn {
        pub target: Target,
        pub level: u16,
        pub count: u8,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TrainingSetting {
        Hud(bool),
        Enemy(bool),
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Parsed {
        Quest(QuestAction),
        Metatron {
            attack_value: u32,
        },
        MetatronStart {
            phase: u8,
        },
        StaminaFull,
        StaminaConsumption(bool),
        NpcClear,
        Player(u8),
        UidWatermark,
        Npc {
            index: usize,
        },
        SetMonsterElement(Option<TravelerElement>),
        Spam,
        ScreenPreset(u8),
        Artifact {
            slot: u32,
            main: bool,
            prop: u32,
            value: Option<f32>,
        },
        ArtifactSet {
            set: u32,
            main: u32,
            subs: [(u32, f32); 4],
        },
        ArtifactPiece {
            set: u32,
            slot: u32,
            main: u32,
            subs: [(u32, f32); 4],
        },
        Video {
            index: Option<u32>,
        },
        Cutscene {
            id: u32,
        },
        Aq {
            mode: u8,
            finish: bool,
        },
        Clear {
            kind: char,
        },
        ReloadAppearance,
        Training(TrainingSetting),
        OpenOrnament,
        Ornament {
            id: u32,
        },
        #[cfg(any(test, feature = "test-fixtures"))]
        Ice {
            action: IceAction,
        },
        GiveItem {
            id: u32,
            count: u32,
        },
        GiveItems,
        GiveArtifacts,
        GiveWeapons {
            level: Option<u16>,
            id: Option<u32>,
            maximum: bool,
            refinement: u8,
            count: u16,
        },
        Give {
            target: GiveTarget,
            maximum: bool,
            constellation: u8,
        },
        Status(StatusRequest),
        GodMode {
            enabled: bool,
        },
        Spawn(Spawn),
        SpawnSet(u8),
        SpawnSlotClear(u8),
        #[cfg(any(test, feature = "test-fixtures"))]
        Ore {
            count: u8,
        },
        #[cfg(any(test, feature = "test-fixtures"))]
        VoxelOre {
            count: u8,
        },
        #[cfg(any(test, feature = "test-fixtures"))]
        OreKind {
            index: u8,
            count: u8,
        },
        #[cfg(any(test, feature = "test-fixtures"))]
        OreClear,
        Kill {
            all: bool,
        },
        Position,
        Teleport {
            x: f32,
            y: f32,
            z: f32,
            scene: Option<u32>,
        },
        Warp {
            scene: u32,
        },
        Energy {
            enabled: bool,
        },
        EnergyFull,
        SkillCooldown {
            enabled: bool,
        },
        Help,
    }
    #[cfg(any(test, feature = "test-fixtures"))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum IceAction {
        On,
        Off,
        Pickaxe,
        Dig,
        Exchange,
        Status,
        Collect,
        Npc,
        Field,
    }
    pub const HELP: &str = "";
    fn artifact_prop_alias(base: &str, percent: bool) -> Option<u32> {
        let percent = percent || base.ends_with(['%', '％']);
        let base = base.trim_end_matches(['%', '％']);
        let base = base.strip_suffix("バフ").unwrap_or(base);
        let base = base.strip_prefix("fight_prop_").unwrap_or(base);
        Some(match base {
            "hp" | "ｈｐ" | "体力" => {
                if percent {
                    prop("HP_PERCENT")
                } else {
                    prop("HP")
                }
            }
            "hp%" => prop("HP_PERCENT"),
            "atk" | "attack" | "atl" | "攻撃" | "攻撃力" => {
                if percent {
                    prop("ATTACK_PERCENT")
                } else {
                    prop("ATTACK")
                }
            }
            "atk%" | "attack%" => prop("ATTACK_PERCENT"),
            "def" | "defense" | "防御" | "防御力" => {
                if percent {
                    prop("DEFENSE_PERCENT")
                } else {
                    prop("DEFENSE")
                }
            }
            "def%" => prop("DEFENSE_PERCENT"),
            "hp_percent" => prop("HP_PERCENT"),
            "attack_percent" => prop("ATTACK_PERCENT"),
            "defense_percent" => prop("DEFENSE_PERCENT"),
            "speed" | "speed_percent" | "移動速度" => prop("SPEED_PERCENT"),
            "cr" | "crate" | "critrate" | "critical" | "会心" | "会心率" => prop("CRITICAL"),
            "cd" | "cdmg" | "critdmg" | "critdamage" | "critical_hurt" | "会心ダメ"
            | "会心だめ" | "会心ダメージ" => prop("CRITICAL_HURT"),
            "er"
            | "charge"
            | "recharge"
            | "charge_efficiency"
            | "チャージ"
            | "チャージ効率"
            | "元素チャージ効率"
            | "充能" => prop("CHARGE_EFFICIENCY"),
            "damage" | "add_hurt" | "与ダメージ" => prop("ADD_HURT"),
            "reduction" | "sub_hurt" | "ダメージ軽減" => prop("SUB_HURT"),
            "em" | "mastery" | "element_mastery" | "熟知" | "元素熟知" => {
                prop("ELEMENT_MASTERY")
            }
            "heal" | "healing" | "heal_add" | "治療" | "治療効果" | "与える治療効果" => {
                prop("HEAL_ADD")
            }
            "healed" | "healed_add" | "受ける治療効果" => prop("HEALED_ADD"),
            "physicalres" | "physical_sub_hurt" | "物理耐性" => prop("PHYSICAL_SUB_HURT"),
            "physical" | "phys" | "physical_add_hurt" | "物理" | "物理ダメージ" => {
                prop("PHYSICAL_ADD_HURT")
            }
            "pyro" | "fire" | "fire_add_hurt" | "火" | "炎" | "炎元素ダメージ" => {
                prop("FIRE_ADD_HURT")
            }
            "electro" | "electric" | "elec_add_hurt" | "雷" | "雷元素ダメージ" => {
                prop("ELEC_ADD_HURT")
            }
            "hydro" | "water" | "water_add_hurt" | "水" | "水元素ダメージ" => {
                prop("WATER_ADD_HURT")
            }
            "dendro" | "grass" | "grass_add_hurt" | "草" | "草元素ダメージ" => {
                prop("GRASS_ADD_HURT")
            }
            "anemo" | "wind" | "wind_add_hurt" | "風" | "風元素ダメージ" => {
                prop("WIND_ADD_HURT")
            }
            "geo" | "rock" | "rock_add_hurt" | "岩" | "岩元素ダメージ" => {
                prop("ROCK_ADD_HURT")
            }
            "cryo" | "ice" | "ice_add_hurt" | "氷" | "氷元素ダメージ" => {
                prop("ICE_ADD_HURT")
            }
            "pyrores" | "fire_sub_hurt" | "炎元素耐性" => prop("FIRE_SUB_HURT"),
            "electrores" | "elec_sub_hurt" | "雷元素耐性" => prop("ELEC_SUB_HURT"),
            "hydrores" | "water_sub_hurt" | "水元素耐性" => prop("WATER_SUB_HURT"),
            "dendrores" | "grass_sub_hurt" | "草元素耐性" => prop("GRASS_SUB_HURT"),
            "anemores" | "wind_sub_hurt" | "風元素耐性" => prop("WIND_SUB_HURT"),
            "geores" | "rock_sub_hurt" | "岩元素耐性" => prop("ROCK_SUB_HURT"),
            "cryores" | "ice_sub_hurt" | "氷元素耐性" => prop("ICE_SUB_HURT"),
            "cdr" | "skill_cd_minus_ratio" | "クールタイム短縮" => {
                prop("SKILL_CD_MINUS_RATIO")
            }
            "shield" | "shield_cost_minus_ratio" | "シールド強化" => {
                prop("SHIELD_COST_MINUS_RATIO")
            }
            _ => return None,
        })
    }

    fn parse_artifact_sub(token: &str) -> Option<(u32, f32)> {
        let end = token.trim_end_matches(['%', '％']);
        let percent = end.len() != token.len();
        let split = end.find(|c: char| c.is_ascii_digit())?;
        let base = end[..split].to_lowercase();
        let value = end[split..].parse::<f32>().ok()?;
        if !value.is_finite() || value < 0.0 {
            return None;
        }
        let prop = artifact_prop_alias(base.as_str(), percent)?;
        if !artifact_sub_prop(prop) {
            return None;
        }
        Some((
            prop,
            if artifact_flat(prop) {
                value
            } else {
                value / 100.0
            },
        ))
    }
    fn artifact_flat(id: u32) -> bool {
        ["HP", "ATTACK", "DEFENSE", "ELEMENT_MASTERY"]
            .map(prop)
            .contains(&id)
    }
    fn artifact_sub_prop(id: u32) -> bool {
        !status_stat_keys()[..3].contains(&id)
            && crate::profile::current()
                .props
                .values()
                .any(|&value| value == id)
    }
    pub fn parse_uid_watermark(text: &str) -> Result<Option<String>, &'static str> {
        let trimmed = text.trim();
        let rest = trimmed
            .strip_prefix('/')
            .and_then(|s| {
                let split = s.find(char::is_whitespace).unwrap_or(s.len());
                let (verb, tail) = s.split_at(split);
                verb.eq_ignore_ascii_case("uid").then_some(tail.trim())
            })
            .ok_or(HELP)?;
        if rest.is_empty() {
            return Err(HELP);
        }
        if rest.eq_ignore_ascii_case("reset") || rest.eq_ignore_ascii_case("default") {
            return Ok(None);
        }
        if rest.len() > 200 || rest.bytes().any(|b| b == 0) || rest.chars().any(char::is_control) {
            return Err(HELP);
        }
        Ok(Some(rest.to_owned()))
    }

    #[cfg(any(test, feature = "test-fixtures"))]
    #[path = "../../../test/server/astralia-core/unit/command/fixtures.rs"]
    mod fixtures;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum QuestAction {
        Start(u32),
        Sub(u32),
        Talk,
        Next,
        Stop,
        Status,
    }

    pub fn parse(text: &str) -> Result<Parsed, &'static str> {
        if text.len() > MAX_TEXT_BYTES {
            return Err(HELP);
        }
        #[cfg(any(test, feature = "test-fixtures"))]
        if let Some(fixture) = text.strip_prefix("fixture:") {
            return fixtures::select(fixture);
        }
        let mut words = text.split_whitespace();
        let verb = words.next().ok_or(HELP)?.trim_start_matches('/');
        if verb.eq_ignore_ascii_case("quest") {
            let arg = words.next().unwrap_or("status");
            if arg.eq_ignore_ascii_case("sub") {
                let id = words
                    .next()
                    .and_then(|v| v.parse::<u32>().ok())
                    .filter(|&id| id != 0)
                    .ok_or(HELP)?;
                if words.next().is_some() {
                    return Err(HELP);
                }
                return Ok(Parsed::Quest(QuestAction::Sub(id)));
            }
            if words.next().is_some() {
                return Err(HELP);
            }
            return Ok(Parsed::Quest(match arg.to_ascii_lowercase().as_str() {
                "status" => QuestAction::Status,
                "talk" => QuestAction::Talk,
                "next" => QuestAction::Next,
                "stop" => QuestAction::Stop,
                _ => QuestAction::Start(arg.parse::<u32>().ok().filter(|&v| v != 0).ok_or(HELP)?),
            }));
        }
        if verb.eq_ignore_ascii_case("give")
            && words
                .clone()
                .next()
                .is_some_and(|s| s.eq_ignore_ascii_case("set"))
        {
            words.next();
            let element = match words.next().unwrap_or("").to_ascii_lowercase().as_str() {
                "hydro" | "water" => Some(TravelerElement::Water),
                "pyro" | "fire" => Some(TravelerElement::Fire),
                "cryo" | "ice" => Some(TravelerElement::Ice),
                "electro" | "electric" => Some(TravelerElement::Electric),
                "dendro" | "grass" => Some(TravelerElement::Grass),
                "anemo" | "wind" => Some(TravelerElement::Wind),
                "geo" | "rock" => Some(TravelerElement::Rock),
                "cl" => None,
                _ => {
                    return Err(HELP);
                }
            };
            return if words.next().is_none() {
                Ok(Parsed::SetMonsterElement(element))
            } else {
                Err(HELP)
            };
        }
        if verb.eq_ignore_ascii_case("artifact") || verb.eq_ignore_ascii_case("art") {
            let slot = match words.next().unwrap_or("").to_ascii_lowercase().as_str() {
                "flower" | "花" | "1" => 1,
                "plume" | "羽" | "2" => 2,
                "sands" | "時計" | "3" => 3,
                "goblet" | "杯" | "4" => 4,
                "circlet" | "冠" | "5" => 5,
                _ => return Err(HELP),
            };
            let main = match words.next().unwrap_or("").to_ascii_lowercase().as_str() {
                "main" => true,
                "sub" => false,
                _ => return Err(HELP),
            };
            let prop_token = words.next().ok_or(HELP)?.to_lowercase();
            let prop = artifact_prop_alias(&prop_token, false).ok_or(HELP)?;
            let value = if main {
                None
            } else {
                let raw = words.next().ok_or(HELP)?;
                let n = raw.trim_end_matches('%').parse::<f32>().map_err(|_| HELP)?;
                if !n.is_finite() || n < 0.0 || !artifact_sub_prop(prop) {
                    return Err(HELP);
                }
                Some(if artifact_flat(prop) { n } else { n / 100.0 })
            };
            if words.next().is_some() {
                return Err(HELP);
            }
            return Ok(Parsed::Artifact {
                slot,
                main,
                prop,
                value,
            });
        }
        if verb.bytes().all(|b| b.is_ascii_digit()) && !verb.is_empty() {
            let set = verb.parse::<u32>().map_err(|_| HELP)?;
            if set == 0 {
                return Err(HELP);
            }
            let mut args = words;
            let first = args.next().ok_or(HELP)?;
            let slot = match first.to_ascii_lowercase().as_str() {
                "flower" | "花" | "1" => Some(1),
                "plume" | "羽" | "2" => Some(2),
                "sands" | "時計" | "砂" | "3" => Some(3),
                "goblet" | "杯" | "4" => Some(4),
                "circlet" | "冠" | "5" => Some(5),
                _ => None,
            };
            let main_token = if slot.is_some() || matches!(first, "all" | "全部" | "全て") {
                args.next().ok_or(HELP)?
            } else {
                first
            };
            if main_token.find(|c: char| c.is_ascii_digit()).is_some() {
                return Err(HELP);
            }
            let main_percent = main_token.ends_with(['%', '％']);
            let main_base = main_token.trim_end_matches(['%', '％']).to_lowercase();
            let main = artifact_prop_alias(main_base.as_str(), main_percent).ok_or(HELP)?;
            let mut subs = [(0u32, 0.0f32); 4];
            for slot in subs.iter_mut() {
                let token = args.next().ok_or(HELP)?;
                *slot = parse_artifact_sub(token).ok_or(HELP)?;
            }
            if args.next().is_some() {
                return Err(HELP);
            }
            for i in 0..4 {
                if subs[i].0 == main {
                    return Err(HELP);
                }
                for j in (i + 1)..4 {
                    if subs[i].0 == subs[j].0 {
                        return Err(HELP);
                    }
                }
            }
            return Ok(if let Some(slot) = slot {
                Parsed::ArtifactPiece {
                    set,
                    slot,
                    main,
                    subs,
                }
            } else {
                Parsed::ArtifactSet { set, main, subs }
            });
        }
        if verb.eq_ignore_ascii_case("cutscene") || verb.eq_ignore_ascii_case("video") {
            let video = verb.eq_ignore_ascii_case("video");
            let value = match words.next() {
                Some(value) => value,
                None if verb.eq_ignore_ascii_case("video") => "openingsequence_girl",
                None => return Err(HELP),
            };
            if words.next().is_some() {
                return Err(HELP);
            }
            if video && value.eq_ignore_ascii_case("openingsequence_girl") {
                return Ok(Parsed::Video { index: None });
            }
            let id = value.parse::<u32>().ok().filter(|id| *id > 0).ok_or(HELP)?;
            return Ok(if video {
                Parsed::Video { index: Some(id) }
            } else {
                Parsed::Cutscene { id }
            });
        }
        if verb.eq_ignore_ascii_case("aq") {
            let mode = words
                .next()
                .and_then(|v| v.parse::<u8>().ok())
                .ok_or(HELP)?;
            let option = words.next();
            if words.next().is_some() {
                return Err(HELP);
            }
            let finish = match (mode, option) {
                (4 | 5 | 6 | 12 | 13 | 123, None) => false,
                (6, Some(v)) if v.eq_ignore_ascii_case("fn") => true,
                (12, Some(v)) if v.eq_ignore_ascii_case("off") => true,
                _ => return Err(HELP),
            };
            return Ok(Parsed::Aq { mode, finish });
        }
        if verb.eq_ignore_ascii_case("cl") {
            return match (words.next(), words.next()) {
                (Some(kind), None)
                    if ["c", "w", "a", "i"]
                        .iter()
                        .any(|v| kind.eq_ignore_ascii_case(v)) =>
                {
                    Ok(Parsed::Clear {
                        kind: kind.chars().next().ok_or(HELP)?.to_ascii_lowercase(),
                    })
                }
                _ => Err(HELP),
            };
        }
        if verb.eq_ignore_ascii_case("rel") {
            return if words.next().is_none() {
                Ok(Parsed::ReloadAppearance)
            } else {
                Err(HELP)
            };
        }
        if verb.eq_ignore_ascii_case("st") {
            return match (words.next(), words.next()) {
                (Some(mode), None) if mode.eq_ignore_ascii_case("full") => Ok(Parsed::StaminaFull),
                (Some(mode), None) if mode.eq_ignore_ascii_case("on") => {
                    Ok(Parsed::StaminaConsumption(true))
                }
                (Some(mode), None) if mode.eq_ignore_ascii_case("off") => {
                    Ok(Parsed::StaminaConsumption(false))
                }
                _ => Err(HELP),
            };
        }
        if verb.eq_ignore_ascii_case("skc") || verb.eq_ignore_ascii_case("sk") {
            let mode = if verb.eq_ignore_ascii_case("skc") {
                words.next()
            } else if words
                .next()
                .is_some_and(|word| word.eq_ignore_ascii_case("con"))
            {
                words.next()
            } else {
                return Err(HELP);
            };
            return match (mode, words.next()) {
                (Some(value), None) if value.eq_ignore_ascii_case("on") => {
                    Ok(Parsed::SkillCooldown { enabled: true })
                }
                (Some(value), None) if value.eq_ignore_ascii_case("off") => {
                    Ok(Parsed::SkillCooldown { enabled: false })
                }
                _ => Err(HELP),
            };
        }
        if verb.eq_ignore_ascii_case("npc") {
            let argument = words.next().ok_or(HELP)?;
            if argument.eq_ignore_ascii_case("cl") {
                return if words.next().is_none() {
                    Ok(Parsed::NpcClear)
                } else {
                    Err(HELP)
                };
            }
            let index = if argument.eq_ignore_ascii_case("all") {
                0
            } else {
                argument
                    .parse::<usize>()
                    .ok()
                    .filter(|i| (1..=added_npc_ids().len()).contains(i))
                    .ok_or(HELP)?
            };
            return if words.next().is_none() {
                Ok(Parsed::Npc { index })
            } else {
                Err(HELP)
            };
        }
        if verb.eq_ignore_ascii_case("player") {
            let preset = words
                .next()
                .and_then(|s| s.parse::<u8>().ok())
                .filter(|v| (1..=4).contains(v))
                .ok_or(HELP)?;
            return if words.next().is_none() {
                Ok(Parsed::Player(preset))
            } else {
                Err(HELP)
            };
        }
        if verb.eq_ignore_ascii_case("uid") {
            let _ = parse_uid_watermark(text)?;
            return Ok(Parsed::UidWatermark);
        }
        if verb.eq_ignore_ascii_case("ornament") {
            let ornament = &crate::profile::current().ornament;
            let id = match words.next().ok_or(HELP)? {
                "off" => ornament.normal,
                "on" => ornament.special,
                raw => raw
                    .parse()
                    .ok()
                    .filter(|&id| ornament.contains(id))
                    .ok_or(HELP)?,
            };
            return if words.next().is_none() {
                Ok(Parsed::Ornament { id })
            } else {
                Err(HELP)
            };
        }
        if verb.eq_ignore_ascii_case("open") {
            return if words.next().and_then(|v| v.parse::<u32>().ok())
                == Some(crate::profile::current().ornament.item)
                && words.next().is_none()
            {
                Ok(Parsed::OpenOrnament)
            } else {
                Err(HELP)
            };
        }
        if verb.eq_ignore_ascii_case("spam") {
            return if words.next().is_none() {
                Ok(Parsed::Spam)
            } else {
                Err(HELP)
            };
        }
        if verb.eq_ignore_ascii_case("scr") {
            let preset = match words.next() {
                Some("1") => 1,
                Some("2") => 2,
                Some("3") => 3,
                Some("4") => 4,
                Some("5") => 5,
                _ => return Err(HELP),
            };
            return if words.next().is_none() {
                Ok(Parsed::ScreenPreset(preset))
            } else {
                Err(HELP)
            };
        }
        if verb.eq_ignore_ascii_case("pos") {
            return if words.next().is_none() {
                Ok(Parsed::Position)
            } else {
                Err(HELP)
            };
        }
        if verb.eq_ignore_ascii_case("status") {
            let Some(first) = words.next() else {
                return Ok(Parsed::Status(StatusRequest::Show));
            };
            if first.eq_ignore_ascii_case("cl") {
                return if words.next().is_none() {
                    Ok(Parsed::Status(StatusRequest::Clear))
                } else {
                    Err(HELP)
                };
            }
            if first.eq_ignore_ascii_case("ccc") {
                return if words.next().is_none() {
                    Ok(Parsed::Status(StatusRequest::Buffs))
                } else {
                    Err(HELP)
                };
            }
            let mut values = [(0u32, 0.0f32); MAX_STATUS_STATS];
            let mut len = 0u8;
            for token in std::iter::once(first).chain(words) {
                if len as usize >= MAX_STATUS_STATS {
                    return Err(HELP);
                }
                let (key, value) = parse_status_token(token).ok_or(HELP)?;
                if values[..len as usize].iter().any(|(k, _)| *k == key) {
                    return Err(HELP);
                }
                values[len as usize] = (key, value);
                len += 1;
            }
            return Ok(Parsed::Status(StatusRequest::Set(values, len)));
        }
        if verb.eq_ignore_ascii_case("give") {
            let target = words.next().ok_or(HELP)?;
            if target.eq_ignore_ascii_case("alli") {
                return if words.next().is_some_and(|w| w.eq_ignore_ascii_case("max"))
                    && words.next().is_none()
                {
                    Ok(Parsed::GiveItems)
                } else {
                    Err(HELP)
                };
            }
            if target.eq_ignore_ascii_case("alla") {
                return if words.next().is_some_and(|w| w.eq_ignore_ascii_case("max"))
                    && words.next().is_none()
                {
                    Ok(Parsed::GiveArtifacts)
                } else {
                    Err(HELP)
                };
            }
            if let Ok(id) = target.parse::<u32>() {
                if !words
                    .clone()
                    .any(|word| word.starts_with('r') || word.starts_with('R'))
                {
                    let count = match (words.next(), words.next()) {
                        (None, None) => 1,
                        (Some(word), None) => word
                            .strip_prefix('x')
                            .or_else(|| word.strip_prefix('X'))
                            .and_then(|value| value.parse::<u32>().ok())
                            .filter(|count| *count > 0)
                            .ok_or(HELP)?,
                        _ => return Err(HELP),
                    };
                    if id == 0 {
                        return Err(HELP);
                    }
                    return Ok(Parsed::GiveItem { id, count });
                }
            }
            if target.eq_ignore_ascii_case("allw") || target.parse::<u32>().is_ok() {
                let id = if target.eq_ignore_ascii_case("allw") {
                    None
                } else {
                    Some(target.parse().map_err(|_| HELP)?)
                };
                let mut refinement = 1;
                let mut count = 1;
                let mut maximum = false;
                let mut level = None;
                let mut seen_r = false;
                let mut seen_x = false;
                for word in words {
                    if let Some(value) = word.strip_prefix("lv").or_else(|| word.strip_prefix("LV"))
                    {
                        if id.is_none() || level.is_some() {
                            return Err(HELP);
                        }
                        level = Some(
                            value
                                .parse::<u16>()
                                .ok()
                                .filter(|v| (1..=90).contains(v))
                                .ok_or(HELP)?,
                        );
                    } else if word.eq_ignore_ascii_case("max") && id.is_none() && !seen_r {
                        maximum = true;
                        seen_r = true;
                    } else if let Some(r) =
                        word.strip_prefix('r').or_else(|| word.strip_prefix('R'))
                    {
                        if seen_r {
                            return Err(HELP);
                        }
                        refinement = r.parse::<u8>().ok().filter(|r| *r != 0).ok_or(HELP)?;
                        seen_r = true;
                    } else if let Some(x) =
                        word.strip_prefix('x').or_else(|| word.strip_prefix('X'))
                    {
                        if id.is_none() || seen_x {
                            return Err(HELP);
                        }
                        count = x
                            .parse::<u16>()
                            .ok()
                            .filter(|x| (1..=100).contains(x))
                            .ok_or(HELP)?;
                        seen_x = true;
                    } else {
                        return Err(HELP);
                    }
                }
                return Ok(Parsed::GiveWeapons {
                    level,
                    id,
                    maximum,
                    refinement,
                    count,
                });
            }
            let (give_target, option) = if target.starts_with('c') || target.starts_with('C') {
                if words.next().is_some() {
                    return Err(HELP);
                }
                (GiveTarget::ActiveCharacter, target)
            } else {
                let option = words.next().ok_or(HELP)?;
                if words.next().is_some() {
                    return Err(HELP);
                }
                let give_target = if target.eq_ignore_ascii_case("allc") {
                    GiveTarget::AllCharacters
                } else if target.eq_ignore_ascii_case("team") {
                    GiveTarget::CurrentTeam
                } else if target.eq_ignore_ascii_case("active") {
                    GiveTarget::ActiveCharacter
                } else {
                    return Err(HELP);
                };
                (give_target, option)
            };
            if give_target == GiveTarget::AllCharacters && option.eq_ignore_ascii_case("max") {
                return Ok(Parsed::Give {
                    target: give_target,
                    maximum: true,
                    constellation: 6,
                });
            }
            let c = option
                .strip_prefix('c')
                .or_else(|| option.strip_prefix('C'))
                .and_then(|v| v.parse::<u8>().ok())
                .filter(|v| *v <= 6)
                .ok_or(HELP)?;
            return Ok(Parsed::Give {
                target: give_target,
                maximum: false,
                constellation: c,
            });
        }
        if verb.eq_ignore_ascii_case("kill") {
            return match (words.next(), words.next()) {
                (None, None) => Ok(Parsed::Kill { all: false }),
                (Some(v), None) if v.eq_ignore_ascii_case("all") => Ok(Parsed::Kill { all: true }),
                _ => Err(HELP),
            };
        }
        if verb.eq_ignore_ascii_case("tp") || verb.eq_ignore_ascii_case("teleport") {
            let args: Vec<&str> = words.collect();
            if args.len() != 3 && args.len() != 4 {
                return Err(HELP);
            }
            let parse_coord = |s: &str| {
                s.parse::<f32>()
                    .ok()
                    .filter(|v| v.is_finite() && v.abs() <= crate::MAX_TRANSFORM_COMPONENT)
            };
            let x = parse_coord(args[0]).ok_or(HELP)?;
            let y = parse_coord(args[1]).ok_or(HELP)?;
            let z = parse_coord(args[2]).ok_or(HELP)?;
            let scene = if args.len() == 4 {
                let s = args[3].parse::<u32>().map_err(|_| HELP)?;
                if s == 0 {
                    return Err(HELP);
                }
                Some(s)
            } else {
                None
            };
            return Ok(Parsed::Teleport { x, y, z, scene });
        }
        if verb.eq_ignore_ascii_case("warp") {
            let value = words.next().ok_or(HELP)?;
            if words.next().is_some() {
                return Err(HELP);
            }
            let scene = if value.eq_ignore_ascii_case("dff") {
                crate::profile::current().aq.source.scene
            } else {
                value
                    .parse::<u32>()
                    .ok()
                    .filter(|scene| *scene != 0)
                    .ok_or(HELP)?
            };
            return Ok(Parsed::Warp { scene });
        }
        if verb.eq_ignore_ascii_case("er") || verb.eq_ignore_ascii_case("energy") {
            return match (words.next(), words.next()) {
                (Some(v), None) if v.eq_ignore_ascii_case("full") => Ok(Parsed::EnergyFull),
                (Some(v), None) if v.eq_ignore_ascii_case("on") => {
                    Ok(Parsed::Energy { enabled: true })
                }
                (Some(v), None) if v.eq_ignore_ascii_case("off") => {
                    Ok(Parsed::Energy { enabled: false })
                }
                _ => Err(HELP),
            };
        }
        if verb.eq_ignore_ascii_case("help") && words.next().is_none() {
            return Ok(Parsed::Help);
        }
        if verb.eq_ignore_ascii_case("dps") {
            let first = words.next().ok_or(HELP)?;
            let enemy = first.eq_ignore_ascii_case("enemy");
            let value = if enemy {
                words.next().ok_or(HELP)?
            } else {
                first
            };
            if words.next().is_some()
                || !(value.eq_ignore_ascii_case("on") || value.eq_ignore_ascii_case("off"))
            {
                return Err(HELP);
            }
            let enabled = value.eq_ignore_ascii_case("on");
            return Ok(Parsed::Training(if enemy {
                TrainingSetting::Enemy(enabled)
            } else {
                TrainingSetting::Hud(enabled)
            }));
        }
        if verb.eq_ignore_ascii_case("god") {
            return match (words.next(), words.next()) {
                (Some(v), None) if v.eq_ignore_ascii_case("on") => {
                    Ok(Parsed::GodMode { enabled: true })
                }
                (Some(v), None) if v.eq_ignore_ascii_case("off") => {
                    Ok(Parsed::GodMode { enabled: false })
                }
                _ => Err(HELP),
            };
        }
        if verb.eq_ignore_ascii_case("metatron") {
            let argument = words.next().ok_or(HELP)?;
            if argument.eq_ignore_ascii_case("start") {
                let phase = match words.next() {
                    None => 3,
                    Some(value) => value
                        .parse::<u8>()
                        .ok()
                        .filter(|&phase| phase == 3)
                        .ok_or(HELP)?,
                };
                if words.next().is_some() {
                    return Err(HELP);
                }
                return Ok(Parsed::MetatronStart { phase });
            }
            let attack_value = argument
                .parse::<u32>()
                .ok()
                .filter(|value| (1..=10_000_000).contains(value))
                .ok_or(HELP)?;
            if words.next().is_some() {
                return Err(HELP);
            }
            return Ok(Parsed::Metatron { attack_value });
        }
        if !verb.eq_ignore_ascii_case("spawn") {
            return Err(HELP);
        }
        let target = words.next().ok_or(HELP)?;
        if target.eq_ignore_ascii_case("god") || target.eq_ignore_ascii_case("allc") {
            return match (words.next(), words.next()) {
                (None, None) => Ok(Parsed::GodMode { enabled: true }),
                (Some(v), None) if v.eq_ignore_ascii_case("on") => {
                    Ok(Parsed::GodMode { enabled: true })
                }
                (Some(v), None) if v.eq_ignore_ascii_case("off") => {
                    Ok(Parsed::GodMode { enabled: false })
                }
                _ => Err(HELP),
            };
        }
        if target.eq_ignore_ascii_case("set") {
            let slot = words
                .next()
                .and_then(|s| s.parse::<u8>().ok())
                .filter(|s| (1..=5).contains(s))
                .ok_or(HELP)?;
            if words.next().is_some() {
                return Err(HELP);
            }
            return Ok(Parsed::SpawnSet(slot));
        }
        let target = if target.eq_ignore_ascii_case("random") {
            Target::Random
        } else {
            let id = target.parse::<u32>().map_err(|_| HELP)?;
            if id == 0 {
                return Err(HELP);
            }
            if (1..=5).contains(&id) {
                Target::Slot(id as u8)
            } else {
                Target::Id(id)
            }
        };
        if let Target::Slot(slot) = target {
            if words
                .clone()
                .next()
                .is_some_and(|word| word.eq_ignore_ascii_case("cl"))
            {
                words.next();
                if words.next().is_some() {
                    return Err(HELP);
                }
                return Ok(Parsed::SpawnSlotClear(slot));
            }
        }
        let (mut level, mut count) = (None, None);
        for word in words {
            if let Some(n) = word.strip_prefix("lv").or_else(|| word.strip_prefix("LV")) {
                if level.is_some() {
                    return Err(HELP);
                }
                let n = n.parse::<u16>().map_err(|_| HELP)?;
                if !(1..=MAX_LEVEL).contains(&n) {
                    return Err(HELP);
                }
                level = Some(n);
            } else if let Some(n) = word.strip_prefix('x').or_else(|| word.strip_prefix('X')) {
                if count.is_some() {
                    return Err(HELP);
                }
                let n = n.parse::<u8>().map_err(|_| HELP)?;
                if !(1..=MAX_COUNT).contains(&n) {
                    return Err(HELP);
                }
                count = Some(n);
            } else {
                return Err(HELP);
            }
        }
        Ok(Parsed::Spawn(Spawn {
            target,
            level: level.unwrap_or(1),
            count: count.unwrap_or(1),
        }))
    }

    #[cfg(test)]
    include!("../../../test/server/astralia-core/unit/command/mod.rs");
}

pub mod core {
    use std::time::Duration;
    use thiserror::Error;

    pub const MAX_TRANSFORM_COMPONENT: f32 = 100_000.0;

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct SessionKey {
        pub slot: u32,
        pub generation: u64,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct PlayerId(pub u32);

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Shard {
        pub id: usize,
        pub count: usize,
    }
    impl Shard {
        pub fn new(id: usize, count: usize) -> Option<Self> {
            if count == 0 || id >= count {
                return None;
            }
            Some(Self { id, count })
        }
        pub fn of_slot(slot: u32, count: usize) -> Option<Self> {
            if count == 0 {
                return None;
            }
            Some(Self {
                id: (slot as usize) % count,
                count,
            })
        }
        pub fn owns(&self, slot: u32) -> bool {
            (slot as usize) % self.count == self.id
        }
        pub fn local_index(&self, slot: u32) -> usize {
            (slot as usize) / self.count
        }
        pub fn global_slot(&self, local: usize) -> u32 {
            (local * self.count + self.id) as u32
        }
        pub fn local_capacity(&self, capacity: usize) -> usize {
            if self.id >= capacity {
                return 0;
            }
            ((capacity - 1 - self.id) / self.count) + 1
        }
        pub fn first_slot(&self) -> u32 {
            self.id as u32
        }
    }
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Vec3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    impl Vec3 {
        pub fn is_finite(self) -> bool {
            self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
        }
        pub fn within_bounds(self, bound: f32) -> bool {
            self.is_finite()
                && self.x.abs() <= bound
                && self.y.abs() <= bound
                && self.z.abs() <= bound
        }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Limits {
        pub max_sessions: usize,
        pub mailbox_items: usize,
        pub mailbox_bytes: usize,
        pub max_frame: usize,
        pub max_header: usize,
        pub idle_timeout: Duration,
    }
    impl Default for Limits {
        fn default() -> Self {
            Self {
                max_sessions: 256,
                mailbox_items: 1024,
                mailbox_bytes: 8 * 1024 * 1024,
                max_frame: 336 * 1024,
                max_header: 4096,
                idle_timeout: Duration::from_secs(30),
            }
        }
    }
    #[derive(Debug, Error, PartialEq, Eq)]
    pub enum ConfigError {
        #[error("")]
        InvalidLimits,
    }
    impl Limits {
        pub fn validate(self) -> Result<Self, ConfigError> {
            if self.max_sessions == 0
                || self.max_sessions > u32::MAX as usize
                || self.mailbox_items == 0
                || self.mailbox_bytes < self.max_frame
                || self.mailbox_bytes > u32::MAX as usize
                || self.max_frame < 12
                || self.max_header > u16::MAX as usize
                || self.idle_timeout.is_zero()
            {
                return Err(ConfigError::InvalidLimits);
            }
            Ok(self)
        }
    }
}

pub mod crypto {
    pub mod ec2b {
        use super::{KEY_BYTES, Mt64};
        pub const SEED_BYTES: usize = 2076;
        const XOR: [u8; 16] = [
            0xa2, 0x25, 0x25, 0x99, 0xb7, 0x62, 0xf4, 0x39, 0x28, 0xe1, 0xb7, 0x73, 0x91, 0x05,
            0x25, 0x87,
        ];
        const ROUNDS: [u8; 176] = [
            0x3c, 0x5e, 0xad, 0x0f, 0xd5, 0x09, 0x27, 0x3f, 0xb8, 0x70, 0x00, 0x9a, 0xcd, 0x30,
            0x1b, 0xeb, 0xb7, 0x04, 0x71, 0xd9, 0x39, 0x80, 0x21, 0x29, 0xb5, 0xcc, 0x7a, 0xb2,
            0xae, 0xb6, 0x75, 0x14, 0x63, 0x2a, 0x82, 0x34, 0x70, 0xa5, 0x40, 0xeb, 0xf9, 0x4e,
            0x95, 0x1c, 0x0a, 0xa4, 0xd0, 0xf6, 0x56, 0x1e, 0x0e, 0xe3, 0x7b, 0xbf, 0x0d, 0xc5,
            0xd3, 0x04, 0xf3, 0x43, 0xda, 0x76, 0x37, 0xdd, 0xad, 0xe9, 0xf6, 0x97, 0x54, 0xd2,
            0x56, 0xa2, 0x00, 0xbe, 0x96, 0xd0, 0x61, 0x4f, 0x8a, 0xbe, 0x5c, 0x32, 0x74, 0xc8,
            0xfd, 0x7f, 0x2c, 0xfc, 0x5d, 0x4e, 0xd0, 0x6b, 0x2a, 0x2b, 0xf8, 0xde, 0x12, 0x5b,
            0xa2, 0x58, 0x8c, 0x4e, 0x02, 0xe5, 0x3c, 0xa6, 0xdb, 0x02, 0xbf, 0xaa, 0xe5, 0x12,
            0xe0, 0xef, 0x09, 0x36, 0xf6, 0xa0, 0xe5, 0x60, 0xe1, 0x62, 0xe4, 0x54, 0x02, 0xa7,
            0xd1, 0x71, 0xc0, 0xf6, 0xe0, 0xff, 0xdd, 0x01, 0xba, 0xd5, 0x26, 0x94, 0x2d, 0x85,
            0xa3, 0x7d, 0xdf, 0x0f, 0x94, 0x2f, 0xd6, 0x39, 0xe6, 0xec, 0xca, 0x86, 0x73, 0xd5,
            0x66, 0x6a, 0x98, 0x92, 0x86, 0xce, 0x20, 0xb4, 0xf0, 0x4c, 0xaa, 0xdd, 0x5a, 0xd5,
            0x78, 0x2c, 0x81, 0xbe, 0xae, 0x3a, 0x31, 0x14,
        ];

        pub fn encode(key: &[u8; 16], data: &[u8; 2048]) -> [u8; SEED_BYTES] {
            let mut blob = [0; SEED_BYTES];
            blob[..4].copy_from_slice(b"Ec2b");
            blob[4..8].copy_from_slice(&16u32.to_le_bytes());
            blob[8..24].copy_from_slice(key);
            blob[24..28].copy_from_slice(&2048u32.to_le_bytes());
            blob[28..].copy_from_slice(data);
            blob
        }

        pub fn derive(blob: &[u8]) -> Result<[u8; KEY_BYTES], &'static str> {
            if blob.len() != SEED_BYTES
                || &blob[..4] != b"Ec2b"
                || blob[4..8] != 16u32.to_le_bytes()
                || blob[24..28] != 2048u32.to_le_bytes()
            {
                return Err("");
            }
            let mut key = [0; 16];
            key.copy_from_slice(&blob[8..24]);
            scramble(&mut key);
            for (b, x) in key.iter_mut().zip(XOR) {
                *b ^= x;
            }
            let mut lo = [0; 8];
            let mut hi = [0; 8];
            lo.copy_from_slice(&key[..8]);
            hi.copy_from_slice(&key[8..]);
            let mut seed =
                u64::from_le_bytes(lo) ^ u64::from_le_bytes(hi) ^ 0xceac_3b5a_8678_37ac ^ u64::MAX;
            for word in blob[28..].chunks_exact(8) {
                let mut bytes = [0; 8];
                bytes.copy_from_slice(word);
                seed ^= u64::from_le_bytes(bytes);
            }
            let mut rng = Mt64::new(seed);
            let mut pad = [0; KEY_BYTES];
            for word in pad.chunks_exact_mut(8) {
                word.copy_from_slice(&rng.next().to_le_bytes());
            }
            Ok(pad)
        }

        fn mul(mut a: u8, mut b: u8) -> u8 {
            let mut out = 0;
            for _ in 0..8 {
                if b & 1 != 0 {
                    out ^= a;
                }
                a = (a << 1) ^ if a & 0x80 != 0 { 0x1b } else { 0 };
                b >>= 1;
            }
            out
        }
        fn inverse_sbox() -> [u8; 256] {
            let mut inv = [0; 256];
            for x in 0..=255u8 {
                let mut y = 1;
                let mut base = x;
                let mut exponent = 254;
                while exponent > 0 {
                    if exponent & 1 != 0 {
                        y = mul(y, base);
                    }
                    base = mul(base, base);
                    exponent >>= 1;
                }
                if x == 0 {
                    y = 0;
                }
                let s = y
                    ^ y.rotate_left(1)
                    ^ y.rotate_left(2)
                    ^ y.rotate_left(3)
                    ^ y.rotate_left(4)
                    ^ 0x63;
                inv[s as usize] = x;
            }
            inv
        }
        fn scramble(state: &mut [u8; 16]) {
            let inv = inverse_sbox();
            let shifts = [0, 13, 10, 7, 4, 1, 14, 11, 8, 5, 2, 15, 12, 9, 6, 3];
            for (b, k) in state.iter_mut().zip(&ROUNDS[..16]) {
                *b ^= k;
            }
            for round in 1..=10 {
                let old = *state;
                for i in 0..16 {
                    state[i] = inv[old[shifts[i]] as usize];
                }
                if round != 10 {
                    for col in state.chunks_exact_mut(4) {
                        let a = [col[0], col[1], col[2], col[3]];
                        for i in 0..4 {
                            col[i] = mul(a[i], 14)
                                ^ mul(a[(i + 1) % 4], 11)
                                ^ mul(a[(i + 2) % 4], 13)
                                ^ mul(a[(i + 3) % 4], 9);
                        }
                    }
                }
                for (b, k) in state.iter_mut().zip(&ROUNDS[round * 16..(round + 1) * 16]) {
                    *b ^= k;
                }
            }
        }

        #[cfg(test)]
        include!("../../../test/server/astralia-core/unit/crypto/ec2b.rs");
    }

    pub const KEY_BYTES: usize = 4096;
    const STATE_WORDS: usize = 312;
    const MIDDLE: usize = 156;
    const MATRIX: u64 = 0xb502_6f5a_a966_19e9;
    const UPPER: u64 = 0xffff_ffff_8000_0000;
    const LOWER: u64 = 0x7fff_ffff;

    struct Mt64 {
        state: [u64; STATE_WORDS],
        index: usize,
    }
    impl Mt64 {
        fn new(seed: u64) -> Self {
            let mut state = [0; STATE_WORDS];
            state[0] = seed;
            for i in 1..STATE_WORDS {
                state[i] = 6_364_136_223_846_793_005u64
                    .wrapping_mul(state[i - 1] ^ (state[i - 1] >> 62))
                    .wrapping_add(i as u64);
            }
            Self {
                state,
                index: STATE_WORDS,
            }
        }
        fn next(&mut self) -> u64 {
            if self.index == STATE_WORDS {
                for i in 0..STATE_WORDS {
                    let x = (self.state[i] & UPPER) | (self.state[(i + 1) % STATE_WORDS] & LOWER);
                    self.state[i] = self.state[(i + MIDDLE) % STATE_WORDS]
                        ^ (x >> 1)
                        ^ if x & 1 != 0 { MATRIX } else { 0 };
                }
                self.index = 0;
            }
            let mut x = self.state[self.index];
            self.index += 1;
            x ^= (x >> 29) & 0x5555_5555_5555_5555;
            x ^= (x << 17) & 0x71d6_7fff_eda6_0000;
            x ^= (x << 37) & 0xfff7_eee0_0000_0000;
            x ^= x >> 43;
            x
        }
    }
    pub fn key_from_seed(seed: u64) -> [u8; KEY_BYTES] {
        let mut first = Mt64::new(seed);
        let mut rng = Mt64::new(first.next());
        rng.next();
        let mut key = [0; KEY_BYTES];
        for block in key.chunks_exact_mut(8) {
            block.copy_from_slice(&rng.next().to_be_bytes());
        }
        key
    }
    pub fn xor_in_place(data: &mut [u8], key: &[u8; KEY_BYTES]) {
        for (i, b) in data.iter_mut().enumerate() {
            *b ^= key[i % KEY_BYTES];
        }
    }
    pub struct WireKey(pub(crate) Box<[u8; KEY_BYTES]>);
    impl WireKey {
        pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
            if bytes.len() != KEY_BYTES {
                return None;
            }
            let mut key = Self(Box::new([0; KEY_BYTES]));
            key.0.copy_from_slice(bytes);
            Some(key)
        }
        pub fn new(bytes: [u8; KEY_BYTES]) -> Self {
            Self(Box::new(bytes))
        }
        pub fn as_bytes(&self) -> &[u8; KEY_BYTES] {
            &self.0
        }
    }
    impl std::fmt::Debug for WireKey {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("WireKey([REDACTED])")
        }
    }
    impl Drop for WireKey {
        fn drop(&mut self) {
            zeroize::Zeroize::zeroize(&mut *self.0);
        }
    }

    #[cfg(test)]
    include!("../../../test/server/astralia-core/unit/crypto/mod.rs");
}

pub mod distribution {
    use std::{
        fs::File,
        io::{self, Read},
        path::{Path, PathBuf},
    };
    #[cfg(feature = "protected-distribution")]
    mod protected {
        use super::*;
        use openssl::{
            hash::MessageDigest,
            md::Md,
            pkey::{Id, PKey},
            pkey_ctx::PkeyCtx,
            sign::{Signer, Verifier},
            symm::{Cipher, Crypter, Mode},
        };
        use std::{
            collections::{BTreeMap, BTreeSet},
            ops::Range,
            sync::OnceLock,
        };
        use zeroize::Zeroizing;

        const LEGACY: &[u8; 128] = include_bytes!(env!("ASTRALIA_DISTRIBUTION_KEY_FILE"));
        const RUNTIME: &[u8; 128] = include_bytes!(env!("ASTRALIA_RUNTIME_KEY_FILE"));
        static ASSETS: OnceLock<&'static [u8; 128]> = OnceLock::new();

        pub fn install_resource_key(key: &'static [u8; 128]) -> io::Result<()> {
            if key[..96] == [0; 96] {
                return Err(invalid());
            }
            ASSETS.set(key).map_err(|_| invalid())
        }
        const MAGIC: &[u8; 8] = b"ASTRAGM2";
        const OVERHEAD: u64 = 3 * (8 + 12 + 16) + 1;
        const ENVELOPE: usize = 32 + OVERHEAD as usize - MAGIC.len();
        const MAX_INDEX: u64 = 8 * 1024 * 1024;

        fn derive<const N: usize>(
            key: &[u8],
            salt: &[u8],
            name: &str,
        ) -> io::Result<Zeroizing<[u8; N]>> {
            let mut ctx = PkeyCtx::new_id(Id::HKDF)?;
            ctx.derive_init()?;
            ctx.set_hkdf_md(Md::sha256())?;
            ctx.set_hkdf_salt(salt)?;
            ctx.set_hkdf_key(key)?;
            ctx.add_hkdf_info(name.as_bytes())?;
            let mut out = Zeroizing::new([0; N]);
            if ctx.derive(Some(&mut out[..]))? != N {
                return Err(invalid());
            }
            Ok(out)
        }

        fn decode(data: Vec<u8>, keys: &[u8], name: &str, limit: u64) -> io::Result<Vec<u8>> {
            let mut data = Zeroizing::new(data);
            if data.len() as u64 > limit.saturating_add(OVERHEAD) {
                return Err(invalid());
            }
            for layer in (0..3).rev() {
                if data.len() <= 36 || !data.starts_with(MAGIC) {
                    return Err(invalid());
                }
                let mut aad = Zeroizing::new(Vec::with_capacity(9 + name.len()));
                aad.extend_from_slice(MAGIC);
                aad.push(layer as u8);
                aad.extend_from_slice(name.as_bytes());
                let (body, tag) = data.split_at(data.len() - 16);
                let cipher = Cipher::aes_256_gcm();
                let mut ctx = Crypter::new(
                    cipher,
                    Mode::Decrypt,
                    &keys[layer * 32..layer * 32 + 32],
                    Some(&body[8..20]),
                )?;
                ctx.aad_update(&aad)?;
                ctx.set_tag(tag)?;
                let mut out = Zeroizing::new(vec![0; body.len() - 20 + cipher.block_size()]);
                let n = ctx.update(&body[20..], &mut out)?;
                let total = n + ctx.finalize(&mut out[n..]).map_err(|_| invalid())?;
                if total != body.len() - 20 {
                    return Err(invalid());
                }
                out.truncate(total);
                data = out;
            }
            match data.split_first() {
                Some((0, raw)) if raw.len() as u64 <= limit => Ok(raw.to_vec()),
                Some((1, compressed)) => inflate(compressed, limit as usize),
                _ => Err(invalid()),
            }
        }

        fn inflate(mut input: &[u8], limit: usize) -> io::Result<Vec<u8>> {
            use miniz_oxide::inflate::{
                TINFLStatus,
                core::{DecompressorOxide, decompress, inflate_flags},
            };
            let flags = inflate_flags::TINFL_FLAG_PARSE_ZLIB_HEADER
                | inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF;
            let mut decoder = Box::<DecompressorOxide>::default();
            let mut buf =
                ResourceBytes::new(vec![0; input.len().saturating_mul(2).max(1).min(limit)]);
            let mut used = 0;
            loop {
                let (status, consumed, written) =
                    decompress(&mut decoder, input, &mut buf, used, flags);
                input = input.get(consumed..).ok_or_else(invalid)?;
                used += written;
                match status {
                    TINFLStatus::Done if input.is_empty() => {
                        buf.truncate(used);
                        return Ok(std::mem::take(&mut *buf));
                    }
                    TINFLStatus::HasMoreOutput if buf.len() < limit => {
                        let len = buf.len().saturating_mul(2).min(limit);
                        let mut larger = ResourceBytes::new(vec![0; len]);
                        larger[..used].copy_from_slice(&buf[..used]);
                        buf = larger;
                    }
                    _ => return Err(invalid()),
                }
            }
        }

        fn unpack(data: &[u8], salt: &[u8], path: &str, limit: u64) -> io::Result<Vec<u8>> {
            let (wrapped, data) = data.split_at_checked(ENVELOPE).ok_or_else(invalid)?;
            if data.len() as u64 > limit.saturating_add(OVERHEAD - 8) {
                return Err(invalid());
            }
            let name = Zeroizing::new(format!("Astralia/pack/v4/data/{path}"));
            let keys = {
                let wrap = Zeroizing::new(format!("Astralia/pack/v4/key/{path}"));
                let root = &ASSETS.get().ok_or_else(invalid)?[..96];
                let wrapping = derive::<96>(root, salt, &wrap)?;
                let secret = ResourceBytes::new(decode(
                    [&MAGIC[..], wrapped].concat(),
                    &wrapping[..],
                    &wrap,
                    32,
                )?);
                if secret.len() != 32 {
                    return Err(invalid());
                }
                derive::<96>(&secret, salt, &name)?
            };
            decode([&MAGIC[..], data].concat(), &keys[..], &name, limit)
        }

        type LookupId = [u8; 32];
        struct LookupKey(Zeroizing<[u8; 32]>);
        impl LookupKey {
            fn random() -> io::Result<Self> {
                let mut bytes = Zeroizing::new([0; 32]);
                openssl::rand::rand_bytes(&mut bytes[..])?;
                Ok(Self(bytes))
            }
            fn id(&self, name: &str) -> io::Result<LookupId> {
                let key = PKey::hmac(&self.0[..])?;
                let mut signer = Signer::new(MessageDigest::sha256(), &key)?;
                signer.update(b"Astralia/index/v1\0")?;
                signer.update(name.as_bytes())?;
                let mut result = [0; 32];
                if signer.sign(&mut result)? != result.len() {
                    return Err(invalid());
                }
                Ok(result)
            }
        }

        struct Pack {
            data: Vec<u8>,
            index: Range<usize>,
            lookup: LookupKey,
            entries: BTreeMap<LookupId, Range<usize>>,
            directories: BTreeSet<LookupId>,
        }

        fn take<'a>(cursor: &mut &'a [u8], n: usize) -> io::Result<&'a [u8]> {
            let (value, rest) = cursor.split_at_checked(n).ok_or_else(invalid)?;
            *cursor = rest;
            Ok(value)
        }
        fn length(cursor: &mut &[u8]) -> io::Result<usize> {
            Ok(u32::from_le_bytes(take(cursor, 4)?.try_into().map_err(|_| invalid())?) as usize)
        }

        impl Pack {
            fn load() -> io::Result<Self> {
                let exe = std::env::current_exe()?;
                let root = exe.parent().and_then(Path::parent).ok_or_else(invalid)?;
                let data = bounded(&root.join("resources.aspack"), 512 * 1024 * 1024)?;
                const BLOCK: usize = 1024 * 1024;
                if data.len() < BLOCK || data.len() % BLOCK != 0 || !data.starts_with(b"ASTRAPK4") {
                    return Err(invalid());
                }
                let signed = data.len() - 64;
                let key = PKey::public_key_from_raw_bytes(
                    &ASSETS.get().ok_or_else(invalid)?[96..],
                    Id::ED25519,
                )?;
                if !Verifier::new_without_digest(&key)?
                    .verify_oneshot(&data[signed..], &data[..signed])?
                {
                    return Err(invalid());
                }
                let mut body = &data[40..signed];
                let size = length(&mut body)?;
                let table = 44..44 + size;
                let index = Zeroizing::new(unpack(
                    take(&mut body, size)?,
                    &data[8..40],
                    "@index",
                    MAX_INDEX,
                )?);
                let mut cursor = index.as_slice();
                let padding = length(&mut cursor)?;
                if padding >= BLOCK {
                    return Err(invalid());
                }
                let lookup = LookupKey::random()?;
                let mut entries = BTreeMap::new();
                let mut directories = BTreeSet::new();
                while !cursor.is_empty() {
                    let n = length(&mut cursor)?;
                    if !(1..=4096).contains(&n) || entries.len() >= 65536 {
                        return Err(invalid());
                    }
                    let name = std::str::from_utf8(take(&mut cursor, n)?).map_err(|_| invalid())?;
                    if name.contains(['\0', '\\', ':'])
                        || name.split('/').any(|p| matches!(p, "" | "." | ".."))
                        || !matches!(
                            name.split('/').next(),
                            Some("server" | "protocol-profile" | "keys")
                        )
                    {
                        return Err(invalid());
                    }
                    for (pos, _) in name.match_indices('/') {
                        directories.insert(lookup.id(&name[..pos])?);
                    }
                    let len = length(&mut cursor)?;
                    let offset = signed - body.len();
                    take(&mut body, len)?;
                    if len < ENVELOPE + OVERHEAD as usize - 8
                        || entries
                            .insert(lookup.id(name)?, offset..offset + len)
                            .is_some()
                    {
                        return Err(invalid());
                    }
                }
                if body.len() != padding
                    || !entries.contains_key(&lookup.id("protocol-profile/manifest.json")?)
                {
                    return Err(invalid());
                }
                Ok(Self {
                    data,
                    entries,
                    index: table,
                    lookup,
                    directories,
                })
            }
        }

        fn pack() -> io::Result<&'static Pack> {
            static PACK: OnceLock<Result<Pack, ()>> = OnceLock::new();
            PACK.get_or_init(|| Pack::load().map_err(|_| ()))
                .as_ref()
                .map_err(|_| invalid())
        }

        fn logical(path: &Path) -> io::Result<Zeroizing<String>> {
            let mut parts = Vec::new();
            for part in path.components() {
                let part = part.as_os_str().to_str().ok_or_else(invalid)?;
                if matches!(part, "keys" | "protocol-profile" | "server") {
                    parts.clear();
                } else if part == ".." || parts.is_empty() {
                    parts.clear();
                    continue;
                }
                parts.push(part);
            }
            if parts.is_empty() {
                return Err(invalid());
            }
            Ok(Zeroizing::new(parts.join("/")))
        }

        pub fn read(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
            let pack = pack()?;
            let name = logical(path)?;
            let range = pack
                .entries
                .get(&pack.lookup.id(&name)?)
                .ok_or(io::ErrorKind::NotFound)?;
            unpack(&pack.data[range.clone()], &pack.data[8..40], &name, limit)
        }

        pub fn try_exists(path: &Path) -> io::Result<bool> {
            let pack = pack()?;
            Ok(pack.entries.contains_key(&pack.lookup.id(&logical(path)?)?))
        }
        pub fn is_file(path: &Path) -> bool {
            try_exists(path).unwrap_or(false)
        }
        pub fn is_dir(path: &Path) -> bool {
            let (Ok(pack), Ok(name)) = (pack(), logical(path)) else {
                return false;
            };
            pack.lookup
                .id(&name)
                .is_ok_and(|id| pack.directories.contains(&id))
        }
        pub fn files_in(path: &Path) -> io::Result<Vec<PathBuf>> {
            let pack = pack()?;
            let prefix = Zeroizing::new(format!("{}/", logical(path)?.as_str()));
            let index = Zeroizing::new(unpack(
                &pack.data[pack.index.clone()],
                &pack.data[8..40],
                "@index",
                MAX_INDEX,
            )?);
            let mut cursor = index.as_slice();
            length(&mut cursor)?;
            let mut result = Vec::new();
            while !cursor.is_empty() {
                let n = length(&mut cursor)?;
                let entry = std::str::from_utf8(take(&mut cursor, n)?).map_err(|_| invalid())?;
                length(&mut cursor)?;
                if let Some(name) = entry.strip_prefix(prefix.as_str())
                    && !name.contains('/')
                {
                    result.push(path.join(name));
                }
            }
            Ok(result)
        }

        pub fn read_config(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
            pack()?;
            let data = bounded(path, limit.saturating_add(40 + OVERHEAD + 4099))?;
            let filename = path
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(invalid)?;
            if data.starts_with(b"ASTRACF3") && data.len() >= 40 {
                let name = format!("Astralia/config/v3/{filename}");
                let keys = derive::<96>(&RUNTIME[..96], &data[8..40], &name)?;
                let padded = Zeroizing::new(decode(
                    data[40..].to_vec(),
                    &keys[..],
                    &name,
                    limit.saturating_add(4099),
                )?);
                let mut cursor = padded.as_slice();
                let size = length(&mut cursor)?;
                let text = take(&mut cursor, size)?;
                if size as u64 > limit || padded.len() % 4096 != 0 || cursor.len() >= 4096 {
                    return Err(invalid());
                }
                Ok(text.to_vec())
            } else if data.starts_with(b"ASTRACF2") && data.len() >= 40 {
                let name = format!("Astralia/config/v2/{filename}");
                let keys = derive::<96>(&RUNTIME[..96], &data[8..40], &name)?;
                decode(data[40..].to_vec(), &keys[..], &name, limit)
            } else if data.starts_with(MAGIC) {
                decode(data, LEGACY, filename, limit)
            } else if data.len() as u64 <= limit && filename == "game.json" {
                Ok(data)
            } else {
                Err(invalid())
            }
        }

        pub fn database_key(existing: Option<&[u8; 16]>) -> io::Result<Zeroizing<String>> {
            use std::fmt::Write;
            let mut salt = [0; 16];
            if let Some(header) = existing {
                salt = *header;
            } else {
                salt[..4].copy_from_slice(b"ASD2");
                openssl::rand::rand_bytes(&mut salt[4..])?;
            }
            let mut raw = Zeroizing::new(String::with_capacity(99));
            raw.push_str("x'");
            if salt.starts_with(b"ASD2") {
                let key = derive::<32>(&RUNTIME[96..], &salt, "Astralia/db/v2")?;
                for byte in key.iter().chain(&salt) {
                    let _ = write!(raw, "{byte:02x}");
                }
            } else {
                for byte in &LEGACY[96..] {
                    let _ = write!(raw, "{byte:02x}");
                }
            }
            raw.push('\'');
            Ok(raw)
        }

        #[cfg(test)]
        include!("../../../test/server/astralia-core/unit/distribution/protected.rs");
    }

    fn invalid() -> io::Error {
        io::Error::new(io::ErrorKind::InvalidData, "")
    }

    pub type ResourceBytes = zeroize::Zeroizing<Vec<u8>>;
    pub fn read_scoped(path: &Path, limit: u64) -> io::Result<ResourceBytes> {
        read(path, limit).map(ResourceBytes::new)
    }

    pub fn with_text<T>(path: &Path, limit: u64, parse: impl FnOnce(&str) -> T) -> io::Result<T> {
        let source = read_scoped(path, limit)?;
        Ok(parse(std::str::from_utf8(&source).map_err(|_| invalid())?))
    }

    fn bounded(path: &Path, max: u64) -> io::Result<Vec<u8>> {
        let file = File::open(path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() || metadata.len() > max {
            return Err(invalid());
        }
        let mut data = Vec::with_capacity(metadata.len() as usize);
        file.take(max.saturating_add(1)).read_to_end(&mut data)?;
        if data.len() as u64 > max {
            return Err(invalid());
        }
        Ok(data)
    }

    #[cfg(not(feature = "protected-distribution"))]
    pub use bounded_read::{files_in, is_dir, is_file, read, read_config, try_exists};
    #[cfg(feature = "protected-distribution")]
    pub use protected::{
        database_key, files_in, install_resource_key, is_dir, is_file, read, read_config,
        try_exists,
    };

    #[cfg(not(feature = "protected-distribution"))]
    mod bounded_read {
        use super::*;
        pub fn read(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
            bounded(path, limit)
        }
        pub use read as read_config;
        pub fn is_dir(path: &Path) -> bool {
            path.is_dir()
        }
        pub fn is_file(path: &Path) -> bool {
            path.is_file()
        }
        pub fn try_exists(path: &Path) -> io::Result<bool> {
            path.try_exists()
        }
        pub fn files_in(path: &Path) -> io::Result<Vec<PathBuf>> {
            std::fs::read_dir(path)?
                .map(|entry| entry.map(|item| item.path()))
                .collect()
        }
    }
}

pub mod domain {
    use crate::{PlayerId, Vec3};
    pub mod map_pins {
        use crate::Vec3;

        const MAX_PINS: usize = 250;

        #[derive(Debug, Clone, PartialEq)]
        pub struct MapPin {
            pub scene: u32,
            pub layer: u32,
            pub position: Vec3,
            pub name: String,
            pub icon: i32,
            pub source: i32,
            pub monster: u32,
            pub quest: u32,
        }

        pub enum PinEdit {
            Add(MapPin),
            Replace { previous: MapPin, pin: MapPin },
            Remove(MapPin),
        }

        fn same_location(a: &MapPin, b: &MapPin) -> bool {
            a.scene == b.scene
                && a.layer == b.layer
                && (a.position.x - b.position.x).abs() < 1.
                && (a.position.z - b.position.z).abs() < 1.
        }

        pub fn edit(pins: &mut Vec<MapPin>, edit: PinEdit) -> bool {
            match edit {
                PinEdit::Add(pin) => {
                    if let Some(existing) = pins
                        .iter_mut()
                        .find(|existing| same_location(existing, &pin))
                    {
                        *existing = pin;
                        true
                    } else if pins.len() < MAX_PINS {
                        pins.push(pin);
                        true
                    } else {
                        false
                    }
                }
                PinEdit::Replace { previous, pin } => {
                    let Some(index) = pins
                        .iter()
                        .position(|existing| same_location(existing, &previous))
                    else {
                        return false;
                    };
                    if pins
                        .iter()
                        .enumerate()
                        .any(|(i, existing)| i != index && same_location(existing, &pin))
                    {
                        return false;
                    }
                    pins[index] = pin;
                    true
                }
                PinEdit::Remove(pin) => {
                    pins.retain(|existing| !same_location(existing, &pin));
                    true
                }
            }
        }
    }

    pub mod aq {
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
        pub struct AqState {
            pub stage: u8,
            pub holy_soil: u8,
            pub cleanup: bool,
        }

        impl AqState {
            pub fn valid(self) -> bool {
                self.stage <= 4 && self.holy_soil <= 2
            }
            pub fn configured(self) -> bool {
                self != Self::default()
            }
            pub fn quests(self) -> Vec<(u32, u32)> {
                let active = self.stage > 0;
                let cleanup = active || self.cleanup;
                let soil = self.holy_soil > 0;
                let states = [
                    (active, active),
                    (active, self.stage >= 2),
                    (active, self.stage >= 2),
                    (active, self.stage >= 3),
                    (active, self.stage >= 3),
                    (active, self.stage >= 3),
                    (cleanup, self.stage >= 4 || self.cleanup),
                    (active, self.stage >= 4),
                    (soil, soil),
                    (soil, self.holy_soil == 2),
                    (cleanup, self.cleanup),
                    (cleanup, self.cleanup),
                ];
                crate::profile::current()
                    .aq
                    .quests
                    .into_iter()
                    .zip(states)
                    .filter_map(|(id, (show, done))| show.then_some((id, if done { 3 } else { 0 })))
                    .collect()
            }
            pub fn globals(self) -> Vec<(u32, i32)> {
                let [start, phase, end] = crate::profile::current().aq.globals;
                vec![
                    (start, i32::from(self.stage > 0)),
                    (phase, i32::from(self.stage.min(3))),
                    (end, i32::from(self.stage >= 4)),
                ]
            }
            pub fn tags(self, scene: u32, baseline: &[u32]) -> Vec<u32> {
                let aq = &crate::profile::current().aq;
                let mut tags = baseline.to_vec();
                if self.stage > 0 && scene == aq.source.scene {
                    let [base, active, standard] = aq.source.tags;
                    tags.retain(|id| !aq.source.tags.contains(id));
                    tags.push(if self.stage == 2 { active } else { base });
                    if self.stage >= 2 {
                        tags.push(standard);
                    }
                } else if self.stage > 0 && scene == aq.mirror.scene {
                    let [base, active, standard] = aq.mirror.tags;
                    tags.retain(|id| !aq.mirror.tags.contains(id));
                    tags.push(if self.stage >= 3 { base } else { active });
                    tags.push(standard);
                }
                tags.sort_unstable();
                tags.dedup();
                tags
            }
            pub fn map_areas(self) -> Vec<(u32, u32)> {
                let aq = &crate::profile::current().aq;
                let mut areas = Vec::new();
                if self.stage > 0 {
                    for &(id, active, removed) in &aq.areas {
                        let enabled = if self.stage >= 3 {
                            removed
                        } else {
                            self.stage == 2 && active
                        };
                        areas.push((id, u32::from(enabled)));
                    }
                }
                if self.cleanup {
                    areas.extend_from_slice(&aq.cleanup);
                }
                areas
            }
            pub fn group_suites(self) -> Vec<(u32, u32)> {
                if self.stage >= 2 {
                    crate::profile::current().aq.groups.clone()
                } else {
                    vec![]
                }
            }
        }

        #[cfg(test)]
        include!("../../../test/server/astralia-core/unit/domain/aq.rs");
    }

    mod metatron {
        use crate::Vec3;

        pub fn metatron_rip_space_arrival() -> Vec3 {
            let [x, y, z] = crate::profile::current().arena.rip;
            Vec3 { x, y, z }
        }
        pub fn metatron_space_stage_arrival() -> Vec3 {
            let [x, y, z] = crate::profile::current().arena.stage;
            Vec3 { x, y, z }
        }
        pub fn metatron_space_center() -> Vec3 {
            let arena = &crate::profile::current().arena;
            let [x, _, z] = arena.camera;
            let y = arena.stage[1];
            Vec3 { x, y, z }
        }
        pub const METATRON_TRIAL_TRANSFER_POINT: u32 = u32::MAX - 2;
    }

    pub use metatron::*;
    pub const MAX_WORLD_ENEMIES: usize = 300;
    pub const FIRST_FIXED_PLACEMENT_INSTANCE: u32 = 0x00C0_0000;
    pub const FIRST_FIELD_DROP_INSTANCE: u32 = 0x00B0_0000;
    pub const MAX_FIELD_DROPS: usize = 4096;
    pub const FIELD_DROP_INSTANCE_COUNT: u32 =
        FIRST_FIXED_PLACEMENT_INSTANCE - FIRST_FIELD_DROP_INSTANCE;

    pub fn is_field_drop_instance(instance: u32) -> bool {
        (FIRST_FIELD_DROP_INSTANCE..FIRST_FIXED_PLACEMENT_INSTANCE).contains(&instance)
    }
    pub const MAX_OPENED_FIELD_CHESTS: usize = 65536;
    pub const MAX_WORLD_GADGETS: usize = 32;
    pub const MAX_WORLD_ORE_DROPS: usize = 256;
    pub const STYGIAN_BATTLE_SECONDS: u32 = 120;
    pub const MAX_GRANTED_WEAPONS: usize = 800;
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct EquippedItem {
        pub avatar: u32,
        pub slot: u32,
        pub item: u32,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct WeaponInstance {
        pub level: u16,
        pub serial: u32,
        pub id: u32,
        pub refinement: u8,
        pub maximum: bool,
    }
    impl WeaponInstance {
        const EQUIPMENT_BIT: u32 = 1 << 31;

        pub fn equipment_key(&self) -> u32 {
            Self::EQUIPMENT_BIT | self.serial
        }

        pub fn serial_from_equipment_key(key: u32) -> Option<u32> {
            (key & Self::EQUIPMENT_BIT != 0).then_some(key & !Self::EQUIPMENT_BIT)
        }
    }
    pub const CHAT_BOT_UID: u32 = 99;
    pub const CHAT_BOT_NAME: &str = "";
    pub const CHAT_BOT_SIGNATURE: &str = "";
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct TransferPoint {
        pub scene: u32,
        pub point: u32,
        pub position: Vec3,
        pub rotation: Vec3,
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct ChatMessage {
        pub from_player: bool,
        pub sequence: u32,
        pub text: String,
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct SpawnedMonster {
        pub entity_id: u32,
        pub monster_id: u32,
        pub level: u16,
        pub position: Vec3,
        pub stats: [f32; 3],
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct MonsterDefeat {
        pub monster: SpawnedMonster,
        pub avatar: Option<u32>,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct MonsterDeathGadget {
        pub born_type: u32,
        pub camp_id: u32,
        pub camp_target_type: u32,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct TrainingTarget {
        pub scene: u32,
        pub monster: u32,
        pub level: u16,
        pub position: Vec3,
        pub rotation: Vec3,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct TrainingSnapshot {
        pub scene: u32,
        pub target: u32,
        pub active: bool,
        pub elapsed_ms: u64,
        pub damage: f64,
        pub hits: u64,
        pub max_hit: f32,
        pub recent_dps: f64,
        pub peak_second: f64,
        pub contributors: [TrainingContributor; 5],
    }

    #[derive(Debug, Clone, Copy, Default, PartialEq)]
    pub struct TrainingContributor {
        pub entity: u32,
        pub damage: f64,
        pub hits: u64,
        pub critical: u64,
        pub reactions: [u32; TrainingReaction::COUNT],
    }

    #[derive(Debug, Clone, Copy)]
    pub enum TrainingReaction {
        Vaporize,
        Melt,
        Aggravate,
        Spread,
        Burning,
        Overload,
        Superconduct,
        Shatter,
        Swirl,
        ElectroCharged,
        Hyperbloom,
        Bloom,
        Burgeon,
        Lunar,
        Stellar,
    }

    impl TrainingReaction {
        pub const COUNT: usize = Self::Stellar as usize + 1;

        pub fn from_evidence(hit: CombatHitEvidence) -> Option<Self> {
            use CombatHitKind as Kind;
            use CombatTransformativeReaction as Transformative;
            if let Some(kind) = hit.amplifying_reaction {
                return Some(match kind {
                    CombatAmplifyingReaction::Vaporize => Self::Vaporize,
                    CombatAmplifyingReaction::Melt => Self::Melt,
                });
            }
            if let Some(kind) = hit.additive_reaction {
                return Some(match kind {
                    CombatAdditiveReaction::Aggravate => Self::Aggravate,
                    CombatAdditiveReaction::Spread => Self::Spread,
                });
            }
            Some(match hit.kind? {
                Kind::ScopedReaction { reaction, .. } => match reaction {
                    Transformative::Burning => Self::Burning,
                    Transformative::Overloaded => Self::Overload,
                    Transformative::Superconduct => Self::Superconduct,
                    Transformative::Shatter => Self::Shatter,
                    Transformative::Swirl(_) => Self::Swirl,
                },
                Kind::ElectroCharged(_) => Self::ElectroCharged,
                Kind::HyperbloomProjectile(_) => Self::Hyperbloom,
                Kind::DendroCore {
                    reaction: CombatCoreReaction::Burgeon,
                    ..
                } => Self::Burgeon,
                Kind::DendroCore { .. } => Self::Bloom,
                Kind::DirectReaction {
                    kind: CombatDirectReaction::StellarConduct | CombatDirectReaction::StellarSwirl,
                    ..
                }
                | Kind::StellarSwirl { .. } => Self::Stellar,
                Kind::DirectReaction { .. } | Kind::CelestialGadget { .. } => Self::Lunar,
                _ => return None,
            })
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct SpawnedGadget {
        pub entity_id: u32,
        pub gadget_id: u32,
        pub position: Vec3,
        pub durability: f32,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct PlacementEntityKey {
        pub instance: u32,
        pub monster: bool,
        pub npc: bool,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct PlacementChestUnlock {
        pub instance: u32,
        pub gadget: u32,
        pub previous_state: u32,
        pub interactive: bool,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PlacementGatherError {
        NotAvailable,
        AlreadyCollected,
        Locked,
        RewardUnavailable,
        OutOfRange,
        InventoryFull,
    }

    #[derive(Debug, Clone, PartialEq)]
    pub enum PlacementEntity {
        Drop {
            instance: u32,
            gadget: u32,
            item: u32,
            count: u32,
            weapon: bool,
            position: Vec3,
        },
        Npc {
            instance: u32,
            npc: u32,
            position: Vec3,
            rotation: Vec3,
        },
        Monster {
            monster: SpawnedMonster,
            rotation: Vec3,
            current_health: Option<f32>,
            pose: u32,
            ai_config: u32,
            route: u32,
        },
        Gadget {
            instance: u32,
            gadget: u32,
            position: Vec3,
            rotation: Vec3,
            group: u32,
            config: u32,
            state: u32,
            item: Option<u32>,
            chest: bool,
            interactive: bool,
            health: Option<(f32, f32)>,
            worktop_options: Vec<u32>,
            platform: Option<PlatformRouteInfo>,
        },
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PlatformRouteInfo {
        pub route_id: u32,
        pub is_started: bool,
        pub start_index: i32,
        pub point_id: u32,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PlatformRouteAction {
        Start,
        Stop,
        Change,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct DailyRoutePoint {
        pub position: Vec3,
        pub velocity: f32,
        pub has_reach_event: bool,
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct DailyRoute {
        pub arrive_range: f32,
        pub points: Vec<DailyRoutePoint>,
    }

    #[derive(Debug, Clone)]
    pub struct DailyEncounter {
        pub task: u32,
        pub commission: Option<DailyCommissionState>,
        pub scene: u32,
        pub center: Vec3,
        pub radius: f32,
        pub exit_radius: f32,
        pub monsters: Vec<DailyMonsterPlacement>,
        pub objects: Vec<DailyObjectPlacement>,
        pub group_scripts: std::collections::BTreeMap<u32, std::sync::Arc<str>>,
        pub routes: std::collections::BTreeMap<u32, DailyRoute>,
        pub target_gadget_id: Option<u32>,
        pub challenge_mode: bool,
        pub regions: Vec<DailyRegionPlacement>,
    }

    #[derive(Debug, Clone)]
    pub struct DailyCommissionState {
        pub day: u64,
        pub board_revision: u64,
        pub defeated: std::collections::BTreeSet<(u32, u32)>,
    }

    #[derive(Debug, Clone, Copy)]
    pub struct DailyRegionPlacement {
        pub group: u32,
        pub config: u32,
        pub radius: f32,
        pub position: Vec3,
    }

    #[derive(Debug, Clone, Copy)]
    pub enum DailyObjectPlacement {
        Npc {
            id: u32,
            position: Vec3,
            rotation: Vec3,
        },
        Gadget {
            id: u32,
            group: u32,
            config: u32,
            state: u32,
            position: Vec3,
            rotation: Vec3,
            route_id: u32,
            start_route: bool,
        },
    }
    #[derive(Debug, Clone, Copy)]
    pub struct DailyMonsterPlacement {
        pub group: u32,
        pub config: u32,
        pub monster: u32,
        pub level: u16,
        pub position: Vec3,
        pub rotation: Vec3,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub enum DamageMode {
        #[default]
        Standard,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CombatSource {
        Avatar(u32),
        ClientGadget(u32),
        NativeMonster(u32),
        ReactionAbility(u32),
    }

    pub fn reserve_combat_gadget<T>(
        gadgets: &mut std::collections::BTreeMap<u32, T>,
        entity: u32,
        owner: Option<u32>,
        parent: impl Fn(&T) -> Option<u32>,
    ) {
        const LIMIT: usize = 1024;
        if gadgets.len() < LIMIT || gadgets.contains_key(&entity) {
            return;
        }
        let parents: std::collections::BTreeSet<_> = gadgets.values().filter_map(parent).collect();
        let mut candidates = gadgets.keys().copied().filter(|&id| Some(id) != owner);
        if let Some(id) = candidates
            .clone()
            .find(|id| !parents.contains(id))
            .or_else(|| candidates.next())
        {
            gadgets.remove(&id);
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub enum CombatElement {
        Physical,
        Pyro,
        Hydro,
        Dendro,
        Electro,
        Cryo,
        Anemo,
        Geo,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CombatAttackClass {
        Normal,
        Charged,
        Plunging,
        Skill,
        Burst,
        Special,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CombatElectroChargedHit {
        Initial,
        Periodic,
        Conducted,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ElectroChargedOwnership {
        TriggeredByAvatar(u32),
        ConductedFromMonster(Option<u32>),
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub enum CombatTransformativeReaction {
        Burning,
        Overloaded,
        Superconduct,
        Shatter,
        Swirl(CombatElement),
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CombatAdditiveReaction {
        Aggravate,
        Spread,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CombatAmplifyingReaction {
        Vaporize,
        Melt,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CombatCoreReaction {
        Bloom,
        BountifulBloom,
        Burgeon,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CombatCelestialGadgetHit {
        ChargedStorm,
        CrystallizeBullet,
        BloomFollowUp,
        CrystallizeFollowUp,
        StellarSwirlBurst,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CombatDirectReaction {
        LunarCharged,
        LunarBloom,
        LunarCrystallize,
        StellarConduct,
        StellarSwirl,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CombatHitKind {
        Skill {
            avatar: u32,
        },
        Burst {
            avatar: u32,
        },
        ConfiguredAttack {
            avatar: u32,
            action: CombatAttackClass,
            damage: CombatAttackClass,
            normal_stage: Option<u8>,
        },
        ConfiguredGadgetAttack {
            avatar: u32,
            gadget: u32,
            action: Option<CombatAttackClass>,
            damage: CombatAttackClass,
        },
        TriKarma,
        ScopedReaction {
            reaction: CombatTransformativeReaction,
            emitter: u32,
        },
        ElectroCharged(CombatElectroChargedHit),
        HyperbloomProjectile(u32),
        RedirectedDamage,
        EnvironmentDamage,
        DendroCore {
            reaction: CombatCoreReaction,
            gadget: u32,
        },
        CelestialGadget {
            kind: CombatCelestialGadgetHit,
            gadget: u32,
        },
        DirectReaction {
            kind: CombatDirectReaction,
            avatar: u32,
            gadget: Option<u32>,
            action: Option<CombatAttackClass>,
        },
        StellarSwirl {
            avatar: u32,
            gadget: Option<u32>,
            action: Option<CombatAttackClass>,
        },
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CombatAuraChange {
        Apply(CombatElement),
        Remove,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CombatReactionBaseOrder {
        CoefficientThenMastery,
        MasteryThenCoefficient,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct CombatDamageNumeric {
        pub ignored_attacker_defense_scale: f32,
        pub reaction_base_order: CombatReactionBaseOrder,
    }

    impl CombatDamageNumeric {
        pub fn ignored_attacker_defense_factor(self, defense: f32) -> Option<f32> {
            let scale = self.ignored_attacker_defense_scale;
            if !defense.is_finite() || defense < 0.0 || !scale.is_finite() || scale <= 0.0 {
                return None;
            }
            let denominator = scale + defense;
            denominator.is_finite().then_some(scale / denominator)
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct CombatHitEvidence {
        pub numeric: Option<CombatDamageNumeric>,
        pub gadget_resource: Option<u32>,
        pub additive_reaction: Option<CombatAdditiveReaction>,
        pub amplifying_reaction: Option<CombatAmplifyingReaction>,
        pub element: Option<CombatElement>,
        pub kind: Option<CombatHitKind>,
        pub amplification_owner: bool,
        pub element_code: Option<u32>,
        pub attack_code: Option<u32>,
        pub ability_entity: Option<u32>,
        pub ability_parent: Option<u32>,
        pub ability_local_code: Option<i32>,
        pub ability_action: Option<u32>,
        pub ability_target_entity: Option<u32>,
        pub packet_entry: Option<(u32, u32)>,
        pub client_packet_sent_ms: Option<u64>,
        pub hit_token: Option<u32>,
        pub client_hit_clock: Option<u32>,
        pub client_damage_ms: Option<u64>,
        pub critical: bool,
        pub damage_before_amplification: f32,
        pub amplification: Option<f32>,
        pub guard_impact: Option<(f32, bool)>,
        pub reported_hp_damage: f32,
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct OreDrop {
        pub voxel: bool,
        pub entity: u32,
        pub gadget: u32,
        pub item: u32,
        pub position: Vec3,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum StygianOperation {
        RecordResult,
        SaveTeams,
        SelectRound,
        PrepareCheck,
        ReliquaryInfo,
        Info,
        PlayerInfo,
        Difficulty,
        Create,
        Enter,
        Start,
        Abort,
        Retry,
        Leave,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum StygianPhase {
        Prepared,
        Loading,
        Countdown,
        Battle,
        Finished,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct StygianState {
        pub record_improved: bool,
        pub previous_best: Option<u32>,
        pub difficulty: u32,
        pub round: u32,
        pub teams: [[u32; 4]; 3],
        pub completed: [[bool; 3]; 6],
        pub best_times: [[u32; 3]; 6],
        pub active: bool,
    }
    impl Default for StygianState {
        fn default() -> Self {
            Self {
                record_improved: false,
                previous_best: None,
                difficulty: 6,
                round: 1,
                teams: [[0; 4]; 3],
                completed: [[false; 3]; 6],
                best_times: [[0; 3]; 6],
                active: false,
            }
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum MapStateKind {
        Points,
        Areas,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum AbilityOwner {
        Avatar(u32),
        Team,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum LunarTeamCounter {
        MoonsignLevel,
        VerdantDew,
        MoondriftTriggers,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TravelerElement {
        Wind,
        Rock,
        Electric,
        Grass,
        Water,
        Fire,
        Ice,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CosmeticKind {
        Costume,
        Flycloak,
        Trace,
        WeaponSkin,
        ProfilePicture,
        ProfileFrame,
        NameCard,
    }
    impl TravelerElement {
        pub fn from_resource_key(key: &str) -> Option<Self> {
            [
                Self::Wind,
                Self::Rock,
                Self::Electric,
                Self::Grass,
                Self::Water,
                Self::Fire,
                Self::Ice,
            ]
            .into_iter()
            .find(|element| element.resource_key() == key)
        }

        pub const fn resource_key(self) -> &'static str {
            match self {
                Self::Wind => "Wind",
                Self::Rock => "Rock",
                Self::Electric => "Electric",
                Self::Grass => "Grass",
                Self::Water => "Water",
                Self::Fire => "Fire",
                Self::Ice => "Ice",
            }
        }

        pub const fn japanese_name(self) -> &'static str {
            match self {
                Self::Wind => "風",
                Self::Rock => "岩",
                Self::Electric => "雷",
                Self::Grass => "草",
                Self::Water => "水",
                Self::Fire => "炎",
                Self::Ice => "氷",
            }
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ArtifactEdit {
        pub item: u32,
        pub main: u32,
        pub rolls: Vec<u32>,
        pub exact_subs: Vec<(u32, u32)>,
    }

    impl ArtifactEdit {
        pub const ITEM_MASK: u32 = 0x1fff_ffff;
        pub const GUID_BASE: u32 = 0x6000_0000;
        const CATALOG_MASK: u32 = 0x1ffff;

        pub fn catalog_id(key: u32) -> u32 {
            key & Self::CATALOG_MASK
        }

        pub fn copies(item: u32) -> impl Iterator<Item = u32> {
            (1..=Self::ITEM_MASK >> 17)
                .filter(move |_| item != 0 && item <= Self::CATALOG_MASK)
                .map(move |serial| (serial << 17) | item)
        }

        pub fn sub_values<'a>(
            &'a self,
            native: &'a [(u32, u32, f32)],
        ) -> impl Iterator<Item = (u32, f32)> + 'a {
            let rolls = if self.exact_subs.is_empty() {
                self.rolls.as_slice()
            } else {
                &[]
            };
            self.exact_subs
                .iter()
                .map(|&(prop, bits)| (prop, f32::from_bits(bits)))
                .chain(rolls.iter().filter_map(|id| {
                    native
                        .iter()
                        .find(|row| row.0 == *id)
                        .map(|row| (row.1, row.2))
                }))
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct RosterPolicy {
        pub field_drops: std::sync::Arc<[FieldDrop]>,
        pub opened_field_chests: std::sync::Arc<[u64]>,
        pub artifact_edits: std::sync::Arc<[ArtifactEdit]>,
        pub aq: aq::AqState,
        pub graeae_equipped: bool,
        pub gacha_state: [u32; 4],
        pub owned_avatars: std::sync::Arc<[u32]>,
        pub material_avatar_grants: std::sync::Arc<[(u32, u32)]>,
        pub ore_materials: [u32; 5],
        pub materials: std::sync::Arc<[(u32, u32)]>,
        pub mitya_ornament: u32,
        pub shop_purchases: std::sync::Arc<[(u32, u32)]>,
        pub weapons: std::sync::Arc<[WeaponInstance]>,
        pub all_artifacts_max: bool,
        pub equipment: std::sync::Arc<[EquippedItem]>,
        pub selected: u32,
        pub overrides: std::sync::Arc<[(u32, u8)]>,
        pub retained_avatar: u32,
        pub weapons_cleared: bool,
        pub all_default_weapons: bool,
        pub artifacts_cleared: bool,
        pub all_owned: bool,
        pub maximum: bool,
        pub constellation: u8,
        pub team: [u32; 4],
        pub spawn_slots: [std::sync::Arc<[u32]>; 5],
        pub saved_teams: [[u32; 4]; 4],
        pub current_team: u32,
        pub team_constellation: [u8; 4],
        pub energy_full: bool,
        pub skill_cooldown: bool,
        pub traveler_element: Option<TravelerElement>,
        pub costume_id: u32,
        pub flycloak_id: u32,
        pub trace_id: u32,
        pub weapon_id: u32,
        pub profile_picture_id: u32,
        pub profile_frame_id: u32,
        pub name_card_id: u32,
        pub avatar_costumes: std::sync::Arc<[(u64, u32)]>,
        pub avatar_flycloaks: std::sync::Arc<[(u64, u32)]>,
        pub avatar_traces: std::sync::Arc<[(u64, u32)]>,
        pub avatar_weapon_skins: std::sync::Arc<[(u64, u32)]>,
        pub stygian_completed: [u32; 2],
        pub stygian_best_times: [[u32; 3]; 6],
        pub stygian_teams: [[u32; 4]; 3],
        pub status_overrides: std::sync::Arc<[(u32, u32, u32)]>,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct FieldDrop {
        pub instance: u32,
        pub scene: u32,
        pub item: u32,
        pub count: u32,
        pub position_bits: [u32; 3],
    }

    impl FieldDrop {
        pub fn position(self) -> Vec3 {
            let [x, y, z] = self.position_bits.map(f32::from_bits);
            Vec3 { x, y, z }
        }
    }
    impl Default for RosterPolicy {
        fn default() -> Self {
            Self {
                opened_field_chests: Default::default(),
                field_drops: Default::default(),
                artifact_edits: std::sync::Arc::from([]),
                aq: Default::default(),
                graeae_equipped: false,
                gacha_state: [0; 4],
                owned_avatars: std::sync::Arc::from([]),
                material_avatar_grants: std::sync::Arc::from([]),
                ore_materials: [0; 5],
                materials: std::sync::Arc::from([]),
                mitya_ornament: crate::profile::current().ornament.normal,
                shop_purchases: std::sync::Arc::from([]),
                weapons: std::sync::Arc::from([]),
                all_artifacts_max: false,
                equipment: std::sync::Arc::from([]),
                selected: 0,
                overrides: std::sync::Arc::from([]),
                retained_avatar: 0,
                weapons_cleared: false,
                all_default_weapons: false,
                artifacts_cleared: false,
                all_owned: false,
                maximum: false,
                constellation: 0,
                team: [0; 4],
                spawn_slots: std::array::from_fn(|_| std::sync::Arc::from([])),
                saved_teams: [[0; 4]; 4],
                current_team: 1,
                team_constellation: [255; 4],
                energy_full: false,
                skill_cooldown: false,
                traveler_element: None,
                costume_id: 0,
                flycloak_id: 0,
                trace_id: 0,
                weapon_id: 0,
                profile_picture_id: 0,
                profile_frame_id: 0,
                name_card_id: 0,
                avatar_costumes: std::sync::Arc::from([]),
                avatar_flycloaks: std::sync::Arc::from([]),
                avatar_traces: std::sync::Arc::from([]),
                avatar_weapon_skins: std::sync::Arc::from([]),
                stygian_completed: [0; 2],
                stygian_best_times: [[0; 3]; 6],
                stygian_teams: [[0; 4]; 3],
                status_overrides: std::sync::Arc::from([]),
            }
        }
    }
    impl RosterPolicy {
        pub fn owns_starter_weapon(&self, avatar: u32, initial: u32, item: u32) -> bool {
            if self.weapons_cleared {
                self.equipment
                    .iter()
                    .any(|entry| entry.slot == 6 && entry.item == item)
            } else {
                self.all_default_weapons || self.owns_avatar(avatar, initial)
            }
        }

        pub fn equipped_weapon_item(&self, avatar: u32, default_item: u32) -> u32 {
            self.equipment
                .iter()
                .find(|entry| entry.avatar == avatar && entry.slot == 6)
                .map_or_else(
                    || {
                        if self.weapons_cleared {
                            0
                        } else {
                            default_item
                        }
                    },
                    |entry| entry.item,
                )
        }

        pub fn owns_avatar(&self, id: u32, initial: u32) -> bool {
            self.all_owned
                || self.owned_avatars.contains(&id)
                || self
                    .material_avatar_grants
                    .iter()
                    .any(|&(material, avatar)| {
                        avatar == id
                            && self
                                .materials
                                .iter()
                                .any(|&(item, count)| item == material && count > 0)
                    })
                || id
                    == if self.retained_avatar != 0 {
                        self.retained_avatar
                    } else {
                        initial
                    }
        }
        pub fn valid(&self) -> bool {
            self.field_drops.len() <= MAX_FIELD_DROPS
                && self
                    .field_drops
                    .windows(2)
                    .all(|rows| rows[0].instance < rows[1].instance)
                && self.field_drops.iter().all(|row| {
                    is_field_drop_instance(row.instance)
                        && row.scene != 0
                        && row.item != 0
                        && row.count != 0
                        && row.position().within_bounds(crate::MAX_TRANSFORM_COMPONENT)
                })
                && self.opened_field_chests.len() <= MAX_OPENED_FIELD_CHESTS
                && self
                    .opened_field_chests
                    .windows(2)
                    .all(|pair| pair[0] < pair[1])
                && self.artifact_edits.len() <= 4352
                && self
                    .artifact_edits
                    .windows(2)
                    .all(|w| w[0].item < w[1].item)
                && self.artifact_edits.iter().all(|e| {
                    e.item <= ArtifactEdit::ITEM_MASK
                        && ArtifactEdit::catalog_id(e.item) > 0
                        && e.main > 0
                        && e.rolls.len() <= 512
                        && e.rolls.iter().all(|id| *id > 0)
                        && e.exact_subs.len() <= 4
                        && e.exact_subs
                            .iter()
                            .enumerate()
                            .all(|(index, &(prop, bits))| {
                                let value = f32::from_bits(bits);
                                prop > 0
                                    && value.is_finite()
                                    && value >= 0.0
                                    && !e.exact_subs[..index].iter().any(|row| row.0 == prop)
                            })
                })
                && self.aq.valid()
                && self.owned_avatars.len() <= 256
                && self.owned_avatars.windows(2).all(|w| w[0] < w[1])
                && self.gacha_state[0] < 90
                && self.gacha_state[1] <= 10
                && self.gacha_state[2] <= 3
                && crate::profile::current()
                    .ornament
                    .contains(self.mitya_ornament)
                && [
                    &self.avatar_costumes,
                    &self.avatar_flycloaks,
                    &self.avatar_traces,
                    &self.avatar_weapon_skins,
                ]
                .iter()
                .all(|rows| {
                    rows.len() <= 4096
                        && rows.iter().all(|(guid, _)| *guid != 0)
                        && rows.windows(2).all(|w| w[0].0 < w[1].0)
                })
                && self.materials.len() <= 16384
                && self.shop_purchases.len() <= 8192
                && self.materials.iter().all(|(id, n)| *id != 0 && *n != 0)
                && self.materials.windows(2).all(|w| w[0].0 < w[1].0)
                && self.shop_purchases.windows(2).all(|w| w[0].0 < w[1].0)
                && self.ore_materials[..4].iter().all(|n| *n <= 99999)
                && self.ore_materials[4] <= 9999
                && self.equipment.len() <= 1536
                && self.equipment.iter().enumerate().all(|(i, e)| {
                    e.avatar != 0
                        && ((1..=6).contains(&e.slot) || (100..103).contains(&e.slot))
                        && (e.item != 0 || e.slot == 6)
                        && !self.equipment[..i].iter().any(|p| {
                            (e.item != 0 && p.item == e.item)
                                || (p.avatar == e.avatar && p.slot == e.slot)
                        })
                })
                && (1..=4).contains(&self.current_team)
                && self.saved_teams.iter().all(|team| {
                    team.iter()
                        .enumerate()
                        .all(|(i, id)| *id == 0 || !team[..i].contains(id))
                })
                && self.weapons.len() <= MAX_GRANTED_WEAPONS
                && self
                    .weapons
                    .iter()
                    .all(|w| w.serial != 0 && w.id != 0 && w.refinement != 0 && w.level <= 90)
                && self.weapons.windows(2).all(|w| w[0].serial < w[1].serial)
                && self
                    .spawn_slots
                    .iter()
                    .all(|ids| ids.len() <= MAX_WORLD_ENEMIES && ids.iter().all(|id| *id > 5))
                && self.overrides.len() <= 256
                && self.overrides.iter().all(|(id, c)| *id != 0 && *c <= 6)
                && self.overrides.windows(2).all(|w| w[0].0 < w[1].0)
                && (self.selected == 0 || self.team.contains(&self.selected))
                && self.constellation <= 6
                && self.team_constellation.iter().all(|c| *c <= 6 || *c == 255)
                && (!self.maximum || self.all_owned || self.retained_avatar != 0)
                && self
                    .team
                    .iter()
                    .enumerate()
                    .all(|(i, id)| *id == 0 || !self.team[..i].contains(id))
                && self.status_overrides.len() <= 512
                && self
                    .status_overrides
                    .iter()
                    .all(|&(avatar, key, _)| avatar != 0 && key != 0)
                && self
                    .status_overrides
                    .windows(2)
                    .all(|w| (w[0].0, w[0].1) < (w[1].0, w[1].1))
        }
        pub fn constellation_for(&self, id: u32, _initial: u32) -> u8 {
            self.overrides
                .binary_search_by_key(&id, |r| r.0)
                .ok()
                .map_or(self.constellation, |i| self.overrides[i].1)
        }
        pub fn status_overrides(&self, avatar: u32) -> impl Iterator<Item = (u32, f32)> + '_ {
            let rows = &self.status_overrides;
            let start = rows.partition_point(|r| r.0 < avatar);
            let end = rows.partition_point(|r| r.0 <= avatar);
            rows[start..end]
                .iter()
                .map(|&(_, key, bits)| (key, f32::from_bits(bits)))
        }
        pub fn set_status_overrides(&mut self, avatar: u32, values: &[(u32, f32)]) {
            let mut rows = self.status_overrides.to_vec();
            for &(key, value) in values {
                let bits = value.to_bits();
                match rows.binary_search_by_key(&(avatar, key), |r| (r.0, r.1)) {
                    Ok(i) => rows[i].2 = bits,
                    Err(i) => rows.insert(i, (avatar, key, bits)),
                }
            }
            self.status_overrides = rows.into();
        }
        pub fn clear_status_overrides(&mut self, avatar: u32) {
            let rows = self
                .status_overrides
                .iter()
                .copied()
                .filter(|r| r.0 != avatar)
                .collect::<Vec<_>>();
            self.status_overrides = rows.into();
        }
    }
    #[derive(Debug, Clone, PartialEq)]
    pub struct PlayerSnapshot {
        pub player: PlayerId,
        pub roster: RosterPolicy,
        pub revision: u64,
        pub scene_id: u32,
        pub position: Vec3,
        pub rotation: Vec3,
    }
    #[derive(Debug, Clone, PartialEq)]
    pub struct LiveCheckpoint {
        pub snapshot: PlayerSnapshot,
        pub mutation_epoch: u64,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum MaterialExchangeError {
        InvalidItem,
        Insufficient(u32),
        Capacity,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct AvatarHealthEffect {
        pub caster: u32,
        pub recipient: u32,
        pub ability: u32,
        pub heal: bool,
        pub allow_self_heal: bool,
        pub flat: f32,
        pub attack: f32,
        pub caster_max: f32,
        pub target_max: f32,
        pub target_current: f32,
        pub floor: f32,
        pub lethal: bool,
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct StaminaChange {
        pub points: f32,
        pub below: Option<f32>,
        pub excluded_states: Vec<String>,
        pub period: Option<std::time::Duration>,
    }

    #[derive(Debug, Default, PartialEq)]
    pub struct StaminaFlow {
        pub disable_recovery: bool,
        pub remove_movement_cost: bool,
        pub points_per_second: f32,
        pub max_ratio_per_second: f32,
        pub duration: Option<std::time::Duration>,
        pub changes: Vec<StaminaChange>,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum IceReclaimOrigin {
        Remove,
        Clear,
        FieldDeath,
    }

    #[derive(PartialEq)]
    pub enum Command {
        AvatarHealth(AvatarHealthEffect),
        StaminaEffect {
            avatar: Option<u32>,
            instance: u64,
            ratios: Option<(f32, f32)>,
            flow: Option<Box<StaminaFlow>>,
        },
        StaminaStep {
            entity_id: u32,
            pitch: Option<f32>,
        },
        SkillStaminaSpent {
            entity_id: u32,
            skill: u32,
            cost: f32,
            computed: bool,
            minimum: Option<f32>,
        },
        AvatarStaminaModifier {
            entity_id: u32,
            modifier: u32,
            added: bool,
            dash: bool,
        },
        CosmeticCatalogRequest {
            kind: CosmeticKind,
        },
        CosmeticSelect {
            kind: CosmeticKind,
            avatar_guids: Vec<u64>,
            id: u32,
        },
        ClientGadgetCreate {
            owner: u32,
            gadget: u32,
            entity: u32,
            position: Vec3,
        },
        ClientGadgetDestroy {
            entity: u32,
        },
        MityaModifier {
            entity: u32,
            ability: u32,
            modifier: u32,
            local: i32,
            action: i32,
        },
        MityaFollowMode {
            entity: u32,
            mode: f32,
        },
        OreShieldRemoved {
            entity: u32,
        },
        OrePickup {
            entity: u32,
            gadget: u32,
        },
        GatherPlacement {
            instance: u32,
            gadget: u32,
            finish: bool,
        },
        SelectWorktopOption {
            instance: u32,
            option_id: u32,
        },
        StartTraining(TrainingTarget),
        StopTraining {
            scene: u32,
        },
        PlacementNativeDeath {
            instance: u32,
        },
        ReclaimIce {
            scene: u32,
            origin: IceReclaimOrigin,
            placed: Vec<u32>,
            field: Vec<u32>,
        },
        ReleaseFieldBoss {
            instance: u32,
        },
        PlacementElementalGadgetLua {
            instance: u32,
            params: [i32; 3],
        },
        StatueSignal {
            scene: u32,
            point: u32,
        },
        ResonateTraveler {
            scene: u32,
            element: TravelerElement,
        },
        StatueInteract {
            entity: u32,
            gadget: u32,
        },
        OreKill {
            entity: u32,
        },
        VoxelExcavated {
            entity: u32,
            cells: Vec<u32>,
            initial: u32,
        },
        VoxelPosition {
            entity: u32,
            axis: u8,
            value: f32,
        },
        MityaVoxelMode {
            active: bool,
        },
        OreDurability {
            entity: u32,
            remaining: f32,
        },
        Unequip {
            avatar_guid: u64,
            slot: u32,
        },
        Equip {
            avatar_guid: u64,
            item_guid: u64,
        },
        EquipArtifacts {
            avatar_guid: u64,
            item_guids: Vec<u64>,
            preview_index: Option<u32>,
        },
        SelectAvatar {
            owner: u32,
            avatar: u32,
            skill: u32,
        },
        SkillUsed {
            entity_id: u32,
            skill_id: u32,
        },
        AvatarBurstStartup {
            entity_id: u32,
            skill_id: u32,
        },
        ElementalParticleCollected {
            elemental: bool,
        },
        MonsterHit {
            attacker: u32,
            defender: u32,
            damage: f32,
            sequence: u32,
        },
        CombatMonsterHit {
            attacker: CombatSource,
            defender: u32,
            damage: f32,
            body: Vec<u8>,
            sequence: u32,
            heavy: bool,
            evidence: Option<CombatHitEvidence>,
        },
        CombatAvatarHit {
            display: Option<(Vec<u8>, u32)>,
            attacker: CombatSource,
            anim_event: Option<u32>,
            shielded: bool,
            defender: u32,
            damage: f32,
            evidence: Option<CombatHitEvidence>,
            sequence: u64,
        },
        TeamCorrosion {
            modifier: u32,
            source: Option<u32>,
            applied: bool,
        },
        CombatGadgetOwner {
            entity: u32,
            hyperbloom: bool,
            owner: CombatSource,
        },
        ElectroChargedOwner {
            target: u32,
            owner: ElectroChargedOwnership,
            client_ability_time: Option<f64>,
            client_packet_sent_ms: Option<u64>,
        },
        CombatReactionOwner {
            target: u32,
            reaction: CombatTransformativeReaction,
            owner: u32,
            client_ability_time: Option<f64>,
            client_packet_sent_ms: Option<u64>,
        },
        MonsterMove {
            entity: u32,
            position: Option<Vec3>,
            rotation: Option<Vec3>,
            sequence: u32,
        },
        MonsterAbility {
            entity: u32,
            ability: u32,
            name_hash: u32,
        },
        MonsterAbilityRemoved {
            entity: u32,
            ability: u32,
        },
        MonsterShieldBroken {
            entity: u32,
            ability: u32,
            modifier: u32,
            damage_bar: bool,
        },
        MonsterGlobal {
            entity: u32,
            key: u32,
            value: f32,
        },
        MonsterServerAction {
            entity: u32,
            ability: u32,
            local: u32,
        },
        MetatronSpaceExit,
        MonsterClientGadget {
            owner: u32,
            entity: u32,
            gadget: u32,
            position: Vec3,
        },
        LegendGadgetAbility {
            entity: u32,
            ability: u32,
            name_hash: u32,
        },
        LegendGadgetTargetAction {
            entity: u32,
            ability: u32,
            local: u32,
            target: u32,
        },
        LegendGadgetAction {
            entity: u32,
            ability: u32,
            local: u32,
        },
        MonsterScopedAction {
            entity: u32,
            ability: u32,
            modifier: u32,
            local: u32,
        },
        MonsterTargetAction {
            entity: u32,
            ability: u32,
            local: u32,
            target: u32,
        },
        MonsterCreateGadget {
            entity: u32,
            event_id: u32,
            ability: u32,
            local: u32,
            position: Vec3,
            rotation: Vec3,
        },
        MonsterSummon {
            entity: u32,
            ability: u32,
            modifier: u32,
            local: u32,
            position: Vec3,
            rotation: Vec3,
        },
        MonsterModifier {
            entity: u32,
            ability: u32,
            modifier: u32,
            config: i32,
            action: i32,
            parent_hash: Option<u32>,
            source_entity: Option<u32>,
            client_ability_time: Option<f64>,
            client_packet_sent_ms: Option<u64>,
            aura_change: Option<CombatAuraChange>,
            aura_applier: Option<CombatSource>,
        },
        AbilityGlobalChanged {
            owner: AbilityOwner,
            key_hash: u32,
            value: f32,
        },
        LunarTeamObserved {
            counter: LunarTeamCounter,
            value: f32,
        },
        AvatarGlobal {
            entity: u32,
            key: u32,
            value: f32,
        },
        AvatarModifier {
            entity: u32,
            ability: u32,
            modifier: u32,
            local: i32,
            config: Option<i32>,
            action: i32,
            parent_hash: Option<u32>,
            aura_change: Option<CombatAuraChange>,
        },
        AvatarAbility {
            entity: u32,
            ability: u32,
            name_hash: u32,
        },
        TeamSetup {
            owner: u32,
            team: u32,
            members: [u32; 4],
            selected: u32,
        },
        EditSavedTeam {
            owner: u32,
            team: u32,
            members: [u32; 4],
            selected: u32,
        },
        ChooseTeam {
            owner: u32,
            team: u32,
        },
        UnlockAvatarTalent {
            avatar: u32,
            talent: u32,
        },
        RestoreAvatarHp {
            avatar_id: u32,
            revive: bool,
            heal_party: bool,
            revive_item: Option<u32>,
        },
        RecoverAtStatue {
            scene: u32,
            avatar: Option<u32>,
        },
        RegionalColdDamage {
            flat: f32,
            max_hp_ratio: f32,
        },
        EncounterBulletHit {
            scene: u32,
            avatar: u32,
            max_hp_ratio: f32,
        },
        Teleport {
            scene: u32,
            point: u32,
        },
        QuestTransfer(TransferPoint),
        QuestMirrorTeam {
            sub: u32,
        },
        EnterTrainingStage(TransferPoint),
        QuestEncounter {
            quest: u32,
            monster: u32,
            level: u16,
            position: Option<Vec3>,
        },
        QuestWave {
            quest: u32,
            monsters: Vec<(u32, Option<Vec3>, Vec3, u16)>,
        },
        QuestEncounterDismiss {
            quest: u32,
        },
        ChatSend {
            sequence: u32,
            text: String,
        },
        ShootingRangeEnter {
            initial_avatar: u32,
        },
        TpsMercenaryStart {
            level: u32,
            equips: Vec<u64>,
            factors: Vec<u32>,
            restart: bool,
        },
        TpsDungeonExit,
        TpsTrainingControl {
            entity: u32,
            option: u32,
        },
        TpsAmmunitionUsed,
        TpsTargetHit {
            entity: u32,
            damage: f32,
        },
        TrainCall {
            path: Vec<u8>,
            curves: Vec<u32>,
            curve: u32,
            point: u32,
            progress: f32,
        },
        TpsWear {
            avatar: u64,
            guids: Vec<u64>,
        },
        TpsCraft {
            weapon: u64,
            accessory: u32,
        },
        Synthesize {
            recipe: u32,
            avatar: u64,
            count: u32,
            inputs: Vec<(u32, u32)>,
            output: (u32, u32),
        },
        WorldAreaEnter {
            kind: u32,
            area: u32,
        },
        WidgetSlot {
            material: u32,
            detach: bool,
            tags: Vec<i32>,
        },
        ChatHistory,
        ChatRead {
            index: u64,
            sequence: u32,
        },
        ChatContact,
        MapStateRequest {
            scene: u32,
            belong_uid: u32,
            relogin: bool,
            kind: MapStateKind,
        },
        PassViewed {
            schedule: u32,
        },
        Stygian {
            operation: StygianOperation,
            difficulty: u32,
            round: u32,
            teams: [[u32; 4]; 3],
        },
        StygianAssetReady {
            entities: Vec<u32>,
        },
        EventInfoRequest {
            schedules: Vec<u32>,
        },
        OrnamentSelect {
            ornaments: Vec<u32>,
        },
        OrnamentQuery {
            group: u32,
        },
        NpcTalk {
            npc_entity_id: u32,
            entity_id: u32,
            talk_id: u32,
        },
        GallantPathLegends {
            ids: Vec<u32>,
        },
        ShopPurchase {
            shop_type: u32,
            goods_id: u32,
            count: u32,
        },
        ShopRequest {
            shop_type: u32,
        },
        GachaInfoRequest,
        DoGacha {
            schedule_id: u32,
            gacha_type: u32,
            times: u32,
            random: u32,
        },
        GachaWish {
            schedule_id: u32,
            gacha_type: u32,
            item_id: u32,
        },
        GrantMaterial {
            item_id: u32,
            count: u32,
        },
        SyncMaterialBalances {
            balances: Vec<(u32, u32)>,
        },
        FeatureStateRequest {
            key: u32,
            requested: u32,
        },
        BootstrapEmpty,
        Token {
            account: String,
            token: String,
            client_rand_key: String,
            key_id: u32,
        },
        Login {
            client_data_version: u32,
        },
        Ping {
            client_time: u32,
            sequence: u32,
        },
        CurrentPing {
            client_time: u32,
            sequence: u32,
        },
        SceneReady {
            token: Option<u32>,
        },
        SceneInit {
            token: Option<u32>,
        },
        SceneDone {
            token: Option<u32>,
        },
        ScenePost {
            token: Option<u32>,
        },
        Move {
            entity_id: u32,
            position: Vec3,
            rotation: Vec3,
            speed: Vec3,
            sequence: u32,
            scene_time: u32,
            motion_state: i32,
        },
        Batch(Vec<Command>),
    }
    #[derive(Debug, Clone, PartialEq)]
    pub enum Event {
        TrainingUpdated(TrainingSnapshot),
        TrainingSettingChanged {
            scene: u32,
            setting: crate::command::TrainingSetting,
        },
        FieldCharacterExperience {
            amount: u32,
        },
        FieldEnergyDrop {
            item: u32,
            gadget: u32,
            count: u32,
            element: String,
            matching: u32,
            other: u32,
            position: Vec3,
        },
        PlacementGathered {
            instance: u32,
            gadget: u32,
            finish: bool,
            chest: bool,
            animal: bool,
            group: u32,
            config: u32,
            position: Option<Vec3>,
            result: Result<Option<Vec<(u32, u32)>>, PlacementGatherError>,
        },
        WorldPlacements {
            scene: u32,
            added: Vec<PlacementEntity>,
            removed: Vec<PlacementEntityKey>,
        },
        PlacementChestsUnlocked {
            scene: u32,
            chests: Vec<PlacementChestUnlock>,
        },
        IceReclaimed {
            scene: u32,
            origin: IceReclaimOrigin,
            placed: Vec<u32>,
            requested_field: Vec<u32>,
            field: Vec<(u32, u32)>,
        },
        PlacementGadgetDamaged {
            scene: u32,
            instance: u32,
            current: f32,
            maximum: f32,
        },
        PlacementElementalGadgetLua {
            scene: u32,
            instance: u32,
            accepted: bool,
            changed: Option<(u32, bool)>,
        },
        PlacementGadgetsExpired {
            scene: u32,
            broken: Vec<u32>,
            opened: Vec<u32>,
            effects: Vec<u32>,
        },
        StaminaChanged {
            current: u32,
        },
        GallantPathLegends {
            ids: Vec<u32>,
        },
        CosmeticCatalogRequested {
            kind: CosmeticKind,
        },
        CosmeticChanged {
            kind: CosmeticKind,
            avatar_guids: Vec<u64>,
            id: u32,
            retcode: i32,
        },
        MityaFollowManagerStop {
            entity: u32,
            ability: u32,
            modifier: u32,
            local: i32,
        },
        MityaMiningScalar {
            entity: u32,
        },
        MityaCoreStopped {
            entity: u32,
        },
        MityaMiningMode {
            entity: u32,
            active: bool,
        },
        OreDestroyed {
            entity: u32,
            drop: Option<OreDrop>,
        },
        OreDropped {
            drop: OreDrop,
        },
        OrePicked {
            entity: u32,
            gadget: u32,
            item: u32,
            count: u32,
            retcode: i32,
        },
        StatueSignalled {
            scene: u32,
            point: u32,
        },
        StatueOpened {
            entity: u32,
            gadget: u32,
            retcode: i32,
        },
        EquipmentRemoved {
            avatar_guid: u64,
            slot: u32,
            affected: Vec<u32>,
            retcode: i32,
        },
        EquipmentChanged {
            avatar_guid: u64,
            item_guid: u64,
            affected: Vec<u32>,
            retcode: i32,
        },
        ArtifactEquipmentChanged {
            changes: Vec<(u32, u32)>,
            retcode: i32,
        },
        ArtifactEquipmentPreview {
            avatar: u32,
            index: u32,
            roster: Option<Box<RosterPolicy>>,
        },
        AvatarSelected {
            previous_entity: u32,
            speed: Vec3,
            motion_state: i32,
            skill: u32,
            accepted: bool,
        },
        MityaSkillWindow {
            entity: u32,
            ability: u32,
            mode: u8,
            active: bool,
        },
        AvatarMirrorRestored {
            entity: u32,
            globals: Vec<(u32, f32)>,
            modifiers: Vec<(u32, u32, i32, Option<u32>)>,
        },
        SkillUsed {
            avatar_id: u32,
            skill_id: u32,
        },
        AvatarHpChanged {
            avatar_id: u32,
            current: f32,
            maximum: f32,
        },
        AbilityHpDelta {
            avatar_id: u32,
            delta: f32,
        },
        StatueAvatarHealed {
            avatar_id: u32,
            current: f32,
            maximum: f32,
            delta: f32,
        },
        AvatarRevived {
            avatar_id: u32,
            item: Option<u32>,
            current: f32,
            maximum: f32,
        },
        AvatarMaxHpBonusChanged {
            avatar_id: u32,
            base_hp_ratio: f32,
        },
        AvatarBondChanged {
            avatar_id: u32,
            current: f32,
        },
        AvatarSpecialEnergyChanged {
            avatar_id: u32,
            current: f32,
            maximum: f32,
        },
        ElementalEnergyFilled,
        TravelerElementChanged,
        ProfileNameCardChanged {
            id: u32,
        },
        DailyMonsterDefeated {
            task: u32,
            scene: u32,
            group: u32,
            config: u32,
        },
        DailyGadgetDefeated {
            task: u32,
            scene: u32,
            group: u32,
            config: u32,
            gadget_id: u32,
        },
        DailyChallengeCompleted {
            task: u32,
            scene: u32,
            group: u32,
        },
        DailyReminder {
            reminder_id: u32,
        },
        DailySceneAudio {
            sound_name: String,
            position: Vec3,
            play_type: u32,
        },
        WorktopOptionsUpdated {
            instance: u32,
            options: Vec<u32>,
        },
        GadgetStateChanged {
            instance: u32,
            state: u32,
            interactive: bool,
        },
        PlatformRouteChanged {
            instance: u32,
            action: PlatformRouteAction,
            platform: PlatformRouteInfo,
            position: Vec3,
        },
        DailyChallengeStarted {
            task: u32,
            group: u32,
            challenge_index: u32,
            challenge_id: u32,
            duration_seconds: u32,
            target_count: u32,
        },
        DailyChallengeUpdated {
            task: u32,
            group: u32,
            challenge_index: u32,
            current: u32,
        },
        DailyChallengeFinished {
            task: u32,
            group: u32,
            challenge_index: u32,
            is_success: bool,
            current: u32,
        },
        QuestEncounterCompleted {
            quest: u32,
            entity: u32,
        },
        MonsterHealthChanged {
            entity: u32,
            current: f32,
            maximum: f32,
            killed: bool,
            defeated: Option<MonsterDefeat>,
        },
        MonsterHpOverride {
            entity: u32,
            ability: u32,
            key: u32,
            value: f32,
        },
        MonsterElementLock {
            entity: u32,
            element: Option<TravelerElement>,
        },
        QuestPartyEnergy {
            amount: f32,
        },
        MonsterGlobalSynced {
            entity: u32,
            key: u32,
            value: f32,
        },
        MonsterModifierSynced {
            entity: u32,
            caster: u32,
            ability: u32,
            parent: u32,
            config: i32,
            instance: u32,
            added: bool,
        },
        MonsterClientGadgetKilled {
            entity: u32,
        },
        MonsterGadgetBorn {
            on_kill: Option<MonsterDeathGadget>,
            entity: u32,
            gadget: u32,
            owner: u32,
            position: Vec3,
            rotation: Vec3,
        },
        MonsterGadgetRemoved {
            entity: u32,
        },
        MetatronGadgetRetired {
            wire: u32,
        },
        MetatronGadgetHealth {
            entity: u32,
            current: f32,
            stats: [f32; 3],
            previous: f32,
        },
        MetatronFlowerStage {
            entity: u32,
            stage: u8,
        },
        MonsterLegendLog {
            entity: u32,
            params: [u32; 2],
        },
        MonsterGroupEvent {
            entity: u32,
            name: &'static str,
        },
        MetatronStageTeleport {
            entity: u32,
            transmit: u8,
            destination: TransferPoint,
        },
        MetatronTrialBossPosition {
            entity: u32,
            stage: u8,
            position: Vec3,
            rotation: Vec3,
        },
        MetatronSpaceStageReady {
            entity: u32,
        },
        ScreenPresetRequested {
            preset: u8,
        },
        MonsterLegendWatcher {
            entity: u32,
            watcher: u32,
            role: u32,
        },
        MonsterAbilityOverride {
            entity: u32,
            ability: u32,
            key: u32,
            value: f32,
        },
        CombatDamageVisual {
            body: Vec<u8>,
            sequence: u32,
            scale: f32,
        },
        MonsterBattleReset {
            monster: SpawnedMonster,
            removed: Vec<u32>,
        },
        MonsterSupporterBorn {
            monster: SpawnedMonster,
            rotation: Vec3,
            parent: u32,
        },
        AbilityGlobalChanged {
            avatar_id: u32,
            owner: AbilityOwner,
            key_hash: u32,
            value: f32,
        },
        TeamSetup {
            previous_entity: u32,
            speed: Vec3,
            motion_state: i32,
            team: u32,
            accepted: bool,
        },
        TeamChosen {
            previous_entity: u32,
            team: u32,
            accepted: bool,
        },
        SavedTeamEdited {
            team: u32,
            selected: u32,
            accepted: bool,
        },
        AvatarTalentUnlocked {
            avatar: u32,
            talent: u32,
            depot: u32,
            accepted: bool,
        },
        Teleport {
            scene: u32,
            point: u32,
            accepted: bool,
            cross_scene: bool,
        },
        ChatTeleport {
            scene: u32,
            cross_scene: bool,
            dungeon_id: u32,
            tags: Option<Vec<u32>>,
            messages: Vec<ChatMessage>,
        },
        ChatReply {
            inventory_changed: bool,
            roster_changed: bool,
            messages: Vec<ChatMessage>,
            monsters: Vec<SpawnedMonster>,
            gadgets: Vec<SpawnedGadget>,
            removed: Vec<u32>,
            killed: bool,
        },
        ChatHistory {
            messages: Vec<ChatMessage>,
        },
        ChatRead {
            index: u64,
            sequence: u32,
        },
        ChatContact,
        Cutscene {
            id: u32,
        },
        NpcSpawn {
            entity: u32,
            npc_id: u32,
            position: Vec3,
        },
        NpcClear,
        PlayerPreset(u8),
        UidWatermark(Option<String>),
        Video {
            index: Option<u32>,
        },
        MapStateRequested {
            scene: u32,
            belong_uid: u32,
            relogin: bool,
            kind: MapStateKind,
        },
        PassViewed {
            schedule: u32,
        },
        Stygian {
            operation: StygianOperation,
            state: StygianState,
            retcode: i32,
            transfer: bool,
        },
        StygianPhase {
            state: StygianState,
            phase: StygianPhase,
            remaining_ms: u32,
            elapsed_seconds: u32,
            success: bool,
        },
        StygianPreload {
            monster: SpawnedMonster,
        },
        EventInfoRequested {
            schedules: Vec<u32>,
        },
        StygianHud {
            phase: StygianPhase,
            battle_start: Option<std::time::Instant>,
            monster_entity: u32,
            monster_id: u32,
            current_hp: f32,
            maximum_hp: f32,
            level: u16,
            elapsed_seconds: u32,
            seconds: u32,
            bootstrap: bool,
            discover: bool,
        },
        FeatureStateRequested {
            key: u32,
            requested: u32,
        },
        OrnamentSelected {
            retcode: i32,
            ornaments: Vec<u32>,
        },
        OrnamentQueried {
            group: u32,
        },
        OrnamentSingleSelected {
            retcode: i32,
            ornament: u32,
            ornaments: Vec<u32>,
        },
        NpcTalkFinished {
            npc_entity_id: u32,
            entity_id: u32,
            talk_id: u32,
        },
        ShopPurchased {
            shop_type: u32,
            count: u32,
            retcode: i32,
            changes: Vec<(u32, u32)>,
        },
        ShootingRangeReady,
        TpsTrainingTargets {
            visible: bool,
        },
        TpsTrainingControlResult {
            entity: u32,
            option: u32,
            retcode: i32,
        },
        TpsRefill,
        TpsRosterUpdated,
        TpsTargetHealth {
            entity: u32,
            current: f32,
            maximum: f32,
        },
        TpsMercenaryStarted {
            level: u32,
            equips: Vec<u64>,
            factors: Vec<u32>,
            restart: bool,
            retcode: i32,
        },
        TpsDungeonContext {
            level: u32,
            factors: Vec<u32>,
        },
        TrainMoved {
            path: Vec<u8>,
            point: u32,
            progress: f32,
            speed: f32,
        },
        TrainDoorsOpened {
            left: bool,
        },
        TrainArrived {
            path: Vec<u8>,
            point: u32,
            left: bool,
        },
        TrainCalled {
            path: Vec<u8>,
            position: Vec3,
            replaced: bool,
            retcode: i32,
        },
        TpsWorn {
            avatar: u64,
            guids: Vec<u64>,
            retcode: i32,
        },
        TpsCrafted {
            weapon: u64,
            accessory: u32,
            retcode: i32,
        },
        Synthesized {
            recipe: u32,
            avatar: u64,
            count: u32,
            inputs: Vec<(u32, u32)>,
            output: (u32, u32),
            result: Result<(), MaterialExchangeError>,
        },
        WorldAreaEntered {
            kind: u32,
            area: u32,
            retcode: i32,
        },
        WidgetSlotChanged {
            material: u32,
            detach: bool,
            tags: Vec<i32>,
            retcode: i32,
        },
        ShopRequested {
            shop_type: u32,
        },
        GachaInfoRequested,
        GachaBannerReady,
        DoGachaDone {
            rewards: Vec<(u32, bool, Vec<(u32, u32)>)>,
            schedule_id: u32,
            gacha_type: u32,
            times: u32,
            retcode: i32,
        },
        GachaWishDone {
            schedule_id: u32,
            gacha_type: u32,
            retcode: i32,
        },
        Pong {
            client_time: u32,
            sequence: u32,
        },
        CurrentPong {
            client_time: u32,
            sequence: u32,
        },
        TokenAccepted {
            player: PlayerId,
        },
        LoginAccepted {
            player: PlayerId,
            scene_id: u32,
            token: u32,
        },
        SceneReady {
            scene_id: u32,
            token: u32,
        },
        SceneInit {
            token: u32,
            entity_id: u32,
        },
        SceneDone {
            token: u32,
        },
        ScenePost {
            token: u32,
        },
        Moved {
            entity_id: u32,
            position: Vec3,
        },
    }

    impl Command {
        pub fn bind_movement_order(&mut self, order: &mut u32) {
            match self {
                Self::Move { sequence, .. } => {
                    *order = order.wrapping_add(1);
                    *sequence = *order;
                }
                Self::Batch(commands) => {
                    for command in commands {
                        command.bind_movement_order(order);
                    }
                }
                _ => {}
            }
        }
        pub fn bind_chat_sequence(&mut self, sequence: u32) {
            match self {
                Self::ChatSend {
                    sequence: current, ..
                } => *current = sequence,
                Self::Batch(commands) => {
                    for command in commands {
                        command.bind_chat_sequence(sequence);
                    }
                }
                _ => {}
            }
        }
    }

    impl std::fmt::Debug for Command {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                Self::Token { key_id, .. } => f
                    .debug_struct("Token")
                    .field("key_id", key_id)
                    .finish_non_exhaustive(),
                Self::Batch(commands) => f.debug_tuple("Batch").field(commands).finish(),
                _ => Ok(()),
            }
        }
    }

    #[cfg(test)]
    include!("../../../test/server/astralia-core/unit/domain/mod.rs");
}

pub mod entity {
    use crate::Vec3;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct EntityHandle {
        slot: u32,
        generation: u64,
    }
    #[derive(Debug, Clone)]
    struct Slot {
        generation: u64,
        row: Option<usize>,
    }
    #[derive(Debug, Clone, Default)]
    pub struct EntityStore {
        capacity: usize,
        slots: Vec<Slot>,
        free: Vec<u32>,
        row_slots: Vec<u32>,
        positions: Vec<Vec3>,
        rotations: Vec<Vec3>,
        wire_ids: Vec<u32>,
    }
    impl EntityStore {
        pub fn with_capacity(capacity: usize) -> Self {
            Self {
                capacity,
                slots: Vec::with_capacity(capacity),
                free: Vec::with_capacity(capacity),
                row_slots: Vec::with_capacity(capacity),
                positions: Vec::with_capacity(capacity),
                rotations: Vec::with_capacity(capacity),
                wire_ids: Vec::with_capacity(capacity),
            }
        }
        pub fn insert(
            &mut self,
            wire_id: u32,
            position: Vec3,
            rotation: Vec3,
        ) -> Option<EntityHandle> {
            if self.positions.len() >= self.capacity
                || !position.is_finite()
                || !rotation.is_finite()
                || self.wire_ids.contains(&wire_id)
            {
                return None;
            }
            let slot = if let Some(slot) = self.free.pop() {
                slot
            } else {
                if self.slots.len() >= self.capacity {
                    return None;
                }
                let slot = u32::try_from(self.slots.len()).ok()?;
                self.slots.push(Slot {
                    generation: 1,
                    row: None,
                });
                slot
            };
            let entry = &mut self.slots[slot as usize];
            entry.row = Some(self.positions.len());
            self.row_slots.push(slot);
            self.positions.push(position);
            self.rotations.push(rotation);
            self.wire_ids.push(wire_id);
            Some(EntityHandle {
                slot,
                generation: entry.generation,
            })
        }
        fn row(&self, handle: EntityHandle) -> Option<usize> {
            let slot = self.slots.get(handle.slot as usize)?;
            if slot.generation != handle.generation {
                return None;
            }
            slot.row
        }
        pub fn position(&self, handle: EntityHandle) -> Option<Vec3> {
            Some(self.positions[self.row(handle)?])
        }
        pub fn handle_by_id(&self, id: u32) -> Option<EntityHandle> {
            let row = self.wire_ids.iter().position(|v| *v == id)?;
            let slot = self.row_slots[row];
            Some(EntityHandle {
                slot,
                generation: self.slots[slot as usize].generation,
            })
        }
        pub fn rotation(&self, handle: EntityHandle) -> Option<Vec3> {
            Some(self.rotations[self.row(handle)?])
        }
        pub fn move_to(&mut self, handle: EntityHandle, position: Vec3, rotation: Vec3) -> bool {
            if !position.is_finite() || !rotation.is_finite() {
                return false;
            }
            let Some(row) = self.row(handle) else {
                return false;
            };
            self.positions[row] = position;
            self.rotations[row] = rotation;
            true
        }
        pub fn remove(&mut self, handle: EntityHandle) -> bool {
            let Some(row) = self.row(handle) else {
                return false;
            };
            self.positions.swap_remove(row);
            self.rotations.swap_remove(row);
            self.wire_ids.swap_remove(row);
            self.row_slots.swap_remove(row);
            if let Some(&moved_slot) = self.row_slots.get(row) {
                self.slots[moved_slot as usize].row = Some(row);
            }
            let slot = &mut self.slots[handle.slot as usize];
            slot.row = None;
            if let Some(next) = slot.generation.checked_add(1) {
                slot.generation = next;
                self.free.push(handle.slot);
            }
            true
        }
        pub fn len(&self) -> usize {
            self.positions.len()
        }
        pub fn is_empty(&self) -> bool {
            self.positions.is_empty()
        }
    }

    #[cfg(test)]
    include!("../../../test/server/astralia-core/unit/entity.rs");
}

pub mod scheduler {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct TimerId {
        slot: usize,
        generation: u64,
    }
    #[derive(Debug, Clone)]
    struct Timer<T> {
        generation: u64,
        deadline: u64,
        payload: Option<T>,
    }
    #[derive(Debug, Clone)]
    pub struct Scheduler<T> {
        heap: BinaryHeap<Reverse<(u64, u64, usize, u64)>>,
        slots: Vec<Timer<T>>,
        free: Vec<usize>,
        capacity: usize,
        sequence: u64,
    }
    impl<T> Scheduler<T> {
        pub fn new(capacity: usize) -> Self {
            Self {
                heap: BinaryHeap::with_capacity(capacity),
                slots: Vec::with_capacity(capacity),
                free: Vec::with_capacity(capacity),
                capacity,
                sequence: 0,
            }
        }
        pub fn schedule(&mut self, deadline: u64, payload: T) -> Result<TimerId, T> {
            if self.heap.len() >= self.capacity || self.sequence == u64::MAX {
                return Err(payload);
            }
            let slot = if let Some(s) = self.free.pop() {
                s
            } else {
                if self.slots.len() >= self.capacity {
                    return Err(payload);
                }
                let s = self.slots.len();
                self.slots.push(Timer {
                    generation: 1,
                    deadline,
                    payload: None,
                });
                s
            };
            let timer = &mut self.slots[slot];
            timer.deadline = deadline;
            timer.payload = Some(payload);
            let id = TimerId {
                slot,
                generation: timer.generation,
            };
            self.heap
                .push(Reverse((deadline, self.sequence, slot, id.generation)));
            self.sequence += 1;
            Ok(id)
        }
        pub fn cancel(&mut self, id: TimerId) -> Option<T> {
            let t = self.slots.get_mut(id.slot)?;
            if t.generation != id.generation {
                return None;
            }
            let payload = t.payload.take()?;
            self.heap
                .retain(|entry| entry.0.2 != id.slot || entry.0.3 != id.generation);
            self.retire(id.slot);
            Some(payload)
        }
        fn retire(&mut self, slot: usize) {
            if let Some(g) = self.slots[slot].generation.checked_add(1) {
                self.slots[slot].generation = g;
                self.free.push(slot);
            }
        }
        pub fn pop_due(&mut self, now: u64) -> Option<(u64, T)> {
            let Reverse((deadline, _, slot, generation)) = *self.heap.peek()?;
            if deadline > now {
                return None;
            }
            self.heap.pop();
            let t = &mut self.slots[slot];
            if t.generation != generation {
                return None;
            }
            let payload = t.payload.take()?;
            self.retire(slot);
            Some((deadline, payload))
        }
        pub fn next_deadline(&self) -> Option<u64> {
            self.heap.peek().map(|e| e.0.0)
        }
        pub fn len(&self) -> usize {
            self.heap.len()
        }
        pub fn is_empty(&self) -> bool {
            self.heap.is_empty()
        }
    }

    #[cfg(test)]
    include!("../../../test/server/astralia-core/unit/scheduler.rs");
}

pub mod session {
    use crate::domain::Command;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum State {
        AwaitToken,
        AwaitLogin,
        Entering,
        Ready,
        Initialized,
        Loaded,
        Active,
        Closing,
    }
    #[derive(Debug, Clone)]
    pub struct Session {
        state: State,
        enter_token: u32,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Rejection {
        State,
        Token,
        AuthenticationRequired,
    }
    impl Default for Session {
        fn default() -> Self {
            Self {
                state: State::AwaitToken,
                enter_token: 0,
            }
        }
    }
    impl Session {
        pub fn state(&self) -> State {
            self.state
        }
        pub fn begin_transfer(&mut self, token: u32) -> Result<(), Rejection> {
            if self.state != State::Active || token == 0 {
                return Err(Rejection::State);
            }
            self.enter_token = token;
            self.state = State::Entering;
            Ok(())
        }
        pub fn authenticate(&mut self, token: u32) -> Result<(), Rejection> {
            if self.state != State::AwaitToken {
                return Err(Rejection::State);
            }
            if token == 0 {
                return Err(Rejection::Token);
            }
            self.enter_token = token;
            self.state = State::AwaitLogin;
            Ok(())
        }
        pub fn accept(&mut self, command: &Command) -> Result<(), Rejection> {
            let next = match command {
                Command::Equip { .. }
                | Command::EquipArtifacts { .. }
                | Command::Unequip { .. }
                | Command::CosmeticCatalogRequest { .. }
                | Command::CosmeticSelect { .. }
                | Command::MonsterHit { .. }
                | Command::CombatMonsterHit { .. }
                | Command::CombatAvatarHit { .. }
                | Command::TeamCorrosion { .. }
                | Command::CombatGadgetOwner { .. }
                | Command::ElectroChargedOwner { .. }
                | Command::CombatReactionOwner { .. }
                | Command::OreKill { .. }
                | Command::VoxelExcavated { .. }
                | Command::VoxelPosition { .. }
                | Command::MityaVoxelMode { .. }
                | Command::OreShieldRemoved { .. }
                | Command::OrePickup { .. }
                | Command::GatherPlacement { .. }
                | Command::SelectWorktopOption { .. }
                | Command::StartTraining(_)
                | Command::StopTraining { .. }
                | Command::PlacementNativeDeath { .. }
                | Command::ReclaimIce { .. }
                | Command::ReleaseFieldBoss { .. }
                | Command::PlacementElementalGadgetLua { .. }
                | Command::StatueInteract { .. }
                | Command::StatueSignal { .. }
                | Command::ResonateTraveler { .. }
                | Command::RecoverAtStatue { .. }
                | Command::OreDurability { .. }
                | Command::ClientGadgetCreate { .. }
                | Command::ClientGadgetDestroy { .. }
                | Command::MityaModifier { .. }
                | Command::MityaFollowMode { .. }
                | Command::Stygian { .. }
                | Command::SelectAvatar { .. }
                | Command::SkillUsed { .. }
                | Command::AvatarBurstStartup { .. }
                | Command::ElementalParticleCollected { .. }
                | Command::StaminaEffect { .. }
                | Command::StaminaStep { .. }
                | Command::SkillStaminaSpent { .. }
                | Command::AvatarStaminaModifier { .. }
                | Command::AbilityGlobalChanged { .. }
                | Command::LunarTeamObserved { .. }
                | Command::TeamSetup { .. }
                | Command::EditSavedTeam { .. }
                | Command::ChooseTeam { .. }
                | Command::UnlockAvatarTalent { .. }
                | Command::RestoreAvatarHp { .. }
                | Command::RegionalColdDamage { .. }
                | Command::EncounterBulletHit { .. }
                | Command::ChatSend { .. }
                | Command::Teleport { .. }
                | Command::QuestTransfer(_)
                | Command::QuestMirrorTeam { .. }
                | Command::EnterTrainingStage(_)
                | Command::QuestEncounter { .. }
                | Command::QuestWave { .. }
                | Command::QuestEncounterDismiss { .. }
                | Command::ChatHistory
                | Command::ChatRead { .. }
                | Command::OrnamentSelect { .. }
                | Command::OrnamentQuery { .. }
                | Command::ShopPurchase { .. }
                | Command::NpcTalk { .. }
                | Command::GallantPathLegends { .. }
                | Command::TpsTargetHit { .. }
                | Command::TpsTrainingControl { .. }
                | Command::TpsAmmunitionUsed
                | Command::TpsDungeonExit
                | Command::TpsMercenaryStart { .. }
                | Command::ShootingRangeEnter { .. }
                | Command::TrainCall { .. }
                | Command::TpsWear { .. }
                | Command::TpsCraft { .. }
                | Command::Synthesize { .. }
                | Command::WidgetSlot { .. }
                | Command::ChatContact
                    if self.state == State::Active =>
                {
                    return Ok(());
                }
                Command::MonsterMove { .. }
                | Command::MonsterAbility { .. }
                | Command::MonsterAbilityRemoved { .. }
                | Command::MonsterGlobal { .. }
                | Command::MonsterShieldBroken { .. }
                | Command::MonsterServerAction { .. }
                | Command::MetatronSpaceExit
                | Command::MonsterCreateGadget { .. }
                | Command::MonsterSummon { .. }
                | Command::MonsterClientGadget { .. }
                | Command::MonsterTargetAction { .. }
                | Command::MonsterScopedAction { .. }
                | Command::LegendGadgetAbility { .. }
                | Command::LegendGadgetTargetAction { .. }
                | Command::LegendGadgetAction { .. }
                | Command::MonsterModifier { .. }
                | Command::AvatarGlobal { .. }
                | Command::AvatarModifier { .. }
                | Command::AvatarAbility { .. }
                | Command::AvatarHealth(_)
                    if matches!(
                        self.state,
                        State::Entering
                            | State::Ready
                            | State::Initialized
                            | State::Loaded
                            | State::Active
                    ) =>
                {
                    return Ok(());
                }
                Command::StygianAssetReady { .. }
                | Command::BootstrapEmpty
                | Command::FeatureStateRequest { .. }
                | Command::MapStateRequest { .. }
                | Command::PassViewed { .. }
                | Command::EventInfoRequest { .. }
                | Command::WorldAreaEnter { .. }
                | Command::ShopRequest { .. }
                | Command::GachaInfoRequest
                | Command::DoGacha { .. }
                | Command::GachaWish { .. }
                | Command::GrantMaterial { .. }
                | Command::SyncMaterialBalances { .. }
                    if matches!(
                        self.state,
                        State::Entering
                            | State::Ready
                            | State::Initialized
                            | State::Loaded
                            | State::Active
                    ) =>
                {
                    return Ok(());
                }
                Command::Ping { .. } | Command::CurrentPing { .. }
                    if self.state != State::Closing =>
                {
                    return Ok(());
                }
                Command::Token { .. } => return Err(Rejection::AuthenticationRequired),
                Command::Login { .. } if self.state == State::AwaitLogin => State::Entering,
                Command::SceneReady { token } if self.state == State::Entering => {
                    self.check_token(*token)?;
                    State::Ready
                }
                Command::SceneInit { token } if self.state == State::Ready => {
                    self.check_token(*token)?;
                    State::Initialized
                }
                Command::SceneDone { token } if self.state == State::Initialized => {
                    self.check_token(*token)?;
                    State::Loaded
                }
                Command::ScenePost { token } if self.state == State::Loaded => {
                    self.check_token(*token)?;
                    State::Active
                }
                Command::Move { .. } if self.state == State::Active => return Ok(()),
                _ => return Err(Rejection::State),
            };
            self.state = next;
            Ok(())
        }
        fn check_token(&self, token: Option<u32>) -> Result<(), Rejection> {
            if token.is_none_or(|value| value == self.enter_token) {
                Ok(())
            } else {
                Err(Rejection::Token)
            }
        }
        pub fn close(&mut self) {
            self.state = State::Closing;
        }
    }

    #[cfg(test)]
    include!("../../../test/server/astralia-core/unit/session.rs");
}

pub use crate::core::*;
