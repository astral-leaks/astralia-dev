pub mod alyosha {
    use crate::{
        core::*,
        versions::{constellation::ConstellationTable, talent_values::TalentValues},
    };
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.alyosha_avatar_id
    }
    pub fn group_ascension_1() -> u32 {
        crate::profile::rules().values.alyosha_group_ascension_1
    }
    pub fn talent_c4() -> u32 {
        crate::profile::rules().values.alyosha_talent_c4
    }
    pub fn max_talent_level() -> u16 {
        crate::profile::rules().values.max_talent_level
    }
    pub fn burst_gadget_id() -> u32 {
        crate::profile::rules().values.alyosha_burst_gadget_id
    }
    pub fn tugarin_gadget_lifetime_cap_secs() -> f64 {
        crate::profile::rules()
            .values
            .alyosha_tugarin_gadget_lifetime_cap_secs
    }
    pub fn ability_burst_material() -> &'static str {
        &crate::profile::rules()
            .values
            .alyosha_ability_burst_material
    }
    pub fn ability_permanent_1() -> &'static str {
        &crate::profile::rules().values.alyosha_ability_permanent_1
    }
    pub fn ability_talent_heal() -> &'static str {
        &crate::profile::rules().values.alyosha_ability_talent_heal
    }
    pub fn special_ps1_heal() -> &'static str {
        &crate::profile::rules().values.alyosha_special_ps1_heal
    }
    pub fn special_c4_heal() -> &'static str {
        &crate::profile::rules().values.alyosha_special_c4_heal
    }
    pub fn provenance() -> Provenance {
        Provenance {
            source: module_path!().into(),
            knowledge: Knowledge::Inferred,
            parity: ParityLevel::ImplementedUnverified,
        }
    }
    pub fn constellation_held(constellation: u8, n: u8) -> Result<bool, CombatError> {
        if n == 0 || n > crate::profile::rules().values.max_constellation {
            return Err(CombatError::Invalid);
        }
        validate_constellation(constellation)?;
        Ok(constellation >= n)
    }
    fn validate_constellation(constellation: u8) -> Result<(), CombatError> {
        if constellation > crate::profile::rules().values.max_constellation {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    fn validate_level(level: u16) -> Result<(), CombatError> {
        if !(1..=max_talent_level()).contains(&level) {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn talent_value(
        values: &TalentValues,
        ability: &str,
        special: &str,
        group: u32,
        level: u16,
    ) -> Result<CombatFloat, CombatError> {
        validate_level(level)?;
        values.value_for(ability, special, group, level)
    }
    pub fn ps1_heal_ratio(values: &TalentValues) -> Result<CombatFloat, CombatError> {
        talent_value(
            values,
            ability_permanent_1(),
            special_ps1_heal(),
            group_ascension_1(),
            1,
        )
    }
    pub fn c4_heal_ratio(table: &ConstellationTable) -> Result<f64, CombatError> {
        constellation_value(table, talent_c4(), special_c4_heal())
    }
    fn constellation_value(
        table: &ConstellationTable,
        talent_id: u32,
        special: &str,
    ) -> Result<f64, CombatError> {
        let talent = table.lookup(talent_id)?;
        talent
            .actions
            .iter()
            .find(|action| action.special.as_deref() == Some(special))
            .and_then(|action| action.value)
            .ok_or_else(|| CombatError::Unsupported)
    }
    pub fn c4_heal_ready(constellation: u8) -> Result<bool, CombatError> {
        constellation_held(
            constellation,
            crate::profile::rules().values.alyosha_unlock_rank,
        )
    }
}

pub mod anastasya {
    use crate::{
        core::{CombatError, CombatFloat},
        damage::rounding::Rounding,
        elemental::icd::{IcdDefinition, IcdScope},
        versions::{
            attack_attenuation::{AttackAttenuation, AttenuationChannel},
            talent_values::TalentValues,
        },
    };
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.anastasya_avatar_id
    }
    pub fn skill_elemental() -> u32 {
        crate::profile::rules().values.anastasya_skill_elemental
    }
    pub fn group_elemental() -> u32 {
        crate::profile::rules().values.anastasya_group_elemental
    }
    pub fn ability_elemental_art_hold() -> &'static str {
        &crate::profile::rules()
            .values
            .anastasya_ability_elemental_art_hold
    }
    pub fn special_art_hold_dura() -> &'static str {
        &crate::profile::rules()
            .values
            .anastasya_special_art_hold_dura
    }
    pub fn durability_gauged() -> f64 {
        crate::profile::rules().values.anastasya_durability_gauged
    }
    pub fn attenuation_descender_normal_attack() -> &'static str {
        &crate::profile::rules()
            .values
            .anastasya_attenuation_descender_normal_attack
    }
    pub fn attenuation_crown() -> &'static str {
        &crate::profile::rules().values.anastasya_attenuation_crown
    }
    pub fn talent_value(
        values: &TalentValues,
        ability: &str,
        special: &str,
        group: u32,
        level: u16,
    ) -> Result<CombatFloat, CombatError> {
        values.value_for(ability, special, group, level)
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
    pub enum AnastasyaHit {
        Normal1,
        Normal2,
        Normal3,
        Normal4,
        Normal5,
        ChargedWithoutIce,
        ChargedWithIce,
        ChargedMetatron,
        PlungeLoop,
        PlungeLoopIce,
        PlungeLow,
        PlungeLowIce,
        PlungeHigh,
        PlungeHighIce,
        SkillTap,
        CrownIce,
        CrownSecondStarSwirl,
        CrownSecondStarSuperconductor,
        CrownThirdStarSwirl,
        CrownThirdStarSuperconductor,
        SkillHold,
        Descender1Ice,
        Descender1StarSwirl,
        Descender1StarSuperconductor,
        Descender2Ice,
        Descender2StarSwirl,
        Descender2StarSuperconductor,
        Descender3Ice,
        Descender3StarSwirl,
        Descender3StarSuperconductor,
        Descender4Ice,
        Descender4StarSwirl,
        Descender4StarSuperconductor,
        Descender5Ice,
        Descender5StarSwirl,
        Descender5StarSuperconductor,
        BurstMercy,
        BurstDescenderStarSwirl,
        BurstDescenderStarSuperconductor,
        BreakingMercyStarSwirl,
        BreakingMercyStarSuperconductor,
        BreakingDescender1Ice,
        BreakingDescender1StarSwirl,
        BreakingDescender1StarSuperconductor,
        BreakingDescender2StarSwirl,
        BreakingDescender2StarSuperconductor,
        BreakingDescender3StarSwirl,
        BreakingDescender3StarSuperconductor,
        BreakingDescender3C6StarSwirl,
        BreakingDescender3C6StarSuperconductor,
        C6MercyStarSwirl,
        C6MercyStarSuperconductor,
    }
    impl AnastasyaHit {
        pub fn durability(self) -> Option<f64> {
            match self {
                Self::PlungeLoop
                | Self::PlungeLoopIce
                | Self::CrownSecondStarSwirl
                | Self::CrownSecondStarSuperconductor
                | Self::CrownThirdStarSwirl
                | Self::CrownThirdStarSuperconductor
                | Self::Descender1StarSwirl
                | Self::Descender1StarSuperconductor
                | Self::Descender2StarSwirl
                | Self::Descender2StarSuperconductor
                | Self::Descender3StarSwirl
                | Self::Descender3StarSuperconductor
                | Self::Descender4StarSwirl
                | Self::Descender4StarSuperconductor
                | Self::Descender5StarSwirl
                | Self::Descender5StarSuperconductor
                | Self::BurstDescenderStarSwirl
                | Self::BurstDescenderStarSuperconductor
                | Self::BreakingMercyStarSwirl
                | Self::BreakingMercyStarSuperconductor
                | Self::BreakingDescender1StarSwirl
                | Self::BreakingDescender1StarSuperconductor
                | Self::BreakingDescender2StarSwirl
                | Self::BreakingDescender2StarSuperconductor
                | Self::BreakingDescender3StarSwirl
                | Self::BreakingDescender3StarSuperconductor
                | Self::BreakingDescender3C6StarSwirl
                | Self::BreakingDescender3C6StarSuperconductor
                | Self::C6MercyStarSwirl
                | Self::C6MercyStarSuperconductor => None,
                _ => Some(durability_gauged()),
            }
        }
    }
    pub fn crown_icd(
        attenuation: &AttackAttenuation,
        group: u32,
        scope: IcdScope,
        time_rounding: Rounding,
    ) -> Result<IcdDefinition, CombatError> {
        if group == 0 {
            return Err(CombatError::Invalid);
        }
        attenuation.policy(
            attenuation_crown(),
            AttenuationChannel::Application,
            group,
            scope,
            time_rounding,
        )
    }
    pub fn descender_attack_icd(
        attenuation: &AttackAttenuation,
        group: u32,
        scope: IcdScope,
        time_rounding: Rounding,
    ) -> Result<IcdDefinition, CombatError> {
        if group == 0 {
            return Err(CombatError::Invalid);
        }
        attenuation.policy(
            attenuation_descender_normal_attack(),
            AttenuationChannel::Application,
            group,
            scope,
            time_rounding,
        )
    }
}

pub mod arlecchino {
    use crate::{
        core::{CombatError, CombatFloat},
        time::CombatTime,
    };
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.arlecchino_avatar_id
    }
    pub fn skill_elemental() -> u32 {
        crate::profile::rules().values.arlecchino_skill_elemental
    }
    pub fn directive_bol_per_absorb() -> f64 {
        crate::profile::rules()
            .values
            .arlecchino_directive_bol_per_absorb
    }
    pub fn due_bol_per_absorb() -> f64 {
        crate::profile::rules().values.arlecchino_due_bol_per_absorb
    }
    pub fn absorb_window_secs() -> f64 {
        crate::profile::rules().values.arlecchino_absorb_window_secs
    }
    pub fn absorb_window_cap() -> f64 {
        crate::profile::rules().values.arlecchino_absorb_window_cap
    }
    #[derive(Debug, Clone, PartialEq)]
    pub struct DirectiveAbsorptionBudget {
        pub opened_at: CombatTime,
        pub used_ratio: f64,
    }
    impl DirectiveAbsorptionBudget {
        pub fn open(at: CombatTime) -> Self {
            Self {
                opened_at: at,
                used_ratio: 0.0,
            }
        }
        pub fn remaining_ratio(&self) -> f64 {
            (absorb_window_cap() - self.used_ratio).max(0.0)
        }
        pub fn grant(&mut self, requested: f64) -> Result<f64, CombatError> {
            if !requested.is_finite() || requested < 0.0 {
                return Err(CombatError::Invalid);
            }
            let granted = requested.min(self.remaining_ratio());
            self.used_ratio += granted;
            Ok(granted)
        }
        pub fn grant_amount(
            &mut self,
            requested: f64,
            max_hp: CombatFloat,
        ) -> Result<CombatFloat, CombatError> {
            let granted = self.grant(requested)?;
            let amount = granted * max_hp.get();
            if !amount.is_finite() {
                return Err(CombatError::NonFinite);
            }
            CombatFloat::new(amount)
        }
    }
}

pub mod barbara {
    use crate::{
        core::{CombatError, CombatFloat, Provenance},
        formula::{Formula, Variable},
        versions::{talent_parameters::TalentParameters, talent_values::TalentValues},
    };
    use std::time::{Duration, Instant};
    #[derive(Debug)]
    pub struct MelodyLoop {
        pub healer: crate::core::EntityCombatState,
        pub regen: Formula,
        pub on_hit: Option<[Formula; 2]>,
        healed_hits: std::collections::VecDeque<u64>,
        expires: Instant,
        next_regen: Instant,
        encore: Option<EncoreExtension>,
        stamina_reduction: f64,
    }
    impl MelodyLoop {
        pub fn new(
            now: Instant,
            healer: crate::core::EntityCombatState,
            regen: Formula,
            duration: Duration,
            encore: Option<EncoreExtension>,
            stamina_reduction: f64,
        ) -> Self {
            Self {
                healer,
                regen,
                on_hit: None,
                healed_hits: Default::default(),
                expires: now + duration,
                next_regen: now + Duration::from_secs_f64(continuous_regen_interval_secs()),
                encore,
                stamina_reduction,
            }
        }
        pub fn expires(&self) -> Instant {
            self.expires
        }
        pub fn claim_hit(&mut self, at: Instant, identity: u64, hit: BarbaraHit) -> bool {
            if at >= self.expires
                || !on_hit_heal_applies(hit)
                || (identity != 0 && self.healed_hits.contains(&identity))
            {
                return false;
            }
            if identity != 0 {
                if self.healed_hits.len() == 128 {
                    self.healed_hits.pop_front();
                }
                self.healed_hits.push_back(identity);
            }
            true
        }
        pub fn stamina_reduction(&self) -> f64 {
            self.stamina_reduction
        }
        pub fn hydro_damage_bonus(&self, now: Instant) -> f64 {
            if self.healer.constellation >= crate::profile::rules().values.barbara_cooldown_rank
                && now < self.expires
            {
                constellation2_hydro_bonus()
            } else {
                0.0
            }
        }
        pub fn on_particle(&mut self, now: Instant) -> Result<(), CombatError> {
            if now < self.expires
                && let Some(encore) = &mut self.encore
            {
                self.expires += Duration::from_secs_f64(encore.on_particle()?);
            }
            Ok(())
        }
        pub fn take_regen_tick(&mut self, now: Instant) -> bool {
            if self.next_regen > now || self.next_regen > self.expires {
                return false;
            }
            self.next_regen += Duration::from_secs_f64(continuous_regen_interval_secs());
            true
        }
    }
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.barbara_avatar_id
    }
    pub fn skill_normal_attack() -> u32 {
        crate::profile::rules().values.barbara_skill_normal_attack
    }
    pub fn skill_elemental() -> u32 {
        crate::profile::rules().values.barbara_skill_elemental
    }
    pub fn skill_burst() -> u32 {
        crate::profile::rules().values.barbara_skill_burst
    }
    pub fn group_normal_attack() -> u32 {
        crate::profile::rules().values.barbara_group_normal_attack
    }
    pub fn group_elemental() -> u32 {
        crate::profile::rules().values.barbara_group_elemental
    }
    pub fn group_burst() -> u32 {
        crate::profile::rules().values.barbara_group_burst
    }
    pub fn group_ascension_1() -> u32 {
        crate::profile::rules().values.barbara_group_ascension_1
    }
    pub fn group_ascension_2() -> u32 {
        crate::profile::rules().values.barbara_group_ascension_2
    }
    pub fn group_ascension_3() -> u32 {
        crate::profile::rules().values.barbara_group_ascension_3
    }
    pub fn constellation_ids() -> &'static [u32] {
        &crate::profile::rules().values.barbara_constellation_ids
    }
    pub fn max_talent_level() -> u16 {
        crate::profile::rules().values.max_talent_level
    }
    pub fn base_elemental_cooldown_secs() -> f64 {
        crate::profile::rules()
            .values
            .barbara_elemental_cooldown_secs
    }
    pub fn burst_cooldown_secs() -> f64 {
        crate::profile::rules().values.barbara_burst_cooldown_secs
    }
    pub fn continuous_regen_interval_secs() -> f64 {
        crate::profile::rules()
            .values
            .barbara_continuous_regen_interval_secs
    }
    pub fn elemental_cooldown_c2_secs() -> f64 {
        crate::profile::rules()
            .values
            .barbara_elemental_cooldown_c2_secs
    }
    pub fn constellation2_hydro_bonus() -> f64 {
        crate::profile::rules()
            .values
            .barbara_constellation2_hydro_bonus
    }
    pub fn constellation1_energy_per_tick() -> f64 {
        crate::profile::rules()
            .values
            .barbara_constellation1_energy_per_tick
    }
    pub fn constellation1_interval_secs() -> f64 {
        crate::profile::rules()
            .values
            .barbara_constellation1_interval_secs
    }
    pub fn constellation6_cooldown_secs() -> f64 {
        crate::profile::rules()
            .values
            .barbara_constellation6_cooldown_secs
    }
    pub fn encore_extension_per_particle_secs() -> f64 {
        crate::profile::rules()
            .values
            .barbara_encore_extension_per_particle_secs
    }
    pub fn encore_max_extension_secs() -> f64 {
        crate::profile::rules()
            .values
            .barbara_encore_max_extension_secs
    }
    pub fn c6_revive_hp_fraction() -> f64 {
        crate::profile::rules().values.barbara_c6_revive_hp_fraction
    }
    pub fn charged_heal_multiplier() -> f64 {
        crate::profile::rules()
            .values
            .barbara_charged_heal_multiplier
    }
    #[derive(Debug, Clone, PartialEq)]
    pub struct EncoreExtension {
        cap: f64,
        extended: f64,
    }
    impl EncoreExtension {
        pub fn new(cap: f64) -> Result<Self, CombatError> {
            if !cap.is_finite() || cap < 0.0 {
                return Err(CombatError::Invalid);
            }
            Ok(Self { cap, extended: 0.0 })
        }
        pub fn on_particle(&mut self) -> Result<f64, CombatError> {
            let remaining = (self.cap - self.extended).max(0.0);
            let added = encore_extension_per_particle_secs().min(remaining);
            self.extended += added;
            if !self.extended.is_finite() {
                return Err(CombatError::NonFinite);
            }
            Ok(added)
        }
        pub fn extended(&self) -> f64 {
            self.extended
        }
        pub fn remaining(&self) -> f64 {
            (self.cap - self.extended).max(0.0)
        }
        pub fn reset(&mut self) {
            self.extended = 0.0;
        }
    }
    impl Default for EncoreExtension {
        fn default() -> Self {
            Self::new(encore_max_extension_secs()).unwrap_or(Self {
                cap: encore_max_extension_secs(),
                extended: 0.0,
            })
        }
    }
    pub fn barbara_provenance() -> Provenance {
        Provenance {
            source: module_path!().into(),
            knowledge: crate::core::Knowledge::Inferred,
            parity: crate::core::ParityLevel::ImplementedUnverified,
        }
    }
    pub fn skill_parameters(
        params: &TalentParameters,
        skill: u32,
        level: u16,
    ) -> Result<&[CombatFloat], CombatError> {
        let group = match skill {
            _ if skill == skill_normal_attack() => group_normal_attack(),
            _ if skill == skill_elemental() => group_elemental(),
            _ if skill == skill_burst() => group_burst(),
            _ => {
                return Err(CombatError::Unsupported);
            }
        };
        if level == 0 || level > max_talent_level() {
            return Err(CombatError::Invalid);
        }
        params.parameters_by_group(group, level)
    }
    pub fn ascension_value(
        params: &TalentParameters,
        group: u32,
        index: usize,
    ) -> Result<CombatFloat, CombatError> {
        if ![
            group_ascension_1(),
            group_ascension_2(),
            group_ascension_3(),
        ]
        .contains(&group)
        {
            return Err(CombatError::Invalid);
        }
        let row = params.parameters_by_group(group, 1)?;
        row.get(index)
            .copied()
            .ok_or_else(|| CombatError::Unsupported)
    }
    pub fn talent_value(
        values: &TalentValues,
        ability: &str,
        special: &str,
        group: u32,
        level: u16,
    ) -> Result<CombatFloat, CombatError> {
        values.value_for(ability, special, group, level)
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum BarbaraHit {
        Normal1,
        Normal2,
        Normal3,
        Normal4,
        Charged,
        PlungeLoop,
        PlungeLow,
        PlungeHigh,
        SkillDropletA,
        SkillDropletB,
    }
    pub fn continuous_regen_formula(ratio: CombatFloat, flat: CombatFloat) -> Formula {
        Formula::Add(vec![
            Formula::Multiply(vec![
                Formula::Variable(Variable::MaxHp),
                Formula::Constant(ratio),
            ]),
            Formula::Constant(flat),
        ])
    }
    pub fn on_hit_heal_formula(ratio: CombatFloat, flat: CombatFloat, charged: bool) -> Formula {
        let base = continuous_regen_formula(ratio, flat);
        if !charged {
            return base;
        }
        Formula::Multiply(vec![
            base,
            Formula::Constant(
                CombatFloat::new(charged_heal_multiplier()).unwrap_or(CombatFloat::ONE),
            ),
        ])
    }
    pub fn burst_heal_formula(ratio: CombatFloat, flat: CombatFloat) -> Formula {
        continuous_regen_formula(ratio, flat)
    }
    pub fn continuous_regen_values(
        values: &TalentValues,
        level: u16,
    ) -> Result<(CombatFloat, CombatFloat), CombatError> {
        Ok((
            talent_value(
                values,
                crate::profile::keys()
                    .avatar_barbara_wet_shiled_heal
                    .as_str(),
                crate::profile::keys().heal_hp.as_str(),
                group_elemental(),
                level,
            )?,
            talent_value(
                values,
                crate::profile::keys()
                    .avatar_barbara_wet_shiled_heal
                    .as_str(),
                crate::profile::keys().heal_hp_const.as_str(),
                group_elemental(),
                level,
            )?,
        ))
    }
    pub fn on_hit_heal_values(
        values: &TalentValues,
        level: u16,
    ) -> Result<(CombatFloat, CombatFloat), CombatError> {
        Ok((
            talent_value(
                values,
                crate::profile::keys()
                    .avatar_barbara_wet_shiled_heal
                    .as_str(),
                crate::profile::keys().heal_hp_on_hitting_others.as_str(),
                group_elemental(),
                level,
            )?,
            talent_value(
                values,
                crate::profile::keys()
                    .avatar_barbara_wet_shiled_heal
                    .as_str(),
                crate::profile::keys()
                    .heal_hp_const_on_hitting_others
                    .as_str(),
                group_elemental(),
                level,
            )?,
        ))
    }
    pub fn continuous_regen_formula_at(
        values: &TalentValues,
        level: u16,
    ) -> Result<Formula, CombatError> {
        let (ratio, flat) = continuous_regen_values(values, level)?;
        Ok(continuous_regen_formula(ratio, flat))
    }
    pub fn activation_heal_formula_at(
        values: &TalentValues,
        level: u16,
    ) -> Result<Formula, CombatError> {
        let value = |special| {
            values.value_for(
                crate::profile::keys()
                    .avatar_barbara_wet_shiled_heal
                    .as_str(),
                special,
                group_elemental(),
                level,
            )
        };
        Ok(continuous_regen_formula(
            value(crate::profile::keys().heal_hpon_added.as_str())?,
            value(crate::profile::keys().heal_hpon_added_const.as_str())?,
        ))
    }
    pub fn on_hit_heal_formula_at(
        values: &TalentValues,
        level: u16,
        charged: bool,
    ) -> Result<Formula, CombatError> {
        let (ratio, flat) = on_hit_heal_values(values, level)?;
        Ok(on_hit_heal_formula(ratio, flat, charged))
    }
    pub fn on_hit_heal_applies(hit: BarbaraHit) -> bool {
        matches!(
            hit,
            BarbaraHit::Normal1
                | BarbaraHit::Normal2
                | BarbaraHit::Normal3
                | BarbaraHit::Normal4
                | BarbaraHit::Charged
        )
    }
    pub fn burst_heal_values(
        values: &TalentValues,
        level: u16,
    ) -> Result<(CombatFloat, CombatFloat), CombatError> {
        Ok((
            talent_value(
                values,
                crate::profile::keys().avatar_barbara_idol_heal.as_str(),
                crate::profile::keys().heal_hp.as_str(),
                group_burst(),
                level,
            )?,
            talent_value(
                values,
                crate::profile::keys().avatar_barbara_idol_heal.as_str(),
                crate::profile::keys().heal_hp_const.as_str(),
                group_burst(),
                level,
            )?,
        ))
    }
    pub fn burst_heal_formula_at(
        values: &TalentValues,
        level: u16,
    ) -> Result<Formula, CombatError> {
        let (ratio, flat) = burst_heal_values(values, level)?;
        Ok(burst_heal_formula(ratio, flat))
    }
    pub fn glorious_season_stamina_ratio(
        params: &TalentParameters,
    ) -> Result<CombatFloat, CombatError> {
        ascension_value(
            params,
            group_ascension_1(),
            crate::profile::rules().values.barbara_stamina_index,
        )
    }
    pub fn encore_max_extension(params: &TalentParameters) -> Result<CombatFloat, CombatError> {
        ascension_value(
            params,
            group_ascension_2(),
            crate::profile::rules().values.barbara_encore_index,
        )
    }
    pub fn effective_skill_level(base: u8, constellation: u8) -> Result<u8, CombatError> {
        crate::profile::rules()
            .values
            .barbara_skill_level
            .apply(base, constellation)
    }
    pub fn effective_burst_level(base: u8, constellation: u8) -> Result<u8, CombatError> {
        crate::profile::rules()
            .values
            .barbara_burst_level
            .apply(base, constellation)
    }
    pub fn elemental_cooldown_secs(constellation: u8) -> Result<f64, CombatError> {
        if constellation > crate::profile::rules().values.max_constellation {
            return Err(CombatError::Invalid);
        }
        Ok(
            if constellation >= crate::profile::rules().values.barbara_cooldown_rank {
                elemental_cooldown_c2_secs()
            } else {
                base_elemental_cooldown_secs()
            },
        )
    }
}

pub mod columbina {
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.columbina_avatar_id
    }
}

pub mod danica {
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.danica_avatar_id
    }
    pub fn talent_c1() -> u32 {
        crate::profile::rules().values.danica_talent_c1
    }
    pub fn talent_c4() -> u32 {
        crate::profile::rules().values.danica_talent_c4
    }
    pub fn c1_energy_recover() -> f64 {
        crate::profile::rules().values.danica_c1_energy_recover
    }
    pub fn c1_energy_recover_cd_secs() -> f64 {
        crate::profile::rules()
            .values
            .danica_c1_energy_recover_cd_secs
    }
    pub fn c4_energy_recover() -> f64 {
        crate::profile::rules().values.danica_c4_energy_recover
    }
    pub fn c4_energy_recover_cd_secs() -> f64 {
        crate::profile::rules()
            .values
            .danica_c4_energy_recover_cd_secs
    }
}

pub mod dehya {
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.dehya_avatar_id
    }
}

pub mod escoffier {
    use crate::{
        core::{CombatError, CombatFloat, Provenance, Stat},
        formula::Formula,
        versions::talent_values::TalentValues,
    };
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.escoffier_avatar_id
    }
    pub fn skill_burst() -> u32 {
        crate::profile::rules().values.escoffier_skill_burst
    }
    pub fn group_ascension_1() -> u32 {
        crate::profile::rules().values.escoffier_group_ascension_1
    }
    pub fn base_rehab_diet_duration_secs() -> f64 {
        crate::profile::rules()
            .values
            .escoffier_rehab_diet_duration_secs
    }
    pub fn c4_rehab_diet_extension_secs() -> f64 {
        crate::profile::rules()
            .values
            .escoffier_c4_rehab_diet_extension_secs
    }
    pub fn escoffier_provenance() -> Provenance {
        Provenance {
            source: module_path!().into(),
            knowledge: crate::core::Knowledge::Known,
            parity: crate::core::ParityLevel::ImplementedUnverified,
        }
    }
    pub fn rehab_diet_hot_ratio(values: &TalentValues) -> Result<CombatFloat, CombatError> {
        values.value_for(
            crate::profile::keys()
                .avatar_escoffier_elemental_burst
                .as_str(),
            crate::profile::keys().escoffier_heal_hp_hot_ratio.as_str(),
            group_ascension_1(),
            1,
        )
    }
    pub fn rehab_diet_duration_secs(constellation: u8) -> Result<f64, CombatError> {
        if constellation > crate::profile::rules().values.max_constellation {
            return Err(CombatError::Invalid);
        }
        Ok(
            if constellation >= crate::profile::rules().values.escoffier_unlock_rank {
                base_rehab_diet_duration_secs() + c4_rehab_diet_extension_secs()
            } else {
                base_rehab_diet_duration_secs()
            },
        )
    }
    pub fn rehab_diet_tick_formula(hot_ratio: f64) -> Result<Formula, CombatError> {
        if !hot_ratio.is_finite() || hot_ratio < 0.0 {
            return Err(CombatError::Invalid);
        }
        Ok(Formula::Multiply(vec![
            Formula::Constant(CombatFloat::new(hot_ratio)?),
            Formula::Stat(Stat::Atk),
        ]))
    }
}

pub mod flins {
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.flins_avatar_id
    }
    pub fn skill_burst() -> u32 {
        crate::profile::rules().values.flins_skill_burst
    }
}

pub mod furina {
    use crate::{
        core::{CombatFloat, Provenance},
        formula::{Formula, Variable},
    };
    use std::time::{Duration, Instant};
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.furina_avatar_id
    }
    pub fn group_ascension_1() -> u32 {
        crate::profile::rules().values.furina_group_ascension_1
    }
    pub fn endless_waltz_heal_ratio() -> f64 {
        crate::profile::rules()
            .values
            .furina_endless_waltz_heal_ratio
    }
    pub fn endless_waltz_duration_secs() -> f64 {
        crate::profile::rules()
            .values
            .furina_endless_waltz_duration_secs
    }
    pub fn endless_waltz_interval_secs() -> f64 {
        crate::profile::rules()
            .values
            .furina_endless_waltz_interval_secs
    }
    pub fn furina_provenance() -> Provenance {
        Provenance {
            source: module_path!().into(),
            knowledge: crate::core::Knowledge::Inferred,
            parity: crate::core::ParityLevel::ImplementedUnverified,
        }
    }
    pub fn endless_waltz_heal_formula() -> Formula {
        Formula::Multiply(vec![
            Formula::Variable(Variable::TargetMaxHp),
            Formula::Constant(
                CombatFloat::new(endless_waltz_heal_ratio()).unwrap_or(CombatFloat::ZERO),
            ),
        ])
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct EndlessWaltzTick {
        pub ratio: CombatFloat,
    }
    #[derive(Debug, Clone, Default)]
    pub struct EndlessWaltz {
        active_until: Option<Instant>,
        next_tick: Option<Instant>,
    }
    impl EndlessWaltz {
        pub fn new() -> Self {
            Self::default()
        }
        pub fn on_non_furina_overheal(&mut self, now: Instant) {
            self.active_until = Some(now + Duration::from_secs_f64(endless_waltz_duration_secs()));
            self.next_tick = Some(now + Duration::from_secs_f64(endless_waltz_interval_secs()));
        }
        pub fn active(&self, now: Instant) -> bool {
            self.active_until.is_some_and(|until| now < until)
        }
        pub fn take_tick(&mut self, now: Instant) -> Option<EndlessWaltzTick> {
            let active_until = self.active_until?;
            let next = self.next_tick?;
            if next > active_until {
                self.active_until = None;
                self.next_tick = None;
                return None;
            }
            if now < next {
                return None;
            }
            self.next_tick = Some(next + Duration::from_secs_f64(endless_waltz_interval_secs()));
            Some(EndlessWaltzTick {
                ratio: CombatFloat::new(endless_waltz_heal_ratio()).unwrap_or(CombatFloat::ZERO),
            })
        }
    }
}

pub mod jean {
    use crate::{
        core::{CombatError, CombatFloat, Provenance, Stat},
        versions::talent_values::TalentValues,
    };
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.jean_avatar_id
    }
    pub fn skill_burst() -> u32 {
        crate::profile::rules().values.jean_skill_burst
    }
    pub fn group_burst() -> u32 {
        crate::profile::rules().values.jean_group_burst
    }
    pub fn max_talent_level() -> u16 {
        crate::profile::rules().values.max_talent_level
    }
    pub fn burst_duration_secs() -> f64 {
        crate::profile::rules().values.jean_burst_duration_secs
    }
    pub fn field_tick_interval_secs() -> f64 {
        crate::profile::rules().values.jean_field_tick_interval_secs
    }
    pub fn field_radius_m() -> f64 {
        crate::profile::rules().values.jean_field_radius_m
    }
    pub fn talent_value(
        values: &TalentValues,
        ability: &str,
        special: &str,
        group: u32,
        level: u16,
    ) -> Result<CombatFloat, CombatError> {
        values.value_for(ability, special, group, level)
    }
    pub fn field_tick_heal_ratio(
        values: &TalentValues,
        level: u16,
    ) -> Result<CombatFloat, CombatError> {
        talent_value(
            values,
            crate::profile::keys()
                .avatar_qin_dandelion_wind_heal
                .as_str(),
            crate::profile::keys().heal.as_str(),
            group_burst(),
            level,
        )
    }
    pub fn field_tick_heal_flat(
        values: &TalentValues,
        level: u16,
    ) -> Result<CombatFloat, CombatError> {
        talent_value(
            values,
            crate::profile::keys()
                .avatar_qin_dandelion_wind_heal
                .as_str(),
            crate::profile::keys().heal_const.as_str(),
            group_burst(),
            level,
        )
    }
    pub fn effective_burst_level(base: u8, constellation: u8) -> Result<u8, CombatError> {
        crate::profile::rules()
            .values
            .jean_burst_level
            .apply(base, constellation)
    }
    fn heal_formula(ratio: f64, flat: f64) -> Result<crate::formula::Formula, CombatError> {
        use crate::formula::Formula;
        if !ratio.is_finite() || ratio < 0.0 {
            return Err(CombatError::Invalid);
        }
        if !flat.is_finite() || flat < 0.0 {
            return Err(CombatError::Invalid);
        }
        Ok(Formula::Add(vec![
            Formula::Multiply(vec![
                Formula::Constant(CombatFloat::new(ratio)?),
                Formula::Stat(Stat::Atk),
            ]),
            Formula::Constant(CombatFloat::new(flat)?),
        ]))
    }
    pub fn field_tick_heal_formula_at(
        values: &TalentValues,
        level: u16,
    ) -> Result<crate::formula::Formula, CombatError> {
        heal_formula(
            field_tick_heal_ratio(values, level)?.get(),
            field_tick_heal_flat(values, level)?.get(),
        )
    }
    pub fn jean_provenance() -> Provenance {
        Provenance {
            source: module_path!().into(),
            knowledge: crate::core::Knowledge::Known,
            parity: crate::core::ParityLevel::ImplementedUnverified,
        }
    }
}

pub mod mavuika {
    use crate::core::CombatError;
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.mavuika_avatar_id
    }
    pub fn skill_burst() -> u32 {
        crate::profile::rules().values.mavuika_skill_burst
    }
    pub fn fighting_spirit_max() -> f64 {
        f64::from(crate::profile::rules().energy(avatar_id()).unwrap().maximum)
    }
    pub fn fighting_spirit_min_cast() -> f64 {
        f64::from(crate::profile::rules().energy(avatar_id()).unwrap().minimum)
    }
    pub fn fighting_spirit_per_hit() -> f64 {
        crate::profile::rules()
            .values
            .mavuika_fighting_spirit_per_hit
    }
    pub fn fighting_spirit_hit_window_micros() -> u64 {
        crate::profile::rules()
            .values
            .mavuika_fighting_spirit_hit_window_micros
    }
    pub fn c1_fs_convert_multiplier() -> f64 {
        crate::profile::rules()
            .values
            .mavuika_c1_fs_convert_multiplier
    }
    fn check_gauge(value: f64, max: f64) -> Result<(), CombatError> {
        if !value.is_finite() || value < 0.0 || value > max {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct FightingSpirit {
        pub current: f64,
        pub last_gain_at_micros: Option<u64>,
    }
    impl FightingSpirit {
        pub fn from_current(current: f64) -> Result<Self, CombatError> {
            check_gauge(current, fighting_spirit_max())?;
            Ok(Self {
                current,
                last_gain_at_micros: None,
            })
        }
        fn gain(&mut self, amount: f64, constellation: u8) -> bool {
            if !amount.is_finite()
                || amount <= 0.
                || constellation > crate::profile::rules().values.max_constellation
            {
                return false;
            }
            let multiplier = if constellation >= crate::profile::rules().values.mavuika_energy_rank
            {
                c1_fs_convert_multiplier()
            } else {
                1.
            };
            let next = (self.current + amount * multiplier).min(fighting_spirit_max());
            let changed = next > self.current;
            self.current = next;
            changed
        }
        pub fn gain_nyx(&mut self, spent: f64, constellation: u8) -> bool {
            self.gain(
                spent * crate::profile::rules().values.mavuika_nyx_conversion,
                constellation,
            )
        }
        pub fn gain_normal_hit(&mut self, now_micros: u64, constellation: u8) -> bool {
            if constellation > crate::profile::rules().values.max_constellation
                || self.last_gain_at_micros.is_some_and(|last| {
                    now_micros.saturating_sub(last) < fighting_spirit_hit_window_micros()
                })
            {
                return false;
            }
            self.last_gain_at_micros = Some(now_micros);
            self.gain(fighting_spirit_per_hit(), constellation)
        }
        pub fn can_cast_burst(&self) -> bool {
            self.current >= fighting_spirit_min_cast()
        }
        pub fn try_spend_for_burst(&mut self) -> Option<f64> {
            self.can_cast_burst().then(|| self.spend_all())
        }
        pub fn spend_all(&mut self) -> f64 {
            let spent = self.current;
            self.current = 0.0;
            spent
        }
    }
    impl Default for FightingSpirit {
        fn default() -> Self {
            Self {
                current: 0.0,
                last_gain_at_micros: None,
            }
        }
    }
}

pub mod odette {
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.odette_avatar_id
    }
    pub fn skill_elemental() -> u32 {
        crate::profile::rules().values.odette_skill_elemental
    }
    pub fn skill_burst() -> u32 {
        crate::profile::rules().values.odette_skill_burst
    }
    pub fn sub_skill_coda() -> u32 {
        crate::profile::rules().values.odette_sub_skill_coda
    }
    pub fn coda_window_secs() -> f64 {
        crate::profile::rules().values.odette_coda_window_secs
    }
    pub fn ability_elemental_art() -> &'static str {
        &crate::profile::rules().values.odette_ability_elemental_art
    }
}

pub mod qiqi {
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.qiqi_avatar_id
    }
    pub fn skill_burst() -> u32 {
        crate::profile::rules().values.qiqi_skill_burst
    }
    pub fn revive_cooldown_secs() -> f64 {
        crate::profile::rules().values.qiqi_revive_cooldown_secs
    }
    pub fn c6_revive_hp_ratio() -> f64 {
        crate::profile::rules().values.qiqi_c6_revive_hp_ratio
    }
    pub fn c6_revive_cooldown_secs() -> f64 {
        revive_cooldown_secs()
    }
}

pub mod skirk {
    use crate::core::CombatError;
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.skirk_avatar_id
    }
    pub fn skill_elemental() -> u32 {
        crate::profile::rules().values.skirk_skill_elemental
    }
    pub fn skill_burst() -> u32 {
        crate::profile::rules().values.skirk_skill_burst
    }
    pub fn serpent_subtlety_skill_gain() -> f64 {
        crate::profile::rules()
            .values
            .skirk_serpent_subtlety_skill_gain
    }
    pub fn serpent_subtlety_max() -> f64 {
        f64::from(crate::profile::rules().energy(avatar_id()).unwrap().maximum)
    }
    pub fn serpent_subtlety_burst_min() -> f64 {
        f64::from(crate::profile::rules().energy(avatar_id()).unwrap().minimum)
    }
    pub fn rift_subtlety_gain() -> f64 {
        crate::profile::rules().values.skirk_rift_subtlety_gain
    }
    pub fn c2_extra_serpent_subtlety() -> f64 {
        crate::profile::rules()
            .values
            .skirk_c2_extra_serpent_subtlety
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct SerpentSubtlety {
        pub current: f64,
    }
    impl SerpentSubtlety {
        pub fn new() -> Self {
            Self { current: 0.0 }
        }
        pub fn from_current(current: f64) -> Result<Self, CombatError> {
            if !current.is_finite() || !(0.0..=serpent_subtlety_max()).contains(&current) {
                return Err(CombatError::Invalid);
            }
            Ok(Self { current })
        }
        pub fn max() -> f64 {
            serpent_subtlety_max()
        }
        pub fn gain(&mut self, amount: f64) -> Result<f64, CombatError> {
            if !amount.is_finite() || amount < 0.0 {
                return Err(CombatError::Invalid);
            }
            let before = self.current;
            self.current = (self.current + amount).min(serpent_subtlety_max());
            Ok(self.current - before)
        }
        pub fn gain_from_skill(&mut self, constellation_2: bool) -> Result<f64, CombatError> {
            let amount = serpent_subtlety_skill_gain()
                + if constellation_2 {
                    c2_extra_serpent_subtlety()
                } else {
                    0.0
                };
            self.gain(amount)
        }
        pub fn gain_from_rift(&mut self) -> Result<f64, CombatError> {
            self.gain(rift_subtlety_gain())
        }
        pub fn consume(&mut self, amount: f64) -> Result<f64, CombatError> {
            if !amount.is_finite() || amount < 0.0 {
                return Err(CombatError::Invalid);
            }
            let spent = self.current.min(amount);
            self.current -= spent;
            Ok(spent)
        }
        pub fn drain_over(&mut self, rate_per_sec: f64, dt_secs: f64) -> Result<f64, CombatError> {
            if !rate_per_sec.is_finite()
                || !dt_secs.is_finite()
                || rate_per_sec < 0.0
                || dt_secs < 0.0
            {
                return Err(CombatError::Invalid);
            }
            self.consume(rate_per_sec * dt_secs)
        }
        pub fn can_cast_burst(&self) -> bool {
            self.current >= serpent_subtlety_burst_min()
        }
        pub fn spend_for_burst(&mut self) -> Result<f64, CombatError> {
            if !self.can_cast_burst() {
                return Err(CombatError::Invalid);
            }
            let before = self.current;
            self.current = 0.0;
            Ok(before)
        }
        pub fn is_depleted(&self) -> bool {
            self.current <= 0.0
        }
    }
    impl Default for SerpentSubtlety {
        fn default() -> Self {
            Self::new()
        }
    }
}

pub mod xianyun {
    use crate::{
        core::{CombatError, CombatFloat, EntityId, Provenance, Stat},
        damage::rounding::NumericPolicy,
        formula::Formula,
        versions::talent_values::TalentValues,
    };
    pub fn avatar_id() -> u32 {
        crate::profile::rules().values.xianyun_avatar_id
    }
    pub fn skill_burst() -> u32 {
        crate::profile::rules().values.xianyun_skill_burst
    }
    pub fn group_burst() -> u32 {
        crate::profile::rules().values.xianyun_group_burst
    }
    pub fn max_talent_level() -> u16 {
        crate::profile::rules().values.max_talent_level
    }
    pub fn xianyun_provenance() -> Provenance {
        Provenance {
            source: module_path!().into(),
            knowledge: crate::core::Knowledge::Known,
            parity: crate::core::ParityLevel::ImplementedUnverified,
        }
    }
    pub fn effective_burst_level(base_level: u8, constellation: u8) -> Result<u8, CombatError> {
        crate::profile::rules()
            .values
            .xianyun_burst_level
            .apply(base_level, constellation)
    }
    pub fn ability_element_burst_drone() -> &'static str {
        &crate::profile::rules()
            .values
            .xianyun_ability_element_burst_drone
    }
    pub fn ability_element_burst_heal_handler() -> &'static str {
        &crate::profile::rules()
            .values
            .xianyun_ability_element_burst_heal_handler
    }
    pub fn special_drone_heal_base() -> &'static str {
        &crate::profile::rules()
            .values
            .xianyun_special_drone_heal_base
    }
    pub fn special_drone_heal_attack_ratio() -> &'static str {
        &crate::profile::rules()
            .values
            .xianyun_special_drone_heal_attack_ratio
    }
    pub fn special_drone_heal_interval() -> &'static str {
        &crate::profile::rules()
            .values
            .xianyun_special_drone_heal_interval
    }
    pub fn special_drone_timer() -> &'static str {
        &crate::profile::rules().values.xianyun_special_drone_timer
    }
    pub fn drone_heal_request(
        values: &TalentValues,
        level: u16,
        source: EntityId,
        target: EntityId,
        numeric: NumericPolicy,
        provenance: Provenance,
    ) -> Result<crate::healing::StatHealingRequest, CombatError> {
        if level == 0 || level > max_talent_level() {
            return Err(CombatError::Invalid);
        }
        let base = values.value_for(
            ability_element_burst_heal_handler(),
            special_drone_heal_base(),
            group_burst(),
            level,
        )?;
        let ratio = values.value_for(
            ability_element_burst_heal_handler(),
            special_drone_heal_attack_ratio(),
            group_burst(),
            level,
        )?;
        let base_formula = Formula::Add(vec![
            Formula::Constant(base),
            Formula::Multiply(vec![Formula::Constant(ratio), Formula::Stat(Stat::Atk)]),
        ]);
        Ok(crate::healing::StatHealingRequest {
            source,
            target,
            base: base_formula,
            independent_multiplier: CombatFloat::ONE,
            numeric,
            provenance,
        })
    }
    pub fn drone_heal_interval_secs(values: &TalentValues, level: u16) -> Result<f64, CombatError> {
        if level == 0 || level > max_talent_level() {
            return Err(CombatError::Invalid);
        }
        Ok(values
            .value_for(
                ability_element_burst_drone(),
                special_drone_heal_interval(),
                group_burst(),
                level,
            )?
            .get())
    }
    pub fn drone_timer_secs(values: &TalentValues, level: u16) -> Result<f64, CombatError> {
        if level == 0 || level > max_talent_level() {
            return Err(CombatError::Invalid);
        }
        Ok(values
            .value_for(
                ability_element_burst_drone(),
                special_drone_timer(),
                group_burst(),
                level,
            )?
            .get())
    }
}
