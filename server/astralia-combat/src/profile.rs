use serde::Deserialize;
use std::path::PathBuf;
use std::sync::OnceLock;

#[derive(Deserialize, PartialEq)]
pub struct Values {
    pub max_refinement: u8,
    pub artifact_slots: u8,
    pub polar_star_rates: Vec<String>,
    pub buff_contracts:
        std::collections::BTreeMap<String, crate::versions::equipment_parameters::BuffContract>,
    pub reactions: crate::elemental::Reactions,
    pub max_geo_constructs: usize,
    pub max_constellation: u8,
    pub barbara_burst_level: LevelBonus,
    pub barbara_skill_level: LevelBonus,
    pub jean_burst_level: LevelBonus,
    pub xianyun_burst_level: LevelBonus,
    pub barbara_cooldown_rank: u8,
    pub alyosha_unlock_rank: u8,
    pub escoffier_unlock_rank: u8,
    pub keys: Keys,
    pub gauge_unit: f64,
    pub shield_kinds: Vec<String>,
    pub corrosion_ticks: u32,
    pub corrosion_ratio: f64,
    pub corrosion_off_field_threshold: f64,
    pub corrosion_interval_micros: u64,
    pub defense_reduction_cap: f64,
    pub resistance_threshold: f64,
    pub negative_resistance_divisor: f64,
    pub high_resistance_factor: f64,
    pub off_field_energy: std::collections::BTreeMap<u8, f64>,
    pub particle_energy: f64,
    pub orb_energy: f64,
    pub energy_same: f64,
    pub energy_clear: f64,
    pub energy_different: f64,
    pub icd_interval_micros: u64,
    pub icd_hits: u32,
    pub barbara_stamina_index: usize,
    pub barbara_encore_index: usize,
    pub party_capacity: usize,
    pub elements: Vec<crate::core::Element>,
    pub traveling_doctor_heal_ratio: f64,
    pub traveling_doctor_duration: f64,
    pub alyosha_ability_burst_material: String,
    pub alyosha_ability_permanent_1: String,
    pub alyosha_ability_talent_heal: String,
    pub alyosha_avatar_id: u32,
    pub alyosha_burst_gadget_id: u32,
    pub alyosha_group_ascension_1: u32,
    pub max_talent_level: u16,
    pub alyosha_special_c4_heal: String,
    pub alyosha_special_ps1_heal: String,
    pub alyosha_talent_c4: u32,
    pub alyosha_tugarin_gadget_lifetime_cap_secs: f64,
    pub amos_bow_affix_id: u32,
    pub amos_bow_passive_talent_key: String,
    pub amos_bow_passive_talent_source: String,
    pub amos_bow_weapon_id: u32,
    pub anastasya_ability_elemental_art_hold: String,
    pub anastasya_attenuation_crown: String,
    pub anastasya_attenuation_descender_normal_attack: String,
    pub anastasya_avatar_id: u32,
    pub anastasya_durability_gauged: f64,
    pub anastasya_group_elemental: u32,
    pub anastasya_skill_elemental: u32,
    pub anastasya_special_art_hold_dura: String,
    pub arlecchino_absorb_window_cap: f64,
    pub arlecchino_absorb_window_secs: f64,
    pub arlecchino_avatar_id: u32,
    pub arlecchino_directive_bol_per_absorb: f64,
    pub arlecchino_due_bol_per_absorb: f64,
    pub arlecchino_skill_elemental: u32,
    pub astral_vultures_crimson_plumage_affix_id: u32,
    pub astral_vultures_crimson_plumage_atk_ratio_special: String,
    pub astral_vultures_crimson_plumage_burst_dmg_one_special: String,
    pub astral_vultures_crimson_plumage_burst_dmg_two_special: String,
    pub astral_vultures_crimson_plumage_ca_dmg_one_special: String,
    pub astral_vultures_crimson_plumage_ca_dmg_two_special: String,
    pub astral_vultures_crimson_plumage_duration_special: String,
    pub astral_vultures_crimson_plumage_passive_talent_key: String,
    pub astral_vultures_crimson_plumage_weapon_id: u32,
    pub aubade_of_morningstar_and_moon_set_id: u32,
    pub barbara_avatar_id: u32,
    pub barbara_burst_cooldown_secs: f64,
    pub barbara_c6_revive_hp_fraction: f64,
    pub barbara_charged_heal_multiplier: f64,
    pub barbara_constellation1_energy_per_tick: f64,
    pub barbara_constellation1_interval_secs: f64,
    pub barbara_constellation2_hydro_bonus: f64,
    pub barbara_constellation6_cooldown_secs: f64,
    pub barbara_constellation_ids: Vec<u32>,
    pub barbara_continuous_regen_interval_secs: f64,
    pub barbara_elemental_cooldown_c2_secs: f64,
    pub barbara_elemental_cooldown_secs: f64,
    pub barbara_encore_extension_per_particle_secs: f64,
    pub barbara_encore_max_extension_secs: f64,
    pub barbara_group_ascension_1: u32,
    pub barbara_group_ascension_2: u32,
    pub barbara_group_ascension_3: u32,
    pub barbara_group_burst: u32,
    pub barbara_group_elemental: u32,
    pub barbara_group_normal_attack: u32,
    pub barbara_skill_burst: u32,
    pub barbara_skill_elemental: u32,
    pub barbara_skill_normal_attack: u32,
    pub bloodsoaked_ruins_affix_id: u32,
    pub bloodsoaked_ruins_passive_talent_key: String,
    pub bloodsoaked_ruins_weapon_id: u32,
    pub bloodstained_chivalry_set_id: u32,
    pub breezeborne_refrain_affix_id: u32,
    pub breezeborne_refrain_passive_talent_key: String,
    pub breezeborne_refrain_weapon_id: u32,
    pub brisingamen_affix_id: u32,
    pub brisingamen_passive_talent_key: String,
    pub brisingamen_weapon_id: u32,
    pub chain_breaker_affix_id: u32,
    pub chain_breaker_atk_ratio_special: String,
    pub chain_breaker_elem_mastery_special: String,
    pub chain_breaker_em_member_threshold: u8,
    pub chain_breaker_natlan_avatar_ids: Vec<u32>,
    pub chain_breaker_passive_talent_key: String,
    pub chain_breaker_weapon_id: u32,
    pub chernaya_affix_id: u32,
    pub chernaya_passive_talent_key: String,
    pub chernaya_weapon_id: u32,
    pub columbina_avatar_id: u32,
    pub danica_avatar_id: u32,
    pub danica_c1_energy_recover: f64,
    pub danica_c1_energy_recover_cd_secs: f64,
    pub danica_c4_energy_recover: f64,
    pub danica_c4_energy_recover_cd_secs: f64,
    pub danica_talent_c1: u32,
    pub danica_talent_c4: u32,
    pub defenders_will_affix_id: u32,
    pub defenders_will_four_piece_poll_interval_secs: f64,
    pub defenders_will_passive_open_config: String,
    pub defenders_will_passive_talent_source: String,
    pub defenders_will_set_id: u32,
    pub dehya_avatar_id: u32,
    pub disenchantment_in_deep_shadow_set_id: u32,
    pub elegy_for_the_end_affix_id: u32,
    pub elegy_for_the_end_passive_talent_key: String,
    pub elegy_for_the_end_weapon_id: u32,
    pub emblem_of_severed_fate_set_id: u32,
    pub escoffier_avatar_id: u32,
    pub escoffier_c4_rehab_diet_extension_secs: f64,
    pub escoffier_group_ascension_1: u32,
    pub escoffier_rehab_diet_duration_secs: f64,
    pub escoffier_skill_burst: u32,
    pub exile_affix_id: u32,
    pub exile_four_piece_duration_secs: f64,
    pub exile_four_piece_energy_per_tick: f64,
    pub exile_passive_4pc_open_config: String,
    pub exile_set_id: u32,
    pub exile_tick_interval_secs: f64,
    pub favonius_sword_particles_per_proc: u8,
    pub flins_avatar_id: u32,
    pub flins_skill_burst: u32,
    pub fractured_halo_affix_id: u32,
    pub fractured_halo_passive_talent_key: String,
    pub fractured_halo_weapon_id: u32,
    pub furina_avatar_id: u32,
    pub furina_endless_waltz_duration_secs: f64,
    pub furina_endless_waltz_heal_ratio: f64,
    pub furina_endless_waltz_interval_secs: f64,
    pub furina_group_ascension_1: u32,
    pub heart_of_furnace_set_id: u32,
    pub hunters_path_affix_id: u32,
    pub hunters_path_passive_talent_key: String,
    pub hunters_path_weapon_id: u32,
    pub hymn_of_the_maelstrom_affix_id: u32,
    pub hymn_of_the_maelstrom_passive_talent_key: String,
    pub hymn_of_the_maelstrom_weapon_id: u32,
    pub jade_vista_affix_id: u32,
    pub jade_vista_attack_ratio_special: String,
    pub jade_vista_mastery_up_special: String,
    pub jade_vista_max_stacks: u8,
    pub jade_vista_passive_talent_key: String,
    pub jade_vista_weapon_id: u32,
    pub jean_avatar_id: u32,
    pub jean_burst_duration_secs: f64,
    pub jean_field_radius_m: f64,
    pub jean_field_tick_interval_secs: f64,
    pub jean_group_burst: u32,
    pub jean_skill_burst: u32,
    pub maiden_beloved_affix_id: u32,
    pub maiden_beloved_passive_4pc_open_config: String,
    pub maiden_beloved_set_id: u32,
    pub maiden_beloved_team_distance: f64,
    pub mavuika_avatar_id: u32,
    pub mavuika_energy_global: String,
    pub mavuika_energy_source: String,
    pub mavuika_energy_rank: u8,
    pub mavuika_nyx_conversion: f64,
    pub mavuika_hit_route: EnergyRoute,
    pub mavuika_c1_fs_convert_multiplier: f64,
    pub mavuika_fighting_spirit_hit_window_micros: u64,
    pub mavuika_fighting_spirit_per_hit: f64,
    pub mavuika_skill_burst: u32,
    pub night_of_the_sky_set_id: u32,
    pub odette_ability_elemental_art: String,
    pub odette_avatar_id: u32,
    pub odette_coda_window_secs: f64,
    pub odette_skill_burst: u32,
    pub odette_skill_elemental: u32,
    pub odette_sub_skill_coda: u32,
    pub polar_star_affix_id: u32,
    pub polar_star_duration_special: String,
    pub polar_star_passive_talent_key: String,
    pub polar_star_skill_burst_dmg_special: String,
    pub polar_star_weapon_id: u32,
    pub qiqi_avatar_id: u32,
    pub qiqi_c6_revive_hp_ratio: f64,
    pub qiqi_revive_cooldown_secs: f64,
    pub qiqi_skill_burst: u32,
    pub relics_of_history_set_id: u32,
    pub scholar_set_id: u32,
    pub silken_moon_serenade_set_id: u32,
    pub skirk_avatar_id: u32,
    pub skirk_energy_global: String,
    pub skirk_energy_rank: u8,
    pub skirk_rift_route: EnergyRoute,
    pub skirk_skill_route: EnergyRoute,
    pub skirk_rift_passive: u32,
    pub skirk_c2_extra_serpent_subtlety: f64,
    pub skirk_rift_subtlety_gain: f64,
    pub skirk_serpent_subtlety_skill_gain: f64,
    pub skirk_skill_burst: u32,
    pub skirk_skill_elemental: u32,
    pub skyward_harp_affix_id: u32,
    pub skyward_harp_affix_permanent_prop: String,
    pub skyward_harp_passive_talent_key: String,
    pub skyward_harp_weapon_id: u32,
    pub starcallers_watch_affix_id: u32,
    pub starcallers_watch_passive_talent_key: String,
    pub starcallers_watch_weapon_id: u32,
    pub tenacity_set_id: u32,
    pub the_first_great_magic_affix_id: u32,
    pub the_first_great_magic_passive_talent_key: String,
    pub the_first_great_magic_tier_cap: u8,
    pub the_first_great_magic_weapon_id: u32,
    pub thrilling_tales_affix_id: u32,
    pub thrilling_tales_passive_talent_key: String,
    pub thrilling_tales_weapon_id: u32,
    pub thundering_fury_set_id: u32,
    pub tiny_miracle_affix_id: u32,
    pub tiny_miracle_passive_open_config_2pc: String,
    pub tiny_miracle_set_id: u32,
    pub traveling_doctor_affix_id: u32,
    pub traveling_doctor_passive_4pc_open_config: String,
    pub traveling_doctor_set_id: u32,
    pub viridescent_venerer_set_id: u32,
    pub xianyun_ability_element_burst_drone: String,
    pub xianyun_ability_element_burst_heal_handler: String,
    pub xianyun_avatar_id: u32,
    pub xianyun_group_burst: u32,
    pub xianyun_skill_burst: u32,
    pub xianyun_special_drone_heal_attack_ratio: String,
    pub xianyun_special_drone_heal_base: String,
    pub xianyun_special_drone_heal_interval: String,
    pub xianyun_special_drone_timer: String,
}
#[derive(Deserialize, PartialEq)]
pub struct Rules {
    pub source_version: String,
    pub values: Values,
    #[serde(skip)]
    special: Vec<SpecialEnergy>,
}
static ACTIVE: OnceLock<Rules> = OnceLock::new();

impl Rules {
    pub fn decode(version: &str, rules: &[u8], energy: &[u8]) -> Option<Self> {
        let mut result: Self = serde_json::from_slice(rules).ok()?;
        result.special = serde_json::from_slice(energy).ok()?;
        (!version.is_empty()
            && result.source_version == version
            && result.valid_energy()
            && result.values.valid())
        .then_some(result)
    }
    pub fn install(self) -> bool {
        match ACTIVE.set(self) {
            Ok(()) => true,
            Err(data) => ACTIVE.get() == Some(&data),
        }
    }
}
pub fn install(version: &str, rules: &[u8], energy: &[u8]) -> bool {
    Rules::decode(version, rules, energy).is_some_and(Rules::install)
}
pub fn active() -> Option<&'static Rules> {
    if let Some(data) = ACTIVE.get() {
        return Some(data);
    }
    #[cfg(feature = "auto-profile")]
    {
        let dir = discover_generated_profile_dir()?;
        let manifest: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("manifest.json")).ok()?).ok()?;
        let version = manifest["client_build"].as_str()?;
        let res = dir.join("resources");
        let data = Rules::decode(
            version,
            &std::fs::read(res.join("combat/rules.json")).ok()?,
            &std::fs::read(res.join("special-energy.json")).ok()?,
        )?;
        Some(ACTIVE.get_or_init(|| data))
    }
    #[cfg(not(feature = "auto-profile"))]
    None
}
pub fn rules() -> &'static Rules {
    match active() {
        Some(data) => data,
        None => panic!(),
    }
}
pub fn discover_generated_profiles(root: &std::path::Path) -> Vec<(std::path::PathBuf, String)> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        let manifest_path = dir.join("manifest.json");
        let Ok(bytes) = std::fs::read(&manifest_path) else {
            continue;
        };
        let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            continue;
        };
        if value
            .get("deployable")
            .is_some_and(|flag| flag.as_bool() != Some(true))
        {
            continue;
        }
        if let Some(build) = value.get("client_build").and_then(|v| v.as_str()) {
            found.push((dir, build.to_owned()));
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}
pub fn discover_generated_profile_dir() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("ASTRALIA_PROFILE_DIR") {
        let path = PathBuf::from(path);
        return path.join("resources").is_dir().then_some(path);
    }
    let generated = std::env::current_dir()
        .ok()?
        .ancestors()
        .map(|p| p.join("profiles/generated"))
        .find(|p| p.is_dir())?;
    discover_generated_profiles(&generated)
        .into_iter()
        .rev()
        .map(|(path, _)| path)
        .find(|path| path.join("resources").is_dir())
}

#[derive(Deserialize, PartialEq)]
pub struct EnergyRoute {
    pub ability: String,
    amounts: Vec<serde_json::Value>,
}

impl EnergyRoute {
    pub fn matches(&self, name: &str, amount: &serde_json::Value) -> bool {
        self.ability == name && self.amounts.contains(amount)
    }
    fn valid(&self) -> bool {
        !self.ability.is_empty()
            && !self.amounts.is_empty()
            && self.amounts.iter().all(|v| !v.is_null())
    }
}

#[derive(Deserialize, PartialEq)]
pub struct SpecialEnergy {
    pub avatar: u32,
    pub skill: u32,
    pub maximum: f32,
    pub minimum: f32,
}

impl Rules {
    pub fn energy(&self, avatar: u32) -> Option<&SpecialEnergy> {
        self.special.iter().find(|def| def.avatar == avatar)
    }
    pub fn energy_global(&self, avatar: u32) -> Option<&str> {
        let v = &self.values;
        if avatar == v.mavuika_avatar_id {
            Some(&v.mavuika_energy_global)
        } else if avatar == v.skirk_avatar_id {
            Some(&v.skirk_energy_global)
        } else {
            None
        }
    }
    fn valid_energy(&self) -> bool {
        let v = &self.values;
        let mut seen = std::collections::BTreeSet::new();
        self.special.iter().all(|def| {
            def.avatar != 0
                && def.skill != 0
                && seen.insert(def.avatar)
                && def.maximum.is_finite()
                && def.minimum > 0.0
                && def.maximum >= def.minimum
        }) && v.mavuika_avatar_id != v.skirk_avatar_id
            && self
                .energy(v.mavuika_avatar_id)
                .is_some_and(|e| e.skill == v.mavuika_skill_burst)
            && self
                .energy(v.skirk_avatar_id)
                .is_some_and(|e| e.skill == v.skirk_skill_burst)
            && !v.mavuika_energy_source.is_empty()
            && !v.mavuika_energy_global.is_empty()
            && !v.skirk_energy_global.is_empty()
            && v.mavuika_fighting_spirit_hit_window_micros > 0
            && v.skirk_rift_passive != 0
            && (1..=v.max_constellation).contains(&v.mavuika_energy_rank)
            && (1..=v.max_constellation).contains(&v.skirk_energy_rank)
            && v.mavuika_hit_route.valid()
            && v.skirk_skill_route.valid()
            && v.skirk_rift_route.valid()
            && [
                v.mavuika_nyx_conversion,
                v.mavuika_fighting_spirit_per_hit,
                v.mavuika_c1_fs_convert_multiplier,
                v.skirk_serpent_subtlety_skill_gain,
                v.skirk_c2_extra_serpent_subtlety,
                v.skirk_rift_subtlety_gain,
            ]
            .into_iter()
            .all(|x| x.is_finite() && x > 0.0)
    }
}

pub fn special_energy(avatar: u32) -> Option<&'static SpecialEnergy> {
    active()?.energy(avatar)
}

#[derive(Deserialize, PartialEq)]
pub struct Keys {
    pub actor_healed_add_delta: String,
    pub all_player_avatars: String,
    pub attack_up: String,
    pub attack_up_duration: String,
    pub attack_up_ratio: String,
    pub avatar_barbara_idol_heal: String,
    pub avatar_barbara_wet_shiled_heal: String,
    pub avatar_escoffier_elemental_burst: String,
    pub avatar_qin_dandelion_wind_heal: String,
    pub base_buff: String,
    pub bow_buff: String,
    pub buff_cd: String,
    pub buff_duration: String,
    pub buff_icd: String,
    pub cd_timer: String,
    pub cdtime: String,
    pub common_buff: String,
    pub crit_hurt: String,
    pub critical_hurt_ratio: String,
    pub damage: String,
    pub damage_up: String,
    pub damage_up_ratio: String,
    pub diff_buff1: String,
    pub diff_buff2: String,
    pub diff_buff3: String,
    pub dura: String,
    pub duration_lower: String,
    pub duration_separated: String,
    pub energy: String,
    pub energy_value: String,
    pub escoffier_heal_hp_hot_ratio: String,
    pub extra_hp_ratio: String,
    pub fight_prop_charge_efficiency: String,
    pub fight_prop_critical_hurt: String,
    pub fight_prop_element_mastery: String,
    pub fight_prop_heal_add: String,
    pub fight_prop_hp_percent: String,
    pub fight_prop_none: String,
    pub heal: String,
    pub heal_const: String,
    pub heal_hp: String,
    pub heal_hp_const: String,
    pub heal_hp_const_on_hitting_others: String,
    pub heal_hp_on_hitting_others: String,
    pub heal_hpon_added: String,
    pub heal_hpon_added_const: String,
    pub heal_up: String,
    pub incoming_healing_bonus: String,
    pub max_count: String,
    pub max_stack: String,
    pub moon_shock_damage_up_r: String,
    pub moon_shock_up_duration: String,
    pub range_attack_chance: String,
    pub rate: String,
    pub ratio: String,
    pub resist_up: String,
    pub rise_attack_base: String,
    pub rise_attack_per_stage: String,
    pub same_buff1: String,
    pub same_buff2: String,
    pub same_buff3: String,
    pub shock_ratio: String,
    pub stack_icd: String,
    pub star_ratio: String,
    pub suffix_generate_ball_when_critic: String,
    pub time: String,
    pub timer1: String,
    pub timer2: String,
    pub trigger_cd: String,
    pub weapon_bludnye_attack_ratio_max_value: String,
    pub weapon_bludnye_attack_ratio_perkilo: String,
    pub weapon_bludnye_duration: String,
    pub weapon_bludnye_max_hpratio: String,
    pub weapon_bludnye_max_stack_count: String,
    pub weapon_bludnye_min_hp: String,
    pub weapon_bludnye_strong_duration: String,
    pub weapon_bludnye_strong_ratio: String,
    pub weapon_chernaya_base_mastery: String,
    pub weapon_chernaya_lice_mastery: String,
    pub weapon_chernaya_mastery_up_duration: String,
    pub weapon_chernaya_star_crit_hurt: String,
    pub weapon_prefix: String,
}
pub fn keys() -> &'static Keys {
    &rules().values.keys
}
#[derive(Deserialize, PartialEq)]
pub struct LevelBonus {
    rank: u8,
    extra: u32,
}
impl LevelBonus {
    pub fn apply(&self, base: u8, rank: u8) -> Result<u8, crate::core::CombatError> {
        if rank > rules().values.max_constellation {
            return Err(crate::core::CombatError::Invalid);
        }
        crate::versions::constellation::apply_extra_level(
            base,
            if rank >= self.rank { self.extra } else { 0 },
        )
    }
}
impl Values {
    fn valid(&self) -> bool {
        let ranks = 1..=self.max_constellation;
        self.reactions.valid()
            && self.max_refinement > 0
            && self.artifact_slots > 0
            && !self.polar_star_rates.is_empty()
            && self.barbara_constellation_ids.len() == usize::from(self.max_constellation)
            && !self.barbara_constellation_ids.contains(&0)
            && self.max_talent_level > 0
            && self.max_talent_level <= u16::from(u8::MAX)
            && [
                &self.jean_burst_level,
                &self.barbara_burst_level,
                &self.barbara_skill_level,
                &self.xianyun_burst_level,
            ]
            .iter()
            .all(|b| {
                ranks.contains(&b.rank)
                    && b.extra > 0
                    && b.extra <= u32::from(self.max_talent_level)
            })
            && [
                self.alyosha_unlock_rank,
                self.escoffier_unlock_rank,
                self.barbara_cooldown_rank,
            ]
            .iter()
            .all(|rank| ranks.contains(rank))
            && self.party_capacity > 0
            && self.party_capacity <= usize::from(u8::MAX)
            && self.off_field_energy.iter().all(|(&size, &scale)| {
                size > 1 && usize::from(size) <= self.party_capacity && scale > 0. && scale <= 1.
            })
            && !self.elements.is_empty()
            && !self.shield_kinds.is_empty()
            && self.gauge_unit > 0.
            && self.max_geo_constructs > 0
            && self.icd_hits > 0
            && self.icd_interval_micros > 0
            && self.corrosion_ticks > 0
            && self.corrosion_interval_micros > 0
            && self.corrosion_ratio >= 0.
            && (0.0..=1.0).contains(&self.corrosion_off_field_threshold)
            && (0.0..=1.0).contains(&self.defense_reduction_cap)
            && (0.0..1.0).contains(&self.resistance_threshold)
            && [
                self.negative_resistance_divisor,
                self.high_resistance_factor,
                self.particle_energy,
                self.orb_energy,
                self.energy_same,
                self.energy_clear,
                self.energy_different,
            ]
            .iter()
            .all(|v| *v > 0.)
    }
}
