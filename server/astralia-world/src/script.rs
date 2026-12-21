use astralia_core::MAX_TRANSFORM_COMPONENT;
use astralia_core::Vec3;
use mlua::{Function, Lua, Table, VmState};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};
use thiserror::Error;
const MAX_SOURCE: usize = 256 * 1024;
const VM_MEMORY: usize = 2 * 1024 * 1024;
const CALLBACK_BUDGET: Duration = Duration::from_millis(20);
#[derive(Debug, Error)]
pub enum ScriptError {
    #[error("")]
    SourceBudget,
    #[error("")]
    Runtime(#[from] mlua::Error),
    #[error("")]
    InvalidEffect,
}
struct Context {
    lua: Lua,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GroupMonster {
    pub config: u32,
    pub monster: u32,
    pub level: u16,
    pub position: Vec3,
    pub rotation: Vec3,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GroupObject {
    pub config: u32,
    pub id: u32,
    pub state: u32,
    pub position: Vec3,
    pub rotation: Vec3,
    pub route_id: u32,
    pub start_route: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GroupRegion {
    pub config: u32,
    pub shape: String,
    pub radius: f32,
    pub size: Vec3,
    pub position: Vec3,
}

#[derive(Debug, Clone)]
pub struct GroupSuite {
    pub suite_index: u32,
    pub monsters: Vec<GroupMonster>,
    pub gadgets: Vec<GroupObject>,
    pub npcs: Vec<GroupObject>,
    pub regions: Vec<GroupRegion>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GroupEffect {
    CreateMonster { config: u32, delay_seconds: f64 },
    AddSuite { suite: u32 },
}

#[derive(Debug, Clone, PartialEq)]
pub enum GroupEvent {
    GroupLoad,
    GadgetCreate {
        config_id: u32,
    },
    AnyMonsterDie {
        config_id: u32,
    },
    AnyGadgetDie {
        config_id: u32,
    },
    GadgetStateChange {
        config_id: u32,
        state: u32,
    },
    SelectOption {
        config_id: u32,
        option_id: u32,
    },
    EnterRegion {
        config_id: u32,
    },
    VariableChange {
        name: String,
        value: i32,
    },
    PlatformReachPoint {
        config_id: u32,
        route_id: u32,
        point_id: u32,
    },
    TimerEvent {
        source: String,
    },
    ChallengeSuccess {
        challenge_index: u32,
    },
    ChallengeFail {
        challenge_index: u32,
    },
}

impl GroupEvent {
    fn event_name(&self) -> &'static str {
        match self {
            Self::GroupLoad => "EVENT_GROUP_LOAD",
            Self::GadgetCreate { .. } => "EVENT_GADGET_CREATE",
            Self::AnyMonsterDie { .. } => "EVENT_ANY_MONSTER_DIE",
            Self::AnyGadgetDie { .. } => "EVENT_ANY_GADGET_DIE",
            Self::GadgetStateChange { .. } => "EVENT_GADGET_STATE_CHANGE",
            Self::SelectOption { .. } => "EVENT_SELECT_OPTION",
            Self::EnterRegion { .. } => "EVENT_ENTER_REGION",
            Self::VariableChange { .. } => "EVENT_VARIABLE_CHANGE",
            Self::PlatformReachPoint { .. } => "EVENT_PLATFORM_REACH_POINT",
            Self::TimerEvent { .. } => "EVENT_TIMER_EVENT",
            Self::ChallengeSuccess { .. } => "EVENT_CHALLENGE_SUCCESS",
            Self::ChallengeFail { .. } => "EVENT_CHALLENGE_FAIL",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct GroupScriptState {
    pub active_suites: BTreeSet<u32>,
    pub variables: BTreeMap<String, i32>,
    pub living_monsters: u32,
    pub living_gadgets: BTreeMap<u32, u32>,
    pub gadget_states: BTreeMap<u32, u32>,
    pub region_avatar_counts: BTreeMap<u32, u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GroupRuntimeEffect {
    CreateMonster {
        config: u32,
        delay_seconds: f64,
    },
    CreateGadget {
        config: u32,
    },
    AddSuite {
        suite: u32,
    },
    RemoveSuite {
        suite: u32,
    },
    GoToSuite {
        suite: u32,
    },
    RefreshGroup {
        suite: u32,
    },
    KillEntity {
        config: u32,
    },
    RemoveEntity {
        config: u32,
    },
    SetGadgetState {
        config: u32,
        state: u32,
    },
    SetWorktopOptions {
        config: u32,
        options: Vec<u32>,
    },
    DelWorktopOption {
        config: u32,
        option: u32,
    },
    StartPlatform {
        config: u32,
    },
    StopPlatform {
        config: u32,
    },
    SetPlatformRouteId {
        config: u32,
        route_id: u32,
    },
    CreateGroupTimerEvent {
        source: String,
        delay_seconds: f64,
    },
    CancelGroupTimerEvent {
        source: String,
    },
    ActiveChallenge {
        challenge_index: u32,
        challenge_id: u32,
        duration_seconds: u32,
        group_id: u32,
        target_count: u32,
    },
    StopChallenge {
        challenge_index: u32,
        success: bool,
    },
    SetVariable {
        name: String,
        value: i32,
    },
    AddQuestProgress {
        progress: String,
    },
    ShowReminder {
        reminder_id: u32,
    },
    ScenePlaySound {
        sound_name: String,
        pos: [f32; 3],
        play_type: u32,
    },
}

#[derive(Debug, PartialEq)]
pub struct GroupMonsterSpawn {
    pub placement: GroupMonster,
    pub delay_seconds: f64,
}

pub fn resolve_group_monster_spawns(
    source: &str,
    expected_group: u32,
    effects: &[GroupEffect],
) -> Result<Vec<GroupMonsterSpawn>, ScriptError> {
    if effects.is_empty() {
        return Ok(Vec::new());
    }
    let context = load_group(source, expected_group)?;
    let globals = context.lua.globals();
    let suites: Table = globals.get("suites")?;
    let mut scheduled = std::collections::BTreeSet::new();
    let mut result = Vec::new();
    for effect in effects {
        let (members, delay_seconds) = match *effect {
            GroupEffect::CreateMonster { config, delay_seconds }
                if delay_seconds.is_finite() && delay_seconds >= 0.0 =>
            {
                let selector = context.lua.create_table()?;
                selector.set("monsters", context.lua.create_sequence_from([config])?)?;
                (suite_rows(&globals, &selector, "monsters")?, delay_seconds)
            }
            GroupEffect::AddSuite { suite } => {
                let suite: Table = suites.raw_get(suite)?;
                (suite_rows(&globals, &suite, "monsters")?, 0.0)
            }
            _ => return Err(ScriptError::InvalidEffect),
        };
        for (config, row) in members {
            if result.len() >= 128 || !scheduled.insert(config) {
                return Err(ScriptError::InvalidEffect);
            }
            result.push(GroupMonsterSpawn {
                placement: group_monster(config, &row)?,
                delay_seconds,
            });
        }
    }
    Ok(result)
}

pub fn group_monster_death_effects(
    source: &str,
    expected_group: u32,
    living_monsters: u32,
    defeated_config: u32,
) -> Result<Vec<GroupEffect>, ScriptError> {
    let mut state = GroupScriptState {
        living_monsters,
        ..Default::default()
    };
    let effects = run_group_event(
        source,
        expected_group,
        &mut state,
        &GroupEvent::AnyMonsterDie {
            config_id: defeated_config,
        },
    )?;
    let mut out = Vec::new();
    for effect in effects {
        match effect {
            GroupRuntimeEffect::CreateMonster { config, delay_seconds } => {
                out.push(GroupEffect::CreateMonster { config, delay_seconds });
            }
            GroupRuntimeEffect::AddSuite { suite }
            | GroupRuntimeEffect::GoToSuite { suite }
            | GroupRuntimeEffect::RefreshGroup { suite } => {
                out.push(GroupEffect::AddSuite { suite });
            }
            _ => {}
        }
    }
    Ok(out)
}

pub fn initial_group_variables(source: &str, expected_group: u32) -> Result<BTreeMap<String, i32>, ScriptError> {
    let context = load_group(source, expected_group)?;
    let globals = context.lua.globals();
    let mut vars = BTreeMap::new();
    if let Ok(Some(table)) = globals.get::<Option<Table>>("variables") {
        for row in table.sequence_values::<Table>() {
            let row = row?;
            if let (Ok(name), Ok(value)) = (row.get::<String>("name"), row.get::<i32>("value")) {
                vars.insert(name, value);
            }
        }
    }
    Ok(vars)
}

pub fn resolve_suite_placements(
    source: &str,
    expected_group: u32,
    suite_index: u32,
) -> Result<GroupSuite, ScriptError> {
    let context = load_group(source, expected_group)?;
    let globals = context.lua.globals();
    let suites: Table = globals.get("suites")?;
    read_suite(&globals, &suites, suite_index as usize)
}

pub fn resolve_monster_placement(
    source: &str,
    expected_group: u32,
    config_id: u32,
) -> Result<GroupMonster, ScriptError> {
    let context = load_group(source, expected_group)?;
    let globals = context.lua.globals();
    let selector = context.lua.create_table()?;
    selector.set("monsters", context.lua.create_sequence_from([config_id])?)?;
    let mut rows = suite_rows(&globals, &selector, "monsters")?;
    let (config, row) = rows.pop().ok_or(ScriptError::InvalidEffect)?;
    group_monster(config, &row)
}

pub fn resolve_gadget_placement(
    source: &str,
    expected_group: u32,
    config_id: u32,
) -> Result<GroupObject, ScriptError> {
    let context = load_group(source, expected_group)?;
    let globals = context.lua.globals();
    let selector = context.lua.create_table()?;
    selector.set("gadgets", context.lua.create_sequence_from([config_id])?)?;
    let mut rows = suite_rows(&globals, &selector, "gadgets")?;
    let (config, row) = rows.pop().ok_or(ScriptError::InvalidEffect)?;
    group_object(config, &row, "gadget_id")
}

pub fn next_monster_suite(
    source: &str,
    expected_group: u32,
    active_suites: &BTreeSet<u32>,
) -> Result<Option<GroupSuite>, ScriptError> {
    let context = load_group(source, expected_group)?;
    let globals = context.lua.globals();
    let suites: Table = globals.get("suites")?;
    let count = suites.raw_len();
    for idx in 1..=count {
        let suite_id = idx as u32;
        if active_suites.contains(&suite_id) {
            continue;
        }
        if let Ok(suite) = read_suite(&globals, &suites, idx)
            && !suite.monsters.is_empty()
        {
            return Ok(Some(suite));
        }
    }
    Ok(None)
}

pub fn run_group_event(
    source: &str,
    expected_group: u32,
    state: &mut GroupScriptState,
    event: &GroupEvent,
) -> Result<Vec<GroupRuntimeEffect>, ScriptError> {
    let context = load_group(source, expected_group)?;
    let lua = &context.lua;
    let globals = lua.globals();
    let init: Table = globals.get("init_config")?;
    let suites: Table = globals.get("suites")?;
    if state.active_suites.is_empty() {
        let initial_suite = select_initial_suite_index(&init, &suites)?;
        state.active_suites.insert(initial_suite as u32);
    }
    if state.variables.is_empty()
        && let Ok(Some(var_table)) = globals.get::<Option<Table>>("variables")
    {
        for row in var_table.sequence_values::<Table>() {
            if let Ok(row) = row
                && let (Ok(name), Ok(value)) = (row.get::<String>("name"), row.get::<i32>("value"))
            {
                state.variables.insert(name, value);
            }
        }
    }

    let mut trigger_names = BTreeSet::new();
    for &suite_id in &state.active_suites {
        if let Ok(suite) = suites.raw_get::<Table>(suite_id as usize)
            && let Ok(Some(names)) = suite.get::<Option<Table>>("triggers")
        {
            for name in names.sequence_values::<String>() {
                trigger_names.insert(name?);
            }
        }
    }
    if trigger_names.is_empty() {
        return Ok(Vec::new());
    }
    let Some(definitions) = globals.get::<Option<Table>>("triggers")? else {
        return Ok(Vec::new());
    };

    let effects = std::rc::Rc::new(std::cell::RefCell::new(Vec::<GroupRuntimeEffect>::new()));
    let vars = std::rc::Rc::new(std::cell::RefCell::new(state.variables.clone()));
    let gadget_states = std::rc::Rc::new(std::cell::RefCell::new(state.gadget_states.clone()));
    let region_counts = state.region_avatar_counts.clone();
    let living_monsters = state.living_monsters;

    let api = lua.create_table()?;
    api.set("PrintContextLog", lua.create_function(|_, _: mlua::MultiValue| Ok(0))?)?;
    api.set("PrintLog", lua.create_function(|_, _: mlua::MultiValue| Ok(0))?)?;
    api.set(
        "GetGroupMonsterCount",
        lua.create_function(move |_, _: mlua::MultiValue| Ok(living_monsters))?,
    )?;
    api.set(
        "GetGroupMonsterCountByGroupId",
        lua.create_function(move |_, (_, group): (Table, u32)| {
            Ok(if group == expected_group { living_monsters } else { 0 })
        })?,
    )?;
    let v_get = vars.clone();
    api.set(
        "GetGroupVariableValue",
        lua.create_function(move |_, (_, name): (Table, String)| Ok(*v_get.borrow().get(&name).unwrap_or(&0)))?,
    )?;
    let v_get_by = vars.clone();
    api.set(
        "GetGroupVariableValueByGroup",
        lua.create_function(move |_, (_, name, _group): (Table, String, u32)| {
            Ok(*v_get_by.borrow().get(&name).unwrap_or(&0))
        })?,
    )?;
    let (v_set, e_set) = (vars.clone(), effects.clone());
    api.set(
        "SetGroupVariableValue",
        lua.create_function(move |_, (_, name, value): (Table, String, i32)| {
            v_set.borrow_mut().insert(name.clone(), value);
            if e_set.borrow().len() < 128 {
                e_set.borrow_mut().push(GroupRuntimeEffect::SetVariable { name, value });
            }
            Ok(0)
        })?,
    )?;
    let (v_set_by, e_set_by) = (vars.clone(), effects.clone());
    api.set(
        "SetGroupVariableValueByGroup",
        lua.create_function(move |_, (_, name, value, group): (Table, String, i32, u32)| {
            if group == expected_group {
                v_set_by.borrow_mut().insert(name.clone(), value);
                if e_set_by.borrow().len() < 128 {
                    e_set_by
                        .borrow_mut()
                        .push(GroupRuntimeEffect::SetVariable { name, value });
                }
            }
            Ok(0)
        })?,
    )?;
    let (v_chg, e_chg) = (vars.clone(), effects.clone());
    api.set(
        "ChangeGroupVariableValue",
        lua.create_function(move |_, (_, name, delta): (Table, String, i32)| {
            let next = v_chg.borrow().get(&name).copied().unwrap_or(0).saturating_add(delta);
            v_chg.borrow_mut().insert(name.clone(), next);
            if e_chg.borrow().len() < 128 {
                e_chg
                    .borrow_mut()
                    .push(GroupRuntimeEffect::SetVariable { name, value: next });
            }
            Ok(0)
        })?,
    )?;
    let (v_chg_by, e_chg_by) = (vars.clone(), effects.clone());
    api.set(
        "ChangeGroupVariableValueByGroup",
        lua.create_function(move |_, (_, name, delta, group): (Table, String, i32, u32)| {
            if group == expected_group {
                let next = v_chg_by.borrow().get(&name).copied().unwrap_or(0).saturating_add(delta);
                v_chg_by.borrow_mut().insert(name.clone(), next);
                if e_chg_by.borrow().len() < 128 {
                    e_chg_by
                        .borrow_mut()
                        .push(GroupRuntimeEffect::SetVariable { name, value: next });
                }
            }
            Ok(0)
        })?,
    )?;
    let gs_get = gadget_states.clone();
    api.set(
        "GetGadgetStateByConfigId",
        lua.create_function(move |_, (_, _group, config): (Table, u32, u32)| {
            Ok(*gs_get.borrow().get(&config).unwrap_or(&0))
        })?,
    )?;
    let (gs_set, e_gs) = (gadget_states.clone(), effects.clone());
    api.set(
        "SetGadgetStateByConfigId",
        lua.create_function(move |_, (_, config, st): (Table, u32, u32)| {
            gs_set.borrow_mut().insert(config, st);
            if e_gs.borrow().len() < 128 {
                e_gs.borrow_mut()
                    .push(GroupRuntimeEffect::SetGadgetState { config, state: st });
            }
            Ok(0)
        })?,
    )?;
    let (gs_set2, e_gs2) = (gadget_states.clone(), effects.clone());
    api.set(
        "SetGroupGadgetStateByConfigId",
        lua.create_function(move |_, (_, group, config, st): (Table, u32, u32, u32)| {
            if group == expected_group {
                gs_set2.borrow_mut().insert(config, st);
                if e_gs2.borrow().len() < 128 {
                    e_gs2
                        .borrow_mut()
                        .push(GroupRuntimeEffect::SetGadgetState { config, state: st });
                }
            }
            Ok(0)
        })?,
    )?;
    api.set(
        "GetRegionEntityCount",
        lua.create_function(move |_, (_, args): (Table, Table)| {
            let region_eid = args.get::<Option<u32>>("region_eid")?.unwrap_or_default();
            Ok(*region_counts.get(&region_eid).unwrap_or(&0))
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "CreateMonster",
        lua.create_function(move |_, (_, args): (Table, Table)| {
            let config = args.get::<u32>("config_id")?;
            let delay_seconds = args.get::<Option<f64>>("delay_time")?.unwrap_or_default();
            if config == 0 || !delay_seconds.is_finite() || delay_seconds < 0.0 || sink.borrow().len() >= 128 {
                return Err(mlua::Error::external(ScriptError::InvalidEffect));
            }
            sink.borrow_mut()
                .push(GroupRuntimeEffect::CreateMonster { config, delay_seconds });
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "CreateGadget",
        lua.create_function(move |_, (_, args): (Table, Table)| {
            let config = args.get::<u32>("config_id")?;
            if config != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::CreateGadget { config });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "AddExtraGroupSuite",
        lua.create_function(move |_, (_, group, suite): (Table, u32, u32)| {
            if group != expected_group || suite == 0 || sink.borrow().len() >= 128 {
                return Err(mlua::Error::external(ScriptError::InvalidEffect));
            }
            sink.borrow_mut().push(GroupRuntimeEffect::AddSuite { suite });
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "RemoveExtraGroupSuite",
        lua.create_function(move |_, (_, group, suite): (Table, u32, u32)| {
            if group == expected_group && suite != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::RemoveSuite { suite });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "KillExtraGroupSuite",
        lua.create_function(move |_, (_, group, suite): (Table, u32, u32)| {
            if group == expected_group && suite != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::RemoveSuite { suite });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "SetFlowSuite",
        lua.create_function(move |_, (_, group, suite): (Table, u32, u32)| {
            if group == expected_group && suite != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::AddSuite { suite });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "AutoMonsterTide",
        lua.create_function(
            move |_,
                  (_, _tide_index, group, orders, _total, _min, _max): (
                Table,
                u32,
                u32,
                Table,
                Option<u32>,
                Option<u32>,
                Option<u32>,
            )| {
                if group == expected_group {
                    for cfg in orders.sequence_values::<u32>().flatten() {
                        if cfg != 0 && sink.borrow().len() < 128 {
                            sink.borrow_mut().push(GroupRuntimeEffect::CreateMonster {
                                config: cfg,
                                delay_seconds: 0.0,
                            });
                        }
                    }
                }
                Ok(0)
            },
        )?,
    )?;
    api.set(
        "GetServerTime",
        lua.create_function(|_, _: mlua::MultiValue| {
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs() as u32);
            Ok(secs)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "GoToGroupSuite",
        lua.create_function(move |_, (_, group, suite): (Table, u32, u32)| {
            if group == expected_group && suite != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::GoToSuite { suite });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "RefreshGroup",
        lua.create_function(move |_, (_, args): (Table, Table)| {
            let group = args.get::<Option<u32>>("group_id")?.unwrap_or(expected_group);
            let suite = args.get::<Option<u32>>("suite")?.unwrap_or(1);
            if group == expected_group && suite != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::RefreshGroup { suite });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "KillEntityByConfigId",
        lua.create_function(move |_, (_, args): (Table, Table)| {
            let config = args.get::<Option<u32>>("config_id")?.unwrap_or_default();
            if config != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::KillEntity { config });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "RemoveEntityByConfigId",
        lua.create_function(move |_, (_, group, _etype, config): (Table, u32, mlua::Value, u32)| {
            if group == expected_group && config != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::RemoveEntity { config });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "SetWorktopOptionsByGroupId",
        lua.create_function(move |_, (_, group, config, opts): (Table, u32, u32, Table)| {
            if group == expected_group && config != 0 && sink.borrow().len() < 128 {
                let options = opts.sequence_values::<u32>().filter_map(Result::ok).collect();
                sink.borrow_mut()
                    .push(GroupRuntimeEffect::SetWorktopOptions { config, options });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "DelWorktopOptionByGroupId",
        lua.create_function(move |_, (_, group, config, option): (Table, u32, u32, u32)| {
            if group == expected_group && config != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut()
                    .push(GroupRuntimeEffect::DelWorktopOption { config, option });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "ActiveChallenge",
        lua.create_function(
            move |_,
                  (_, challenge_index, challenge_id, duration_seconds, group_id, _param4, target_count): (
                Table,
                u32,
                u32,
                u32,
                u32,
                Option<u32>,
                Option<u32>,
            )| {
                if sink.borrow().len() < 128 {
                    sink.borrow_mut().push(GroupRuntimeEffect::ActiveChallenge {
                        challenge_index,
                        challenge_id,
                        duration_seconds,
                        group_id: if group_id == 0 { expected_group } else { group_id },
                        target_count: target_count.unwrap_or(1).max(1),
                    });
                }
                Ok(0)
            },
        )?,
    )?;
    let sink = effects.clone();
    api.set(
        "StopChallenge",
        lua.create_function(move |_, (_, challenge_index, result): (Table, u32, u32)| {
            if sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::StopChallenge {
                    challenge_index,
                    success: result != 0,
                });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "AddQuestProgress",
        lua.create_function(move |_, (_, progress): (Table, String)| {
            if !progress.is_empty() && sink.borrow().len() < 128 {
                sink.borrow_mut()
                    .push(GroupRuntimeEffect::AddQuestProgress { progress });
            }
            Ok(0)
        })?,
    )?;
    let living_gadgets = state.living_gadgets.clone();
    let lg_count = living_gadgets.clone();
    api.set(
        "CheckRemainGadgetCountByGroupId",
        lua.create_function(move |_, (_, args): (Table, Table)| {
            let group = args.get::<Option<u32>>("group_id")?.unwrap_or(expected_group);
            if group != expected_group {
                return Ok(0u32);
            }
            Ok(lg_count.len() as u32)
        })?,
    )?;
    let lg_by_id = living_gadgets.clone();
    api.set(
        "GetGroupGadgetCountByGroupId",
        lua.create_function(move |_, (_, group): (Table, u32)| {
            Ok(if group == expected_group {
                lg_by_id.len() as u32
            } else {
                0
            })
        })?,
    )?;
    api.set(
        "GetGadgetIdByEntityId",
        lua.create_function(move |_, (_, entity_id): (Table, u32)| {
            Ok(living_gadgets.get(&entity_id).copied().unwrap_or(entity_id))
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "StartPlatform",
        lua.create_function(move |_, (_, config): (Table, u32)| {
            if config != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::StartPlatform { config });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "StopPlatform",
        lua.create_function(move |_, (_, config): (Table, u32)| {
            if config != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::StopPlatform { config });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "SetPlatformRouteId",
        lua.create_function(move |_, (_, config, route_id): (Table, u32, u32)| {
            if config != 0 && route_id != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut()
                    .push(GroupRuntimeEffect::SetPlatformRouteId { config, route_id });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "CreateGroupTimerEvent",
        lua.create_function(move |_, (_, group, source, delay): (Table, u32, String, f64)| {
            if group == expected_group
                && !source.is_empty()
                && delay.is_finite()
                && delay >= 0.0
                && sink.borrow().len() < 128
            {
                sink.borrow_mut().push(GroupRuntimeEffect::CreateGroupTimerEvent {
                    source,
                    delay_seconds: delay,
                });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "CancelGroupTimerEvent",
        lua.create_function(move |_, (_, group, source): (Table, u32, String)| {
            if group == expected_group && !source.is_empty() && sink.borrow().len() < 128 {
                sink.borrow_mut()
                    .push(GroupRuntimeEffect::CancelGroupTimerEvent { source });
            }
            Ok(0)
        })?,
    )?;
    let (gs_chg, e_chg_g) = (gadget_states.clone(), effects.clone());
    api.set(
        "ChangeGroupGadget",
        lua.create_function(move |_, (_, args): (Table, Table)| {
            let config = args.get::<Option<u32>>("config_id")?.unwrap_or_default();
            let st = args.get::<Option<u32>>("state")?.unwrap_or_default();
            if config != 0 && e_chg_g.borrow().len() < 128 {
                gs_chg.borrow_mut().insert(config, st);
                e_chg_g
                    .borrow_mut()
                    .push(GroupRuntimeEffect::SetGadgetState { config, state: st });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "KillGroupEntity",
        lua.create_function(move |_, (_, args): (Table, Table)| {
            let group = args.get::<Option<u32>>("group_id")?.unwrap_or(expected_group);
            if group == expected_group {
                for key in ["monsters", "gadgets"] {
                    if let Ok(Some(list)) = args.get::<Option<Table>>(key) {
                        for cfg in list.sequence_values::<u32>().flatten() {
                            if cfg != 0 && sink.borrow().len() < 128 {
                                sink.borrow_mut().push(GroupRuntimeEffect::KillEntity { config: cfg });
                            }
                        }
                    }
                }
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "StartChallenge",
        lua.create_function(move |_, args: mlua::MultiValue| {
            let mut iter = args.into_iter();
            let _ctx = iter.next();
            let challenge_index = match iter.next() {
                Some(mlua::Value::Integer(v)) if v >= 0 => v as u32,
                Some(mlua::Value::Number(v)) if v >= 0.0 => v as u32,
                _ => 0,
            };
            let challenge_id = match iter.next() {
                Some(mlua::Value::Integer(v)) if v >= 0 => v as u32,
                Some(mlua::Value::Number(v)) if v >= 0.0 => v as u32,
                _ => 0,
            };
            let mut duration_seconds = 0u32;
            let mut group_id = expected_group;
            let mut target_count = 1u32;
            match iter.next() {
                Some(mlua::Value::Table(tbl)) => {
                    let vals: Vec<u32> = tbl
                        .sequence_values::<i64>()
                        .filter_map(|v| v.ok().filter(|&n| n >= 0).map(|n| n as u32))
                        .collect();
                    if let Some(&v) = vals.get(2)
                        && v > 0
                    {
                        target_count = v;
                    }
                }
                Some(mlua::Value::Integer(v)) if v >= 0 => {
                    duration_seconds = v as u32;
                    if let Some(mlua::Value::Integer(g)) = iter.next()
                        && g > 0
                    {
                        group_id = g as u32;
                    }
                    let _p4 = iter.next();
                    if let Some(mlua::Value::Integer(t)) = iter.next()
                        && t > 0
                    {
                        target_count = t as u32;
                    }
                }
                _ => {}
            }
            if sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::ActiveChallenge {
                    challenge_index,
                    challenge_id,
                    duration_seconds,
                    group_id,
                    target_count: target_count.max(1),
                });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "ShowReminder",
        lua.create_function(move |_, (_, reminder_id): (Table, u32)| {
            if reminder_id != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::ShowReminder { reminder_id });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "ShowReminderRadius",
        lua.create_function(move |_, args: mlua::MultiValue| {
            let mut iter = args.into_iter();
            let _ctx = iter.next();
            let reminder_id = match iter.next() {
                Some(mlua::Value::Integer(v)) if v > 0 => v as u32,
                Some(mlua::Value::Number(v)) if v > 0.0 => v as u32,
                _ => 0,
            };
            if reminder_id != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::ShowReminder { reminder_id });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "ShowReminderByUid",
        lua.create_function(move |_, args: mlua::MultiValue| {
            let mut iter = args.into_iter();
            let _ctx = iter.next();
            let _uids = iter.next();
            let reminder_id = match iter.next() {
                Some(mlua::Value::Integer(v)) if v > 0 => v as u32,
                Some(mlua::Value::Number(v)) if v > 0.0 => v as u32,
                _ => 0,
            };
            if reminder_id != 0 && sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::ShowReminder { reminder_id });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "ScenePlaySound",
        lua.create_function(move |_, (_, args): (Table, Table)| {
            let sound_name = args.get::<Option<String>>("sound_name")?.unwrap_or_default();
            let play_type = args.get::<Option<u32>>("play_type")?.unwrap_or(1);
            let pos = args
                .get::<Option<Table>>("play_pos")?
                .map(|t| {
                    [
                        t.get::<Option<f32>>("x").ok().flatten().unwrap_or(0.0),
                        t.get::<Option<f32>>("y").ok().flatten().unwrap_or(0.0),
                        t.get::<Option<f32>>("z").ok().flatten().unwrap_or(0.0),
                    ]
                })
                .unwrap_or([0.0, 0.0, 0.0]);
            if !sound_name.is_empty() && sink.borrow().len() < 128 {
                sink.borrow_mut().push(GroupRuntimeEffect::ScenePlaySound {
                    sound_name,
                    pos,
                    play_type,
                });
            }
            Ok(0)
        })?,
    )?;
    let sink = effects.clone();
    api.set(
        "SetWorktopOptions",
        lua.create_function(move |_, (_, opts): (Table, Table)| {
            let options = opts.sequence_values::<u32>().filter_map(Result::ok).collect();
            if sink.borrow().len() < 128 {
                sink.borrow_mut()
                    .push(GroupRuntimeEffect::SetWorktopOptions { config: 0, options });
            }
            Ok(0)
        })?,
    )?;
    let fallback_noop = lua.create_function(|_, _: mlua::MultiValue| Ok(0))?;
    let meta = lua.create_table()?;
    meta.set(
        "__index",
        lua.create_function(move |_, (_, _key): (Table, mlua::Value)| Ok(fallback_noop.clone()))?,
    )?;
    let _ = api.set_metatable(Some(meta));
    api.set_readonly(true);
    globals.set("ScriptLib", api)?;

    let group_context = lua.create_table()?;
    let lua_event = lua.create_table()?;
    match event {
        GroupEvent::GroupLoad => {
            lua_event.set("param1", expected_group)?;
        }
        GroupEvent::GadgetCreate { config_id }
        | GroupEvent::AnyMonsterDie { config_id }
        | GroupEvent::AnyGadgetDie { config_id }
        | GroupEvent::EnterRegion { config_id } => {
            lua_event.set("param1", *config_id)?;
            lua_event.set("source_eid", *config_id)?;
        }
        GroupEvent::GadgetStateChange { config_id, state: st } => {
            lua_event.set("param1", *st)?;
            lua_event.set("param2", *config_id)?;
        }
        GroupEvent::SelectOption { config_id, option_id } => {
            lua_event.set("param1", *config_id)?;
            lua_event.set("param2", *option_id)?;
        }
        GroupEvent::VariableChange { name, value } => {
            lua_event.set("source_name", name.as_str())?;
            lua_event.set("param1", *value)?;
        }
        GroupEvent::PlatformReachPoint {
            config_id,
            route_id,
            point_id,
        } => {
            lua_event.set("param1", *config_id)?;
            lua_event.set("param2", *route_id)?;
            lua_event.set("param3", *point_id)?;
        }
        GroupEvent::TimerEvent { source } => {
            lua_event.set("source_name", source.as_str())?;
        }
        GroupEvent::ChallengeSuccess { challenge_index } | GroupEvent::ChallengeFail { challenge_index } => {
            lua_event.set("param1", *challenge_index)?;
        }
    }

    let wanted_event = event.event_name();
    for definition in definitions.sequence_values::<Table>() {
        let definition = definition?;
        if !trigger_names.contains(&definition.get::<String>("name")?)
            || definition.get::<String>("event")? != wanted_event
        {
            continue;
        }
        let condition = definition.get::<Option<String>>("condition")?.unwrap_or_default();
        if !condition.is_empty() {
            let callback: Function = globals.get(condition)?;
            if !callback.call::<bool>((group_context.clone(), lua_event.clone()))? {
                continue;
            }
        }
        let action_name = definition.get::<Option<String>>("action")?.unwrap_or_default();
        if !action_name.is_empty() {
            let callback: Function = globals.get(action_name)?;
            if callback.call::<i32>((group_context.clone(), lua_event.clone()))? != 0 {
                return Err(ScriptError::InvalidEffect);
            }
        }
    }
    state.variables = std::mem::take(&mut *vars.borrow_mut());
    state.gadget_states = std::mem::take(&mut *gadget_states.borrow_mut());
    Ok(std::mem::take(&mut *effects.borrow_mut()))
}

pub fn group_suite_monsters(source: &str, expected_group: u32) -> Result<Vec<GroupMonster>, ScriptError> {
    Ok(group_initial_suite(source, expected_group)?.monsters)
}

pub fn group_initial_suite(source: &str, expected_group: u32) -> Result<GroupSuite, ScriptError> {
    let context = load_group(source, expected_group)?;
    let globals = context.lua.globals();
    let init: Table = globals.get("init_config")?;
    let suites: Table = globals.get("suites")?;
    let index = select_initial_suite_index(&init, &suites)?;
    read_suite(&globals, &suites, index)
}

fn select_initial_suite_index(init: &Table, suites: &Table) -> Result<usize, ScriptError> {
    let count = suites.raw_len();
    if count == 0 {
        return Err(ScriptError::InvalidEffect);
    }
    let configured = init.get::<Option<usize>>("suite")?.unwrap_or(1);
    if (1..=count).contains(&configured) {
        return Ok(configured);
    }
    Ok(1)
}

fn read_suite(globals: &Table, suites: &Table, index: usize) -> Result<GroupSuite, ScriptError> {
    let suite: Table = suites.raw_get(index)?;
    let monsters = suite_rows(globals, &suite, "monsters")?
        .into_iter()
        .map(|(config, row)| group_monster(config, &row))
        .collect::<Result<_, _>>()?;
    let gadgets = suite_rows(globals, &suite, "gadgets")?
        .into_iter()
        .map(|(config, row)| group_object(config, &row, "gadget_id"))
        .collect::<Result<_, _>>()?;
    let npcs = suite_rows(globals, &suite, "npcs")?
        .into_iter()
        .map(|(config, row)| group_object(config, &row, "npc_id"))
        .collect::<Result<_, _>>()?;
    let regions = suite_rows(globals, &suite, "regions")?
        .into_iter()
        .filter_map(|(config, row)| {
            let pos = group_vector(&row, "pos").ok()?;
            let shape = row.get::<Option<String>>("shape").ok().flatten().unwrap_or_default();
            let radius = row.get::<Option<f32>>("radius").ok().flatten().unwrap_or_default();
            let size = group_vector(&row, "size").unwrap_or(Vec3 { x: 0.0, y: 0.0, z: 0.0 });
            Some(GroupRegion {
                config,
                shape,
                radius,
                size,
                position: pos,
            })
        })
        .collect();
    Ok(GroupSuite {
        suite_index: index as u32,
        monsters,
        gadgets,
        npcs,
        regions,
    })
}

fn group_object(config: u32, row: &Table, id_field: &str) -> Result<GroupObject, ScriptError> {
    let id = row.get(id_field)?;
    if id == 0 {
        return Err(ScriptError::InvalidEffect);
    }
    Ok(GroupObject {
        config,
        id,
        state: row.get::<Option<u32>>("state")?.unwrap_or_default(),
        position: group_vector(row, "pos")?,
        rotation: group_vector(row, "rot")?,
        route_id: row.get::<Option<u32>>("route_id")?.unwrap_or_default(),
        start_route: row.get::<Option<bool>>("start_route")?.unwrap_or_default(),
    })
}

fn group_monster(config: u32, row: &Table) -> Result<GroupMonster, ScriptError> {
    let monster = row.get("monster_id")?;
    let level = row.get("level")?;
    if monster == 0 || level == 0 {
        return Err(ScriptError::InvalidEffect);
    }
    Ok(GroupMonster {
        config,
        monster,
        level,
        position: group_vector(row, "pos")?,
        rotation: group_vector(row, "rot")?,
    })
}

fn load_group(source: &str, expected_group: u32) -> Result<Context, ScriptError> {
    let mut context = Context::sandboxed(source)?;
    let lua = &context.lua;
    let proxy_metatable = "return setmetatable({}, {__index = function(_, key) return key end})";
    for enum_name in [
        "EventType",
        "RegionShape",
        "EntityType",
        "VisionLevelType",
        "FatherChallengeProperty",
    ] {
        let tbl: Table = lua.load(proxy_metatable).eval()?;
        lua.globals().set(enum_name, tbl)?;
    }
    let gadget_state: Table = lua.load(
        "return setmetatable({ \
            Default = 0, GatherDrop = 1, \
            ChestLocked = 101, ChestOpened = 102, ChestTrap = 103, ChestBramble = 104, ChestFrozen = 105, ChestRock = 106, \
            GearStart = 201, GearStop = 202, GearAction1 = 203, GearAction2 = 204, \
            Action01 = 201, Action02 = 202, Action03 = 203, \
            CrystalShellClosed = 301, CrystalShellOpened = 302, StatueActive = 401 \
        }, { __index = function() return 0 end })"
    ).eval()?;
    lua.globals().set("GadgetState", gadget_state)?;
    let source = format!("{source}\n__astralia_group_info = base_info\n");
    context.load(&source, "scene-group")?;
    let group: Table = context.lua.globals().get("__astralia_group_info")?;
    if group.get::<u32>("group_id")? != expected_group {
        return Err(ScriptError::InvalidEffect);
    }
    Ok(context)
}

fn suite_rows(globals: &Table, suite: &Table, name: &str) -> Result<Vec<(u32, Table)>, ScriptError> {
    let Some(ids) = suite.get::<Option<Table>>(name)? else {
        return Ok(Vec::new());
    };
    let mut selected = ids
        .sequence_values::<u32>()
        .collect::<Result<std::collections::BTreeSet<_>, _>>()?;
    if selected.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Table = globals.get(name)?;
    let mut members = Vec::new();
    for row in rows.sequence_values::<Table>() {
        let row = row?;
        let config = row.get::<u32>("config_id")?;
        if !selected.remove(&config) {
            continue;
        }
        if config == 0 {
            return Err(ScriptError::InvalidEffect);
        }
        members.push((config, row));
    }
    if !selected.is_empty() {
        return Err(ScriptError::InvalidEffect);
    }
    Ok(members)
}

fn group_vector(row: &Table, field: &str) -> Result<Vec3, ScriptError> {
    let value: Table = row.get(field)?;
    let vector = Vec3 {
        x: value.get("x")?,
        y: value.get("y")?,
        z: value.get("z")?,
    };
    if !vector.within_bounds(MAX_TRANSFORM_COMPONENT) {
        return Err(ScriptError::InvalidEffect);
    }
    Ok(vector)
}
impl Context {
    fn sandboxed(source: &str) -> Result<Self, ScriptError> {
        if source.len() > MAX_SOURCE {
            return Err(ScriptError::SourceBudget);
        }
        let lua = Lua::new();
        lua.set_memory_limit(VM_MEMORY)?;
        for name in [
            "os",
            "io",
            "debug",
            "package",
            "require",
            "loadstring",
            "getfenv",
            "setfenv",
            "collectgarbage",
        ] {
            lua.globals().set(name, mlua::Value::Nil)?;
        }
        lua.sandbox(true)?;
        Ok(Self { lua })
    }
    fn load(&mut self, source: &str, name: &str) -> Result<(), ScriptError> {
        let policy = self.lua.load(source).set_name(name).into_function()?;
        let deadline = Instant::now() + CALLBACK_BUDGET;
        self.lua.set_interrupt(move |_| {
            if Instant::now() > deadline {
                Err(mlua::Error::RuntimeError("".into()))
            } else {
                Ok(VmState::Continue)
            }
        });
        policy.call::<()>(())?;
        Ok(())
    }
}
