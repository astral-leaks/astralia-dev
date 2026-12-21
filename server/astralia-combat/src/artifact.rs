pub mod defenders_will {
    use crate::{
        core::*,
        versions::equipment_parameters::{AffixRow, EquipmentParameters, SetRow},
    };
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeSet;
    pub fn set_id() -> u32 {
        crate::profile::rules().values.defenders_will_set_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.defenders_will_affix_id
    }
    pub fn passive_open_config() -> &'static str {
        &crate::profile::rules()
            .values
            .defenders_will_passive_open_config
    }
    pub fn passive_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .defenders_will_passive_open_config
    }
    pub fn passive_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .defenders_will_passive_open_config
    }
    pub fn passive_talent_source() -> &'static str {
        &crate::profile::rules()
            .values
            .defenders_will_passive_talent_source
    }
    pub fn four_piece_poll_interval_secs() -> f64 {
        crate::profile::rules()
            .values
            .defenders_will_four_piece_poll_interval_secs
    }
    pub fn set_row(
        params: &crate::versions::equipment_parameters::EquipmentParameters,
    ) -> Result<&SetRow, CombatError> {
        params
            .sets
            .iter()
            .find(|s| s.id == set_id())
            .ok_or_else(|| CombatError::Unsupported)
    }
    pub fn validate_set_row(row: &SetRow) -> Result<(), CombatError> {
        if row.id != set_id()
            || row.affix != Some(affix_id())
            || row.thresholds.is_empty()
            || row.thresholds.windows(2).any(|w| w[0] >= w[1])
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn affix_row(
        params: &crate::versions::equipment_parameters::EquipmentParameters,
        level: u8,
    ) -> Result<&AffixRow, CombatError> {
        if level > 1 {
            return Err(CombatError::Invalid);
        }
        validate_set_row(set_row(params)?)?;
        params.affix(affix_id(), level)
    }
    fn ensure_no_decoded_contracts(row: &AffixRow) -> Result<(), CombatError> {
        if row.tag_bonus.is_some()
            || row.skill_buff.is_some()
            || row.killing_buff.is_some()
            || row.reaction_buff.is_some()
            || row.predicate_buff.is_some()
            || row.global_value_buff.is_some()
            || row.modify_damage_buff.is_some()
            || row.modify_damage_modifier_buff.is_some()
            || row.relay_consumer_buff.is_some()
            || row.low_hp_gate_buff.is_some()
            || row.hp_event_buff.is_some()
            || row.shield_branch_buff.is_some()
            || row.modifier_presence_buff.is_some()
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct FourPieceParams {
        pub resist_up: CombatFloat,
        pub poll_interval: CombatFloat,
        pub version: String,
    }
    pub fn resolve_4pc(params: &EquipmentParameters) -> Result<FourPieceParams, CombatError> {
        let row = affix_row(params, 1)?;
        if row.open_config != passive_open_config() {
            return Err(CombatError::Invalid);
        }
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        ensure_no_decoded_contracts(row)?;
        if binding.ability != passive_ability()
            || binding.talent_key != passive_talent_key()
            || binding.talent_source != passive_talent_source()
            || binding.parameters.len() != 1
        {
            return Err(CombatError::Invalid);
        }
        let bound = &binding.parameters[0];
        if bound.special != crate::profile::keys().resist_up.as_str() {
            return Err(CombatError::Invalid);
        }
        for property in &row.properties {
            if property.property != crate::profile::keys().fight_prop_none.as_str() {
                return Err(CombatError::Invalid);
            }
        }
        let resist_up = bound.value;
        let resolved = FourPieceParams {
            resist_up,
            poll_interval: CombatFloat::new(four_piece_poll_interval_secs())?,
            version: params.source_version.clone(),
        };
        if resolved.resist_up.get() <= 0.0
            || resolved.poll_interval.get() <= 0.0
            || resolved.version.trim().is_empty()
        {
            return Err(CombatError::Invalid);
        }
        Ok(resolved)
    }
    pub fn project_resistances(
        stats: &[StatValue],
        elements: &BTreeSet<Element>,
        resist_up: CombatFloat,
    ) -> Result<Vec<StatValue>, CombatError> {
        if !resist_up.get().is_finite() || resist_up.get() <= 0.0 {
            return Err(CombatError::Invalid);
        }
        for element in elements {
            if *element == Element::Physical {
                return Err(CombatError::Invalid);
            }
        }
        let mut result = stats.to_vec();
        let mut seen = BTreeSet::new();
        for row in &result {
            if !seen.insert(row.stat) {
                return Err(CombatError::Invalid);
            }
        }
        for element in elements {
            let stat = Stat::Resistance(*element);
            if let Some(row) = result.iter_mut().find(|row| row.stat == stat) {
                row.value = CombatFloat::new(row.value.get() + resist_up.get())?;
            } else {
                result.push(StatValue {
                    stat,
                    value: resist_up,
                });
            }
        }
        Ok(result)
    }
}

pub mod exile {
    use crate::{
        core::*,
        time::{CombatDuration, CombatTime},
    };
    use serde::{Deserialize, Serialize};
    use std::collections::{BTreeMap, BTreeSet};
    pub fn set_id() -> u32 {
        crate::profile::rules().values.exile_set_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.exile_affix_id
    }
    pub fn passive_4pc_open_config() -> &'static str {
        &crate::profile::rules().values.exile_passive_4pc_open_config
    }
    pub fn tick_interval_secs() -> f64 {
        crate::profile::rules().values.exile_tick_interval_secs
    }
    pub const MAX_RECIPIENTS: usize = 64;
    pub const MAX_TICKS: u32 = 10_000;
    pub fn four_piece_energy_per_tick() -> f64 {
        crate::profile::rules()
            .values
            .exile_four_piece_energy_per_tick
    }
    pub fn four_piece_duration_secs() -> f64 {
        crate::profile::rules()
            .values
            .exile_four_piece_duration_secs
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct FourPieceParams {
        pub energy_per_tick: CombatFloat,
        pub buff_duration: CombatFloat,
        pub tick_interval: CombatFloat,
    }
    impl FourPieceParams {
        pub fn tick_count(&self) -> Result<u32, CombatError> {
            let duration = self.buff_duration.get();
            let interval = self.tick_interval.get();
            if !duration.is_finite() || duration <= 0.0 || !interval.is_finite() || interval <= 0.0
            {
                return Err(CombatError::Invalid);
            }
            let count = (duration / interval).floor();
            if !count.is_finite() || count < 0.0 || count > f64::from(MAX_TICKS) {
                return Err(CombatError::Invalid);
            }
            Ok(count as u32)
        }
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub enum TriggerOutcome {
        Ineligible,
        Triggered { recipients: Vec<EntityId> },
    }
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct EnergyRegenWindow {
        pub source: EntityId,
        pub opened_at: CombatTime,
        pub expiry: CombatTime,
        pub next_tick_at: CombatTime,
        pub tick_interval: CombatDuration,
        pub ticks_remaining: u32,
        pub total_ticks: u32,
        pub energy_per_tick: CombatFloat,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct EnergyRegenDue {
        pub recipient: EntityId,
        pub at: CombatTime,
        pub amount: CombatFloat,
        pub source: EntityId,
    }
    #[derive(Debug, Clone, Default)]
    pub struct ExileState {
        windows: BTreeMap<EntityId, EnergyRegenWindow>,
        last_event_at: BTreeMap<EntityId, CombatTime>,
        dead_holders: BTreeSet<EntityId>,
    }
    impl ExileState {
        pub fn is_holder_dead(&self, holder: EntityId) -> bool {
            if holder.0 == 0 {
                return false;
            }
            self.dead_holders.contains(&holder)
        }
        pub fn on_burst_use(
            &mut self,
            params: &FourPieceParams,
            holder: EntityId,
            at: CombatTime,
            recipients: &[EntityId],
        ) -> Result<TriggerOutcome, CombatError> {
            if holder.0 == 0 {
                return Err(CombatError::Invalid);
            }
            if recipients.len() > MAX_RECIPIENTS {
                return Err(CombatError::Capacity);
            }
            let mut seen = std::collections::BTreeSet::new();
            for recipient in recipients {
                if recipient.0 == 0 || !seen.insert(*recipient) {
                    return Err(CombatError::Invalid);
                }
            }
            let total_micros = params.buff_duration.duration_micros()?;
            let interval_micros = params.tick_interval.duration_micros()?;
            if interval_micros == 0 {
                return Err(CombatError::Invalid);
            }
            let tick_count = params.tick_count()?;
            if let Some(prev) = self.last_event_at.get(&holder)
                && at < *prev
            {
                return Err(CombatError::Invalid);
            }
            if self.is_holder_dead(holder) {
                return Ok(TriggerOutcome::Ineligible);
            }
            let booked: Vec<EntityId> = recipients
                .iter()
                .copied()
                .filter(|recipient| *recipient != holder)
                .collect();
            for recipient in &booked {
                let expiry = at.checked_add(CombatDuration(total_micros))?;
                let next_tick_at = at.checked_add(CombatDuration(interval_micros))?;
                self.windows.insert(
                    *recipient,
                    EnergyRegenWindow {
                        source: holder,
                        opened_at: at,
                        expiry,
                        next_tick_at,
                        tick_interval: CombatDuration(interval_micros),
                        ticks_remaining: tick_count,
                        total_ticks: tick_count,
                        energy_per_tick: params.energy_per_tick,
                    },
                );
            }
            self.last_event_at.insert(holder, at);
            Ok(TriggerOutcome::Triggered { recipients: booked })
        }
        pub fn collect_due_ticks(
            &mut self,
            now: CombatTime,
        ) -> Result<Vec<EnergyRegenDue>, CombatError> {
            let mut due = Vec::new();
            for (recipient, window) in self.windows.iter_mut() {
                while window.ticks_remaining > 0 && window.next_tick_at <= now {
                    due.push(EnergyRegenDue {
                        recipient: *recipient,
                        at: window.next_tick_at,
                        amount: window.energy_per_tick,
                        source: window.source,
                    });
                    window.ticks_remaining -= 1;
                    if window.ticks_remaining == 0 {
                        break;
                    }
                    window.next_tick_at = window.next_tick_at.checked_add(window.tick_interval)?;
                }
            }
            due.sort_by_key(|due| (due.at, due.recipient));
            Ok(due)
        }
    }
    impl ExileState {
        pub fn reset(&mut self) {
            self.windows.clear();
            self.last_event_at.clear();
            self.dead_holders.clear();
        }
    }
}

pub mod maiden_beloved {
    use crate::{
        core::*,
        time::{CombatDuration, CombatTime},
        versions::equipment_parameters::{AffixRow, RelayConsumerBuff, SetRow},
    };
    use serde::{Deserialize, Serialize};
    use std::collections::{BTreeMap, BTreeSet};
    pub fn set_id() -> u32 {
        crate::profile::rules().values.maiden_beloved_set_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.maiden_beloved_affix_id
    }
    pub fn passive_4pc_open_config() -> &'static str {
        &crate::profile::rules()
            .values
            .maiden_beloved_passive_4pc_open_config
    }
    pub fn passive_4pc_talent_key() -> &'static str {
        &crate::profile::rules()
            .values
            .maiden_beloved_passive_4pc_open_config
    }
    pub fn passive_4pc_ability() -> &'static str {
        &crate::profile::rules()
            .values
            .maiden_beloved_passive_4pc_open_config
    }
    pub fn team_distance() -> f64 {
        crate::profile::rules().values.maiden_beloved_team_distance
    }
    pub const MAX_RECIPIENTS: usize = 64;
    pub fn set_row(
        params: &crate::versions::equipment_parameters::EquipmentParameters,
    ) -> Result<&SetRow, CombatError> {
        params
            .sets
            .iter()
            .find(|s| s.id == set_id())
            .ok_or_else(|| CombatError::Unsupported)
    }
    pub fn validate_set_row(row: &SetRow) -> Result<(), CombatError> {
        if row.id != set_id()
            || row.affix != Some(affix_id())
            || row.thresholds.is_empty()
            || row.thresholds.windows(2).any(|w| w[0] >= w[1])
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn affix_row(
        params: &crate::versions::equipment_parameters::EquipmentParameters,
        level: u8,
    ) -> Result<&AffixRow, CombatError> {
        if level > 1 {
            return Err(CombatError::Invalid);
        }
        validate_set_row(set_row(params)?)?;
        params.affix(affix_id(), level)
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct FourPieceParams {
        pub heal_up: CombatFloat,
        pub buff_duration: CombatFloat,
        pub version: String,
    }
    pub fn resolve_4pc(
        params: &crate::versions::equipment_parameters::EquipmentParameters,
    ) -> Result<FourPieceParams, CombatError> {
        let row = affix_row(params, 1)?;
        if row.open_config != passive_4pc_open_config() {
            return Err(CombatError::Invalid);
        }
        let buff: &RelayConsumerBuff = row
            .relay_consumer_buff
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        if buff.trigger != "OnSkillUseRelay"
            || buff.relay_target != crate::profile::keys().all_player_avatars.as_str()
            || buff.relay_max_distance.get() != team_distance()
            || binding.ability != passive_4pc_ability()
            || binding.talent_key != passive_4pc_talent_key()
            || buff.stats.len() != 1
        {
            return Err(CombatError::Invalid);
        }
        let stat = &buff.stats[0];
        if !(stat.stat == crate::profile::keys().incoming_healing_bonus.as_str()
            && stat.kind == "flat"
            && stat.special == crate::profile::keys().heal_up.as_str()
            && stat.actor == crate::profile::keys().actor_healed_add_delta.as_str())
        {
            return Err(CombatError::Invalid);
        }
        if binding.parameters.len() != 2 {
            return Err(CombatError::Invalid);
        }
        let duration = binding.parameter(crate::profile::keys().dura.as_str())?;
        let rate = binding.parameter(crate::profile::keys().heal_up.as_str())?;
        if (duration.get() - buff.duration.get()).abs() > 1e-6
            || (rate.get() - stat.value.get()).abs() > 1e-6
        {
            return Err(CombatError::Invalid);
        }
        for property in &row.properties {
            if property.property != crate::profile::keys().fight_prop_none.as_str() {
                return Err(CombatError::Invalid);
            }
        }
        if row.tag_bonus.is_some()
            || row.skill_buff.is_some()
            || row.killing_buff.is_some()
            || row.reaction_buff.is_some()
            || row.predicate_buff.is_some()
            || row.global_value_buff.is_some()
            || row.modify_damage_buff.is_some()
            || row.modify_damage_modifier_buff.is_some()
            || row.low_hp_gate_buff.is_some()
            || row.hp_event_buff.is_some()
            || row.shield_branch_buff.is_some()
            || row.modifier_presence_buff.is_some()
        {
            return Err(CombatError::Invalid);
        }
        let resolved = FourPieceParams {
            heal_up: stat.value,
            buff_duration: buff.duration,
            version: params.source_version.clone(),
        };
        if resolved.heal_up.get() <= 0.0
            || !resolved.heal_up.get().is_finite()
            || resolved.buff_duration.get() <= 0.0
            || !resolved.buff_duration.get().is_finite()
            || resolved.version.trim().is_empty()
        {
            return Err(CombatError::Invalid);
        }
        Ok(resolved)
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub enum TriggerOutcome {
        Ineligible,
        Triggered { recipients: Vec<EntityId> },
    }
    #[derive(Debug, Clone, Default)]
    pub struct MaidenBelovedState {
        expires: BTreeMap<EntityId, CombatTime>,
        last_event_at: BTreeMap<EntityId, CombatTime>,
        dead_holders: BTreeSet<EntityId>,
    }
    impl MaidenBelovedState {
        pub fn is_holder_dead(&self, holder: EntityId) -> bool {
            if holder.0 == 0 {
                return false;
            }
            self.dead_holders.contains(&holder)
        }
        fn on_trigger(
            &mut self,
            params: &FourPieceParams,
            holder: EntityId,
            at: CombatTime,
            recipients: &[EntityId],
        ) -> Result<TriggerOutcome, CombatError> {
            if holder.0 == 0 {
                return Err(CombatError::Invalid);
            }
            if recipients.len() > MAX_RECIPIENTS {
                return Err(CombatError::Capacity);
            }
            let mut seen = BTreeSet::new();
            for recipient in recipients {
                if recipient.0 == 0 || !seen.insert(*recipient) {
                    return Err(CombatError::Invalid);
                }
            }
            let duration = params.buff_duration.duration_micros()?;
            if let Some(prev) = self.last_event_at.get(&holder)
                && at < *prev
            {
                return Err(CombatError::Invalid);
            }
            if self.is_holder_dead(holder) {
                return Ok(TriggerOutcome::Ineligible);
            }
            let expiry = at.checked_add(CombatDuration(duration))?;
            for recipient in recipients {
                self.expires.insert(*recipient, expiry);
            }
            self.last_event_at.insert(holder, at);
            Ok(TriggerOutcome::Triggered {
                recipients: recipients.to_vec(),
            })
        }
        pub fn on_skill_use(
            &mut self,
            params: &FourPieceParams,
            holder: EntityId,
            at: CombatTime,
            recipients: &[EntityId],
        ) -> Result<TriggerOutcome, CombatError> {
            self.on_trigger(params, holder, at, recipients)
        }
        pub fn on_burst_use(
            &mut self,
            params: &FourPieceParams,
            holder: EntityId,
            at: CombatTime,
            recipients: &[EntityId],
        ) -> Result<TriggerOutcome, CombatError> {
            self.on_trigger(params, holder, at, recipients)
        }
        pub fn is_active_at(&self, recipient: EntityId, at: CombatTime) -> bool {
            self.expires
                .get(&recipient)
                .is_some_and(|expiry| at < *expiry)
        }
    }
    pub fn set_incoming_healing_bonus(
        active: bool,
        params: &FourPieceParams,
    ) -> Result<CombatFloat, CombatError> {
        if active {
            Ok(params.heal_up)
        } else {
            CombatFloat::new(0.0)
        }
    }
}

pub mod tiny_miracle {
    use crate::{core::*, damage::inputs::DamageInputs, versions::equipment_parameters::AffixRow};
    use std::collections::{BTreeMap, BTreeSet};
    pub fn set_id() -> u32 {
        crate::profile::rules().values.tiny_miracle_set_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.tiny_miracle_affix_id
    }
    pub fn passive_open_config_2pc() -> &'static str {
        &crate::profile::rules()
            .values
            .tiny_miracle_passive_open_config_2pc
    }
    pub fn passive_talent_key_2pc() -> &'static str {
        &crate::profile::rules()
            .values
            .tiny_miracle_passive_open_config_2pc
    }
    pub fn passive_ability_2pc() -> &'static str {
        &crate::profile::rules()
            .values
            .tiny_miracle_passive_open_config_2pc
    }
    pub fn passive_talent_source() -> &'static str {
        &crate::profile::rules()
            .values
            .defenders_will_passive_talent_source
    }
    fn ensure_no_decoded_contracts(row: &AffixRow) -> Result<(), CombatError> {
        if row.tag_bonus.is_some()
            || row.skill_buff.is_some()
            || row.killing_buff.is_some()
            || row.reaction_buff.is_some()
            || row.predicate_buff.is_some()
            || row.global_value_buff.is_some()
            || row.modify_damage_buff.is_some()
            || row.modify_damage_modifier_buff.is_some()
            || row.relay_consumer_buff.is_some()
            || row.low_hp_gate_buff.is_some()
            || row.hp_event_buff.is_some()
            || row.shield_branch_buff.is_some()
            || row.modifier_presence_buff.is_some()
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    fn ensure_none_properties_and_contracts(row: &AffixRow) -> Result<(), CombatError> {
        ensure_no_decoded_contracts(row)?;
        for property in &row.properties {
            if property.property != crate::profile::keys().fight_prop_none.as_str() {
                return Err(CombatError::Invalid);
            }
        }
        Ok(())
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct TwoPieceParams {
        pub resist_up: CombatFloat,
    }
    fn resolve_2pc_row(row: &AffixRow) -> Result<TwoPieceParams, CombatError> {
        if row.id != affix_id() || row.level != 0 {
            return Err(CombatError::Invalid);
        }
        if row.open_config != passive_open_config_2pc() {
            return Err(CombatError::Invalid);
        }
        let binding = row
            .param_binding
            .as_ref()
            .ok_or_else(|| CombatError::Unsupported)?;
        ensure_none_properties_and_contracts(row)?;
        if binding.ability != passive_ability_2pc()
            || binding.talent_key != passive_talent_key_2pc()
            || binding.talent_source != passive_talent_source()
            || binding.parameters.len() != 1
        {
            return Err(CombatError::Invalid);
        }
        let bound = &binding.parameters[0];
        if bound.special != crate::profile::keys().resist_up.as_str() {
            return Err(CombatError::Invalid);
        }
        let resolved = TwoPieceParams {
            resist_up: bound.value,
        };
        if resolved.resist_up.get() <= 0.0 || !resolved.resist_up.get().is_finite() {
            return Err(CombatError::Invalid);
        }
        Ok(resolved)
    }
    pub fn two_piece_grants(two: &TwoPieceParams) -> BTreeMap<Element, CombatFloat> {
        crate::profile::rules()
            .values
            .elements
            .iter()
            .map(|element| (*element, two.resist_up))
            .collect()
    }
    pub fn project_resistances(
        stats: &[StatValue],
        grants: &BTreeMap<Element, CombatFloat>,
    ) -> Result<Vec<StatValue>, CombatError> {
        for (element, grant) in grants {
            if *element == Element::Physical {
                return Err(CombatError::Invalid);
            }
            if !grant.get().is_finite() || grant.get() < 0.0 {
                return Err(CombatError::Invalid);
            }
        }
        let mut result = stats.to_vec();
        let mut seen = BTreeSet::new();
        for row in &result {
            if !seen.insert(row.stat) {
                return Err(CombatError::Invalid);
            }
        }
        for (element, grant) in grants {
            let stat = Stat::Resistance(*element);
            if let Some(row) = result.iter_mut().find(|row| row.stat == stat) {
                row.value = CombatFloat::new(row.value.get() + grant.get())?;
            } else {
                result.push(StatValue {
                    stat,
                    value: *grant,
                });
            }
        }
        Ok(result)
    }
    pub fn apply_two_piece_all_elem_res(
        inputs: &DamageInputs,
        row: &AffixRow,
    ) -> Result<DamageInputs, CombatError> {
        inputs.validate()?;
        let grants = two_piece_grants(&resolve_2pc_row(row)?);
        let mut result = inputs.clone();
        result.attacker_stats = project_resistances(&result.attacker_stats, &grants)?;
        result.validate()?;
        Ok(result)
    }
}

pub mod traveling_doctor {
    use crate::{
        core::*,
        formula::{Formula, Variable},
        versions::equipment_parameters::{AffixRow, SetRow},
    };
    use serde::{Deserialize, Serialize};
    pub fn set_id() -> u32 {
        crate::profile::rules().values.traveling_doctor_set_id
    }
    pub fn affix_id() -> u32 {
        crate::profile::rules().values.traveling_doctor_affix_id
    }
    pub fn passive_4pc_open_config() -> &'static str {
        &crate::profile::rules()
            .values
            .traveling_doctor_passive_4pc_open_config
    }
    pub fn set_row(
        params: &crate::versions::equipment_parameters::EquipmentParameters,
    ) -> Result<&SetRow, CombatError> {
        params
            .sets
            .iter()
            .find(|s| s.id == set_id())
            .ok_or_else(|| CombatError::Unsupported)
    }
    pub fn validate_set_row(row: &SetRow) -> Result<(), CombatError> {
        if row.id != set_id()
            || row.affix != Some(affix_id())
            || row.thresholds.is_empty()
            || row.thresholds.windows(2).any(|w| w[0] >= w[1])
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    pub fn affix_row(
        params: &crate::versions::equipment_parameters::EquipmentParameters,
        level: u8,
    ) -> Result<&AffixRow, CombatError> {
        if level > 1 {
            return Err(CombatError::Invalid);
        }
        validate_set_row(set_row(params)?)?;
        params.affix(affix_id(), level)
    }
    fn ensure_no_contracts(row: &AffixRow) -> Result<(), CombatError> {
        if row.tag_bonus.is_some()
            || row.skill_buff.is_some()
            || row.killing_buff.is_some()
            || row.reaction_buff.is_some()
            || row.predicate_buff.is_some()
            || row.global_value_buff.is_some()
            || row.modify_damage_buff.is_some()
            || row.modify_damage_modifier_buff.is_some()
            || row.low_hp_gate_buff.is_some()
            || row.hp_event_buff.is_some()
            || row.shield_branch_buff.is_some()
            || row.modifier_presence_buff.is_some()
            || row.relay_consumer_buff.is_some()
            || row.param_binding.is_some()
        {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct FourPieceParams {
        pub heal_ratio: CombatFloat,
        pub dura: CombatFloat,
        pub version: String,
    }
    pub fn resolve_4pc(
        params: &crate::versions::equipment_parameters::EquipmentParameters,
    ) -> Result<FourPieceParams, CombatError> {
        let row = affix_row(params, 1)?;
        if row.open_config != passive_4pc_open_config() {
            return Err(CombatError::Invalid);
        }
        for property in &row.properties {
            if property.property != crate::profile::keys().fight_prop_none.as_str() {
                return Err(CombatError::Invalid);
            }
        }
        ensure_no_contracts(row)?;
        let v = &crate::profile::rules().values;
        let heal_ratio = CombatFloat::new(v.traveling_doctor_heal_ratio)?;
        let dura = CombatFloat::new(v.traveling_doctor_duration)?;
        let resolved = FourPieceParams {
            heal_ratio,
            dura,
            version: params.source_version.clone(),
        };
        if resolved.heal_ratio.get() <= 0.0
            || resolved.dura.get() < 0.0
            || resolved.version.trim().is_empty()
        {
            return Err(CombatError::Invalid);
        }
        Ok(resolved)
    }
    pub fn heal_base_formula(params: &FourPieceParams) -> Formula {
        Formula::Multiply(vec![
            Formula::Constant(params.heal_ratio),
            Formula::Variable(Variable::MaxHp),
        ])
    }
}

pub mod aubade_of_morningstar_and_moon {
    pub fn set_id() -> u32 {
        crate::profile::rules()
            .values
            .aubade_of_morningstar_and_moon_set_id
    }
}

pub mod bloodstained_chivalry {
    pub fn set_id() -> u32 {
        crate::profile::rules().values.bloodstained_chivalry_set_id
    }
}

pub mod disenchantment_in_deep_shadow {
    pub fn set_id() -> u32 {
        crate::profile::rules()
            .values
            .disenchantment_in_deep_shadow_set_id
    }
}

pub mod emblem_of_severed_fate {
    pub fn set_id() -> u32 {
        crate::profile::rules().values.emblem_of_severed_fate_set_id
    }
}

pub mod heart_of_furnace {
    pub fn set_id() -> u32 {
        crate::profile::rules().values.heart_of_furnace_set_id
    }
}

pub mod night_of_the_sky {
    pub fn set_id() -> u32 {
        crate::profile::rules().values.night_of_the_sky_set_id
    }
}

pub mod relics_of_history {
    pub fn set_id() -> u32 {
        crate::profile::rules().values.relics_of_history_set_id
    }
}

pub mod scholar {
    pub fn set_id() -> u32 {
        crate::profile::rules().values.scholar_set_id
    }
}

pub mod silken_moon_serenade {
    pub fn set_id() -> u32 {
        crate::profile::rules().values.silken_moon_serenade_set_id
    }
}

pub mod tenacity {
    pub fn set_id() -> u32 {
        crate::profile::rules().values.tenacity_set_id
    }
}

pub mod thundering_fury {
    pub fn set_id() -> u32 {
        crate::profile::rules().values.thundering_fury_set_id
    }
}

pub mod viridescent_venerer {
    pub fn set_id() -> u32 {
        crate::profile::rules().values.viridescent_venerer_set_id
    }
}
