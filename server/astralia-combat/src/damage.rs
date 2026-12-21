pub mod crit {
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CombatRng {
        state: u64,
        #[serde(skip)]
        shared_critical: Option<Option<u64>>,
    }
    impl CombatRng {
        pub fn seeded(seed: u64) -> Self {
            Self {
                state: seed,
                shared_critical: None,
            }
        }
        fn next(&mut self) -> u64 {
            self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
            let mut n = self.state;
            n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
            n ^ (n >> 31)
        }
        pub fn unit(&mut self) -> f64 {
            ((self.next() >> 11) as f64) / ((1u64 << 53) as f64)
        }
    }
}

pub mod mechanics {
    use crate::core::*;
    pub fn provenance() -> Provenance {
        Provenance {
            source: module_path!().into(),
            knowledge: Knowledge::Known,
            parity: ParityLevel::ImplementedUnverified,
        }
    }
}

pub mod modifiers {
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
    pub enum HitAdjustment {
        DefenseReduction,
        DefenseIgnore,
        ResistanceShred,
        ReactionBonus,
    }
}

pub mod rounding {
    use crate::core::{CombatError, CombatFloat};
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    pub enum Precision {
        F32,
        F64,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    pub enum Rounding {
        None,
        Floor,
        Ceil,
        NearestAwayFromZero,
        Truncate,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    pub struct NumericPolicy {
        pub precision: Precision,
        pub rounding: Rounding,
    }
    impl NumericPolicy {
        pub fn apply(self, raw: f64) -> Result<f64, CombatError> {
            CombatFloat::new(raw)?;
            let precise = match self.precision {
                Precision::F32 => f64::from(raw as f32),
                Precision::F64 => raw,
            };
            CombatFloat::new(precise)?;
            let rounded = match self.rounding {
                Rounding::None => precise,
                Rounding::Floor => precise.floor(),
                Rounding::Ceil => precise.ceil(),
                Rounding::NearestAwayFromZero => precise.round(),
                Rounding::Truncate => precise.trunc(),
            };
            Ok(CombatFloat::new(rounded)?.get())
        }
    }
}

pub mod inputs {
    use crate::{
        core::*,
        formula::{FormulaContext, Variable},
    };
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct DamageInputs {
        pub attacker_level: u16,
        pub target_level: u16,
        pub attacker_stats: Vec<StatValue>,
        pub target_stats: Vec<StatValue>,
        pub resources: Vec<ResourceState>,
    }
    impl DamageInputs {
        pub fn apply_to_attacker(
            &self,
            entity: &mut EntityCombatState,
            preserve_hp_ratio: bool,
        ) -> Result<(), CombatError> {
            self.validate()?;
            entity.validate()?;
            let maximum = self
                .attacker_stats
                .iter()
                .find(|row| row.stat == Stat::Hp)
                .ok_or(CombatError::MissingStat(Stat::Hp))?
                .value;
            if maximum.get() <= 0. {
                return Err(CombatError::Invalid);
            }
            let mut next = entity.clone();
            next.level = self.attacker_level;
            next.stats = self.attacker_stats.clone();
            next.resources = self.resources.clone();
            next.current_hp = CombatFloat::new(if preserve_hp_ratio {
                next.current_hp.get() / next.max_hp.get() * maximum.get()
            } else {
                next.current_hp.get().min(maximum.get())
            })?;
            next.max_hp = maximum;
            next.validate()?;
            *entity = next;
            Ok(())
        }
        pub fn validate(&self) -> Result<(), CombatError> {
            if self.attacker_level == 0 || self.target_level == 0 {
                return Err(CombatError::Invalid);
            }
            for stats in [&self.attacker_stats, &self.target_stats] {
                let mut seen = std::collections::BTreeSet::new();
                if stats.iter().any(|r| !seen.insert(r.stat)) {
                    return Err(CombatError::Invalid);
                }
            }
            let mut ids = std::collections::BTreeSet::new();
            for r in &self.resources {
                if !ids.insert(r.id)
                    || r.min.get() > r.max.get()
                    || r.value.get() < r.min.get()
                    || r.value.get() > r.max.get()
                {
                    return Err(CombatError::Invalid);
                }
            }
            Ok(())
        }
    }
    impl FormulaContext for DamageInputs {
        fn stat(&mut self, s: Stat) -> Result<f64, CombatError> {
            self.attacker_stats
                .iter()
                .find(|r| r.stat == s)
                .map(|r| r.value.get())
                .ok_or(CombatError::MissingStat(s))
        }
        fn target_stat(&mut self, s: Stat) -> Result<f64, CombatError> {
            self.target_stats
                .iter()
                .find(|r| r.stat == s)
                .map(|r| r.value.get())
                .ok_or(CombatError::MissingStat(s))
        }
        fn variable(&mut self, v: &Variable) -> Result<f64, CombatError> {
            match v {
                Variable::AttackerLevel => Ok(f64::from(self.attacker_level)),
                Variable::TargetLevel => Ok(f64::from(self.target_level)),
                Variable::Resource(id) => self
                    .resources
                    .iter()
                    .find(|r| r.id == *id)
                    .map(|r| r.value.get())
                    .ok_or(CombatError::MissingResource(*id)),
                _ => Err(CombatError::Unsupported),
            }
        }
    }
}

pub mod instance {
    use crate::elemental::reactions::ReactionKind;
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub enum CalculationKind {
        ExplicitPipeline,
        Talent,
        Amplifying(ReactionKind),
        Additive(ReactionKind),
        Transformative(ReactionKind),
        DirectReaction(ReactionKind),
        RankedReaction(ReactionKind),
        TrueDamage,
        Fall,
        Environment,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub enum DamageOrigin {
        Character,
        Reaction,
        Environment,
    }
}
