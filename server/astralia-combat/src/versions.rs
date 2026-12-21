pub mod resonance {
    use crate::{core::*, versions::element_parameters::SourceDigest};
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeSet;
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ResonanceValue {
        pub ability: String,
        pub special: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub stamina_property: Option<StaminaProperty>,
        pub value: CombatFloat,
        pub action_pointer: String,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub enum StaminaProperty {
        #[serde(rename = "Actor_CostStaminaRatio")]
        Cost,
        #[serde(rename = "Actor_RecoverStaminaRatio")]
        Recovery,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ResonanceEntry {
        pub group: u32,
        pub level: u16,
        pub open_config: String,
        pub cond: String,
        pub element: Option<Element>,
        pub values: Vec<ResonanceValue>,
        pub pointer: String,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct TeamResonance {
        pub schema: u16,
        pub source_version: String,
        pub sources: Vec<SourceDigest>,
        pub rows: Vec<ResonanceEntry>,
    }
    impl TeamResonance {
        pub fn from_json(bytes: &[u8], expected_version: &str) -> Result<Self, CombatError> {
            if bytes.len() > 4 * 1024 * 1024 {
                return Err(CombatError::Capacity);
            }
            let profile: Self = serde_json::from_slice(bytes).map_err(|_| CombatError::Invalid)?;
            profile.validate(expected_version)?;
            Ok(profile)
        }
        pub fn validate(&self, expected_version: &str) -> Result<(), CombatError> {
            if self.schema != 1
                || self.source_version.trim().is_empty()
                || self.source_version != expected_version
                || self.sources.is_empty()
                || self.sources.len() > 16
                || self.rows.is_empty()
                || self.rows.len() > 1024
            {
                return Err(CombatError::Invalid);
            }
            let mut paths = BTreeSet::new();
            for source in &self.sources {
                if source.path.is_empty()
                    || source.path.starts_with('/')
                    || source.path.split('/').any(|p| p == "..")
                    || source.sha256.len() != 64
                    || !source.sha256.bytes().all(|b| b.is_ascii_hexdigit())
                    || source.bytes == 0
                    || !paths.insert(source.path.as_str())
                {
                    return Err(CombatError::Invalid);
                }
            }
            let mut identities = BTreeSet::new();
            for row in &self.rows {
                if row.group == 0
                    || row.level == 0
                    || row.open_config.is_empty()
                    || row.cond.is_empty()
                    || !row.pointer.starts_with('/')
                    || !identities.insert((row.group, row.level))
                {
                    return Err(CombatError::Invalid);
                }
                for value in &row.values {
                    if value.ability.is_empty()
                        || value.special.is_empty()
                        || !value.action_pointer.starts_with('/')
                    {
                        return Err(CombatError::Invalid);
                    }
                }
            }
            Ok(())
        }
        pub fn active(&self, party: &[Element]) -> Result<Vec<&ResonanceEntry>, CombatError> {
            if party.len() != crate::profile::rules().values.party_capacity
                || party.contains(&Element::Physical)
            {
                return Err(CombatError::Invalid);
            }
            let mut distinct = BTreeSet::new();
            for element in party {
                distinct.insert(element);
            }
            Ok(self
                .rows
                .iter()
                .filter(|row| match row.cond.as_str() {
                    "TEAM_RESONANCE_COND_ALL_DIFFERENT" => distinct.len() == party.len(),
                    "TEAM_RESONANCE_COND_NONE" => row.element.is_some_and(|element| {
                        party.iter().filter(|e| **e == element).count() >= 2
                    }),
                    _ => false,
                })
                .collect())
        }
    }
}

pub mod attack_attenuation {
    use crate::{
        core::*, damage::rounding::*, elemental::icd::*, time::*,
        versions::element_parameters::SourceDigest,
    };
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeSet;
    #[derive(Debug, Clone, Copy)]
    pub enum AttenuationChannel {
        Application,
        Damage,
        Poise,
    }
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(deny_unknown_fields, rename_all = "camelCase")]
    pub struct AttenuationRow {
        pub group: String,
        pub reset_cycle: CombatFloat,
        pub durability_sequence: Vec<CombatFloat>,
        pub damage_sequence: Vec<CombatFloat>,
        pub enbreak_sequence: Vec<CombatFloat>,
    }
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct AttackAttenuation {
        pub schema: u16,
        pub source_version: String,
        pub sources: Vec<SourceDigest>,
        pub rows: Vec<AttenuationRow>,
    }
    impl AttackAttenuation {
        pub fn from_json(bytes: &[u8], version: &str) -> Result<Self, CombatError> {
            if bytes.len() > 4 * 1024 * 1024 {
                return Err(CombatError::Capacity);
            }
            let catalog: Self = serde_json::from_slice(bytes).map_err(|_| CombatError::Invalid)?;
            catalog.validate(version)?;
            Ok(catalog)
        }
        pub fn validate(&self, version: &str) -> Result<(), CombatError> {
            if self.schema != 1
                || self.source_version != version
                || version.trim().is_empty()
                || self.rows.is_empty()
                || self.rows.len() > 4096
                || self.sources.is_empty()
            {
                return Err(CombatError::Invalid);
            }
            let mut names = BTreeSet::new();
            for row in &self.rows {
                if row.group.is_empty() || !names.insert(&row.group) || row.reset_cycle.get() <= 0.
                {
                    return Err(CombatError::Invalid);
                }
                for column in [
                    &row.durability_sequence,
                    &row.damage_sequence,
                    &row.enbreak_sequence,
                ] {
                    if column.is_empty()
                        || column.len() > 4096
                        || column.iter().any(|n| n.get() < 0.)
                    {
                        return Err(CombatError::Invalid);
                    }
                }
            }
            for source in &self.sources {
                if source.path.is_empty()
                    || source.path.starts_with('/')
                    || source.path.split('/').any(|s| s == "..")
                    || source.bytes == 0
                    || source.sha256.len() != 64
                    || !source.sha256.bytes().all(|b| b.is_ascii_hexdigit())
                {
                    return Err(CombatError::Invalid);
                }
            }
            Ok(())
        }
        pub fn policy(
            &self,
            name: &str,
            channel: AttenuationChannel,
            group: u32,
            scope: IcdScope,
            time_rounding: Rounding,
        ) -> Result<IcdDefinition, CombatError> {
            self.validate(&self.source_version)?;
            if time_rounding == Rounding::None {
                return Err(CombatError::Invalid);
            }
            let (index, row) = self
                .rows
                .iter()
                .enumerate()
                .find(|(_, r)| r.group == name)
                .ok_or_else(|| CombatError::Unsupported)?;
            let micros = NumericPolicy {
                precision: Precision::F64,
                rounding: time_rounding,
            }
            .apply(row.reset_cycle.get() * 1_000_000.)?;
            if micros < 1. || micros >= u64::MAX as f64 {
                return Err(CombatError::Invalid);
            }
            let multipliers = match channel {
                AttenuationChannel::Application => &row.durability_sequence,
                AttenuationChannel::Damage => &row.damage_sequence,
                AttenuationChannel::Poise => &row.enbreak_sequence,
            }
            .clone();
            Ok(IcdDefinition {
                group,
                scope,
                rule: IcdRule::GaugeSequence {
                    interval: CombatDuration(micros as u64),
                    multipliers,
                },
                provenance: Provenance {
                    source: format!("{}#/{}", self.sources[0].path, index),
                    knowledge: Knowledge::Inferred,
                    parity: ParityLevel::ImplementedUnverified,
                },
            })
        }
    }
}

pub mod constellation {
    use crate::{core::*, versions::element_parameters::SourceDigest};
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeSet;
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct DepotLink {
        pub depot: u32,
        pub energy_skill: u32,
        pub extra_abilities: Vec<String>,
        pub leader_talent: Option<u32>,
        pub pointer: String,
        pub skills: Vec<u32>,
        pub sub_skills: Vec<u32>,
        pub talent_star_name: String,
        pub talents: Vec<u32>,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ConstellationAction {
        pub kind: String,
        pub action_pointer: String,
        #[serde(default)]
        pub ability: Option<String>,
        #[serde(default)]
        pub special: Option<String>,
        #[serde(default)]
        pub value: Option<f64>,
        #[serde(default)]
        pub index: Option<u32>,
        #[serde(default)]
        pub extra_level: Option<u32>,
        #[serde(default)]
        pub talent_index: Option<u32>,
        #[serde(default)]
        pub talent_type: Option<String>,
        #[serde(default)]
        pub ratio: Option<f64>,
        #[serde(default)]
        pub skill: Option<u32>,
        #[serde(default)]
        pub delta: Option<f64>,
        #[serde(default)]
        pub detail: Option<String>,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ConstellationTalent {
        pub talent_id: u32,
        pub open_config: String,
        pub parameters: Vec<f64>,
        pub pointer: String,
        pub actions: Vec<ConstellationAction>,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ConstellationTable {
        pub schema: u16,
        pub source_version: String,
        pub sources: Vec<SourceDigest>,
        pub depot_links: Vec<DepotLink>,
        pub talents: Vec<ConstellationTalent>,
    }
    impl ConstellationTable {
        pub fn from_json(bytes: &[u8], expected_version: &str) -> Result<Self, CombatError> {
            if bytes.len() > 4 * 1024 * 1024 {
                return Err(CombatError::Capacity);
            }
            let profile: Self = serde_json::from_slice(bytes).map_err(|_| CombatError::Invalid)?;
            profile.validate(expected_version)?;
            Ok(profile)
        }
        pub fn validate(&self, expected_version: &str) -> Result<(), CombatError> {
            if self.schema != 1
                || self.source_version.trim().is_empty()
                || self.source_version != expected_version
                || self.sources.is_empty()
                || self.sources.len() > 4096
                || self.depot_links.is_empty()
                || self.depot_links.len() > 4096
                || self.talents.is_empty()
                || self.talents.len() > 16384
            {
                return Err(CombatError::Invalid);
            }
            let mut paths = BTreeSet::new();
            for source in &self.sources {
                if source.path.is_empty()
                    || source.path.starts_with('/')
                    || source.path.split('/').any(|p| p == "..")
                    || source.sha256.len() != 64
                    || !source.sha256.bytes().all(|b| b.is_ascii_hexdigit())
                    || source.bytes == 0
                    || !paths.insert(source.path.as_str())
                {
                    return Err(CombatError::Invalid);
                }
            }
            let mut depots = BTreeSet::new();
            for link in &self.depot_links {
                if link.depot == 0
                    || !link.pointer.starts_with('/')
                    || link.skills.is_empty()
                    || link.talents.is_empty()
                    || link.extra_abilities.len() > 64
                    || link.sub_skills.len() > 16
                    || !depots.insert(link.depot)
                {
                    return Err(CombatError::Invalid);
                }
            }
            let mut talent_ids = BTreeSet::new();
            for talent in &self.talents {
                if talent.talent_id == 0
                    || !talent.pointer.starts_with('/')
                    || talent.parameters.len() != 10
                    || talent.parameters.iter().any(|v| !v.is_finite())
                    || talent.actions.len() > 64
                    || !talent_ids.insert(talent.talent_id)
                {
                    return Err(CombatError::Invalid);
                }
                let mut native = BTreeSet::new();
                for action in &talent.actions {
                    if action.kind.is_empty() || !action.action_pointer.starts_with('/') {
                        return Err(CombatError::Invalid);
                    }
                    for text in [
                        action.ability.as_ref(),
                        action.special.as_ref(),
                        action.talent_type.as_ref(),
                        action.detail.as_ref(),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        if text.is_empty() {
                            return Err(CombatError::Invalid);
                        }
                    }
                    for number in [action.value, action.ratio, action.delta]
                        .into_iter()
                        .flatten()
                    {
                        if !number.is_finite() {
                            return Err(CombatError::Invalid);
                        }
                    }
                    if action.is_client_managed() {
                        action.client_action()?;
                        if action
                            .index
                            .is_some_and(|i| i as usize >= talent.parameters.len())
                        {
                            return Err(CombatError::Invalid);
                        }
                        if !native.insert((
                            &action.kind,
                            &action.detail,
                            &action.ability,
                            &action.special,
                        )) {
                            return Err(CombatError::Invalid);
                        }
                    }
                }
            }
            Ok(())
        }
        pub fn lookup(&self, talent_id: u32) -> Result<&ConstellationTalent, CombatError> {
            if talent_id == 0 {
                return Err(CombatError::Invalid);
            }
            self.talents
                .iter()
                .find(|t| t.talent_id == talent_id)
                .ok_or_else(|| CombatError::Unsupported)
        }
        pub fn special_delta(&self, talent_id: u32, special: &str) -> Result<f64, CombatError> {
            let mut matches = self
                .lookup(talent_id)?
                .actions
                .iter()
                .filter(|a| !a.is_client_managed() && a.special.as_deref() == Some(special));
            let Some(action) = matches.next() else {
                return Err(CombatError::Unsupported);
            };
            if matches.next().is_some() || action.ratio.is_some() {
                return Err(CombatError::Unsupported);
            }
            resolve_literal_value(action)
        }
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub enum ClientTalentAction {
        Enhanced {
            enhance_type: String,
            special_skill: u32,
            ability: String,
            special: String,
            change: ParameterChange,
        },
        UnlockControllerCondition(String),
    }
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    pub enum ParameterChange {
        Delta(f64),
        Ratio(f64),
    }
    impl ConstellationAction {
        pub fn is_client_managed(&self) -> bool {
            matches!(
                self.kind.as_str(),
                "modify_enhanced" | "unlock_controller_condition"
            )
        }
        fn client_action(&self) -> Result<ClientTalentAction, CombatError> {
            let invalid = || CombatError::Invalid;
            let text = |s: &Option<String>| {
                s.clone()
                    .filter(|v| !v.trim().is_empty())
                    .ok_or_else(invalid)
            };
            if self.delta.is_some()
                || self.extra_level.is_some()
                || self.talent_type.is_some()
                || self.talent_index.is_some()
            {
                return Err(invalid());
            }
            match self.kind.as_str() {
                "modify_enhanced" => Ok(ClientTalentAction::Enhanced {
                    enhance_type: text(&self.detail)?,
                    special_skill: self.skill.filter(|&skill| skill != 0).ok_or_else(invalid)?,
                    ability: text(&self.ability)?,
                    special: text(&self.special)?,
                    change: match (self.value, self.ratio) {
                        (Some(v), None) if v.is_finite() => ParameterChange::Delta(v),
                        (None, Some(v)) if v.is_finite() => ParameterChange::Ratio(v),
                        _ => return Err(invalid()),
                    },
                }),
                "unlock_controller_condition"
                    if self.ability.is_none()
                        && self.special.is_none()
                        && self.skill.is_none()
                        && self.index.is_none()
                        && self.value.is_none()
                        && self.ratio.is_none() =>
                {
                    Ok(ClientTalentAction::UnlockControllerCondition(text(
                        &self.detail,
                    )?))
                }
                _ => Err(invalid()),
            }
        }
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub enum ResolvedAction {
        ExtraLevel(u32),
        SkillCdDelta(f64),
        SkillPointDelta(i64),
        LiteralValue(f64),
        Client(ClientTalentAction),
        Unresolved {
            kind: String,
            action_pointer: String,
        },
    }
    pub fn resolve_extra_level(action: &ConstellationAction) -> Result<u32, CombatError> {
        if action.kind != "add_talent_extra_level" {
            return Err(CombatError::Unsupported);
        }
        action.extra_level.ok_or_else(|| CombatError::Unsupported)
    }
    pub fn resolve_skill_cd_delta(action: &ConstellationAction) -> Result<f64, CombatError> {
        if action.kind != "modify_skill_cd" {
            return Err(CombatError::Unsupported);
        }
        match action.ratio {
            Some(ratio) if ratio.is_finite() => Ok(ratio),
            _ => Err(CombatError::Unsupported),
        }
    }
    pub fn resolve_skill_point_delta(action: &ConstellationAction) -> Result<i64, CombatError> {
        if action.kind != "modify_skill_point" {
            return Err(CombatError::Unsupported);
        }
        match action.delta {
            Some(delta)
                if delta.is_finite()
                    && delta.fract() == 0.0
                    && (-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0)
                        .contains(&delta) =>
            {
                Ok(delta as i64)
            }
            _ => Err(CombatError::Unsupported),
        }
    }
    pub fn resolve_literal_value(action: &ConstellationAction) -> Result<f64, CombatError> {
        match action.kind.as_str() {
            "modify_literal" | "modify_negated" | "modify_resolved" => {}
            _ => {
                return Err(CombatError::Unsupported);
            }
        }
        if let Some(value) = action.value
            && value.is_finite()
        {
            return Ok(value);
        }
        if let Some(ratio) = action.ratio
            && ratio.is_finite()
        {
            return Ok(ratio);
        }
        Err(CombatError::Unsupported)
    }
    pub fn resolve_action_kind(
        action: &ConstellationAction,
    ) -> Result<ResolvedAction, CombatError> {
        if action.is_client_managed() {
            return action.client_action().map(ResolvedAction::Client);
        }
        match action.kind.as_str() {
            "add_talent_extra_level" => resolve_extra_level(action).map(ResolvedAction::ExtraLevel),
            "modify_skill_cd" => resolve_skill_cd_delta(action).map(ResolvedAction::SkillCdDelta),
            "modify_skill_point" => {
                resolve_skill_point_delta(action).map(ResolvedAction::SkillPointDelta)
            }
            "modify_literal" | "modify_negated" | "modify_resolved" => {
                resolve_literal_value(action).map(ResolvedAction::LiteralValue)
            }
            _ => Err(CombatError::Unsupported),
        }
    }
    impl ConstellationTable {
        pub fn resolve_talent_actions(
            &self,
            talent_id: u32,
        ) -> Result<Vec<ResolvedAction>, CombatError> {
            let talent = self.lookup(talent_id)?;
            Ok(talent
                .actions
                .iter()
                .map(|action| match resolve_action_kind(action) {
                    Ok(resolved) => resolved,
                    Err(_) => ResolvedAction::Unresolved {
                        kind: action.kind.clone(),
                        action_pointer: action.action_pointer.clone(),
                    },
                })
                .collect())
        }
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct AppliedConstellation {
        pub extra_levels: Vec<(u32, u32)>,
        pub skill_cd_delta: f64,
        pub skill_point_delta: i64,
        pub literals: Vec<(String, f64)>,
        #[serde(default)]
        pub client_actions: Vec<ClientTalentAction>,
        pub unresolved_count: usize,
    }
    impl ConstellationTable {
        pub fn apply_talent_actions(
            &self,
            talent_id: u32,
        ) -> Result<AppliedConstellation, CombatError> {
            let resolved = self.resolve_talent_actions(talent_id)?;
            let talent = self.lookup(talent_id)?;
            if resolved.len() != talent.actions.len() {
                return Err(CombatError::Invalid);
            }
            let mut extra_levels = Vec::new();
            let mut skill_cd_delta: Option<f64> = None;
            let mut skill_point_delta: Option<i64> = None;
            let mut literals: Vec<(String, f64)> = Vec::new();
            let mut client_actions = Vec::new();
            let mut unresolved_count: usize = 0;
            for (action, reading) in talent.actions.iter().zip(resolved.iter()) {
                match reading {
                    ResolvedAction::ExtraLevel(levels) => match action.talent_index {
                        Some(talent_index) => extra_levels.push((talent_index, *levels)),
                        None => unresolved_count += 1,
                    },
                    ResolvedAction::SkillCdDelta(delta) => {
                        if skill_cd_delta.is_some() {
                            return Err(CombatError::Unsupported);
                        }
                        skill_cd_delta = Some(*delta);
                    }
                    ResolvedAction::SkillPointDelta(points) => {
                        if skill_point_delta.is_some() {
                            return Err(CombatError::Unsupported);
                        }
                        skill_point_delta = Some(*points);
                    }
                    ResolvedAction::LiteralValue(value) => {
                        literals.push((action.kind.clone(), *value));
                    }
                    ResolvedAction::Client(binding) => client_actions.push(binding.clone()),
                    ResolvedAction::Unresolved { .. } => {
                        unresolved_count += 1;
                    }
                }
            }
            Ok(AppliedConstellation {
                extra_levels,
                skill_cd_delta: skill_cd_delta.unwrap_or(0.0),
                skill_point_delta: skill_point_delta.unwrap_or(0),
                literals,
                client_actions,
                unresolved_count,
            })
        }
    }
    pub fn apply_extra_level(base_level: u8, extra: u32) -> Result<u8, CombatError> {
        if base_level == 0
            || u16::from(base_level) > crate::profile::rules().values.max_talent_level
        {
            return Err(CombatError::Invalid);
        }
        let summed = u32::from(base_level)
            .checked_add(extra)
            .ok_or(CombatError::Invalid)?;
        if summed > u32::from(crate::profile::rules().values.max_talent_level)
            || summed > u32::from(u8::MAX)
        {
            return Err(CombatError::Invalid);
        }
        Ok(summed as u8)
    }
}

pub mod element_parameters {
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct SourceDigest {
        pub path: String,
        pub sha256: String,
        pub bytes: usize,
    }
}

pub mod enemy_resistances {
    use crate::{core::*, versions::element_parameters::SourceDigest};
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeSet;
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct EnemyResistance {
        pub element: Element,
        pub value: CombatFloat,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct EnemyRow {
        pub enemy: u32,
        pub resistances: Vec<EnemyResistance>,
        pub pointer: String,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct EnemyResistances {
        pub schema: u16,
        pub source_version: String,
        pub sources: Vec<SourceDigest>,
        pub rows: Vec<EnemyRow>,
    }
    impl EnemyResistances {
        pub fn from_json(bytes: &[u8], expected_version: &str) -> Result<Self, CombatError> {
            if bytes.len() > 16 * 1024 * 1024 {
                return Err(CombatError::Capacity);
            }
            let profile: Self = serde_json::from_slice(bytes).map_err(|_| CombatError::Invalid)?;
            profile.validate(expected_version)?;
            Ok(profile)
        }
        pub fn validate(&self, expected_version: &str) -> Result<(), CombatError> {
            if self.schema != 1
                || self.source_version.trim().is_empty()
                || self.source_version != expected_version
                || self.sources.is_empty()
                || self.sources.len() > 16
                || self.rows.is_empty()
                || self.rows.len() > 65536
            {
                return Err(CombatError::Invalid);
            }
            for source in &self.sources {
                if source.path.is_empty()
                    || source.path.starts_with('/')
                    || source.path.split('/').any(|p| p == "..")
                    || source.sha256.len() != 64
                    || !source.sha256.bytes().all(|b| b.is_ascii_hexdigit())
                    || source.bytes == 0
                {
                    return Err(CombatError::Invalid);
                }
            }
            let mut enemies = BTreeSet::new();
            for row in &self.rows {
                if row.enemy == 0 || !row.pointer.starts_with('/') || !enemies.insert(row.enemy) {
                    return Err(CombatError::Invalid);
                }
                let mut elements = BTreeSet::new();
                for resistance in &row.resistances {
                    if !elements.insert(resistance.element) {
                        return Err(CombatError::Invalid);
                    }
                }
            }
            Ok(())
        }
        pub fn resistance(&self, enemy: u32, element: Element) -> Result<CombatFloat, CombatError> {
            if enemy == 0 {
                return Err(CombatError::Invalid);
            }
            let row = self
                .rows
                .iter()
                .find(|r| r.enemy == enemy)
                .ok_or_else(|| CombatError::Unsupported)?;
            row.resistances
                .iter()
                .find(|r| r.element == element)
                .map(|r| r.value)
                .ok_or_else(|| CombatError::Unsupported)
        }
    }
}

pub mod equipment_parameters {
    use crate::{core::*, versions::element_parameters::SourceDigest};
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeSet;
    #[derive(Debug, Clone, Deserialize, Serialize)]
    #[serde(deny_unknown_fields)]
    pub struct AffixProperty {
        #[serde(rename = "propType")]
        pub property: String,
        #[serde(default)]
        pub value: Option<CombatFloat>,
    }
    #[derive(Debug, Clone, Deserialize, Serialize)]
    #[serde(deny_unknown_fields)]
    pub struct AffixRow {
        pub id: u32,
        pub level: u8,
        pub properties: Vec<AffixProperty>,
        pub parameters: Vec<CombatFloat>,
        pub open_config: String,
        pub pointer: String,
        #[serde(default)]
        pub tag_bonus: Option<TagBonus>,
        #[serde(default)]
        pub param_binding: Option<ParamBinding>,
        #[serde(default)]
        pub skill_buff: Option<SkillBuff>,
        #[serde(default)]
        pub killing_buff: Option<KillingBuff>,
        #[serde(default)]
        pub reaction_buff: Option<ReactionBuff>,
        #[serde(default)]
        pub predicate_buff: Option<PredicateBuff>,
        #[serde(default)]
        pub global_value_buff: Option<GlobalValueBuff>,
        #[serde(default)]
        pub modify_damage_buff: Option<ModifyDamageBuff>,
        #[serde(default)]
        pub modify_damage_modifier_buff: Option<ModifyDamageBuff>,
        #[serde(default)]
        pub relay_consumer_buff: Option<RelayConsumerBuff>,
        pub low_hp_gate_buff: Option<LowHpGateBuff>,
        #[serde(default)]
        pub hp_event_buff: Option<HpEventBuff>,
        pub shield_branch_buff: Option<ShieldBranchBuff>,
        pub modifier_presence_buff: Option<ModifierPresenceBuff>,
    }
    #[derive(Debug, Clone, Deserialize, Serialize)]
    #[serde(deny_unknown_fields)]
    pub struct TagBonus {
        pub weapon_types: Vec<String>,
        pub attack_tags: Vec<String>,
        pub bonus: CombatFloat,
        pub ability: String,
        pub modifier: String,
    }
    #[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
    #[serde(deny_unknown_fields)]
    pub struct BoundParam {
        pub special: String,
        pub value: CombatFloat,
        pub index: u32,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ParamBinding {
        pub ability: String,
        pub parameters: Vec<BoundParam>,
        pub talent_key: String,
        pub talent_source: String,
    }
    impl ParamBinding {
        pub fn parameter(&self, special: &str) -> Result<CombatFloat, CombatError> {
            self.parameters
                .iter()
                .find(|p| p.special == special)
                .map(|p| p.value)
                .ok_or(CombatError::Invalid)
        }
        fn validate_parameters(&self, raw: &[CombatFloat]) -> Result<(), CombatError> {
            let mut names = std::collections::BTreeSet::new();
            for param in &self.parameters {
                let source = raw.get(param.index as usize).ok_or(CombatError::Invalid)?;
                if !names.insert(&param.special) || (source.get() - param.value.get()).abs() > 1e-6
                {
                    return Err(CombatError::Invalid);
                }
            }
            Ok(())
        }
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct BoundStat {
        pub stat: String,
        pub kind: String,
        pub value: CombatFloat,
        pub special: String,
        pub actor: String,
    }
    #[derive(Deserialize, PartialEq)]
    pub struct BuffContract {
        trigger: String,
        relay_target: Option<String>,
        state_group: Option<String>,
        #[serde(default)]
        attack_tags: Vec<String>,
        #[serde(default)]
        ignored: Vec<String>,
        #[serde(default)]
        stats: Vec<StatBinding>,
    }
    #[derive(Deserialize, PartialEq)]
    struct StatBinding {
        stat: String,
        kind: String,
        actor: String,
        special: String,
    }
    impl BuffContract {
        fn find(ability: &str, trigger: &str) -> Result<&'static Self, CombatError> {
            crate::profile::rules()
                .values
                .buff_contracts
                .get(ability)
                .filter(|c| !trigger.is_empty() && c.trigger == trigger)
                .ok_or(CombatError::Invalid)
        }
        fn matches(&self, stats: &[BoundStat], ignored: &[String]) -> bool {
            self.ignored == ignored
                && !stats.is_empty()
                && stats.len() == self.stats.len()
                && self.stats.iter().zip(stats).all(|(a, b)| {
                    a.stat == b.stat
                        && a.kind == b.kind
                        && a.actor == b.actor
                        && a.special == b.special
                        && b.value.get().is_finite()
                })
        }
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct SkillBuff {
        pub ability: String,
        pub trigger: String,
        pub duration: CombatFloat,
        pub stats: Vec<BoundStat>,
        pub ignored: Vec<String>,
        pub talent_key: String,
        pub talent_source: String,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct KillingBuff {
        pub ability: String,
        pub trigger: String,
        pub duration: CombatFloat,
        pub stats: Vec<BoundStat>,
        pub ignored: Vec<String>,
        pub talent_key: String,
        pub talent_source: String,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ReactionBuff {
        pub ability: String,
        pub trigger: String,
        pub duration: CombatFloat,
        pub stats: Vec<BoundStat>,
        pub ignored: Vec<String>,
        pub talent_key: String,
        pub talent_source: String,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct PredicateBuff {
        pub ability: String,
        pub trigger: String,
        pub threshold: CombatFloat,
        pub duration: CombatFloat,
        pub stats: Vec<BoundStat>,
        pub ignored: Vec<String>,
        pub talent_key: String,
        pub talent_source: String,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct GlobalValueBuff {
        pub ability: String,
        pub trigger: String,
        pub global_value_key: String,
        pub threshold_low: CombatFloat,
        pub threshold_high: CombatFloat,
        pub duration: CombatFloat,
        pub stats: Vec<BoundStat>,
        pub ignored: Vec<String>,
        pub talent_key: String,
        pub talent_source: String,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ModifyDamageBuff {
        pub ability: String,
        pub attack_tags: Vec<String>,
        pub bonus: CombatFloat,
        pub talent_key: String,
        pub talent_source: String,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct RelayConsumerBuff {
        pub ability: String,
        pub trigger: String,
        pub relay_target: String,
        pub relay_max_distance: CombatFloat,
        pub duration: CombatFloat,
        pub stats: Vec<BoundStat>,
        pub ignored: Vec<String>,
        pub talent_key: String,
        pub talent_source: String,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct LowHpGateBuff {
        pub ability: String,
        pub trigger: String,
        pub threshold: CombatFloat,
        pub ratio: CombatFloat,
        pub normalize_end: CombatFloat,
        pub state_group: String,
        pub attack_tags: Vec<String>,
        pub endure: CombatFloat,
        pub talent_key: String,
        pub talent_source: String,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct HpEventBuff {
        pub ability: String,
        pub trigger: String,
        pub duration: CombatFloat,
        pub stats: Vec<BoundStat>,
        pub ignored: Vec<String>,
        pub talent_key: String,
        pub talent_source: String,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ShieldBranchBuff {
        pub ability: String,
        pub trigger: String,
        pub duration: CombatFloat,
        pub rate: CombatFloat,
        pub rate_special: String,
        pub no_shield_factors: Vec<CombatFloat>,
        pub has_shield_factors: Vec<CombatFloat>,
        pub ignored: Vec<String>,
        pub talent_key: String,
        pub talent_source: String,
    }
    impl ShieldBranchBuff {
        pub fn validate(&self) -> Result<(), CombatError> {
            if self.ability.is_empty()
                || self.trigger != "OnShieldBranch"
                || self.talent_key.is_empty()
                || self.talent_source.is_empty()
                || self.rate_special != "Dmg_Rate"
                || !self.duration.get().is_finite()
                || self.duration.get() <= 0.
                || !self.rate.get().is_finite()
                || self.rate.get() <= 0.
                || self.no_shield_factors.is_empty()
                || self.has_shield_factors.len() != self.no_shield_factors.len()
                || self
                    .no_shield_factors
                    .iter()
                    .chain(&self.has_shield_factors)
                    .any(|v| !v.get().is_finite() || v.get() < 0.)
            {
                return Err(CombatError::Invalid);
            }
            Ok(())
        }
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ModifierPresenceRelay {
        pub holder: String,
        pub target: String,
        pub special: String,
        pub value: CombatFloat,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ModifierPresenceBuff {
        pub ability: String,
        pub trigger: String,
        pub mark: String,
        pub holder: String,
        pub duration: CombatFloat,
        pub stats: Vec<BoundStat>,
        pub relay: ModifierPresenceRelay,
        pub ignored: Vec<String>,
        pub talent_key: String,
        pub talent_source: String,
    }
    impl ModifierPresenceBuff {
        pub fn validate(&self) -> Result<(), CombatError> {
            if self.ability.is_empty()
                || self.trigger != "OnModifierPresence"
                || self.mark.is_empty()
                || self.holder.is_empty()
                || self.talent_key.is_empty()
                || self.talent_source.is_empty()
                || !self.duration.get().is_finite()
                || self.duration.get() <= 0.
                || self.stats.len() != 1
                || self.ignored.len() > 16
            {
                return Err(CombatError::Invalid);
            }
            for stat in &self.stats {
                if stat.stat.is_empty()
                    || stat.special.is_empty()
                    || stat.actor.is_empty()
                    || (stat.kind != "ratio" && stat.kind != "flat" && stat.kind != "bonus")
                    || !stat.value.get().is_finite()
                {
                    return Err(CombatError::Invalid);
                }
            }
            if self.relay.holder.is_empty()
                || self.relay.target.is_empty()
                || self.relay.special.is_empty()
                || !self.relay.value.get().is_finite()
            {
                return Err(CombatError::Invalid);
            }
            Ok(())
        }
    }
    #[derive(Debug, Clone, Deserialize, Serialize)]
    #[serde(deny_unknown_fields)]
    pub struct SetRow {
        pub id: u32,
        pub affix: Option<u32>,
        pub thresholds: Vec<u8>,
    }
    #[derive(Debug, Clone, Deserialize, Serialize)]
    #[serde(deny_unknown_fields)]
    pub struct WeaponStat {
        pub prop: String,
        pub init: f64,
        pub curve: String,
    }
    impl WeaponStat {
        pub fn validate(&self) -> Result<(), CombatError> {
            if self.prop.is_empty()
                || self.prop.len() > 128
                || !self.init.is_finite()
                || self.curve.is_empty()
                || self.curve.len() > 128
            {
                return Err(CombatError::Invalid);
            }
            Ok(())
        }
    }
    #[derive(Debug, Clone, Deserialize, Serialize)]
    #[serde(deny_unknown_fields)]
    pub struct WeaponRow {
        pub id: u32,
        pub affixes: Vec<u32>,
        #[serde(default)]
        pub weapon_type: Option<String>,
        #[serde(default)]
        pub rank_level: Option<u32>,
        #[serde(default)]
        pub promote_id: Option<u32>,
        #[serde(default)]
        pub gadget_id: Option<u32>,
        #[serde(default)]
        pub main: Option<WeaponStat>,
        #[serde(default)]
        pub sub: Option<WeaponStat>,
    }
    #[derive(Debug, Clone, Deserialize, Serialize)]
    #[serde(deny_unknown_fields)]
    pub struct EquipmentParameters {
        pub schema: u16,
        pub source_version: String,
        pub sources: Vec<SourceDigest>,
        pub affixes: Vec<AffixRow>,
        pub sets: Vec<SetRow>,
        pub weapons: Vec<WeaponRow>,
    }
    impl EquipmentParameters {
        pub fn from_json(bytes: &[u8], version: &str) -> Result<Self, CombatError> {
            if bytes.len() > 8 * 1024 * 1024 {
                return Err(CombatError::Capacity);
            }
            let value: Self = serde_json::from_slice(bytes).map_err(|_| CombatError::Invalid)?;
            value.validate(version)?;
            Ok(value)
        }
        pub fn validate(&self, version: &str) -> Result<(), CombatError> {
            if self.schema != 1
                || self.source_version != version
                || version.trim().is_empty()
                || self.sources.is_empty()
                || self.affixes.len() > 32768
                || self.sets.len() > 4096
                || self.weapons.len() > 4096
            {
                return Err(CombatError::Invalid);
            }
            let mut sources = BTreeSet::new();
            for source in &self.sources {
                if source.path.is_empty()
                    || source.path.starts_with('/')
                    || source.path.split('/').any(|p| p == "..")
                    || source.bytes == 0
                    || source.sha256.len() != 64
                    || !source.sha256.bytes().all(|b| b.is_ascii_hexdigit())
                    || !sources.insert(&source.path)
                {
                    return Err(CombatError::Invalid);
                }
            }
            let mut ids = BTreeSet::new();
            for row in &self.affixes {
                if row.id == 0
                    || !ids.insert((row.id, row.level))
                    || !row.pointer.starts_with('/')
                    || row.parameters.len() > 256
                    || row.properties.len() > 64
                {
                    return Err(CombatError::Invalid);
                }
                if let Some(plan) = &row.tag_bonus
                    && (row.open_config.is_empty()
                        || plan.ability.is_empty()
                        || plan.modifier.is_empty()
                        || plan.bonus.get() < 0.
                        || plan.weapon_types.is_empty()
                        || plan.attack_tags.is_empty()
                        || plan.weapon_types.len() > 16
                        || plan.attack_tags.len() > 128
                        || plan.attack_tags.iter().any(|t| t.is_empty())
                        || plan.weapon_types.iter().any(|t| t.is_empty()))
                {
                    return Err(CombatError::Invalid);
                }
                if let Some(binding) = &row.param_binding {
                    if row.open_config.is_empty()
                        || binding.ability.is_empty()
                        || binding.parameters.is_empty()
                        || binding.parameters.len() > 32
                        || binding.talent_key.is_empty()
                        || binding.talent_source.is_empty()
                    {
                        return Err(CombatError::Invalid);
                    }
                    let mut specials = BTreeSet::new();
                    for param in &binding.parameters {
                        if param.special.is_empty() || !specials.insert(&param.special) {
                            return Err(CombatError::Invalid);
                        }
                    }
                }
                if let Some(buff) = &row.skill_buff {
                    if row.open_config.is_empty()
                        || buff.ability.is_empty()
                        || buff.trigger != "OnSkillUse"
                        || buff.duration.get() <= 0.
                        || buff.stats.is_empty()
                        || buff.stats.len() > 16
                        || buff.talent_key.is_empty()
                        || buff.talent_source.is_empty()
                    {
                        return Err(CombatError::Invalid);
                    }
                    for stat in &buff.stats {
                        if stat.stat.is_empty()
                            || stat.special.is_empty()
                            || stat.actor.is_empty()
                            || (stat.kind != "ratio" && stat.kind != "flat" && stat.kind != "bonus")
                        {
                            return Err(CombatError::Invalid);
                        }
                    }
                }
                if let Some(buff) = &row.killing_buff {
                    if row.open_config.is_empty()
                        || buff.ability.is_empty()
                        || buff.trigger != "OnKill"
                        || buff.duration.get() <= 0.
                        || buff.stats.is_empty()
                        || buff.stats.len() > 16
                        || buff.talent_key.is_empty()
                        || buff.talent_source.is_empty()
                    {
                        return Err(CombatError::Invalid);
                    }
                    for stat in &buff.stats {
                        if stat.stat.is_empty()
                            || stat.special.is_empty()
                            || stat.actor.is_empty()
                            || (stat.kind != "ratio" && stat.kind != "flat" && stat.kind != "bonus")
                        {
                            return Err(CombatError::Invalid);
                        }
                    }
                }
                if let Some(buff) = &row.reaction_buff {
                    if row.open_config.is_empty()
                        || buff.ability.is_empty()
                        || buff.trigger != "OnReaction"
                        || buff.duration.get() <= 0.
                        || buff.stats.is_empty()
                        || buff.stats.len() > 16
                        || buff.talent_key.is_empty()
                        || buff.talent_source.is_empty()
                    {
                        return Err(CombatError::Invalid);
                    }
                    for stat in &buff.stats {
                        if stat.stat.is_empty()
                            || stat.special.is_empty()
                            || stat.actor.is_empty()
                            || (stat.kind != "ratio" && stat.kind != "flat" && stat.kind != "bonus")
                        {
                            return Err(CombatError::Invalid);
                        }
                    }
                }
                if let Some(buff) = &row.predicate_buff {
                    if row.open_config.is_empty()
                        || buff.ability.is_empty()
                        || buff.trigger != "OnHpBelow"
                        || !(buff.threshold.get() > 0. && buff.threshold.get() < 1.)
                        || buff.duration.get() <= 0.
                        || buff.stats.is_empty()
                        || buff.stats.len() > 16
                        || buff.talent_key.is_empty()
                        || buff.talent_source.is_empty()
                    {
                        return Err(CombatError::Invalid);
                    }
                    for stat in &buff.stats {
                        if stat.stat.is_empty()
                            || stat.special.is_empty()
                            || stat.actor.is_empty()
                            || (stat.kind != "ratio" && stat.kind != "flat" && stat.kind != "bonus")
                        {
                            return Err(CombatError::Invalid);
                        }
                    }
                }
                if let Some(buff) = &row.global_value_buff {
                    if row.open_config.is_empty()
                        || buff.ability.is_empty()
                        || buff.trigger != "OnGlobalValueSteps"
                        || buff.global_value_key.is_empty()
                        || buff.global_value_key.len() > 128
                        || !buff.threshold_low.get().is_finite()
                        || !buff.threshold_high.get().is_finite()
                        || buff.threshold_low.get() >= buff.threshold_high.get()
                        || !buff.duration.get().is_finite()
                        || buff.duration.get() <= 0.
                        || buff.stats.is_empty()
                        || buff.stats.len() > 16
                        || buff.talent_key.is_empty()
                        || buff.talent_source.is_empty()
                    {
                        return Err(CombatError::Invalid);
                    }
                    for stat in &buff.stats {
                        if stat.stat.is_empty()
                            || stat.special.is_empty()
                            || stat.actor.is_empty()
                            || (stat.kind != "ratio" && stat.kind != "flat" && stat.kind != "bonus")
                        {
                            return Err(CombatError::Invalid);
                        }
                    }
                }
                if let Some(buff) = &row.modify_damage_buff
                    && (row.open_config.is_empty()
                        || buff.ability.is_empty()
                        || buff.attack_tags.is_empty()
                        || buff.attack_tags.len() > 128
                        || buff
                            .attack_tags
                            .iter()
                            .any(|t| t.is_empty() || t.len() > 128)
                        || buff.bonus.get() < 0.
                        || buff.talent_key.is_empty()
                        || buff.talent_source.is_empty())
                {
                    return Err(CombatError::Invalid);
                }
                if let Some(buff) = &row.modify_damage_modifier_buff
                    && (row.open_config.is_empty()
                        || buff.ability.is_empty()
                        || buff.attack_tags.is_empty()
                        || buff.attack_tags.len() > 128
                        || buff
                            .attack_tags
                            .iter()
                            .any(|t| t.is_empty() || t.len() > 128)
                        || buff.bonus.get() < 0.
                        || buff.talent_key.is_empty()
                        || buff.talent_source.is_empty())
                {
                    return Err(CombatError::Invalid);
                }
                if let Some(buff) = &row.relay_consumer_buff {
                    if row.open_config.is_empty()
                        || buff.ability.is_empty()
                        || buff.talent_key.is_empty()
                        || buff.talent_source.is_empty()
                        || buff.relay_target.is_empty()
                        || buff.relay_max_distance.get() <= 0.0
                        || !buff.relay_max_distance.get().is_finite()
                        || !buff.duration.get().is_finite()
                        || buff.duration.get() <= 0.
                        || buff.stats.is_empty()
                        || buff.stats.len() > 16
                        || buff.ignored.len() > 16
                    {
                        return Err(CombatError::Invalid);
                    }
                    let contract = BuffContract::find(&buff.ability, &buff.trigger)?;
                    if contract.relay_target.as_ref() != Some(&buff.relay_target)
                        || !contract.matches(&buff.stats, &buff.ignored)
                    {
                        return Err(CombatError::Invalid);
                    }
                    for stat in &buff.stats {
                        if stat.stat.is_empty()
                            || stat.special.is_empty()
                            || stat.actor.is_empty()
                            || (stat.kind != "ratio" && stat.kind != "flat" && stat.kind != "bonus")
                            || !stat.value.get().is_finite()
                        {
                            return Err(CombatError::Invalid);
                        }
                    }
                }
                if let Some(buff) = &row.low_hp_gate_buff
                    && (row.open_config.is_empty()
                        || buff.ability.is_empty()
                        || buff.talent_key.is_empty()
                        || buff.talent_source.is_empty()
                        || !BuffContract::find(&buff.ability, &buff.trigger).is_ok_and(|c| {
                            c.state_group.as_ref() == Some(&buff.state_group)
                                && c.attack_tags == buff.attack_tags
                        })
                        || !buff.threshold.get().is_finite()
                        || !(buff.threshold.get() > 0. && buff.threshold.get() < 1.)
                        || !buff.ratio.get().is_finite()
                        || buff.ratio.get() < 0.
                        || buff.normalize_end.get() <= 0.0
                        || buff.endure.get() < 0.0)
                {
                    return Err(CombatError::Invalid);
                }
                if let Some(buff) = &row.hp_event_buff {
                    if row.open_config.is_empty()
                        || buff.ability.is_empty()
                        || buff.talent_key.is_empty()
                        || buff.talent_source.is_empty()
                        || !buff.duration.get().is_finite()
                        || buff.duration.get() <= 0.
                        || !BuffContract::find(&buff.ability, &buff.trigger)?
                            .matches(&buff.stats, &buff.ignored)
                    {
                        return Err(CombatError::Invalid);
                    }
                }
                if let Some(buff) = &row.shield_branch_buff {
                    if row.open_config.is_empty() {
                        return Err(CombatError::Invalid);
                    }
                    buff.validate()?;
                }
                if let Some(buff) = &row.modifier_presence_buff {
                    if row.open_config.is_empty() {
                        return Err(CombatError::Invalid);
                    }
                    buff.validate()?;
                }
                let mut properties = BTreeSet::new();
                for p in &row.properties {
                    if p.property == "FIGHT_PROP_NONE" && p.value.is_some_and(|v| v.get() != 0.) {
                        return Err(CombatError::Invalid);
                    }
                    if p.property != "FIGHT_PROP_NONE"
                        && (!properties.insert(&p.property) || p.value.is_none())
                    {
                        return Err(CombatError::Invalid);
                    }
                }
            }
            let mut sets = BTreeSet::new();
            for set in &self.sets {
                if set.id == 0
                    || !sets.insert(set.id)
                    || set.thresholds.is_empty()
                    || set.thresholds.windows(2).any(|w| w[0] >= w[1])
                    || set
                        .thresholds
                        .iter()
                        .any(|n| *n == 0 || *n > crate::profile::rules().values.artifact_slots)
                {
                    return Err(CombatError::Invalid);
                }
                if let Some(affix) = set.affix {
                    for level in 0..set.thresholds.len() {
                        if !ids.contains(&(affix, level as u8)) {
                            return Err(CombatError::Invalid);
                        }
                    }
                }
            }
            let mut weapons = BTreeSet::new();
            for weapon in &self.weapons {
                if weapon.id == 0 || !weapons.insert(weapon.id) || weapon.affixes.len() > 8 {
                    return Err(CombatError::Invalid);
                }
                if let Some(main) = &weapon.main {
                    main.validate()?;
                }
                if let Some(sub) = &weapon.sub {
                    sub.validate()?;
                }
            }
            Ok(())
        }
        pub fn refined_affix(&self, id: u32, refinement: u8) -> Result<&AffixRow, CombatError> {
            self.affix(id, refinement.checked_sub(1).ok_or(CombatError::Invalid)?)
        }
        pub fn affix(&self, id: u32, level: u8) -> Result<&AffixRow, CombatError> {
            let row = self
                .affixes
                .iter()
                .find(|r| r.id == id && r.level == level)
                .ok_or(CombatError::Unsupported)?;
            if let Some(binding) = &row.param_binding {
                binding.validate_parameters(&row.parameters)?;
            }
            Ok(row)
        }
        pub fn weapon_row(&self, id: u32) -> Result<&WeaponRow, CombatError> {
            self.weapons
                .iter()
                .find(|w| w.id == id)
                .ok_or_else(|| CombatError::Unsupported)
        }
    }
}

pub mod talent_parameters {
    use crate::{core::*, versions::element_parameters::SourceDigest};
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeSet;
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct TalentRow {
        pub proud_skill: u32,
        pub group: u32,
        pub level: u16,
        pub parameters: Vec<CombatFloat>,
        #[serde(default)]
        pub descriptors: Vec<u32>,
        pub pointer: String,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct TalentParameters {
        pub schema: u16,
        pub source_version: String,
        pub sources: Vec<SourceDigest>,
        pub rows: Vec<TalentRow>,
    }
    impl TalentParameters {
        pub fn from_json(bytes: &[u8], expected_version: &str) -> Result<Self, CombatError> {
            if bytes.len() > 16 * 1024 * 1024 {
                return Err(CombatError::Capacity);
            }
            let profile: Self = serde_json::from_slice(bytes).map_err(|_| CombatError::Invalid)?;
            profile.validate(expected_version)?;
            Ok(profile)
        }
        pub fn validate(&self, expected_version: &str) -> Result<(), CombatError> {
            if self.schema != 1
                || self.source_version.trim().is_empty()
                || self.source_version != expected_version
                || self.sources.is_empty()
                || self.sources.len() > 16
                || self.rows.is_empty()
                || self.rows.len() > 65536
            {
                return Err(CombatError::Invalid);
            }
            let mut paths = BTreeSet::new();
            for source in &self.sources {
                if source.path.is_empty()
                    || source.path.starts_with('/')
                    || source.path.split('/').any(|p| p == "..")
                    || source.sha256.len() != 64
                    || !source.sha256.bytes().all(|b| b.is_ascii_hexdigit())
                    || source.bytes == 0
                    || !paths.insert(source.path.as_str())
                {
                    return Err(CombatError::Invalid);
                }
            }
            let mut identities = BTreeSet::new();
            let mut groups = BTreeSet::new();
            for row in &self.rows {
                if row.proud_skill == 0
                    || row.group == 0
                    || row.level == 0
                    || row.parameters.is_empty()
                    || row.parameters.len() > 256
                    || row.descriptors.len() > 256
                    || !row.pointer.starts_with('/')
                    || !identities.insert((row.proud_skill, row.level))
                    || !groups.insert((row.group, row.level))
                {
                    return Err(CombatError::Invalid);
                }
            }
            Ok(())
        }
        pub fn parameters_by_group(
            &self,
            group: u32,
            level: u16,
        ) -> Result<&[CombatFloat], CombatError> {
            if group == 0 || level == 0 {
                return Err(CombatError::Invalid);
            }
            let mut rows = self
                .rows
                .iter()
                .filter(|r| r.group == group && r.level == level);
            let row = rows.next().ok_or_else(|| CombatError::Unsupported)?;
            if rows.next().is_some() {
                return Err(CombatError::Invalid);
            }
            Ok(row.parameters.as_slice())
        }
    }
}

pub mod talent_values {
    use crate::{core::*, versions::element_parameters::SourceDigest};
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeSet;
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct TalentValue {
        pub ability: String,
        pub special: String,
        pub proud_skill: u32,
        pub group: u32,
        pub level: u16,
        pub value: CombatFloat,
        pub talent_key: String,
        pub proud_pointer: String,
        pub action_pointer: String,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct TalentValues {
        pub schema: u16,
        pub source_version: String,
        pub sources: Vec<SourceDigest>,
        pub rows: Vec<TalentValue>,
    }
    impl TalentValues {
        pub fn from_json(bytes: &[u8], expected_version: &str) -> Result<Self, CombatError> {
            if bytes.len() > 16 * 1024 * 1024 {
                return Err(CombatError::Capacity);
            }
            let profile: Self = serde_json::from_slice(bytes).map_err(|_| CombatError::Invalid)?;
            profile.validate(expected_version)?;
            Ok(profile)
        }
        pub fn validate(&self, expected_version: &str) -> Result<(), CombatError> {
            if self.schema != 1
                || self.source_version.trim().is_empty()
                || self.source_version != expected_version
                || self.sources.is_empty()
                || self.sources.len() > 4096
                || self.rows.is_empty()
                || self.rows.len() > 1_000_000
            {
                return Err(CombatError::Invalid);
            }
            let mut paths = BTreeSet::new();
            for source in &self.sources {
                if source.path.is_empty()
                    || source.path.starts_with('/')
                    || source.path.split('/').any(|p| p == "..")
                    || source.sha256.len() != 64
                    || !source.sha256.bytes().all(|b| b.is_ascii_hexdigit())
                    || source.bytes == 0
                    || !paths.insert(source.path.as_str())
                {
                    return Err(CombatError::Invalid);
                }
            }
            let mut identities = BTreeSet::new();
            for row in &self.rows {
                if row.ability.is_empty()
                    || row.special.is_empty()
                    || row.proud_skill == 0
                    || row.group == 0
                    || row.level == 0
                    || row.talent_key.is_empty()
                    || !row.proud_pointer.starts_with('/')
                    || !row.action_pointer.starts_with('/')
                    || !identities.insert((
                        row.ability.as_str(),
                        row.special.as_str(),
                        row.group,
                        row.level,
                    ))
                {
                    return Err(CombatError::Invalid);
                }
            }
            Ok(())
        }
        pub fn value_for(
            &self,
            ability: &str,
            special: &str,
            group: u32,
            level: u16,
        ) -> Result<CombatFloat, CombatError> {
            if ability.is_empty() || special.is_empty() || group == 0 || level == 0 {
                return Err(CombatError::Invalid);
            }
            let mut rows = self.rows.iter().filter(|r| {
                r.ability == ability && r.special == special && r.group == group && r.level == level
            });
            let row = rows.next().ok_or_else(|| CombatError::Unsupported)?;
            if rows.next().is_some() {
                return Err(CombatError::Invalid);
            }
            Ok(row.value)
        }
    }
}
