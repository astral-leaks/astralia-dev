pub mod amos_bow {
    use crate::{
        core::{CombatError, CombatFloat, DamageType, Stat},
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules().values.amos_bow_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.amos_bow_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules().values.amos_bow_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules().values.amos_bow_passive_talent_key
    }
    pub fn passive_talent_source() -> &'static str {
        &crate::profile::rules()
            .values
            .amos_bow_passive_talent_source
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub rise_attack_base: CombatFloat,
        pub rise_attack_per_stage: CombatFloat,
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability()
            || binding.talent_key != passive_talent_key()
            || binding.talent_source != passive_talent_source()
        {
            return Err(CombatError::Invalid);
        }
        for property in &row.properties {
            if property.property != crate::profile::keys().fight_prop_none.as_str()
                || property.value.is_some()
            {
                return Err(CombatError::Invalid);
            }
        }
        let resolved = PassiveParams {
            rise_attack_base: binding
                .parameter(crate::profile::keys().rise_attack_base.as_str())?,
            rise_attack_per_stage: binding
                .parameter(crate::profile::keys().rise_attack_per_stage.as_str())?,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if params.rise_attack_base.get() < 0.0 || params.rise_attack_per_stage.get() < 0.0 {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn permanent_normal_charged_dmg_bonus_stats() -> Vec<Stat> {
        vec![
            Stat::AttackDamageBonus(DamageType::Normal),
            Stat::AttackDamageBonus(DamageType::Charged),
        ]
    }
    pub fn apply_permanent_normal_charged_dmg_bonus(
        base: f64,
        params: &PassiveParams,
    ) -> Result<f64, CombatError> {
        validate_params(params)?;
        if !base.is_finite() || base < 0.0 {
            return Err(CombatError::Invalid);
        }
        let total = base + params.rise_attack_base.get();
        if !total.is_finite() {
            return Err(CombatError::Invalid);
        }
        Ok(total)
    }
}

pub mod astral_vultures_crimson_plumage {
    use crate::{
        core::{CombatError, CombatFloat, DamageType, Element, Stat, StatValue},
        damage::inputs::DamageInputs,
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules()
            .values
            .astral_vultures_crimson_plumage_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules()
            .values
            .astral_vultures_crimson_plumage_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .astral_vultures_crimson_plumage_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .astral_vultures_crimson_plumage_passive_talent_key
    }
    pub fn passive_open_config() -> &'static str {
        &crate::profile::rules()
            .values
            .astral_vultures_crimson_plumage_passive_talent_key
    }
    pub fn atk_ratio_special() -> &'static str {
        &crate::profile::rules()
            .values
            .astral_vultures_crimson_plumage_atk_ratio_special
    }
    pub fn duration_special() -> &'static str {
        &crate::profile::rules()
            .values
            .astral_vultures_crimson_plumage_duration_special
    }
    pub fn ca_dmg_one_special() -> &'static str {
        &crate::profile::rules()
            .values
            .astral_vultures_crimson_plumage_ca_dmg_one_special
    }
    pub fn ca_dmg_two_special() -> &'static str {
        &crate::profile::rules()
            .values
            .astral_vultures_crimson_plumage_ca_dmg_two_special
    }
    pub fn burst_dmg_one_special() -> &'static str {
        &crate::profile::rules()
            .values
            .astral_vultures_crimson_plumage_burst_dmg_one_special
    }
    pub fn burst_dmg_two_special() -> &'static str {
        &crate::profile::rules()
            .values
            .astral_vultures_crimson_plumage_burst_dmg_two_special
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub atk_ratio: CombatFloat,
        pub duration: CombatFloat,
        pub ca_dmg_one: CombatFloat,
        pub ca_dmg_two: CombatFloat,
        pub burst_dmg_one: CombatFloat,
        pub burst_dmg_two: CombatFloat,
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability() || binding.talent_key != passive_talent_key() {
            return Err(CombatError::Invalid);
        }
        if row.open_config != passive_open_config() {
            return Err(CombatError::Invalid);
        }
        let resolved = PassiveParams {
            atk_ratio: binding.parameter(atk_ratio_special())?,
            duration: binding.parameter(duration_special())?,
            ca_dmg_one: binding.parameter(ca_dmg_one_special())?,
            ca_dmg_two: binding.parameter(ca_dmg_two_special())?,
            burst_dmg_one: binding.parameter(burst_dmg_one_special())?,
            burst_dmg_two: binding.parameter(burst_dmg_two_special())?,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if params.atk_ratio.get() < 0.0
            || params.duration.get() <= 0.0
            || params.ca_dmg_one.get() < 0.0
            || params.ca_dmg_two.get() < 0.0
            || params.burst_dmg_one.get() < 0.0
            || params.burst_dmg_two.get() < 0.0
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn different_element_count(
        elements: &[Option<Element>],
        reference: Element,
    ) -> Result<u8, CombatError> {
        if elements.len() > crate::profile::rules().values.party_capacity {
            return Err(CombatError::Invalid);
        }
        Ok(elements
            .iter()
            .filter(|element| matches!(element, Some(element) if *element != reference))
            .count() as u8)
    }
    pub fn tier_for_count(different_count: u8) -> u8 {
        match different_count {
            0 => 0,
            1 => 1,
            _ => 2,
        }
    }
    pub fn ca_dmg_bonus_at(
        params: &PassiveParams,
        different_count: u8,
    ) -> Result<CombatFloat, CombatError> {
        validate_params(params)?;
        match tier_for_count(different_count) {
            0 => CombatFloat::new(0.0),
            1 => Ok(params.ca_dmg_one),
            _ => Ok(params.ca_dmg_two),
        }
    }
    pub fn burst_dmg_bonus_at(
        params: &PassiveParams,
        different_count: u8,
    ) -> Result<CombatFloat, CombatError> {
        validate_params(params)?;
        match tier_for_count(different_count) {
            0 => CombatFloat::new(0.0),
            1 => Ok(params.burst_dmg_one),
            _ => Ok(params.burst_dmg_two),
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct CompositionBonus {
        pub different_members: u8,
        pub ca_dmg_bonus: CombatFloat,
        pub burst_dmg_bonus: CombatFloat,
    }
    pub fn composition_bonus(
        params: &PassiveParams,
        elements: &[Option<Element>],
        reference: Element,
    ) -> Result<CompositionBonus, CombatError> {
        validate_params(params)?;
        let different = different_element_count(elements, reference)?;
        Ok(CompositionBonus {
            different_members: different,
            ca_dmg_bonus: ca_dmg_bonus_at(params, different)?,
            burst_dmg_bonus: burst_dmg_bonus_at(params, different)?,
        })
    }
    fn add_stat_row(inputs: &mut DamageInputs, stat: Stat, value: f64) -> Result<(), CombatError> {
        if !value.is_finite() {
            return Err(CombatError::NonFinite);
        }
        if let Some(row) = inputs
            .attacker_stats
            .iter_mut()
            .find(|row| row.stat == stat)
        {
            row.value = CombatFloat::new(row.value.get() + value)?;
        } else {
            inputs.attacker_stats.push(StatValue {
                stat,
                value: CombatFloat::new(value)?,
            });
        }
        Ok(())
    }
    pub fn apply_composition_bonus(
        inputs: &mut DamageInputs,
        params: &PassiveParams,
        elements: &[Option<Element>],
        reference: Element,
    ) -> Result<CompositionBonus, CombatError> {
        inputs.validate()?;
        let bonus = composition_bonus(params, elements, reference)?;
        if bonus.ca_dmg_bonus.get() != 0.0 {
            add_stat_row(
                inputs,
                Stat::AttackDamageBonus(DamageType::Charged),
                bonus.ca_dmg_bonus.get(),
            )?;
        }
        if bonus.burst_dmg_bonus.get() != 0.0 {
            add_stat_row(
                inputs,
                Stat::AttackDamageBonus(DamageType::ElementalBurst),
                bonus.burst_dmg_bonus.get(),
            )?;
        }
        inputs.validate()?;
        Ok(bonus)
    }
    pub fn apply_composition_bonus_with_refinement(
        inputs: &mut DamageInputs,
        parameters: &EquipmentParameters,
        refinement: u8,
        elements: &[Option<Element>],
        reference: Element,
    ) -> Result<(), CombatError> {
        let params = resolve_passive(parameters, refinement)?;
        apply_composition_bonus(inputs, &params, elements, reference)?;
        Ok(())
    }
}

pub mod bloodsoaked_ruins {
    use crate::{
        core::{CombatError, CombatFloat},
        time::{CombatDuration, CombatTime},
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules().values.bloodsoaked_ruins_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.bloodsoaked_ruins_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .bloodsoaked_ruins_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .bloodsoaked_ruins_passive_talent_key
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub timer1: CombatFloat,
        pub shock_ratio: CombatFloat,
        pub timer2: CombatFloat,
        pub crit_hurt: CombatFloat,
        pub energy: CombatFloat,
        pub energy_cd: CombatFloat,
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if !params.timer1.get().is_finite()
            || !params.shock_ratio.get().is_finite()
            || !params.timer2.get().is_finite()
            || !params.crit_hurt.get().is_finite()
            || !params.energy.get().is_finite()
            || !params.energy_cd.get().is_finite()
            || params.timer1.get() <= 0.0
            || params.shock_ratio.get() < 0.0
            || params.timer2.get() <= 0.0
            || params.crit_hurt.get() < 0.0
            || params.energy.get() < 0.0
            || params.energy_cd.get() <= 0.0
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability() || binding.talent_key != passive_talent_key() {
            return Err(CombatError::Invalid);
        }
        let resolved = PassiveParams {
            timer1: binding.parameter(crate::profile::keys().timer1.as_str())?,
            shock_ratio: binding.parameter(crate::profile::keys().shock_ratio.as_str())?,
            timer2: binding.parameter(crate::profile::keys().timer2.as_str())?,
            crit_hurt: binding.parameter(crate::profile::keys().crit_hurt.as_str())?,
            energy: binding.parameter(crate::profile::keys().energy.as_str())?,
            energy_cd: binding.parameter(crate::profile::keys().cdtime.as_str())?,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum BurstUseOutcome {
        Granted { expires_at: CombatTime },
        HolderDead,
    }
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct TummaLyhtyState {
        burst_starts_at: Option<CombatTime>,
        burst_expires_at: Option<CombatTime>,
        elegy_starts_at: Option<CombatTime>,
        elegy_expires_at: Option<CombatTime>,
        last_energy_at: Option<CombatTime>,
        last_event_at: Option<CombatTime>,
        holder_dead: bool,
    }
    impl TummaLyhtyState {
        pub fn new() -> Self {
            Self::default()
        }
        fn check_time(&self, at: CombatTime) -> Result<(), CombatError> {
            if let Some(prev) = self.last_event_at
                && at < prev
            {
                return Err(CombatError::Invalid);
            }
            Ok(())
        }
        pub fn on_elemental_burst_use(
            &mut self,
            params: &PassiveParams,
            at: CombatTime,
        ) -> Result<BurstUseOutcome, CombatError> {
            self.check_time(at)?;
            validate_params(params)?;
            if self.holder_dead {
                return Ok(BurstUseOutcome::HolderDead);
            }
            let expiry = at.checked_add(CombatDuration(params.timer1.duration_micros()?))?;
            self.burst_starts_at = Some(at);
            self.burst_expires_at = Some(expiry);
            self.last_event_at = Some(at);
            Ok(BurstUseOutcome::Granted { expires_at: expiry })
        }
    }
}

pub mod breezeborne_refrain {
    use crate::{
        core::{CombatError, CombatFloat},
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules().values.breezeborne_refrain_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.breezeborne_refrain_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .breezeborne_refrain_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .breezeborne_refrain_passive_talent_key
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub energy_recharge: CombatFloat,
        pub star_ratio: CombatFloat,
        pub max_stack: CombatFloat,
        pub stack_icd: CombatFloat,
        pub buff_duration: CombatFloat,
        pub buff_icd: CombatFloat,
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability() || binding.talent_key != passive_talent_key() {
            return Err(CombatError::Invalid);
        }
        let energy_recharge = row
            .properties
            .iter()
            .find(|p| p.property == crate::profile::keys().fight_prop_charge_efficiency.as_str())
            .and_then(|p| p.value)
            .ok_or(CombatError::Invalid)?;
        let resolved = PassiveParams {
            energy_recharge,
            star_ratio: binding.parameter(crate::profile::keys().star_ratio.as_str())?,
            max_stack: binding.parameter(crate::profile::keys().max_stack.as_str())?,
            stack_icd: binding.parameter(crate::profile::keys().stack_icd.as_str())?,
            buff_duration: binding.parameter(crate::profile::keys().buff_duration.as_str())?,
            buff_icd: binding.parameter(crate::profile::keys().buff_icd.as_str())?,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if params.energy_recharge.get() < 0.0
            || params.star_ratio.get() < 0.0
            || params.max_stack.get() <= 0.0
            || params.stack_icd.get() <= 0.0
            || params.buff_duration.get() <= 0.0
            || params.buff_icd.get() <= 0.0
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn apply_permanent_energy_recharge(
        base_energy_recharge: f64,
        params: &PassiveParams,
    ) -> Result<f64, CombatError> {
        validate_params(params)?;
        if !base_energy_recharge.is_finite() || base_energy_recharge < 0.0 {
            return Err(CombatError::Invalid);
        }
        let total = base_energy_recharge + params.energy_recharge.get();
        if total.is_finite() {
            Ok(total)
        } else {
            Err(CombatError::Invalid)
        }
    }
}

pub mod brisingamen {
    use crate::{
        core::{CombatError, CombatFloat},
        time::CombatTime,
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules().values.brisingamen_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.brisingamen_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .brisingamen_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .brisingamen_passive_talent_key
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub extra_hp_ratio: CombatFloat,
        pub crit_hurt_ratio: CombatFloat,
        pub buff_duration: CombatFloat,
        pub energy_value: CombatFloat,
        pub cd_timer: CombatFloat,
        pub permanent_hp_ratio: CombatFloat,
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability() || binding.talent_key != passive_talent_key() {
            return Err(CombatError::Invalid);
        }
        let permanent = row
            .properties
            .iter()
            .find(|p| p.property == crate::profile::keys().fight_prop_hp_percent.as_str())
            .and_then(|p| p.value)
            .ok_or(CombatError::Invalid)?;
        let resolved = PassiveParams {
            extra_hp_ratio: binding.parameter(crate::profile::keys().extra_hp_ratio.as_str())?,
            crit_hurt_ratio: binding
                .parameter(crate::profile::keys().critical_hurt_ratio.as_str())?,
            buff_duration: binding.parameter(crate::profile::keys().duration_separated.as_str())?,
            energy_value: binding.parameter(crate::profile::keys().energy_value.as_str())?,
            cd_timer: binding.parameter(crate::profile::keys().cd_timer.as_str())?,
            permanent_hp_ratio: permanent,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if params.extra_hp_ratio.get() < 0.0
            || params.crit_hurt_ratio.get() < 0.0
            || params.buff_duration.get() <= 0.0
            || params.energy_value.get() < 0.0
            || params.cd_timer.get() <= 0.0
            || params.permanent_hp_ratio.get() < 0.0
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct BrisingamenState {
        buff_expires_at: Option<CombatTime>,
        last_energy_at: Option<CombatTime>,
        last_event_at: Option<CombatTime>,
    }
    impl BrisingamenState {
        fn check_time(&self, at: CombatTime) -> Result<(), CombatError> {
            if let Some(prev) = self.last_event_at
                && at < prev
            {
                return Err(CombatError::Invalid);
            }
            Ok(())
        }
        pub fn is_active_at(
            &self,
            params: &PassiveParams,
            at: CombatTime,
        ) -> Result<bool, CombatError> {
            self.check_time(at)?;
            validate_params(params)?;
            Ok(self.buff_expires_at.is_some_and(|exp| at < exp))
        }
        pub fn extra_hp_ratio_at(
            &self,
            params: &PassiveParams,
            at: CombatTime,
        ) -> Result<CombatFloat, CombatError> {
            if self.is_active_at(params, at)? {
                Ok(params.extra_hp_ratio)
            } else {
                CombatFloat::new(0.0)
            }
        }
        pub fn lunar_crit_dmg_bonus_at(
            &self,
            params: &PassiveParams,
            at: CombatTime,
        ) -> Result<CombatFloat, CombatError> {
            if self.is_active_at(params, at)? {
                Ok(params.crit_hurt_ratio)
            } else {
                CombatFloat::new(0.0)
            }
        }
    }
}

pub mod chain_breaker {
    use crate::{
        core::{CombatError, CombatFloat, Element, Stat, StatValue},
        damage::inputs::DamageInputs,
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules().values.chain_breaker_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.chain_breaker_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .chain_breaker_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .chain_breaker_passive_talent_key
    }
    pub fn passive_talent_source() -> &'static str {
        &crate::profile::rules()
            .values
            .amos_bow_passive_talent_source
    }
    pub fn atk_ratio_special() -> &'static str {
        &crate::profile::rules()
            .values
            .chain_breaker_atk_ratio_special
    }
    pub fn elem_mastery_special() -> &'static str {
        &crate::profile::rules()
            .values
            .chain_breaker_elem_mastery_special
    }
    pub fn em_member_threshold() -> u8 {
        crate::profile::rules()
            .values
            .chain_breaker_em_member_threshold
    }
    pub fn natlan_avatar_ids() -> &'static [u32] {
        &crate::profile::rules()
            .values
            .chain_breaker_natlan_avatar_ids
    }
    pub fn is_natlan_avatar(avatar: u32) -> bool {
        natlan_avatar_ids().contains(&avatar)
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub atk_ratio: CombatFloat,
        pub elem_mastery: CombatFloat,
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability()
            || binding.talent_key != passive_talent_key()
            || binding.talent_source != passive_talent_source()
        {
            return Err(CombatError::Invalid);
        }
        let resolved = PassiveParams {
            atk_ratio: binding.parameter(atk_ratio_special())?,
            elem_mastery: binding.parameter(elem_mastery_special())?,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if params.atk_ratio.get() < 0.0 || params.elem_mastery.get() < 0.0 {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn qualified_member_count(
        elements: &[Option<Element>],
        natlan: &[bool],
        reference: Element,
    ) -> Result<u8, CombatError> {
        if elements.len() > crate::profile::rules().values.party_capacity {
            return Err(CombatError::Invalid);
        }
        if natlan.len() != elements.len() {
            return Err(CombatError::Invalid);
        }
        if !elements.contains(&Some(reference)) {
            return Err(CombatError::Invalid);
        }
        Ok(elements
            .iter()
            .zip(natlan)
            .filter(|(element, is_natlan)| {
                **is_natlan || matches!(element, Some(element) if *element != reference)
            })
            .count() as u8)
    }
    pub fn atk_ratio_at(
        params: &PassiveParams,
        qualified_members: u8,
    ) -> Result<CombatFloat, CombatError> {
        validate_params(params)?;
        CombatFloat::new(params.atk_ratio.get() * f64::from(qualified_members))
    }
    pub fn mastery_addition_at(
        params: &PassiveParams,
        qualified_members: u8,
    ) -> Result<CombatFloat, CombatError> {
        validate_params(params)?;
        if qualified_members >= em_member_threshold() {
            CombatFloat::new(params.elem_mastery.get())
        } else {
            Ok(CombatFloat::ZERO)
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct QualifiedComposition {
        pub qualified_members: u8,
        pub atk_ratio: CombatFloat,
        pub mastery_addition: CombatFloat,
    }
    pub fn composition_bonus(
        params: &PassiveParams,
        elements: &[Option<Element>],
        natlan: &[bool],
        reference: Element,
    ) -> Result<QualifiedComposition, CombatError> {
        validate_params(params)?;
        let qualified_members = qualified_member_count(elements, natlan, reference)?;
        Ok(QualifiedComposition {
            qualified_members,
            atk_ratio: atk_ratio_at(params, qualified_members)?,
            mastery_addition: mastery_addition_at(params, qualified_members)?,
        })
    }
    fn add_stat_row(inputs: &mut DamageInputs, stat: Stat, value: f64) -> Result<(), CombatError> {
        if !value.is_finite() {
            return Err(CombatError::NonFinite);
        }
        if let Some(row) = inputs
            .attacker_stats
            .iter_mut()
            .find(|row| row.stat == stat)
        {
            row.value = CombatFloat::new(row.value.get() + value)?;
        } else {
            inputs.attacker_stats.push(StatValue {
                stat,
                value: CombatFloat::new(value)?,
            });
        }
        Ok(())
    }
    pub fn apply_composition_bonus(
        inputs: &mut DamageInputs,
        params: &PassiveParams,
        elements: &[Option<Element>],
        natlan: &[bool],
        reference: Element,
    ) -> Result<QualifiedComposition, CombatError> {
        inputs.validate()?;
        let bonus = composition_bonus(params, elements, natlan, reference)?;
        if bonus.mastery_addition.get() != 0.0 {
            add_stat_row(inputs, Stat::ElementalMastery, bonus.mastery_addition.get())?;
        }
        if bonus.atk_ratio.get() != 0.0 {
            let base_atk = inputs
                .attacker_stats
                .iter()
                .find(|row| row.stat == Stat::BaseAtk)
                .map(|row| row.value.get())
                .ok_or(CombatError::MissingStat(Stat::BaseAtk))?;
            add_stat_row(inputs, Stat::Atk, base_atk * bonus.atk_ratio.get())?;
        }
        inputs.validate()?;
        Ok(bonus)
    }
    pub fn apply_composition_bonus_with_refinement(
        inputs: &mut DamageInputs,
        parameters: &EquipmentParameters,
        refinement: u8,
        elements: &[Option<Element>],
        natlan: &[bool],
        reference: Element,
    ) -> Result<(), CombatError> {
        let params = resolve_passive(parameters, refinement)?;
        apply_composition_bonus(inputs, &params, elements, natlan, reference)?;
        Ok(())
    }
}

pub mod chernaya {
    use crate::{
        core::{CombatError, CombatFloat},
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules().values.chernaya_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.chernaya_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules().values.chernaya_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules().values.chernaya_passive_talent_key
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub base_mastery: CombatFloat,
        pub lice_mastery: CombatFloat,
        pub star_crit_hurt: CombatFloat,
        pub duration: CombatFloat,
        pub permanent_crit_dmg: CombatFloat,
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if params.base_mastery.get() < 0.0
            || params.lice_mastery.get() < 0.0
            || params.star_crit_hurt.get() < 0.0
            || params.duration.get() <= 0.0
            || params.permanent_crit_dmg.get() < 0.0
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability() || binding.talent_key != passive_talent_key() {
            return Err(CombatError::Invalid);
        }
        let permanent = row
            .properties
            .iter()
            .find(|p| p.property == crate::profile::keys().fight_prop_critical_hurt.as_str())
            .and_then(|p| p.value)
            .ok_or(CombatError::Invalid)?;
        let resolved = PassiveParams {
            base_mastery: binding
                .parameter(crate::profile::keys().weapon_chernaya_base_mastery.as_str())?,
            lice_mastery: binding
                .parameter(crate::profile::keys().weapon_chernaya_lice_mastery.as_str())?,
            star_crit_hurt: binding.parameter(
                crate::profile::keys()
                    .weapon_chernaya_star_crit_hurt
                    .as_str(),
            )?,
            duration: binding.parameter(
                crate::profile::keys()
                    .weapon_chernaya_mastery_up_duration
                    .as_str(),
            )?,
            permanent_crit_dmg: permanent,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    pub fn apply_permanent_crit_dmg(
        base_crit_dmg: f64,
        params: &PassiveParams,
    ) -> Result<f64, CombatError> {
        validate_params(params)?;
        if !base_crit_dmg.is_finite() || base_crit_dmg < 0.0 {
            return Err(CombatError::Invalid);
        }
        let total = base_crit_dmg + params.permanent_crit_dmg.get();
        if total.is_finite() {
            Ok(total)
        } else {
            Err(CombatError::Invalid)
        }
    }
}

pub mod elegy_for_the_end {
    use crate::{
        core::{CombatError, CombatFloat},
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules().values.elegy_for_the_end_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.elegy_for_the_end_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .elegy_for_the_end_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .elegy_for_the_end_passive_talent_key
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub mastery: CombatFloat,
        pub trigger_cd: CombatFloat,
        pub buff_duration: CombatFloat,
        pub farewell_em: CombatFloat,
        pub farewell_atk: CombatFloat,
        pub lockout_cd: CombatFloat,
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability() || binding.talent_key != passive_talent_key() {
            return Err(CombatError::Invalid);
        }
        let mastery = row
            .properties
            .iter()
            .find(|p| p.property == crate::profile::keys().fight_prop_element_mastery.as_str())
            .and_then(|p| p.value)
            .ok_or(CombatError::Invalid)?;
        let resolved = PassiveParams {
            mastery,
            trigger_cd: binding.parameter(crate::profile::keys().trigger_cd.as_str())?,
            buff_duration: binding.parameter(crate::profile::keys().dura.as_str())?,
            farewell_em: binding.parameter(crate::profile::keys().bow_buff.as_str())?,
            farewell_atk: binding.parameter(crate::profile::keys().common_buff.as_str())?,
            lockout_cd: binding.parameter(crate::profile::keys().cdtime.as_str())?,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if params.mastery.get() < 0.0
            || params.trigger_cd.get() <= 0.0
            || params.buff_duration.get() <= 0.0
            || params.farewell_em.get() < 0.0
            || params.farewell_atk.get() < 0.0
            || params.lockout_cd.get() <= 0.0
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn apply_permanent_mastery(
        base_em: f64,
        params: &PassiveParams,
    ) -> Result<f64, CombatError> {
        validate_params(params)?;
        if !base_em.is_finite() || base_em < 0.0 {
            return Err(CombatError::Invalid);
        }
        let total = base_em + params.mastery.get();
        if total.is_finite() {
            Ok(total)
        } else {
            Err(CombatError::Invalid)
        }
    }
}

pub mod favonius_sword {
    use crate::{
        core::{CombatError, CombatFloat},
        time::{CombatDuration, CombatTime},
    };
    pub fn particles_per_proc() -> u8 {
        crate::profile::rules()
            .values
            .favonius_sword_particles_per_proc
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub rate: CombatFloat,
        pub cd_time: CombatFloat,
    }
    pub fn resolve_particle_passive(
        row: &crate::versions::equipment_parameters::AffixRow,
    ) -> Result<(&str, PassiveParams), CombatError> {
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if !is_particle_crit_ability(&binding.ability) || binding.talent_key != row.open_config {
            return Err(CombatError::Invalid);
        }
        let resolved = PassiveParams {
            rate: binding.parameter(crate::profile::keys().rate.as_str())?,
            cd_time: binding.parameter(crate::profile::keys().cdtime.as_str())?,
        };
        if !(resolved.rate.get() > 0.0 && resolved.rate.get() <= 1.0)
            || resolved.cd_time.get() <= 0.0
        {
            return Err(CombatError::Invalid);
        }
        Ok((&binding.ability, resolved))
    }
    pub fn is_particle_crit_ability(name: &str) -> bool {
        name.starts_with(crate::profile::keys().weapon_prefix.as_str())
            && name.ends_with(
                crate::profile::keys()
                    .suffix_generate_ball_when_critic
                    .as_str(),
            )
    }
    fn validate_rate(params: &PassiveParams) -> Result<(), CombatError> {
        let rate = params.rate.get();
        if !(rate.is_finite() && rate > 0.0 && rate <= 1.0) {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum ProcOutcome {
        Procced {
            particles: u8,
            procced_at: CombatTime,
            next_available: CombatTime,
        },
        BlockedByIcd {
            wait_until: CombatTime,
        },
        RollFailed {
            rate: CombatFloat,
        },
        OffField,
    }
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct FavoniusState {
        last_proc_at: Option<CombatTime>,
        last_event_at: Option<CombatTime>,
    }
    impl FavoniusState {
        fn check_time(&self, at: CombatTime) -> Result<(), CombatError> {
            if let Some(prev) = self.last_event_at
                && at < prev
            {
                return Err(CombatError::Invalid);
            }
            if let Some(prev) = self.last_proc_at
                && at < prev
            {
                return Err(CombatError::Invalid);
            }
            Ok(())
        }
        pub fn on_crit_hit(
            &mut self,
            params: &PassiveParams,
            at: CombatTime,
            on_field: bool,
            rng: &mut crate::damage::crit::CombatRng,
        ) -> Result<ProcOutcome, CombatError> {
            self.check_time(at)?;
            let _ = params.cd_time.duration_micros()?;
            validate_rate(params)?;
            if !on_field {
                self.last_event_at = Some(at);
                return Ok(ProcOutcome::OffField);
            }
            if let Some(prev) = self.last_proc_at {
                let expiry = prev.checked_add(CombatDuration(params.cd_time.duration_micros()?))?;
                if at < expiry {
                    self.last_event_at = Some(at);
                    return Ok(ProcOutcome::BlockedByIcd { wait_until: expiry });
                }
            }
            let roll = rng.unit();
            if !roll.is_finite() {
                return Err(CombatError::Invalid);
            }
            self.apply_valid_roll(params, at, roll)
        }
        fn apply_valid_roll(
            &mut self,
            params: &PassiveParams,
            at: CombatTime,
            roll: f64,
        ) -> Result<ProcOutcome, CombatError> {
            self.last_event_at = Some(at);
            if roll < params.rate.get() {
                self.last_proc_at = Some(at);
                let next_available =
                    at.checked_add(CombatDuration(params.cd_time.duration_micros()?))?;
                Ok(ProcOutcome::Procced {
                    particles: particles_per_proc(),
                    procced_at: at,
                    next_available,
                })
            } else {
                Ok(ProcOutcome::RollFailed { rate: params.rate })
            }
        }
    }
}

pub mod fractured_halo {
    use crate::{
        core::{CombatError, CombatFloat},
        time::{CombatDuration, CombatTime},
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules().values.fractured_halo_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.fractured_halo_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .fractured_halo_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .fractured_halo_passive_talent_key
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub attack_up_ratio: CombatFloat,
        pub attack_up_duration: CombatFloat,
        pub moonshock_damage_up_r: CombatFloat,
        pub moonshock_up_duration: CombatFloat,
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability() || binding.talent_key != passive_talent_key() {
            return Err(CombatError::Invalid);
        }
        let resolved = PassiveParams {
            attack_up_ratio: binding.parameter(crate::profile::keys().attack_up_ratio.as_str())?,
            attack_up_duration: binding
                .parameter(crate::profile::keys().attack_up_duration.as_str())?,
            moonshock_damage_up_r: binding
                .parameter(crate::profile::keys().moon_shock_damage_up_r.as_str())?,
            moonshock_up_duration: binding
                .parameter(crate::profile::keys().moon_shock_up_duration.as_str())?,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if params.attack_up_ratio.get() < 0.0
            || params.attack_up_duration.get() <= 0.0
            || params.moonshock_damage_up_r.get() < 0.0
            || params.moonshock_up_duration.get() <= 0.0
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn is_eligible_shield_kind(shield_kind: &str) -> bool {
        crate::profile::rules()
            .values
            .shield_kinds
            .iter()
            .any(|kind| kind == shield_kind)
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct SkillBurstUseOutcome {
        pub expires_at: CombatTime,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ShieldOutcome {
        Granted { expires_at: CombatTime },
        Inactive,
        Ineligible,
    }
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct PerdixState {
        atk_expires_at: Option<CombatTime>,
        moonshock_expires_at: Option<CombatTime>,
        last_event_at: Option<CombatTime>,
        last_moonshock_at: Option<CombatTime>,
        holder_dead: bool,
    }
    impl PerdixState {
        pub fn new() -> Self {
            Self::default()
        }
        fn check_time(&self, at: CombatTime) -> Result<(), CombatError> {
            if self.last_event_at.is_some_and(|prev| at < prev) {
                return Err(CombatError::Invalid);
            }
            Ok(())
        }
        pub fn is_atk_active_at(
            &self,
            params: &PassiveParams,
            at: CombatTime,
        ) -> Result<bool, CombatError> {
            self.check_time(at)?;
            validate_params(params)?;
            let _ = params.attack_up_duration.duration_micros()?;
            let _ = params.moonshock_up_duration.duration_micros()?;
            Ok(self.atk_expires_at.is_some_and(|exp| at < exp))
        }
        pub fn atk_percent_at(
            &self,
            params: &PassiveParams,
            at: CombatTime,
        ) -> Result<CombatFloat, CombatError> {
            if self.is_atk_active_at(params, at)? {
                Ok(params.attack_up_ratio)
            } else {
                CombatFloat::new(0.0)
            }
        }
        pub fn on_elemental_skill_or_burst_use(
            &mut self,
            params: &PassiveParams,
            at: CombatTime,
        ) -> Result<SkillBurstUseOutcome, CombatError> {
            self.check_time(at)?;
            validate_params(params)?;
            let _ = params.moonshock_up_duration.duration_micros()?;
            let expiry =
                at.checked_add(CombatDuration(params.attack_up_duration.duration_micros()?))?;
            self.atk_expires_at = Some(expiry);
            self.last_event_at = Some(at);
            Ok(SkillBurstUseOutcome { expires_at: expiry })
        }
        pub fn on_shield_created(
            &mut self,
            params: &PassiveParams,
            at: CombatTime,
            shield_kind: &str,
        ) -> Result<ShieldOutcome, CombatError> {
            self.check_time(at)?;
            validate_params(params)?;
            let _ = params.attack_up_duration.duration_micros()?;
            if !self.is_atk_active_at(params, at)? || self.holder_dead {
                return Ok(ShieldOutcome::Inactive);
            }
            if !is_eligible_shield_kind(shield_kind) {
                return Ok(ShieldOutcome::Ineligible);
            }
            let expiry = at.checked_add(CombatDuration(
                params.moonshock_up_duration.duration_micros()?,
            ))?;
            self.moonshock_expires_at = Some(expiry);
            self.last_event_at = Some(at);
            self.last_moonshock_at = Some(at);
            Ok(ShieldOutcome::Granted { expires_at: expiry })
        }
    }
}

pub mod hunters_path {
    use crate::{
        core::{CombatError, CombatFloat, Stat},
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules().values.hunters_path_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.hunters_path_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .hunters_path_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .hunters_path_passive_talent_key
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub base_buff: CombatFloat,
        pub ratio: CombatFloat,
        pub max_count: CombatFloat,
        pub dura: CombatFloat,
        pub cd_time: CombatFloat,
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability() || binding.talent_key != passive_talent_key() {
            return Err(CombatError::Invalid);
        }
        let resolved = PassiveParams {
            base_buff: binding.parameter(crate::profile::keys().base_buff.as_str())?,
            ratio: binding.parameter(crate::profile::keys().ratio.as_str())?,
            max_count: binding.parameter(crate::profile::keys().max_count.as_str())?,
            dura: binding.parameter(crate::profile::keys().dura.as_str())?,
            cd_time: binding.parameter(crate::profile::keys().cdtime.as_str())?,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if params.base_buff.get() < 0.0
            || params.ratio.get() < 0.0
            || params.max_count.get() <= 0.0
            || params.dura.get() <= 0.0
            || params.cd_time.get() <= 0.0
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn permanent_elemental_dmg_bonus_stats() -> Vec<Stat> {
        crate::profile::rules()
            .values
            .elements
            .iter()
            .map(|&element| Stat::DamageBonus(element))
            .collect()
    }
    pub fn apply_permanent_elemental_dmg_bonus(
        base: f64,
        params: &PassiveParams,
    ) -> Result<f64, CombatError> {
        validate_params(params)?;
        if !base.is_finite() || base < 0.0 {
            return Err(CombatError::Invalid);
        }
        let total = base + params.base_buff.get();
        if !total.is_finite() {
            return Err(CombatError::Invalid);
        }
        Ok(total)
    }
}

pub mod hymn_of_the_maelstrom {
    use crate::{
        core::{CombatError, CombatFloat},
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules()
            .values
            .hymn_of_the_maelstrom_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules()
            .values
            .hymn_of_the_maelstrom_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .hymn_of_the_maelstrom_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .hymn_of_the_maelstrom_passive_talent_key
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub max_hp_ratio: CombatFloat,
        pub min_hp: CombatFloat,
        pub attack_ratio_per_kilo: CombatFloat,
        pub attack_ratio_max: CombatFloat,
        pub duration: CombatFloat,
        pub max_stack: CombatFloat,
        pub strong_duration: CombatFloat,
        pub strong_ratio: CombatFloat,
        pub healing_bonus: CombatFloat,
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if params.max_hp_ratio.get() < 0.0
            || params.min_hp.get() < 0.0
            || params.attack_ratio_per_kilo.get() < 0.0
            || params.attack_ratio_max.get() < 0.0
            || params.duration.get() <= 0.0
            || params.max_stack.get() <= 0.0
            || params.strong_duration.get() <= 0.0
            || params.strong_ratio.get() < 0.0
            || params.healing_bonus.get() < 0.0
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability() || binding.talent_key != passive_talent_key() {
            return Err(CombatError::Invalid);
        }
        let healing = row
            .properties
            .iter()
            .find(|p| p.property == crate::profile::keys().fight_prop_heal_add.as_str())
            .and_then(|p| p.value)
            .ok_or(CombatError::Invalid)?;
        let resolved = PassiveParams {
            max_hp_ratio: binding
                .parameter(crate::profile::keys().weapon_bludnye_max_hpratio.as_str())?,
            min_hp: binding.parameter(crate::profile::keys().weapon_bludnye_min_hp.as_str())?,
            attack_ratio_per_kilo: binding.parameter(
                crate::profile::keys()
                    .weapon_bludnye_attack_ratio_perkilo
                    .as_str(),
            )?,
            attack_ratio_max: binding.parameter(
                crate::profile::keys()
                    .weapon_bludnye_attack_ratio_max_value
                    .as_str(),
            )?,
            duration: binding.parameter(crate::profile::keys().weapon_bludnye_duration.as_str())?,
            max_stack: binding.parameter(
                crate::profile::keys()
                    .weapon_bludnye_max_stack_count
                    .as_str(),
            )?,
            strong_duration: binding.parameter(
                crate::profile::keys()
                    .weapon_bludnye_strong_duration
                    .as_str(),
            )?,
            strong_ratio: binding
                .parameter(crate::profile::keys().weapon_bludnye_strong_ratio.as_str())?,
            healing_bonus: healing,
        };
        validate_params(&resolved)?;
        if (resolved.healing_bonus.get() - resolved.max_hp_ratio.get()).abs() > 1e-12 {
            return Err(CombatError::Invalid);
        }
        Ok(resolved)
    }
    pub fn apply_healing_bonus(base: f64, params: &PassiveParams) -> Result<f64, CombatError> {
        validate_params(params)?;
        if !base.is_finite() || base < 0.0 {
            return Err(CombatError::Invalid);
        }
        let total = base + params.healing_bonus.get();
        if total.is_finite() {
            Ok(total)
        } else {
            Err(CombatError::Invalid)
        }
    }
}

pub mod jade_vista {
    use crate::{
        core::{CombatError, CombatFloat, Element, Stat, StatValue},
        damage::inputs::DamageInputs,
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules().values.jade_vista_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.jade_vista_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules().values.jade_vista_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules().values.jade_vista_passive_talent_key
    }
    pub fn passive_talent_source() -> &'static str {
        &crate::profile::rules()
            .values
            .amos_bow_passive_talent_source
    }
    pub fn attack_ratio_special() -> &'static str {
        &crate::profile::rules()
            .values
            .jade_vista_attack_ratio_special
    }
    pub fn mastery_up_special() -> &'static str {
        &crate::profile::rules().values.jade_vista_mastery_up_special
    }
    pub fn max_stacks() -> u8 {
        crate::profile::rules().values.jade_vista_max_stacks
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub attack_ratio: CombatFloat,
        pub mastery_up: CombatFloat,
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability()
            || binding.talent_key != passive_talent_key()
            || binding.talent_source != passive_talent_source()
        {
            return Err(CombatError::Invalid);
        }
        let resolved = PassiveParams {
            attack_ratio: binding.parameter(attack_ratio_special())?,
            mastery_up: binding.parameter(mastery_up_special())?,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if params.attack_ratio.get() < 0.0 || params.mastery_up.get() < 0.0 {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn same_element_other_count(
        elements: &[Option<Element>],
        reference: Element,
    ) -> Result<u8, CombatError> {
        if elements.len() > crate::profile::rules().values.party_capacity {
            return Err(CombatError::Invalid);
        }
        let same_including_wielder = elements
            .iter()
            .filter(|element| **element == Some(reference))
            .count() as u8;
        if same_including_wielder == 0 {
            return Err(CombatError::Invalid);
        }
        Ok(same_including_wielder - 1)
    }
    pub fn different_element_other_count(
        elements: &[Option<Element>],
        reference: Element,
    ) -> Result<u8, CombatError> {
        if elements.len() > crate::profile::rules().values.party_capacity {
            return Err(CombatError::Invalid);
        }
        Ok(elements
            .iter()
            .filter(|element| matches!(element, Some(element) if *element != reference))
            .count() as u8)
    }
    pub fn mastery_addition_at(
        params: &PassiveParams,
        same_members: u8,
    ) -> Result<CombatFloat, CombatError> {
        validate_params(params)?;
        CombatFloat::new(params.mastery_up.get() * f64::from(same_members))
    }
    pub fn atk_ratio_at(
        params: &PassiveParams,
        different_members: u8,
    ) -> Result<CombatFloat, CombatError> {
        validate_params(params)?;
        CombatFloat::new(params.attack_ratio.get() * f64::from(different_members))
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct CompositionBonus {
        pub same_members: u8,
        pub different_members: u8,
        pub total_stacks: u8,
        pub mastery_addition: CombatFloat,
        pub atk_ratio: CombatFloat,
    }
    pub fn composition_bonus(
        params: &PassiveParams,
        elements: &[Option<Element>],
        reference: Element,
    ) -> Result<CompositionBonus, CombatError> {
        validate_params(params)?;
        let same = same_element_other_count(elements, reference)?;
        let different = different_element_other_count(elements, reference)?;
        let total_stacks = same.checked_add(different).ok_or(CombatError::Invalid)?;
        if total_stacks > max_stacks() {
            return Err(CombatError::Invalid);
        }
        Ok(CompositionBonus {
            same_members: same,
            different_members: different,
            total_stacks,
            mastery_addition: mastery_addition_at(params, same)?,
            atk_ratio: atk_ratio_at(params, different)?,
        })
    }
    fn add_stat_row(inputs: &mut DamageInputs, stat: Stat, value: f64) -> Result<(), CombatError> {
        if !value.is_finite() {
            return Err(CombatError::NonFinite);
        }
        if let Some(row) = inputs
            .attacker_stats
            .iter_mut()
            .find(|row| row.stat == stat)
        {
            row.value = CombatFloat::new(row.value.get() + value)?;
        } else {
            inputs.attacker_stats.push(StatValue {
                stat,
                value: CombatFloat::new(value)?,
            });
        }
        Ok(())
    }
    pub fn apply_composition_bonus(
        inputs: &mut DamageInputs,
        params: &PassiveParams,
        elements: &[Option<Element>],
        reference: Element,
    ) -> Result<CompositionBonus, CombatError> {
        inputs.validate()?;
        let bonus = composition_bonus(params, elements, reference)?;
        if bonus.mastery_addition.get() != 0.0 {
            add_stat_row(inputs, Stat::ElementalMastery, bonus.mastery_addition.get())?;
        }
        if bonus.atk_ratio.get() != 0.0 {
            let base_atk = inputs
                .attacker_stats
                .iter()
                .find(|row| row.stat == Stat::BaseAtk)
                .map(|row| row.value.get())
                .ok_or(CombatError::MissingStat(Stat::BaseAtk))?;
            add_stat_row(inputs, Stat::Atk, base_atk * bonus.atk_ratio.get())?;
        }
        inputs.validate()?;
        Ok(bonus)
    }
    pub fn apply_composition_bonus_with_refinement(
        inputs: &mut DamageInputs,
        parameters: &EquipmentParameters,
        refinement: u8,
        elements: &[Option<Element>],
        reference: Element,
    ) -> Result<(), CombatError> {
        let params = resolve_passive(parameters, refinement)?;
        apply_composition_bonus(inputs, &params, elements, reference)?;
        Ok(())
    }
}

pub mod polar_star {
    use crate::{
        core::{CombatError, CombatFloat, Stat},
        time::CombatTime,
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules().values.polar_star_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.polar_star_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules().values.polar_star_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules().values.polar_star_passive_talent_key
    }
    pub fn skill_burst_dmg_special() -> &'static str {
        &crate::profile::rules()
            .values
            .polar_star_skill_burst_dmg_special
    }
    pub fn duration_special() -> &'static str {
        &crate::profile::rules().values.polar_star_duration_special
    }
    #[derive(Debug, Clone, PartialEq)]
    pub struct PassiveParams {
        pub passive_rate: CombatFloat,
        pub duration: CombatFloat,
        pub rates: Vec<CombatFloat>,
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability() || binding.talent_key != passive_talent_key() {
            return Err(CombatError::Invalid);
        }
        let resolved = PassiveParams {
            passive_rate: binding.parameter(skill_burst_dmg_special())?,
            duration: binding.parameter(duration_special())?,
            rates: crate::profile::rules()
                .values
                .polar_star_rates
                .iter()
                .map(|key| binding.parameter(key))
                .collect::<Result<_, _>>()?,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if params.passive_rate.get() < 0.0
            || params.duration.get() <= 0.0
            || params.rates.is_empty()
            || params.rates.iter().any(|rate| rate.get() < 0.)
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn atk_ratio_for_stacks(params: &PassiveParams, stacks: u8) -> CombatFloat {
        stacks
            .checked_sub(1)
            .and_then(|idx| params.rates.get(usize::from(idx)))
            .copied()
            .unwrap_or(CombatFloat::ZERO)
    }
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct PolarStarState {
        expiries: Vec<Option<CombatTime>>,
        last_touched: Option<CombatTime>,
    }
    impl PolarStarState {
        pub fn stack_count_at(
            &self,
            params: &PassiveParams,
            at: CombatTime,
        ) -> Result<u8, CombatError> {
            validate_params(params)?;
            if let Some(prev) = self.last_touched
                && at < prev
            {
                return Err(CombatError::Invalid);
            }
            Ok(self.expiries.iter().flatten().filter(|e| at < **e).count() as u8)
        }
        pub fn atk_percent_at(
            &self,
            params: &PassiveParams,
            at: CombatTime,
        ) -> Result<CombatFloat, CombatError> {
            let stacks = self.stack_count_at(params, at)?;
            Ok(atk_ratio_for_stacks(params, stacks))
        }
    }
    pub fn permanent_skill_burst_dmg_bonus_stats() -> Vec<Stat> {
        vec![
            Stat::AttackDamageBonus(crate::core::DamageType::ElementalSkill),
            Stat::AttackDamageBonus(crate::core::DamageType::ElementalBurst),
        ]
    }
    pub fn apply_permanent_skill_burst_dmg_bonus(
        base: f64,
        params: &PassiveParams,
    ) -> Result<f64, CombatError> {
        validate_params(params)?;
        if !base.is_finite() || base < 0.0 {
            return Err(CombatError::Invalid);
        }
        let total = base + params.passive_rate.get();
        if !total.is_finite() {
            return Err(CombatError::Invalid);
        }
        Ok(total)
    }
}

pub mod skyward_harp {
    use crate::{
        core::{CombatError, CombatFloat},
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules().values.skyward_harp_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.skyward_harp_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .skyward_harp_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .skyward_harp_passive_talent_key
    }
    pub fn affix_permanent_prop() -> &'static str {
        &crate::profile::rules()
            .values
            .skyward_harp_affix_permanent_prop
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub crit_dmg: CombatFloat,
        pub proc_chance: CombatFloat,
        pub proc_damage: CombatFloat,
        pub cd_time: CombatFloat,
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability() || binding.talent_key != passive_talent_key() {
            return Err(CombatError::Invalid);
        }
        let permanent = row
            .properties
            .iter()
            .find(|p| p.property == affix_permanent_prop())
            .and_then(|p| p.value)
            .ok_or(CombatError::Invalid)?;
        let resolved = PassiveParams {
            crit_dmg: permanent,
            proc_chance: binding.parameter(crate::profile::keys().range_attack_chance.as_str())?,
            proc_damage: binding.parameter(crate::profile::keys().damage.as_str())?,
            cd_time: binding.parameter(crate::profile::keys().cdtime.as_str())?,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if params.crit_dmg.get() < 0.0
            || !(params.proc_chance.get() > 0.0 && params.proc_chance.get() <= 1.0)
            || params.proc_damage.get() <= 0.0
            || params.cd_time.get() <= 0.0
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn apply_permanent_crit_dmg(
        base_crit_dmg: f64,
        params: &PassiveParams,
    ) -> Result<f64, CombatError> {
        validate_params(params)?;
        if !base_crit_dmg.is_finite() || base_crit_dmg < 0.0 {
            return Err(CombatError::Invalid);
        }
        let total = base_crit_dmg + params.crit_dmg.get();
        if total.is_finite() {
            Ok(total)
        } else {
            Err(CombatError::Invalid)
        }
    }
}

pub mod starcallers_watch {
    use crate::{
        core::{CombatError, CombatFloat},
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules().values.starcallers_watch_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.starcallers_watch_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .starcallers_watch_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .starcallers_watch_passive_talent_key
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub mastery: CombatFloat,
        pub damage_up_ratio: CombatFloat,
        pub buff_duration: CombatFloat,
        pub buff_cd: CombatFloat,
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability() || binding.talent_key != passive_talent_key() {
            return Err(CombatError::Invalid);
        }
        let mastery = row
            .properties
            .iter()
            .find(|p| p.property == crate::profile::keys().fight_prop_element_mastery.as_str())
            .and_then(|p| p.value)
            .ok_or(CombatError::Invalid)?;
        let resolved = PassiveParams {
            mastery,
            damage_up_ratio: binding.parameter(crate::profile::keys().damage_up_ratio.as_str())?,
            buff_duration: binding.parameter(crate::profile::keys().duration_lower.as_str())?,
            buff_cd: binding.parameter(crate::profile::keys().buff_cd.as_str())?,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        if params.mastery.get() < 0.0
            || params.damage_up_ratio.get() < 0.0
            || params.buff_duration.get() <= 0.0
            || params.buff_cd.get() <= 0.0
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn apply_permanent_mastery(
        base_em: f64,
        params: &PassiveParams,
    ) -> Result<f64, CombatError> {
        validate_params(params)?;
        if !base_em.is_finite() || base_em < 0.0 {
            return Err(CombatError::Invalid);
        }
        let total = base_em + params.mastery.get();
        if total.is_finite() {
            Ok(total)
        } else {
            Err(CombatError::Invalid)
        }
    }
}

pub mod the_first_great_magic {
    use crate::{
        core::{CombatError, CombatFloat, DamageType, Element, Stat, StatValue},
        damage::inputs::DamageInputs,
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules()
            .values
            .the_first_great_magic_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules()
            .values
            .the_first_great_magic_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .the_first_great_magic_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .the_first_great_magic_passive_talent_key
    }
    pub fn tier_cap() -> u8 {
        crate::profile::rules()
            .values
            .the_first_great_magic_tier_cap
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub damage_up: CombatFloat,
        pub same_buff_1: CombatFloat,
        pub same_buff_2: CombatFloat,
        pub same_buff_3: CombatFloat,
        pub diff_buff_1: CombatFloat,
        pub diff_buff_2: CombatFloat,
        pub diff_buff_3: CombatFloat,
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability() || binding.talent_key != passive_talent_key() {
            return Err(CombatError::Invalid);
        }
        let resolved = PassiveParams {
            damage_up: binding.parameter(crate::profile::keys().damage_up.as_str())?,
            same_buff_1: binding.parameter(crate::profile::keys().same_buff1.as_str())?,
            same_buff_2: binding.parameter(crate::profile::keys().same_buff2.as_str())?,
            same_buff_3: binding.parameter(crate::profile::keys().same_buff3.as_str())?,
            diff_buff_1: binding.parameter(crate::profile::keys().diff_buff1.as_str())?,
            diff_buff_2: binding.parameter(crate::profile::keys().diff_buff2.as_str())?,
            diff_buff_3: binding.parameter(crate::profile::keys().diff_buff3.as_str())?,
        };
        validate_params(&resolved)?;
        Ok(resolved)
    }
    fn validate_params(params: &PassiveParams) -> Result<(), CombatError> {
        let amounts = [
            params.damage_up.get(),
            params.same_buff_1.get(),
            params.same_buff_2.get(),
            params.same_buff_3.get(),
            params.diff_buff_1.get(),
            params.diff_buff_2.get(),
            params.diff_buff_3.get(),
        ];
        if amounts.iter().any(|v| !v.is_finite() || *v < 0.0) {
            return Err(CombatError::Invalid);
        }
        if params.same_buff_1.get() > params.same_buff_2.get()
            || params.same_buff_2.get() > params.same_buff_3.get()
            || params.diff_buff_1.get() > params.diff_buff_2.get()
            || params.diff_buff_2.get() > params.diff_buff_3.get()
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn tier_of(count: u8) -> u8 {
        if count > tier_cap() {
            tier_cap()
        } else {
            count
        }
    }
    pub fn same_element_count(
        elements: &[Option<Element>],
        reference: Element,
    ) -> Result<u8, CombatError> {
        if elements.len() > crate::profile::rules().values.party_capacity {
            return Err(CombatError::Invalid);
        }
        Ok(elements
            .iter()
            .filter(|element| **element == Some(reference))
            .count() as u8)
    }
    pub fn different_element_count(
        elements: &[Option<Element>],
        reference: Element,
    ) -> Result<u8, CombatError> {
        if elements.len() > crate::profile::rules().values.party_capacity {
            return Err(CombatError::Invalid);
        }
        Ok(elements
            .iter()
            .filter(|element| matches!(element, Some(element) if *element != reference))
            .count() as u8)
    }
    pub fn attack_ratio_for(
        params: &PassiveParams,
        same_count: u8,
    ) -> Result<CombatFloat, CombatError> {
        validate_params(params)?;
        let ratio = match tier_of(same_count) {
            0 => 0.0,
            1 => params.same_buff_1.get(),
            2 => params.same_buff_2.get(),
            3 => params.same_buff_3.get(),
            _ => unreachable!(),
        };
        CombatFloat::new(ratio)
    }
    pub fn movement_speed_for(
        params: &PassiveParams,
        diff_count: u8,
    ) -> Result<CombatFloat, CombatError> {
        validate_params(params)?;
        let ratio = match tier_of(diff_count) {
            0 => 0.0,
            1 => params.diff_buff_1.get(),
            2 => params.diff_buff_2.get(),
            3 => params.diff_buff_3.get(),
            _ => unreachable!(),
        };
        CombatFloat::new(ratio)
    }
    pub fn permanent_charged_attack_dmg_bonus_stat() -> Vec<Stat> {
        vec![Stat::AttackDamageBonus(DamageType::Charged)]
    }
    pub fn apply_permanent_charged_attack_dmg_bonus(
        base: f64,
        params: &PassiveParams,
    ) -> Result<f64, CombatError> {
        validate_params(params)?;
        if !base.is_finite() || base < 0.0 {
            return Err(CombatError::Invalid);
        }
        let total = base + params.damage_up.get();
        if !total.is_finite() {
            return Err(CombatError::Invalid);
        }
        Ok(total)
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct CompositionBonus {
        pub same_members: u8,
        pub different_members: u8,
        pub atk_ratio: CombatFloat,
        pub movement_speed: CombatFloat,
    }
    pub fn composition_bonus(
        params: &PassiveParams,
        elements: &[Option<Element>],
        reference: Element,
    ) -> Result<CompositionBonus, CombatError> {
        validate_params(params)?;
        let same = same_element_count(elements, reference)?;
        let different = different_element_count(elements, reference)?;
        Ok(CompositionBonus {
            same_members: same,
            different_members: different,
            atk_ratio: attack_ratio_for(params, same)?,
            movement_speed: movement_speed_for(params, different)?,
        })
    }
    fn add_stat_row(inputs: &mut DamageInputs, stat: Stat, value: f64) -> Result<(), CombatError> {
        if !value.is_finite() {
            return Err(CombatError::NonFinite);
        }
        if let Some(row) = inputs
            .attacker_stats
            .iter_mut()
            .find(|row| row.stat == stat)
        {
            row.value = CombatFloat::new(row.value.get() + value)?;
        } else {
            inputs.attacker_stats.push(StatValue {
                stat,
                value: CombatFloat::new(value)?,
            });
        }
        Ok(())
    }
    pub fn apply_composition_bonus(
        inputs: &mut DamageInputs,
        params: &PassiveParams,
        elements: &[Option<Element>],
        reference: Element,
    ) -> Result<CompositionBonus, CombatError> {
        inputs.validate()?;
        let bonus = composition_bonus(params, elements, reference)?;
        if bonus.atk_ratio.get() != 0.0 {
            let base_atk = inputs
                .attacker_stats
                .iter()
                .find(|row| row.stat == Stat::BaseAtk)
                .map(|row| row.value.get())
                .ok_or(CombatError::MissingStat(Stat::BaseAtk))?;
            add_stat_row(inputs, Stat::Atk, base_atk * bonus.atk_ratio.get())?;
        }
        if bonus.movement_speed.get() != 0.0 {
            add_stat_row(inputs, Stat::MovementSpeed, bonus.movement_speed.get())?;
        }
        inputs.validate()?;
        Ok(bonus)
    }
    pub fn apply_composition_bonus_with_refinement(
        inputs: &mut DamageInputs,
        parameters: &EquipmentParameters,
        refinement: u8,
        elements: &[Option<Element>],
        reference: Element,
    ) -> Result<(), CombatError> {
        let params = resolve_passive(parameters, refinement)?;
        apply_composition_bonus(inputs, &params, elements, reference)?;
        Ok(())
    }
}

pub mod thrilling_tales {
    use crate::{
        core::{CombatError, CombatFloat},
        time::{CombatDuration, CombatTime},
        versions::equipment_parameters::EquipmentParameters,
    };
    pub fn weapon_id() -> u32 {
        crate::profile::rules().values.thrilling_tales_weapon_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.thrilling_tales_affix_id
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .thrilling_tales_passive_talent_key
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .thrilling_tales_passive_talent_key
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PassiveParams {
        pub attack_up: CombatFloat,
        pub duration: CombatFloat,
        pub cd_time: CombatFloat,
    }
    pub fn resolve_passive(
        params: &EquipmentParameters,
        refinement: u8,
    ) -> Result<PassiveParams, CombatError> {
        let row = params.refined_affix(affix_id(), refinement)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if binding.ability != passive_ability() || binding.talent_key != passive_talent_key() {
            return Err(CombatError::Invalid);
        }
        let resolved = PassiveParams {
            attack_up: binding.parameter(crate::profile::keys().attack_up.as_str())?,
            duration: binding.parameter(crate::profile::keys().time.as_str())?,
            cd_time: binding.parameter(crate::profile::keys().cdtime.as_str())?,
        };
        if resolved.attack_up.get() < 0.0
            || resolved.duration.get() <= 0.0
            || resolved.cd_time.get() <= 0.0
        {
            return Err(CombatError::Invalid);
        }
        if row
            .parameters
            .iter()
            .skip(3)
            .any(|raw| !raw.get().is_finite())
        {
            return Err(CombatError::Invalid);
        }
        Ok(resolved)
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum SwitchOutcome {
        Granted { expires_at: CombatTime },
        OnCooldown,
        NoRefresh,
    }
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct ThrillingTalesState {
        buff_expires_at: Option<CombatTime>,
        last_grant_at: Option<CombatTime>,
        last_event_at: Option<CombatTime>,
    }
    impl ThrillingTalesState {
        pub fn new() -> Self {
            Self::default()
        }
        fn check_time(&self, at: CombatTime) -> Result<(), CombatError> {
            if let Some(prev) = self.last_event_at
                && at < prev
            {
                return Err(CombatError::Invalid);
            }
            Ok(())
        }
        pub fn is_active_at(
            &self,
            params: &PassiveParams,
            at: CombatTime,
        ) -> Result<bool, CombatError> {
            self.check_time(at)?;
            let _ = params.duration.duration_micros()?;
            let _ = params.cd_time.duration_micros()?;
            Ok(self.buff_expires_at.is_some_and(|exp| at < exp))
        }
        pub fn atk_percent_at(
            &self,
            params: &PassiveParams,
            at: CombatTime,
        ) -> Result<CombatFloat, CombatError> {
            if self.is_active_at(params, at)? {
                Ok(params.attack_up)
            } else {
                CombatFloat::new(0.0)
            }
        }
        pub fn on_character_switch(
            &mut self,
            params: &PassiveParams,
            at: CombatTime,
        ) -> Result<SwitchOutcome, CombatError> {
            self.check_time(at)?;
            let _ = params.duration.duration_micros()?;
            if let Some(prev) = self.last_grant_at
                && at.0 - prev.0 < params.cd_time.duration_micros()?
            {
                return Ok(SwitchOutcome::OnCooldown);
            }
            if self.is_active_at(params, at)? {
                return Ok(SwitchOutcome::NoRefresh);
            }
            let expiry = at.checked_add(CombatDuration(params.duration.duration_micros()?))?;
            self.buff_expires_at = Some(expiry);
            self.last_grant_at = Some(at);
            self.last_event_at = Some(at);
            Ok(SwitchOutcome::Granted { expires_at: expiry })
        }
    }
}

use crate::{
    core::{CombatError, CombatFloat, Element, Stat},
    damage::inputs::DamageInputs,
    versions::equipment_parameters::EquipmentParameters,
};
type PermanentStatResolver = fn(&EquipmentParameters, u8, f64) -> Result<f64, CombatError>;
type PermanentStatSelection = (Vec<Stat>, PermanentStatResolver);
pub struct PermanentStatEffect {
    pub stats: Vec<Stat>,
    resolve: PermanentStatResolver,
}
impl PermanentStatEffect {
    pub fn apply(
        &self,
        inputs: &mut DamageInputs,
        parameters: &EquipmentParameters,
        refinement: u8,
    ) -> Result<(), CombatError> {
        if self.stats.is_empty() {
            return Err(CombatError::Invalid);
        }
        for stat in &self.stats {
            let row = inputs
                .attacker_stats
                .iter_mut()
                .find(|row| row.stat == *stat)
                .ok_or(CombatError::MissingStat(*stat))?;
            row.value = CombatFloat::new((self.resolve)(parameters, refinement, row.value.get())?)?;
        }
        Ok(())
    }
}
pub fn permanent_stat_effect(weapon: u32) -> Option<PermanentStatEffect> {
    let (stats, resolve): PermanentStatSelection = match weapon {
        _ if weapon == chernaya::weapon_id() => {
            (vec![Stat::CritDmg], |parameters, refinement, base| {
                chernaya::apply_permanent_crit_dmg(
                    base,
                    &chernaya::resolve_passive(parameters, refinement)?,
                )
            })
        }
        _ if weapon == hymn_of_the_maelstrom::weapon_id() => {
            (vec![Stat::HealingBonus], |parameters, refinement, base| {
                hymn_of_the_maelstrom::apply_healing_bonus(
                    base,
                    &hymn_of_the_maelstrom::resolve_passive(parameters, refinement)?,
                )
            })
        }
        _ if weapon == starcallers_watch::weapon_id() => (
            vec![Stat::ElementalMastery],
            |parameters, refinement, base| {
                starcallers_watch::apply_permanent_mastery(
                    base,
                    &starcallers_watch::resolve_passive(parameters, refinement)?,
                )
            },
        ),
        _ if weapon == elegy_for_the_end::weapon_id() => (
            vec![Stat::ElementalMastery],
            |parameters, refinement, base| {
                elegy_for_the_end::apply_permanent_mastery(
                    base,
                    &elegy_for_the_end::resolve_passive(parameters, refinement)?,
                )
            },
        ),
        _ if weapon == skyward_harp::weapon_id() => {
            (vec![Stat::CritDmg], |parameters, refinement, base| {
                skyward_harp::apply_permanent_crit_dmg(
                    base,
                    &skyward_harp::resolve_passive(parameters, refinement)?,
                )
            })
        }
        _ if weapon == hunters_path::weapon_id() => (
            hunters_path::permanent_elemental_dmg_bonus_stats(),
            |parameters, refinement, base| {
                hunters_path::apply_permanent_elemental_dmg_bonus(
                    base,
                    &hunters_path::resolve_passive(parameters, refinement)?,
                )
            },
        ),
        _ if weapon == polar_star::weapon_id() => (
            polar_star::permanent_skill_burst_dmg_bonus_stats(),
            |parameters, refinement, base| {
                polar_star::apply_permanent_skill_burst_dmg_bonus(
                    base,
                    &polar_star::resolve_passive(parameters, refinement)?,
                )
            },
        ),
        _ if weapon == the_first_great_magic::weapon_id() => (
            the_first_great_magic::permanent_charged_attack_dmg_bonus_stat(),
            |parameters, refinement, base| {
                the_first_great_magic::apply_permanent_charged_attack_dmg_bonus(
                    base,
                    &the_first_great_magic::resolve_passive(parameters, refinement)?,
                )
            },
        ),
        _ if weapon == amos_bow::weapon_id() => (
            amos_bow::permanent_normal_charged_dmg_bonus_stats(),
            |parameters, refinement, base| {
                amos_bow::apply_permanent_normal_charged_dmg_bonus(
                    base,
                    &amos_bow::resolve_passive(parameters, refinement)?,
                )
            },
        ),
        _ if weapon == breezeborne_refrain::weapon_id() => (
            vec![Stat::EnergyRecharge],
            |parameters, refinement, base| {
                breezeborne_refrain::apply_permanent_energy_recharge(
                    base,
                    &breezeborne_refrain::resolve_passive(parameters, refinement)?,
                )
            },
        ),
        _ => return None,
    };
    Some(PermanentStatEffect { stats, resolve })
}
pub type TeamCompositionStatApplier = fn(
    &mut DamageInputs,
    &EquipmentParameters,
    u8,
    &[Option<Element>],
    Element,
) -> Result<(), CombatError>;
pub fn team_composition_stat_effect(weapon: u32) -> Option<TeamCompositionStatApplier> {
    match weapon {
        _ if weapon == the_first_great_magic::weapon_id() => {
            Some(the_first_great_magic::apply_composition_bonus_with_refinement)
        }
        _ if weapon == astral_vultures_crimson_plumage::weapon_id() => {
            Some(astral_vultures_crimson_plumage::apply_composition_bonus_with_refinement)
        }
        _ if weapon == jade_vista::weapon_id() => {
            Some(jade_vista::apply_composition_bonus_with_refinement)
        }
        _ => None,
    }
}
pub type OriginAwareCompositionStatApplier = fn(
    &mut DamageInputs,
    &EquipmentParameters,
    u8,
    &[Option<Element>],
    &[bool],
    Element,
) -> Result<(), CombatError>;
pub fn origin_aware_composition_stat_effect(
    weapon: u32,
) -> Option<OriginAwareCompositionStatApplier> {
    match weapon {
        _ if weapon == chain_breaker::weapon_id() => {
            Some(chain_breaker::apply_composition_bonus_with_refinement)
        }
        _ => None,
    }
}
