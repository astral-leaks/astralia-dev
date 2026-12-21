use crate::{bond_of_life::BondOfLifeState, core::*, damage::rounding::NumericPolicy};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HealingContext {
    pub source: EntityId,
    pub target: EntityId,
    pub base_healing: CombatFloat,
    pub outgoing_multiplier: CombatFloat,
    pub incoming_multiplier: CombatFloat,
    pub independent_multiplier: CombatFloat,
    pub numeric: NumericPolicy,
    pub provenance: Provenance,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatHealingRequest {
    pub source: EntityId,
    pub target: EntityId,
    pub base: crate::formula::Formula,
    pub independent_multiplier: CombatFloat,
    pub numeric: NumericPolicy,
    pub provenance: Provenance,
}
pub fn from_stats(
    request: &StatHealingRequest,
    source: &EntityCombatState,
    target: &EntityCombatState,
) -> Result<HealingContext, CombatError> {
    if request.source != source.id || request.target != target.id {
        return Err(CombatError::Invalid);
    }
    let mut context = crate::formula::EntityContext {
        attacker: source,
        target,
    };
    let base = crate::formula::Formula::WithPrecision {
        precision: request.numeric.precision,
        formula: Box::new(request.base.clone()),
    }
    .evaluate(&mut context)?;
    Ok(HealingContext {
        source: source.id,
        target: target.id,
        base_healing: CombatFloat::new(base)?,
        outgoing_multiplier: CombatFloat::new(1. + source.stat(Stat::HealingBonus)?)?,
        incoming_multiplier: CombatFloat::new(1. + target.stat(Stat::IncomingHealingBonus)?)?,
        independent_multiplier: request.independent_multiplier,
        numeric: request.numeric,
        provenance: request.provenance.clone(),
    })
}
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HealApplied {
    pub calculated: CombatFloat,
    pub bond_cleared: CombatFloat,
    pub restored: CombatFloat,
    pub overheal: CombatFloat,
}
pub fn apply(
    context: &HealingContext,
    target: &mut EntityCombatState,
    bond: &mut BondOfLifeState,
) -> Result<HealApplied, CombatError> {
    context.provenance.executable()?;
    target.validate()?;
    if context.source.0 == 0
        || context.target != target.id
        || target.current_hp.get() <= 0.0
        || [
            context.base_healing,
            context.outgoing_multiplier,
            context.incoming_multiplier,
            context.independent_multiplier,
        ]
        .iter()
        .any(|n| n.get() < 0.0)
    {
        return Err(CombatError::Invalid);
    }
    let intermediate = NumericPolicy {
        precision: context.numeric.precision,
        rounding: crate::damage::rounding::Rounding::None,
    };
    let bonus = intermediate.apply(
        intermediate.apply(context.outgoing_multiplier.get())?
            + intermediate.apply(context.incoming_multiplier.get())?,
    )?;
    let factor = intermediate.apply(bonus - 1.)?.max(0.);
    let scaled = intermediate.apply(intermediate.apply(context.base_healing.get())? * factor)?;
    let raw =
        intermediate.apply(scaled * intermediate.apply(context.independent_multiplier.get())?)?;
    let calculated = CombatFloat::new(context.numeric.apply(raw)?)?;
    let mut next_bond = bond.clone();
    let (cleared, remaining) = next_bond.clear_with_healing(calculated)?;
    let restored = remaining.min(target.max_hp.get() - target.current_hp.get());
    let hp = CombatFloat::new(target.current_hp.get() + restored)?;
    let result = HealApplied {
        calculated,
        bond_cleared: CombatFloat::new(cleared)?,
        restored: CombatFloat::new(restored)?,
        overheal: CombatFloat::new(remaining - restored)?,
    };
    target.current_hp = hp;
    *bond = next_bond;
    Ok(result)
}
