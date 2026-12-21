use astralia_combat::{
    core::{CombatError, CombatFloat, Element, Knowledge, ParityLevel, Provenance, Stat, StatValue},
    damage::inputs::DamageInputs,
    equipment::{Artifact, ArtifactLoadout, ArtifactSlot, EquipmentContribution, EquipmentProperty},
    versions::{
        attack_attenuation::AttackAttenuation, constellation::ConstellationTable,
        enemy_resistances::EnemyResistances, equipment_parameters::EquipmentParameters,
        talent_parameters::TalentParameters, talent_values::TalentValues,
    },
};

mod combat_tables {
    use super::*;

    pub fn install_profile_combat_tables(profile_path: &std::path::Path, version: &str) -> bool {
        let dir = if astralia_core::distribution::is_dir(profile_path) {
            profile_path
        } else {
            match profile_path.parent() {
                Some(parent) => parent,
                None => return false,
            }
        };
        astralia_protocol::combat::install(&dir.join("resources"), version) && crate::settings::load().is_some()
    }

    pub(crate) use astralia_protocol::combat::read_combat_file;

    pub(crate) fn reference_combat_tables() -> Result<&'static CombatTables, CombatError> {
        static TABLES: std::sync::OnceLock<Result<CombatTables, CombatError>> = std::sync::OnceLock::new();
        TABLES
            .get_or_init(CombatTables::load)
            .as_ref()
            .map_err(|_| CombatError::Unsupported)
    }

    pub fn reference_talent_values() -> Option<&'static TalentValues> {
        reference_combat_tables().ok().map(|tables| &tables.talent_values)
    }

    pub fn reference_constellation() -> Option<&'static ConstellationTable> {
        reference_combat_tables().ok().map(|tables| &tables.constellation)
    }

    pub fn reference_resonances() -> Option<&'static astralia_combat::versions::resonance::TeamResonance> {
        use astralia_combat::versions::resonance::TeamResonance;
        static TABLE: std::sync::OnceLock<Option<TeamResonance>> = std::sync::OnceLock::new();
        TABLE
            .get_or_init(|| {
                let (bytes, version) = read_combat_file("resonance.json")?;
                TeamResonance::from_json(&bytes, version).ok()
            })
            .as_ref()
    }

    pub fn reference_equipment_parameters() -> Option<&'static EquipmentParameters> {
        static TABLE: std::sync::OnceLock<Option<EquipmentParameters>> = std::sync::OnceLock::new();
        TABLE
            .get_or_init(|| {
                let (bytes, version) = read_combat_file("equipment-parameters.json")?;
                EquipmentParameters::from_json(&bytes, version).ok()
            })
            .as_ref()
    }

    #[derive(Debug, Clone)]
    pub struct CombatTables {
        pub attack_attenuation: AttackAttenuation,
        pub constellation: ConstellationTable,
        pub enemy_resistances: EnemyResistances,
        pub equipment_parameters: EquipmentParameters,
        pub talent_parameters: TalentParameters,
        pub talent_values: TalentValues,
    }

    impl CombatTables {
        pub fn load() -> Result<Self, CombatError> {
            macro_rules! load_table {
                ($ty:ident, $file:literal) => {{
                    let (bytes, version) = read_combat_file($file).ok_or(CombatError::Unsupported)?;
                    $ty::from_json(&bytes, version)?
                }};
            }
            Ok(Self {
                attack_attenuation: load_table!(AttackAttenuation, "attack-attenuation.json"),
                constellation: load_table!(ConstellationTable, "constellation.json"),
                enemy_resistances: load_table!(EnemyResistances, "enemy-resistances.json"),
                equipment_parameters: load_table!(EquipmentParameters, "equipment-parameters.json"),
                talent_parameters: load_table!(TalentParameters, "talent-parameters.json"),
                talent_values: load_table!(TalentValues, "talent-values.json"),
            })
        }
    }
}

pub fn training_target_resistances(monster: u32) -> [Option<f64>; 8] {
    use astralia_combat::core::Element::*;
    let tables = combat_tables::reference_combat_tables().ok();
    [Physical, Pyro, Hydro, Electro, Cryo, Dendro, Anemo, Geo].map(|element| {
        tables.and_then(|t| {
            t.enemy_resistances
                .resistance(monster, element)
                .ok()
                .map(|value| value.get())
        })
    })
}
pub use combat_tables::{
    CombatTables, install_profile_combat_tables, reference_constellation, reference_equipment_parameters,
    reference_resonances, reference_talent_values,
};
pub(crate) use combat_tables::{read_combat_file, reference_combat_tables};

pub(crate) fn equipped_set_count(roster: &astralia_core::domain::RosterPolicy, avatar: u32, set: u32) -> usize {
    roster
        .equipment
        .iter()
        .filter(|item| {
            item.avatar == avatar
                && (1..=5).contains(&item.slot)
                && astralia_protocol::resource::catalogs::artifact_sets::piece_identity(
                    astralia_core::domain::ArtifactEdit::catalog_id(item.item),
                ) == Some((set, item.slot))
        })
        .fold(0u32, |slots, item| slots | (1 << item.slot))
        .count_ones() as usize
}

pub const PROP_BASE_ATTACK: u32 = 4;
const ELEMENT_BONUS_KEYS: [u32; 7] = [40, 41, 42, 43, 44, 45, 46];
const ELEMENT_BONUS_ELEMENTS: [Element; 7] = [
    Element::Pyro,
    Element::Electro,
    Element::Hydro,
    Element::Dendro,
    Element::Anemo,
    Element::Geo,
    Element::Cryo,
];

#[derive(Debug, Clone)]
pub struct ArtifactRowSource {
    pub item: u32,
    pub slot: u32,
    pub main: (u32, f64),
    pub subs: Vec<(u32, f64)>,
}

#[derive(Debug, Clone)]
pub struct GearSource {
    pub avatar_hp: f64,
    pub avatar_attack: f64,
    pub avatar_defense: f64,
    pub avatar_critical: f64,
    pub avatar_critical_hurt: f64,
    pub level: u16,
    pub target_level: u16,
    pub weapon_base_attack: Option<f64>,
    pub weapon_extra_props: Vec<(u32, f64)>,
    pub artifacts: Vec<ArtifactRowSource>,
}

#[derive(Debug, Clone)]
pub struct AssembledLoadout {
    pub unequipped: DamageInputs,
    pub equipped: DamageInputs,
    pub unmapped_keys: Vec<u32>,
}

fn provenance() -> Provenance {
    Provenance {
        source: module_path!().into(),
        knowledge: Knowledge::Known,
        parity: ParityLevel::ImplementedUnverified,
    }
}

pub fn stat_for_key(key: u32) -> Option<EquipmentProperty> {
    let property = match key {
        1 | PROP_BASE_ATTACK | 7 => return None,
        2 => EquipmentProperty::Add(Stat::Hp),
        3 => EquipmentProperty::PercentOfBase {
            base: Stat::BaseHp,
            total: Stat::Hp,
        },
        5 => EquipmentProperty::Add(Stat::Atk),
        6 => EquipmentProperty::PercentOfBase {
            base: Stat::BaseAtk,
            total: Stat::Atk,
        },
        8 => EquipmentProperty::Add(Stat::Def),
        9 => EquipmentProperty::PercentOfBase {
            base: Stat::BaseDef,
            total: Stat::Def,
        },
        11 => EquipmentProperty::Add(Stat::MovementSpeed),
        20 => EquipmentProperty::Add(Stat::CritRate),
        22 => EquipmentProperty::Add(Stat::CritDmg),
        23 => EquipmentProperty::Add(Stat::EnergyRecharge),
        24 => EquipmentProperty::Add(Stat::AllDamageBonus),
        25 => EquipmentProperty::Add(Stat::DamageTakenReduction),
        26 => EquipmentProperty::Add(Stat::HealingBonus),
        27 => EquipmentProperty::Add(Stat::IncomingHealingBonus),
        28 => EquipmentProperty::Add(Stat::ElementalMastery),
        29 => EquipmentProperty::Add(Stat::Resistance(Element::Physical)),

        30 => EquipmentProperty::Add(Stat::DamageBonus(Element::Physical)),
        40..=46 => EquipmentProperty::Add(Stat::DamageBonus(
            ELEMENT_BONUS_ELEMENTS[ELEMENT_BONUS_KEYS.iter().position(|k| *k == key)?],
        )),
        50..=56 => EquipmentProperty::Add(Stat::Resistance(
            ELEMENT_BONUS_ELEMENTS[ELEMENT_BONUS_KEYS.iter().position(|k| *k == key - 10)?],
        )),
        80 => EquipmentProperty::Add(Stat::SkillCooldownReduction),
        81 => EquipmentProperty::Add(Stat::ShieldStrength),
        _ => return None,
    };
    Some(property)
}

fn uncovered_weapon_effect(
    weapon: u32,
    affix: &[(u32, f32)],
) -> Option<astralia_combat::weapon::PermanentStatEffect> {
    let mut effect = astralia_combat::weapon::permanent_stat_effect(weapon)?;
    for &(key, _) in affix {
        let Some(property) = stat_for_key(key) else {
            continue;
        };
        let covered = match property {
            EquipmentProperty::Add(stat) => stat,
            EquipmentProperty::PercentOfBase { total, .. } => total,
        };
        effect.stats.retain(|&stat| stat != covered);
    }
    (!effect.stats.is_empty()).then_some(effect)
}

pub fn party_elements(
    roster: &astralia_core::domain::RosterPolicy,
    avatars: &astralia_protocol::resource::avatars::AvatarCatalog,
) -> [Option<Element>; 4] {
    roster.team.map(|avatar| {
        let row = avatars.get(avatar)?;
        let energy = roster
            .protagonist_element
            .and_then(|element| row.variant_for_element(element.resource_key()))
            .map_or(row.energy_properties, |variant| variant.energy_properties);
        astralia_protocol::combat::wire().element(energy)
    })
}

pub(crate) fn party_stamina_ratios(
    roster: &astralia_core::domain::RosterPolicy,
    avatars: &astralia_protocol::resource::avatars::AvatarCatalog,
) -> Result<(f64, f64), CombatError> {
    use astralia_combat::versions::resonance::StaminaProperty;
    if roster
        .team
        .iter()
        .enumerate()
        .any(|(i, id)| roster.team[..i].contains(id))
    {
        return Ok((0., 0.));
    }
    let [Some(a), Some(b), Some(c), Some(d)] = party_elements(roster, avatars) else {
        return Ok((0., 0.));
    };
    let table = reference_resonances().ok_or(CombatError::Invalid)?;
    let mut ratios = (0., 0.);
    for row in table.active(&[a, b, c, d])? {
        for value in &row.values {
            match value.stamina_property {
                Some(StaminaProperty::Cost) => ratios.0 += value.value.get(),
                Some(StaminaProperty::Recovery) => ratios.1 += value.value.get(),
                None => {}
            }
        }
    }
    Ok(ratios)
}

pub fn permanent_resonance_stat(special: &str) -> Option<Stat> {
    Some(match special {
        "TeamResonance_Fire_Lv2_AttackRatio" => Stat::Atk,
        "TeamResonance_Water_Lv2_MaxHPRatio" => Stat::Hp,
        "TeamResonance_Grass_Lv2_ElemMasteryDelta" => Stat::ElementalMastery,
        "TeamResonance_Rock_Lv2_ShieldCostMinusRatio" => Stat::ShieldStrength,
        "TeamResonance_Wind_Lv2_MoveSpeedRatio" => Stat::MovementSpeed,
        "TeamResonance_Wind_Lv2_SkillCDMinusRatio" => Stat::SkillCooldownReduction,
        "TeamResonance_AllDifferent_SubHurtDelta" => Stat::Resistance(Element::Physical),
        _ => return None,
    })
}

fn profile_resonance_stats(
    elements: [Option<Element>; 4],
) -> Result<std::collections::BTreeMap<Stat, astralia_combat::formula::Formula>, CombatError> {
    use astralia_combat::formula::Formula::{Constant, Multiply, Stat as Base};
    let mut effects = std::collections::BTreeMap::new();
    let [Some(a), Some(b), Some(c), Some(d)] = elements else {
        return Ok(effects);
    };
    let table = reference_resonances().ok_or(CombatError::Invalid)?;
    for row in table.active(&[a, b, c, d])? {
        for param in &row.values {
            let amount = Constant(param.value);
            let Some(stat) = permanent_resonance_stat(&param.special) else {
                continue;
            };
            let formula = match stat {
                Stat::Atk => Multiply(vec![Base(Stat::BaseAtk), amount]),
                Stat::Hp => Multiply(vec![Base(Stat::BaseHp), amount]),
                Stat::Resistance(Element::Physical) => {
                    for element in ELEMENT_BONUS_ELEMENTS {
                        effects.insert(Stat::Resistance(element), amount.clone());
                    }
                    amount
                }
                _ => amount,
            };
            effects.insert(stat, formula);
        }
    }
    Ok(effects)
}

pub fn apply_party_resonance(
    roster: &astralia_core::domain::RosterPolicy,
    avatars: &astralia_protocol::resource::avatars::AvatarCatalog,
    avatar: u32,
    properties: &mut std::collections::HashMap<u32, f32>,
) -> Result<(), CombatError> {
    use astralia_combat::{core::*, formula::EntityContext};
    if !roster.team.contains(&avatar) {
        return Ok(());
    }
    let effects = profile_resonance_stats(party_elements(roster, avatars))?;
    let unit = EntityCombatState {
        id: EntityId(1),
        level: 1,
        current_hp: CombatFloat::ONE,
        max_hp: CombatFloat::ONE,
        energy: CombatFloat::ZERO,
        max_energy: CombatFloat::ZERO,
        resources: vec![],
        on_field: true,
        constellation: 0,
        refinement: 1,
        stats: [(Stat::BaseHp, 1), (Stat::BaseAtk, 4)]
            .into_iter()
            .map(|(stat, key)| {
                let value = properties.get(&key).ok_or(CombatError::MissingStat(stat))?;
                Ok(StatValue {
                    stat,
                    value: CombatFloat::new(f64::from(*value))?,
                })
            })
            .collect::<Result<_, CombatError>>()?,
    };
    for (stat, formula) in effects {
        let key = match stat {
            Stat::Atk => 2001,
            Stat::Hp => 2000,
            Stat::ElementalMastery => 28,
            Stat::ShieldStrength => 81,
            Stat::SkillCooldownReduction => 80,
            Stat::MovementSpeed => 11,
            Stat::Resistance(Element::Physical) => 29,
            Stat::Resistance(element) => {
                50 + ELEMENT_BONUS_ELEMENTS
                    .iter()
                    .position(|value| *value == element)
                    .ok_or(CombatError::Invalid)? as u32
            }

            _ => continue,
        };
        let value = formula.evaluate(&mut EntityContext {
            attacker: &unit,
            target: &unit,
        })?;
        *properties.entry(key).or_default() += value as f32;
    }
    Ok(())
}

fn add_stat(stats: &mut Vec<StatValue>, stat: Stat, value: f64) -> Result<(), CombatError> {
    if let Some(row) = stats.iter_mut().find(|row| row.stat == stat) {
        row.value = CombatFloat::new(row.value.get() + value)?;
    } else {
        stats.push(StatValue {
            stat,
            value: CombatFloat::new(value)?,
        });
    }
    Ok(())
}

fn artifact_contributions(
    row: &ArtifactRowSource,
    unmapped: &mut std::collections::BTreeSet<u32>,
) -> Result<Vec<EquipmentContribution>, CombatError> {
    let mut contributions = Vec::new();
    let mut push = |key: u32, value: f64| -> Result<(), CombatError> {
        match stat_for_key(key) {
            Some(property) => contributions.push(EquipmentContribution {
                property,
                value: CombatFloat::new(value)?,
                provenance: provenance(),
            }),
            None => {
                unmapped.insert(key);
            }
        }
        Ok(())
    };
    push(row.main.0, row.main.1)?;
    for (key, value) in &row.subs {
        push(*key, *value)?;
    }
    Ok(contributions)
}

pub fn assemble_loadout(source: &GearSource) -> Result<AssembledLoadout, CombatError> {
    assemble_loadout_with_status(source, &[], &[])
}

fn assemble_loadout_with_status(
    source: &GearSource,
    status: &[(u32, f32)],
    promotion: &[(u32, f32)],
) -> Result<AssembledLoadout, CombatError> {
    if source.level == 0 || source.target_level == 0 {
        return Err(CombatError::Invalid);
    }
    let weapon_base_attack = source.weapon_base_attack.unwrap_or(0.).max(0.);
    let base_value = |key, default| {
        status
            .iter()
            .find(|row| row.0 == key)
            .map_or(default, |row| f64::from(row.1))
    };
    let base_attack = CombatFloat::new(base_value(2001, source.avatar_attack + weapon_base_attack))?;
    let base_hp = CombatFloat::new(base_value(2000, source.avatar_hp))?;
    let base_def = CombatFloat::new(base_value(2002, source.avatar_defense))?;

    let mut unequipped_stats = vec![
        StatValue {
            stat: Stat::BaseHp,
            value: base_hp,
        },
        StatValue {
            stat: Stat::BaseAtk,
            value: base_attack,
        },
        StatValue {
            stat: Stat::BaseDef,
            value: base_def,
        },
        StatValue {
            stat: Stat::Hp,
            value: base_hp,
        },
        StatValue {
            stat: Stat::Atk,
            value: base_attack,
        },
        StatValue {
            stat: Stat::Def,
            value: base_def,
        },
        StatValue {
            stat: Stat::CritRate,
            value: CombatFloat::new(base_value(20, source.avatar_critical))?,
        },
        StatValue {
            stat: Stat::CritDmg,
            value: CombatFloat::new(base_value(22, source.avatar_critical_hurt))?,
        },
        StatValue {
            stat: Stat::EnergyRecharge,
            value: CombatFloat::new(base_value(23, 1.0))?,
        },
        StatValue {
            stat: Stat::ElementalMastery,
            value: CombatFloat::new(base_value(28, 0.0))?,
        },
        StatValue {
            stat: Stat::HealingBonus,
            value: CombatFloat::new(0.0)?,
        },
        StatValue {
            stat: Stat::IncomingHealingBonus,
            value: CombatFloat::new(0.0)?,
        },
    ];
    for (key, stat) in [
        (11, Stat::MovementSpeed),
        (24, Stat::AllDamageBonus),
        (25, Stat::DamageTakenReduction),
        (80, Stat::SkillCooldownReduction),
        (81, Stat::ShieldStrength),
    ] {
        unequipped_stats.push(StatValue {
            stat,
            value: CombatFloat::new(base_value(key, 0.))?,
        });
    }
    for (bonus, resistance, element) in std::iter::once((30, 29, Element::Physical)).chain(
        ELEMENT_BONUS_KEYS
            .iter()
            .copied()
            .zip(ELEMENT_BONUS_ELEMENTS)
            .map(|(key, element)| (key, key + 10, element)),
    ) {
        unequipped_stats.push(StatValue {
            stat: Stat::DamageBonus(element),
            value: CombatFloat::new(base_value(bonus, 0.))?,
        });
        unequipped_stats.push(StatValue {
            stat: Stat::Resistance(element),
            value: CombatFloat::new(base_value(resistance, 0.))?,
        });
    }
    for action in [
        astralia_combat::core::DamageType::Normal,
        astralia_combat::core::DamageType::Charged,
        astralia_combat::core::DamageType::Plunging,
        astralia_combat::core::DamageType::ElementalSkill,
        astralia_combat::core::DamageType::ElementalBurst,
    ] {
        unequipped_stats.push(StatValue {
            stat: Stat::AttackDamageBonus(action),
            value: CombatFloat::ZERO,
        });
    }
    let unequipped = DamageInputs {
        attacker_level: source.level,
        target_level: source.target_level,
        attacker_stats: unequipped_stats.clone(),
        target_stats: Vec::new(),
        resources: Vec::new(),
    };
    unequipped.validate()?;

    let mut unmapped = std::collections::BTreeSet::new();

    let mut artifacts = Vec::new();
    for row in &source.artifacts {
        let slot = match row.slot {
            1 => ArtifactSlot::Flower,
            2 => ArtifactSlot::Feather,
            3 => ArtifactSlot::Sands,
            4 => ArtifactSlot::Goblet,
            5 => ArtifactSlot::Circlet,
            _ => return Err(CombatError::Invalid),
        };
        let contributions = artifact_contributions(row, &mut unmapped)?;
        if contributions.is_empty() {
            continue;
        }
        artifacts.push(Artifact {
            item_id: Some(row.item),
            slot,
            set_id: None,
            set_activation_counts: Vec::new(),
            contributions,
        });
    }
    let mut equipped_stats = if artifacts.is_empty() {
        unequipped_stats.clone()
    } else {
        let loadout = ArtifactLoadout { artifacts };
        loadout.apply(&unequipped)?.attacker_stats
    };

    let promotion = promotion
        .iter()
        .filter(|(key, _)| {
            let key = astralia_protocol::resource::catalogs::promotion_override_key(*key);
            !status.iter().any(|(fixed, _)| *fixed == key)
        })
        .map(|(key, value)| (*key, f64::from(*value)));
    for (key, value) in source.weapon_extra_props.iter().copied().chain(promotion) {
        match stat_for_key(key) {
            Some(EquipmentProperty::Add(stat)) => {
                add_stat(&mut equipped_stats, stat, value)?;
            }
            Some(EquipmentProperty::PercentOfBase { base, total }) => {
                let base_value = unequipped_stats
                    .iter()
                    .find(|row| row.stat == base)
                    .ok_or(CombatError::MissingStat(base))?
                    .value
                    .get();
                add_stat(&mut equipped_stats, total, base_value * value)?;
            }
            None => {
                unmapped.insert(key);
            }
        }
    }
    let equipped = DamageInputs {
        attacker_level: source.level,
        target_level: source.target_level,
        attacker_stats: equipped_stats,
        target_stats: Vec::new(),
        resources: Vec::new(),
    };
    equipped.validate()?;
    Ok(AssembledLoadout {
        unequipped,
        equipped,
        unmapped_keys: unmapped.into_iter().collect(),
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct AuthorityReport {
    pub avatar: u32,
    pub attacker_level: u16,
    pub target_level: u16,
    pub base_atk: f64,
    pub base_hp: f64,
    pub final_atk: f64,
    pub final_hp: f64,
    pub final_defense: f64,
    pub crit_rate: f64,
    pub crit_dmg: f64,
    pub elemental_mastery: f64,
    pub energy_recharge: f64,
    pub healing_bonus: f64,
    pub incoming_healing_bonus: f64,
    pub shield_strength: f64,
    pub movement_speed_bonus: f64,
    pub skill_cooldown_reduction: f64,
    pub all_damage_bonus: f64,
    pub damage_taken_reduction: f64,
    pub damage_bonus: Vec<(&'static str, f64)>,
    pub resistances: Vec<(&'static str, f64)>,
    pub attack_damage_bonus: Vec<(&'static str, f64)>,
    pub unmapped_keys: Vec<u32>,
}

impl AuthorityReport {
    pub fn attack_damage_bonus(&self, damage_type: astralia_combat::core::DamageType) -> f64 {
        let name = match damage_type {
            astralia_combat::core::DamageType::Normal => "Normal",
            astralia_combat::core::DamageType::Charged => "Charged",
            astralia_combat::core::DamageType::Plunging => "Plunging",
            astralia_combat::core::DamageType::ElementalSkill => "ElementalSkill",
            astralia_combat::core::DamageType::ElementalBurst => "ElementalBurst",
            _ => return 0.0,
        };
        self.attack_damage_bonus
            .iter()
            .find_map(|&row| (row.0 == name).then_some(row.1))
            .unwrap_or(0.0)
    }
}

pub fn report_from_inputs(avatar: u32, assembled: &AssembledLoadout) -> AuthorityReport {
    let stat = |inputs: &DamageInputs, stat: Stat| {
        inputs
            .attacker_stats
            .iter()
            .find(|row| row.stat == stat)
            .map(|row| row.value.get())
            .unwrap_or(0.)
    };
    let element_name = |element: Element| match element {
        Element::Physical => "Physical",
        Element::Pyro => "Pyro",
        Element::Hydro => "Hydro",
        Element::Electro => "Electro",
        Element::Cryo => "Cryo",
        Element::Dendro => "Dendro",
        Element::Anemo => "Anemo",
        Element::Geo => "Geo",
    };
    let mut damage_bonus = Vec::new();
    let mut resistances = Vec::new();
    for row in &assembled.equipped.attacker_stats {
        if let Stat::DamageBonus(element) = row.stat {
            if row.value.get() != 0.0 {
                damage_bonus.push((element_name(element), row.value.get()));
            }
        } else if let Stat::Resistance(element) = row.stat
            && row.value.get() != 0.0
        {
            resistances.push((element_name(element), row.value.get()));
        }
    }
    damage_bonus.sort_by(|a, b| a.0.cmp(b.0));
    resistances.sort_by(|a, b| a.0.cmp(b.0));
    let attack_type_name = |damage_type: astralia_combat::core::DamageType| match damage_type {
        astralia_combat::core::DamageType::Normal => "Normal",
        astralia_combat::core::DamageType::Charged => "Charged",
        astralia_combat::core::DamageType::Plunging => "Plunging",
        astralia_combat::core::DamageType::ElementalSkill => "ElementalSkill",
        astralia_combat::core::DamageType::ElementalBurst => "ElementalBurst",
        _ => "Other",
    };
    let mut attack_damage_bonus = Vec::new();
    for row in &assembled.equipped.attacker_stats {
        if let Stat::AttackDamageBonus(damage_type) = row.stat
            && row.value.get() != 0.0
        {
            attack_damage_bonus.push((attack_type_name(damage_type), row.value.get()));
        }
    }
    attack_damage_bonus.sort_by(|a, b| a.0.cmp(b.0));
    AuthorityReport {
        avatar,
        attacker_level: assembled.equipped.attacker_level,
        target_level: assembled.equipped.target_level,
        base_atk: stat(&assembled.unequipped, Stat::BaseAtk),
        base_hp: stat(&assembled.unequipped, Stat::BaseHp),
        final_atk: stat(&assembled.equipped, Stat::Atk),
        final_hp: stat(&assembled.equipped, Stat::Hp),
        final_defense: stat(&assembled.equipped, Stat::Def),
        crit_rate: stat(&assembled.equipped, Stat::CritRate),
        crit_dmg: stat(&assembled.equipped, Stat::CritDmg),
        elemental_mastery: stat(&assembled.equipped, Stat::ElementalMastery),
        energy_recharge: stat(&assembled.equipped, Stat::EnergyRecharge),
        healing_bonus: stat(&assembled.equipped, Stat::HealingBonus),
        incoming_healing_bonus: stat(&assembled.equipped, Stat::IncomingHealingBonus),
        shield_strength: stat(&assembled.equipped, Stat::ShieldStrength),
        movement_speed_bonus: stat(&assembled.equipped, Stat::MovementSpeed),
        skill_cooldown_reduction: stat(&assembled.equipped, Stat::SkillCooldownReduction),
        all_damage_bonus: stat(&assembled.equipped, Stat::AllDamageBonus),
        damage_taken_reduction: stat(&assembled.equipped, Stat::DamageTakenReduction),
        damage_bonus,
        resistances,
        attack_damage_bonus,
        unmapped_keys: assembled.unmapped_keys.clone(),
    }
}

pub fn assemble_authority_report(
    world: &crate::world::World,
    avatars: Option<&astralia_protocol::resource::avatars::AvatarCatalog>,
    avatar_id: u32,
    target_level: Option<u16>,
) -> Result<AuthorityReport, CombatError> {
    if avatar_id == 0 {
        return Err(CombatError::Invalid);
    }
    let roster = &world.roster;
    let row = avatars
        .and_then(|catalog| catalog.get(avatar_id))
        .ok_or(CombatError::Unsupported)?;
    let variant = roster
        .protagonist_element
        .and_then(|element| row.variant_for_element(element.resource_key()));
    let definition = match (variant, roster.maximum) {
        (Some(variant), true) => &variant.maximum,
        (Some(variant), false) => &variant.base,
        (None, true) => &row.maximum,
        (None, false) => &row.base,
    };
    let fixed_level = astralia_protocol::resource::snezhnaya_content::trial_level(avatar_id);
    let level = u16::try_from(fixed_level.unwrap_or(if roster.maximum { row.level } else { 1 }))
        .map_err(|_| CombatError::Invalid)?;
    let target_level = target_level.unwrap_or(level);

    let weapon_level_for = |weapon: &astralia_core::domain::WeaponInstance| -> u32 {
        u32::from(if weapon.level == 0 {
            if weapon.maximum { 90 } else { 1 }
        } else {
            weapon.level
        })
    };
    let mut weapon_base_attack = None;
    let mut weapon_extra_props: Vec<(u32, f64)> = Vec::new();
    let mut permanent_weapon_effect = None;

    let mut equipped_weapon = None;
    let growth_at = astralia_protocol::resource::catalogs::weapon_growth::at;
    if let Some(wep_equip) = roster
        .equipment
        .iter()
        .find(|e| e.avatar == avatar_id && e.slot == 6 && e.item != 0)
    {
        let serial = wep_equip.item & 0x7fff_ffff;

        let mut read_growth = |weapon_id: u32, level: u32| {
            if let Some(grown) = growth_at(weapon_id, level) {
                for (key, value) in &grown.props {
                    match *key {
                        PROP_BASE_ATTACK => weapon_base_attack = Some(f64::from(*value)),
                        1 | 7 => {}
                        _ => weapon_extra_props.push((*key, f64::from(*value))),
                    }
                }
            }
        };
        if let Some(weapon) = roster.weapons.iter().find(|w| w.serial == serial) {
            read_growth(weapon.id, weapon_level_for(weapon));
            equipped_weapon = Some((weapon.id, weapon.refinement));
            let affix =
                astralia_protocol::resource::catalogs::weapon_growth::affix_props(weapon.id, weapon.refinement)
                    .unwrap_or_default();
            permanent_weapon_effect =
                uncovered_weapon_effect(weapon.id, affix).map(|effect| (effect, weapon.refinement));
            weapon_extra_props.extend(affix.iter().map(|&(key, value)| (key, f64::from(value))));
        } else {
            read_growth(wep_equip.item & 0x1fff_ffff, 90);
        }
    }

    let starter_attack = weapon_base_attack
        .and_then(|_| growth_at(row.base.weapon_id, 1))
        .and_then(|growth| {
            growth
                .props
                .into_iter()
                .find_map(|(key, value)| (key == PROP_BASE_ATTACK).then_some(f64::from(value)))
        })
        .unwrap_or_default();

    let resolve_artifacts = |catalog: &astralia_protocol::resource::artifacts::Catalog| -> Vec<ArtifactRowSource> {
        let mut rows = Vec::new();
        for equipped in roster.equipment.iter().filter(|e| e.avatar == avatar_id && e.slot != 6) {
            let key = equipped.item & astralia_core::domain::ArtifactEdit::ITEM_MASK;
            let id = astralia_core::domain::ArtifactEdit::catalog_id(key);
            let Some(slot) = catalog.slot(id) else {
                continue;
            };
            let mut main: Option<(u32, f64)> = None;
            let mut subs: Vec<(u32, f64)> = Vec::new();
            if let Some(edit) = roster.artifact_edits.iter().find(|e| e.item == key) {
                if let Some(r) = catalog.options.iter().find(|r| r.0 == id && r.1 == edit.main) {
                    main = Some((r.2, f64::from(r.3)));
                }
                subs.extend(
                    edit.sub_values(catalog.subs)
                        .map(|(prop, value)| (prop, f64::from(value))),
                );
            } else if let Some(definition) = catalog.definitions.iter().find(|r| r.0 == id) {
                if let Some(option) = catalog
                    .options
                    .iter()
                    .find(|option| option.0 == id && option.1 == definition.1)
                {
                    main = Some((option.2, f64::from(option.3)));
                }
                for roll in catalog.default_rolls(&definition.2) {
                    if let Some(r) = catalog.subs.iter().find(|r| r.0 == *roll) {
                        subs.push((r.1, f64::from(r.2)));
                    }
                }
            }
            let Some(main) = main else {
                continue;
            };
            rows.push(ArtifactRowSource {
                item: id,
                slot,
                main,
                subs,
            });
        }
        rows
    };
    let mut artifacts = resolve_artifacts(astralia_protocol::resource::catalogs::artifacts_catalog());
    if artifacts.is_empty() {
        artifacts = resolve_artifacts(astralia_protocol::resource::artifacts::default_catalog());
    }

    let source = GearSource {
        avatar_hp: f64::from(definition.hp),
        avatar_attack: f64::from(definition.attack) - starter_attack,
        avatar_defense: f64::from(definition.defense),
        avatar_critical: f64::from(definition.critical),
        avatar_critical_hurt: f64::from(definition.critical_hurt),
        level,
        target_level,
        weapon_base_attack,
        weapon_extra_props,
        artifacts,
    };
    let status = roster.status_overrides(avatar_id).collect::<Vec<_>>();
    let promotion = if roster.maximum
        && fixed_level.is_none()
        && astralia_protocol::resource::catalogs::cached_avatars()
            .and_then(|catalog| catalog.get(avatar_id))
            .is_some_and(|current| std::ptr::eq(row, current))
    {
        astralia_protocol::resource::catalogs::max_promotion_properties(avatar_id)
    } else {
        &[]
    };
    let mut assembled = assemble_loadout_with_status(&source, &status, promotion)?;
    if let Some((effect, refinement)) = permanent_weapon_effect {
        effect.apply(
            &mut assembled.equipped,
            &reference_combat_tables()?.equipment_parameters,
            refinement,
        )?;
    }
    let mut sets = std::collections::BTreeMap::<u32, u8>::new();
    for piece in &source.artifacts {
        if let Some((set, _)) = astralia_protocol::resource::catalogs::artifact_sets::piece_identity(
            astralia_core::domain::ArtifactEdit::catalog_id(piece.item),
        ) {
            *sets.entry(set).or_default() += 1;
        }
    }

    let defenders_will_pieces = sets
        .get(&astralia_combat::artifact::defenders_will::set_id())
        .copied()
        .unwrap_or(0);

    let set_properties = astralia_protocol::resource::catalogs::artifact_sets::set_fight_properties();
    for &(set, threshold, bonuses) in set_properties {
        if usize::from(sets.get(&set).copied().unwrap_or(0)) < threshold {
            continue;
        }
        for &(key, value) in bonuses {
            match stat_for_key(key) {
                Some(EquipmentProperty::Add(stat)) => {
                    add_stat(&mut assembled.equipped.attacker_stats, stat, f64::from(value))?
                }
                Some(EquipmentProperty::PercentOfBase { base, total }) => {
                    let base_value = assembled
                        .unequipped
                        .attacker_stats
                        .iter()
                        .find(|row| row.stat == base)
                        .ok_or(CombatError::MissingStat(base))?
                        .value
                        .get();
                    add_stat(
                        &mut assembled.equipped.attacker_stats,
                        total,
                        base_value * f64::from(value),
                    )?;
                }
                None => {
                    if !assembled.unmapped_keys.contains(&key) {
                        assembled.unmapped_keys.push(key);
                    }
                }
            }
        }
    }
    use astralia_combat::artifact::tiny_miracle;
    if sets.get(&tiny_miracle::set_id()).copied().unwrap_or_default() >= 2
        && !set_properties
            .iter()
            .any(|(id, n, props)| *id == tiny_miracle::set_id() && *n == 2 && !props.is_empty())
    {
        assembled.equipped = tiny_miracle::apply_two_piece_all_elem_res(
            &assembled.equipped,
            reference_combat_tables()?
                .equipment_parameters
                .affix(tiny_miracle::affix_id(), 0)?,
        )?;
    }

    if defenders_will_pieces >= 4
        && roster.team.contains(&avatar_id)
        && let Some(catalog) = avatars
    {
        let params = astralia_combat::artifact::defenders_will::resolve_4pc(
            &reference_combat_tables()?.equipment_parameters,
        )?;
        let elements: std::collections::BTreeSet<Element> =
            party_elements(roster, catalog).into_iter().flatten().collect();
        if !elements.is_empty() {
            assembled.equipped.attacker_stats = astralia_combat::artifact::defenders_will::project_resistances(
                &assembled.equipped.attacker_stats,
                &elements,
                params.resist_up,
            )?;
        }
    }
    if roster.team.contains(&avatar_id)
        && let Some(catalog) = avatars
    {
        let effects = profile_resonance_stats(party_elements(roster, catalog))?;
        let bonuses = effects
            .into_iter()
            .map(|(stat, formula)| formula.evaluate(&mut assembled.equipped).map(|value| (stat, value)))
            .collect::<Result<Vec<_>, _>>()?;
        for (stat, value) in bonuses {
            add_stat(&mut assembled.equipped.attacker_stats, stat, value)?;
        }

        if let Some((weapon_id, refinement)) = equipped_weapon {
            let elements = party_elements(roster, catalog);
            let wielder = roster
                .team
                .iter()
                .position(|&member| member == avatar_id)
                .and_then(|index| elements[index]);
            if let Some(wielder) = wielder
                && let Some(applier) = astralia_combat::weapon::team_composition_stat_effect(weapon_id)
            {
                applier(
                    &mut assembled.equipped,
                    &reference_combat_tables()?.equipment_parameters,
                    refinement,
                    &elements,
                    wielder,
                )?;
            }

            if let Some(wielder) = wielder
                && let Some(applier) = astralia_combat::weapon::origin_aware_composition_stat_effect(weapon_id)
            {
                let natlan = roster.team.map(|member| {
                    catalog
                        .get(member)
                        .is_some_and(|row| astralia_combat::weapon::chain_breaker::is_natlan_avatar(row.base.id))
                });
                applier(
                    &mut assembled.equipped,
                    &reference_combat_tables()?.equipment_parameters,
                    refinement,
                    &elements,
                    &natlan,
                    wielder,
                )?;
            }
        }
    }
    if roster.selected == avatar_id
        && let Some(ring) = &world.barbara_melody_loop
    {
        add_stat(
            &mut assembled.equipped.attacker_stats,
            Stat::DamageBonus(Element::Hydro),
            ring.hydro_damage_bonus(std::time::Instant::now()),
        )?;
    }
    Ok(report_from_inputs(avatar_id, &assembled))
}
