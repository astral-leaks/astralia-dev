use astralia_core::MAX_TRANSFORM_COMPONENT;
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{SeqAccess, Visitor},
};
use std::{fmt, marker::PhantomData};
use thiserror::Error;
use xxhash_rust::xxh3::xxh3_64;
const MAGIC: &[u8; 8] = b"ASTRALPK";
const HEADER: usize = 24;
const FORMAT: u16 = 3;
pub const MAX_PACK_BYTES: usize = 64 * 1024;
#[derive(Debug, Error)]
pub enum ResourceError {
    #[error("")]
    Format,
    #[error("")]
    Limit,
    #[error("")]
    Validation,
    #[error("")]
    Bootstrap,
    #[error("")]
    Serialization(#[from] postcard::Error),
}
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct LimitedVec<T, const MAX: usize>(Vec<T>);
impl<T, const MAX: usize> LimitedVec<T, MAX> {
    pub fn new(values: Vec<T>) -> Result<Self, ResourceError> {
        if values.len() > MAX {
            return Err(ResourceError::Limit);
        }
        Ok(Self(values))
    }
    pub fn as_slice(&self) -> &[T] {
        &self.0
    }
}
impl<'de, T: Deserialize<'de>, const MAX: usize> Deserialize<'de> for LimitedVec<T, MAX> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Bounded<T, const MAX: usize>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>, const MAX: usize> Visitor<'de> for Bounded<T, MAX> {
            type Value = LimitedVec<T, MAX>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                if seq.size_hint().is_some_and(|n| n > MAX) {
                    return Err(serde::de::Error::custom(""));
                }
                let mut out = Vec::with_capacity(seq.size_hint().unwrap_or(0).min(MAX));
                while let Some(value) = seq.next_element()? {
                    if out.len() == MAX {
                        return Err(serde::de::Error::custom(""));
                    }
                    out.push(value);
                }
                Ok(LimitedVec(out))
            }
        }
        deserializer.deserialize_seq(Bounded::<T, MAX>(PhantomData))
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SourceRecord {
    pub logical_path: String,
    pub content_checksum: u64,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AvatarDefinition {
    pub model_hashes: [u64; 5],
    pub energy_max: f32,
    pub id: u32,
    pub skill_depot: u32,
    pub weapon_id: u32,
    pub weapon_gadget: u32,
    pub hp: f32,
    pub attack: f32,
    pub defense: f32,
    pub critical: f32,
    pub critical_hurt: f32,
    pub skill_ids: LimitedVec<u32, 16>,
    pub ability_hashes: LimitedVec<u32, 128>,
}
impl AvatarDefinition {
    pub fn is_primary_burst(&self, skill: u32) -> bool {
        skill != 0 && self.skill_ids.as_slice().last() == Some(&skill)
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResourcePack {
    pub client_build: String,
    pub scene_id: u32,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub avatar: AvatarDefinition,
    pub team_ability_hashes: LimitedVec<u32, 128>,
    pub sources: LimitedVec<SourceRecord, 16>,
}
impl ResourcePack {
    pub fn from_profile_bootstrap(
        bytes: &[u8],
        build: &str,
        avatars: &avatars::AvatarCatalog,
    ) -> Result<Self, ResourceError> {
        #[derive(Deserialize)]
        struct Bootstrap {
            schema: String,
            client_build: String,
            avatar_id: u32,
            #[serde(default)]
            skill_depot_id: u32,
            scene_id: u32,
            position: [f32; 3],
            rotation: [f32; 3],
            #[serde(default)]
            default_team_abilities: Vec<String>,
        }
        let boot: Bootstrap =
            serde_json::from_slice(bytes).map_err(|_| ResourceError::Bootstrap)?;
        if boot.schema != "astralia.profile-bootstrap/1" || boot.client_build != build {
            return Err(ResourceError::Bootstrap);
        }
        let row = avatars
            .get(boot.avatar_id)
            .ok_or(ResourceError::Bootstrap)?;
        let avatar = if boot.skill_depot_id == 0 || row.base.skill_depot == boot.skill_depot_id {
            row.base.clone()
        } else {
            row.depot_variants
                .as_slice()
                .iter()
                .find(|variant| variant.base.skill_depot == boot.skill_depot_id)
                .ok_or(ResourceError::Bootstrap)?
                .base
                .clone()
        };
        let pack = Self {
            client_build: boot.client_build,
            scene_id: boot.scene_id,
            position: boot.position,
            rotation: boot.rotation,
            avatar,
            team_ability_hashes: LimitedVec::new(
                boot.default_team_abilities
                    .iter()
                    .map(|name| ability_hash(name))
                    .collect(),
            )?,
            sources: LimitedVec::new(Vec::new())?,
        };
        pack.validate()?;
        Ok(pack)
    }

    pub fn validate(&self) -> Result<(), ResourceError> {
        let a = &self.avatar;
        if self.client_build.is_empty()
            || self.client_build.len() > 64
            || !self
                .client_build
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
            || self.scene_id == 0
            || a.id == 0
            || a.skill_depot == 0
            || a.weapon_id == 0
            || a.weapon_gadget == 0
            || ![
                a.hp,
                a.attack,
                a.defense,
                a.critical,
                a.critical_hurt,
                a.energy_max,
            ]
            .iter()
            .all(|v| v.is_finite() && *v >= 0.0)
            || a.model_hashes.contains(&0)
            || a.hp == 0.0
            || !self
                .position
                .iter()
                .all(|v| v.is_finite() && v.abs() <= MAX_TRANSFORM_COMPONENT)
            || !self
                .rotation
                .iter()
                .all(|v| v.is_finite() && v.abs() <= MAX_TRANSFORM_COMPONENT)
            || a.skill_ids.as_slice().is_empty()
            || a.skill_ids.as_slice().contains(&0)
            || a.ability_hashes.as_slice().is_empty()
        {
            return Err(ResourceError::Validation);
        }
        if self
            .sources
            .as_slice()
            .iter()
            .any(|s| s.logical_path.len() > 256)
        {
            return Err(ResourceError::Limit);
        }
        Ok(())
    }
    pub fn encode(&self) -> Result<Vec<u8>, ResourceError> {
        self.validate()?;
        let payload = postcard::to_allocvec(self)?;
        if payload.len() + HEADER > MAX_PACK_BYTES {
            return Err(ResourceError::Limit);
        }
        let mut out = Vec::with_capacity(payload.len() + HEADER);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&FORMAT.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&xxh3_64(&payload).to_le_bytes());
        out.extend_from_slice(&payload);
        Ok(out)
    }
    pub fn decode(data: &[u8]) -> Result<Self, ResourceError> {
        if data.len() > MAX_PACK_BYTES {
            return Err(ResourceError::Limit);
        }
        if data.len() < HEADER
            || &data[..8] != MAGIC
            || data[8..10] != FORMAT.to_le_bytes()
            || data[10..12] != [0, 0]
        {
            return Err(ResourceError::Format);
        }
        let n = u32::from_le_bytes(data[12..16].try_into().map_err(|_| ResourceError::Format)?)
            as usize;
        let hash = u64::from_le_bytes(data[16..24].try_into().map_err(|_| ResourceError::Format)?);
        if n != data.len() - HEADER || hash != xxh3_64(&data[HEADER..]) {
            return Err(ResourceError::Format);
        }
        let (pack, remaining) = postcard::take_from_bytes::<Self>(&data[HEADER..])?;
        if !remaining.is_empty() {
            return Err(ResourceError::Format);
        }
        pack.validate()?;
        Ok(pack)
    }
}
pub fn ability_hash(name: &str) -> u32 {
    name.encode_utf16().fold(0u32, |value, c| {
        value.wrapping_mul(131).wrapping_add(u32::from(c))
    })
}

pub mod artifacts {
    pub type Definition = (u32, u32, [u32; 9], u32);

    #[derive(Debug, Clone, Copy)]
    pub struct Catalog {
        pub definitions: &'static [Definition],
        pub options: &'static [(u32, u32, u32, f32)],
        pub subs: &'static [(u32, u32, f32)],
        pub all_ids: &'static [u32],
        pub default_subs: &'static [u32],
        pub max_levels: &'static [(u32, u32)],
        pub usable_subs: &'static [u32],
        pub append_depots: &'static [(u32, u32)],
        pub sub_depots: &'static [(u32, u32)],
        pub rarities: &'static [(u32, u32)],
    }

    impl Catalog {
        pub fn slot(&self, item: u32) -> Option<u32> {
            if item == 0 {
                return None;
            }
            self.definitions
                .iter()
                .find(|r| r.0 == item)
                .map(|r| r.3)
                .or_else(|| {
                    self.options
                        .iter()
                        .any(|r| r.0 == item)
                        .then(|| {
                            crate::resource::catalogs::artifact_sets::piece_identity(item)
                                .map(|(_, slot)| slot)
                        })
                        .flatten()
                })
        }

        pub fn grant_level(&self, item: u32) -> u32 {
            self.max_levels
                .iter()
                .find(|r| r.0 == item)
                .map_or(21, |r| r.1.min(21))
        }

        pub fn default_rolls<'a>(&'a self, fallback: &'a [u32]) -> &'a [u32] {
            if self.default_subs.is_empty() {
                fallback
            } else {
                self.default_subs
            }
        }
    }

    pub fn default_catalog() -> &'static Catalog {
        crate::resource::catalogs::artifacts_catalog()
    }

    pub mod sets {
        pub use crate::resource::catalogs::artifact_sets::set_pieces;
    }
}

pub mod cosmetics {
    use crate::resource::{LimitedVec, ResourceError};
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct AvatarCosmetic {
        pub avatar_id: u32,
        pub id: u32,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct CosmeticQuestChildren {
        pub parent_id: u32,
        pub child_ids: LimitedVec<u32, 1024>,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct CosmeticCatalog {
        pub picture_quest_children: LimitedVec<CosmeticQuestChildren, 1024>,
        pub picture_parent_quests: LimitedVec<u32, 1024>,
        pub costumes: LimitedVec<AvatarCosmetic, 1024>,
        pub flycloaks: LimitedVec<u32, 1024>,
        pub traces: LimitedVec<AvatarCosmetic, 1024>,
        pub weapon_skins: LimitedVec<u32, 1024>,
        pub namecards: LimitedVec<u32, 4096>,
        pub pictures: LimitedVec<u32, 4096>,
        pub frames: LimitedVec<u32, 1024>,
    }

    impl CosmeticCatalog {
        pub fn validate(&self) -> Result<(), ResourceError> {
            fn sorted_ids(ids: &[u32]) -> bool {
                !ids.contains(&0) && ids.windows(2).all(|w| w[0] < w[1])
            }
            fn sorted_avatar(items: &[AvatarCosmetic]) -> bool {
                items.iter().all(|i| i.avatar_id != 0 && i.id != 0)
                    && items
                        .windows(2)
                        .all(|w| (w[0].avatar_id, w[0].id) < (w[1].avatar_id, w[1].id))
            }
            if !sorted_ids(self.picture_parent_quests.as_slice())
                || !sorted_avatar(self.costumes.as_slice())
                || !sorted_ids(self.flycloaks.as_slice())
                || !sorted_avatar(self.traces.as_slice())
                || !sorted_ids(self.weapon_skins.as_slice())
                || !sorted_ids(self.namecards.as_slice())
                || !sorted_ids(self.pictures.as_slice())
                || !sorted_ids(self.frames.as_slice())
            {
                return Err(ResourceError::Validation);
            }
            Ok(())
        }
        pub fn decode(bytes: &[u8]) -> Result<Self, ResourceError> {
            if bytes.len() > 128 * 1024 {
                return Err(ResourceError::Limit);
            }
            let catalog: Self = serde_json::from_slice(bytes).map_err(|_| ResourceError::Format)?;
            catalog.validate()?;
            Ok(catalog)
        }
        pub fn from_profile_jsons(
            profile_cosmetics: &[u8],
            cosmetics_extra: &[u8],
        ) -> Result<Self, ResourceError> {
            #[derive(Deserialize)]
            struct ProfileCos {
                #[serde(default)]
                pictures: Vec<u32>,
                #[serde(default)]
                frames: Vec<u32>,
                #[serde(default)]
                namecards: Vec<u32>,
                #[serde(rename = "pictureQuestChildren", default)]
                quests: Vec<QuestRow>,
            }
            #[derive(Deserialize)]
            struct QuestRow {
                parent: u32,
                children: Vec<u32>,
            }
            #[derive(Deserialize)]
            struct ExtraCos {
                #[serde(default)]
                costume_avatars: Vec<(u32, u32)>,
                #[serde(default)]
                flycloaks: Vec<u32>,
                #[serde(default)]
                traces: Vec<(u32, u32)>,
                #[serde(default)]
                weapon_skins: Vec<u32>,
            }
            let pc: ProfileCos =
                serde_json::from_slice(profile_cosmetics).map_err(|_| ResourceError::Format)?;
            let ex: ExtraCos =
                serde_json::from_slice(cosmetics_extra).map_err(|_| ResourceError::Format)?;
            let mut costumes: Vec<AvatarCosmetic> = ex
                .costume_avatars
                .into_iter()
                .filter(|&(cid, aid)| cid != 0 && aid != 0)
                .map(|(id, avatar_id)| AvatarCosmetic { avatar_id, id })
                .collect();
            costumes.sort_unstable();
            costumes.dedup();
            let mut traces: Vec<AvatarCosmetic> = ex
                .traces
                .into_iter()
                .filter(|&(tid, aid)| tid != 0 && aid != 0)
                .map(|(id, avatar_id)| AvatarCosmetic { avatar_id, id })
                .collect();
            traces.sort_unstable();
            traces.dedup();
            let mut flycloaks: Vec<u32> = ex.flycloaks.into_iter().filter(|&id| id != 0).collect();
            flycloaks.sort_unstable();
            flycloaks.dedup();
            let mut weapon_skins: Vec<u32> =
                ex.weapon_skins.into_iter().filter(|&id| id != 0).collect();
            weapon_skins.sort_unstable();
            weapon_skins.dedup();
            let mut namecards: Vec<u32> = pc.namecards.into_iter().filter(|&id| id != 0).collect();
            namecards.sort_unstable();
            namecards.dedup();
            let mut pictures: Vec<u32> = pc.pictures.into_iter().filter(|&id| id != 0).collect();
            pictures.sort_unstable();
            pictures.dedup();
            let mut frames: Vec<u32> = pc.frames.into_iter().filter(|&id| id != 0).collect();
            frames.sort_unstable();
            frames.dedup();
            let mut parent_quests: Vec<u32> = pc
                .quests
                .iter()
                .map(|q| q.parent)
                .filter(|&id| id != 0)
                .collect();
            parent_quests.sort_unstable();
            parent_quests.dedup();
            let mut quest_children = Vec::with_capacity(pc.quests.len());
            for q in pc.quests {
                if q.parent != 0 {
                    quest_children.push(CosmeticQuestChildren {
                        parent_id: q.parent,
                        child_ids: LimitedVec::new(q.children.into_iter().take(1024).collect())?,
                    });
                }
            }
            let catalog = Self {
                picture_quest_children: LimitedVec::new(
                    quest_children.into_iter().take(1024).collect(),
                )?,
                picture_parent_quests: LimitedVec::new(
                    parent_quests.into_iter().take(1024).collect(),
                )?,
                costumes: LimitedVec::new(costumes.into_iter().take(1024).collect())?,
                flycloaks: LimitedVec::new(flycloaks.into_iter().take(1024).collect())?,
                traces: LimitedVec::new(traces.into_iter().take(1024).collect())?,
                weapon_skins: LimitedVec::new(weapon_skins.into_iter().take(1024).collect())?,
                namecards: LimitedVec::new(namecards.into_iter().take(4096).collect())?,
                pictures: LimitedVec::new(pictures.into_iter().take(4096).collect())?,
                frames: LimitedVec::new(frames.into_iter().take(1024).collect())?,
            };
            catalog.validate()?;
            Ok(catalog)
        }
        pub fn owns_costume(&self, avatar: u32, id: u32) -> bool {
            self.costumes
                .as_slice()
                .binary_search_by_key(&(avatar, id), |v| (v.avatar_id, v.id))
                .is_ok()
        }
        pub fn owns_flycloak(&self, id: u32) -> bool {
            self.flycloaks.as_slice().binary_search(&id).is_ok()
        }
        pub fn owns_trace(&self, avatar: u32, id: u32) -> bool {
            self.traces
                .as_slice()
                .binary_search_by_key(&(avatar, id), |v| (v.avatar_id, v.id))
                .is_ok()
        }
        pub fn owns_weapon_skin(&self, id: u32) -> bool {
            self.weapon_skins.as_slice().binary_search(&id).is_ok()
        }
        pub fn owns_namecard(&self, id: u32) -> bool {
            self.namecards.as_slice().binary_search(&id).is_ok()
        }
        pub fn owns_picture(&self, id: u32) -> bool {
            self.pictures.as_slice().binary_search(&id).is_ok()
        }
        pub fn owns_frame(&self, id: u32) -> bool {
            self.frames.as_slice().binary_search(&id).is_ok()
        }
    }
}

pub mod defense {
    use astralia_core::domain::{CombatDamageNumeric, CombatReactionBaseOrder};
    use serde::Deserialize;
    use std::sync::OnceLock;

    #[derive(Debug, Clone, Copy, Deserialize)]
    pub struct DefenseRules {
        level_slope: f64,
        intercept: f64,
        ignored_attacker_scale: f32,
    }

    impl DefenseRules {
        fn parse(bytes: &[u8]) -> Result<Self, String> {
            #[derive(Deserialize)]
            struct Profile {
                defense_resist_ratio: DefenseRules,
            }
            let rules = serde_json::from_slice::<Profile>(bytes)
                .map_err(|_| String::new())?
                .defense_resist_ratio;
            if [
                rules.level_slope,
                rules.intercept,
                f64::from(rules.ignored_attacker_scale),
            ]
            .iter()
            .any(|&v| !v.is_finite() || v <= 0.)
            {
                return Err("".into());
            }
            Ok(rules)
        }

        pub fn ordinary_factor(self, attacker_level: u32, effective_defense: f64) -> Option<f64> {
            if attacker_level == 0 || !effective_defense.is_finite() {
                return None;
            }
            let scale = self.level_slope * f64::from(attacker_level) + self.intercept;
            let denominator = scale + effective_defense.max(0.);
            denominator.is_finite().then_some(scale / denominator)
        }

        pub fn numeric(self) -> CombatDamageNumeric {
            CombatDamageNumeric {
                ignored_attacker_defense_scale: self.ignored_attacker_scale,
                reaction_base_order: CombatReactionBaseOrder::MasteryThenCoefficient,
            }
        }
    }

    pub fn rules() -> Option<DefenseRules> {
        static RULES: OnceLock<Option<DefenseRules>> = OnceLock::new();
        *RULES.get_or_init(|| {
            let path = "combat/damage-rules.json";
            super::catalogs::read_profile_resource_file(path)
                .and_then(|bytes| DefenseRules::parse(&bytes).ok())
        })
    }
}

pub mod items {
    pub use crate::resource::catalogs::items::{all_items, is_unpresentable, stack_limits};
}

pub mod legend_actions {
    use serde::Deserialize;
    use std::collections::BTreeMap;

    fn collect_action_scalars(node: &serde_json::Value, out: &mut std::collections::BTreeSet<u32>) {
        use serde_json::Value;
        match node {
            Value::Array(items) => items.iter().for_each(|v| collect_action_scalars(v, out)),
            Value::Object(map) => {
                let fields: &[&str] = match node["$type"].as_str() {
                    Some(
                        "SetGlobalValue" | "SetGlobalValueV2" | "AddGlobalValue"
                        | "AddGlobalValueV2",
                    ) => &["/key", "/value"],
                    Some("SetGlobalValueToOverrideMap" | "GetFightProperty") => {
                        &["/globalValueKey"]
                    }
                    Some("SetGlobalValueByExtraInfo") => &["/dstKey"],
                    Some("AttachModifierToHPPercentMixin" | "AttachModifierToHPPercentMixinV2") => {
                        for v in node["valueSteps"].as_array().into_iter().flatten() {
                            for key in v.as_array().into_iter().flatten().filter_map(Value::as_str)
                            {
                                if !matches!(key, "ADD" | "SUB" | "MUL" | "DIV") {
                                    out.insert(crate::resource::ability_hash(key));
                                }
                            }
                        }
                        &["/valueSteps"]
                    }
                    Some("HealHP" | "LoseHP") => &[
                        "/amount",
                        "/amountByTargetCurrentHPRatio",
                        "/amountByTargetMaxHPRatio",
                        "/amountByCasterMaxHPRatio",
                        "/amountByCasterAttackRatio",
                        "/limboByTargetMaxHPRatio",
                        "/healRatio",
                    ],
                    Some("DamageByAttackValue") => &["/attackInfo/attackProperty/damageExtra"],
                    _ => &[],
                };
                for field in fields {
                    let Some(expr) = node.pointer(field) else {
                        continue;
                    };
                    for key in expr.as_str().into_iter().chain(
                        expr.as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str),
                    ) {
                        if !matches!(key, "ADD" | "SUB" | "MUL" | "DIV")
                            && !key.starts_with("FIGHT_PROP_")
                        {
                            out.insert(crate::resource::ability_hash(key));
                        }
                    }
                }
                map.values().for_each(|v| collect_action_scalars(v, out));
            }
            _ => {}
        }
    }

    #[derive(Debug, Deserialize)]
    pub struct NativeRoute {
        #[serde(default)]
        pub hp_guard: Option<HpGuard>,
        pub ability: String,
        pub local_id: u32,
        pub pointer: String,
        pub definition: serde_json::Value,
    }
    #[derive(Debug, Deserialize)]
    pub struct HpGuard {
        pub key: String,
        pub ready: f32,
        pub consumed: f32,
    }
    #[derive(Debug, Deserialize)]
    pub struct MirrorAvatar {
        #[serde(default)]
        pub dynamic: bool,
        pub trial: u32,
        pub avatar: u32,
        pub level: u32,
        pub depot: u32,
    }
    #[derive(Debug, Deserialize)]
    pub struct MirrorTeam {
        pub source: u32,
        pub dungeon: u32,
        pub scene: u32,
        pub level: u16,
        pub variants: Vec<Vec<MirrorAvatar>>,
        #[serde(default)]
        pub unlock: bool,
    }
    impl MirrorTeam {
        pub fn party(&self, traveler: u32) -> Option<&[MirrorAvatar]> {
            let party = self
                .variants
                .iter()
                .find(|party| party.iter().any(|v| v.avatar == traveler))
                .or_else(|| self.variants.first())?;
            (1..=4).contains(&party.len()).then_some(party)
        }
    }
    #[derive(Debug, Deserialize)]
    pub struct EntryStory {
        pub id: u32,
        pub center: [f32; 3],
        pub radius: f32,
        pub delay: f64,
        pub reminders: Vec<u32>,
    }

    #[derive(Debug, Default)]
    pub(crate) struct EncounterIndex {
        avatar_shields: std::collections::BTreeSet<(u32, u32)>,
        scalars: BTreeMap<u32, std::collections::BTreeSet<u32>>,
        abilities: BTreeMap<u32, Option<String>>,
        monsters: BTreeMap<u32, std::collections::BTreeSet<u32>>,
        triggered: BTreeMap<u32, std::collections::BTreeSet<u32>>,
        routes: BTreeMap<(u32, u32), usize>,
    }

    #[derive(Debug, Deserialize)]
    pub struct DeathGadgetProfile {
        pub born_type: u32,
        pub target_types: BTreeMap<String, u32>,
    }

    #[derive(Debug, Deserialize)]
    pub struct PropertyStep {
        #[serde(default)]
        pub manager: Option<String>,
        pub key: String,
        pub low: f64,
        pub high: f64,
        pub modifier: String,
        pub observed_only: bool,
    }

    #[derive(Debug, Deserialize)]
    pub struct PropertySources {
        pub startup: Vec<String>,
        pub steps: Vec<PropertyStep>,
        pub targets: std::collections::BTreeSet<String>,
        pub links: BTreeMap<String, Vec<usize>>,
    }

    #[derive(Clone, Debug, Deserialize)]
    pub struct StateListener {
        pub ability: String,
        pub modifier: String,
        pub values: std::collections::BTreeSet<String>,
        pub witness: bool,
        pub property: bool,
    }

    #[derive(Debug, Deserialize)]
    pub struct LegendActions {
        #[serde(default)]
        pub removal_projectiles: Option<BTreeMap<String, BTreeMap<String, Vec<u32>>>>,
        #[serde(default)]
        pub attachment_children: BTreeMap<String, BTreeMap<String, Vec<u32>>>,
        #[serde(default)]
        pub hp_rearm: BTreeMap<String, BTreeMap<String, BTreeMap<String, f32>>>,
        #[serde(default)]
        pub state_properties: BTreeMap<String, BTreeMap<String, Vec<StateListener>>>,
        #[serde(default)]
        pub property_sources: BTreeMap<String, PropertySources>,
        pub death_gadget: Option<DeathGadgetProfile>,
        #[serde(skip)]
        pub(crate) index: std::sync::OnceLock<EncounterIndex>,
        #[serde(default)]
        pub pose_bools: BTreeMap<String, i32>,
        #[serde(default)]
        pub extra_skills: BTreeMap<u32, serde_json::Value>,
        pub build: String,
        #[serde(default)]
        pub mirror_teams: BTreeMap<String, MirrorTeam>,
        #[serde(default)]
        pub boss_billboards: BTreeMap<u32, serde_json::Value>,
        #[serde(default)]
        pub dungeon_reminders: BTreeMap<String, u32>,
        #[serde(default)]
        pub entry_stories: BTreeMap<u32, EntryStory>,
        #[serde(default)]
        pub level_entities: BTreeMap<String, serde_json::Value>,
        #[serde(default)]
        pub modifier_order: BTreeMap<String, Vec<String>>,
        #[serde(default)]
        pub avatar_shields: BTreeMap<String, Vec<u32>>,
        #[serde(default)]
        pub gadget_curves: BTreeMap<String, BTreeMap<String, f32>>,
        pub requested_ids: Vec<u32>,
        pub monster_definitions: BTreeMap<String, serde_json::Value>,
        pub affix_definitions: BTreeMap<String, serde_json::Value>,
        pub monster_configs: BTreeMap<String, serde_json::Value>,
        pub abilities: BTreeMap<String, serde_json::Value>,
        pub monster_abilities: BTreeMap<String, Vec<String>>,
        pub gadgets: BTreeMap<String, serde_json::Value>,
        pub native_routes: Vec<NativeRoute>,
        pub sources_sha256: BTreeMap<String, String>,
        #[serde(default)]
        pub startup_instance_bases: BTreeMap<String, u32>,
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum NativeServerAction {
        Log([u32; 2]),
        ContessaShieldBreak,
        CreateGadget {
            gadget: u32,
            by_server: bool,
            lifetime: Option<f32>,
        },
        LoseHp {
            ratio: f32,
            current_ratio: f32,
            flat: f32,
            lethal: bool,
            limbo_ratio: f32,
        },
        HealHp {
            ratio: f32,
            flat: f32,
        },
        KillSpine,
        KillStygianGuardian,
        KillChildren {
            monster_id: Option<u32>,
        },
        KillSelfMonster,
        FinishWatcher {
            watcher: u32,
        },
        ForceLeaveCombat,
        MetatronTeleport(u8),
        KillLocalSelf {
            gadget: u32,
        },
        KillSelectedGadget {
            gadget: u32,
        },
        CopyGlobalOverride {
            key: u32,
            override_key: u32,
        },
        SyncHpGlobal {
            maximum: bool,
            key: u32,
        },
    }
    impl LegendActions {
        pub fn death_gadget_camp(
            &self,
            mixin: &serde_json::Value,
        ) -> Option<astralia_core::domain::MonsterDeathGadget> {
            let profile = self.death_gadget.as_ref()?;
            Some(astralia_core::domain::MonsterDeathGadget {
                born_type: profile.born_type,
                camp_id: u32::try_from(mixin["campID"].as_u64()?).ok()?,
                camp_target_type: *profile
                    .target_types
                    .get(mixin["campTargetType"].as_str()?)?,
            })
        }

        pub fn gadget_startup_bullets(
            &self,
            gadget: u32,
        ) -> impl Iterator<Item = &serde_json::Value> {
            self.gadgets
                .get(&gadget.to_string())
                .and_then(|g| g["definition"]["abilities"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|v| self.abilities.get(v["abilityName"].as_str()?))
                .flat_map(|a| a["onAdded"].as_array().into_iter().flatten())
                .filter(|op| op["$type"] == "TriggerBullet" && op.get("predicates").is_none())
        }

        pub fn avatar_shield(&self, parent: u32, config: u32) -> bool {
            self.index().avatar_shields.contains(&(parent, config))
        }
        fn index(&self) -> &EncounterIndex {
            self.index.get_or_init(|| {
                use crate::resource::ability_hash;
                let mut out = EncounterIndex::default();
                for (name, configs) in &self.avatar_shields {
                    let parent = ability_hash(name);
                    out.avatar_shields
                        .extend(configs.iter().map(|&config| (parent, config)));
                }
                for (key, row) in &self.abilities {
                    let Some(name) = row["abilityName"].as_str() else {
                        continue;
                    };
                    let hash = ability_hash(name);
                    let mut keys = std::collections::BTreeSet::new();
                    collect_action_scalars(row, &mut keys);
                    if !keys.is_empty() {
                        out.scalars.insert(hash, keys);
                    }
                    out.abilities
                        .entry(hash)
                        .and_modify(|value| {
                            *value = None;
                        })
                        .or_insert_with(|| Some(key.clone()));
                }
                for (id, names) in &self.monster_abilities {
                    let Ok(id) = id.parse::<u32>() else {
                        continue;
                    };
                    out.monsters
                        .insert(id, names.iter().map(|s| ability_hash(s)).collect());
                    if let Some(list) = self
                        .monster_configs
                        .get(&id.to_string())
                        .and_then(|cfg| cfg["triggered_abilities"].as_array())
                    {
                        out.triggered.insert(
                            id,
                            list.iter()
                                .filter_map(serde_json::Value::as_str)
                                .filter(|s| self.abilities.contains_key(*s))
                                .map(ability_hash)
                                .collect(),
                        );
                    }
                }
                for (i, route) in self.native_routes.iter().enumerate() {
                    let key = (ability_hash(&route.ability), route.local_id);
                    if out.abilities.get(&key.0).is_some_and(Option::is_none) {
                        continue;
                    }
                    out.routes
                        .entry(key)
                        .and_modify(|index| {
                            *index = usize::MAX;
                        })
                        .or_insert(i);
                }
                out
            })
        }

        pub fn ability_by_hash(&self, hash: u32) -> Option<&serde_json::Value> {
            let key = self.index().abilities.get(&hash)?.as_ref()?;
            self.abilities.get(key)
        }

        pub fn monster_ability_hashes(&self, monster: u32) -> impl Iterator<Item = u32> + '_ {
            self.index()
                .monsters
                .get(&monster)
                .into_iter()
                .flatten()
                .copied()
        }

        pub fn pose_step(&self, ability: &str, key: &str, step: usize) -> Option<[(i32, bool); 2]> {
            let config = self.abilities.get(ability)?;
            let steps = config["abilityMixins"]
                .as_array()?
                .iter()
                .find(|m| m["globalValueKey"] == key)?["modifierNameSteps"]
                .as_array()?;
            let parameter = |index, event: &str, enabled| {
                let modifier = steps.get(index).and_then(serde_json::Value::as_str)?;
                let actions = config["modifiers"][modifier][event].as_array()?;
                let action = actions.iter().find(|a| {
                    a["$type"] == "SetPoseBool"
                        && a["predicates"].is_null()
                        && a["targetPredicates"].is_null()
                        && a["target"].is_null()
                        && a["value"].as_bool().unwrap_or(false) == enabled
                })?;
                Some((*self.pose_bools.get(action["boolID"].as_str()?)?, enabled))
            };
            Some([
                parameter(step.checked_sub(1)?, "onRemoved", false)?,
                parameter(step, "onAdded", true)?,
            ])
        }

        pub fn source_route(&self, ability: &str, local: u32) -> Option<&NativeRoute> {
            let hash = crate::resource::ability_hash(ability);
            if !matches!(local & 7, 3 | 4) || !self.modifier_order.contains_key(ability) {
                return self.route(hash, local);
            }
            let index = ((local >> 3) & 63) as usize;
            let name = self.modifier_order.get(ability)?.get(index)?;
            let stored = self.abilities.get(ability)?["modifiers"]
                .as_object()?
                .keys()
                .position(|key| key == name)?;
            let route = self.route(hash, (local & !(63 << 3)) | ((stored as u32) << 3))?;
            (route.pointer.split('/').nth(2)? == name).then_some(route)
        }

        pub fn source_modifier(&self, ability: u32, index: i32) -> Option<i32> {
            let root = self.ability_by_hash(ability)?;
            let Some(order) = self.modifier_order.get(root["abilityName"].as_str()?) else {
                return Some(index);
            };
            let key = order.get(usize::try_from(index).ok()?)?;
            let stored = root["modifiers"]
                .as_object()?
                .keys()
                .position(|k| k == key)?;
            stored.try_into().ok()
        }

        pub fn triggers_projectile(&self, gadget: u32, projectile: u32) -> bool {
            use serde_json::Value;
            fn triggers(node: &Value, id: u32) -> bool {
                match node {
                    Value::Object(o) => {
                        (node["$type"] == "TriggerBullet"
                            && node["bulletID"].as_u64() == Some(id.into()))
                            || o.values().any(|v| triggers(v, id))
                    }
                    Value::Array(a) => a.iter().any(|v| triggers(v, id)),
                    _ => false,
                }
            }
            self.gadgets
                .get(&gadget.to_string())
                .and_then(|g| g["definition"]["abilities"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|n| self.abilities.get(n["abilityName"].as_str()?))
                .any(|a| triggers(a, projectile))
        }

        pub fn metatron_quest_ratios(&self, monster: u32) -> [f32; 3] {
            let Some(name) = self
                .monster_definitions
                .get(&monster.to_string())
                .and_then(|row| row["monsterName"].as_str())
                .filter(|name| name.starts_with("Monster_Metatron_S01_Underling"))
            else {
                return [1.; 3];
            };
            let Some(stage) = self.abilities.get(&format!("{name}_StageControl")) else {
                return [1.; 3];
            };
            let properties = &stage["modifiers"][format!("{name}_SetProperty")]["properties"];
            [
                "Actor_MaxHPRatio",
                "Actor_AttackRatio",
                "Actor_DefenceRatio",
            ]
            .map(|key| 1. + properties[key].as_f64().unwrap_or_default() as f32)
        }

        pub fn metatron_wave_monsters(&self) -> Vec<u32> {
            if self.level_entities.is_empty() {
                return vec![29170501, 29170601, 29170701];
            }
            self.level_entities
                .values()
                .filter_map(|level| level["preloadMonsterEntityIDs"].as_array())
                .flatten()
                .filter_map(|id| u32::try_from(id.as_u64()?).ok())
                .filter(|id| {
                    self.monster_definitions
                        .get(&id.to_string())
                        .and_then(|row| row["monsterName"].as_str())
                        .is_some_and(|name| name.starts_with("Monster_Metatron_S03_Underling"))
                })
                .collect()
        }

        pub fn initial_server_globals(&self, monster: u32) -> impl Iterator<Item = (&str, f32)> {
            self.monster_configs
                .get(&monster.to_string())
                .and_then(|v| v.pointer("/globalValue/initServerGlobalValues"))
                .and_then(serde_json::Value::as_object)
                .into_iter()
                .flatten()
                .filter_map(|(key, value)| {
                    let value = value.as_f64()? as f32;
                    (value.is_finite() && !key.is_empty()).then_some((key.as_str(), value))
                })
        }
        pub fn stygian_initial_pose(&self, monster: u32) -> Option<u32> {
            let cfg = self.monster_configs.get(&monster.to_string())?;
            for ptr in [
                "/initialPoses/Abyss/initialPoseID",
                "/initialPoses/Default/initialPoseID",
            ] {
                if let Some(id) = cfg
                    .pointer(ptr)
                    .and_then(|v| v.as_u64())
                    .and_then(|v| u32::try_from(v).ok())
                {
                    return Some(id);
                }
            }
            None
        }

        pub fn supports_self_damage(&self, monster: u32) -> bool {
            fn contains(node: &serde_json::Value) -> bool {
                if node["$type"] == "DamageByAttackValue"
                    && node["attackInfo"]["attackProperty"]["trueDamage"] == true
                    && node.get("otherTargets").is_none()
                    && node.get("target").is_none_or(|v| v == "Self")
                    && node.get("attacker").is_none_or(|v| v == "Self")
                {
                    return true;
                }
                match node {
                    serde_json::Value::Array(a) => a.iter().any(contains),
                    serde_json::Value::Object(o) => o.values().any(contains),
                    _ => false,
                }
            }
            self.monster_abilities
                .get(&monster.to_string())
                .is_some_and(|names| {
                    names
                        .iter()
                        .filter_map(|n| self.abilities.get(n))
                        .any(contains)
                })
        }
        pub fn route_predicates(
            &self,
            route: &NativeRoute,
            lookup: &impl Fn(&str) -> Option<f32>,
        ) -> Option<bool> {
            let mut node = self.abilities.get(&route.ability)?;
            for token in route.pointer.strip_prefix('/')?.split('/') {
                if matches!(token, "successActions" | "failActions")
                    && node["$type"] == "Predicated"
                {
                    let predicates = node
                        .get("targetPredicates")
                        .or_else(|| node.get("predicates"))?
                        .as_array()?;
                    let values = predicates
                        .iter()
                        .map(|p| Self::global_predicate(p, lookup))
                        .collect::<Option<Vec<_>>>()?;
                    let success = values.into_iter().all(|v| v);
                    if success != (token == "successActions") {
                        return Some(false);
                    }
                }
                node = if let Some(array) = node.as_array() {
                    array.get(token.parse::<usize>().ok()?)?
                } else {
                    node.get(token)?
                };
            }
            (node == &route.definition).then_some(true)
        }
        pub fn modifier_properties(
            &self,
            ability: u32,
            config: i32,
            lookup: &impl Fn(&str) -> Option<f32>,
        ) -> Option<Vec<(String, f32)>> {
            if config < 0 {
                return None;
            }
            let a = self.ability_by_hash(ability)?;
            let modifier = a["modifiers"].as_object()?.values().nth(config as usize)?;
            let Some(properties) = modifier.get("properties") else {
                return Some(Vec::new());
            };
            properties
                .as_object()?
                .iter()
                .filter_map(|(key, value)| {
                    let resolved = Self::property_value(value, &|name| {
                        lookup(name)
                            .or_else(|| a["abilitySpecials"][name].as_f64().map(|v| v as f32))
                    });
                    resolved.map(|v| (key.clone(), v))
                })
                .collect::<Vec<_>>()
                .into()
        }

        pub fn modifier_can_affect_other(&self, ability: u32, config: i32) -> bool {
            let Some(ability) = self.ability_by_hash(ability) else {
                return false;
            };
            let Some(name) = usize::try_from(config)
                .ok()
                .and_then(|index| ability["modifiers"].as_object()?.keys().nth(index))
            else {
                return false;
            };
            fn has_targeted_action(value: &serde_json::Value, name: &str) -> bool {
                if value["modifierName"] == name
                    && value["target"]
                        .as_str()
                        .is_some_and(|target| !matches!(target, "Self" | "Caster"))
                {
                    return true;
                }
                match value {
                    serde_json::Value::Object(values) => values
                        .values()
                        .any(|value| has_targeted_action(value, name)),
                    serde_json::Value::Array(values) => {
                        values.iter().any(|value| has_targeted_action(value, name))
                    }
                    _ => false,
                }
            }
            has_targeted_action(ability, name)
        }

        pub fn hp_band_states(
            &self,
            ability: &serde_json::Value,
            config: Option<i32>,
            hp_ratio: f64,
            lookup: &impl Fn(&str) -> Option<f32>,
            states: &mut BTreeMap<String, bool>,
        ) {
            if !hp_ratio.is_finite() {
                return;
            }
            let mixins = if let Some(config) = config {
                usize::try_from(config).ok().and_then(|index| {
                    ability["modifiers"].as_object()?.values().nth(index)?["modifierMixins"]
                        .as_array()
                })
            } else {
                ability["abilityMixins"].as_array()
            };
            for mixin in mixins.into_iter().flatten() {
                if !matches!(
                    mixin["$type"].as_str(),
                    Some("AttachModifierToHPPercentMixin" | "AttachModifierToHPPercentMixinV2")
                ) || mixin.get("predicates").is_some()
                    || mixin.get("otherTargets").is_some()
                    || mixin.get("target").is_some_and(|t| t != "Self")
                {
                    continue;
                }
                let (Some(values), Some(names)) = (
                    mixin["valueSteps"].as_array(),
                    mixin["modifierNameSteps"].as_array(),
                ) else {
                    continue;
                };
                if names.len() != values.len() + 1
                    || values.is_empty()
                    || !names.iter().all(|v| v.is_string())
                {
                    continue;
                }
                let Some(thresholds) = values
                    .iter()
                    .map(|v| {
                        v.as_f64().or_else(|| {
                            Self::property_value(v, &|k| {
                                lookup(k).or_else(|| {
                                    ability["abilitySpecials"][k].as_f64().map(|v| v as f32)
                                })
                            })
                            .map(f64::from)
                        })
                    })
                    .collect::<Option<Vec<_>>>()
                else {
                    continue;
                };
                if thresholds.iter().any(|v| !(0. ..=1.).contains(v))
                    || thresholds.windows(2).any(|pair| pair[0] <= pair[1])
                {
                    continue;
                }
                let selected = thresholds.iter().take_while(|v| hp_ratio <= **v).count();
                for (i, name) in names
                    .iter()
                    .filter_map(serde_json::Value::as_str)
                    .enumerate()
                {
                    if name != "Empty" && !name.is_empty() {
                        *states.entry(name.to_owned()).or_default() |= i == selected;
                    }
                }
            }
        }
        pub fn property_value(
            node: &serde_json::Value,
            lookup: &impl Fn(&str) -> Option<f32>,
        ) -> Option<f32> {
            let result = if let Some(value) = node.as_f64() {
                value as f32
            } else if let Some(name) = node.as_str() {
                lookup(name)?
            } else {
                let tokens = node.as_array()?;
                if tokens.len() > 64 {
                    return None;
                }
                let mut stack = Vec::new();
                for token in tokens {
                    match token.as_str() {
                        Some(op @ ("ADD" | "SUB" | "MUL" | "DIV")) => {
                            let right = stack.pop()?;
                            let left = stack.pop()?;
                            stack.push(match op {
                                "ADD" => left + right,
                                "SUB" => left - right,
                                "MUL" => left * right,
                                "DIV" if right != 0. => left / right,
                                _ => return None,
                            });
                        }
                        _ => stack.push(if let Some(n) = token.as_f64() {
                            n as f32
                        } else {
                            lookup(token.as_str()?)?
                        }),
                    }
                }
                if stack.len() != 1 {
                    return None;
                }
                stack[0]
            };
            result.is_finite().then_some(result)
        }
        pub fn global_predicate(
            node: &serde_json::Value,
            lookup: &impl Fn(&str) -> Option<f32>,
        ) -> Option<bool> {
            let children = || node.get("predicates")?.as_array();
            match node["$type"].as_str()? {
                "ByAny" => {
                    let values = children()?
                        .iter()
                        .map(|p| Self::global_predicate(p, lookup))
                        .collect::<Option<Vec<_>>>()?;
                    Some(values.into_iter().any(|v| v))
                }
                "ByNot" => {
                    let values = children()?
                        .iter()
                        .map(|p| Self::global_predicate(p, lookup))
                        .collect::<Option<Vec<_>>>()?;
                    Some(!values.into_iter().all(|v| v))
                }
                "ByTargetGlobalValue" => {
                    let actual = lookup(node["key"].as_str()?);
                    let expected = match node.get("value") {
                        Some(v) => Self::property_value(v, lookup)?,
                        None => 0.,
                    };
                    let value = actual.unwrap_or(0.);
                    if !value.is_finite() || !expected.is_finite() {
                        return None;
                    }
                    Some(match node["compareType"].as_str().unwrap_or("Equal") {
                        "Equal" | "NoneOrEqual" => value == expected,
                        "Greater" | "MoreThan" => value > expected,
                        "GreaterOrEqual" | "MoreThanAndEqual" => value >= expected,
                        "Less" | "LessThan" => value < expected,
                        "LessOrEqual" | "LessThanAndEqual" | "LessAndEqual" => value <= expected,
                        "NotEqual" => value != expected,
                        _ => return None,
                    })
                }
                _ => None,
            }
        }
        pub fn owns_gadget(&self, monster: u32, gadget: u32) -> bool {
            self.monster_configs
                .get(&monster.to_string())
                .and_then(|cfg| cfg["owned_gadgets"].as_array())
                .is_some_and(|ids| ids.iter().any(|v| v.as_u64() == Some(gadget.into())))
        }

        pub fn observes_gadget(&self, monster: u32, gadget: u32, level_actor: bool) -> bool {
            let Some(cfg) = self.monster_configs.get(&monster.to_string()) else {
                return false;
            };
            let listed = |field: &str| {
                cfg[field]
                    .as_array()
                    .is_some_and(|ids| ids.iter().any(|v| v.as_u64() == Some(gadget.into())))
            };
            listed("owned_gadgets")
                || listed("client_gadgets")
                || (level_actor && listed("level_gadgets"))
        }

        pub fn accepts(&self, monster: u32, name_hash: u32) -> bool {
            let index = self.index();
            matches!(index.abilities.get(&name_hash), Some(Some(_)))
                && [index.monsters.get(&monster), index.triggered.get(&monster)]
                    .into_iter()
                    .flatten()
                    .any(|names| names.contains(&name_hash))
        }
        pub fn gadget_ability(&self, gadget: u32, name_hash: u32) -> bool {
            let Some(g) = self.gadgets.get(&gadget.to_string()) else {
                return false;
            };
            let Some(root) = self.ability_by_hash(name_hash) else {
                return false;
            };
            let Some(name) = root["abilityName"].as_str() else {
                return false;
            };
            g["definition"]["abilities"]
                .as_array()
                .is_some_and(|list| list.iter().any(|entry| entry["abilityName"] == name))
                || g["triggered_abilities"]
                    .as_array()
                    .is_some_and(|list| list.iter().any(|v| v == name))
        }
        pub fn startup_ability(&self, monster: u32, instance: u32) -> Option<u32> {
            let id = monster.to_string();
            let first = *self.startup_instance_bases.get(&id)?;
            let index = usize::try_from(instance.checked_sub(first)?).ok()?;
            let row = self.monster_configs.get(&id)?["abilities"]
                .as_array()?
                .get(index)?;
            let name = row["abilityName"].as_str()?;
            let hash = crate::resource::ability_hash(name);
            (self.accepts(monster, hash) && self.ability_by_hash(hash)?["abilityName"] == name)
                .then_some(hash)
        }

        pub fn startup_affix_ability(&self, monster: u32, instance: u32) -> Option<u32> {
            let id = monster.to_string();
            let first = *self.startup_instance_bases.get(&id)?;
            let rows = self.monster_configs.get(&id)?["abilities"].as_array()?;
            let mut seen = std::collections::BTreeSet::new();
            for row in rows {
                if !seen.insert(row["abilityName"].as_str()?) {
                    return None;
                }
            }
            let (mut pre, mut post) = (Vec::new(), Vec::new());
            for aid in self.monster_definitions.get(&id)?["affix"].as_array()? {
                let affix = self.affix_definitions.get(&aid.as_u64()?.to_string())?;
                let list = if affix["preAdd"].as_bool()? {
                    &mut pre
                } else {
                    &mut post
                };
                for name in affix["abilityName"].as_array()? {
                    let name = name.as_str()?;
                    if !seen.insert(name) {
                        return None;
                    }
                    list.push(name);
                }
            }
            let start = first.checked_sub(u32::try_from(pre.len()).ok()?)?;
            if start != 2 {
                return None;
            }
            let name = if instance < first {
                pre.get(instance.checked_sub(start)? as usize)?
            } else {
                post.get(((instance - first) as usize).checked_sub(rows.len())?)?
            };
            let hash = crate::resource::ability_hash(name);
            (self.accepts(monster, hash) && self.ability_by_hash(hash)?["abilityName"] == *name)
                .then_some(hash)
        }
        pub fn server_action(&self, ability: u32, local: u32) -> Option<NativeServerAction> {
            self.server_action_with(ability, local, &|_| None)
        }
        pub fn accepts_scalar(&self, monster: u32, key: u32) -> bool {
            let index = self.index();
            self.monster_ability_hashes(monster)
                .chain(index.triggered.get(&monster).into_iter().flatten().copied())
                .any(|name| {
                    matches!(index.abilities.get(&name), Some(Some(_)))
                        && index
                            .scalars
                            .get(&name)
                            .is_some_and(|keys| keys.contains(&key))
                })
        }
        pub fn server_action_with(
            &self,
            ability: u32,
            local: u32,
            lookup: &impl Fn(&str) -> Option<f32>,
        ) -> Option<NativeServerAction> {
            let route = self.route(ability, local)?;
            match route.definition["$type"].as_str()? {
                "ServerLuaTriggerEvent"
                    if route.definition["sourceName"] == "ChangeStage"
                        && route.definition["luaCallType"] == "FromGroup" =>
                {
                    let transmit =
                        match (route.ability.as_str(), route.definition["param1"].as_f64()?) {
                            ("Monster_Metatron_S01_Stage2_Life_CombatSettings", 3.0) => 1,
                            ("Monster_Metatron_S01_Stage2_Death_CombatSettings", 4.0) => 2,
                            ("Monster_Metatron_S01_Stage2_Eon_CombatSettings", 5.0) => 3,
                            ("Monster_Metatron_S01_Stage2_Eonothem_CombatSettings", 6.0) => 4,
                            _ => return None,
                        };
                    Some(NativeServerAction::MetatronTeleport(transmit))
                }
                "ServerLuaTriggerEvent"
                    if matches!(
                        route.ability.as_str(),
                        "Monster_Metatron_S01_StageControl" | "Monster_Metatron_S01_RipSpace"
                    ) && route.definition["sourceName"] == "TeleportStage"
                        && route.definition["luaCallType"] == "FromGroup" =>
                {
                    let stage = route.definition["param1"].as_f64()?;
                    let transmit = match stage {
                        3.0 => 1,
                        4.0 => 2,
                        5.0 => 3,
                        6.0 => 4,
                        1.0 => 5,
                        _ => return None,
                    };
                    Some(NativeServerAction::MetatronTeleport(transmit))
                }
                "ServerFinishWatcherMixin" => Some(NativeServerAction::FinishWatcher {
                    watcher: u32::try_from(route.definition["watcherId"].as_u64()?).ok()?,
                }),
                "ServerLuaTriggerEvent"
                    if route.definition["sourceName"] == "ForceLeaveCombat"
                        && route.definition["luaCallType"] == "FromGroup" =>
                {
                    Some(NativeServerAction::ForceLeaveCombat)
                }
                "ServerMonsterLog"
                    if route.ability
                        == "Monster_Snegurochka_Contessa_02_IceShield_LeyLineChallenge"
                        && route.pointer == "/modifiers/IceShield_Interrupted/onAdded/0" =>
                {
                    Some(NativeServerAction::ContessaShieldBreak)
                }
                "ServerMonsterLog" => self
                    .monster_log(ability, local)
                    .map(NativeServerAction::Log),
                "CreateGadget" => {
                    let gadget = u32::try_from(route.definition["gadgetID"].as_u64()?).ok()?;
                    let by_server = route.definition["byServer"].as_bool().unwrap_or(false);
                    if let Some(entry) = self.gadgets.get(&gadget.to_string()) {
                        let raw = &entry["definition"];
                        let infinite = timer_is_infinite(&raw["timer"]);
                        Some(NativeServerAction::CreateGadget {
                            gadget,
                            by_server,
                            lifetime: (!infinite)
                                .then(|| raw["timer"]["lifeTime"].as_f64().map(|n| n as f32))
                                .flatten(),
                        })
                    } else {
                        by_server.then_some(NativeServerAction::CreateGadget {
                            gadget,
                            by_server,
                            lifetime: None,
                        })
                    }
                }
                "KillSelf"
                    if route.definition["target"] == "Target"
                        && kill_self_allowlist(&route.definition).is_some_and(|ids| {
                            ids.len() == 1 && ids[0].as_u64() == Some(42802138)
                        }) =>
                {
                    Some(NativeServerAction::KillSpine)
                }
                "KillSelf"
                    if route.ability == "Monster_Magbeast_Steppenwolf_Ice_IceShield"
                        && matches!(
                            route.pointer.as_str(),
                            "/modifiers/UNIQUE_Magbeast_Steppenwolf_Ice_ElementShield/onRemoved/1"
                                | "/modifiers/UNIQUE_Magbeast_Steppenwolf_Ice_ForceKillSelf/onAdded/0"
                        )
                        && kill_self_allowlist(&route.definition).is_some_and(|ids| {
                            ids.iter().any(|id| id.as_u64() == Some(26300509))
                        }) =>
                {
                    Some(NativeServerAction::KillStygianGuardian)
                }
                "KillSelf" if is_select_targets_by_children(&route.definition["otherTargets"]) => {
                    let target_id = route.definition["otherTargets"]["configID"]
                        .as_u64()
                        .and_then(|v| u32::try_from(v).ok());
                    if let Some(gadget) = target_id
                        && self.gadgets.contains_key(&gadget.to_string())
                        && kill_self_allowlist(&route.definition).is_none_or(|ids| {
                            ids.iter().any(|id| id.as_u64() == Some(u64::from(gadget)))
                        })
                    {
                        return Some(NativeServerAction::KillSelectedGadget { gadget });
                    }
                    Some(NativeServerAction::KillChildren {
                        monster_id: target_id,
                    })
                }
                "KillSelf"
                    if route.definition.get("target").is_none_or(|v| v == "Self")
                        && route.definition.get("otherTargets").is_none()
                        && !self.has_inherited_selector(route) =>
                {
                    if let Some(ids) = kill_self_allowlist(&route.definition) {
                        if let [id] = ids {
                            let gadget = u32::try_from(id.as_u64()?).ok()?;
                            if self.gadget_ability(gadget, ability) {
                                return Some(NativeServerAction::KillLocalSelf { gadget });
                            }
                        }
                        if !ids.iter().any(|id| {
                            self.monster_abilities
                                .get(&id.to_string())
                                .is_some_and(|names| names.contains(&route.ability))
                        }) {
                            return None;
                        }
                    }
                    Some(NativeServerAction::KillSelfMonster)
                }
                "KillGadgetV2" => {
                    let gadget =
                        u32::try_from(route.definition["gadgetInfo"]["configID"].as_u64()?).ok()?;
                    self.gadgets
                        .contains_key(&gadget.to_string())
                        .then_some(NativeServerAction::KillSelectedGadget { gadget })
                }
                "SetGlobalValueToOverrideMap" => {
                    let key = route.definition["globalValueKey"].as_str()?;
                    if key == "_MONSTER_LITOLESTES_01_MaxHP" || key.ends_with("_MaxHP") {
                        return Some(NativeServerAction::SyncHpGlobal {
                            maximum: true,
                            key: crate::resource::ability_hash(key),
                        });
                    }
                    if key == "_MONSTER_LITOLESTES_01_CurHP" || key.ends_with("_CurHP") {
                        return Some(NativeServerAction::SyncHpGlobal {
                            maximum: false,
                            key: crate::resource::ability_hash(key),
                        });
                    }
                    let override_key = route.definition["overrideMapKey"].as_str()?;
                    Some(NativeServerAction::CopyGlobalOverride {
                        key: crate::resource::ability_hash(key),
                        override_key: crate::resource::ability_hash(override_key),
                    })
                }
                "LoseHP" | "HealHP"
                    if route
                        .definition
                        .get("target")
                        .is_none_or(|v| v == "Self" || v == "Caster")
                        && route.definition.get("otherTargets").is_none()
                        && !self.has_inherited_selector(route) =>
                {
                    let specials = self
                        .abilities
                        .get(&route.ability)
                        .and_then(|ab| ab.get("abilitySpecials"));
                    let component = |field: &str, default: f32| -> Option<f32> {
                        let Some(v) = route.definition.get(field) else {
                            return Some(default);
                        };
                        Self::property_value(v, &|name| {
                            lookup(name).or_else(|| specials?.get(name)?.as_f64().map(|n| n as f32))
                        })
                        .filter(|value| *value >= 0.)
                    };
                    let ratio = component("amountByTargetMaxHPRatio", 0.)?
                        + component("amountByCasterMaxHPRatio", 0.)?;
                    let current_ratio = component("amountByTargetCurrentHPRatio", 0.)?;
                    let mut flat = component("amount", 0.)?;
                    let attack_ratio = component("amountByCasterAttackRatio", 0.)?;
                    if attack_ratio > 0. {
                        flat += attack_ratio * lookup("FIGHT_PROP_CUR_ATTACK")?;
                    }
                    if route.definition["$type"] == "HealHP" {
                        if current_ratio > 0. {
                            flat += current_ratio * lookup("FIGHT_PROP_CUR_HP")?;
                        }
                        let scale = component("healRatio", 1.)?;
                        let (flat, ratio) = (flat * scale, ratio * scale);
                        return ((0.0..=1.0).contains(&ratio)
                            && flat.is_finite()
                            && flat >= 0.
                            && (ratio > 0. || flat > 0.))
                            .then_some(NativeServerAction::HealHp { ratio, flat });
                    }
                    let limbo_ratio = component("limboByTargetMaxHPRatio", 0.)?;
                    let lethal = route
                        .definition
                        .get("lethal")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(limbo_ratio <= 0.0);
                    let valid = ratio.is_finite()
                        && current_ratio.is_finite()
                        && flat.is_finite()
                        && (0.0..=1.0).contains(&limbo_ratio)
                        && (0.0..=1.0).contains(&ratio)
                        && (0.0..=1.0).contains(&current_ratio)
                        && flat >= 0.0
                        && (ratio > 0.0 || current_ratio > 0.0 || flat > 0.0);
                    valid.then_some(NativeServerAction::LoseHp {
                        ratio,
                        current_ratio,
                        flat,
                        lethal,
                        limbo_ratio,
                    })
                }
                _ => None,
            }
        }
        pub fn selected_child_gadgets(&self, route: &NativeRoute) -> Option<Vec<u32>> {
            fn selects(node: &serde_json::Value, modifier: &str, id: u32) -> bool {
                use serde_json::Value;
                match node {
                    Value::Object(map) => {
                        (node["$type"] == "ApplyModifier"
                            && node["modifierName"] == modifier
                            && is_select_targets_by_children(&node["otherTargets"])
                            && node["otherTargets"]["configID"] == id)
                            || map.values().any(|child| selects(child, modifier, id))
                    }
                    Value::Array(items) => items.iter().any(|child| selects(child, modifier, id)),
                    _ => false,
                }
            }
            let op = &route.definition;
            if op["$type"] != "KillSelf"
                || op.get("target").is_some()
                || op.get("otherTargets").is_some()
                || self.has_inherited_selector(route)
            {
                return None;
            }
            let (modifier, _) = route.pointer.strip_prefix("/modifiers/")?.split_once('/')?;
            let root = self.abilities.get(&route.ability)?;
            let mut selected = Vec::new();
            for value in kill_self_allowlist(op)? {
                let id = u32::try_from(value.as_u64()?).ok()?;
                if !self.gadgets.contains_key(&id.to_string()) || !selects(root, modifier, id) {
                    return None;
                }
                selected.push(id);
            }
            Some(selected)
        }
        pub fn kills_own_caster(&self, route: &NativeRoute, resource: u32) -> bool {
            let op = &route.definition;
            op["$type"] == "KillSelf"
                && op
                    .get("target")
                    .is_none_or(|v| v == "Self" || v == "Caster")
                && op.get("otherTargets").is_none()
                && !self.has_inherited_selector(route)
                && kill_self_allowlist(op)
                    .is_none_or(|ids| ids.iter().any(|v| v.as_u64() == Some(resource.into())))
        }
        fn has_inherited_selector(&self, route: &NativeRoute) -> bool {
            let Some(root) = self.abilities.get(&route.ability) else {
                return true;
            };
            let mut pointer = route.pointer.as_str();
            while let Some((parent, _)) = pointer.rsplit_once('/') {
                if parent.is_empty() {
                    break;
                }
                if root
                    .pointer(parent)
                    .is_some_and(|node| node.get("otherTargets").is_some())
                {
                    return true;
                }
                pointer = parent;
            }
            false
        }
        pub fn monster_log(&self, name_hash: u32, local: u32) -> Option<[u32; 2]> {
            let route = self.route(name_hash, local)?;
            if route.definition["$type"] != "ServerMonsterLog" {
                return None;
            }
            let params = route.definition["paramList"].as_array()?;
            if params.len() != 2 {
                return None;
            }
            Some([
                u32::try_from(params[0].as_u64()?).ok()?,
                u32::try_from(params[1].as_u64()?).ok()?,
            ])
        }
        pub fn route(&self, name_hash: u32, local: u32) -> Option<&NativeRoute> {
            let index = self.index();
            if matches!(index.abilities.get(&name_hash), Some(None)) {
                return None;
            }
            self.native_routes
                .get(*index.routes.get(&(name_hash, local))?)
        }
    }
    pub fn catalog() -> &'static LegendActions {
        crate::resource::legend_combined::catalog()
    }

    pub const METATRON_LAW_STATES: [&str; 4] = [
        "_MONSTER_METATRON_S01_LAWS_LIFE_STATE_",
        "_MONSTER_METATRON_S01_LAWS_DEATH_STATE_",
        "_MONSTER_METATRON_S01_LAWS_EON_STATE_",
        "_MONSTER_METATRON_S01_LAWS_EONOTHEM_STATE_",
    ];

    pub fn metatron_trial_gadget_zone(gadget: u32) -> Option<u8> {
        match gadget {
            42917014..=42917017 => Some(1),
            42917018 | 42917033 => Some(2),
            42917019..=42917022 | 42917034 => Some(3),
            42917025..=42917030 => Some(4),
            _ => None,
        }
    }

    pub fn metatron_gadget_level(gadget: u32) -> u16 {
        let source = catalog();
        source
            .gadgets
            .get(&gadget.to_string())
            .and_then(|v| v.pointer("/definition/combat/property/level"))
            .and_then(|v| v.as_u64())
            .and_then(|v| u16::try_from(v).ok())
            .filter(|&level| level > 0)
            .unwrap_or_else(|| crate::canonical::quests::encounter_monster(703704).1)
    }

    pub fn is_beebyte_key(key: &str) -> bool {
        key.len() == 11 && key.bytes().all(|b| b.is_ascii_uppercase())
    }

    pub fn kill_self_allowlist(definition: &serde_json::Value) -> Option<&[serde_json::Value]> {
        let mut lists = definition.as_object()?.values().filter_map(|field| {
            let ids = field.as_array()?;
            (!ids.is_empty() && ids.iter().all(serde_json::Value::is_u64)).then_some(ids.as_slice())
        });
        let ids = lists.next()?;
        lists.next().is_none().then_some(ids)
    }

    pub fn timer_is_infinite(timer: &serde_json::Value) -> bool {
        if timer["lifeInfinite"].as_bool().unwrap_or(false) {
            return true;
        }
        let Some(map) = timer.as_object() else {
            return false;
        };
        let mut bools = map
            .iter()
            .filter_map(|(k, v)| (is_beebyte_key(k)).then(|| v.as_bool()).flatten());
        let first = bools.next();
        bools.next().is_none() && first == Some(true)
    }

    pub fn is_select_targets_by_children(other_targets: &serde_json::Value) -> bool {
        match other_targets["$type"].as_str() {
            Some("SelectTargetsByChildren") => true,
            Some(ty) if is_beebyte_key(ty) => other_targets["configID"].is_u64(),
            _ => false,
        }
    }

    fn unique_beebyte_f64(obj: &serde_json::Value, pred: impl Fn(f64) -> bool) -> Option<f64> {
        let mut vals = obj.as_object()?.iter().filter_map(|(k, v)| {
            let n = (is_beebyte_key(k)).then(|| v.as_f64()).flatten()?;
            (n.is_finite() && pred(n)).then_some(n)
        });
        let first = vals.next()?;
        vals.next().is_none().then_some(first)
    }

    pub fn metatron_quest_gadget_stats(gadget: u32) -> Option<[f32; 3]> {
        let source = catalog();
        let config = source.gadgets.get(&gadget.to_string())?;
        if !config["gadget"]["jsonName"]
            .as_str()?
            .starts_with("Metatron_")
        {
            return None;
        }
        let row = &config["definition"]["combat"]["property"];
        let mut stats = [
            row.get("hp")
                .and_then(serde_json::Value::as_f64)
                .or_else(|| unique_beebyte_f64(row, |v| v > 0.0))? as f32,
            row["attack"].as_f64().unwrap_or(0.) as f32,
            row["defense"].as_f64().unwrap_or(0.) as f32,
        ];
        if row.get("level").is_none() {
            let growth = if source.gadget_curves.is_empty() {
                [3199.5806, 215.77017, 2.05]
            } else {
                let curves = source
                    .gadget_curves
                    .get(&metatron_gadget_level(gadget).to_string())?;
                [
                    *curves.get("GROW_CURVE_HP")?,
                    *curves.get("GROW_CURVE_ATTACK")?,
                    *curves.get("GROW_CURVE_DEFENSE")?,
                ]
            };
            for (value, factor) in stats.iter_mut().zip(growth) {
                *value *= factor;
            }
        }
        if gadget == 42917014 {
            let props = &source.abilities.get("Metatron_S01_Flower_CommonSettings")?["modifiers"]["Metatron_S01_Flower_Property_Quest"]
                ["properties"];
            for (stat, name) in stats.iter_mut().zip([
                "Actor_MaxHPRatio",
                "Actor_AttackRatio",
                "Actor_DefenceRatio",
            ]) {
                *stat *= 1. + props[name].as_f64()? as f32;
            }
        }
        if gadget == 42917018 {
            let props = &source
                .abilities
                .get("Metatron_S01_ReviveBuff_CommonSettings")?["modifiers"]["Metatron_S01_ReviveBuff_CommonSettings"]
                ["properties"];
            stats[0] *= 1. + props["Actor_MaxHPRatio"].as_f64()? as f32;
            stats[1] *= 1. + props["Actor_AttackRatio"].as_f64()? as f32;
        }
        (stats[0] > 0. && stats.iter().all(|v| v.is_finite() && *v >= 0.)).then_some(stats)
    }

    pub fn metatron_quest_flower_hp() -> Option<f32> {
        metatron_quest_gadget_stats(42917014).map(|stats| stats[0])
    }
}

pub mod legend_combined {
    use crate::resource::legend_actions::LegendActions;
    use std::sync::OnceLock;

    fn bind_season_models(data: &mut LegendActions) {
        let Some(bytes) = crate::resource::catalogs::read_profile_resource_file("stygian.json")
        else {
            return;
        };
        let Ok(season) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            return;
        };
        let Some(defs) = season["monster_definitions"].as_object() else {
            return;
        };
        let mut bindings = Vec::new();
        for (id, row) in defs {
            if data.monster_configs.contains_key(id) && data.monster_abilities.contains_key(id) {
                continue;
            }
            let mut candidates = data.monster_definitions.iter().filter(|(key, source)| {
                data.monster_configs.contains_key(*key)
                    && data.monster_abilities.contains_key(*key)
                    && [
                        "monsterName",
                        "prefabPathHash",
                        "controllerPathHash",
                        "scriptDataPathHash",
                        "affix",
                    ]
                    .iter()
                    .all(|field| !row[*field].is_null() && row[*field] == source[*field])
            });
            if let Some((model, _)) = candidates.next()
                && candidates.next().is_none()
            {
                bindings.push((id, model.clone()));
            }
        }
        for (id, model) in bindings {
            data.monster_definitions
                .insert(id.clone(), defs[id].clone());
            data.monster_configs
                .insert(id.clone(), data.monster_configs[&model].clone());
            data.monster_abilities
                .insert(id.clone(), data.monster_abilities[&model].clone());
            if let Some(groups) = data.state_properties.get(&model).cloned() {
                data.state_properties.insert(id.clone(), groups);
            }
            if let Some(&base) = data.startup_instance_bases.get(&model) {
                data.startup_instance_bases.insert(id.clone(), base);
            }
        }
    }

    pub fn catalog() -> &'static LegendActions {
        static CATALOG: OnceLock<LegendActions> = OnceLock::new();
        CATALOG.get_or_init(|| {
            let bytes =
                crate::resource::catalogs::read_profile_resource_file("native-encounters.json")
                    .unwrap_or_default();
            let parsed =
                (!bytes.is_empty()).then(|| serde_json::from_slice::<LegendActions>(&bytes));
            if let Some(Ok(mut parsed)) = parsed {
                bind_season_models(&mut parsed);
                if let Some(rows) =
                    crate::resource::catalogs::read_profile_resource_file("quest-parties.json")
                {
                    match serde_json::from_slice::<
                        std::collections::BTreeMap<String, super::legend_actions::MirrorTeam>,
                    >(&rows)
                    {
                        Ok(teams) => parsed.mirror_teams.extend(teams),
                        Err(_) => {}
                    }
                }
                return parsed;
            }
            LegendActions {
                removal_projectiles: None,
                attachment_children: Default::default(),
                hp_rearm: Default::default(),
                state_properties: Default::default(),
                property_sources: Default::default(),
                death_gadget: None,
                index: Default::default(),
                pose_bools: Default::default(),
                extra_skills: Default::default(),
                build: String::new(),
                mirror_teams: Default::default(),
                boss_billboards: Default::default(),
                dungeon_reminders: Default::default(),
                entry_stories: Default::default(),
                level_entities: Default::default(),
                modifier_order: Default::default(),
                avatar_shields: Default::default(),
                gadget_curves: Default::default(),
                requested_ids: Vec::new(),
                monster_definitions: Default::default(),
                affix_definitions: Default::default(),
                monster_configs: Default::default(),
                abilities: Default::default(),
                monster_abilities: Default::default(),
                gadgets: Default::default(),
                native_routes: Vec::new(),
                sources_sha256: Default::default(),
                startup_instance_bases: Default::default(),
            }
        })
    }
}

pub mod monsters {
    use crate::resource::{LimitedVec, ResourceError};
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct MonsterDefinition {
        pub id: u32,
        pub hostile: bool,
        pub hp: f32,
        pub attack: f32,
        pub defense: f32,
        pub resistances: [f32; 8],
        pub equipment: LimitedVec<u32, 8>,
        pub initial_globals: LimitedVec<MonsterGlobal, 32>,
        pub curves: [u16; 3],
        pub affixes: LimitedVec<u32, 32>,
        pub title_id: u32,
        pub special_name_id: u32,
    }
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct MonsterGlobal {
        pub name: String,
        pub value: f32,
    }
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Growth {
        pub values: LimitedVec<f32, 200>,
    }
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct MonsterCatalog {
        pub build: String,
        pub sources: LimitedVec<crate::resource::SourceRecord, 8>,
        pub definitions: LimitedVec<MonsterDefinition, 8192>,
        pub growth: LimitedVec<Growth, 128>,
        pub hostile_ids: LimitedVec<u32, 8192>,
    }
    impl MonsterCatalog {
        pub fn from_profile_json(bytes: &[u8], build: &str) -> Result<Self, ResourceError> {
            use std::collections::{BTreeMap, BTreeSet};
            #[derive(Deserialize)]
            struct Profile {
                definitions: Vec<(u32, f32, f32, f32, bool, Vec<u32>)>,
                #[serde(default)]
                combat: Vec<(u32, Vec<(u32, f32)>)>,
                #[serde(default)]
                display: Vec<(u32, u32, Vec<u32>)>,
                #[serde(default)]
                equipment: Vec<(u32, Vec<u32>)>,
                #[serde(default)]
                growth_curves: BTreeMap<String, Vec<f32>>,
                #[serde(default)]
                growth_bindings: BTreeMap<u32, [String; 3]>,
                #[serde(default)]
                hostile_ids: Vec<u32>,
                #[serde(default)]
                initial_globals: BTreeMap<u32, Vec<(String, f32)>>,
            }
            let profile: Profile =
                serde_json::from_slice(bytes).map_err(|_| ResourceError::Format)?;
            let mut growth: Vec<Growth> = Vec::new();
            let mut curve_ids: BTreeMap<String, u16> = BTreeMap::new();
            let identity_idx = 0u16;
            growth.push(Growth {
                values: LimitedVec::new(vec![1.0; 200])?,
            });
            curve_ids.insert(String::new(), identity_idx);
            for (name, values) in profile.growth_curves {
                if values.len() != 200 || values.iter().any(|v| !v.is_finite() || *v < 0.0) {
                    continue;
                }
                if let Ok(idx) = u16::try_from(growth.len()) {
                    growth.push(Growth {
                        values: LimitedVec::new(values)?,
                    });
                    curve_ids.insert(name, idx);
                }
            }
            let combat_map: BTreeMap<u32, Vec<(u32, f32)>> = profile.combat.into_iter().collect();
            let display_map: BTreeMap<u32, (u32, u32)> = profile
                .display
                .into_iter()
                .map(|(id, title_id, snames)| {
                    (id, (title_id, snames.first().copied().unwrap_or(0)))
                })
                .collect();
            let equip_map: BTreeMap<u32, Vec<u32>> = profile.equipment.into_iter().collect();
            let hostile_set: BTreeSet<u32> = profile.hostile_ids.into_iter().collect();

            let mut definitions = Vec::with_capacity(profile.definitions.len());
            for (id, hp, attack, defense, elite, affixes) in profile.definitions {
                if id == 0
                    || ![hp, attack, defense]
                        .iter()
                        .all(|v| v.is_finite() && *v >= 0.0)
                {
                    continue;
                }
                let mut curves = [identity_idx; 3];
                if let Some(names) = profile.growth_bindings.get(&id) {
                    for (slot, name) in names.iter().enumerate() {
                        let Some(&index) = curve_ids.get(name) else {
                            return Err(ResourceError::Validation);
                        };
                        curves[slot] = index;
                    }
                } else if hostile_set.contains(&id) {
                    return Err(ResourceError::Validation);
                }
                let mut resistances = [0.0f32; 8];
                if let Some(res_rows) = combat_map.get(&id) {
                    for &(prop_id, val) in res_rows {
                        let slot = match prop_id {
                            29 => Some(0),
                            50 => Some(1),
                            51 => Some(2),
                            52 => Some(3),
                            53 => Some(4),
                            54 => Some(5),
                            55 => Some(6),
                            56 => Some(7),
                            _ => None,
                        };
                        if let Some(idx) = slot
                            && val.is_finite()
                        {
                            resistances[idx] = val;
                        }
                    }
                }
                let (title_id, special_name_id) = display_map.get(&id).copied().unwrap_or((0, 0));
                let eq_vec: Vec<u32> = equip_map
                    .get(&id)
                    .map(|v| v.iter().copied().take(8).collect())
                    .unwrap_or_default();
                let aff_vec: Vec<u32> = affixes.into_iter().take(32).collect();
                let globals_vec: Vec<MonsterGlobal> = profile
                    .initial_globals
                    .get(&id)
                    .map(|rows| {
                        rows.iter()
                            .filter(|(k, v)| !k.is_empty() && k.len() <= 256 && v.is_finite())
                            .take(32)
                            .map(|(name, value)| MonsterGlobal {
                                name: name.clone(),
                                value: *value,
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let hostile = if !hostile_set.is_empty() {
                    hostile_set.contains(&id)
                } else {
                    elite && hp > 0.0
                };
                definitions.push(MonsterDefinition {
                    id,
                    hostile,
                    hp,
                    attack,
                    defense,
                    resistances,
                    equipment: LimitedVec::new(eq_vec)?,
                    initial_globals: LimitedVec::new(globals_vec)?,
                    curves,
                    affixes: LimitedVec::new(aff_vec)?,
                    title_id,
                    special_name_id,
                });
            }
            definitions.sort_by_key(|d| d.id);
            definitions.dedup_by_key(|d| d.id);
            let hostile_ids: Vec<u32> = definitions
                .iter()
                .filter(|d| d.hostile && d.hp > 0.0)
                .map(|d| d.id)
                .collect();
            let catalog = Self {
                build: build.into(),
                sources: LimitedVec::new(Vec::new())?,
                definitions: LimitedVec::new(definitions)?,
                growth: LimitedVec::new(growth)?,
                hostile_ids: LimitedVec::new(hostile_ids)?,
            };
            catalog.validate()?;
            Ok(catalog)
        }

        pub fn apply_profile_growth(&mut self, bytes: &[u8]) -> Result<usize, ResourceError> {
            use std::collections::BTreeMap;
            #[derive(Deserialize)]
            struct Profile {
                definitions: Vec<(u32, f32, f32, f32, bool, Vec<u32>)>,
                #[serde(default)]
                growth_curves: BTreeMap<String, Vec<f32>>,
                #[serde(default)]
                growth_bindings: BTreeMap<u32, [String; 3]>,
            }
            let profile: Profile =
                serde_json::from_slice(bytes).map_err(|_| ResourceError::Format)?;
            if profile.growth_bindings.is_empty() {
                return Ok(0);
            }
            let mut updated = self.clone();
            let mut growth = self.growth.as_slice().to_vec();
            let mut definitions = self.definitions.as_slice().to_vec();
            let mut curve_ids = BTreeMap::new();
            for name in profile.growth_bindings.values().flatten() {
                if curve_ids.contains_key(name) {
                    continue;
                }
                let values = if name.is_empty() {
                    vec![1.0; 200]
                } else {
                    profile
                        .growth_curves
                        .get(name)
                        .ok_or(ResourceError::Validation)?
                        .clone()
                };
                let index = u16::try_from(growth.len()).map_err(|_| ResourceError::Limit)?;
                growth.push(Growth {
                    values: LimitedVec::new(values)?,
                });
                curve_ids.insert(name, index);
            }
            let mut count = 0;
            for (id, hp, attack, defense, _, _) in profile.definitions {
                let Some(curves) = profile.growth_bindings.get(&id) else {
                    continue;
                };
                let Ok(index) = definitions.binary_search_by_key(&id, |def| def.id) else {
                    continue;
                };
                let definition = &mut definitions[index];
                definition.hp = hp;
                definition.attack = attack;
                definition.defense = defense;
                definition.curves = curves.each_ref().map(|curve| curve_ids[curve]);
                count += 1;
            }
            updated.definitions = LimitedVec::new(definitions)?;
            updated.growth = LimitedVec::new(growth)?;
            updated.validate()?;
            *self = updated;
            Ok(count)
        }

        pub fn get(&self, id: u32) -> Option<&MonsterDefinition> {
            let rows = self.definitions.as_slice();
            rows.binary_search_by_key(&id, |r| r.id)
                .ok()
                .map(|i| &rows[i])
        }
        pub fn stats(&self, id: u32, level: u16) -> Option<[f32; 3]> {
            if !(1..=200).contains(&level) {
                return None;
            }
            let d = self.get(id)?;
            let base = [d.hp, d.attack, d.defense];
            let mut values = base;
            for (i, value) in values.iter_mut().enumerate() {
                *value *= *self
                    .growth
                    .as_slice()
                    .get(usize::from(d.curves[i]))?
                    .values
                    .as_slice()
                    .get(usize::from(level - 1))?;
            }
            Some(values)
        }
        pub fn validate(&self) -> Result<(), ResourceError> {
            let rows = self.definitions.as_slice();
            if self.build.is_empty()
                || self.build.len() > 64
                || !self
                    .build
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
                || rows.is_empty()
                || self.hostile_ids.as_slice().is_empty()
                || !rows.windows(2).all(|w| w[0].id < w[1].id)
            {
                return Err(ResourceError::Validation);
            }
            for g in self.growth.as_slice() {
                if g.values.as_slice().len() != 200
                    || g.values
                        .as_slice()
                        .iter()
                        .any(|v| !v.is_finite() || *v < 0.)
                {
                    return Err(ResourceError::Validation);
                }
            }
            for d in rows {
                if d.id == 0
                    || [d.hp, d.attack, d.defense]
                        .iter()
                        .any(|v| !v.is_finite() || *v < 0.)
                    || d.curves
                        .iter()
                        .any(|i| usize::from(*i) >= self.growth.as_slice().len())
                    || d.resistances.iter().any(|v| !v.is_finite())
                    || d.initial_globals
                        .as_slice()
                        .iter()
                        .any(|g| g.name.is_empty() || g.name.len() > 256 || !g.value.is_finite())
                {
                    return Err(ResourceError::Validation);
                }
                for level in [1, 200] {
                    if self
                        .stats(d.id, level)
                        .is_none_or(|s| s.iter().any(|v| !v.is_finite()))
                    {
                        return Err(ResourceError::Validation);
                    }
                }
            }
            if !self.hostile_ids.as_slice().windows(2).all(|w| w[0] < w[1])
                || self
                    .hostile_ids
                    .as_slice()
                    .iter()
                    .any(|id| self.get(*id).is_none_or(|d| !d.hostile))
            {
                return Err(ResourceError::Validation);
            }
            Ok(())
        }
        pub fn encode(&self) -> Result<Vec<u8>, ResourceError> {
            self.validate()?;
            let body = postcard::to_allocvec(self)?;
            if body.len() > 4 * 1024 * 1024 {
                return Err(ResourceError::Limit);
            }
            let mut out = b"ASTRMON3".to_vec();
            out.extend_from_slice(&xxhash_rust::xxh3::xxh3_64(&body).to_le_bytes());
            out.extend(body);
            Ok(out)
        }
        pub fn decode(bytes: &[u8]) -> Result<Self, ResourceError> {
            if bytes.len() < 16 || bytes.len() > 4 * 1024 * 1024 || &bytes[..8] != b"ASTRMON3" {
                return Err(ResourceError::Format);
            }
            let hash =
                u64::from_le_bytes(bytes[8..16].try_into().map_err(|_| ResourceError::Format)?);
            if hash != xxhash_rust::xxh3::xxh3_64(&bytes[16..]) {
                return Err(ResourceError::Format);
            }
            let (catalog, tail) = postcard::take_from_bytes::<Self>(&bytes[16..])?;
            if !tail.is_empty() {
                return Err(ResourceError::Format);
            }
            catalog.validate()?;
            Ok(catalog)
        }
    }
}

pub mod ores {
    pub struct Ore {
        pub id: u32,
        pub ability: &'static str,
        pub modifier: &'static str,
        pub durability: f32,
        pub combat_hp: f32,
        pub voxel: bool,
    }
    pub const ORES: [Ore; 4] = [
        Ore {
            id: 70520001,
            ability: "SceneObj_Gather_Default_Ore",
            modifier: "Gather_Ore",
            durability: 10.0,
            combat_hp: 99999.0,
            voxel: false,
        },
        Ore {
            id: 70520002,
            ability: "SceneObj_Gather_Default_Mithril",
            modifier: "Gather_Mithril",
            durability: 10.0,
            combat_hp: 99999.0,
            voxel: false,
        },
        Ore {
            id: 70520003,
            ability: "SceneObj_Gather_Advance_Ore_Interact",
            modifier: "NormalModifier",
            durability: 100.0,
            combat_hp: 99999.0,
            voxel: false,
        },
        Ore {
            id: 70520019,
            ability: "SceneObj_Gather_MagicOre_Interact",
            modifier: "NormalModifier",
            durability: 100.0,
            combat_hp: 99999.0,
            voxel: false,
        },
    ];
    pub const VOXEL_ROCKS: [Ore; 2] = [
        Ore {
            id: 73151005,
            ability: "SceneObj_Area_Zd_Property_Ani_Prop_IceCraftedPickaxe_VoxelRock_01",
            modifier: "VoxelRockHandler",
            durability: 0.0,
            combat_hp: 20.0,
            voxel: true,
        },
        Ore {
            id: 73151008,
            ability: "SceneObj_Area_Zd_Property_Ani_Prop_IceCraftedPickaxe_VoxelRock_01",
            modifier: "VoxelRockHandler",
            durability: 0.0,
            combat_hp: 20.0,
            voxel: true,
        },
    ];
    pub const VOXEL_SCENE_ROCK: Ore = Ore {
        id: 73151018,
        ability: "SceneObj_Area_Zd_Property_Ani_Prop_IceCraftedPickaxe_VoxelRock_01",
        modifier: "VoxelRockHandler",
        durability: 0.0,
        combat_hp: 20.0,
        voxel: true,
    };
    pub const VOXEL_SCENE_GROUP: u32 = 133722167;
    pub const VOXEL_SCENE_CONFIG: u32 = 167016;
    pub fn get(id: u32) -> Option<&'static Ore> {
        ORES.iter()
            .chain(VOXEL_ROCKS.iter())
            .chain([
                &VOXEL_SCENE_ROCK,
                &PICKAXE,
                &PICKAXE_BASE,
                &SNOW_FAIRY_SHOP,
                &STAR_SUPERCONDUCTOR_FIELD,
            ])
            .find(|ore| ore.id == id)
    }

    pub const MATERIAL_IDS: [u32; 5] = [101001, 101002, 101003, 101004, 101285];
    pub const PICKAXE: Ore = Ore {
        id: 73151003,
        ability: "SceneObj_Area_Zd_Property_Ani_Prop_IceCraftedPickaxe_01",
        modifier: "",
        durability: 0.0,
        combat_hp: 20.0,
        voxel: true,
    };

    pub const CARRIED_PICKAXE_ID: u32 = 73151042;

    pub const PICKAXE_BASE: Ore = Ore {
        id: 73151004,
        ability: "SceneObj_Area_Zd_Property_Ani_Prop_IceCraftedPickaxe_Base_01",
        modifier: "StateMachineHandler",
        durability: 0.0,
        combat_hp: 99999.0,
        voxel: true,
    };
    pub const SNOW_FAIRY_SHOP: Ore = Ore {
        id: 73174086,
        ability: "SceneObj_Area_Zd_Property_Ani_Prop_JackFrostShop_01",
        modifier: "",
        durability: 0.0,
        combat_hp: 99999.0,
        voxel: true,
    };

    pub const VOXEL_DROP_TYPE: u32 = 0;
    pub const VOXEL_CHECK_PERCENTAGE: f32 = 0.0;
    pub const VOXEL_DROP_SUBFIELD: &str = "VoxelRock_Once";
    pub const VOXEL_EQUAL_REWARDS: [(u32, u32); 4] = [
        (101001, 70560002),
        (101002, 70560003),
        (101003, 70560004),
        (101004, 70540030),
    ];

    pub const VOXEL_DESTROY_DELAY_MS: u64 = 500;

    pub const STAR_SUPERCONDUCTOR_FIELD: Ore = Ore {
        id: 70950236,
        ability: "ElementAbility_StarSuperconductor_Field",
        modifier: "",
        durability: 0.0,
        combat_hp: 99999.0,
        voxel: false,
    };
}

pub mod shops {
    use serde::Deserialize;
    use std::collections::BTreeMap;
    use std::sync::OnceLock;

    #[derive(Deserialize)]
    pub struct Cost {
        pub id: u32,
        pub count: u32,
    }

    #[derive(Deserialize)]
    pub struct Goods {
        pub shop_type: u32,
        pub goods_id: u32,
        pub item_id: u32,
        pub item_count: u32,
        pub stack_limit: u32,
        pub costs: Vec<Cost>,
        pub buy_limit: u32,
        pub min_level: u32,
        pub max_level: u32,
        pub begin_time: u32,
        pub end_time: u32,
        pub precondition: String,
    }

    #[derive(Deserialize)]
    struct ProfileShopFile {
        #[serde(default)]
        shops: Vec<ProfileShop>,
    }

    #[derive(Deserialize)]
    struct ProfileShop {
        shop_type: u32,
        #[serde(default)]
        goods: Vec<ProfileGoods>,
    }

    #[derive(Deserialize)]
    struct ProfileGoods {
        goods_id: u32,
        item_id: u32,
        #[serde(default)]
        item_count: u32,
        #[serde(default)]
        buy_limit: u32,
        #[serde(default)]
        min_level: u32,
        #[serde(default)]
        max_level: u32,
        #[serde(default)]
        begin_time: u32,
        #[serde(default)]
        end_time: u32,
        #[serde(default)]
        precondition: String,
        #[serde(default)]
        scoin: u32,
        #[serde(default)]
        hcoin: u32,
        #[serde(default)]
        mcoin: u32,
        #[serde(default)]
        cost_items: Vec<ProfileCostItem>,
    }

    #[derive(Deserialize)]
    struct ProfileCostItem {
        id: u32,
        count: u32,
    }

    fn parse_profile_shops(bytes: &[u8]) -> BTreeMap<u32, Vec<Goods>> {
        let mut out: BTreeMap<u32, Vec<Goods>> = BTreeMap::new();
        let Ok(file) = serde_json::from_slice::<ProfileShopFile>(bytes) else {
            return out;
        };
        for shop in file.shops {
            let entry = out.entry(shop.shop_type).or_default();
            for g in shop.goods {
                let mut costs = Vec::new();
                if g.scoin > 0 {
                    costs.push(Cost {
                        id: 202,
                        count: g.scoin,
                    });
                }
                if g.hcoin > 0 {
                    costs.push(Cost {
                        id: 201,
                        count: g.hcoin,
                    });
                }
                if g.mcoin > 0 {
                    costs.push(Cost {
                        id: 203,
                        count: g.mcoin,
                    });
                }
                for c in g.cost_items {
                    if c.id > 0 && c.count > 0 {
                        costs.push(Cost {
                            id: c.id,
                            count: c.count,
                        });
                    }
                }
                let precondition = if g.precondition == "SHOP_PRECONDITION_NONE" {
                    String::new()
                } else {
                    g.precondition
                };
                entry.push(Goods {
                    shop_type: shop.shop_type,
                    goods_id: g.goods_id,
                    item_id: g.item_id,
                    item_count: g.item_count.max(1),
                    stack_limit: 9999,
                    costs,
                    buy_limit: g.buy_limit,
                    min_level: g.min_level,
                    max_level: g.max_level,
                    begin_time: g.begin_time,
                    end_time: g.end_time,
                    precondition,
                });
            }
        }
        out
    }

    pub fn catalogue() -> &'static BTreeMap<u32, Vec<Goods>> {
        static DATA: OnceLock<BTreeMap<u32, Vec<Goods>>> = OnceLock::new();
        DATA.get_or_init(|| {
            crate::resource::catalogs::read_profile_resource_file("shops.json")
                .map(|bytes| parse_profile_shops(&bytes))
                .unwrap_or_default()
        })
    }

    pub fn remainder_available(shop_type: u32, history: &[(u32, u32)]) -> bool {
        catalogue().get(&shop_type).is_some_and(|rows| {
            let limited: Vec<_> = rows
                .iter()
                .filter(|g| g.buy_limit > 0 && g.precondition.is_empty())
                .collect();
            !limited.is_empty()
                && limited.iter().all(|g| {
                    history
                        .iter()
                        .any(|(id, n)| *id == g.goods_id && *n >= g.buy_limit)
                })
        })
    }
}

pub mod snezhnaya_content {
    use serde::Deserialize;
    use std::sync::OnceLock;

    #[derive(Debug, Deserialize)]
    pub struct Creature {
        pub id: u32,
        pub gadgets: Vec<u32>,
    }
    #[derive(Debug, Deserialize)]
    pub struct Skin {
        pub creature: u32,
        pub gadget: u32,
    }
    #[derive(Debug, Deserialize)]
    pub struct Topic {
        pub id: u32,
        #[serde(default)]
        pub messages: Vec<u32>,
        #[serde(default)]
        pub options: Vec<u32>,
        #[serde(default)]
        pub cursor: u32,
    }
    #[derive(Debug, Deserialize)]
    pub struct Text {
        pub id: u32,
    }
    #[derive(Debug, Deserialize)]
    pub struct TrainTrack {
        pub id: u32,
        #[serde(default)]
        pub stations: Vec<u32>,
        #[serde(default)]
        pub gadget: u32,
    }
    #[derive(Debug, Deserialize)]
    pub struct BookChunk {
        pub id: u32,
        #[serde(default)]
        pub quotes: Vec<u32>,
    }
    #[derive(Debug, Deserialize)]
    pub struct RangeObject {
        pub gadget: u32,
        pub position: [f32; 3],
        pub rotation: [f32; 3],
        pub interactive: bool,
    }
    #[derive(Debug, Default, Deserialize)]
    pub struct ShootingRange {
        #[serde(default)]
        pub travelers: std::collections::BTreeMap<u32, u32>,
        #[serde(default)]
        pub initial_weapon: u32,
        #[serde(default)]
        pub initial_level: u32,
        #[serde(default)]
        pub glasses: u32,
        #[serde(default)]
        pub objects: Vec<RangeObject>,
        #[serde(default)]
        pub dungeon: u32,
        #[serde(default)]
        pub scene: u32,
        #[serde(default)]
        pub point: u32,
        #[serde(default)]
        pub position: [f32; 3],
        #[serde(default)]
        pub rotation: [f32; 3],
    }
    #[derive(Debug, Deserialize)]
    pub struct MercenaryLevel {
        #[serde(default)]
        pub factors: Vec<u32>,
        pub id: u32,
        #[serde(default)]
        pub dungeon: u32,
        #[serde(default)]
        pub scene: u32,
        #[serde(default)]
        pub gallery: u32,
        #[serde(default)]
        pub point: u32,
        #[serde(default)]
        pub position: [f32; 3],
        #[serde(default)]
        pub rotation: [f32; 3],
    }
    #[derive(Debug, Deserialize)]
    pub struct Content {
        pub shooting_range: ShootingRange,
        pub mercenaries: Vec<MercenaryLevel>,
        pub types: Vec<Creature>,
        pub skins: Vec<Skin>,
        pub texts: Vec<Text>,
        pub topics: Vec<Topic>,
        pub train_tracks: Vec<TrainTrack>,
        pub train_curves: Vec<u32>,
        pub tps_stamina_limit: u32,
        pub snezhnaya_energy_limit: u32,
        pub train_stations: Vec<u32>,
        pub book_chunks: Vec<BookChunk>,
    }

    #[derive(Deserialize)]
    struct ProfileIceType {
        id: u32,
        #[serde(default)]
        gadgets: Vec<u32>,
    }

    #[derive(Deserialize)]
    struct ProfileGauges {
        #[serde(default)]
        tps_stamina_limit: u32,
        #[serde(default)]
        snezhnaya_energy_limit: u32,
    }

    #[derive(Deserialize)]
    struct ProfileSnezhnaya {
        #[serde(default)]
        shooting_range: Option<ShootingRange>,
        #[serde(default)]
        ice_types: Vec<ProfileIceType>,
        #[serde(default)]
        ice_skins: Vec<Skin>,
        #[serde(default)]
        topics: Vec<Topic>,
        #[serde(default)]
        train_tracks: Vec<u32>,
        #[serde(default)]
        train_stations: Vec<u32>,
        #[serde(default)]
        mercenaries: Vec<u32>,
        #[serde(default)]
        mercenary_levels: Vec<MercenaryLevel>,
        #[serde(default)]
        gauges: Option<ProfileGauges>,
    }

    fn load_content() -> Option<Content> {
        let bytes =
            crate::resource::catalogs::read_profile_resource_file("snezhnaya-content.json")?;
        let raw: ProfileSnezhnaya = serde_json::from_slice(&bytes).ok()?;
        let train_curves = crate::resource::train_arrivals::current_profile()
            .map(|p| p.curves.iter().map(|c| c.curve).collect())
            .unwrap_or_default();
        Some(Content {
            shooting_range: raw.shooting_range.unwrap_or_default(),
            mercenaries: if !raw.mercenary_levels.is_empty() {
                raw.mercenary_levels
            } else {
                raw.mercenaries
                    .into_iter()
                    .map(|id| MercenaryLevel {
                        factors: Vec::new(),
                        id,
                        dungeon: 0,
                        scene: 0,
                        gallery: 0,
                        point: 0,
                        position: [0.0; 3],
                        rotation: [0.0; 3],
                    })
                    .collect()
            },
            types: raw
                .ice_types
                .into_iter()
                .map(|t| Creature {
                    id: t.id,
                    gadgets: t.gadgets,
                })
                .collect(),
            skins: raw.ice_skins,
            texts: Vec::new(),
            topics: raw.topics,
            train_tracks: raw
                .train_tracks
                .into_iter()
                .map(|id| TrainTrack {
                    id,
                    stations: Vec::new(),
                    gadget: 0,
                })
                .collect(),
            train_curves,
            tps_stamina_limit: raw.gauges.as_ref().map_or(200, |g| g.tps_stamina_limit),
            snezhnaya_energy_limit: raw
                .gauges
                .as_ref()
                .map_or(100, |g| g.snezhnaya_energy_limit),
            train_stations: raw.train_stations,
            book_chunks: Vec::new(),
        })
    }

    pub fn range() -> Option<&'static ShootingRange> {
        let range = &content()?.shooting_range;
        (range.scene != 0
            && range.point != 0
            && range.dungeon != 0
            && !range.travelers.is_empty()
            && range.glasses != 0
            && range.initial_weapon != 0
            && range.initial_level > 0)
            .then_some(range)
    }

    impl ShootingRange {
        pub fn has_weapons(
            &self,
            roster: &astralia_core::domain::RosterPolicy,
            scene: u32,
        ) -> bool {
            scene == self.scene
                || is_tps_dungeon(scene)
                || roster.all_owned
                || roster
                    .materials
                    .iter()
                    .any(|&(id, count)| id == self.glasses && count > 0)
        }
    }

    pub fn trial_level(avatar: u32) -> Option<u32> {
        range()
            .filter(|range| range.travelers.values().any(|&form| form == avatar))
            .map(|range| range.initial_level)
    }

    pub fn is_range(scene: u32) -> bool {
        range().is_some_and(|r| r.scene == scene)
    }

    pub fn challenge(level: u32) -> Option<&'static MercenaryLevel> {
        content()?.mercenaries.iter().find(|row| {
            row.id != 0 && row.id == level && row.scene != 0 && row.dungeon != 0 && row.point != 0
        })
    }

    pub fn is_tps_dungeon(scene: u32) -> bool {
        is_range(scene)
            || (scene != 0
                && content().is_some_and(|catalog| {
                    catalog
                        .mercenaries
                        .iter()
                        .any(|row| row.scene == scene && row.dungeon != 0)
                }))
    }

    pub fn content() -> Option<&'static Content> {
        static CONTENT: OnceLock<Option<Content>> = OnceLock::new();
        CONTENT.get_or_init(load_content).as_ref()
    }
}

pub mod stamina {
    use serde::Deserialize;
    use std::collections::BTreeMap;
    #[derive(Clone, PartialEq, prost::Message)]
    pub struct SkillStaminaSpent {
        #[prost(uint32, tag = "1")]
        pub skill: u32,
        #[prost(float, tag = "2")]
        pub cost: f32,
    }

    pub fn rules() -> Option<&'static Rules> {
        crate::resource::catalogs::stamina::rules()
    }
    #[derive(Debug, Deserialize)]
    pub struct Anastasya {
        pub avatar: u32,
        pub ability: String,
        pub config: i32,
        pub properties: BTreeMap<String, f64>,
    }
    #[derive(Debug, Deserialize)]
    pub struct Rules {
        #[serde(default)]
        pub motions: BTreeMap<i32, String>,
        #[serde(default)]
        pub skill_costs: BTreeMap<u32, f64>,
        #[serde(default)]
        pub known_skills: std::collections::BTreeSet<u32>,
        pub constants: BTreeMap<String, Vec<f64>>,
        pub recovery: BTreeMap<String, f64>,
        pub anastasya: Anastasya,
        pub innate_reductions: Vec<InnateReduction>,
    }
    #[derive(Debug, Deserialize)]
    pub struct InnateReduction {
        pub ability: String,
        pub avatars: Vec<u32>,
        pub ratio: f64,
        pub states: Vec<String>,
    }
    impl Rules {
        pub fn motion(&self, id: i32) -> Option<&str> {
            self.motions.get(&id).map(String::as_str)
        }

        pub fn motion_id(&self, name: &str) -> Option<i32> {
            self.motions
                .iter()
                .find_map(|(&id, symbol)| (symbol == name).then_some(id))
        }

        pub fn climb_cost(&self, pitch: f32, jump: bool) -> Option<f64> {
            if !pitch.is_finite() {
                return None;
            }
            let incline = f64::from(pitch).to_radians().sin().acos().to_degrees();
            let angle = incline - 50.0;
            let key = if jump {
                "CONST_VALUE_CLIMB_JUMP_COST_STAMINA_FORMULA"
            } else {
                "CONST_VALUE_CLIMB_COST_STAMINA_FORMULA"
            };
            let terms = self.constants.get(key)?.as_slice();
            if !terms.iter().all(|x| x.is_finite()) {
                return None;
            }
            let (value, lo, hi) = match terms {
                [a, b, lo, hi] if jump => (a + angle * b, *lo, *hi),
                [a, b, c, lo, hi] if !jump => (a + angle * (b + angle * c), *lo, *hi),
                _ => return None,
            };
            (lo >= 0. && hi >= lo && value.is_finite()).then(|| value.clamp(lo, hi))
        }
        pub fn maximum(&self) -> Option<u32> {
            let points = self.constant("STAMINA_LIMIT") + self.constant("EXTRA_STAMINA_LIMIT");
            (points.is_finite() && points > 0. && points <= u32::MAX as f64 / 100.)
                .then_some((points * 100.).round() as u32)
        }
        pub fn valid(&self) -> bool {
            if self.motion_id("MotionStandby").is_none()
                || self.motion_id("MotionClimb").is_none()
                || self.climb_cost(0., false).is_none()
                || self.climb_cost(0., true).is_none()
            {
                return false;
            }
            self.maximum().is_some()
                && [
                    "DASH_COST_STAMINA",
                    "DASH_BS_COST_STAMINA",
                    "FLY_COST_STAMINA",
                    "STAMINA_RECOVER_WAIT_TIME",
                    "SWIM_COST_STAMINA",
                    "SWIM_DASH_COST_STAMINA",
                    "SWIM_DASH_COST_STAMINA_PER_SECOND",
                    "CROUCH_ROLL_COST_STAMINA",
                ]
                .iter()
                .all(|name| {
                    let value = self.constant(name);
                    value.is_finite() && value > 0.
                })
                && self.recovery(self.anastasya.avatar) > 0.
                && self.recovery.values().all(|v| v.is_finite() && *v >= 0.)
                && ["Actor_CostDashBsStaminaDelta", "Actor_CostDashStaminaDelta"]
                    .iter()
                    .all(|key| {
                        self.anastasya
                            .properties
                            .get(*key)
                            .is_some_and(|v| v.is_finite() && *v >= 0.)
                    })
                && self.innate_reductions.iter().all(|r| {
                    r.ratio.is_finite()
                        && (-1. ..=0.).contains(&r.ratio)
                        && !r.states.is_empty()
                        && !r.avatars.is_empty()
                })
        }
        pub fn constant(&self, name: &str) -> f64 {
            self.constants
                .get(&format!("CONST_VALUE_{name}"))
                .and_then(|v| v.first())
                .copied()
                .unwrap_or(0.)
        }
        pub fn recovery(&self, avatar: u32) -> f64 {
            self.recovery
                .get(&avatar.to_string())
                .copied()
                .unwrap_or(0.)
        }
        pub fn innate_cost_ratio(&self, team: &[u32; 4], state: &str) -> f64 {
            self.innate_reductions
                .iter()
                .filter(|r| {
                    r.states.iter().any(|s| s == state)
                        && r.avatars.iter().any(|a| team.contains(a))
                })
                .map(|r| r.ratio)
                .fold(0., f64::min)
        }
    }
}

pub mod tps {
    use serde::Deserialize;
    use std::collections::BTreeMap;
    use std::sync::OnceLock;

    #[derive(Debug, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Weapon {
        pub id: u32,
        pub gadget_id: u32,
        pub ammo_slot_ids: Vec<u32>,
        pub tps_weapon_base_affix: Vec<u32>,
        pub tps_weapon_type: String,
    }
    impl Weapon {
        pub fn grenade(&self) -> bool {
            self.tps_weapon_type == "TPS_WEAPON_TYPE_GRENADE"
        }
    }
    #[derive(Debug, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Ammunition {
        pub id: u32,
        pub ammo_slot_ids: Vec<u32>,
        pub tps_ammo_limit: u32,
    }
    #[derive(Debug)]
    pub struct Catalog {
        pub weapons: Vec<Weapon>,
        pub ammunition: Vec<Ammunition>,
    }
    impl Catalog {
        pub fn weapon(&self, id: u32) -> Option<&Weapon> {
            self.weapons.iter().find(|w| w.id == id)
        }
        pub fn pool_for_slot(&self, slot: u32) -> Option<&Ammunition> {
            self.ammunition
                .iter()
                .find(|p| p.ammo_slot_ids.contains(&slot))
        }
        pub fn resolve_loadout(
            &self,
            player: u32,
            guids: &[u64],
            owned: &[u32],
        ) -> Option<Vec<u32>> {
            let ids = guids
                .iter()
                .map(|&requested| {
                    owned
                        .iter()
                        .copied()
                        .find(|&item| guid(player, item) == requested)
                })
                .collect::<Option<Vec<_>>>()?;
            self.valid_loadout(&ids, owned).then_some(ids)
        }
        pub fn valid_loadout(&self, ids: &[u32], owned: &[u32]) -> bool {
            if ids.len() > 3 {
                return false;
            }
            let mut guns = 0;
            let mut grenades = 0;
            for (index, id) in ids.iter().enumerate() {
                let Some(weapon) = self.weapon(*id) else {
                    return false;
                };
                if !owned.contains(id) || ids[..index].contains(id) {
                    return false;
                }
                if weapon.grenade() {
                    grenades += 1;
                } else {
                    guns += 1;
                }
            }
            guns <= 2 && grenades <= 1
        }
        pub fn full_reserves(&self) -> BTreeMap<u32, u32> {
            self.ammunition
                .iter()
                .map(|p| (p.id, p.tps_ammo_limit))
                .collect()
        }
        pub fn apply_reserve_changes(
            &self,
            reserves: &mut BTreeMap<u32, u32>,
            changes: &[(u32, i32)],
        ) -> bool {
            if changes.len() > self.ammunition.len() {
                return false;
            }
            let mut proposed = reserves.clone();
            for (index, (id, delta)) in changes.iter().enumerate() {
                let Some(pool) = self.ammunition.iter().find(|p| p.id == *id) else {
                    return false;
                };
                if changes[..index].iter().any(|(previous, _)| previous == id) {
                    return false;
                }
                let current = reserves.get(id).copied().unwrap_or(0);
                let next = i64::from(current) + i64::from(*delta);
                if next < 0 || next > i64::from(pool.tps_ammo_limit) {
                    return false;
                }
                proposed.insert(*id, next as u32);
            }
            *reserves = proposed;
            true
        }
    }

    #[derive(Debug, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Accessory {
        pub id: u32,
        pub tps_weapon_id: u32,
        pub tps_weapon_base_affix: Vec<u32>,
    }

    #[derive(Deserialize)]
    struct ProfileTpsWeapon {
        id: u32,
        #[serde(default)]
        gadget_id: u32,
        #[serde(default)]
        weapon_type: String,
        #[serde(default)]
        ammo_slots: Vec<u32>,
        #[serde(default)]
        base_affixes: Vec<u32>,
        #[serde(default)]
        accessories: Vec<u32>,
    }

    #[derive(Deserialize)]
    struct ProfileTpsAmmo {
        id: u32,
        #[serde(default)]
        slots: Vec<u32>,
        #[serde(default)]
        limit: u32,
    }

    #[derive(Deserialize)]
    struct ProfileSnezhnayaTps {
        #[serde(default)]
        tps_weapons: Vec<ProfileTpsWeapon>,
        #[serde(default)]
        tps_ammo_pools: Vec<ProfileTpsAmmo>,
        #[serde(default)]
        tps_accessory_defs: Vec<Accessory>,
    }

    fn load_profile_tps() -> Option<(Catalog, Vec<Accessory>)> {
        let bytes =
            crate::resource::catalogs::read_profile_resource_file("snezhnaya-content.json")?;
        let parsed: ProfileSnezhnayaTps = serde_json::from_slice(&bytes).ok()?;
        let mut accessories = parsed.tps_accessory_defs;
        if accessories.is_empty() {
            for w in &parsed.tps_weapons {
                for &aid in &w.accessories {
                    accessories.push(Accessory {
                        id: aid,
                        tps_weapon_id: w.id,
                        tps_weapon_base_affix: Vec::new(),
                    });
                }
            }
        }
        let weapons = parsed
            .tps_weapons
            .into_iter()
            .map(|w| Weapon {
                id: w.id,
                gadget_id: w.gadget_id,
                ammo_slot_ids: w.ammo_slots,
                tps_weapon_base_affix: w.base_affixes,
                tps_weapon_type: w.weapon_type,
            })
            .collect();
        let ammunition = parsed
            .tps_ammo_pools
            .into_iter()
            .map(|p| Ammunition {
                id: p.id,
                ammo_slot_ids: p.slots,
                tps_ammo_limit: p.limit,
            })
            .collect();
        Some((
            Catalog {
                weapons,
                ammunition,
            },
            accessories,
        ))
    }

    fn loaded() -> Option<&'static (Catalog, Vec<Accessory>)> {
        static DATA: OnceLock<Option<(Catalog, Vec<Accessory>)>> = OnceLock::new();
        DATA.get_or_init(load_profile_tps).as_ref()
    }

    pub fn catalog() -> Option<&'static Catalog> {
        loaded().map(|(c, _)| c)
    }

    pub fn accessories() -> &'static [Accessory] {
        loaded().map_or(&[], |(_, a)| a.as_slice())
    }

    pub fn guid(player: u32, item: u32) -> u64 {
        (u64::from(player) << 32) | (0x60000000 + u64::from(item))
    }
}

pub mod train_arrivals {
    use astralia_core::Vec3;
    use serde::Deserialize;
    use std::{
        collections::{BTreeMap, BTreeSet},
        sync::OnceLock,
    };
    #[derive(Debug, Deserialize)]
    pub struct Point {
        pos: [f32; 3],
        incoming: [f32; 3],
        outgoing: [f32; 3],
        speed: f32,
        samples: Vec<[f32; 2]>,
    }
    #[derive(Debug, Deserialize)]
    pub struct Curve {
        pub curve: u32,
        points: Vec<Point>,
        pub approach: bool,
    }

    #[derive(Debug, Deserialize)]
    pub struct TrainChild {
        pub gadget: u32,
        pub name: String,
        pub attach: String,
        pub globals: std::collections::BTreeMap<String, f32>,
        #[serde(default)]
        pub interactive: Option<bool>,
        #[serde(default)]
        pub disabled_selectors: Vec<String>,
    }
    #[derive(Deserialize)]
    pub struct Catalog {
        pub curves: Vec<Curve>,
        pub children: Vec<u32>,
        pub child_definitions: Vec<TrainChild>,
    }

    #[derive(Debug, Deserialize)]
    pub struct InitialStop {
        pub curve: u32,
        pub segment: u32,
        pub station: u32,
    }
    #[derive(Debug, Deserialize)]
    pub struct ProfileCatalog {
        #[serde(default)]
        pub initial_stop: Option<InitialStop>,
        pub engine: u32,
        #[serde(default)]
        pub engine_interactive: Option<bool>,
        #[serde(default)]
        pub engine_globals: BTreeMap<String, f32>,
        #[serde(default)]
        pub player_train_role: Option<(String, f32)>,
        #[serde(default)]
        pub onboard_team_ability: String,
        #[serde(default)]
        pub scenes: Vec<u32>,
        pub children: Vec<TrainChild>,
        pub curves: Vec<Curve>,
        #[serde(default)]
        pub tracks: BTreeMap<u32, Vec<u32>>,
        #[serde(default)]
        pub boarding: Option<Boarding>,
        #[serde(default)]
        pub parking: Option<(String, f32)>,
    }

    #[derive(Debug, Deserialize)]
    pub struct Boarding {
        pub arrival: (String, f32),
        pub left: Vec<(String, f32)>,
        pub right: Vec<(String, f32)>,
    }

    impl ProfileCatalog {
        pub fn initial_curve(
            &self,
            scene: u32,
        ) -> Option<crate::canonical::extended_features::SnezhnayaTrainCurveInfo> {
            let stop = self.initial_stop.as_ref()?;
            let line = self.curve(stop.curve)?;
            if !self.scenes.contains(&scene) || line.approach || stop.station == 0 {
                return None;
            }
            line.pose(stop.segment, 0.)?;
            Some(
                crate::canonical::extended_features::SnezhnayaTrainCurveInfo {
                    config_id: stop.station,
                    curve_config_id: stop.curve,
                    segment: stop.segment,
                    ..Default::default()
                },
            )
        }
        pub fn curve(&self, id: u32) -> Option<&Curve> {
            self.curves.iter().find(|curve| curve.curve == id)
        }
    }

    #[derive(Debug, Deserialize)]
    pub struct Navigation {
        connections: BTreeMap<u32, BTreeMap<u32, u32>>,
        approach_stations: BTreeMap<u32, u32>,
        #[serde(default)]
        arrival_stations: BTreeMap<u32, u32>,
    }

    impl Navigation {
        pub fn station_for_curve(&self, curve: u32, arriving: bool) -> Option<u32> {
            if arriving && let Some(&station) = self.arrival_stations.get(&curve) {
                return Some(station);
            }
            self.approach_stations.get(&curve).copied()
        }

        pub fn can_reach(&self, from: u32, destination: u32) -> bool {
            let mut visited = BTreeSet::new();
            let mut pending = vec![from];
            while let Some(station) = pending.pop() {
                if !visited.insert(station) {
                    continue;
                }
                if let Some(connections) = self.connections.get(&station) {
                    if connections.contains_key(&destination) {
                        return true;
                    }
                    pending.extend(connections.keys().copied());
                }
            }
            false
        }
    }

    pub fn current_navigation() -> Option<&'static Navigation> {
        static DATA: OnceLock<Option<Navigation>> = OnceLock::new();
        DATA.get_or_init(|| {
            let bytes =
                crate::resource::catalogs::read_profile_resource_file("train-navigation.json")?;
            serde_json::from_slice(&bytes).ok()
        })
        .as_ref()
    }

    pub fn current_profile() -> Option<&'static ProfileCatalog> {
        static DATA: OnceLock<Option<ProfileCatalog>> = OnceLock::new();
        DATA.get_or_init(|| {
            let bytes = crate::resource::catalogs::read_profile_resource_file("train-world.json")?;
            serde_json::from_slice(&bytes).ok()
        })
        .as_ref()
    }

    #[derive(Debug, Deserialize)]
    pub struct TrainMotion {
        pub braking_seconds: f32,
        pub departure_seconds: f32,
    }

    pub fn current_motion() -> Option<&'static TrainMotion> {
        static DATA: OnceLock<Option<TrainMotion>> = OnceLock::new();
        DATA.get_or_init(|| {
            let bytes = crate::resource::catalogs::read_profile_resource_file("train-motion.json")?;
            let motion: TrainMotion = serde_json::from_slice(&bytes).ok()?;
            [motion.braking_seconds, motion.departure_seconds]
                .into_iter()
                .all(|duration| duration.is_finite() && duration > 0.0)
                .then_some(motion)
        })
        .as_ref()
    }
    pub fn children() -> &'static [u32] {
        static IDS: OnceLock<Vec<u32>> = OnceLock::new();
        IDS.get_or_init(|| {
            current_profile()
                .map(|p| p.children.iter().map(|c| c.gadget).collect())
                .unwrap_or_default()
        })
        .as_slice()
    }
    pub fn child_definitions() -> &'static [TrainChild] {
        current_profile().map_or(&[], |p| p.children.as_slice())
    }
    pub fn get(id: u32) -> Option<&'static Curve> {
        current_profile().and_then(|p| p.curve(id))
    }
    fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
        a.into_iter()
            .zip(b)
            .map(|(x, y)| (x - y).powi(2))
            .sum::<f32>()
            .sqrt()
    }
    fn bezier(a: &Point, b: &Point, t: f32) -> [f32; 3] {
        let s = 1.0 - t;
        std::array::from_fn(|i| {
            s * s * s * a.pos[i]
                + 3.0 * s * s * t * a.outgoing[i]
                + 3.0 * s * t * t * b.incoming[i]
                + t * t * t * b.pos[i]
        })
    }

    #[derive(Clone, Copy, Debug)]
    pub struct Motion {
        pub point: u32,
        pub progress: f32,
        pub speed: f32,
    }
    #[derive(Debug)]
    struct TimedMotion {
        seconds: f32,
        motion: Motion,
    }
    #[derive(Debug)]
    pub struct Journey {
        samples: Vec<TimedMotion>,
        pub left: bool,
    }
    impl Journey {
        pub fn duration(&self) -> f32 {
            self.samples.last().map_or(0.0, |s| s.seconds)
        }
        pub fn endpoint(&self) -> u32 {
            self.samples.last().map_or(0, |s| s.motion.point)
        }

        pub fn parking_motion(&self) -> Motion {
            let end = self.sample(self.duration());
            self.samples
                .iter()
                .rev()
                .find(|sample| sample.motion.progress == 1.0 && sample.seconds == self.duration())
                .map_or(end, |sample| {
                    if sample.motion.point + 1 == end.point {
                        end
                    } else {
                        sample.motion
                    }
                })
        }
        pub fn sample(&self, seconds: f32) -> Motion {
            let i = self.samples.partition_point(|s| s.seconds <= seconds);
            if i == 0 {
                return self.samples[0].motion;
            }
            if i == self.samples.len() {
                return self.samples[i - 1].motion;
            }
            let a = &self.samples[i - 1];
            let b = &self.samples[i];
            let f = ((seconds - a.seconds) / (b.seconds - a.seconds)).clamp(0.0, 1.0);
            Motion {
                point: a.motion.point,
                progress: if a.motion.point == b.motion.point {
                    a.motion.progress + (b.motion.progress - a.motion.progress) * f
                } else {
                    a.motion.progress + (1.0 - a.motion.progress) * f
                },
                speed: a.motion.speed + (b.motion.speed - a.motion.speed) * f,
            }
        }
    }
    impl Curve {
        pub fn boundary_speed(&self, end: bool) -> Option<f32> {
            let index = if end {
                self.points.len().checked_sub(2)?
            } else {
                0
            };
            self.points.get(index + 1)?;
            self.authored_speed(index, if end { 1.0 } else { 0.0 }, None)
        }

        fn authored_speed(&self, index: usize, t: f32, default: Option<f32>) -> Option<f32> {
            let point = &self.points[index];
            let next = &self.points[index + 1];
            let resolve = |speed: f32| {
                (speed.is_finite() && speed >= 0.0)
                    .then_some(speed)
                    .or(default)
            };
            let after = point.samples.partition_point(|sample| sample[0] <= t);
            let (from_t, from_speed) = if after == 0 {
                (0.0, point.speed)
            } else {
                let [time, speed] = point.samples[after - 1];
                (time, speed)
            };
            if t == from_t {
                return resolve(from_speed);
            }
            let [to_t, to_speed] = point
                .samples
                .get(after)
                .copied()
                .unwrap_or([1.0, next.speed]);
            if t == to_t {
                return resolve(to_speed);
            }
            let from_speed = resolve(from_speed)?;
            Some(from_speed + (resolve(to_speed)? - from_speed) * (t - from_t) / (to_t - from_t))
        }
        pub fn is_end(&self, point: u32, progress: f32) -> bool {
            let remaining = self.points.get(point as usize..).unwrap_or_default();
            let tail = if progress == 1.0 {
                remaining.get(1..).unwrap_or_default()
            } else if progress == 0.0 {
                remaining
            } else {
                return false;
            };
            tail.first().is_some_and(|end| {
                tail.iter().all(|point| point.pos == end.pos)
                    && tail
                        .windows(2)
                        .all(|pair| pair[0].outgoing == end.pos && pair[1].incoming == end.pos)
            })
        }

        pub fn pose(&self, point: u32, progress: f32) -> Option<([f32; 3], f32)> {
            if !(0.0..=1.0).contains(&progress) {
                return None;
            }
            let index = point as usize;
            let a = self.points.get(index)?;
            if progress == 0.0 && index == self.points.len() - 1 {
                return self.pose(point.checked_sub(1)?, 1.0);
            }
            let b = self.points.get(index + 1)?;
            let position = bezier(a, b, progress);
            let before = bezier(a, b, (progress - 0.001).max(0.0));
            let after = bezier(a, b, (progress + 0.001).min(1.0));
            let yaw = (after[0] - before[0])
                .atan2(after[2] - before[2])
                .to_degrees();
            position
                .into_iter()
                .all(f32::is_finite)
                .then_some((position, yaw))
        }

        fn speed(&self, index: usize, t: f32) -> f32 {
            let a = &self.points[index];
            let b = &self.points[index + 1];
            let mut speed = a.speed + (b.speed - a.speed) * t;
            if let Some(first) = a.samples.first() {
                speed = first[1];
                for pair in a.samples.windows(2) {
                    if t >= pair[0][0] {
                        let f = ((t - pair[0][0]) / (pair[1][0] - pair[0][0]).max(0.0001))
                            .clamp(0.0, 1.0);
                        speed = pair[0][1] + (pair[1][1] - pair[0][1]) * f;
                    }
                }
            }
            speed.max(0.1)
        }
        pub fn journey(&self, point: u32, progress: f32, player: Vec3) -> Option<Journey> {
            self.timed_journey(point, progress, player, None)
        }

        pub fn train_journey(
            &self,
            point: u32,
            progress: f32,
            player: Vec3,
            motion: &TrainMotion,
            entry_speed: Option<f32>,
            exit_speed: f32,
            default_speed: Option<f32>,
        ) -> Option<Journey> {
            self.timed_journey(
                point,
                progress,
                player,
                Some((motion, entry_speed, exit_speed, default_speed)),
            )
        }

        fn timed_journey(
            &self,
            point: u32,
            progress: f32,
            player: Vec3,
            limits: Option<(&TrainMotion, Option<f32>, f32, Option<f32>)>,
        ) -> Option<Journey> {
            if !progress.is_finite() || !(0.0..=1.0).contains(&progress) {
                return None;
            }
            let start = point as usize;
            if self.points.len() < 2 || start >= self.points.len() - 1 {
                return None;
            }
            let mut raw = Vec::new();
            let exit_speed = limits.map_or(0.0, |(_, _, speed, _)| speed);
            let speed_at = |index, progress| match limits {
                Some((_, _, _, default)) => self.authored_speed(index, progress, default),
                None => Some(self.speed(index, progress)),
            };
            raw.push((
                0.0,
                Motion {
                    point,
                    progress,
                    speed: speed_at(start, progress)?,
                },
            ));
            let mut previous = bezier(&self.points[start], &self.points[start + 1], progress);
            let mut length = 0.0;
            for i in start..self.points.len() - 1 {
                let low = if i == start { progress } else { 0.0 };
                if low == 1.0 {
                    continue;
                }
                if i != start {
                    raw.push((
                        length,
                        Motion {
                            point: i as u32,
                            progress: 0.0,
                            speed: speed_at(i, 0.0)?,
                        },
                    ));
                }
                for step in 1..=128 {
                    let t = low + (1.0 - low) * step as f32 / 128.0;
                    let next = bezier(&self.points[i], &self.points[i + 1], t);
                    let delta = distance(previous, next);
                    previous = next;
                    if delta < 0.000001 {
                        continue;
                    }
                    length += delta;
                    raw.push((
                        length,
                        Motion {
                            point: i as u32,
                            progress: t,
                            speed: speed_at(i, t)?,
                        },
                    ));
                }
            }
            if !length.is_finite() || length <= 0.0 {
                return None;
            }
            raw.push((
                length,
                Motion {
                    point: (self.points.len() - 1) as u32,
                    progress: 0.0,
                    speed: exit_speed,
                },
            ));
            if let Some((motion, entry_speed, _, _)) = limits {
                let authored_max = raw.iter().map(|(_, point)| point.speed).fold(0.0, f32::max);
                let braking = authored_max / motion.braking_seconds;
                let acceleration = authored_max / motion.departure_seconds;
                for (travel, sample) in &mut raw {
                    let remaining = (length - *travel).max(0.0);
                    sample.speed = sample
                        .speed
                        .min((exit_speed.powi(2) + 2.0 * braking * remaining).sqrt());
                    if let Some(entry) = entry_speed {
                        sample.speed = sample
                            .speed
                            .min((entry.powi(2) + 2.0 * acceleration * *travel).sqrt());
                    }
                }
            } else {
                for (travel, sample) in &mut raw {
                    sample.speed = sample.speed.min((length - *travel).max(0.0).sqrt());
                }
            }
            let mut samples = Vec::with_capacity(raw.len());
            samples.push(TimedMotion {
                seconds: 0.0,
                motion: raw[0].1,
            });
            let mut seconds = 0.0;
            for pair in raw.windows(2) {
                let distance = pair[1].0 - pair[0].0;
                if distance > 0.0 {
                    let speed = (pair[0].1.speed + pair[1].1.speed) * 0.5;
                    if speed <= 0.0 {
                        return None;
                    }
                    seconds += distance / speed;
                }
                samples.push(TimedMotion {
                    seconds,
                    motion: pair[1].1,
                });
            }
            if !seconds.is_finite() || seconds > 300.0 {
                return None;
            }
            let b = self.points.last()?;
            let a = &self.points[self.points.len() - 2];
            let left = (b.pos[2] - a.pos[2]) * (player.x - b.pos[0])
                - (b.pos[0] - a.pos[0]) * (player.z - b.pos[2])
                < 0.0;
            Some(Journey { samples, left })
        }
    }
}

pub mod warp {
    use std::collections::{BTreeMap, HashMap};
    use std::sync::OnceLock;

    #[derive(Debug, Clone, PartialEq)]
    pub struct WarpScene {
        pub id: u32,
        pub dungeon_id: u32,
        pub position: Option<[f32; 3]>,
        pub rotation: Option<[f32; 3]>,
        pub special_tags: Vec<u32>,
    }

    #[derive(serde::Deserialize)]
    struct WorldSceneRow {
        scene_id: u32,
        #[serde(default)]
        tags: Vec<u32>,
    }

    #[derive(serde::Deserialize)]
    struct WorldMapPartial {
        #[serde(default)]
        all_scenes: Vec<u32>,
        #[serde(default)]
        dungeon_entries: Vec<(u32, u32, f32, f32, f32, f32)>,
        #[serde(default)]
        warps: Vec<(u32, u32, f32, f32, f32)>,
        #[serde(default)]
        warp_rotations: Vec<(u32, u32, f32, f32, f32)>,
        #[serde(default)]
        world_scenes: Vec<WorldSceneRow>,
        #[serde(default)]
        local_scene_tags: HashMap<String, Vec<u32>>,
    }

    fn build_catalog() -> BTreeMap<u32, WarpScene> {
        let mut scenes: BTreeMap<u32, WarpScene> = BTreeMap::new();
        let Some(bytes) = crate::resource::catalogs::read_profile_resource_file("world-map.json")
        else {
            return scenes;
        };
        let Ok(wm) = serde_json::from_slice::<WorldMapPartial>(&bytes) else {
            return scenes;
        };
        let rotations: HashMap<(u32, u32), [f32; 3]> = wm
            .warp_rotations
            .into_iter()
            .map(|(s, p, rx, ry, rz)| ((s, p), [rx, ry, rz]))
            .collect();

        for scene_id in wm.all_scenes {
            scenes.entry(scene_id).or_insert_with(|| WarpScene {
                id: scene_id,
                dungeon_id: 0,
                position: None,
                rotation: None,
                special_tags: Vec::new(),
            });
        }
        for (dungeon_id, scene_id, x, y, z, yaw) in wm.dungeon_entries {
            let entry = scenes.entry(scene_id).or_insert_with(|| WarpScene {
                id: scene_id,
                dungeon_id: 0,
                position: None,
                rotation: None,
                special_tags: Vec::new(),
            });
            if entry.dungeon_id == 0 {
                entry.dungeon_id = dungeon_id;
            }
            if entry.position.is_none() {
                entry.position = Some([x, y, z]);
                entry.rotation = Some([0.0, yaw, 0.0]);
            }
        }
        for (scene_id, point_id, x, y, z) in wm.warps {
            let entry = scenes.entry(scene_id).or_insert_with(|| WarpScene {
                id: scene_id,
                dungeon_id: 0,
                position: None,
                rotation: None,
                special_tags: Vec::new(),
            });
            if point_id == 0 || entry.position.is_none() {
                entry.position = Some([x, y, z]);
                if let Some(&rot) = rotations.get(&(scene_id, point_id)) {
                    entry.rotation = Some(rot);
                }
            }
        }
        for ws in wm.world_scenes {
            if let Some(entry) = scenes.get_mut(&ws.scene_id) {
                entry.special_tags = ws.tags;
            }
        }
        for (k, tags) in wm.local_scene_tags {
            if let Ok(scene_id) = k.parse::<u32>()
                && let Some(entry) = scenes.get_mut(&scene_id)
                && entry.special_tags.is_empty()
            {
                entry.special_tags = tags;
            }
        }
        scenes
    }

    pub fn scene(id: u32) -> Option<&'static WarpScene> {
        static SCENES: OnceLock<BTreeMap<u32, WarpScene>> = OnceLock::new();
        SCENES.get_or_init(build_catalog).get(&id)
    }
}

pub mod weapon_growth {
    use serde::Deserialize;
    use std::collections::BTreeMap;

    #[derive(Deserialize)]
    pub struct Growth {
        curves: BTreeMap<String, Vec<f32>>,
        weapons: BTreeMap<u32, Weapon>,
    }

    #[derive(Deserialize)]
    struct Weapon {
        promotes: Vec<(u32, u32, Vec<(u32, f32)>)>,
        props: Vec<(u32, f32, String)>,
        #[serde(default)]
        affixes: BTreeMap<u8, Vec<(u32, f32)>>,
    }

    pub struct Level {
        pub promote: u32,
        pub props: Vec<(u32, f32)>,
    }

    impl Growth {
        pub fn affix_props(&self, id: u32, refinement: u8) -> Option<&[(u32, f32)]> {
            self.weapons
                .get(&id)?
                .affixes
                .get(&refinement)
                .map(Vec::as_slice)
        }

        pub fn at(&self, id: u32, level: u32) -> Option<Level> {
            if !(1..=90).contains(&level) {
                return None;
            }
            let weapon = self.weapons.get(&id)?;
            let (promote, _, adds) = weapon.promotes.iter().find(|(_, cap, _)| *cap >= level)?;
            let props = weapon
                .props
                .iter()
                .map(|(key, initial, curve)| {
                    let value = *initial * *self.curves.get(curve)?.get(level as usize - 1)?
                        + adds
                            .iter()
                            .find(|(id, _)| id == key)
                            .map_or(0., |(_, value)| *value);
                    value.is_finite().then_some((*key, value))
                })
                .collect::<Option<Vec<_>>>()?;
            Some(Level {
                promote: *promote,
                props,
            })
        }
    }

    pub fn at(id: u32, level: u32) -> Option<Level> {
        crate::resource::catalogs::weapon_growth::at(id, level)
    }
}

pub mod weapons {
    use crate::resource::{LimitedVec, ResourceError};
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Serialize, Deserialize)]
    pub struct WeaponDefinition {
        pub id: u32,
        pub level: u32,
        pub promote: u32,
        pub max_refinement: u8,
        pub affixes: LimitedVec<u32, 4>,
    }
    impl WeaponDefinition {
        pub fn progression(&self, level: u16, maximum: bool) -> Option<(u32, u32)> {
            self.progression_with(
                |id, lv| crate::resource::catalogs::weapon_growth::at(id, lv).map(|g| g.promote),
                level,
                maximum,
            )
        }
        pub fn progression_with(
            &self,
            lookup: impl Fn(u32, u32) -> Option<u32>,
            level: u16,
            maximum: bool,
        ) -> Option<(u32, u32)> {
            if level == 0 {
                return Some(if maximum {
                    (self.level, self.promote)
                } else {
                    (1, 0)
                });
            }
            let level = u32::from(level);
            if level > self.level {
                return None;
            }
            Some((level, lookup(self.id, level)?))
        }
    }
    #[derive(Debug, Serialize, Deserialize)]
    pub struct WeaponCatalog {
        pub rows: LimitedVec<WeaponDefinition, 512>,
        #[serde(skip)]
        pub promotion_levels: std::collections::BTreeMap<u32, Vec<(u32, u32)>>,
    }
    impl WeaponCatalog {
        pub fn from_profile_json(bytes: &[u8]) -> Result<Self, ResourceError> {
            #[derive(Deserialize)]
            struct Growth {
                promotion_levels: std::collections::BTreeMap<u32, Vec<(u32, u32)>>,
            }
            let mut catalog: Self =
                serde_json::from_slice(bytes).map_err(|_| ResourceError::Format)?;
            let growth: Growth =
                serde_json::from_slice(bytes).map_err(|_| ResourceError::Format)?;
            catalog.promotion_levels = growth.promotion_levels;
            catalog.validate()?;
            Ok(catalog)
        }

        pub fn progression(&self, id: u32, level: u16, maximum: bool) -> Option<(u32, u32)> {
            let row = self.get(id)?;
            let Some(caps) = self.promotion_levels.get(&id) else {
                return row.progression(level, maximum);
            };
            if level == 0 {
                return Some(if maximum {
                    (row.level, row.promote)
                } else {
                    (1, 0)
                });
            }
            let level = u32::from(level);
            if level > row.level {
                return None;
            }
            caps.iter()
                .find(|(cap, _)| level <= *cap)
                .map(|(_, promote)| (level, *promote))
        }
        pub fn validate(&self) -> Result<(), ResourceError> {
            let rows = self.rows.as_slice();
            if rows.is_empty()
                || rows.windows(2).any(|w| w[0].id >= w[1].id)
                || rows.iter().any(|r| {
                    r.id == 0
                        || r.level == 0
                        || r.max_refinement == 0
                        || r.affixes.as_slice().contains(&0)
                })
            {
                return Err(ResourceError::Validation);
            }
            Ok(())
        }
        pub fn get(&self, id: u32) -> Option<&WeaponDefinition> {
            self.rows
                .as_slice()
                .binary_search_by_key(&id, |r| r.id)
                .ok()
                .map(|i| &self.rows.as_slice()[i])
        }
        pub fn encode(&self) -> Result<Vec<u8>, ResourceError> {
            self.validate()?;
            let body = postcard::to_allocvec(self)?;
            let mut bytes = b"ASTRW001".to_vec();
            bytes.extend_from_slice(&xxhash_rust::xxh3::xxh3_64(&body).to_le_bytes());
            bytes.extend_from_slice(&body);
            Ok(bytes)
        }
        pub fn decode(bytes: &[u8]) -> Result<Self, ResourceError> {
            if bytes.len() < 16 || bytes.len() > 64 * 1024 || &bytes[..8] != b"ASTRW001" {
                return Err(ResourceError::Format);
            }
            let sum =
                u64::from_le_bytes(bytes[8..16].try_into().map_err(|_| ResourceError::Format)?);
            if sum != xxhash_rust::xxh3::xxh3_64(&bytes[16..]) {
                return Err(ResourceError::Format);
            }
            let (catalog, tail) = postcard::take_from_bytes::<Self>(&bytes[16..])?;
            if !tail.is_empty() {
                return Err(ResourceError::Format);
            }
            catalog.validate()?;
            Ok(catalog)
        }
    }
}

pub mod world_areas {
    use std::collections::{BTreeSet, HashMap};
    use std::sync::OnceLock;

    #[derive(serde::Deserialize)]
    struct WorldMapAreas {
        #[serde(default)]
        scene_areas: HashMap<String, Vec<u32>>,
        #[serde(default)]
        parent_areas: Vec<u32>,
        #[serde(default)]
        map_areas: Vec<u32>,
    }

    fn dynamic_areas() -> Option<&'static (BTreeSet<(u32, u32)>, BTreeSet<u32>)> {
        static DATA: OnceLock<Option<(BTreeSet<(u32, u32)>, BTreeSet<u32>)>> = OnceLock::new();
        DATA.get_or_init(|| {
            let bytes = crate::resource::catalogs::read_profile_resource_file("world-map.json")?;
            let wm: WorldMapAreas = serde_json::from_slice(&bytes).ok()?;
            let mut by_scene = BTreeSet::new();
            for (scene_str, areas) in wm.scene_areas {
                if let Ok(scene) = scene_str.parse::<u32>() {
                    for area in areas {
                        by_scene.insert((scene, area));
                    }
                }
            }
            let mut parents: BTreeSet<u32> = wm.parent_areas.into_iter().collect();
            parents.extend(wm.map_areas);
            (!by_scene.is_empty() || !parents.is_empty()).then_some((by_scene, parents))
        })
        .as_ref()
    }

    pub fn contains(scene: u32, _kind: u32, area: u32) -> bool {
        dynamic_areas().is_some_and(|(by_scene, parents)| {
            by_scene.contains(&(scene, area)) || parents.contains(&area)
        })
    }
}

pub mod world_placements {
    use astralia_core::{MAX_TRANSFORM_COMPONENT, Vec3};
    use serde::Deserialize;
    use std::{
        collections::{BTreeMap, BTreeSet},
        io,
        path::Path,
    };

    const FILE: &str = "world-placements.json";
    const MAX_BYTES: u64 = 48 * 1024 * 1024;
    const MAX_BOSS_REWARD_BYTES: u64 = 128 * 1024 * 1024;
    const CELL: f32 = 128.0;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Kind {
        Monster,
        Gadget,
        Gather,
        Chest,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct RegionalDrop {
        pub item: u32,
        pub gadget: u32,
        pub count: u32,
        pub gain: crate::canonical::profile_resources::SnezhnayaGaugePickup,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct RegionalHeater {
        pub activation_ability: String,
        pub activation_configs: Vec<u32>,
        pub from: u32,
        pub to: u32,
        pub cost: f32,
        pub cooldown: f32,
        pub height: f32,
        pub drop: RegionalDrop,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct RegionalDeposit {
        pub drop: RegionalDrop,
        pub hit: f32,
        #[serde(default)]
        pub tag_hits: BTreeMap<String, f32>,
        #[serde(flatten)]
        pub reward: crate::canonical::profile_resources::SnezhnayaGaugePickup,
    }

    impl RegionalDeposit {
        pub fn damage(&self, attack: Option<&crate::canonical::AttackMiningInfo>) -> f32 {
            let Some(info) = attack else { return self.hit };
            if let Some(value) = self.tag_hits.get(&info.anim_event_id) {
                return *value;
            }
            self.tag_hits
                .iter()
                .find_map(|(name, &value)| {
                    (Some(crate::resource::ability_hash(name)) == info.event_hash())
                        .then_some(value)
                })
                .unwrap_or(self.hit)
        }
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct Placement {
        #[serde(default)]
        pub regional_deposit: Option<RegionalDeposit>,
        #[serde(default)]
        pub regional_heater: Option<RegionalHeater>,
        pub scene: u32,
        pub id: u32,
        pub kind: Kind,
        pub position: [f32; 3],
        pub rotation: [f32; 3],
        #[serde(default)]
        pub group: u32,
        #[serde(default)]
        pub config: u32,
        #[serde(default)]
        pub block: u32,
        #[serde(default)]
        pub level: u16,
        #[serde(default)]
        pub pose: u32,
        #[serde(default)]
        pub animal: bool,
        #[serde(default)]
        pub animal_gather: bool,
        #[serde(default)]
        pub ai_config: u32,
        #[serde(default)]
        pub route: u32,
        #[serde(default)]
        pub activation: Option<ActivationSphere>,
        #[serde(default)]
        pub state: u32,
        #[serde(default)]
        pub item: u32,
        #[serde(default)]
        pub interactive: bool,
        #[serde(default)]
        pub durability: Option<f32>,
        #[serde(default)]
        pub ore_element: String,
        #[serde(default)]
        pub native_break: bool,
        #[serde(default)]
        pub despawn_ms: Option<u32>,
        #[serde(default)]
        pub chest_effect_ms: Option<u32>,
        #[serde(default)]
        pub refresh_seconds: Option<u32>,
        #[serde(default)]
        unlock_enemies: Vec<Vec<u32>>,
        #[serde(default)]
        spawn_after_defeat: Vec<Vec<u32>>,
        #[serde(default)]
        unlock_destroyed_gadgets: Vec<u32>,
        #[serde(default)]
        pub(crate) scripted_reward: Option<ChestReward>,
        #[serde(default)]
        pub scripted_loot: Option<ScriptedLoot>,
        #[serde(default)]
        pub boss_chest_loot: BTreeMap<u16, ScriptedLoot>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ActivationSphere {
        center: [f32; 3],
        radius: f32,
    }

    impl ActivationSphere {
        fn valid(&self) -> bool {
            self.center().within_bounds(MAX_TRANSFORM_COMPONENT)
                && self.radius.is_finite()
                && self.radius > 0.0
        }

        fn center(&self) -> Vec3 {
            let [x, y, z] = self.center;
            Vec3 { x, y, z }
        }

        pub fn contains(&self, position: Vec3) -> bool {
            let p = self.center();
            (p.x - position.x).powi(2) + (p.y - position.y).powi(2) + (p.z - position.z).powi(2)
                <= self.radius.powi(2)
        }
    }
    impl Placement {
        pub fn persistent_key(&self) -> u64 {
            let mut bytes = [0u8; 28];
            for (out, value) in bytes.chunks_exact_mut(4).zip(
                [self.scene, self.id, self.group, self.config]
                    .into_iter()
                    .chain(self.position.map(f32::to_bits)),
            ) {
                out.copy_from_slice(&value.to_le_bytes());
            }
            xxhash_rust::xxh3::xxh3_64(&bytes)
        }
        pub fn position(&self) -> Vec3 {
            let [x, y, z] = self.position;
            Vec3 { x, y, z }
        }

        pub fn rotation(&self) -> Vec3 {
            let [x, y, z] = self.rotation;
            Vec3 { x, y, z }
        }

        pub fn distance_squared(&self, pos: Vec3) -> f32 {
            let [x, y, z] = self.position;
            (x - pos.x).powi(2) + (y - pos.y).powi(2) + (z - pos.z).powi(2)
        }
    }

    #[derive(Debug)]
    pub struct Catalog {
        pub boss_reward_rules: BTreeMap<u32, BTreeMap<u16, ScriptedLoot>>,
        field_bosses: BTreeMap<u32, FieldBossLifecycle>,
        linked_bosses: BTreeMap<usize, Vec<usize>>,
        dungeon_bosses: BTreeMap<u32, BTreeSet<u32>>,
        field_boss_respawn_seconds: u32,
        placements: Vec<Placement>,
        pub cooking_fires: BTreeMap<u32, CookingFire>,
        pub elemental_gadgets: BTreeMap<u32, Vec<ElementalGadgetRule>>,
        pub elemental_gadget_interaction: BTreeMap<u32, BTreeMap<u32, bool>>,
        locked_chest_models: BTreeMap<u32, BTreeMap<u32, u32>>,
        cells: BTreeMap<(u32, i32, i32), Vec<usize>>,
        chest_rewards: BTreeMap<u32, ChestReward>,
        pub drop_gadgets: BTreeMap<u32, u32>,
        pub monster_drops: BTreeMap<u32, Vec<[u32; 5]>>,
        monster_drop_tags: BTreeMap<u32, String>,
        ranked_monster_drops: BTreeMap<String, BTreeMap<u16, ScriptedLoot>>,
        pub character_exp_item: u32,
        pub direct_virtual_reward_items: BTreeSet<u32>,
        pub monster_energy_drops: BTreeMap<u32, Vec<MonsterEnergyDrop>>,
        pub energy_drop_items: BTreeMap<u32, EnergyDropItem>,
        monster_levels: Option<MonsterLevels>,
        stream_grid: Grid,
        stream_cells: BTreeMap<(u32, i32, i32), Vec<usize>>,
        activation_cells: BTreeMap<(u32, i32, i32), Vec<usize>>,
        chest_requirements: BTreeMap<usize, Vec<Vec<usize>>>,
        defeat_chests: BTreeMap<usize, Vec<usize>>,
        destruction_chests: BTreeMap<usize, Vec<usize>>,
        wave_requirements: BTreeMap<usize, Vec<Vec<usize>>>,
        wave_enemies: std::collections::BTreeSet<usize>,
    }

    #[derive(Debug, Deserialize)]
    struct FieldBossLifecycle {
        weekly_group: Option<u32>,
        lifetime: u64,
    }

    #[derive(Deserialize, Default)]
    struct FieldBossCatalog {
        #[serde(default)]
        world_bosses: BTreeMap<u32, FieldBossLifecycle>,
        #[serde(default)]
        dungeon_bosses: Vec<DungeonBossModels>,
        #[serde(default)]
        boss_chests: Vec<FieldBossEncounter>,
        #[serde(default)]
        boss_reward_policy: FieldBossPolicy,
    }

    #[derive(Deserialize)]
    struct DungeonBossModels {
        scene: u32,
        models: Vec<u32>,
    }

    #[derive(Deserialize)]
    struct FieldBossEncounter {
        scene: u32,
        group: u32,
        monster_config: u32,
        #[serde(default)]
        encounter_configs: Vec<u32>,
    }

    #[derive(Deserialize, Default)]
    struct FieldBossPolicy {
        #[serde(default)]
        field_respawn_seconds: u32,
    }

    #[derive(Debug, Deserialize)]
    struct Grid {
        width: u16,
        neighbors: i32,
    }

    impl Default for Grid {
        fn default() -> Self {
            Self {
                width: 50,
                neighbors: 2,
            }
        }
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ChestReward {
        pub fixed: Vec<(u32, u32)>,
        pub pool: Vec<(u32, u32)>,
        pub rolls: usize,
    }

    #[derive(Debug, Clone, Deserialize)]
    #[serde(tag = "kind", rename_all = "snake_case")]
    pub enum ScriptedLoot {
        Nothing,
        Item {
            id: u32,
            count: [u16; 2],
            #[serde(default)]
            round_up: Option<f64>,
        },
        Table {
            mode: u8,
            count: [u16; 2],
            #[serde(default)]
            round_up: Option<f64>,
            entries: Vec<ScriptedLootEntry>,
        },
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ScriptedLootEntry {
        pub weight: u32,
        pub drop: ScriptedLoot,
    }

    fn valid_boss_rewards(rewards: &BTreeMap<u32, BTreeMap<u16, ScriptedLoot>>) -> bool {
        rewards.iter().all(|(&preview, levels)| {
            preview != 0
                && !levels.is_empty()
                && levels
                    .iter()
                    .all(|(&level, rule)| level != 0 && rule.valid(0))
        })
    }

    impl ScriptedLoot {
        fn valid(&self, depth: usize) -> bool {
            if depth > 8 {
                return false;
            }
            let count_valid = |min: u16, max: u16, round_up: Option<f64>| {
                min <= max
                    && round_up.is_none_or(|chance| {
                        max.checked_sub(min) == Some(1) && (0.0..1.0).contains(&chance)
                    })
            };
            match self {
                Self::Nothing => true,
                Self::Item {
                    id,
                    count: [min, max],
                    round_up,
                } => *id != 0 && count_valid(*min, *max, *round_up),
                Self::Table {
                    mode,
                    count: [min, max],
                    round_up,
                    entries,
                } => {
                    *mode <= 1
                        && count_valid(*min, *max, *round_up)
                        && *max <= 100
                        && !entries.is_empty()
                        && entries.len() <= 96
                        && entries
                            .iter()
                            .try_fold(0u32, |total, entry| total.checked_add(entry.weight))
                            .is_some()
                        && entries
                            .iter()
                            .all(|entry| entry.weight > 0 && entry.drop.valid(depth + 1))
                }
            }
        }

        pub fn items_supported(&self, supports: &impl Fn(u32) -> bool) -> bool {
            match self {
                Self::Nothing => true,
                Self::Item { id, .. } => supports(*id),
                Self::Table { entries, .. } => entries
                    .iter()
                    .all(|entry| entry.drop.items_supported(supports)),
            }
        }
    }

    #[derive(Deserialize)]
    struct Document {
        schema: String,
        placements: Vec<Placement>,
        #[serde(default)]
        boss_reward_rules: BTreeMap<u32, BTreeMap<u16, ScriptedLoot>>,
        #[serde(default)]
        cooking_fires: BTreeMap<u32, CookingFire>,
        #[serde(default)]
        elemental_gadgets: BTreeMap<u32, Vec<ElementalGadgetRule>>,
        #[serde(default)]
        elemental_gadget_interaction: BTreeMap<u32, BTreeMap<u32, bool>>,
        #[serde(default)]
        locked_chest_models: BTreeMap<u32, BTreeMap<u32, u32>>,
        #[serde(default)]
        chest_rewards: BTreeMap<u32, ChestReward>,
        #[serde(default)]
        drop_gadgets: BTreeMap<u32, u32>,
        #[serde(default)]
        monster_drops: BTreeMap<u32, Vec<[u32; 5]>>,
        #[serde(default)]
        monster_drop_tags: BTreeMap<u32, String>,
        #[serde(default)]
        ranked_monster_drops: BTreeMap<String, BTreeMap<u16, ScriptedLoot>>,
        #[serde(default)]
        character_exp_item: u32,
        #[serde(default)]
        direct_virtual_reward_items: BTreeSet<u32>,
        #[serde(default)]
        monster_energy_drops: BTreeMap<u32, Vec<MonsterEnergyDrop>>,
        #[serde(default)]
        energy_drop_items: BTreeMap<u32, EnergyDropItem>,
        #[serde(default)]
        monster_levels: Option<MonsterLevels>,
        #[serde(default)]
        grid: Grid,
    }

    #[derive(Debug, Clone, Copy, Deserialize)]
    pub struct CookingFire {
        pub unlit: u32,
        pub lit: u32,
        pub ignite: [i32; 3],
        pub extinguish: Option<[i32; 3]>,
    }

    #[derive(Debug, Deserialize)]
    pub struct ElementalGadgetRule {
        pub from: Option<u32>,
        pub to: u32,
        pub elements: Vec<String>,
        pub params: Option<[i32; 3]>,
    }

    #[derive(Debug, Deserialize)]
    struct MonsterLevels {
        by_world_level: BTreeMap<u32, u16>,
    }

    #[derive(Debug, Deserialize)]
    pub struct MonsterEnergyDrop {
        pub threshold: f32,
        pub loot: ScriptedLoot,
    }

    #[derive(Debug, Deserialize)]
    pub struct EnergyDropItem {
        pub gadget: u32,
        pub element: String,
        pub matching: u32,
        pub other: u32,
    }

    impl Catalog {
        pub fn has_boss_reward(&self, scene: u32, model: u32) -> bool {
            self.field_bosses.contains_key(&model)
                || self
                    .dungeon_bosses
                    .get(&scene)
                    .is_some_and(|models| models.contains(&model))
        }

        pub fn boss_respawn(&self, model: u32) -> Option<(u64, u64)> {
            if crate::canonical::stygian::mare_position(model).is_some() {
                return Some((
                    crate::canonical::stygian::MARE_RESPAWN_SECONDS,
                    crate::canonical::stygian::MARE_MAX_WAIT_SECONDS,
                ));
            }
            let boss = self.field_bosses.get(&model)?;
            let respawn = u64::from(self.field_boss_respawn_seconds);
            (boss.weekly_group.unwrap_or(0) == 0 && respawn > 0 && boss.lifetime >= respawn)
                .then_some((respawn, boss.lifetime))
        }

        pub fn linked_bosses(&self, index: usize) -> &[usize] {
            self.linked_bosses
                .get(&index)
                .map(Vec::as_slice)
                .unwrap_or_default()
        }
        pub fn placement_gadget_model(&self, row: &Placement) -> u32 {
            if row.kind == Kind::Chest {
                return self
                    .locked_chest_models
                    .get(&row.id)
                    .and_then(|models| models.get(&row.state))
                    .copied()
                    .unwrap_or(row.id);
            }
            row.id
        }
        pub fn has_elemental_gadget(&self, gadget: u32) -> bool {
            self.elemental_gadgets.contains_key(&gadget) || self.cooking_fires.contains_key(&gadget)
        }

        pub fn load(profile: &Path) -> io::Result<Option<Self>> {
            let root = if astralia_core::distribution::is_dir(profile) {
                profile
            } else {
                profile.parent().unwrap_or_else(|| Path::new("."))
            };
            let path = root.join(FILE);
            let data = match astralia_core::distribution::read_scoped(&path, MAX_BYTES) {
                Ok(bytes) => bytes,
                Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(err) => return Err(err),
            };
            let resources = crate::canonical::profile_resources::loaded();
            let legends = resources.as_ref().and_then(|r| r.local_legends.as_ref());
            let mut catalog = Self::decode_with_legends(&data, legends)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, ""))?;
            let loot_path = root.join("resources/boss-rewards.json");
            match astralia_core::distribution::read_scoped(&loot_path, MAX_BOSS_REWARD_BYTES) {
                Ok(data) => {
                    let rewards = serde_json::from_slice(&data)
                        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, ""))?;
                    if !valid_boss_rewards(&rewards) {
                        return Err(io::Error::new(io::ErrorKind::InvalidData, ""));
                    }
                    catalog.boss_reward_rules = rewards;
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
            let lifecycle_path = root.join("resources/blossom-camps.json");
            match astralia_core::distribution::read_scoped(&lifecycle_path, 64 * 1024 * 1024) {
                Ok(bytes) => {
                    let lifecycle: FieldBossCatalog = serde_json::from_slice(&bytes)
                        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, ""))?;
                    catalog.field_bosses = lifecycle.world_bosses;
                    for boss in lifecycle.dungeon_bosses {
                        catalog
                            .dungeon_bosses
                            .entry(boss.scene)
                            .or_default()
                            .extend(boss.models);
                    }
                    let mut linked = BTreeMap::new();
                    for chest in &lifecycle.boss_chests {
                        for &config in &chest.encounter_configs {
                            linked.insert((chest.scene, chest.group, config), None);
                        }
                    }
                    for (index, row) in catalog.placements.iter().enumerate() {
                        if row.kind == Kind::Monster
                            && let Some(entry) = linked.get_mut(&(row.scene, row.group, row.config))
                        {
                            *entry = Some(index);
                        }
                    }
                    for chest in lifecycle.boss_chests {
                        let Some(&Some(index)) =
                            linked.get(&(chest.scene, chest.group, chest.monster_config))
                        else {
                            continue;
                        };
                        let peers = chest
                            .encounter_configs
                            .iter()
                            .filter(|&&config| config != chest.monster_config)
                            .filter_map(|&config| {
                                *linked.get(&(chest.scene, chest.group, config))?
                            })
                            .collect();
                        catalog.linked_bosses.insert(index, peers);
                    }
                    catalog.field_boss_respawn_seconds =
                        lifecycle.boss_reward_policy.field_respawn_seconds;
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
            Ok(Some(catalog))
        }

        pub fn decode(data: &[u8]) -> Result<Self, String> {
            Self::decode_with_legends(data, None)
        }

        fn decode_with_legends(
            data: &[u8],
            legends: Option<&crate::canonical::profile_resources::LocalLegendsResources>,
        ) -> Result<Self, String> {
            let mut document: Document = serde_json::from_slice(data).map_err(|_| String::new())?;
            for (legend, id, position) in crate::canonical::stygian::MARE_LEGENDS {
                if !legends.is_some_and(|data| {
                    data.legends
                        .iter()
                        .any(|l| l.id == legend && l.monster_id == id)
                }) || document
                    .placements
                    .iter()
                    .any(|p| p.scene == 104 && p.kind == Kind::Monster && p.id == id)
                {
                    continue;
                }
                let pose = crate::resource::legend_actions::catalog()
                    .monster_configs
                    .get(&id.to_string())
                    .and_then(|c| c.pointer("/initialPoses/Practice/initialPoseID"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or_default();
                document.placements.push(
                    serde_json::from_value(serde_json::json!({
                        "scene":104, "kind":"monster", "id":id, "position":position,
                        "rotation":[0,0,0], "level":103, "pose": pose
                    }))
                    .map_err(|_| String::new())?,
                );
            }
            if !matches!(document.schema.as_str(), "astralia.world-placements/1")
                || document.placements.is_empty()
            {
                return Err("".into());
            }
            if document.cooking_fires.iter().any(|(&id, fire)| {
                id == 0 || fire.unlit == fire.lit || fire.extinguish == Some(fire.ignite)
            }) {
                return Err("".into());
            }
            if document.elemental_gadgets.iter().any(|(&id, rules)| {
                id == 0
                    || rules.is_empty()
                    || rules.iter().any(|rule| {
                        rule.from == Some(rule.to)
                            || (rule.elements.is_empty() && rule.params.is_none())
                            || rule.elements.iter().any(|element| {
                                !matches!(
                                    element.as_str(),
                                    "Fire"
                                        | "Water"
                                        | "Grass"
                                        | "Electric"
                                        | "Ice"
                                        | "Wind"
                                        | "Rock"
                                )
                            })
                    })
            }) || document.locked_chest_models.iter().any(|(&id, models)| {
                id == 0
                    || models
                        .iter()
                        .any(|(&state, &model)| state == 0 || model == 0 || model == id)
            }) {
                return Err("".into());
            }
            let mut cells: BTreeMap<_, Vec<_>> = BTreeMap::new();
            let mut stream_cells: BTreeMap<_, Vec<_>> = BTreeMap::new();
            let mut activation_cells: BTreeMap<_, Vec<_>> = BTreeMap::new();
            let mut enemy_configs = BTreeMap::new();
            let mut gadget_configs = BTreeMap::new();
            if document.grid.width == 0 || !(0..=8).contains(&document.grid.neighbors) {
                return Err("".into());
            }
            for (index, row) in document.placements.iter().enumerate() {
                if row.scene == 0
                    || row.id == 0
                    || !row.position().within_bounds(MAX_TRANSFORM_COMPONENT)
                    || !row.rotation().within_bounds(MAX_TRANSFORM_COMPONENT)
                    || (row.kind == Kind::Monster && row.level == 0)
                    || (row.animal && row.kind != Kind::Monster)
                    || (row.animal_gather && row.kind != Kind::Gather)
                    || row
                        .activation
                        .as_ref()
                        .is_some_and(|region| row.kind != Kind::Monster || !region.valid())
                    || row.durability.is_some_and(|hp| {
                        !matches!(row.kind, Kind::Gadget | Kind::Gather)
                            || !hp.is_finite()
                            || hp <= 0.0
                    })
                    || (row.native_break && !matches!(row.kind, Kind::Gadget | Kind::Gather))
                    || row
                        .chest_effect_ms
                        .is_some_and(|ms| row.kind != Kind::Chest || !(1..=60_000).contains(&ms))
                    || row.despawn_ms.is_some_and(|ms| {
                        (row.durability.is_none() && !row.native_break)
                            || !(1..=60_000).contains(&ms)
                    })
                    || row.refresh_seconds.is_some_and(|seconds| {
                        (row.kind != Kind::Gather && row.regional_deposit.is_none()) || seconds == 0
                    })
                    || row.regional_heater.as_ref().is_some_and(|h| {
                        row.kind != Kind::Gadget
                            || row.group == 0
                            || row.config == 0
                            || h.activation_ability.is_empty()
                            || h.activation_configs.is_empty()
                            || h.from == h.to
                            || !h.cost.is_finite()
                            || h.cost <= 0.
                            || !h.height.is_finite()
                            || !h.cooldown.is_finite()
                            || h.cooldown <= 0.
                            || h.drop.gadget == 0
                            || h.drop.item == 0
                            || h.drop.count == 0
                            || h.drop.gain.energy == 0
                    })
                    || row.regional_deposit.as_ref().is_some_and(|r| {
                        row.kind != Kind::Gadget
                            || row.durability.is_none()
                            || row.refresh_seconds.is_none()
                            || !r.hit.is_finite()
                            || r.hit <= 0.0
                            || (r.reward.energy == 0 && r.reward.material == 0)
                            || r.drop.gadget == 0
                            || r.drop.item == 0
                            || r.drop.count == 0
                            || r.drop.count.checked_mul(r.drop.gain.energy) != Some(r.reward.energy)
                            || r.drop.count.checked_mul(r.drop.gain.material)
                                != Some(r.reward.material)
                            || r.tag_hits
                                .iter()
                                .any(|(k, v)| k.is_empty() || !v.is_finite() || *v <= 0.0)
                    })
                    || row
                        .scripted_loot
                        .as_ref()
                        .is_some_and(|loot| row.kind != Kind::Chest || !loot.valid(0))
                {
                    return Err(String::new());
                }
                let p = row.position();
                if let Some(region) = &row.activation {
                    let center = region.center();
                    let offset = |v: f32| Vec3 {
                        x: center.x + v,
                        y: center.y,
                        z: center.z + v,
                    };
                    let (left, top) = document.grid.coordinate(offset(-region.radius));
                    let (right, bottom) = document.grid.coordinate(offset(region.radius));
                    if i64::from(right) - i64::from(left) > 32
                        || i64::from(bottom) - i64::from(top) > 32
                    {
                        return Err(String::new());
                    }
                    for x in left..=right {
                        for z in top..=bottom {
                            activation_cells
                                .entry((row.scene, x, z))
                                .or_default()
                                .push(index);
                        }
                    }
                }
                if row.kind == Kind::Monster && row.group != 0 && row.config != 0 {
                    enemy_configs
                        .entry((row.scene, row.group, row.config))
                        .or_insert(index);
                }
                if matches!(row.kind, Kind::Gadget | Kind::Gather)
                    && row.group != 0
                    && row.config != 0
                {
                    gadget_configs
                        .entry((row.scene, row.group, row.config))
                        .or_insert(index);
                }
                cells
                    .entry((row.scene, cell(p.x), cell(p.z)))
                    .or_default()
                    .push(index);
                let (x, z) = document.grid.coordinate(p);
                stream_cells
                    .entry((row.scene, x, z))
                    .or_default()
                    .push(index);
            }
            if document
                .chest_rewards
                .values()
                .chain(
                    document
                        .placements
                        .iter()
                        .filter_map(|row| row.scripted_reward.as_ref()),
                )
                .any(|reward| {
                    reward.rolls > 32
                        || reward.fixed.len() > 32
                        || reward.pool.len() > 128
                        || (reward.rolls > 0 && reward.pool.is_empty())
                        || reward
                            .fixed
                            .iter()
                            .chain(&reward.pool)
                            .any(|&(id, count)| id == 0 || count == 0)
                })
            {
                return Err("".into());
            }
            if document
                .drop_gadgets
                .iter()
                .any(|(&item, &gadget)| item == 0 || gadget == 0)
                || document.ranked_monster_drops.values().any(|levels| {
                    levels
                        .iter()
                        .any(|(&level, rule)| level == 0 || !rule.valid(0))
                })
                || document.placements.iter().any(|row| {
                    row.boss_chest_loot
                        .iter()
                        .any(|(&level, rule)| level == 0 || !rule.valid(0))
                })
                || !valid_boss_rewards(&document.boss_reward_rules)
                || document
                    .monster_energy_drops
                    .values()
                    .flatten()
                    .any(|row| !(0. ..=1.).contains(&row.threshold) || !row.loot.valid(0))
                || document.energy_drop_items.iter().any(|(&item, row)| {
                    item == 0 || row.gadget == 0 || row.matching == 0 || row.other == 0
                })
            {
                return Err("".into());
            }
            if document.monster_levels.as_ref().is_some_and(|levels| {
                levels.by_world_level.is_empty()
                    || levels
                        .by_world_level
                        .values()
                        .any(|&level| !(1..=200).contains(&level))
            }) {
                return Err("".into());
            }
            let mut chest_requirements = BTreeMap::new();
            let mut defeat_chests: BTreeMap<_, Vec<_>> = BTreeMap::new();
            let mut destruction_chests: BTreeMap<_, Vec<_>> = BTreeMap::new();
            let mut wave_requirements = BTreeMap::new();
            let mut wave_enemies = std::collections::BTreeSet::new();
            for (index, row) in document.placements.iter().enumerate() {
                for config in &row.unlock_destroyed_gadgets {
                    if row.kind != Kind::Chest || row.state == 0 || row.group == 0 {
                        return Err(String::new());
                    }
                    let gadget = gadget_configs
                        .get(&(row.scene, row.group, *config))
                        .ok_or_else(String::new)?;
                    destruction_chests.entry(*gadget).or_default().push(index);
                }
                if !row.spawn_after_defeat.is_empty() {
                    if row.kind != Kind::Monster || row.group == 0 {
                        return Err(String::new());
                    }
                    let mut prerequisites = Vec::new();
                    for suite in &row.spawn_after_defeat {
                        if suite.is_empty() {
                            return Err(String::new());
                        }
                        let mut enemies = Vec::new();
                        for config in suite {
                            let enemy = *enemy_configs
                                .get(&(row.scene, row.group, *config))
                                .filter(|&&enemy| enemy != index)
                                .ok_or_else(String::new)?;
                            enemies.push(enemy);
                            wave_enemies.insert(enemy);
                        }
                        prerequisites.push(enemies);
                    }
                    wave_requirements.insert(index, prerequisites);
                }
                if row.unlock_enemies.is_empty() {
                    continue;
                }
                if row.kind != Kind::Chest || row.state == 0 || row.group == 0 {
                    return Err(String::new());
                }
                let mut requirements = Vec::new();
                for suite in &row.unlock_enemies {
                    if suite.is_empty() {
                        return Err(String::new());
                    }
                    let mut enemies = Vec::new();
                    for config in suite {
                        let enemy = *enemy_configs
                            .get(&(row.scene, row.group, *config))
                            .ok_or_else(String::new)?;
                        enemies.push(enemy);
                        defeat_chests.entry(enemy).or_default().push(index);
                    }
                    requirements.push(enemies);
                }
                chest_requirements.insert(index, requirements);
            }
            Ok(Self {
                placements: document.placements,
                cooking_fires: document.cooking_fires,
                elemental_gadgets: document.elemental_gadgets,
                elemental_gadget_interaction: document.elemental_gadget_interaction,
                locked_chest_models: document.locked_chest_models,
                cells,
                chest_rewards: document.chest_rewards,
                drop_gadgets: document.drop_gadgets,
                boss_reward_rules: document.boss_reward_rules,
                field_bosses: BTreeMap::new(),
                linked_bosses: BTreeMap::new(),
                dungeon_bosses: BTreeMap::new(),
                field_boss_respawn_seconds: 0,
                monster_drops: document.monster_drops,
                monster_drop_tags: document.monster_drop_tags,
                ranked_monster_drops: document.ranked_monster_drops,
                character_exp_item: document.character_exp_item,
                direct_virtual_reward_items: document.direct_virtual_reward_items,
                monster_energy_drops: document.monster_energy_drops,
                energy_drop_items: document.energy_drop_items,
                monster_levels: document.monster_levels,
                stream_grid: document.grid,
                stream_cells,
                activation_cells,
                chest_requirements,
                defeat_chests,
                destruction_chests,
                wave_requirements,
                wave_enemies,
            })
        }

        pub fn entries(&self) -> &[Placement] {
            &self.placements
        }

        pub fn activating(
            &self,
            cell: (u32, i32, i32),
            pos: Vec3,
        ) -> impl Iterator<Item = usize> + '_ {
            self.activation_cells
                .get(&cell)
                .into_iter()
                .flatten()
                .copied()
                .filter(move |&index| {
                    self.placements[index]
                        .activation
                        .as_ref()
                        .is_some_and(|region| region.contains(pos))
                })
        }

        pub fn chest_reward(&self, gadget: u32) -> Option<&ChestReward> {
            self.chest_rewards.get(&gadget)
        }

        pub fn ranked_monster_drop(&self, monster: u32, level: u16) -> Option<&ScriptedLoot> {
            let tag = self.monster_drop_tags.get(&monster)?;
            self.ranked_monster_drops
                .get(tag)?
                .range(..=level)
                .next_back()
                .map(|(_, rule)| rule)
        }

        pub fn placement_chest_reward<'a>(&'a self, row: &'a Placement) -> Option<&'a ChestReward> {
            row.scripted_reward
                .as_ref()
                .or_else(|| self.chest_reward(row.id))
        }

        pub fn chests_waiting_on(&self, enemy: usize) -> &[usize] {
            self.defeat_chests.get(&enemy).map_or(&[], Vec::as_slice)
        }

        pub fn chests_waiting_on_destruction(&self, gadget: usize) -> &[usize] {
            self.destruction_chests
                .get(&gadget)
                .map_or(&[], Vec::as_slice)
        }

        pub fn chest_requirements(&self, chest: usize) -> &[Vec<usize>] {
            self.chest_requirements
                .get(&chest)
                .map_or(&[], Vec::as_slice)
        }

        pub fn wave_requirements(&self, enemy: usize) -> &[Vec<usize>] {
            self.wave_requirements
                .get(&enemy)
                .map_or(&[], Vec::as_slice)
        }

        pub fn enemy_starts_wave(&self, enemy: usize) -> bool {
            self.wave_enemies.contains(&enemy)
        }

        pub fn placement_level(&self, row: &Placement, world_level: u32) -> u16 {
            if row.animal {
                return row.level;
            }
            let level = self.monster_level(row.level, world_level);
            if row.scene == 104 && crate::canonical::stygian::mare_position(row.id).is_some() {
                match world_level {
                    0 => 1,
                    8.. => level.saturating_add(3),
                    _ => level,
                }
            } else {
                level
            }
        }

        pub fn monster_level(&self, base: u16, world_level: u32) -> u16 {
            if world_level == 0 {
                return base;
            }
            self.monster_levels
                .as_ref()
                .and_then(|levels| levels.by_world_level.get(&world_level).copied())
                .unwrap_or(base)
        }

        pub fn has_world_level(&self, level: u32) -> bool {
            level == 0
                || self
                    .monster_levels
                    .as_ref()
                    .is_some_and(|levels| levels.by_world_level.contains_key(&level))
        }

        pub fn exclude(&mut self, rows: &std::collections::BTreeSet<usize>) {
            for grid in [&mut self.cells, &mut self.stream_cells] {
                grid.retain(|_, cell| {
                    cell.retain(|index| !rows.contains(index));
                    !cell.is_empty()
                });
            }
        }

        pub fn streaming_cell(&self, scene: u32, pos: Vec3) -> (u32, i32, i32) {
            let (x, z) = self.stream_grid.coordinate(pos);
            (scene, x, z)
        }

        pub fn streaming_neighbors(&self, (scene, x, z): (u32, i32, i32)) -> Vec<usize> {
            let n = self.stream_grid.neighbors;
            let mut rows = Vec::new();
            for a in x - n..=x + n {
                for b in z - n..=z + n {
                    if let Some(cell) = self.stream_cells.get(&(scene, a, b)) {
                        rows.extend(cell);
                    }
                }
            }
            rows
        }

        pub fn nearby(&self, scene: u32, pos: Vec3, radius: f32) -> Vec<usize> {
            let mut result = Vec::new();
            for x in cell(pos.x - radius)..=cell(pos.x + radius) {
                for z in cell(pos.z - radius)..=cell(pos.z + radius) {
                    if let Some(rows) = self.cells.get(&(scene, x, z)) {
                        result.extend(rows.iter().copied().filter(|&index| {
                            self.placements[index].distance_squared(pos) <= radius.powi(2)
                        }));
                    }
                }
            }
            result
        }
    }

    impl Grid {
        fn coordinate(&self, pos: Vec3) -> (i32, i32) {
            let width = f32::from(self.width);
            ((pos.x / width) as i32, (pos.z / width) as i32)
        }
    }

    fn cell(value: f32) -> i32 {
        (value / CELL).floor() as i32
    }
}

pub mod catalogs {
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, OnceLock};

    static PROFILE_RESOURCE_DIR: OnceLock<PathBuf> = OnceLock::new();

    pub fn install_profile_resources(profile_path: &Path) -> bool {
        let dir = if astralia_core::distribution::is_dir(profile_path) {
            profile_path
        } else {
            match profile_path.parent() {
                Some(parent) => parent,
                None => return false,
            }
        };
        let res_dir = dir.join("resources");
        if !astralia_core::distribution::is_dir(&res_dir)
            || !astralia_core::profile::install(&res_dir)
        {
            return false;
        }
        let _ = PROFILE_RESOURCE_DIR.set(res_dir);
        true
    }

    pub use astralia_combat::profile::discover_generated_profile_dir;

    fn active_resource_dir() -> Option<&'static Path> {
        if let Some(dir) = PROFILE_RESOURCE_DIR.get() {
            return Some(dir.as_path());
        }
        static FALLBACK: OnceLock<Option<PathBuf>> = OnceLock::new();
        FALLBACK
            .get_or_init(|| discover_generated_profile_dir().map(|d| d.join("resources")))
            .as_deref()
    }

    fn read_profile_resource(
        file_name: &str,
    ) -> Option<astralia_core::distribution::ResourceBytes> {
        read_profile_resource_at(active_resource_dir()?, file_name)
            .ok()
            .filter(|bytes| !bytes.is_empty())
    }

    pub fn read_profile_resource_at(
        directory: &Path,
        file_name: &str,
    ) -> std::io::Result<astralia_core::distribution::ResourceBytes> {
        const MAX_BYTES: u64 = 64 * 1024 * 1024;
        let limit = if file_name == "native-encounters.json" {
            4 * MAX_BYTES
        } else {
            MAX_BYTES
        };
        astralia_core::distribution::read_scoped(&directory.join(file_name), limit)
    }

    pub fn read_profile_resource_file(
        file_name: &str,
    ) -> Option<astralia_core::distribution::ResourceBytes> {
        read_profile_resource(file_name)
    }

    pub fn default_resource_pack(
        build: &str,
    ) -> Result<crate::resource::ResourcePack, crate::resource::ResourceError> {
        let bytes = read_profile_resource("bootstrap.json")
            .ok_or(crate::resource::ResourceError::Bootstrap)?;
        let avatars = cached_avatars().ok_or(crate::resource::ResourceError::Bootstrap)?;
        crate::resource::ResourcePack::from_profile_bootstrap(&bytes, build, avatars)
    }

    pub fn max_promotion_properties(avatar: u32) -> &'static [(u32, f32)] {
        static OVERRIDE: OnceLock<Option<std::collections::HashMap<u32, Vec<(u32, f32)>>>> =
            OnceLock::new();
        let table = OVERRIDE.get_or_init(|| {
            let bytes = read_profile_resource("avatar-promotion-properties.json")?;
            let raw: std::collections::HashMap<String, Vec<(u32, f32)>> =
                serde_json::from_slice(&bytes).ok()?;
            let mut parsed = std::collections::HashMap::with_capacity(raw.len());
            for (k, mut v) in raw {
                if let Ok(id) = k.parse::<u32>() {
                    if let Some(row) = cached_avatars().and_then(|catalog| catalog.get(id)) {
                        v.retain(|&(key, value)| {
                            use crate::values::{FIGHT_CRITICAL, FIGHT_CRITICAL_HURT};
                            let (base, maximum) = match key {
                                FIGHT_CRITICAL => (row.base.critical, row.maximum.critical),
                                FIGHT_CRITICAL_HURT => {
                                    (row.base.critical_hurt, row.maximum.critical_hurt)
                                }
                                _ => return true,
                            };
                            (base + value - maximum).abs() > f32::EPSILON
                        });
                    }
                    parsed.insert(id, v);
                }
            }
            Some(parsed)
        });
        table
            .as_ref()
            .and_then(|map| map.get(&avatar))
            .map_or(&[], Vec::as_slice)
    }

    pub fn promotion_override_key(property: u32) -> u32 {
        match property {
            3 => 2000,
            6 => 2001,
            9 => 2002,
            _ => property,
        }
    }

    pub mod moonsign {
        #[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
        pub struct Party {
            pub level: u8,
            pub charged: bool,
            pub bloom: bool,
            pub crystallize: bool,
        }

        pub const BONUS_DURATION_SECS: u64 = 20;
        pub const PARAMETERS: &[(&str, f32)] = &[
            ("DamageUpMax", 0.36),
            ("DamageUpFactor_Attack", 0.00009),
            ("DamageUpFactor_Hp", 0.000006),
            ("DamageUpFactor_Defense", 0.0001),
            ("DamageUpFactor_Mastery", 0.000225),
            ("BuffDuration", BONUS_DURATION_SECS as f32),
        ];
        pub const CHARGED_CHECK_TEAM: [u32; 4] = [10000014, 10000006, 10000116, 10000121];
        pub const FOUR_PLAYER_CHARGED_CHECK_TEAM: [u32; 4] =
            [10000014, 10000054, 10000006, 10000116];
        pub const FOUR_PLAYER_CRYSTALLIZE_CHECK_TEAM: [u32; 4] =
            [10000014, 10000125, 10000027, 10000030];

        pub fn gadget_observation(gadget: u32) -> Option<&'static str> {
            Some(match gadget {
                70950227 => "thundercloud",
                70950231 | 70950234 => "moondrift",
                70950233 | 70950235 => "moondrift_bullet",
                _ => return None,
            })
        }

        #[derive(serde::Deserialize)]
        struct DynamicMoonsign {
            members: Vec<u32>,
            charged: Vec<u32>,
            bloom: Vec<u32>,
            crystallize: Vec<u32>,
        }

        fn dynamic() -> Option<&'static DynamicMoonsign> {
            static DATA: std::sync::OnceLock<Option<DynamicMoonsign>> = std::sync::OnceLock::new();
            DATA.get_or_init(|| {
                let bytes = super::read_profile_resource("moonsign.json")?;
                let mut parsed: DynamicMoonsign = serde_json::from_slice(&bytes).ok()?;
                parsed.members.sort_unstable();
                parsed.charged.sort_unstable();
                parsed.bloom.sort_unstable();
                parsed.crystallize.sort_unstable();
                (!parsed.members.is_empty()).then_some(parsed)
            })
            .as_ref()
        }

        pub fn member(avatar: u32) -> bool {
            dynamic().is_some_and(|d| d.members.binary_search(&avatar).is_ok())
        }

        pub fn party(avatars: impl IntoIterator<Item = u32>) -> Party {
            let Some(d) = dynamic() else {
                return Party::default();
            };
            let members: std::collections::BTreeSet<_> = avatars
                .into_iter()
                .filter(|id| d.members.binary_search(id).is_ok())
                .collect();
            Party {
                level: members.len().min(2) as u8,
                charged: members.iter().any(|id| d.charged.binary_search(id).is_ok()),
                bloom: members.iter().any(|id| d.bloom.binary_search(id).is_ok()),
                crystallize: members
                    .iter()
                    .any(|id| d.crystallize.binary_search(id).is_ok()),
            }
        }
    }

    pub mod skill_windows {
        #[derive(serde::Deserialize)]
        struct DynamicSkillWindows {
            mitya_window_seconds: u64,
            mitya_mode_modifiers: [i32; 2],
        }

        fn dynamic() -> Option<&'static DynamicSkillWindows> {
            static DATA: std::sync::OnceLock<Option<DynamicSkillWindows>> =
                std::sync::OnceLock::new();
            DATA.get_or_init(|| {
                let bytes = super::read_profile_resource("skill-windows.json")?;
                serde_json::from_slice(&bytes).ok()
            })
            .as_ref()
        }

        pub fn mitya_window_seconds() -> u64 {
            dynamic().map_or(0, |d| d.mitya_window_seconds)
        }

        pub fn mitya_mode_modifiers() -> [i32; 2] {
            dynamic().map_or([0, 0], |d| d.mitya_mode_modifiers)
        }
    }

    pub mod invulnerability {
        #[derive(serde::Deserialize)]
        struct DynamicInvuln {
            modifiers: Vec<(u32, i32)>,
        }

        pub fn modifiers() -> &'static [(u32, i32)] {
            static DATA: std::sync::OnceLock<Vec<(u32, i32)>> = std::sync::OnceLock::new();
            DATA.get_or_init(|| {
                let Some(bytes) = super::read_profile_resource("avatar-invulnerability.json")
                else {
                    return Vec::new();
                };
                let Ok(mut parsed) = serde_json::from_slice::<DynamicInvuln>(&bytes) else {
                    return Vec::new();
                };
                parsed.modifiers.sort_unstable();
                parsed.modifiers.dedup();
                parsed.modifiers
            })
            .as_slice()
        }

        pub fn is_invulnerable(parent: u32, config: i32) -> bool {
            modifiers().binary_search(&(parent, config)).is_ok()
        }

        pub fn has_parent(parent: u32) -> bool {
            modifiers().iter().any(|&(p, _)| p == parent)
        }
    }

    pub mod talent_abilities {
        #[derive(serde::Deserialize)]
        struct DynamicTalentAbilities {
            entries: Vec<(u32, Vec<u32>)>,
        }

        fn dynamic() -> Option<&'static std::collections::HashMap<u32, Vec<u32>>> {
            static DATA: std::sync::OnceLock<Option<std::collections::HashMap<u32, Vec<u32>>>> =
                std::sync::OnceLock::new();
            DATA.get_or_init(|| {
                let bytes = super::read_profile_resource("avatar-talent-abilities.json")?;
                let parsed: DynamicTalentAbilities = serde_json::from_slice(&bytes).ok()?;
                (!parsed.entries.is_empty()).then(|| parsed.entries.into_iter().collect())
            })
            .as_ref()
        }

        pub fn for_talent(talent_id: u32) -> &'static [u32] {
            dynamic()
                .and_then(|map| map.get(&talent_id))
                .map_or(&[], Vec::as_slice)
        }
    }

    pub mod team_factions {
        #[derive(serde::Deserialize)]
        struct DynamicTeamFactions {
            #[serde(default)]
            lydwt_front: Vec<u32>,
            #[serde(default)]
            lydwt_back: Vec<u32>,
            #[serde(default)]
            hexenzirkel: Vec<u32>,
            #[serde(default)]
            team_abilities: Vec<u32>,
        }

        fn dynamic() -> Option<&'static DynamicTeamFactions> {
            static DATA: std::sync::OnceLock<Option<DynamicTeamFactions>> =
                std::sync::OnceLock::new();
            DATA.get_or_init(|| {
                let bytes = super::read_profile_resource("team-factions.json")?;
                let mut parsed: DynamicTeamFactions = serde_json::from_slice(&bytes).ok()?;
                parsed.lydwt_front.sort_unstable();
                parsed.lydwt_back.sort_unstable();
                parsed.hexenzirkel.sort_unstable();
                Some(parsed)
            })
            .as_ref()
        }

        pub fn lydwt_level(avatars: impl IntoIterator<Item = u32>) -> u8 {
            let Some(d) = dynamic() else {
                return 0;
            };
            let unique: std::collections::BTreeSet<u32> =
                avatars.into_iter().filter(|&id| id != 0).collect();
            for &a in &unique {
                if d.lydwt_front.binary_search(&a).is_err() {
                    continue;
                }
                for &b in &unique {
                    if a != b && d.lydwt_back.binary_search(&b).is_ok() {
                        return 1;
                    }
                }
            }
            0
        }

        pub fn hexenzirkel_level(avatars: impl IntoIterator<Item = u32>) -> u8 {
            let Some(d) = dynamic() else {
                return 0;
            };
            let count = avatars
                .into_iter()
                .filter(|&id| id != 0)
                .collect::<std::collections::BTreeSet<u32>>()
                .into_iter()
                .filter(|id| d.hexenzirkel.binary_search(id).is_ok())
                .count();
            count.min(u8::MAX as usize) as u8
        }

        pub fn team_abilities() -> &'static [u32] {
            dynamic().map_or(&[], |d| d.team_abilities.as_slice())
        }
    }

    pub mod gadget_startup_abilities {
        #[derive(serde::Deserialize)]
        struct DynamicGadgetAbilities {
            entries: Vec<(u32, Vec<u32>)>,
        }

        fn dynamic() -> Option<&'static std::collections::HashMap<u32, Vec<u32>>> {
            static DATA: std::sync::OnceLock<Option<std::collections::HashMap<u32, Vec<u32>>>> =
                std::sync::OnceLock::new();
            DATA.get_or_init(|| {
                let bytes = super::read_profile_resource("gadget-startup-abilities.json")?;
                let parsed: DynamicGadgetAbilities = serde_json::from_slice(&bytes).ok()?;
                (!parsed.entries.is_empty()).then(|| parsed.entries.into_iter().collect())
            })
            .as_ref()
        }

        pub fn for_gadget(gadget_id: u32) -> &'static [u32] {
            dynamic()
                .and_then(|map| map.get(&gadget_id))
                .map_or(&[], Vec::as_slice)
        }
    }

    pub mod special_energy {
        pub use astralia_combat::profile::{
            SpecialEnergy as Definition, special_energy as definition,
        };
    }

    pub mod stamina {
        pub use crate::resource::stamina::{Anastasya, InnateReduction, Rules};
        use std::sync::OnceLock;

        pub fn rules() -> Option<&'static Rules> {
            static DATA: OnceLock<Option<Rules>> = OnceLock::new();
            DATA.get_or_init(|| {
                let bytes = super::read_profile_resource("stamina.json")?;
                let parsed = serde_json::from_slice::<Rules>(&bytes).ok()?;
                parsed.valid().then_some(parsed)
            })
            .as_ref()
        }
    }

    pub mod items {
        #[derive(serde::Deserialize)]
        struct ProfileItems {
            all_items: Vec<(u32, u32)>,
            #[serde(default)]
            furniture_ids: std::collections::BTreeSet<u32>,
            stack_limits: Vec<(u32, u32)>,
            #[serde(default)]
            unpresentable_items: std::collections::BTreeSet<u32>,
            field_gather_effects: Option<std::collections::BTreeSet<u32>>,
        }

        fn loaded() -> Option<&'static ProfileItems> {
            static DATA: std::sync::OnceLock<Option<ProfileItems>> = std::sync::OnceLock::new();
            DATA.get_or_init(|| {
                let bytes = super::read_profile_resource("items.json")?;
                let mut parsed: ProfileItems = serde_json::from_slice(&bytes).ok()?;
                parsed.all_items.sort_unstable_by_key(|row| row.0);
                parsed.stack_limits.sort_unstable_by_key(|row| row.0);
                (!parsed.all_items.is_empty() && !parsed.stack_limits.is_empty()).then_some(parsed)
            })
            .as_ref()
        }

        pub fn all_items() -> &'static [(u32, u32)] {
            loaded().map_or(&[], |d| d.all_items.as_slice())
        }

        pub fn furniture_ids() -> impl Iterator<Item = u32> {
            loaded()
                .into_iter()
                .flat_map(|d| d.furniture_ids.iter().copied())
        }

        pub fn stack_limits() -> &'static [(u32, u32)] {
            loaded().map_or(&[], |d| d.stack_limits.as_slice())
        }

        pub fn profile_stack_limit(id: u32) -> Option<u32> {
            let limits = &loaded()?.stack_limits;
            let index = limits.binary_search_by_key(&id, |row| row.0).ok()?;
            Some(limits[index].1).filter(|&limit| limit > 0)
        }

        pub fn is_unpresentable(id: u32) -> bool {
            loaded().is_some_and(|items| items.unpresentable_items.contains(&id))
        }

        pub fn field_gather_effects() -> Option<&'static std::collections::BTreeSet<u32>> {
            loaded()?.field_gather_effects.as_ref()
        }
    }

    pub mod artifact_sets {
        pub struct NativeSetAbility {
            pub id: u32,
            pub set: u32,
            pub pieces: usize,
            pub name: &'static str,
            pub handler: Option<i32>,
            pub parameters: &'static [(&'static str, f32)],
        }

        #[derive(serde::Deserialize)]
        struct DynamicSetAbilityRow {
            id: u32,
            set: u32,
            pieces: usize,
            name: String,
            handler: Option<i32>,
            parameters: Vec<(String, f32)>,
        }

        #[derive(serde::Deserialize)]
        struct DynamicArtifactSetCombat {
            fight_properties: Vec<(u32, usize, Vec<(u32, f32)>)>,
            native_abilities: Vec<DynamicSetAbilityRow>,
        }

        struct LeakedSetCombat {
            fight_properties: &'static [(u32, usize, &'static [(u32, f32)])],
            native_abilities: &'static [NativeSetAbility],
        }

        fn dynamic_set_combat() -> Option<&'static LeakedSetCombat> {
            static DATA: std::sync::OnceLock<Option<LeakedSetCombat>> = std::sync::OnceLock::new();
            DATA.get_or_init(|| {
                let bytes = super::read_profile_resource("artifact-set-combat.json")?;
                let parsed: DynamicArtifactSetCombat = serde_json::from_slice(&bytes).ok()?;
                if parsed.fight_properties.is_empty() {
                    return None;
                }
                let fp: Vec<(u32, usize, &'static [(u32, f32)])> = parsed
                    .fight_properties
                    .into_iter()
                    .map(|(set, pieces, props)| {
                        let leaked_props: &'static [(u32, f32)] =
                            Box::leak(props.into_boxed_slice());
                        (set, pieces, leaked_props)
                    })
                    .collect();
                let na: Vec<NativeSetAbility> = parsed
                    .native_abilities
                    .into_iter()
                    .map(|row| {
                        let name: &'static str = Box::leak(row.name.into_boxed_str());
                        let params: Vec<(&'static str, f32)> = row
                            .parameters
                            .into_iter()
                            .map(|(k, v)| (Box::leak(k.into_boxed_str()) as &'static str, v))
                            .collect();
                        NativeSetAbility {
                            id: row.id,
                            set: row.set,
                            pieces: row.pieces,
                            name,
                            handler: row.handler,
                            parameters: Box::leak(params.into_boxed_slice()),
                        }
                    })
                    .collect();
                Some(LeakedSetCombat {
                    fight_properties: Box::leak(fp.into_boxed_slice()),
                    native_abilities: Box::leak(na.into_boxed_slice()),
                })
            })
            .as_ref()
        }

        pub fn set_fight_properties() -> &'static [(u32, usize, &'static [(u32, f32)])] {
            dynamic_set_combat().map_or(&[], |d| d.fight_properties)
        }

        pub fn set_native_abilities() -> &'static [NativeSetAbility] {
            dynamic_set_combat().map_or(&[], |d| d.native_abilities)
        }

        pub fn set_pieces() -> &'static [(u32, [u32; 5])] {
            super::loaded_dynamic_artifacts().map_or(&[], |d| d.set_pieces.as_slice())
        }

        pub fn piece_identity(piece: u32) -> Option<(u32, u32)> {
            let dynamic = super::dynamic_piece_identities()?;
            let idx = dynamic.binary_search_by_key(&piece, |row| row.0).ok()?;
            let (_, set, slot) = dynamic[idx];
            Some((set, slot))
        }
    }

    pub mod weapon_growth {
        pub struct NativeWeaponPassive {
            pub id: u32,
            pub weapon: u32,
            pub affix: u32,
            pub refinement: u32,
            pub name: &'static str,
            pub handler: Option<i32>,
            pub parameters: &'static [(&'static str, f32)],
        }

        #[derive(serde::Deserialize)]
        struct DynamicWeaponPassiveRow {
            id: u32,
            weapon: u32,
            affix: u32,
            refinement: u32,
            name: String,
            handler: Option<i32>,
            parameters: Vec<(String, f32)>,
        }

        #[derive(serde::Deserialize)]
        struct DynamicWeaponPassives {
            passives: Vec<DynamicWeaponPassiveRow>,
        }

        pub fn native_weapon_passives() -> &'static [NativeWeaponPassive] {
            static DATA: std::sync::OnceLock<&'static [NativeWeaponPassive]> =
                std::sync::OnceLock::new();
            DATA.get_or_init(|| {
                let Some(bytes) = super::read_profile_resource("weapon-native-passives.json")
                else {
                    return &[];
                };
                let Ok(parsed) = serde_json::from_slice::<DynamicWeaponPassives>(&bytes) else {
                    return &[];
                };
                let list: Vec<NativeWeaponPassive> = parsed
                    .passives
                    .into_iter()
                    .map(|row| {
                        let name: &'static str = Box::leak(row.name.into_boxed_str());
                        let params: Vec<(&'static str, f32)> = row
                            .parameters
                            .into_iter()
                            .map(|(k, v)| (Box::leak(k.into_boxed_str()) as &'static str, v))
                            .collect();
                        NativeWeaponPassive {
                            id: row.id,
                            weapon: row.weapon,
                            affix: row.affix,
                            refinement: row.refinement,
                            name,
                            handler: row.handler,
                            parameters: Box::leak(params.into_boxed_slice()),
                        }
                    })
                    .collect();
                Box::leak(list.into_boxed_slice())
            })
        }

        fn data() -> Option<&'static crate::resource::weapon_growth::Growth> {
            static DATA: std::sync::OnceLock<Option<crate::resource::weapon_growth::Growth>> =
                std::sync::OnceLock::new();
            DATA.get_or_init(|| {
                let bytes = super::read_profile_resource("weapon-growth.json")?;
                serde_json::from_slice(&bytes).ok()
            })
            .as_ref()
        }

        pub fn at(id: u32, level: u32) -> Option<crate::resource::weapon_growth::Level> {
            data()?.at(id, level)
        }

        pub fn affix_props(id: u32, refinement: u8) -> Option<&'static [(u32, f32)]> {
            data()?.affix_props(id, refinement)
        }
    }

    #[derive(Debug, serde::Deserialize)]
    pub struct ProfileCosmetics {
        pub pictures: Vec<u32>,
        pub frames: Vec<u32>,
        pub namecards: Vec<u32>,
        #[serde(rename = "pictureQuestChildren")]
        pub quests: Vec<PictureQuest>,
    }

    #[derive(Debug, serde::Deserialize)]
    pub struct PictureQuest {
        pub parent: u32,
        pub children: Vec<u32>,
    }

    pub fn cached_profile_cosmetics() -> Option<&'static ProfileCosmetics> {
        static CATALOG: OnceLock<Option<ProfileCosmetics>> = OnceLock::new();
        CATALOG
            .get_or_init(|| {
                let bytes = read_profile_resource("profile-cosmetics.json")?;
                let catalog: ProfileCosmetics = serde_json::from_slice(&bytes).ok()?;
                for ids in [&catalog.pictures, &catalog.frames, &catalog.namecards] {
                    if ids.is_empty()
                        || ids.len() > 8192
                        || ids.contains(&0)
                        || !ids.windows(2).all(|w| w[0] < w[1])
                    {
                        return None;
                    }
                }
                Some(catalog)
            })
            .as_ref()
    }

    pub fn apply_encounter_monsters(
        catalog: &mut crate::resource::monsters::MonsterCatalog,
    ) -> Result<(), crate::resource::ResourceError> {
        if let Some(bytes) = read_profile_resource("native-encounters.json") {
            let _ = apply_encounter_source(catalog, &bytes);
        }
        if let Some(bytes) = read_profile_resource("stygian.json") {
            let _ = apply_encounter_source(catalog, &bytes);
        }
        Ok(())
    }

    pub mod stygian {
        pub fn high_hp() -> Option<&'static [[u32; 3]]> {
            let hp = loaded()?.high_hp.as_deref().filter(|rows| {
                matches!(rows.len(), 2 | 3) && rows.iter().flatten().all(|hp| *hp > 0)
            });
            hp
        }
        pub const ULTIMATE_WOLF_CHILD_HP_RATIO: f32 = 3.0;

        #[derive(serde::Deserialize)]
        struct ProfileStygian {
            #[serde(default)]
            high_hp: Option<Vec<[u32; 3]>>,
            #[serde(default)]
            monsters: Vec<Vec<u32>>,
            #[serde(default)]
            revise_levels: Vec<u16>,
            #[serde(default)]
            ultimate_target_seconds: u32,
        }

        fn loaded() -> Option<&'static ProfileStygian> {
            static DATA: std::sync::OnceLock<Option<ProfileStygian>> = std::sync::OnceLock::new();
            DATA.get_or_init(|| {
                let bytes = super::read_profile_resource("stygian.json")?;
                serde_json::from_slice(&bytes).ok()
            })
            .as_ref()
        }

        pub fn monster_for(difficulty_idx: usize, round_idx: usize) -> u32 {
            loaded()
                .and_then(|d| d.monsters.get(difficulty_idx))
                .and_then(|row| row.get(round_idx))
                .copied()
                .unwrap_or(0)
        }

        pub fn level_for(difficulty_idx: usize) -> u16 {
            loaded()
                .and_then(|d| d.revise_levels.get(difficulty_idx))
                .copied()
                .filter(|&lv| lv > 0)
                .unwrap_or(90)
        }

        pub fn monsters_grid() -> [[u32; 3]; 6] {
            std::array::from_fn(|d| std::array::from_fn(|r| monster_for(d, r)))
        }

        pub fn levels_array() -> [u16; 6] {
            std::array::from_fn(level_for)
        }

        pub fn ultimate_target_seconds() -> u32 {
            loaded()
                .map(|d| d.ultimate_target_seconds)
                .filter(|&s| s > 0)
                .unwrap_or(180)
        }

        pub fn hp_drops(monster: u32) -> impl Iterator<Item = (f32, u32)> {
            static SOURCE: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
            let source = SOURCE.get_or_init(|| {
                super::read_profile_resource("stygian.json")
                    .and_then(|b| serde_json::from_slice(&b).ok())
                    .unwrap_or_default()
            });
            source["monster_definitions"][monster.to_string()]["hpDrops"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|row| {
                    let percent = row["hpPercent"].as_f64()?;
                    if !(0.0..100.0).contains(&percent) || percent == 0.0 {
                        return None;
                    }
                    Some((
                        percent as f32 / 100.,
                        u32::try_from(row["dropId"].as_u64()?).ok()?,
                    ))
                })
        }
    }

    pub fn apply_encounter_source(
        catalog: &mut crate::resource::monsters::MonsterCatalog,
        bytes: &[u8],
    ) -> Result<(), crate::resource::ResourceError> {
        use crate::resource::{LimitedVec, monsters::Growth};
        let source: serde_json::Value =
            serde_json::from_slice(bytes).map_err(|_| crate::resource::ResourceError::Format)?;
        let mut definitions = catalog.definitions.as_slice().to_vec();
        let mut growth = catalog.growth.as_slice().to_vec();
        let mut curve_ids = std::collections::BTreeMap::new();
        let curves = source["growth_curves"]
            .as_object()
            .ok_or(crate::resource::ResourceError::Format)?;
        for (name, values) in curves {
            let values: Vec<f32> = serde_json::from_value(values.clone())
                .map_err(|_| crate::resource::ResourceError::Format)?;
            let id =
                u16::try_from(growth.len()).map_err(|_| crate::resource::ResourceError::Limit)?;
            growth.push(Growth {
                values: LimitedVec::new(values)?,
            });
            curve_ids.insert(name.as_str(), id);
        }
        let number = |row: &serde_json::Value, key: &str| {
            row[key]
                .as_f64()
                .map(|n| n as f32)
                .ok_or(crate::resource::ResourceError::Format)
        };
        let optional_number = |row: &serde_json::Value, key: &str| match row.get(key) {
            None | Some(serde_json::Value::Null) => Ok(0.0),
            Some(v) => v
                .as_f64()
                .map(|n| n as f32)
                .ok_or(crate::resource::ResourceError::Format),
        };
        let rows = source["monster_definitions"]
            .as_object()
            .ok_or(crate::resource::ResourceError::Format)?;
        for (key, row) in rows {
            let id: u32 = key
                .parse()
                .map_err(|_| crate::resource::ResourceError::Format)?;
            let Some(definition) = definitions.iter_mut().find(|d| d.id == id) else {
                continue;
            };
            definition.hp = optional_number(row, "hpBase")?;
            definition.attack = optional_number(row, "attackBase")?;
            definition.defense = optional_number(row, "defenseBase")?;
            if let Some(affixes) = row.get("affix") {
                definition.affixes = LimitedVec::new(
                    serde_json::from_value(affixes.clone())
                        .map_err(|_| crate::resource::ResourceError::Format)?,
                )?;
            }
            let display = &source["monster_display"][key];
            if let Some(title_id) = display["title_id"]
                .as_u64()
                .and_then(|v| u32::try_from(v).ok())
            {
                definition.title_id = title_id;
            }
            definition.special_name_id = display["special_name_ids"]
                .as_array()
                .and_then(|ids| ids.first())
                .and_then(|v| v.as_u64())
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(0);
            for (index, field) in [
                "physicalSubHurt",
                "fireSubHurt",
                "elecSubHurt",
                "waterSubHurt",
                "grassSubHurt",
                "windSubHurt",
                "rockSubHurt",
                "iceSubHurt",
            ]
            .into_iter()
            .enumerate()
            {
                if let Ok(v) = number(row, field) {
                    definition.resistances[index] = v;
                }
            }
            if let Some(prop_curves) = row["propGrowCurves"].as_array() {
                for (index, property) in [
                    "FIGHT_PROP_BASE_HP",
                    "FIGHT_PROP_BASE_ATTACK",
                    "FIGHT_PROP_BASE_DEFENSE",
                ]
                .into_iter()
                .enumerate()
                {
                    if let Some(curve) = prop_curves
                        .iter()
                        .find(|r| r["type"] == property)
                        .and_then(|r| r["growCurve"].as_str())
                        && let Some(&cid) = curve_ids.get(curve)
                    {
                        definition.curves[index] = cid;
                    }
                }
            }
        }
        catalog.definitions = LimitedVec::new(definitions)?;
        catalog.growth = LimitedVec::new(growth)?;
        catalog.validate()
    }

    struct DynamicArtifacts {
        catalog: crate::resource::artifacts::Catalog,
        piece_identities: Vec<(u32, u32, u32)>,
        set_pieces: Vec<(u32, [u32; 5])>,
    }

    static EMPTY_ARTIFACTS: crate::resource::artifacts::Catalog =
        crate::resource::artifacts::Catalog {
            definitions: &[],
            options: &[],
            subs: &[],
            all_ids: &[],
            default_subs: &[],
            max_levels: &[],
            usable_subs: &[],
            append_depots: &[],
            sub_depots: &[],
            rarities: &[],
        };

    fn loaded_dynamic_artifacts() -> Option<&'static DynamicArtifacts> {
        #[derive(serde::Deserialize)]
        struct Source {
            definitions: Vec<crate::resource::artifacts::Definition>,
            options: Vec<(u32, u32, u32, f32)>,
            subs: Vec<(u32, u32, f32)>,
            all_ids: Vec<u32>,
            #[serde(default)]
            default_subs: Vec<u32>,
            #[serde(default)]
            set_pieces: Vec<(u32, [u32; 5])>,
            #[serde(default)]
            usable_subs: Vec<u32>,
            #[serde(default)]
            piece_identities: Vec<(u32, u32, u32)>,
            #[serde(default)]
            max_levels: Vec<(u32, u32)>,
            #[serde(default)]
            append_depots: Vec<(u32, u32)>,
            #[serde(default)]
            sub_depots: Vec<(u32, u32)>,
            #[serde(default)]
            rarities: Vec<(u32, u32)>,
        }
        static DATA: OnceLock<Option<DynamicArtifacts>> = OnceLock::new();
        DATA.get_or_init(|| {
            let bytes = read_profile_resource("artifacts.json")?;
            let mut src: Source = serde_json::from_slice(&bytes).ok()?;
            if src.definitions.is_empty() || src.all_ids.is_empty() {
                return None;
            }
            src.all_ids.sort_unstable();
            src.all_ids.dedup();
            src.piece_identities.sort_unstable_by_key(|r| r.0);
            src.set_pieces.sort_unstable_by_key(|r| r.0);
            src.usable_subs.sort_unstable();
            let definitions: &'static [crate::resource::artifacts::Definition] =
                Box::leak(src.definitions.into_boxed_slice());
            let options: &'static [(u32, u32, u32, f32)] =
                Box::leak(src.options.into_boxed_slice());
            let subs: &'static [(u32, u32, f32)] = Box::leak(src.subs.into_boxed_slice());
            let all_ids: &'static [u32] = Box::leak(src.all_ids.into_boxed_slice());
            let default_subs: &'static [u32] = Box::leak(src.default_subs.into_boxed_slice());
            let usable_subs: &'static [u32] = Box::leak(src.usable_subs.into_boxed_slice());
            let max_levels: &'static [(u32, u32)] = Box::leak(src.max_levels.into_boxed_slice());
            let append_depots: &'static [(u32, u32)] =
                Box::leak(src.append_depots.into_boxed_slice());
            let sub_depots: &'static [(u32, u32)] = Box::leak(src.sub_depots.into_boxed_slice());
            let rarities: &'static [(u32, u32)] = Box::leak(src.rarities.into_boxed_slice());
            Some(DynamicArtifacts {
                catalog: crate::resource::artifacts::Catalog {
                    definitions,
                    options,
                    subs,
                    all_ids,
                    default_subs,
                    max_levels,
                    usable_subs,
                    append_depots,
                    sub_depots,
                    rarities,
                },
                piece_identities: src.piece_identities,
                set_pieces: src.set_pieces,
            })
        })
        .as_ref()
    }

    pub fn artifacts_catalog() -> &'static crate::resource::artifacts::Catalog {
        loaded_dynamic_artifacts().map_or(&EMPTY_ARTIFACTS, |d| &d.catalog)
    }

    fn dynamic_piece_identities() -> Option<&'static [(u32, u32, u32)]> {
        loaded_dynamic_artifacts().map(|d| d.piece_identities.as_slice())
    }

    type AvatarSkillCharges = std::collections::HashMap<u32, u32>;

    struct AvatarResources {
        catalog: Arc<crate::resource::avatars::AvatarCatalog>,
        skill_charges: AvatarSkillCharges,
    }

    fn cached_avatar_resources() -> Option<&'static AvatarResources> {
        #[derive(serde::Deserialize)]
        struct Source {
            rows: crate::resource::LimitedVec<crate::resource::avatars::AvatarRow, 256>,
            #[serde(default)]
            skill_charges: AvatarSkillCharges,
        }
        static RESOURCES: OnceLock<Option<AvatarResources>> = OnceLock::new();
        RESOURCES
            .get_or_init(|| {
                let bytes = read_profile_resource("avatars.json")?;
                let source: Source = serde_json::from_slice(&bytes).ok()?;
                let catalog = crate::resource::avatars::AvatarCatalog { rows: source.rows };
                catalog.validate().ok()?;
                Some(AvatarResources {
                    catalog: Arc::new(catalog),
                    skill_charges: source.skill_charges,
                })
            })
            .as_ref()
    }

    pub fn cached_avatar_skill_charges() -> Option<&'static AvatarSkillCharges> {
        Some(&cached_avatar_resources()?.skill_charges)
    }

    pub fn cached_avatars() -> Option<&'static Arc<crate::resource::avatars::AvatarCatalog>> {
        Some(&cached_avatar_resources()?.catalog)
    }

    pub fn cached_weapons() -> Option<&'static Arc<crate::resource::weapons::WeaponCatalog>> {
        static CATALOG: OnceLock<Option<Arc<crate::resource::weapons::WeaponCatalog>>> =
            OnceLock::new();
        CATALOG
            .get_or_init(|| {
                let bytes = read_profile_resource("weapons.json")?;
                crate::resource::weapons::WeaponCatalog::from_profile_json(&bytes)
                    .ok()
                    .map(Arc::new)
            })
            .as_ref()
    }

    pub fn moon_gecko(monster: u32) -> bool {
        (26_302_101..=26_302_107).contains(&monster)
    }

    pub fn monster_catalog()
    -> Result<crate::resource::monsters::MonsterCatalog, crate::resource::ResourceError> {
        let bytes =
            read_profile_resource("monsters.json").ok_or(crate::resource::ResourceError::Format)?;
        let dir = active_resource_dir()
            .and_then(Path::parent)
            .ok_or(crate::resource::ResourceError::Format)?;
        let manifest =
            astralia_core::distribution::read_scoped(&dir.join("manifest.json"), 4 * 1024 * 1024)
                .ok();
        let metadata = manifest
            .as_deref()
            .and_then(|data| serde_json::from_slice::<serde_json::Value>(data).ok());
        let build = metadata
            .as_ref()
            .and_then(|v| v.get("client_build")?.as_str())
            .unwrap_or("default");
        crate::resource::monsters::MonsterCatalog::from_profile_json(&bytes, build)
    }

    pub fn cached_cosmetics() -> Option<&'static crate::resource::cosmetics::CosmeticCatalog> {
        static CATALOG: OnceLock<Option<crate::resource::cosmetics::CosmeticCatalog>> =
            OnceLock::new();
        CATALOG
            .get_or_init(|| {
                let profile = read_profile_resource("profile-cosmetics.json")?;
                let extra = read_profile_resource("cosmetics-extra.json")?;
                crate::resource::cosmetics::CosmeticCatalog::from_profile_jsons(&profile, &extra)
                    .ok()
            })
            .as_ref()
    }

    pub fn rifthound_corrosion_source(monster: u32) -> bool {
        matches!(monster, 22_050_101..=22_050_103 | 22_050_201..=22_050_204 | 22_050_207)
    }
}

pub mod avatars {
    use crate::resource::{AvatarDefinition, LimitedVec, ResourceError};
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Serialize, Deserialize)]
    pub struct AvatarDepotVariant {
        pub element: String,
        pub energy_properties: [u32; 2],
        pub base: AvatarDefinition,
        pub maximum: AvatarDefinition,
        pub talents: LimitedVec<u32, 6>,
        pub inherent: LimitedVec<u32, 16>,
        pub special: LimitedVec<u32, 16>,
        pub constellation_bonuses: LimitedVec<(u8, u32, u32), 6>,
        pub skill_max: LimitedVec<(u32, u32), 16>,
    }
    #[derive(Debug, Serialize, Deserialize)]
    pub struct AvatarRow {
        pub available_skill_depots: LimitedVec<u32, 8>,
        pub depot_variants: LimitedVec<AvatarDepotVariant, 8>,
        pub energy_properties: [u32; 2],
        pub base: AvatarDefinition,
        pub maximum: AvatarDefinition,
        pub level: u32,
        pub promote: u32,
        pub friendship: u32,
        pub talents: LimitedVec<u32, 6>,
        pub inherent: LimitedVec<u32, 16>,
        pub special: LimitedVec<u32, 16>,
        pub constellation_bonuses: LimitedVec<(u8, u32, u32), 6>,
        pub skill_max: LimitedVec<(u32, u32), 16>,
    }
    impl AvatarRow {
        pub fn variant_for_element(&self, element: &str) -> Option<&AvatarDepotVariant> {
            self.depot_variants
                .as_slice()
                .iter()
                .find(|variant| variant.element == element)
        }
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct AvatarCatalog {
        pub rows: LimitedVec<AvatarRow, 256>,
    }
    impl AvatarCatalog {
        pub fn decode(bytes: &[u8]) -> Result<Self, ResourceError> {
            if bytes.len() < 16 || bytes.len() > 256 * 1024 || &bytes[..8] != b"ASTRV004" {
                return Err(ResourceError::Format);
            }
            let sum =
                u64::from_le_bytes(bytes[8..16].try_into().map_err(|_| ResourceError::Format)?);
            if sum != xxhash_rust::xxh3::xxh3_64(&bytes[16..]) {
                return Err(ResourceError::Format);
            }
            let (catalog, tail) = postcard::take_from_bytes::<Self>(&bytes[16..])?;
            if !tail.is_empty() {
                return Err(ResourceError::Format);
            }
            catalog.validate()?;
            Ok(catalog)
        }
        pub fn validate(&self) -> Result<(), ResourceError> {
            let rows = self.rows.as_slice();
            if rows.is_empty()
                || rows.windows(2).any(|w| w[0].base.id >= w[1].base.id)
                || rows.iter().any(|r| {
                    r.base.id == 0
                        || (r.energy_properties[0] == 0) != (r.energy_properties[1] == 0)
                        || r.energy_properties[0] != 0
                            && r.energy_properties[0] == r.energy_properties[1]
                        || r.base.id != r.maximum.id
                        || r.base.model_hashes.contains(&0)
                        || r.base.skill_depot == 0
                        || r.level == 0
                        || r.level > 200
                        || r.promote > 20
                        || r.friendship > 20
                        || r.special.as_slice().contains(&0)
                        || r.constellation_bonuses
                            .as_slice()
                            .iter()
                            .any(|(c, group, bonus)| {
                                !(1..=6).contains(c) || *group == 0 || !(1..=5).contains(bonus)
                            })
                        || r.skill_max
                            .as_slice()
                            .iter()
                            .any(|(id, l)| *id == 0 || *l == 0 || *l > 15)
                        || r.available_skill_depots
                            .as_slice()
                            .iter()
                            .any(|id| *id == 0)
                        || r.available_skill_depots.as_slice().iter().enumerate().any(
                            |(index, id)| r.available_skill_depots.as_slice()[..index].contains(id),
                        )
                        || r.depot_variants
                            .as_slice()
                            .iter()
                            .enumerate()
                            .any(|(index, v)| {
                                !["Wind", "Rock", "Electric", "Grass", "Water", "Fire", "Ice"]
                                    .contains(&v.element.as_str())
                                    || r.depot_variants.as_slice()[..index]
                                        .iter()
                                        .any(|previous| previous.element == v.element)
                                    || v.base.id != r.base.id
                                    || v.maximum.id != r.base.id
                                    || v.base.skill_depot == 0
                                    || v.base.skill_depot != v.maximum.skill_depot
                                    || !r
                                        .available_skill_depots
                                        .as_slice()
                                        .contains(&v.base.skill_depot)
                                    || v.base.model_hashes.contains(&0)
                                    || (v.energy_properties[0] == 0)
                                        != (v.energy_properties[1] == 0)
                                    || v.energy_properties[0] != 0
                                        && v.energy_properties[0] == v.energy_properties[1]
                                    || v.skill_max
                                        .as_slice()
                                        .iter()
                                        .any(|(id, l)| *id == 0 || *l == 0 || *l > 15)
                                    || [&v.base, &v.maximum].iter().any(|a| {
                                        ![
                                            a.hp,
                                            a.attack,
                                            a.defense,
                                            a.critical,
                                            a.critical_hurt,
                                            a.energy_max,
                                        ]
                                        .iter()
                                        .all(|value| value.is_finite() && *value >= 0.)
                                            || a.hp == 0.
                                    })
                            })
                        || [&r.base, &r.maximum].iter().any(|a| {
                            ![
                                a.hp,
                                a.attack,
                                a.defense,
                                a.critical,
                                a.critical_hurt,
                                a.energy_max,
                            ]
                            .iter()
                            .all(|v| v.is_finite() && *v >= 0.)
                                || a.hp == 0.
                        })
                })
            {
                return Err(ResourceError::Validation);
            }
            Ok(())
        }
        pub fn get(&self, id: u32) -> Option<&AvatarRow> {
            self.rows
                .as_slice()
                .binary_search_by_key(&id, |r| r.base.id)
                .ok()
                .map(|i| &self.rows.as_slice()[i])
        }
        pub fn entity_id(&self, id: u32, initial: u32) -> Option<u32> {
            let index = self
                .rows
                .as_slice()
                .binary_search_by_key(&id, |r| r.base.id)
                .ok()?;
            Some(if id == initial { 1 } else { index as u32 + 2 })
        }
        pub fn encode(&self) -> Result<Vec<u8>, ResourceError> {
            self.validate()?;
            let body = postcard::to_allocvec(self)?;
            let mut b = b"ASTRV004".to_vec();
            b.extend_from_slice(&xxhash_rust::xxh3::xxh3_64(&body).to_le_bytes());
            b.extend_from_slice(&body);
            if b.len() > 256 * 1024 {
                return Err(ResourceError::Limit);
            }
            Ok(b)
        }
    }

    pub use crate::canonical::party::avatar_id_from_guid;
}
