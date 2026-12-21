use crate::core::{CombatError, CombatFloat, EntityCombatState, ResourceId, Stat};
use crate::damage::rounding::{NumericPolicy, Precision, Rounding};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Variable {
    AttackerLevel,
    TargetLevel,
    CurrentHp,
    MaxHp,
    TargetCurrentHp,
    TargetMaxHp,
    LostHp,
    TargetLostHp,
    Energy,
    Resource(ResourceId),
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Formula {
    Constant(CombatFloat),
    WithPrecision {
        precision: Precision,
        formula: Box<Formula>,
    },
    Stat(Stat),
    LiveStat(Stat),
    UnconvertedStat(Stat),
    TargetStat(Stat),
    Variable(Variable),
    Add(Vec<Formula>),
    Multiply(Vec<Formula>),
    Divide(Box<Formula>, Box<Formula>),
    Min(Box<Formula>, Box<Formula>),
    Max(Box<Formula>, Box<Formula>),
    IfLess {
        left: Box<Formula>,
        right: Box<Formula>,
        then: Box<Formula>,
        otherwise: Box<Formula>,
    },
    HitAdjustment(crate::damage::modifiers::HitAdjustment),
}
pub trait FormulaContext {
    fn hit_adjustment(&mut self, _kind: crate::damage::modifiers::HitAdjustment) -> f64 {
        0.
    }
    fn stat(&mut self, stat: Stat) -> Result<f64, CombatError>;
    fn live_stat(&mut self, stat: Stat) -> Result<f64, CombatError> {
        self.stat(stat)
    }
    fn unconverted_stat(&mut self, _stat: Stat) -> Result<f64, CombatError> {
        Err(CombatError::Unsupported)
    }
    fn target_stat(&mut self, stat: Stat) -> Result<f64, CombatError>;
    fn variable(&mut self, variable: &Variable) -> Result<f64, CombatError>;
}
impl Formula {
    pub fn evaluate(&self, ctx: &mut impl FormulaContext) -> Result<f64, CombatError> {
        self.eval(ctx, 0, Precision::F64)
    }
    fn eval(
        &self,
        ctx: &mut impl FormulaContext,
        depth: usize,
        precision: Precision,
    ) -> Result<f64, CombatError> {
        if depth > 64 {
            return Err(CombatError::ExpressionBudget);
        }
        let numeric = NumericPolicy {
            precision,
            rounding: Rounding::None,
        };
        let value = match self {
            Self::WithPrecision { precision, formula } => {
                formula.eval(ctx, depth + 1, *precision)?
            }
            Self::Constant(n) => n.get(),
            Self::Stat(s) => ctx.stat(*s)?,
            Self::LiveStat(s) => ctx.live_stat(*s)?,
            Self::UnconvertedStat(s) => ctx.unconverted_stat(*s)?,
            Self::TargetStat(s) => ctx.target_stat(*s)?,
            Self::HitAdjustment(kind) => ctx.hit_adjustment(*kind),
            Self::Variable(v) => ctx.variable(v)?,
            Self::Add(items) => {
                let mut sum = 0.0;
                for item in items {
                    sum = numeric.apply(sum + item.eval(ctx, depth + 1, precision)?)?;
                }
                sum
            }
            Self::Multiply(items) => {
                let mut product = 1.0;
                for item in items {
                    product = numeric.apply(product * item.eval(ctx, depth + 1, precision)?)?;
                }
                product
            }
            Self::Divide(a, b) => {
                let divisor = b.eval(ctx, depth + 1, precision)?;
                if divisor.abs() <= 0.0 {
                    return Err(CombatError::Invalid);
                }
                a.eval(ctx, depth + 1, precision)? / divisor
            }
            Self::IfLess {
                left,
                right,
                then,
                otherwise,
            } => {
                if left.eval(ctx, depth + 1, precision)? < right.eval(ctx, depth + 1, precision)? {
                    then.eval(ctx, depth + 1, precision)?
                } else {
                    otherwise.eval(ctx, depth + 1, precision)?
                }
            }
            Self::Min(a, b) => {
                a.eval(ctx, depth + 1, precision)?
                    .min(b.eval(ctx, depth + 1, precision)?)
            }
            Self::Max(a, b) => {
                a.eval(ctx, depth + 1, precision)?
                    .max(b.eval(ctx, depth + 1, precision)?)
            }
        };
        numeric.apply(value)
    }
    pub fn dependencies(&self) -> Result<BTreeSet<Stat>, CombatError> {
        fn collect(f: &Formula, d: usize, out: &mut BTreeSet<Stat>) -> Result<(), CombatError> {
            if d > 64 {
                return Err(CombatError::ExpressionBudget);
            }
            match f {
                Formula::WithPrecision { formula, .. } => collect(formula, d + 1, out)?,
                Formula::Stat(s) | Formula::LiveStat(s) | Formula::UnconvertedStat(s) => {
                    out.insert(*s);
                }
                Formula::Add(v) | Formula::Multiply(v) => {
                    for f in v {
                        collect(f, d + 1, out)?;
                    }
                }
                Formula::Divide(a, b) | Formula::Min(a, b) | Formula::Max(a, b) => {
                    collect(a, d + 1, out)?;
                    collect(b, d + 1, out)?;
                }
                Formula::IfLess {
                    left,
                    right,
                    then,
                    otherwise,
                } => {
                    for item in [left, right, then, otherwise] {
                        collect(item, d + 1, out)?;
                    }
                }
                _ => {}
            }
            Ok(())
        }
        let mut result = BTreeSet::new();
        collect(self, 0, &mut result)?;
        Ok(result)
    }
}
pub struct EntityContext<'a> {
    pub attacker: &'a EntityCombatState,
    pub target: &'a EntityCombatState,
}
impl FormulaContext for EntityContext<'_> {
    fn stat(&mut self, stat: Stat) -> Result<f64, CombatError> {
        self.attacker.stat(stat)
    }
    fn target_stat(&mut self, stat: Stat) -> Result<f64, CombatError> {
        self.target.stat(stat)
    }
    fn variable(&mut self, v: &Variable) -> Result<f64, CombatError> {
        entity_variable(self.attacker, self.target, v)
    }
}
pub fn entity_variable(
    a: &EntityCombatState,
    t: &EntityCombatState,
    v: &Variable,
) -> Result<f64, CombatError> {
    Ok(match v {
        Variable::AttackerLevel => f64::from(a.level),
        Variable::TargetLevel => f64::from(t.level),
        Variable::CurrentHp => a.current_hp.get(),
        Variable::MaxHp => a.max_hp.get(),
        Variable::TargetCurrentHp => t.current_hp.get(),
        Variable::TargetMaxHp => t.max_hp.get(),
        Variable::LostHp => a.max_hp.get() - a.current_hp.get(),
        Variable::TargetLostHp => t.max_hp.get() - t.current_hp.get(),
        Variable::Energy => a.energy.get(),
        Variable::Resource(id) => a
            .resources
            .iter()
            .find(|r| r.id == *id)
            .ok_or(CombatError::MissingResource(*id))?
            .value
            .get(),
    })
}
