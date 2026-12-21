pub mod artifact;
pub mod profile;

pub mod bond_of_life {
    use crate::{core::*, time::CombatTime};
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct BondSource {
        pub source: EntityId,
        pub amount: CombatFloat,
        pub expires: Option<CombatTime>,
    }
    #[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
    pub struct BondOfLifeState {
        pub sources: Vec<BondSource>,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub enum MaxHpChangePolicy {
        PreserveAbsolute,
        PreserveRatio,
    }
    impl BondOfLifeState {
        pub fn amount(&self) -> Result<f64, CombatError> {
            let mut total = 0.0;
            for s in &self.sources {
                if s.source.0 == 0 || s.amount.get() < 0.0 {
                    return Err(CombatError::Invalid);
                }
                total = CombatFloat::new(total + s.amount.get())?.get();
            }
            Ok(total)
        }
        pub fn ratio(&self, max_hp: CombatFloat) -> Result<f64, CombatError> {
            if max_hp.get() <= 0.0 {
                return Err(CombatError::Invalid);
            }
            Ok(CombatFloat::new(self.amount()? / max_hp.get())?.get())
        }
        pub fn gain(
            &mut self,
            entry: BondSource,
            absolute_cap: CombatFloat,
        ) -> Result<f64, CombatError> {
            let total = self.amount()?;
            if entry.source.0 == 0 || entry.amount.get() < 0.0 || absolute_cap.get() < total {
                return Err(CombatError::Invalid);
            }
            let gained = entry.amount.get().min(absolute_cap.get() - total);
            if gained > 0.0 {
                self.sources.push(BondSource {
                    amount: CombatFloat::new(gained)?,
                    ..entry
                });
            }
            Ok(gained)
        }
        pub fn consume(&mut self, requested: CombatFloat) -> Result<f64, CombatError> {
            self.amount()?;
            if requested.get() < 0.0 {
                return Err(CombatError::Invalid);
            }
            let mut left = requested.get();
            let mut consumed = 0.0;
            let mut next = self.sources.clone();
            for s in &mut next {
                let part = left.min(s.amount.get());
                s.amount = CombatFloat::new(s.amount.get() - part)?;
                left -= part;
                consumed += part;
            }
            next.retain(|s| s.amount.get() > 0.0);
            self.sources = next;
            Ok(consumed)
        }
        pub fn clear_with_healing(
            &mut self,
            healing: CombatFloat,
        ) -> Result<(f64, f64), CombatError> {
            let cleared = self.consume(healing)?;
            Ok((cleared, healing.get() - cleared))
        }
        pub fn expire(&mut self, now: CombatTime) {
            self.sources
                .retain(|s| s.expires.is_none_or(|end| now < end));
        }
        pub fn rebase(
            &mut self,
            old_hp: CombatFloat,
            new_hp: CombatFloat,
            policy: MaxHpChangePolicy,
        ) -> Result<(), CombatError> {
            self.amount()?;
            if old_hp.get() <= 0.0 || new_hp.get() <= 0.0 {
                return Err(CombatError::Invalid);
            }
            if policy == MaxHpChangePolicy::PreserveRatio {
                let mut next = self.clone();
                for s in &mut next.sources {
                    s.amount = CombatFloat::new(s.amount.get() * (new_hp.get() / old_hp.get()))?;
                }
                next.amount()?;
                *self = next;
            }
            Ok(())
        }
    }
}
pub mod character;
pub mod core;
pub mod damage;
pub mod elemental;

pub mod environment {
    use crate::core::*;
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct EnvironmentRule {
        pub provenance: Provenance,
    }
    impl EnvironmentRule {
        pub fn validate(&self) -> Result<(), CombatError> {
            self.provenance.executable()
        }
        pub fn new() -> Result<Self, CombatError> {
            let rule = Self {
                provenance: Provenance {
                    source: module_path!().into(),
                    knowledge: Knowledge::Known,
                    parity: ParityLevel::ImplementedUnverified,
                },
            };
            rule.validate()?;
            Ok(rule)
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct CorrosionProfile {
        pub ratio_per_tick: CombatFloat,
        pub flat_per_tick: CombatFloat,
        pub off_field_threshold: CombatFloat,
        pub ticks: u32,
        pub interval: crate::time::CombatDuration,
    }
    impl CorrosionProfile {
        pub fn rifthound() -> Result<Self, CombatError> {
            let v = &crate::profile::rules().values;
            Ok(Self {
                ratio_per_tick: CombatFloat::new(v.corrosion_ratio)?,
                flat_per_tick: CombatFloat::ZERO,
                off_field_threshold: CombatFloat::new(v.corrosion_off_field_threshold)?,
                ticks: v.corrosion_ticks,
                interval: crate::time::CombatDuration(v.corrosion_interval_micros),
            })
        }
    }
    pub fn evaluate_corrosion_tick(
        rule: &EnvironmentRule,
        target_max_hp: CombatFloat,
        ratio_per_tick: CombatFloat,
    ) -> Result<CombatFloat, CombatError> {
        rule.validate()?;
        if target_max_hp.get() <= 0.0 || ratio_per_tick.get() < 0.0 {
            return Err(CombatError::Invalid);
        }
        CombatFloat::new(target_max_hp.get() * ratio_per_tick.get())
    }
}
pub mod equipment;
pub mod formula;
pub mod healing;

pub mod resonance {
    use crate::core::*;
    pub fn has_elemental_pair(elements: &[Option<Element>], element: Element) -> bool {
        elements.len() == crate::profile::rules().values.party_capacity
            && elements.iter().all(Option::is_some)
            && elements
                .iter()
                .filter(|&&item| item == Some(element))
                .count()
                >= 2
    }
}

pub mod time {
    use crate::core::CombatError;
    use serde::{Deserialize, Serialize};
    #[derive(
        Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
    )]
    pub struct CombatTime(pub u64);
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CombatDuration(pub u64);
    impl CombatTime {
        pub fn checked_add(self, duration: CombatDuration) -> Result<Self, CombatError> {
            self.0
                .checked_add(duration.0)
                .map(Self)
                .ok_or(CombatError::TimeOverflow)
        }
    }
}
pub mod versions;
pub mod weapon;
