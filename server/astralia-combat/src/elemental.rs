pub mod constructs {
    use crate::{
        core::*,
        time::{CombatDuration, CombatTime},
    };
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeMap;
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
    pub struct ConstructId(pub u64);
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ConstructRule {
        pub provenance: Provenance,
    }
    impl ConstructRule {
        pub fn validate(&self) -> Result<(), CombatError> {
            self.provenance.executable()
        }
        pub fn new() -> Result<Self, CombatError> {
            let rule = Self {
                provenance: Provenance {
                    source: module_path!().into(),
                    knowledge: Knowledge::Inferred,
                    parity: ParityLevel::ImplementedUnverified,
                },
            };
            rule.validate()?;
            Ok(rule)
        }
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct Construct {
        pub id: ConstructId,
        pub owner: EntityId,
        pub geo: bool,
        pub placed_at: CombatTime,
        pub expires_at: Option<CombatTime>,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct PlaceResult {
        pub id: ConstructId,
        pub destroyed_oldest: Option<ConstructId>,
    }
    #[derive(Debug, Clone)]
    pub struct ConstructRuntime {
        rule: ConstructRule,
        constructs: BTreeMap<ConstructId, Construct>,
        now: CombatTime,
        next_id: u64,
        max_geo: usize,
        capacity: usize,
    }
    impl ConstructRuntime {
        pub fn new(
            rule: ConstructRule,
            max_geo: usize,
            capacity: usize,
        ) -> Result<Self, CombatError> {
            rule.validate()?;
            if max_geo == 0 || max_geo > 64 || capacity == 0 {
                return Err(CombatError::Invalid);
            }
            Ok(Self {
                rule,
                constructs: BTreeMap::new(),
                now: CombatTime(0),
                next_id: 1,
                max_geo,
                capacity,
            })
        }
        pub fn now(&self) -> CombatTime {
            self.now
        }
        pub fn contains(&self, id: ConstructId) -> bool {
            self.constructs.contains_key(&id)
        }
        pub fn advance_to(&mut self, at: CombatTime) -> Result<(), CombatError> {
            self.rule.validate()?;
            if at < self.now {
                return Err(CombatError::Invalid);
            }
            self.constructs
                .retain(|_, c| c.expires_at.is_none_or(|end| at < end));
            self.now = at;
            Ok(())
        }
        pub fn place(
            &mut self,
            owner: EntityId,
            geo: bool,
            lifetime: Option<CombatDuration>,
            at: CombatTime,
        ) -> Result<PlaceResult, CombatError> {
            self.rule.validate()?;
            if owner.0 == 0 {
                return Err(CombatError::Invalid);
            }
            if lifetime.is_some_and(|d| d.0 == 0) {
                return Err(CombatError::Invalid);
            }
            if at < self.now {
                return Err(CombatError::Invalid);
            }
            if self.constructs.len() >= self.capacity {
                return Err(CombatError::Capacity);
            }
            let expires_at = lifetime.map(|d| at.checked_add(d)).transpose()?;
            let mut destroyed_oldest = None;
            if geo
                && self.constructs.values().filter(|c| c.geo).count() >= self.max_geo
                && let Some(oldest) = self
                    .constructs
                    .iter()
                    .filter(|(_, c)| c.geo)
                    .min_by_key(|(_, c)| (c.placed_at, c.id))
                    .map(|(id, _)| *id)
            {
                self.constructs.remove(&oldest);
                destroyed_oldest = Some(oldest);
            }
            let id = ConstructId(self.next_id);
            self.next_id = self
                .next_id
                .checked_add(1)
                .ok_or(CombatError::TimeOverflow)?;
            self.constructs.insert(
                id,
                Construct {
                    id,
                    owner,
                    geo,
                    placed_at: at,
                    expires_at,
                },
            );
            self.now = at;
            Ok(PlaceResult {
                id,
                destroyed_oldest,
            })
        }
        pub fn destroy(&mut self, id: ConstructId, at: CombatTime) -> Result<bool, CombatError> {
            self.rule.validate()?;
            if at < self.now {
                return Err(CombatError::Invalid);
            }
            self.now = at;
            Ok(self.constructs.remove(&id).is_some())
        }
    }
}

pub mod energy {
    use crate::core::*;
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub enum EnergyKind {
        Particle,
        Orb,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub enum EnergyMatch {
        SameElement,
        Clear,
        DifferentElement,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub enum EnergyField {
        OnField,
        OffField { party_size: u8 },
    }
    impl EnergyField {
        fn multiplier(&self) -> Result<f64, CombatError> {
            match self {
                Self::OnField => Ok(1.),
                Self::OffField { party_size } => crate::profile::rules()
                    .values
                    .off_field_energy
                    .get(party_size)
                    .copied()
                    .ok_or(CombatError::Invalid),
            }
        }
    }
    pub fn particle_gain(
        kind: EnergyKind,
        matched: EnergyMatch,
        field: EnergyField,
        energy_recharge: CombatFloat,
    ) -> Result<CombatFloat, CombatError> {
        let v = &crate::profile::rules().values;
        let kind_base = match kind {
            EnergyKind::Particle => v.particle_energy,
            EnergyKind::Orb => v.orb_energy,
        };
        let match_mult = match matched {
            EnergyMatch::SameElement => v.energy_same,
            EnergyMatch::Clear => v.energy_clear,
            EnergyMatch::DifferentElement => v.energy_different,
        };
        scale_particle_gain(kind_base * match_mult, field, energy_recharge)
    }
    pub fn scale_particle_gain(
        amount: f64,
        field: EnergyField,
        energy_recharge: CombatFloat,
    ) -> Result<CombatFloat, CombatError> {
        if energy_recharge.get() < 0. || amount < 0. {
            return Err(CombatError::Invalid);
        }
        CombatFloat::new(amount * field.multiplier()? * energy_recharge.get())
    }
    impl EnergyMatch {
        pub fn classify(particle: Option<Element>, receiver: Element) -> Self {
            match particle {
                None => Self::Clear,
                Some(element) if element == receiver => Self::SameElement,
                Some(_) => Self::DifferentElement,
            }
        }
    }
}

pub mod geometry {
    use crate::core::*;
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct CombatPosition {
        pub x: CombatFloat,
        pub y: CombatFloat,
        pub z: CombatFloat,
    }
}

pub mod icd {
    use crate::{
        core::*,
        time::{CombatDuration, CombatTime},
    };
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeMap;
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
    pub enum IcdScope {
        PerTarget,
        Shared,
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub enum IcdRule {
        None,
        TimeOrHits {
            interval: CombatDuration,
            hits: u32,
        },
        TimeOnly {
            interval: CombatDuration,
        },
        IndependentTimerOrHits {
            interval: CombatDuration,
            hits: u32,
        },
        Sequence {
            interval: CombatDuration,
            applications: Vec<bool>,
        },
        GaugeSequence {
            interval: CombatDuration,
            multipliers: Vec<CombatFloat>,
        },
    }
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct IcdDefinition {
        pub group: u32,
        pub scope: IcdScope,
        pub rule: IcdRule,
        pub provenance: Provenance,
    }
    #[derive(Debug, Clone, PartialEq)]
    struct IcdState {
        last_application: CombatTime,
        last_hit: CombatTime,
        hits: u32,
        rule: IcdRule,
    }
    #[derive(Debug, Default, Clone, PartialEq)]
    pub struct IcdTracker {
        states: BTreeMap<(EntityId, u32, Option<EntityId>), IcdState>,
    }
    impl IcdTracker {
        pub fn application_multiplier(
            &mut self,
            def: &IcdDefinition,
            source: EntityId,
            target: EntityId,
            now: CombatTime,
        ) -> Result<CombatFloat, CombatError> {
            let IcdRule::GaugeSequence {
                interval,
                multipliers,
            } = &def.rule
            else {
                return CombatFloat::new(if self.application_allowed(def, source, target, now)? {
                    1.
                } else {
                    0.
                });
            };
            def.provenance.executable()?;
            if source.0 == 0
                || target.0 == 0
                || interval.0 == 0
                || multipliers.is_empty()
                || multipliers.len() > 4096
                || multipliers.iter().any(|m| m.get() < 0.)
            {
                return Err(CombatError::Invalid);
            }
            let key = (
                source,
                def.group,
                match def.scope {
                    IcdScope::PerTarget => Some(target),
                    IcdScope::Shared => None,
                },
            );
            let (anchor, index) = if let Some(state) = self.states.get(&key) {
                if state.rule != def.rule {
                    return Err(CombatError::Invalid);
                }
                if now < state.last_hit {
                    return Err(CombatError::Invalid);
                }
                if now.0 - state.last_application.0 >= interval.0 {
                    (now, 0)
                } else {
                    (
                        state.last_application,
                        state.hits.saturating_add(1).min(multipliers.len() as u32),
                    )
                }
            } else {
                (now, 0)
            };
            let result = multipliers
                .get(index as usize)
                .copied()
                .unwrap_or(CombatFloat::new(0.)?);
            self.states.insert(
                key,
                IcdState {
                    last_application: anchor,
                    last_hit: now,
                    hits: index,
                    rule: def.rule.clone(),
                },
            );
            Ok(result)
        }
        pub fn application_allowed(
            &mut self,
            def: &IcdDefinition,
            source: EntityId,
            target: EntityId,
            now: CombatTime,
        ) -> Result<bool, CombatError> {
            def.provenance.executable()?;
            if source.0 == 0 || target.0 == 0 {
                return Err(CombatError::Invalid);
            }
            match &def.rule {
                IcdRule::GaugeSequence { .. } => {
                    return Err(CombatError::Unsupported);
                }
                IcdRule::None => {}
                IcdRule::TimeOrHits { interval, hits }
                | IcdRule::IndependentTimerOrHits { interval, hits }
                    if interval.0 == 0 || *hits == 0 =>
                {
                    return Err(CombatError::Invalid);
                }
                IcdRule::TimeOnly { interval } if interval.0 == 0 => {
                    return Err(CombatError::Invalid);
                }
                IcdRule::Sequence {
                    interval,
                    applications,
                } if interval.0 == 0 || applications.is_empty() || applications.len() > 4096 => {
                    return Err(CombatError::Invalid);
                }
                _ => {}
            }
            let key = (
                source,
                def.group,
                match def.scope {
                    IcdScope::PerTarget => Some(target),
                    IcdScope::Shared => None,
                },
            );
            let Some(state) = self.states.get(&key) else {
                self.states.insert(
                    key,
                    IcdState {
                        last_application: now,
                        last_hit: now,
                        hits: 0,
                        rule: def.rule.clone(),
                    },
                );
                return Ok(match &def.rule {
                    IcdRule::Sequence { applications, .. } => applications[0],
                    _ => true,
                });
            };
            if state.rule != def.rule {
                return Err(CombatError::Invalid);
            }
            if now < state.last_hit {
                return Err(CombatError::Invalid);
            }
            let hits = state.hits.checked_add(1).ok_or(CombatError::TimeOverflow)?;
            let allowed = match &def.rule {
                IcdRule::GaugeSequence { .. } => {
                    return Err(CombatError::Invalid);
                }
                IcdRule::None => true,
                IcdRule::TimeOnly { interval } => now.0 - state.last_application.0 >= interval.0,
                IcdRule::TimeOrHits {
                    interval,
                    hits: limit,
                } => now.0 - state.last_application.0 >= interval.0 || hits >= *limit,
                IcdRule::IndependentTimerOrHits {
                    interval,
                    hits: limit,
                } => now.0 - state.last_application.0 >= interval.0 || hits >= *limit,
                IcdRule::Sequence {
                    interval,
                    applications,
                } => {
                    let index = if now.0 - state.last_application.0 >= interval.0 {
                        0
                    } else {
                        hits as usize
                    };
                    applications.get(index).copied().unwrap_or(false)
                }
            };
            let timer_reset = match &def.rule {
                IcdRule::IndependentTimerOrHits { interval, .. }
                | IcdRule::Sequence { interval, .. } => {
                    now.0 - state.last_application.0 >= interval.0
                }
                _ => allowed,
            };
            self.states.insert(
                key,
                IcdState {
                    last_application: if timer_reset {
                        now
                    } else {
                        state.last_application
                    },
                    last_hit: now,
                    hits: if timer_reset
                        || (allowed && !matches!(def.rule, IcdRule::Sequence { .. }))
                    {
                        0
                    } else {
                        hits
                    },
                    rule: def.rule.clone(),
                },
            );
            Ok(allowed)
        }
    }
    pub fn standard_application_icd(
        group: u32,
        scope: IcdScope,
        provenance: Provenance,
    ) -> Result<IcdDefinition, CombatError> {
        provenance.executable()?;
        Ok(IcdDefinition {
            group,
            scope,
            rule: IcdRule::IndependentTimerOrHits {
                interval: CombatDuration(crate::profile::rules().values.icd_interval_micros),
                hits: crate::profile::rules().values.icd_hits,
            },
            provenance,
        })
    }
}

pub mod physical_ward {
    use crate::core::*;
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct WardPools {
        pub damage_hp: f64,
        pub element_gauge: f64,
        pub fraction_left: f64,
        maximum_hp: f64,
        maximum_gauge: f64,
    }
    impl WardPools {
        pub fn new(maximum_hp: f64, maximum_gauge: f64) -> Result<Self, CombatError> {
            check_positive(CombatFloat::new(maximum_hp)?)?;
            check_positive(CombatFloat::new(maximum_gauge)?)?;
            Ok(Self {
                damage_hp: maximum_hp,
                element_gauge: maximum_gauge,
                fraction_left: 1.,
                maximum_hp,
                maximum_gauge,
            })
        }
        pub fn absorb(&mut self, hp_cost: f64, gauge_cost: f64) -> Result<(), CombatError> {
            check_non_negative(CombatFloat::new(hp_cost)?)?;
            check_non_negative(CombatFloat::new(gauge_cost)?)?;
            let damage_hp = (self.damage_hp - hp_cost).max(0.);
            let element_gauge = (self.element_gauge - gauge_cost).max(0.);
            self.fraction_left =
                (damage_hp / self.maximum_hp + element_gauge / self.maximum_gauge - 1.).max(0.);
            self.damage_hp = damage_hp;
            self.element_gauge = element_gauge;
            Ok(())
        }
    }
    fn check_non_negative(value: CombatFloat) -> Result<(), CombatError> {
        if value.get() < 0.0 {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
    fn check_positive(value: CombatFloat) -> Result<(), CombatError> {
        if value.get() <= 0.0 {
            return Err(CombatError::Invalid);
        }
        Ok(())
    }
}

pub mod reactions {
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
    pub enum ReactionKind {
        Vaporize,
        Melt,
        Aggravate,
        Spread,
        Quicken,
        Bloom,
        Burgeon,
        Hyperbloom,
        Burning,
        Superconduct,
        Overloaded,
        ElectroCharged,
        Swirl,
        Crystallize,
        Shatter,
        Freeze,
        LunarCharged,
        LunarBloom,
        LunarCrystallize,
        StellarConduct,
        StellarSwirl,
    }
}

pub mod resolve {
    use super::icd::IcdDefinition;
    use crate::core::*;
    #[derive(Debug, Clone)]
    pub struct Application {
        pub gauge: CombatFloat,
        pub icd: IcdDefinition,
    }
}

use crate::{
    character::anastasya::AnastasyaHit,
    core::{DamageType, Element},
};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Attack,
    Gadget,
    Cast,
    Linked,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    Standard,
    Attenuation,
    Sequence,
    Timed,
}

#[derive(Deserialize, PartialEq)]
pub struct Application {
    source: Source,
    damage: DamageType,
    #[serde(default)]
    same_action: bool,
    elements: Vec<Element>,
    #[serde(default)]
    gadgets: Vec<u32>,
    pub units: f64,
    pub standard: bool,
    pub policy: Option<Policy>,
    #[serde(default)]
    pub group: String,
}

#[derive(Deserialize, PartialEq)]
pub struct Reactions {
    applications: BTreeMap<u32, Vec<Application>>,
    pub poise: BTreeMap<u32, f64>,
    pub constructs: BTreeMap<u32, u64>,
    pub stele_shape: (f64, f64),
    pub stele_avatar: u32,
    pub stele_gadget: u32,
    pub stele_self: (i32, u32),
    pub stele_host: (i32, u32),
    pub geo_avatar: u32,
    pub geo_local: i32,
    pub dendro_avatar: u32,
    pub dendro_actions: BTreeMap<i32, Vec<u32>>,
    pub cloud: (String, i32, i32),
    pub shield_avatar: u32,
    pub shield_key: String,
    pub debt_key: String,
    pub debt_parent: String,
    pub debt_routes: Vec<(f32, i32, i32)>,
    pub timed_micros: u64,
    pub sequence_micros: u64,
    pub sequence: Vec<crate::core::CombatFloat>,
    pub tags: BTreeMap<DamageType, String>,
    pub arrows: BTreeMap<u32, (DamageType, Element, AnastasyaHit)>,
    pub casts: BTreeMap<String, BTreeMap<i32, (Element, AnastasyaHit)>>,
}
impl Reactions {
    pub(crate) fn valid(&self) -> bool {
        !self.applications.is_empty()
            && self.applications.iter().all(|(&avatar, rows)| {
                avatar != 0
                    && !rows.is_empty()
                    && rows.iter().all(|r| {
                        !r.elements.is_empty()
                            && r.units.is_finite()
                            && r.units > 0.
                            && (r.policy.is_none() || !r.group.is_empty())
                            && !r.gadgets.contains(&0)
                    })
            })
            && self.timed_micros > 0
            && self.sequence_micros > 0
            && !self.sequence.is_empty()
            && self.sequence.iter().all(|v| v.get() >= 0.)
            && self.debt_routes.len() == 2
    }
    pub fn application(
        &self,
        avatar: u32,
        source: Source,
        damage: DamageType,
        action: Option<DamageType>,
        element: Option<Element>,
        gadget: Option<u32>,
    ) -> Option<&Application> {
        self.applications.get(&avatar)?.iter().find(|row| {
            row.source == source
                && row.damage == damage
                && (!row.same_action || action == Some(damage))
                && element.is_none_or(|e| row.elements.contains(&e))
                && (row.gadgets.is_empty() || gadget.is_some_and(|g| row.gadgets.contains(&g)))
        })
    }
}
