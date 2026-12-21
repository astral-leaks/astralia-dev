use crate::{core::*, damage::inputs::DamageInputs};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ArtifactSlot {
    Flower,
    Feather,
    Sands,
    Goblet,
    Circlet,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EquipmentProperty {
    Add(Stat),
    PercentOfBase { base: Stat, total: Stat },
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EquipmentContribution {
    pub property: EquipmentProperty,
    pub value: CombatFloat,
    pub provenance: Provenance,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    pub item_id: Option<u32>,
    pub slot: ArtifactSlot,
    pub set_id: Option<u32>,
    #[serde(default)]
    pub set_activation_counts: Vec<u8>,
    pub contributions: Vec<EquipmentContribution>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactLoadout {
    pub artifacts: Vec<Artifact>,
}
impl ArtifactLoadout {
    pub fn apply(&self, unequipped: &DamageInputs) -> Result<DamageInputs, CombatError> {
        unequipped.validate()?;
        let mut slots = BTreeSet::new();
        let mut sets = BTreeMap::new();
        let mut additions: BTreeMap<Stat, f64> = BTreeMap::new();
        for artifact in &self.artifacts {
            if artifact.item_id == Some(0)
                || !slots.insert(artifact.slot)
                || artifact.contributions.is_empty()
            {
                return Err(CombatError::Invalid);
            }
            if let Some(set) = artifact.set_id {
                if artifact.set_activation_counts.is_empty()
                    || artifact
                        .set_activation_counts
                        .iter()
                        .any(|n| *n == 0 || *n > crate::profile::rules().values.artifact_slots)
                {
                    return Err(CombatError::Invalid);
                }
                let entry = sets
                    .entry(set)
                    .or_insert((0, artifact.set_activation_counts.clone()));
                if entry.1 != artifact.set_activation_counts {
                    return Err(CombatError::Invalid);
                }
                entry.0 += 1;
            }
            for row in &artifact.contributions {
                row.provenance.executable()?;
                if row.value.get() < 0.0 {
                    return Err(CombatError::Invalid);
                }
                let (stat, value) = match row.property {
                    EquipmentProperty::Add(stat) => {
                        if matches!(
                            stat,
                            Stat::BaseHp | Stat::BaseAtk | Stat::BaseDef | Stat::Property(_)
                        ) {
                            return Err(CombatError::Invalid);
                        }
                        (stat, row.value.get())
                    }
                    EquipmentProperty::PercentOfBase { base, total } => {
                        if !matches!(
                            (base, total),
                            (Stat::BaseHp, Stat::Hp)
                                | (Stat::BaseAtk, Stat::Atk)
                                | (Stat::BaseDef, Stat::Def)
                        ) {
                            return Err(CombatError::Invalid);
                        }
                        let value = unequipped
                            .attacker_stats
                            .iter()
                            .find(|s| s.stat == base)
                            .ok_or(CombatError::MissingStat(base))?
                            .value
                            .get();
                        (total, value * row.value.get())
                    }
                };
                *additions.entry(stat).or_default() += value;
            }
        }
        if sets
            .values()
            .any(|(count, thresholds)| thresholds.iter().any(|n| *count >= *n))
        {
            return Err(CombatError::Unsupported);
        }
        let mut result = unequipped.clone();
        for (stat, addition) in additions {
            let row = result
                .attacker_stats
                .iter_mut()
                .find(|s| s.stat == stat)
                .ok_or(CombatError::MissingStat(stat))?;
            row.value = CombatFloat::new(row.value.get() + addition)?;
        }
        result.validate()?;
        Ok(result)
    }
}
