use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
macro_rules! ids {
    ($($id:ident),+ $(,)?) => {$ (
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        pub struct $id(pub u64);
    )+};
}
ids!(EntityId, AbilityId, ResourceId);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Element {
    Physical,
    Pyro,
    Hydro,
    Electro,
    Cryo,
    Dendro,
    Anemo,
    Geo,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DamageType {
    Normal,
    Charged,
    Plunging,
    ElementalSkill,
    ElementalBurst,
    Reaction,
    DoT,
    Summon,
    CoordinatedAttack,
    Fall,
    Environment,
    TrueDamage,
    Special,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Stat {
    BaseHp,
    BaseAtk,
    BaseDef,
    Hp,
    Atk,
    Def,
    ElementalMastery,
    EnergyRecharge,
    CritRate,
    CritDmg,
    HealingBonus,
    IncomingHealingBonus,
    ShieldStrength,
    AttackSpeed,
    MovementSpeed,
    StaminaConsumption,
    SkillCooldownReduction,
    AllDamageBonus,
    AttackDamageBonus(DamageType),
    DamageBonus(Element),
    Resistance(Element),
    Property(u32),
    DamageTakenReduction,
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct CombatFloat(f64);
impl CombatFloat {
    pub fn duration_micros(self) -> Result<u64, CombatError> {
        let micros = (self.get() * 1_000_000.0).round();
        if !micros.is_finite() || micros < 1.0 || micros >= u64::MAX as f64 {
            return Err(CombatError::Invalid);
        }
        Ok(micros as u64)
    }
    pub const ZERO: Self = Self(0.0);
    pub const ONE: Self = Self(1.0);
    pub fn new(value: f64) -> Result<Self, CombatError> {
        if value.is_finite() {
            Ok(Self(value))
        } else {
            Err(CombatError::NonFinite)
        }
    }
    pub fn get(self) -> f64 {
        self.0
    }
}
impl TryFrom<f64> for CombatFloat {
    type Error = CombatError;
    fn try_from(value: f64) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}
impl From<CombatFloat> for f64 {
    fn from(v: CombatFloat) -> Self {
        v.0
    }
}
impl Default for CombatFloat {
    fn default() -> Self {
        Self(0.0)
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatValue {
    pub stat: Stat,
    pub value: CombatFloat,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResourceState {
    pub id: ResourceId,
    pub min: CombatFloat,
    pub max: CombatFloat,
    pub value: CombatFloat,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntityCombatState {
    pub id: EntityId,
    pub level: u16,
    pub current_hp: CombatFloat,
    pub max_hp: CombatFloat,
    pub energy: CombatFloat,
    pub max_energy: CombatFloat,
    pub stats: Vec<StatValue>,
    pub resources: Vec<ResourceState>,
    pub on_field: bool,
    pub constellation: u8,
    pub refinement: u8,
}
impl EntityCombatState {
    pub fn validate(&self) -> Result<(), CombatError> {
        if self.id.0 == 0
            || self.level == 0
            || self.max_hp.get() <= 0.0
            || self.current_hp.get() < 0.0
            || self.current_hp.get() > self.max_hp.get()
            || self.energy.get() < 0.0
            || self.energy.get() > self.max_energy.get()
            || self.constellation > crate::profile::rules().values.max_constellation
            || !(1..=crate::profile::rules().values.max_refinement).contains(&self.refinement)
        {
            return Err(CombatError::Invalid);
        }
        let mut seen = std::collections::BTreeSet::new();
        for row in &self.stats {
            if !seen.insert(row.stat) {
                return Err(CombatError::Invalid);
            }
        }
        seen.clear();
        let mut resources = std::collections::BTreeSet::new();
        for r in &self.resources {
            if !resources.insert(r.id)
                || r.min.get() > r.max.get()
                || r.value.get() < r.min.get()
                || r.value.get() > r.max.get()
            {
                return Err(CombatError::Invalid);
            }
        }
        Ok(())
    }
    pub fn stat(&self, stat: Stat) -> Result<f64, CombatError> {
        self.stats
            .iter()
            .find(|r| r.stat == stat)
            .map(|r| r.value.get())
            .ok_or(CombatError::MissingStat(stat))
    }
    pub fn stat_map(&self) -> BTreeMap<Stat, f64> {
        self.stats.iter().map(|r| (r.stat, r.value.get())).collect()
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Knowledge {
    Known,
    Inferred,
    Unknown,
    NeedsVerification,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ParityLevel {
    Unimplemented,
    ImplementedUnverified,
    PartiallyVerified,
    Verified,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    pub source: String,
    pub knowledge: Knowledge,
    pub parity: ParityLevel,
}
impl Provenance {
    pub fn executable(&self) -> Result<(), CombatError> {
        if self.source.trim().is_empty() {
            return Err(CombatError::Invalid);
        }
        if matches!(
            self.knowledge,
            Knowledge::Unknown | Knowledge::NeedsVerification
        ) || self.parity == ParityLevel::Unimplemented
        {
            return Err(CombatError::Unsupported);
        }
        Ok(())
    }
}
#[derive(Debug, PartialEq)]
pub enum CombatError {
    NonFinite,
    Invalid,
    MissingStat(Stat),
    MissingResource(ResourceId),
    Unsupported,
    Capacity,
    TimeOverflow,
    ExpressionBudget,
}
impl std::fmt::Display for CombatError {
    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Ok(())
    }
}
impl std::error::Error for CombatError {}
