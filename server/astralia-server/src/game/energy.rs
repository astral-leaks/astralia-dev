use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    sync::OnceLock,
};

use astralia_combat::{
    core::{CombatFloat, Element},
    damage::crit::CombatRng,
    elemental::energy::{EnergyField, EnergyMatch, particle_gain, scale_particle_gain},
    time::CombatTime,
    weapon::favonius_sword::{self, FavoniusState, ProcOutcome},
};
use astralia_protocol::canonical as cn;

mod health_effects {
    use super::*;
    use astralia_core::domain::{AvatarHealthEffect, Command};
    use astralia_protocol::{
        resource::{ability_hash as hash, catalogs::read_profile_resource_file, legend_actions::LegendActions},
        values as v,
    };
    use serde_json::Value;

    #[derive(serde::Deserialize)]
    struct Row {
        ability: String,
        cast_skill: Option<u32>,
        hit_link: Option<HitLink>,
        world_trigger: Option<String>,
        local: u32,
        source_local: Option<u32>,
        avatar: Option<u32>,
        #[serde(default)]
        forms: Vec<u32>,
        action: Value,
        #[serde(default)]
        shield_configs: Vec<u32>,
        #[serde(default)]
        specials: Value,
        #[serde(default)]
        talent_specials: Value,
        #[serde(default)]
        skill_specials: Value,
        #[serde(default)]
        skill_groups: Value,
        #[serde(default)]
        gates: Vec<Value>,
        #[serde(default, rename = "thinkInterval")]
        interval: Value,
        #[serde(default)]
        duration: Value,
        stacking: Option<String>,
        #[serde(default)]
        fight_props: Value,
        #[serde(default)]
        global_keys: Value,
        #[serde(default)]
        increments: Value,
        #[serde(default)]
        party_attach: Value,
        #[serde(default)]
        allow_self_heal: bool,
    }

    #[derive(serde::Deserialize)]
    struct HitLink {
        skill: u32,
        limit: u32,
        predicates: Vec<Value>,
        #[serde(default)]
        values: HashMap<String, Value>,
    }

    struct LinkedCast {
        at: u64,
        values: HashMap<String, f32>,
        route: Option<Route>,
        count: u32,
    }

    fn equipped_set(
        m: &cn::SceneTeamAvatarProbe,
        name: &str,
    ) -> Option<&'static astralia_protocol::resource::catalogs::artifact_sets::NativeSetAbility> {
        let items: Vec<_> = m.scene_avatar.as_ref()?.reliquaries.iter().map(|r| r.item_id).collect();
        astralia_protocol::resource::catalogs::artifact_sets::set_native_abilities()
            .iter()
            .find(|s| s.name == name && crate::game::conditional_effects::set_count(&items, s.set) >= s.pieces)
    }

    impl Row {
        fn wire_local(&self) -> u32 {
            self.source_local.unwrap_or(self.local)
        }

        fn wire_config(&self) -> u32 {
            (self.wire_local() >> 3) & 63
        }

        fn belongs_to(&self, avatar: u32) -> bool {
            self.avatar == Some(avatar) || self.forms.contains(&avatar)
        }

        fn callback(&self) -> Option<u32> {
            (self.local & 7 == 3).then_some((self.local >> 9) & 63)
        }

        fn individually_handled(&self, bursts: &[Value]) -> bool {
            if self.world_trigger.is_some() || super::world_managed_melody(&self.ability) {
                return true;
            }
            matches!(
                self.ability.as_str(),
                "Avatar_Wriothesley_ElementalArt_Buff"
                    | "Avatar_Barbara_IdolHeal"
                    | "Avatar_Alyosha_PermanentSkill_1_HealHP"
                    | "Avatar_Alyosha_Talent_HealHP"
                    | "Avatar_Furina_PermanentSkill_1"
                    | "Avatar_Liuyun_ElementBurst_HealHandler"
                    | "Weapon_Catalyst_TeamHealAfterElementalBurst"
                    | "Weapon_Sword_Bloodstained"
                    | "Relic_UltHealSelf"
            ) || matches!(self.action["amountByCasterAttackRatio"].as_str(),
                Some("Escoffier_HealHP_Hot_Ratio") if self.ability=="Avatar_Escoffier_ElementalBurst")
                || (self.ability == "Avatar_Qin_DandelionWind_Heal" && self.callback() == Some(5))
                || bursts.iter().any(|b| {
                    b["ability"] == self.ability
                        && b["flat"] == self.action["amount"]
                        && b["ratio"]
                            == self.action[if b["attack"] == true {
                                "amountByCasterAttackRatio"
                            } else {
                                "amountByCasterMaxHPRatio"
                            }]
                })
        }

        fn skill_parameter(&self, info: &cn::AvatarProbe, key: &str) -> Option<f32> {
            self.skill_specials.as_object()?.iter().find_map(|(id, table)| {
                let skill = id.parse().ok()?;
                let group = self.skill_groups[id].as_u64().unwrap_or_default() as u32;
                let level = info
                    .skill_levels
                    .get(&skill)?
                    .saturating_add(info.extra_levels.get(&group).copied().unwrap_or(0));
                table
                    .as_object()?
                    .iter()
                    .filter_map(|(n, params)| {
                        let rank = n.parse::<u32>().ok()?;
                        (rank <= level).then_some((rank, params[key].as_f64()? as f32))
                    })
                    .max_by_key(|(rank, _)| *rank)
                    .map(|(_, v)| v)
            })
        }
    }

    type Catalog = HashMap<u32, Vec<Row>>;
    fn catalog() -> &'static Catalog {
        static TABLE: OnceLock<Catalog> = OnceLock::new();
        TABLE.get_or_init(|| {
            let mut table = Catalog::new();
            let Some(bytes) = read_profile_resource_file("health-effects.json") else {
                return table;
            };
            let rows = match serde_json::from_slice::<Vec<Row>>(&bytes) {
                Ok(rows) => rows,
                Err(_) => {
                    return table;
                }
            };
            let bursts = read_profile_resource_file("combat/healing-bursts.json")
                .and_then(|b| serde_json::from_slice::<Vec<Value>>(&b).ok())
                .unwrap_or_default();
            for row in rows {
                if !row.individually_handled(&bursts) {
                    table.entry(hash(&row.ability)).or_default().push(row);
                }
            }
            table
        })
    }

    #[derive(Clone, Copy)]
    struct Origin {
        entity: u32,
        source: u32,
        ability: u32,
        parent: u32,
        instance: u32,
    }

    impl Origin {
        fn owner<'a>(
            self,
            state: &Energy,
            team: &'a cn::SceneTeamBootstrap,
            row: &Row,
        ) -> Option<&'a cn::SceneTeamAvatarProbe> {
            let wire = |mut e| {
                for _ in 0..4 {
                    let Some(&owner) = state.gadget_owners.get(&e) else {
                        break;
                    };
                    e = owner;
                }
                e
            };
            let by_entity = |e| {
                team.avatars
                    .iter()
                    .find(|m| e != 0 && (m.avatar_entity == e || m.weapon_entity == e))
            };
            let bound = |m: &cn::SceneTeamAvatarProbe| {
                m.control
                    .as_ref()
                    .is_some_and(|c| c.embryos.iter().any(|a| a.name_hash == self.parent))
            };
            let matches = |m: &cn::SceneTeamAvatarProbe| {
                if row.ability.starts_with("Weapon_") {
                    return m
                        .scene_avatar
                        .as_ref()
                        .and_then(|a| a.weapon.as_ref())
                        .is_some_and(|w| {
                            astralia_protocol::resource::catalogs::weapon_growth::native_weapon_passives()
                                .iter()
                                .any(|p| p.weapon == w.item_id && p.name == row.ability)
                        });
                }
                if row.ability.starts_with("Relic_") {
                    return equipped_set(m, &row.ability).is_some();
                }
                m.avatar_info.as_ref().is_some_and(|a| row.belongs_to(a.avatar_id)) || bound(m)
            };
            if self.source != 0 && self.source != self.entity {
                return by_entity(wire(self.source)).filter(|m| matches(m));
            }
            if let Some(m) = by_entity(wire(self.entity)).filter(|m| matches(m)) {
                return Some(m);
            }
            let mut candidates = team.avatars.iter().filter(|m| matches(m));
            let first = candidates.next()?;
            candidates.next().is_none().then_some(first)
        }
    }

    struct Context<'a> {
        state: &'a Energy,
        row: &'a Row,
        origin: Origin,
        owner: &'a cn::SceneTeamAvatarProbe,
        tick: Option<u64>,
    }

    impl Context<'_> {
        fn parameter(&self, key: &str) -> Option<f32> {
            let m = self.owner;
            let info = m.avatar_info.as_ref()?;
            let o = self.origin;
            let prop = match self.row.fight_props[key].as_str().unwrap_or(key) {
                "FIGHT_PROP_CUR_ATTACK" => Some(v::FIGHT_ATTACK),
                "FIGHT_PROP_CUR_DEFENSE" => Some(v::FIGHT_DEFENSE),
                "FIGHT_PROP_ELEMENT_MASTERY" => Some(v::FIGHT_ELEMENT_MASTERY),
                "FIGHT_PROP_CUR_HP_DEBTS" => Some(cn::FIGHT_CURRENT_HP_DEBTS),
                _ => None,
            };
            if key.starts_with("FIGHT_PROP_")
                && let Some(prop) = prop
            {
                return Some(info.fight_properties.get(&prop).copied().unwrap_or(0.));
            }
            let id = m
                .control
                .as_ref()
                .and_then(|c| c.embryos.iter().find(|a| a.name_hash == o.parent))
                .map_or(o.ability, |a| a.id);
            let k = hash(key);
            let entities = [o.source, o.entity, m.avatar_entity];
            (self.row.ability.starts_with("Weapon_"))
                .then(|| weapon_parameter(m, o.parent, key))
                .flatten()
                .or_else(|| {
                    if !self.row.ability.starts_with("Relic_") {
                        return None;
                    }
                    equipped_set(m, &self.row.ability)?
                        .parameters
                        .iter()
                        .find_map(|&(name, value)| (name == key).then_some(value))
                })
                .or_else(|| {
                    entities
                        .iter()
                        .find_map(|e| self.state.parameters.get(&(*e, o.ability, k)).copied())
                })
                .or_else(|| talent_parameter(m, &self.row.talent_specials, key))
                .or_else(|| self.row.skill_parameter(info, key))
                .or_else(|| {
                    let global = hash(self.row.global_keys[key].as_str().unwrap_or(key));
                    entities
                        .iter()
                        .chain([&cn::LOCAL_TEAM_ENTITY])
                        .find_map(|e| self.state.entity_globals.get(&(*e, global)).copied())
                })
                .or_else(|| info.fight_properties.get(&prop?).copied())
                .or_else(|| m.avatar_abilities.as_ref()?.configured_parameter(id, key))
                .or_else(|| self.row.specials[key].as_f64().map(|v| v as f32))
        }

        fn value(&self, node: &Value) -> Option<f32> {
            LegendActions::property_value(node, &|key| self.parameter(key))
        }

        fn predicate(&self, p: &Value, target: &cn::SceneTeamAvatarProbe) -> Option<bool> {
            let member = match p["target"].as_str() {
                Some("Caster" | "OriginOwner" | "CasterOriginOwner") => self.owner,
                _ => target,
            };
            let compare = |a: f32, b: f32, default: &str| {
                Some(
                    match p["logic"].as_str().or(p["compareType"].as_str()).unwrap_or(default) {
                        "LesserOrEqual" | "LessAndEqual" => a <= b,
                        "Lesser" | "LessThan" => a < b,
                        "Greater" | "MoreThan" => a > b,
                        "GreaterOrEqual" | "MoreAndEqual" => a >= b,
                        "Equal" | "NoneOrEqual" => (a - b).abs() < 1e-5,
                        "NotEqual" => (a - b).abs() >= 1e-5,
                        _ => return None,
                    },
                )
            };
            match p["$type"].as_str()? {
                "ByUnlockTalentParam" => p["unlock_ids"]
                    .as_array()
                    .map(|_| evaluate_energy_predicate(p, Some(self.owner), &self.state.current)),
                "ByTargetHPRatio" => {
                    let props = &member.avatar_info.as_ref()?.fight_properties;
                    let max = *props.get(&v::FIGHT_MAX_HP)?;
                    if max <= 0. {
                        return None;
                    }
                    compare(
                        *props.get(&v::FIGHT_CURRENT_HP)? / max,
                        self.value(&p["HPRatio"])?,
                        "Greater",
                    )
                }
                "ByTargetGlobalValue" => {
                    let name = p["key"].as_str()?;
                    if self
                        .row
                        .hit_link
                        .as_ref()
                        .is_some_and(|link| link.values.contains_key(name))
                        && let Some(cast) = self
                            .state
                            .health
                            .linked
                            .get(&(self.owner.avatar_entity, self.origin.parent))
                    {
                        return compare(
                            *cast.values.get(name)?,
                            p.get("value").map_or(Some(0.), |v| self.value(v))?,
                            "Equal",
                        );
                    }
                    let key = hash(name);
                    let val = self
                        .tick
                        .and_then(|n| self.value(&self.row.increments[name]).map(|inc| inc * n as f32))
                        .or_else(|| {
                            [
                                member.avatar_entity,
                                self.origin.entity,
                                self.origin.source,
                                self.owner.avatar_entity,
                                cn::LOCAL_TEAM_ENTITY,
                            ]
                            .iter()
                            .find_map(|e| self.state.entity_globals.get(&(*e, key)).copied())
                        })
                        .or_else(|| (p["compareType"] == "NoneOrEqual").then_some(0.))?;
                    compare(val, p.get("value").map_or(Some(0.), |n| self.value(n))?, "Equal")
                }
                "ByTargetOverrideMapValue" => compare(
                    self.parameter(p["targetKey"].as_str()?)?,
                    self.value(&p["targetValue"])?,
                    "Equal",
                ),
                "ByTargetIsSelf" => Some(member.avatar_entity == self.owner.avatar_entity),
                "ByTargetType" => Some(
                    match p["targetType"].as_str()? {
                        "CasterOriginOwner" => member.avatar_entity == self.owner.avatar_entity,
                        "TargetCurLocalAvatar" => member.current,
                        _ => return None,
                    } == p["isTarget"].as_bool().unwrap_or(true),
                ),
                "ByEntityTypes" => Some(p["entityTypes"].as_array()?.iter().any(|t| t == "Avatar")),
                "ByTargetPositionToSelfPosition" => {
                    let fields = &self.state.health.fields;
                    let center = fields
                        .get(&self.origin.entity)
                        .or_else(|| fields.get(&self.origin.source));
                    if let (Some(a), Some(b)) = (center, self.state.health.position.as_ref()) {
                        compare(
                            (a.axis_a - b.axis_a)
                                .hypot(a.axis_c - b.axis_c)
                                .hypot(a.axis_b - b.axis_b),
                            self.value(&p["value"])?,
                            "LesserOrEqual",
                        )
                    } else {
                        Some(
                            self.row.action["target"] == "AllPlayerAvatars"
                                || !self.row.party_attach.is_null()
                                || member.current,
                        )
                    }
                }
                "ByNot" | "ByAny" => {
                    let any = p["$type"] == "ByAny";
                    let mut result = Some(!any);
                    for pred in p["predicates"].as_array()? {
                        match self.predicate(pred, target) {
                            Some(v) if v == any => return Some(true),
                            None => result = None,
                            _ => {}
                        }
                    }
                    result.map(|v| if any { v } else { !v })
                }
                _ => None,
            }
        }

        fn allowed(&self, t: &cn::SceneTeamAvatarProbe, direct: bool) -> bool {
            let check = |node: &Value| {
                let mut result = Some(true);
                for p in ["predicates", "targetPredicates"]
                    .into_iter()
                    .filter_map(|k| node[k].as_array())
                    .flatten()
                {
                    match self.predicate(p, t) {
                        Some(false) => return Some(false),
                        None => result = None,
                        _ => {}
                    }
                }
                result
            };
            if !direct {
                for gate in &self.row.gates {
                    if gate["type"] != "Predicated" || check(gate) != Some(gate["branch"] == "successActions") {
                        return false;
                    }
                }
            }
            (self.row.party_attach.is_null() || check(&self.row.party_attach).unwrap_or(direct))
                && check(&self.row.action).unwrap_or(direct)
        }

        fn commands(&self, team: &cn::SceneTeamBootstrap, direct: bool) -> Option<Vec<Command>> {
            let a = &self.row.action;
            if !direct && a["otherTargets"]["$type"] == "SelectTargetsByShape" {
                let fields = &self.state.health.fields;
                if let Some(center) = fields
                    .get(&self.origin.entity)
                    .or_else(|| fields.get(&self.origin.source))
                {
                    let pos = self.state.health.position.as_ref()?;
                    let shape = a["otherTargets"]["shapeName"].as_str()?.strip_prefix("CircleR")?;
                    let (radius, height) = shape.split_once('H').unwrap_or((shape, ""));
                    let scale = a["otherTargets"].get("sizeRatio").map_or(Some(1.), |s| self.value(s))?;
                    if (pos.axis_a - center.axis_a).hypot(pos.axis_c - center.axis_c)
                        > radius.parse::<f32>().ok()? * scale
                        || (!height.is_empty()
                            && (pos.axis_b - center.axis_b).abs() > height.parse::<f32>().ok()? * scale)
                    {
                        return None;
                    }
                }
            }
            let multiplier = a.get("healRatio").map_or(Some(1.), |n| self.value(n))?;
            let term = |key: &str| a.get(key).map_or(Some(0.), |n| self.value(n).map(|x| x * multiplier));
            let mut effect = AvatarHealthEffect {
                caster: self.owner.avatar_info.as_ref()?.avatar_id,
                recipient: 0,
                ability: self.origin.parent,
                heal: a["$type"] == "HealHP",
                allow_self_heal: self.row.allow_self_heal,
                flat: term("amount")?,
                attack: term("amountByCasterAttackRatio")?,
                caster_max: term("amountByCasterMaxHPRatio")?,
                target_max: term("amountByTargetMaxHPRatio")?,
                target_current: term("amountByTargetCurrentHPRatio")?,
                floor: a.get("limboByTargetMaxHPRatio").map_or(Some(0.), |n| self.value(n))?,
                lethal: a["lethal"] == true,
            };
            if ![
                effect.flat,
                effect.attack,
                effect.caster_max,
                effect.target_max,
                effect.target_current,
            ]
            .iter()
            .any(|v| *v > 0.)
            {
                return None;
            }
            let host = team
                .avatars
                .iter()
                .find(|t| t.avatar_entity == self.origin.entity)
                .unwrap_or(self.owner);
            let mut commands = vec![];
            for t in &team.avatars {
                let Some(info) = &t.avatar_info else { continue };
                let matches = match a["target"].as_str() {
                    Some("AllPlayerAvatars" | "CurTeamAvatars") => true,
                    None if !self.row.party_attach.is_null()
                        && self.state.gadget_owners.contains_key(&self.origin.entity) =>
                    {
                        true
                    }
                    Some("CurLocalAvatar") => t.current,
                    Some("OriginOwner" | "Applier" | "Caster") => t.avatar_entity == self.owner.avatar_entity,
                    None if !a["otherTargets"].is_null() => t.current,
                    Some("Self") | None => t.avatar_entity == host.avatar_entity,
                    _ => false,
                };
                if matches && (t.current || a["doOffStage"] != false) && self.allowed(t, direct) {
                    effect.recipient = info.avatar_id;
                    commands.push(Command::AvatarHealth(effect));
                }
            }
            Some(commands)
        }
    }

    #[derive(Clone, Copy)]
    struct Tick {
        origin: Origin,
        caster_guid: u64,
        row: &'static Row,
        period: u64,
        next: u64,
        end: u64,
        start: u64,
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Route {
        Action,
        LossReport,
        Modifier,
        Cast,
        Tick,
        Hit,
    }

    #[derive(Clone, Copy)]
    struct Applied {
        entity: u32,
        route: Route,
        parent: u32,
        local: u32,
        instance: u32,
        caster: u32,
        target: u32,
        token: u64,
        at: u64,
    }

    #[derive(Default)]
    pub(super) struct Health {
        linked: HashMap<(u32, u32), LinkedCast>,
        active: Vec<Tick>,
        recent: VecDeque<Applied>,
        fields: HashMap<u32, cn::SceneVector>,
        position: Option<cn::SceneVector>,
        cooldowns: HashMap<(u64, u32), u64>,
    }

    impl Health {
        fn claim(&mut self, event: Applied, row: &Row, period: u64) -> bool {
            let one_shot = matches!(row.callback(), Some(0 | 1));
            if self.recent.iter().rev().any(|prev| {
                if (prev.parent, prev.local, prev.caster, prev.target)
                    != (event.parent, event.local, event.caster, event.target)
                {
                    return false;
                }
                let age = event.at.saturating_sub(prev.at);
                if !row.party_attach.is_null() && age < 250 {
                    return true;
                }
                let instance =
                    event.instance != 0 && prev.instance == event.instance && prev.entity == event.entity;
                if one_shot && instance && age < 60_000 {
                    return true;
                }
                if row.callback() == Some(5) && period > 0 {
                    return (instance || prev.instance == 0 || event.instance == 0) && age < period.div_ceil(2);
                }
                if prev.route == event.route {
                    if event.route == Route::Cast && age < super::CAST_SETTLE_MS {
                        return true;
                    }
                    return event.token != 0
                        && prev.token == event.token
                        && prev.instance == event.instance
                        && prev.entity == event.entity
                        && age < 5000;
                }
                if row.callback() == Some(5) {
                    return false;
                }
                if matches!(
                    (prev.route, event.route),
                    (Route::Action, Route::LossReport) | (Route::LossReport, Route::Action)
                ) {
                    return age < 300 && (instance || prev.instance == 0 || event.instance == 0);
                }
                if matches!(prev.route, Route::Hit) || matches!(event.route, Route::Hit) {
                    return age < 250;
                }
                if matches!(event.route, Route::Cast) || matches!(prev.route, Route::Cast) {
                    return age < 1000;
                }
                one_shot && (event.instance == 0 || prev.instance == 0) && age < 300
            }) {
                return false;
            }
            if self.recent.len() >= 1024 {
                self.recent.pop_front();
            }
            self.recent.push_back(event);
            true
        }
    }

    impl Energy {
        pub(in crate::game) fn health_field(&mut self, entity: u32, pos: Option<&cn::SceneVector>) {
            if let Some(pos) = pos.filter(|p| p.is_valid_position())
                && self.health.fields.len() < 4096
            {
                self.health.fields.insert(entity, pos.clone());
            }
        }

        pub(in crate::game) fn health_position(&mut self, pos: Option<&cn::SceneVector>) {
            self.health.position = pos.cloned();
        }

        pub(in crate::game) fn end_health_entity(&mut self, entity: u32) {
            self.health.fields.remove(&entity);
            self.health.recent.retain(|event| event.entity != entity);
            self.health
                .active
                .retain(|t| t.origin.entity != entity && t.origin.source != entity);
        }

        fn apply_health(
            &mut self,
            team: &cn::SceneTeamBootstrap,
            o: Origin,
            row: &'static Row,
            route: Route,
            token: u64,
            now: u64,
        ) -> Vec<Command> {
            if !row.shield_configs.is_empty() {
                return vec![];
            }
            let Some(owner) = o.owner(self, team, row) else {
                return vec![];
            };
            let key = (owner.avatar_entity, o.parent);
            if let Some(link) = &row.hit_link {
                if let Some(cast) = self.health.linked.get(&key) {
                    if cast.count >= link.limit || cast.route.is_some_and(|r| r != route) {
                        return vec![];
                    }
                } else if route == Route::Hit {
                    return vec![];
                }
            }
            let ctx = Context {
                state: self,
                row,
                origin: o,
                owner,
                tick: (route == Route::Tick).then_some(token),
            };
            let weapon = owner.scene_avatar.as_ref().and_then(|a| a.weapon.as_ref());
            let cooldown = if row.ability.starts_with("Weapon_") {
                ctx.parameter("CDTime")
                    .filter(|v| v.is_finite() && *v > 0.)
                    .zip(weapon)
                    .map(|(secs, w)| ((w.guid, o.parent), (secs * 1000.).round() as u64))
            } else {
                None
            };
            if cooldown.is_some_and(|(key, _)| self.health.cooldowns.get(&key).is_some_and(|at| now < *at)) {
                return vec![];
            }
            let period = ctx.value(&row.interval).map_or(0, |s| (s * 1000.).round() as u64);
            let Some(mut result) =
                ctx.commands(team, matches!(route, Route::Action | Route::LossReport | Route::Hit))
            else {
                return vec![];
            };
            result.retain(|cmd| {
                let Command::AvatarHealth(e) = cmd else {
                    return false;
                };
                self.health.claim(
                    Applied {
                        entity: o.entity,
                        route,
                        parent: o.parent,
                        local: row.local,
                        instance: o.instance,
                        caster: e.caster,
                        target: e.recipient,
                        token,
                        at: now,
                    },
                    row,
                    period,
                )
            });
            if !result.is_empty()
                && row.hit_link.is_some()
                && let Some(cast) = self.health.linked.get_mut(&key)
            {
                cast.route = Some(route);
                cast.count += 1;
            }
            if !result.is_empty()
                && let Some((key, delay)) = cooldown
            {
                self.health.cooldowns.retain(|_, at| *at > now);
                self.health.cooldowns.insert(key, now.saturating_add(delay));
            }
            result
        }

        fn arm_health(&mut self, team: &cn::SceneTeamBootstrap, o: Origin, row: &'static Row, now: u64) {
            let Some(owner) = o.owner(self, team, row) else {
                return;
            };
            let caster_guid = owner.avatar_guid;
            let ctx = Context {
                state: self,
                row,
                origin: o,
                owner,
                tick: None,
            };
            let Some(interval) = ctx.value(&row.interval).filter(|v| *v >= 0.05) else {
                return;
            };
            let period = (interval * 1000.).round() as u64;
            let end = if row.duration.is_null() {
                if o.instance == 0 {
                    return;
                }
                u64::MAX
            } else {
                let Some(duration) = ctx.value(&row.duration).filter(|s| *s > 0.) else {
                    return;
                };
                now.saturating_add((duration * 1000.).round() as u64)
            };
            let matches =
                |t: &Tick| t.origin.entity == o.entity && t.origin.parent == o.parent && t.row.local == row.local;
            if self
                .health
                .active
                .iter()
                .any(|t| matches(t) && t.origin.instance == o.instance)
            {
                return;
            }
            if row.stacking.as_deref().is_some_and(|s| s.contains("Unique")) {
                self.health.active.retain(|t| !matches(t));
            }
            if self.health.active.len() < 256 {
                self.health.active.push(Tick {
                    origin: o,
                    caster_guid,
                    row,
                    period,
                    next: now.saturating_add(period),
                    end,
                    start: now,
                });
            }
        }

        pub(in crate::game) fn tick_health(&mut self, team: &cn::SceneTeamBootstrap, now: u64) -> Vec<Command> {
            let mut due = vec![];
            self.health.active.retain_mut(|t| {
                if !team.avatars.iter().any(|m| m.avatar_guid == t.caster_guid) {
                    return false;
                }
                if now >= t.next && t.next <= t.end && now <= t.end.saturating_add(250) {
                    due.push(*t);
                    t.next = now.saturating_add(t.period - (now - t.next) % t.period);
                }
                now < t.end && t.next <= t.end
            });
            let mut out = vec![];
            for t in due {
                let count = (now.min(t.end) - t.start) / t.period;
                out.extend(self.apply_health(team, t.origin, t.row, Route::Tick, count, now));
            }
            out
        }

        pub(in crate::game) fn cast_health(
            &mut self,
            team: &cn::SceneTeamBootstrap,
            caster: u32,
            skill: u32,
            seq: u32,
            now: u64,
        ) -> Vec<Command> {
            let Some(owner) = team.avatars.iter().find(|m| m.current && m.avatar_entity == caster) else {
                return vec![];
            };
            let Some(info) = &owner.avatar_info else {
                return vec![];
            };
            let mut out = vec![];
            for (&parent, rows) in catalog() {
                if let Some((row, link)) = rows.iter().find_map(|r| {
                    r.hit_link
                        .as_ref()
                        .filter(|link| link.skill == skill && r.belongs_to(info.avatar_id))
                        .map(|link| (r, link))
                }) && !self
                    .health
                    .linked
                    .get(&(caster, parent))
                    .is_some_and(|c| now.saturating_sub(c.at) < super::CAST_SETTLE_MS)
                {
                    let origin = Origin {
                        entity: caster,
                        source: caster,
                        parent,
                        instance: 0,
                        ability: 0,
                    };
                    let ctx = Context {
                        state: self,
                        row,
                        origin,
                        owner,
                        tick: None,
                    };
                    let values = link
                        .values
                        .iter()
                        .filter_map(|(name, set)| {
                            let value = if ctx.predicate(&set["predicate"], owner)? {
                                ctx.value(&set["value"])?
                            } else {
                                0.
                            };
                            Some((name.clone(), value))
                        })
                        .collect();
                    self.health.linked.insert(
                        (caster, parent),
                        LinkedCast {
                            at: now,
                            values,
                            route: None,
                            count: 0,
                        },
                    );
                }
                for row in rows {
                    if row.local & 511 != 17 || !row.belongs_to(info.avatar_id) || row.cast_skill != Some(skill) {
                        continue;
                    }
                    let o = Origin {
                        entity: caster,
                        source: caster,
                        parent,
                        instance: 0,
                        ability: 0,
                    };
                    out.extend(self.apply_health(team, o, row, Route::Cast, seq.into(), now));
                }
            }
            out
        }

        pub(in crate::game) fn native_health(
            &mut self,
            entry: &cn::native_abilities::Entry,
            team: &cn::SceneTeamBootstrap,
            seq: u32,
            now: u64,
        ) -> Vec<Command> {
            let entity = entry.entity;
            if let Some(id) = entry.removed_ability() {
                self.health.active.retain(|t| {
                    t.origin.ability != id || (t.origin.entity != entity && t.origin.source != entity)
                });
                return vec![];
            }
            let token = entry
                .reported_time()
                .filter(|v| *v > 0.)
                .map_or(u64::from(seq), f64::to_bits);
            if let Some(change) = entry.energy_modifier() {
                let instance = change.instance;
                let previous = (!change.added && instance != 0)
                    .then(|| self.active_modifiers.get(&(entity, instance)))
                    .flatten();
                let source = if change.source == 0 {
                    previous.map_or(0, |p| p.1)
                } else {
                    change.source
                };
                let cfg = previous.map_or(change.config, |p| p.2);
                let on_gadget = self.gadget_owners.contains_key(&entity);
                let matches_config = |row: &Row| {
                    row.wire_config() == cfg
                        || (on_gadget
                            && !row.party_attach.is_null()
                            && row
                                .party_attach
                                .get("source_config")
                                .unwrap_or(&row.party_attach["config"])
                                == cfg)
                };
                let parent = change.parent.or_else(|| previous.map(|p| p.0)).or_else(|| {
                    let mut candidates = self
                        .ability_candidates_with_modifier(Some(team), entity, source, change.ability, 0)
                        .into_iter()
                        .filter(|&parent| {
                            let origin = Origin {
                                entity,
                                source,
                                parent,
                                instance,
                                ability: change.ability,
                            };
                            catalog().get(&parent).is_some_and(|rows| {
                                rows.iter()
                                    .any(|r| matches_config(r) && origin.owner(self, team, r).is_some())
                            })
                        });
                    let first = candidates.next()?;
                    if let Some(_other) = candidates.next() {
                        return None;
                    }
                    Some(first)
                });
                if instance != 0
                    && let Some(rows) = parent.and_then(|p| catalog().get(&p))
                {
                    self.health.recent.retain(|prev| {
                        if prev.entity != entity || prev.instance != instance || Some(prev.parent) != parent {
                            return true;
                        }
                        let on_remove = rows
                            .iter()
                            .any(|row| row.local == prev.local && row.callback() == Some(1));
                        on_remove != change.added
                    });
                }
                if !change.added {
                    self.health.active.retain(|t| {
                        t.origin.entity != entity
                            || parent.is_some_and(|h| h != t.origin.parent)
                            || if instance != 0 {
                                t.origin.instance != instance
                            } else {
                                parent.is_none() || t.row.wire_config() != cfg
                            }
                    });
                }
                let Some(parent) = parent else { return vec![] };
                let Some(rows) = catalog().get(&parent) else {
                    return vec![];
                };
                let o = Origin {
                    entity,
                    source,
                    parent,
                    instance,
                    ability: change.ability,
                };
                let mut out = vec![];
                for row in rows.iter().filter(|row| matches_config(row)) {
                    match (change.added, row.callback()) {
                        (true, Some(0)) | (false, Some(1)) => {
                            out.extend(self.apply_health(team, o, row, Route::Modifier, token, now))
                        }
                        (true, Some(5)) => self.arm_health(team, o, row, now),
                        _ => {}
                    }
                }
                return out;
            }
            if !matches!(entry.argument, 0 | 21 | 50 | 52) {
                return vec![];
            }
            let Some((ability, local, source, instance)) = entry.health_action() else {
                return vec![];
            };
            let entity = if entity == 0 { source } else { entity };
            let binding = self.active_modifiers.get(&(entity, instance)).copied();
            let source = if source == 0 {
                binding.map_or(0, |p| p.1)
            } else {
                source
            };
            let parents = if ability == 0 || binding.is_some() {
                let Some((parent, _, _)) = binding else {
                    return vec![];
                };
                vec![parent]
            } else {
                self.ability_candidates_with_modifier(Some(team), entity, source, ability, instance)
            };
            let mut resolved = None;
            for parent in parents {
                let Some(rows) = catalog().get(&parent) else {
                    continue;
                };
                let direct_parent = ability != 0
                    && binding.is_some()
                    && self
                        .ability_candidates_with_modifier(Some(team), entity, source, ability, 0)
                        .contains(&parent);
                let compatible = |r: &Row| {
                    binding.is_none()
                        || binding.is_some_and(|(hash, _, cfg)| {
                            hash == parent
                                && if r.callback().is_some() {
                                    cfg == r.wire_config()
                                } else {
                                    direct_parent && local != 0 && r.wire_local() == local
                                }
                        })
                };
                let Some(row) = rows
                    .iter()
                    .find(|r| compatible(r) && r.wire_local() == local)
                    .or_else(|| {
                        if let Some((hash, _, cfg)) = binding
                            && hash == parent
                            && local != 0
                        {
                            let mut matching = rows
                                .iter()
                                .filter(|r| r.callback().is_some() && r.wire_config() == cfg && r.local == local);
                            let first = matching.next()?;
                            return matching.next().is_none().then_some(first);
                        }
                        if entry.argument != 21 || local != 0 {
                            return None;
                        }
                        let mut costs = rows.iter().filter(|r| compatible(r) && r.action["$type"] == "LoseHP");
                        let first = costs.next()?;
                        costs.next().is_none().then_some(first)
                    })
                else {
                    continue;
                };
                if entry.argument == 21 && row.action["$type"] != "LoseHP" {
                    continue;
                }
                let o = Origin {
                    entity,
                    source,
                    parent,
                    instance,
                    ability,
                };
                if o.owner(self, team, row).is_none() {
                    continue;
                }
                if resolved.replace((o, row)).is_some() {
                    return vec![];
                }
            }
            let Some((o, row)) = resolved else {
                return vec![];
            };
            let route = if entry.argument == 21 {
                Route::LossReport
            } else {
                Route::Action
            };
            self.apply_health(team, o, row, route, token, now)
        }
    }

    impl Energy {
        pub(in crate::game) fn shield_health(
            &mut self,
            team: &cn::SceneTeamBootstrap,
            entity: u32,
            absorbed: f32,
            token: u64,
            now: u64,
        ) -> Vec<Command> {
            if !absorbed.is_finite() || absorbed <= 0. {
                return vec![];
            }
            let Some(target) = team
                .avatars
                .iter()
                .find(|m| m.avatar_entity == entity)
                .and_then(|m| m.avatar_info.as_ref())
            else {
                return vec![];
            };
            let Some(&maximum) = target
                .fight_properties
                .get(&v::FIGHT_MAX_HP)
                .filter(|hp| hp.is_finite() && **hp > 0.)
            else {
                return vec![];
            };
            let mut commands = vec![];
            let mut seen = std::collections::BTreeSet::new();
            for (&(_, instance), &(parent, source, config)) in
                self.active_modifiers.range((entity, 0)..=(entity, u32::MAX))
            {
                let Some(rows) = catalog().get(&parent) else {
                    continue;
                };
                let origin = Origin {
                    entity,
                    source,
                    parent,
                    instance,
                    ability: 0,
                };
                for row in rows.iter().filter(|r| r.shield_configs.contains(&config)) {
                    let Some(owner) = origin.owner(self, team, row) else {
                        continue;
                    };
                    let Some(caster) = owner.avatar_info.as_ref().map(|a| a.avatar_id) else {
                        continue;
                    };
                    let (Some(ratio), Some(cap)) = (
                        talent_parameter(owner, &row.talent_specials, "ratio"),
                        talent_parameter(owner, &row.talent_specials, "cap"),
                    ) else {
                        continue;
                    };
                    let flat = (absorbed * ratio).min(maximum * cap);
                    if !flat.is_finite() || flat <= 0. || !seen.insert((parent, row.local, caster)) {
                        continue;
                    }
                    let event = Applied {
                        entity: owner.avatar_entity,
                        route: Route::Hit,
                        parent,
                        local: row.local,
                        instance: 0,
                        caster,
                        target: target.avatar_id,
                        token,
                        at: now,
                    };
                    if self.health.claim(event, row, 0) {
                        commands.push(Command::AvatarHealth(AvatarHealthEffect {
                            caster,
                            recipient: target.avatar_id,
                            ability: parent,
                            flat,
                            heal: true,
                            allow_self_heal: row.allow_self_heal,
                            attack: 0.,
                            caster_max: 0.,
                            target_max: 0.,
                            target_current: 0.,
                            floor: 0.,
                            lethal: false,
                        }));
                    }
                }
            }
            commands
        }

        pub(in crate::game) fn hit_health(
            &mut self,
            team: &cn::SceneTeamBootstrap,
            entity: u32,
            incoming: bool,
            kind: Option<astralia_core::domain::CombatHitKind>,
            token: u64,
            now: u64,
        ) -> Vec<Command> {
            use astralia_core::domain::{CombatAttackClass as Class, CombatHitKind as Kind};
            let Some(m) = team.avatars.iter().find(|m| m.avatar_entity == entity) else {
                return vec![];
            };
            let Some(info) = &m.avatar_info else {
                return vec![];
            };
            let weapon = m.scene_avatar.as_ref().and_then(|a| a.weapon.as_ref());
            let action = match kind {
                Some(Kind::ConfiguredAttack {
                    avatar,
                    action,
                    normal_stage,
                    ..
                }) if avatar == info.avatar_id => Some((action, normal_stage)),
                Some(
                    Kind::ConfiguredGadgetAttack {
                        avatar,
                        action: Some(action),
                        ..
                    }
                    | Kind::DirectReaction {
                        avatar,
                        action: Some(action),
                        ..
                    }
                    | Kind::StellarSwirl {
                        avatar,
                        action: Some(action),
                        ..
                    },
                ) if avatar == info.avatar_id => Some((action, None)),
                Some(Kind::Skill { avatar }) if avatar == info.avatar_id => Some((Class::Skill, None)),
                Some(Kind::Burst { avatar }) if avatar == info.avatar_id => Some((Class::Burst, None)),
                _ => None,
            };
            let matches_tag = |tag: &str| {
                action.is_some_and(|(action, normal_stage)| match action {
                    Class::Normal => tag
                        .strip_prefix("NormalAttack_")
                        .is_some_and(|s| normal_stage.is_none_or(|n| s.parse::<u8>() == Ok(n))),
                    Class::Charged => tag == "ExtraAttack",
                    Class::Plunging => tag == "FallingAttack",
                    Class::Skill => tag == "Elemental_Art",
                    Class::Burst => tag == "Elemental_Burst",
                    _ => false,
                })
            };
            let mut out = vec![];
            for (&parent, rows) in catalog() {
                for row in rows {
                    let linked = !incoming && row.hit_link.is_some();
                    if !m.current && row.action["doOffStage"] != true {
                        continue;
                    }
                    if !linked && row.callback() != Some(if incoming { 2 } else { 3 }) {
                        continue;
                    }
                    if !row.belongs_to(info.avatar_id) && !(row.ability.starts_with("Weapon_") && weapon.is_some())
                    {
                        continue;
                    }
                    let matches_predicate = |p: &Value| match p["$type"].as_str() {
                        Some("ByEquipAffixReady") => weapon.is_some(),
                        Some("ByHitDamage") => incoming,
                        Some("ByEntityTypes") => {
                            !incoming
                                && p["entityTypes"]
                                    .as_array()
                                    .is_some_and(|a| a.iter().any(|t| t == "Monster"))
                        }
                        Some("ByAttackTags") => {
                            !incoming
                                && p["attackTags"]
                                    .as_array()
                                    .is_some_and(|a| a.iter().filter_map(Value::as_str).any(matches_tag))
                        }
                        Some("ByTargetGlobalValue") => {
                            !incoming && p["key"] == "_ANIMAL_ENTITY_TYPE" && p["compareType"] == "NoneOrEqual"
                        }
                        _ => false,
                    };
                    if row
                        .hit_link
                        .as_ref()
                        .is_some_and(|link| !link.predicates.iter().all(matches_predicate))
                        || !row.gates.iter().all(|gate| {
                            gate["type"] == "Predicated"
                                && gate["branch"] == "successActions"
                                && ["predicates", "targetPredicates"]
                                    .iter()
                                    .filter_map(|k| gate[*k].as_array())
                                    .flatten()
                                    .all(matches_predicate)
                        })
                    {
                        continue;
                    }
                    let o = Origin {
                        entity,
                        source: entity,
                        ability: 0,
                        parent,
                        instance: 0,
                    };
                    out.extend(self.apply_health(team, o, row, Route::Hit, token, now));
                }
            }
            out
        }
    }
}

fn world_managed_melody(ability: &str) -> bool {
    ability == "Avatar_Barbara_WetShiled_Heal"
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub(super) struct DropSpec {
    pub(super) item: u32,
    pub(super) gadget: u32,
    pub(super) count: u32,
}

#[derive(Clone, serde::Deserialize)]
struct EnergyModifier {
    ability: String,
    config: u32,
    #[serde(default)]
    source_config: Option<u32>,
    #[serde(default)]
    on_added_effects: Vec<serde_json::Value>,
    #[serde(default)]
    on_removed_effects: Vec<serde_json::Value>,
    #[serde(default)]
    periodic_effects: Vec<serde_json::Value>,
    #[serde(default)]
    recharge: Vec<serde_json::Value>,
    #[serde(default)]
    stamina: serde_json::Value,
    #[serde(default)]
    specials: serde_json::Value,
    #[serde(default)]
    talent_specials: serde_json::Value,
    #[serde(default)]
    skill_specials: serde_json::Value,
}

#[derive(Clone, Debug)]
struct PeriodicEnergyEntry {
    ability: String,
    hash: u32,
    owner: u32,
    entry_entity: u32,
    ability_id: u32,
    config: u32,
    period_ms: u64,
    next_tick_ms: u64,
    expires_ms: u64,
    action: serde_json::Value,
}

fn energy_modifiers() -> &'static BTreeMap<(u32, u32), EnergyModifier> {
    static DATA: OnceLock<BTreeMap<(u32, u32), EnergyModifier>> = OnceLock::new();
    DATA.get_or_init(|| {
        let rows: Vec<EnergyModifier> =
            astralia_protocol::resource::catalogs::read_profile_resource_file("energy-modifiers.json")
                .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                .unwrap_or_default();
        let mut map = BTreeMap::new();
        let mut source_fallbacks = Vec::new();
        for row in rows {
            let hash = astralia_protocol::resource::ability_hash(&row.ability);
            if let Some(sc) = row.source_config
                && sc != row.config
            {
                source_fallbacks.push(((hash, sc), row.clone()));
            }
            map.insert((hash, row.config), row);
        }
        for (key, row) in source_fallbacks {
            map.entry(key).or_insert(row);
        }
        map
    })
}

type ModifierKey = (u32, u32, u32, u32);
type ModifierEffectKey = (u32, u32, u32, bool, usize);

fn energy_callback(
    hash: u32,
    code: u32,
    action: &serde_json::Value,
) -> Option<(bool, usize, &'static serde_json::Value)> {
    if code & 7 != 3 || code >> 15 == 0 {
        return None;
    }
    let added = match (code >> 9) & 63 {
        0 => true,
        1 => false,
        _ => return None,
    };
    let def = energy_modifiers().get(&(hash, (code >> 3) & 63))?;
    let actions = if added {
        &def.on_added_effects
    } else {
        &def.on_removed_effects
    };
    let mut matches = actions.iter().enumerate().filter(|&(_, candidate)| {
        if candidate == action {
            return true;
        }
        if candidate.get("predicates").is_none() || action.get("predicates").is_some() {
            return false;
        }
        let mut bare = candidate.clone();
        if let Some(fields) = bare.as_object_mut() {
            fields.remove("predicates");
        }
        &bare == action
    });
    let (index, effect) = matches.next()?;
    matches.next().is_none().then_some((added, index, effect))
}

fn talent_parameter(member: &cn::SceneTeamAvatarProbe, specials: &serde_json::Value, name: &str) -> Option<f32> {
    let info = member.avatar_info.as_ref()?;
    specials
        .as_object()?
        .iter()
        .filter_map(|(id, values)| {
            let talent = id.parse::<u32>().ok()?;
            (info.talents.contains(&talent) || info.inherent.contains(&talent) || info.special.contains(&talent))
                .then(|| values[name].as_f64().map(|value| (talent, value as f32)))
                .flatten()
        })
        .max_by_key(|&(id, _)| id)
        .map(|(_, value)| value)
}

#[derive(serde::Deserialize)]
struct StaminaActions {
    #[serde(default)]
    initial_flags: BTreeMap<u32, BTreeMap<String, Option<f32>>>,
    casts: Vec<StaminaCast>,
    gather: Vec<GatherRecovery>,
    special_gathering: std::collections::BTreeSet<(u32, u32)>,
}

#[derive(serde::Deserialize)]
struct StaminaCast {
    avatars: Vec<u32>,
    skill: u32,
    ratio: serde_json::Value,
    #[serde(default)]
    specials: serde_json::Value,
    #[serde(default)]
    skill_specials: serde_json::Value,
    #[serde(default)]
    talent_specials: serde_json::Value,
}

#[derive(serde::Deserialize)]
struct GatherRecovery {
    avatars: Vec<u32>,
    talent: u32,
    points: f32,
    phlogiston: bool,
}

fn stamina_actions() -> Option<&'static StaminaActions> {
    static ACTIONS: OnceLock<Option<StaminaActions>> = OnceLock::new();
    ACTIONS
        .get_or_init(|| {
            let Some(bytes) =
                astralia_protocol::resource::catalogs::read_profile_resource_file("stamina-actions.json")
            else {
                return None;
            };
            serde_json::from_slice(&bytes).map_err(|_| ()).ok()
        })
        .as_ref()
}

fn stamina_cast(avatar: u32, skill: u32) -> Option<&'static StaminaCast> {
    stamina_actions()?
        .casts
        .iter()
        .find(|c| c.skill == skill && c.avatars.contains(&avatar))
}

type SkillStarts = BTreeMap<(u32, u32), Vec<&'static EnergyModifier>>;
fn stamina_skills() -> &'static SkillStarts {
    static INDEX: OnceLock<SkillStarts> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut by_skill = SkillStarts::new();
        let mut seen = std::collections::BTreeSet::new();
        for row in energy_modifiers().values() {
            let Some(starts) = row.stamina["starts"].as_array() else {
                continue;
            };
            for avatar in row.stamina["avatars"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|a| u32::try_from(a.as_u64()?).ok())
            {
                for skill in starts.iter().filter_map(|a| u32::try_from(a["skill"].as_u64()?).ok()) {
                    if seen.insert((avatar, skill, &row.ability, row.source_config.unwrap_or(row.config))) {
                        by_skill.entry((avatar, skill)).or_default().push(row);
                    }
                }
            }
        }
        by_skill
    })
}

pub(super) fn has_stamina_cast(avatar: u32, skill: u32) -> bool {
    stamina_cast(avatar, skill).is_some() || stamina_skills().contains_key(&(avatar, skill))
}

pub(super) fn gather_stamina(
    team: Option<&cn::SceneTeamBootstrap>,
    phlogiston: bool,
    gadget: u32,
    items: &[(u32, u32)],
) -> Option<astralia_core::domain::Command> {
    use astralia_core::domain::{Command, StaminaChange, StaminaFlow};
    let data = stamina_actions()?;
    if !items
        .iter()
        .any(|&(item, count)| count > 0 && data.special_gathering.contains(&(gadget, item)))
    {
        return None;
    }
    let team = team?;
    let avatar = team.avatars.iter().find(|m| m.current)?.avatar_info.as_ref()?.avatar_id;
    let mut flow = StaminaFlow::default();
    for rule in &data.gather {
        if rule.phlogiston && !phlogiston {
            continue;
        }
        if rule.points.is_finite()
            && rule.points > 0.
            && team.avatars.iter().any(|m| {
                m.avatar_info.as_ref().is_some_and(|a| {
                    rule.avatars.contains(&a.avatar_id)
                        && (a.inherent.contains(&rule.talent)
                            || a.talents.contains(&rule.talent)
                            || a.special.contains(&rule.talent))
                })
            })
        {
            flow.changes.push(StaminaChange {
                points: rule.points,
                period: None,
                below: None,
                excluded_states: vec![],
            });
        }
    }
    (!flow.changes.is_empty()).then(|| Command::StaminaEffect {
        avatar: Some(avatar),
        instance: 0,
        ratios: None,
        flow: Some(Box::new(flow)),
    })
}

fn skill_parameter(
    member: &cn::SceneTeamAvatarProbe,
    skill_specials: &serde_json::Value,
    name: &str,
) -> Option<f32> {
    let info = member.avatar_info.as_ref()?;
    skill_specials.as_object()?.iter().find_map(|(skill_id_str, levels)| {
        let skill_id = skill_id_str.parse::<u32>().ok()?;
        let level = info.skill_levels.get(&skill_id).copied()?;
        let levels_obj = levels.as_object()?;
        if let Some(val) = levels_obj.get(&level.to_string()).and_then(|v| v[name].as_f64()) {
            return Some(val as f32);
        }
        levels_obj
            .iter()
            .filter_map(|(lvl_str, values)| {
                let lvl = lvl_str.parse::<u32>().ok()?;
                (lvl <= level)
                    .then(|| values[name].as_f64().map(|v| (lvl, v as f32)))
                    .flatten()
            })
            .max_by_key(|&(lvl, _)| lvl)
            .map(|(_, v)| v)
    })
}

fn weapon_parameter(member: &cn::SceneTeamAvatarProbe, hash: u32, name: &str) -> Option<f32> {
    let weapon = member.scene_avatar.as_ref()?.weapon.as_ref()?;
    let passives = astralia_protocol::resource::catalogs::weapon_growth::native_weapon_passives();
    let matched = passives
        .iter()
        .find(|passive| {
            passive.weapon == weapon.item_id
                && weapon.affixes.get(&passive.affix) == Some(&passive.refinement)
                && astralia_protocol::resource::ability_hash(passive.name) == hash
        })
        .or_else(|| {
            passives.iter().find(|passive| {
                passive.weapon == weapon.item_id
                    && !weapon.affixes.contains_key(&passive.affix)
                    && passive.refinement == 0
                    && astralia_protocol::resource::ability_hash(passive.name) == hash
            })
        })?;
    matched
        .parameters
        .iter()
        .find_map(|&(key, value)| (key == name).then_some(value))
}

fn evaluate_energy_predicate(
    pred: &serde_json::Value,
    owner_member: Option<&cn::SceneTeamAvatarProbe>,
    current: &BTreeMap<(u64, u32), f32>,
) -> bool {
    let Some(kind) = pred["$type"].as_str() else {
        return true;
    };
    match kind {
        "ByUnlockTalentParam" => {
            let Some(member) = owner_member else {
                return false;
            };
            let Some(info) = member.avatar_info.as_ref() else {
                return false;
            };
            let Some(ids) = pred["unlock_ids"].as_array() else {
                return true;
            };
            if ids.is_empty() {
                return true;
            }
            ids.iter()
                .filter_map(|v| v.as_u64().map(|n| n as u32))
                .any(|id| info.talents.contains(&id) || info.inherent.contains(&id) || info.special.contains(&id))
        }
        "ByEntityIsAlive" => owner_member.is_none_or(|member| {
            member.avatar_info.as_ref().is_none_or(|info| {
                info.fight_properties
                    .get(&astralia_protocol::values::FIGHT_CURRENT_HP)
                    .copied()
                    .unwrap_or(1.0)
                    > 0.0
            })
        }),
        "ByEnergyRatio" => {
            let Some(member) = owner_member else {
                return true;
            };
            let Some(info) = member.avatar_info.as_ref() else {
                return true;
            };
            let Some((_, maximum)) = energy_key(member) else {
                return true;
            };
            if maximum <= 0.0 {
                return true;
            }
            let cur = current
                .get(&(member.avatar_guid, info.skill_depot))
                .copied()
                .unwrap_or(0.0);
            let ratio = cur / maximum;
            let cmp = pred["logic"].as_str().unwrap_or("LesserOrEqual");
            let thresh = pred["ratio"].as_f64().unwrap_or(1.0) as f32;
            match cmp {
                "Lesser" => ratio < thresh,
                "LesserOrEqual" => ratio <= thresh,
                "Greater" => ratio > thresh,
                "GreaterOrEqual" => ratio >= thresh,
                "Equal" => (ratio - thresh).abs() < 1e-4,
                _ => true,
            }
        }
        "ByNot" => pred["predicates"].as_array().is_none_or(|subs| {
            !subs
                .iter()
                .all(|sub| evaluate_energy_predicate(sub, owner_member, current))
        }),
        _ => true,
    }
}

fn evaluate_energy_predicates(
    action: &serde_json::Value,
    owner_member: Option<&cn::SceneTeamAvatarProbe>,
    current: &BTreeMap<(u64, u32), f32>,
) -> bool {
    for key in ["predicates", "targetPredicates"] {
        if let Some(preds) = action.get(key).and_then(|v| v.as_array())
            && !preds
                .iter()
                .all(|p| evaluate_energy_predicate(p, owner_member, current))
        {
            return false;
        }
    }
    true
}

pub(super) struct EnergyUpdate {
    pub guid: u64,
    pub entity: u32,
    pub current: f32,
    pub property: u32,
    pub properties: HashMap<u32, f32>,
}

impl EnergyUpdate {
    pub fn special_command(&self, team: &cn::SceneTeamBootstrap) -> Option<astralia_core::domain::Command> {
        if self.property != astralia_protocol::values::FIGHT_CUR_SPECIAL_ENERGY {
            return None;
        }
        let info = team
            .avatars
            .iter()
            .find(|a| a.avatar_entity == self.entity && a.avatar_guid == self.guid)?
            .avatar_info
            .as_ref()?;
        let name = astralia_combat::profile::rules().energy_global(info.avatar_id)?;
        Some(astralia_core::domain::Command::AvatarGlobal {
            entity: self.entity & 0x07ff_ffff,
            key: astralia_protocol::resource::ability_hash(name),
            value: self.current,
        })
    }
}
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Cast {
    Other,
    Burst,
    AwaitingBurstStart,
    Duplicate,
    InsufficientEnergy,
}

const CAST_SETTLE_MS: u64 = 300;
const BURST_START_WAIT_MS: u64 = 1000;

#[derive(Clone, Copy)]
enum BurstStart {
    Animation,
    Gadget(u32),
}

impl BurstStart {
    fn matches(self, skill: u32) -> bool {
        match self {
            Self::Animation => true,
            Self::Gadget(gadget) => burst_gadgets().contains(&(skill, gadget)),
        }
    }
}

#[derive(serde::Deserialize)]
struct DynamicBurstAnimation {
    #[serde(default)]
    parents: Vec<u32>,
    #[serde(default)]
    modifiers: Vec<(u32, i32)>,
    #[serde(default)]
    start_gadgets: Vec<(u32, u32)>,
}

fn dynamic_burst_animation() -> Option<&'static DynamicBurstAnimation> {
    static DATA: OnceLock<Option<DynamicBurstAnimation>> = OnceLock::new();
    DATA.get_or_init(|| {
        let bytes = astralia_protocol::resource::catalogs::read_profile_resource_file("burst-animation.json")?;
        let mut parsed: DynamicBurstAnimation = serde_json::from_slice(&bytes).ok()?;
        parsed.modifiers.sort_unstable();
        parsed.modifiers.dedup();
        Some(parsed)
    })
    .as_ref()
}

fn burst_gadgets() -> &'static std::collections::BTreeSet<(u32, u32)> {
    static GADGETS: OnceLock<std::collections::BTreeSet<(u32, u32)>> = OnceLock::new();
    GADGETS.get_or_init(|| {
        dynamic_burst_animation()
            .map(|d| d.start_gadgets.iter().copied().collect())
            .unwrap_or_default()
    })
}

fn burst_animation_parent(parent: u32) -> bool {
    static PARENTS: OnceLock<std::collections::BTreeSet<u32>> = OnceLock::new();
    PARENTS
        .get_or_init(|| {
            dynamic_burst_animation()
                .map(|d| d.parents.iter().copied().collect())
                .unwrap_or_default()
        })
        .contains(&parent)
}

fn avatar_definition(
    member: &cn::SceneTeamAvatarProbe,
) -> Option<&'static astralia_protocol::resource::AvatarDefinition> {
    let info = member.avatar_info.as_ref()?;
    let row = astralia_protocol::resource::catalogs::cached_avatars()?.get(info.avatar_id)?;
    Some(
        row.depot_variants
            .as_slice()
            .iter()
            .find(|variant| variant.base.skill_depot == info.skill_depot)
            .map_or(&row.base, |variant| &variant.base),
    )
}

pub(super) fn elemental_cost(depot: u32, skill: u32) -> Option<f32> {
    static COSTS: OnceLock<BTreeMap<(u32, u32), f32>> = OnceLock::new();
    COSTS
        .get_or_init(|| {
            let data =
                astralia_protocol::resource::catalogs::read_profile_resource_file("elemental-energy-costs.tsv")
                    .unwrap_or_default();
            let text = std::str::from_utf8(&data).unwrap_or_default();
            text.lines()
                .filter_map(|line| {
                    let (skill, fields) = line.split_once('\t')?;
                    let (cost, depots) = fields.split_once('\t')?;
                    let skill: u32 = skill.parse().ok()?;
                    let cost: f32 = cost.parse().ok()?;
                    Some(
                        depots
                            .split(',')
                            .filter(|depot| !depot.is_empty())
                            .filter_map(move |depot| Some(((depot.parse().ok()?, skill), cost))),
                    )
                })
                .flatten()
                .collect()
        })
        .get(&(depot, skill))
        .copied()
}

pub(super) fn sync_stored_health(member: &mut cn::SceneTeamAvatarProbe, hp: &HashMap<u32, f32>) {
    use astralia_protocol::values::FIGHT_CURRENT_HP;
    let Some(info) = member.avatar_info.as_mut() else {
        return;
    };
    let Some(&value) = hp
        .get(&info.avatar_id)
        .or_else(|| info.fight_properties.get(&FIGHT_CURRENT_HP))
    else {
        return;
    };
    if !value.is_finite() || value < 0. {
        return;
    }
    info.fight_properties.insert(FIGHT_CURRENT_HP, value);
    info.life_state = if value == 0. { cn::LIFE_DEAD } else { cn::LIFE_ALIVE };
    if let Some(entity) = member.entity.as_mut() {
        entity.life_state = info.life_state;
        entity.fight_properties.retain(|p| p.kind != FIGHT_CURRENT_HP);
        entity.fight_properties.push(cn::FightPropertyProbe {
            kind: FIGHT_CURRENT_HP,
            value,
        });
    }
}

pub(super) fn gauge_update(member: &cn::SceneTeamAvatarProbe) -> Option<cn::equipment::AvatarFightProperties> {
    let (property, _) = energy_key(member)?;
    let info = member.avatar_info.as_ref()?;
    info.fight_properties.get(&property)?;
    Some(cn::equipment::AvatarFightProperties {
        avatar_guid: member.avatar_guid,
        properties: info.fight_properties.clone(),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ParticleRoute {
    drop: DropSpec,
    unique_add: Option<(u32, u64)>,
}

fn routes() -> &'static BTreeMap<(u32, u32), ParticleRoute> {
    static ROUTES: OnceLock<BTreeMap<(u32, u32), ParticleRoute>> = OnceLock::new();
    ROUTES.get_or_init(|| {
        let data = astralia_protocol::resource::catalogs::read_profile_resource_file("energy-particles.tsv")
            .unwrap_or_default();
        let text = std::str::from_utf8(&data).unwrap_or_default();
        text.lines()
            .filter_map(|line| {
                let mut fields = line.split('\t');
                let hash = astralia_protocol::resource::ability_hash(fields.next()?);
                let local = fields.next()?.parse().ok()?;
                let item = fields.next()?.parse().ok()?;
                let gadget = fields.next()?.parse().ok()?;
                let count = fields.next()?.parse().ok()?;
                let unique_add = match (fields.next(), fields.next()) {
                    (None, None) => None,
                    (Some(origin), Some(ms)) => match (origin.parse::<u32>(), ms.parse::<u64>()) {
                        (Ok(action), Ok(duration)) if action != 0 && duration != 0 => Some((action, duration)),
                        _ => {
                            return None;
                        }
                    },
                    _ => {
                        return None;
                    }
                };
                Some((
                    (hash, local),
                    ParticleRoute {
                        drop: DropSpec { item, gadget, count },
                        unique_add,
                    },
                ))
            })
            .collect()
    })
}

fn energy_key(member: &cn::SceneTeamAvatarProbe) -> Option<(u32, f32)> {
    let info = member.avatar_info.as_ref()?;
    if astralia_combat::profile::special_energy(info.avatar_id).is_some() {
        return None;
    }
    astralia_protocol::combat::wire()
        .energy
        .iter()
        .find_map(|&(_, key, current)| {
            let maximum = *info.fight_properties.get(&key)?;
            (maximum > 0.0 && maximum.is_finite()).then_some((current, maximum))
        })
}

struct Particle {
    spec: DropSpec,
    regional: Option<cn::profile_resources::SnezhnayaGaugePickup>,
    profile_gain: Option<(Option<Element>, u32, u32)>,
    born_ms: u64,
    position: cn::SceneVector,
}

struct StaminaActivation {
    minimum: Option<f32>,
    due: u64,
    skill: u32,
    cost: f32,
    source: Option<(u32, u32)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StaminaSignal {
    Cast,
    Cost,
    Sibling(u32),
}

struct StaminaSignals {
    until: u64,
    owner: u32,
    skill: u32,
    seen: Vec<StaminaSignal>,
}

#[derive(Default)]
struct StaminaStarts {
    pending: VecDeque<StaminaActivation>,
    unpaired: VecDeque<StaminaSignals>,
    reported: VecDeque<(u64, u32)>,
    paid: VecDeque<((u32, u32), u32)>,
}

impl StaminaStarts {
    fn observe(&mut self, now: u64, skill: u32, cost: f32, source: (u32, u32), minimum: Option<f32>, cast: bool) {
        self.observe_signal(
            now,
            skill,
            cost,
            source,
            minimum,
            if cast { StaminaSignal::Cast } else { StaminaSignal::Cost },
        );
    }

    fn observe_signal(
        &mut self,
        now: u64,
        skill: u32,
        cost: f32,
        source: (u32, u32),
        minimum: Option<f32>,
        signal: StaminaSignal,
    ) {
        self.unpaired.retain(|slot| slot.until >= now);
        if let Some(slot) = self
            .unpaired
            .iter_mut()
            .find(|slot| slot.owner == source.0 && slot.skill == skill && !slot.seen.contains(&signal))
        {
            slot.seen.push(signal);
            if signal == StaminaSignal::Cost
                && let Some(p) = self
                    .pending
                    .iter_mut()
                    .find(|p| p.skill == skill && p.due == slot.until && p.source == Some((source.0, 0)))
            {
                p.source = Some(source);
                p.cost = cost;
                p.minimum = minimum;
            }
            return;
        }
        self.unpaired.push_back(StaminaSignals {
            until: now.saturating_add(CAST_SETTLE_MS),
            owner: source.0,
            skill,
            seen: vec![signal],
        });
        self.start_when(now, skill, cost, source, minimum);
    }
    fn start_when(&mut self, now: u64, skill: u32, cost: f32, source: (u32, u32), minimum: Option<f32>) {
        self.reported.retain(|&(until, _)| until >= now);
        if let Some(i) = self.reported.iter().position(|&(_, id)| id == skill) {
            self.reported.remove(i);
        } else {
            self.pending.push_back(StaminaActivation {
                due: now.saturating_add(CAST_SETTLE_MS),
                skill,
                cost,
                source: Some(source),
                minimum,
            });
        }
    }
    fn detach(&mut self, source: (u32, u32)) {
        self.paid.retain(|&(owner, _)| owner != source);
        for activation in &mut self.pending {
            if activation.source == Some(source) {
                activation.source = None;
            }
        }
    }
    fn report(&mut self, now: u64, skill: u32) -> bool {
        self.reported.retain(|&(until, _)| until >= now);
        if let Some(i) = self.pending.iter().position(|p| p.skill == skill) {
            self.pending.remove(i);
        } else if let Some(i) = self.paid.iter().position(|&(_, id)| id == skill) {
            self.paid.remove(i);
            return false;
        } else {
            self.reported.push_back((now.saturating_add(CAST_SETTLE_MS), skill));
        }
        true
    }
}

#[derive(Default)]
pub(super) struct Energy {
    stamina_starts: StaminaStarts,
    health: health_effects::Health,
    serial: u32,
    particles: BTreeMap<u32, Particle>,
    current: BTreeMap<(u64, u32), f32>,
    burst_started: BTreeMap<(u64, u32), u64>,
    awaiting_burst: BTreeMap<(u64, u32), (u32, u64)>,
    native_burst_start: BTreeMap<(u64, u32), (BurstStart, u64)>,
    pending_gauge: BTreeMap<(u64, u32), u64>,
    special: BTreeMap<u64, (u32, f32)>,
    bindings: BTreeMap<(u32, u32), u32>,
    parameters: BTreeMap<(u32, u32, u32), f32>,
    entity_globals: BTreeMap<(u32, u32), f32>,
    active_periodic: BTreeMap<(u32, u32, u32, usize), PeriodicEnergyEntry>,
    effect_invocations: VecDeque<(u32, u32, u32, u32, u32)>,
    danica_refunds: BTreeMap<(u64, u32), u64>,
    weapon_energy_ready: BTreeMap<u64, u64>,
    exile_bursts: Vec<(u64, u64)>,
    exile: astralia_combat::artifact::exile::ExileState,
    invocations: VecDeque<(u32, Option<u32>, u32, u32)>,
    unique_particle_adds: BTreeMap<(u32, u32, u32), (u64, u32)>,
    recharge_modifiers: BTreeMap<ModifierKey, (u32, u32)>,
    gadget_owners: BTreeMap<u32, u32>,
    active_modifiers: BTreeMap<(u32, u32), (u32, u32, u32)>,
    modifier_effects_fired: VecDeque<ModifierEffectKey>,
    skill_particles: BTreeMap<u32, (DropSpec, u64, bool, u32)>,
    electro_resonance_ready_ms: u64,
    favonius: BTreeMap<u64, FavoniusState>,
    barbara_regen_at: Option<std::time::Instant>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(crate) struct SavedElementalEnergy {
    #[prost(uint32, tag = "1")]
    avatar: u32,
    #[prost(string, tag = "2")]
    element: String,
    #[prost(float, tag = "3")]
    current: f32,
}

impl Energy {
    pub(super) fn saved_elemental(
        &self,
        catalog: &astralia_protocol::resource::avatars::AvatarCatalog,
        uid: u32,
        initial: u32,
    ) -> Vec<SavedElementalEnergy> {
        let current = &self.current;
        current
            .iter()
            .filter_map(|(&(guid, depot), &current)| {
                if !current.is_finite() || current <= 0. {
                    return None;
                }
                let avatar = cn::party::avatar_id_from_guid(guid, uid, initial)?;
                let row = catalog.get(avatar)?;
                let element = if let Some(variant) = row
                    .depot_variants
                    .as_slice()
                    .iter()
                    .find(|variant| variant.base.skill_depot == depot)
                {
                    variant.element.clone()
                } else if row.base.skill_depot == depot {
                    String::new()
                } else {
                    return None;
                };
                Some(SavedElementalEnergy {
                    avatar,
                    element,
                    current,
                })
            })
            .collect()
    }

    pub(super) fn restore_elemental(
        &mut self,
        rows: &[SavedElementalEnergy],
        catalog: &astralia_protocol::resource::avatars::AvatarCatalog,
        uid: u32,
        initial: u32,
    ) {
        self.current.clear();
        for saved in rows {
            let depot = catalog.get(saved.avatar).and_then(|row| {
                if saved.element.is_empty() {
                    Some(row.base.skill_depot)
                } else {
                    row.variant_for_element(&saved.element)
                        .map(|variant| variant.base.skill_depot)
                }
            });
            if let Some(depot) = depot.filter(|&depot| depot != 0)
                && saved.current.is_finite()
                && saved.current > 0.
            {
                let guid = cn::party::avatar_guid(saved.avatar, uid, initial);
                self.current.insert((guid, depot), saved.current);
            } else {
            }
        }
    }

    pub fn fill_team(
        &mut self,
        team: &mut cn::SceneTeamBootstrap,
    ) -> Vec<(u32, cn::equipment::AvatarFightProperties)> {
        self.pending_gauge.clear();
        team.avatars
            .iter_mut()
            .filter_map(|member| {
                let (_, maximum) = energy_key(member)?;
                let depot = member.avatar_info.as_ref()?.skill_depot;
                self.current.insert((member.avatar_guid, depot), maximum);
                self.overlay(member, false);
                gauge_update(member).map(|update| (member.avatar_entity, update))
            })
            .collect()
    }

    fn ability_candidates_with_modifier(
        &self,
        team: Option<&cn::SceneTeamBootstrap>,
        entity: u32,
        source: u32,
        id: u32,
        modifier: u32,
    ) -> Vec<u32> {
        let mut hashes = Vec::new();
        let mut push = |hash: u32| {
            if hash != 0 && !hashes.contains(&hash) {
                hashes.push(hash);
            }
        };
        let active_mod = (modifier != 0)
            .then(|| self.active_modifiers.get(&(entity, modifier)).copied())
            .flatten();
        if let Some((parent_hash, _, _)) = active_mod {
            push(parent_hash);
        }
        let mod_source = active_mod.map_or(0, |(_, s, _)| s);
        let from_team = |owner: u32| {
            team?
                .avatars
                .iter()
                .find(|member| member.avatar_entity == owner || member.weapon_entity == owner)?
                .control
                .as_ref()?
                .embryos
                .iter()
                .find(|ability| ability.id == id)
                .map(|ability| ability.name_hash)
        };
        for owner in [source, mod_source, entity] {
            if owner == 0 {
                continue;
            }
            if let Some(&hash) = self.bindings.get(&(owner, id)) {
                push(hash);
            }
            if let Some(hash) = from_team(owner) {
                push(hash);
            }
        }
        if source == 0 && entity != 0 {
            for (&gadget_entity, &owner_entity) in &self.gadget_owners {
                if owner_entity == entity
                    && let Some(&hash) = self.bindings.get(&(gadget_entity, id))
                {
                    push(hash);
                }
            }
        }
        hashes
    }

    pub fn register_gadget_startup(&mut self, entity: u32, gadget_id: u32, owner_entity: u32) {
        if entity == 0 {
            return;
        }
        if owner_entity != 0 {
            if self.gadget_owners.len() >= 4096 && !self.gadget_owners.contains_key(&entity) {
                self.gadget_owners.clear();
            }
            self.gadget_owners.insert(entity, owner_entity);
        }
        let hashes = astralia_protocol::resource::catalogs::gadget_startup_abilities::for_gadget(gadget_id);
        if hashes.is_empty() {
            return;
        }
        self.bindings.retain(|(owner, _), _| *owner != entity);
        for (idx, &hash) in hashes.iter().enumerate() {
            if self.bindings.len() < 4096 {
                self.bindings.insert((entity, (idx + 1) as u32), hash);
            }
        }
    }

    pub(super) fn quest_party_energy(
        &mut self,
        team: &mut cn::SceneTeamBootstrap,
        amount: f32,
    ) -> Vec<EnergyUpdate> {
        if !amount.is_finite() || amount <= 0. {
            return Vec::new();
        }
        team.avatars
            .iter_mut()
            .filter_map(|member| {
                let (property, maximum) = energy_key(member)?;
                let info = member.avatar_info.as_ref()?;
                let guid = member.avatar_guid;
                let value = self.current.entry((guid, info.skill_depot)).or_insert(0.);
                let current = (*value + amount).min(maximum);
                if current <= *value {
                    return None;
                }
                *value = current;
                self.overlay(member, false);
                let properties = member.avatar_info.as_ref()?.fight_properties.clone();
                Some(EnergyUpdate {
                    guid,
                    entity: member.avatar_entity,
                    current,
                    property,
                    properties,
                })
            })
            .collect()
    }

    pub fn register_monster_startup(&mut self, entity: u32, monster: u32) {
        self.bindings.retain(|(owner, _), _| *owner != entity);
        for instance in 1..=128 {
            if let Some(hash) =
                astralia_protocol::resource::legend_actions::catalog().startup_ability(monster, instance)
                && self.bindings.len() < 4096
            {
                self.bindings.insert((entity, instance), hash);
            }
        }
    }
    pub fn skill_particle_hit(
        &mut self,
        entity: u32,
        kind: Option<astralia_core::domain::CombatHitKind>,
        now: u64,
    ) -> Option<DropSpec> {
        use astralia_core::domain::{CombatAttackClass as C, CombatHitKind as K};
        if !matches!(
            kind,
            Some(
                K::ConfiguredAttack { damage: C::Skill, .. } | K::ConfiguredGadgetAttack { damage: C::Skill, .. }
            )
        ) {
            return None;
        }
        let (spec, at, used, _) = self.skill_particles.get_mut(&entity)?;
        if *used || now.saturating_sub(*at) > 2500 {
            return None;
        }
        *used = true;
        Some(*spec)
    }
    pub fn special_update(&mut self, guid: u64, avatar: u32, current: f32) -> bool {
        let Some(definition) = astralia_combat::profile::special_energy(avatar) else {
            return false;
        };
        if !current.is_finite() {
            return false;
        }
        let next = (avatar, current.clamp(0., definition.maximum));
        self.special.insert(guid, next) != Some(next)
    }
    fn special_current(&self, guid: u64, avatar: u32) -> f32 {
        self.special
            .get(&guid)
            .filter(|(id, _)| *id == avatar)
            .map_or(0., |(_, v)| *v)
    }
    pub fn overlay_special(&self, guid: u64, avatar: u32, properties: &mut HashMap<u32, f32>) {
        use astralia_protocol::values as v;
        let Some(definition) = astralia_combat::profile::special_energy(avatar) else {
            return;
        };
        properties.retain(|key, _| !astralia_protocol::combat::wire().is_energy(*key));
        properties.insert(v::FIGHT_MAX_SPECIAL_ENERGY, definition.maximum);
        properties.insert(v::FIGHT_MIN_SPECIAL_ENERGY, definition.minimum);
        properties.insert(v::FIGHT_CUR_SPECIAL_ENERGY, self.special_current(guid, avatar));
    }
    pub fn observed_ability_hash(&self, entity: u32, instance: u32) -> Option<u32> {
        self.bindings.get(&(entity, instance)).copied()
    }

    pub fn observe_binding(&mut self, entry: &cn::native_abilities::Entry) {
        if let Some(id) = entry.removed_ability() {
            self.bindings.remove(&(entry.entity, id));
        }
        let foreign_modifier = entry.argument == 1
            && entry
                .energy_action()
                .is_some_and(|(_, _, source)| source != 0 && source != entry.entity);
        if !foreign_modifier && let Some((id, hash)) = entry.ability_binding() {
            if id != 0 && (self.bindings.len() < 4096 || self.bindings.contains_key(&(entry.entity, id))) {
                self.bindings.insert((entry.entity, id), hash);
            }
        }
        if let Some((ability, key, value)) = entry.energy_parameter() {
            if self.parameters.len() < 8192 || self.parameters.contains_key(&(entry.entity, ability, key)) {
                self.parameters.insert((entry.entity, ability, key), value);
            }
        }
        for (key, value) in entry.client_globals_for_team(entry.entity) {
            if value.is_finite()
                && (self.entity_globals.len() < 4096 || self.entity_globals.contains_key(&(entry.entity, key)))
            {
                self.entity_globals.insert((entry.entity, key), value);
            }
        }
    }

    pub(super) fn take_ability_bindings(
        &mut self,
        entity: u32,
        mut removed_hash: impl FnMut(u32) -> bool,
    ) -> Vec<u32> {
        let mut removed = Vec::new();
        self.bindings.retain(|&(owner, instance), hash| {
            if owner == entity && removed_hash(*hash) {
                removed.push(instance);
                return false;
            }
            true
        });
        self.parameters
            .retain(|&(owner, instance, _), _| owner != entity || !removed.contains(&instance));
        removed
    }

    fn apply_revive_action(
        &mut self,
        action: &serde_json::Value,
        specials: &serde_json::Value,
        talent_specials: &serde_json::Value,
        skill_specials: &serde_json::Value,
        ability_name: &str,
        hash: u32,
        owner: u32,
        entry_entity: u32,
        id: u32,
        _local: u32,
        team: &mut cn::SceneTeamBootstrap,
        now: u64,
        full: bool,
    ) -> (Vec<EnergyUpdate>, bool) {
        let resolved_owner = self.gadget_owners.get(&owner).copied().unwrap_or(owner);
        let resolved_entry = self.gadget_owners.get(&entry_entity).copied().unwrap_or(entry_entity);
        let target = action["target"].as_str().unwrap_or("Self");
        let owner_member = team.avatars.iter().find(|member| {
            member.avatar_entity == resolved_owner
                || member.weapon_entity == resolved_owner
                || member.avatar_entity == owner
                || member.weapon_entity == owner
        });
        if !evaluate_energy_predicates(action, owner_member, &self.current) {
            return (vec![], false);
        }
        let special = action["$type"] == "ReviveSpecialEnergy";
        let mut pickup = None;
        if special {
            let rules = &astralia_combat::profile::rules().values;
            if rules.mavuika_hit_route.matches(ability_name, &action["value"])
                || rules.skirk_skill_route.matches(ability_name, &action["value"])
            {
                return (vec![], true);
            }
            if rules.skirk_rift_route.matches(ability_name, &action["value"]) {
                let Some(info) = owner_member.and_then(|member| member.avatar_info.as_ref()) else {
                    return (vec![], false);
                };
                if info.avatar_id != rules.skirk_avatar_id || !info.inherent.contains(&rules.skirk_rift_passive) {
                    return (vec![], false);
                }
                pickup = Some(rules.skirk_rift_subtlety_gain as f32);
            }
            if let Some(gates) = action["predicates"].as_array() {
                for gate in gates.iter().filter(|p| p["$type"] == "ByTargetGlobalValue") {
                    let Some(name) = gate["key"].as_str() else {
                        return (vec![], false);
                    };
                    let flag = astralia_protocol::resource::ability_hash(name);
                    let actual = self.entity_globals.get(&(resolved_owner, flag)).copied().unwrap_or(0.);
                    let expected = gate["value"].as_f64().unwrap_or(0.) as f32;
                    if gate
                        .get("compareType")
                        .is_none_or(|cmp| cmp == "Equal" || cmp == "NoneOrEqual")
                        && (actual - expected).abs() > f32::EPSILON
                    {
                        return (vec![], false);
                    }
                }
            }
        }
        let weapon_cooldown = if ability_name == "Weapon_Bow_Ullr" {
            let Some(member) = owner_member else {
                return (vec![], false);
            };
            let Some(seconds) = weapon_parameter(member, hash, "EnergyCD") else {
                return (vec![], false);
            };
            let Some(weapon) = member.scene_avatar.as_ref().and_then(|avatar| avatar.weapon.as_ref()) else {
                return (vec![], false);
            };
            if self
                .weapon_energy_ready
                .get(&weapon.guid)
                .is_some_and(|&ready| now < ready)
            {
                return (vec![], false);
            }
            Some((weapon.guid, now.saturating_add((seconds * 1000.) as u64)))
        } else {
            None
        };
        use astralia_combat::character::danica;
        let danica_refund = (ability_name == "Avatar_Danica_ElementalArt_E2")
            .then(|| match action["value"].as_str() {
                Some("C1_EnergyRecover") => Some((
                    danica::talent_c1(),
                    danica::c1_energy_recover(),
                    danica::c1_energy_recover_cd_secs(),
                )),
                Some("C4_EnergyRecover") => Some((
                    danica::talent_c4(),
                    danica::c4_energy_recover(),
                    danica::c4_energy_recover_cd_secs(),
                )),
                _ => None,
            })
            .flatten();
        let self_recipient = if danica_refund.is_none()
            && team.avatars.iter().any(|member| member.avatar_entity == resolved_entry)
        {
            resolved_entry
        } else {
            owner_member.map_or(resolved_owner, |member| member.avatar_entity)
        };
        if let Some((talent, _, cooldown)) = danica_refund {
            let Some(member) = owner_member.filter(|member| {
                member
                    .avatar_info
                    .as_ref()
                    .is_some_and(|info| info.avatar_id == danica::avatar_id() && info.talents.contains(&talent))
            }) else {
                return (vec![], false);
            };
            let refund_key = (member.avatar_guid, talent);
            if full || self.danica_refunds.get(&refund_key).is_some_and(|&ready| now < ready) {
                return (vec![], false);
            }
            self.danica_refunds
                .insert(refund_key, now.saturating_add((cooldown * 1000.) as u64));
        }
        let lookup = |name: &str| {
            let name_hash = astralia_protocol::resource::ability_hash(name);
            let configured = owner_member.and_then(|member| {
                let ab_id = member
                    .control
                    .as_ref()
                    .and_then(|control| control.embryos.iter().find(|embryo| embryo.name_hash == hash))
                    .map_or(id, |embryo| embryo.id);
                member.avatar_abilities.as_ref()?.configured_parameter(ab_id, name)
            });
            owner_member
                .and_then(|member| weapon_parameter(member, hash, name))
                .or_else(|| owner_member.and_then(|member| talent_parameter(member, talent_specials, name)))
                .or_else(|| owner_member.and_then(|member| skill_parameter(member, skill_specials, name)))
                .or(configured)
                .or_else(|| self.parameters.get(&(owner, id, name_hash)).copied())
                .or_else(|| self.parameters.get(&(resolved_owner, id, name_hash)).copied())
                .or_else(|| self.entity_globals.get(&(owner, name_hash)).copied())
                .or_else(|| self.entity_globals.get(&(resolved_owner, name_hash)).copied())
                .or_else(|| specials[name].as_f64().map(|value| value as f32))
        };
        let value = danica_refund.map_or_else(
            || {
                action.get("value").map_or(Some(0.), |value| {
                    astralia_protocol::resource::legend_actions::LegendActions::property_value(value, &lookup)
                })
            },
            |(_, value, _)| Some(value as f32),
        );
        let ratio = action.get("ratio").map_or(Some(0.), |ratio| {
            astralia_protocol::resource::legend_actions::LegendActions::property_value(ratio, &lookup)
        });
        let (Some(value), Some(ratio)) = (value, ratio) else {
            return (vec![], false);
        };
        let mut updates = Vec::new();
        let mut processed = false;
        for member in &mut team.avatars {
            let recipient = match target {
                "CurLocalAvatar" | "TargetCurLocalAvatar" => member.current,
                "CurTeamAvatars" | "AllPlayerAvatars" | "AllPlayerAvatarsAllowClear" => true,
                "Self" | "Target" => member.avatar_entity == self_recipient,
                "Caster" | "Applier" | "Owner" | "OriginOwner" => {
                    member.avatar_entity == resolved_owner
                        || member.weapon_entity == resolved_owner
                        || member.avatar_entity == owner
                        || member.weapon_entity == owner
                }
                _ => false,
            };
            if !recipient {
                continue;
            }
            let Some(info) = member.avatar_info.as_ref() else {
                continue;
            };
            if full && !special {
                continue;
            }
            let (property, maximum) = if special {
                let Some(definition) = astralia_combat::profile::special_energy(info.avatar_id) else {
                    continue;
                };
                (astralia_protocol::values::FIGHT_CUR_SPECIAL_ENERGY, definition.maximum)
            } else {
                let Some(v) = energy_key(member) else {
                    continue;
                };
                v
            };
            let delta = pickup.unwrap_or(value) + ratio * maximum;
            if !delta.is_finite() {
                continue;
            }
            processed = true;
            let guid = member.avatar_guid;
            let depot = info.skill_depot;
            let previous = if special {
                self.special_current(guid, info.avatar_id)
            } else {
                self.current.get(&(guid, depot)).copied().unwrap_or(0.)
            };
            let current = (previous + delta).clamp(0., maximum);
            if current == previous {
                continue;
            }
            if special {
                self.special_update(guid, info.avatar_id, current);
            } else {
                self.current.insert((guid, depot), current);
            }
            self.overlay(member, full);
            let properties = member.avatar_info.as_ref().unwrap().fight_properties.clone();
            updates.push(EnergyUpdate {
                guid,
                entity: member.avatar_entity,
                current,
                property,
                properties,
            });
        }
        if processed && let Some((guid, ready)) = weapon_cooldown {
            self.weapon_energy_ready.retain(|_, expires| *expires > now);
            self.weapon_energy_ready.insert(guid, ready);
        }
        (updates, processed)
    }

    fn remember_modifier_effect(&mut self, key: ModifierEffectKey) {
        if self.modifier_effects_fired.len() >= 256 {
            self.modifier_effects_fired.pop_front();
        }
        self.modifier_effects_fired.push_back(key);
    }

    pub fn native_energy_effect(
        &mut self,
        entry: &cn::native_abilities::Entry,
        team: &mut cn::SceneTeamBootstrap,
        sequence: u32,
        now: u64,
        full: bool,
    ) -> Vec<EnergyUpdate> {
        self.observe_binding(entry);
        if !matches!(entry.argument, 0 | 50 | 52) {
            return vec![];
        }
        let Some((id, local, source)) = entry.energy_action() else {
            return vec![];
        };
        static EFFECTS: OnceLock<HashMap<(u32, u32), serde_json::Value>> = OnceLock::new();
        let rows = EFFECTS.get_or_init(|| {
            let entries: Vec<serde_json::Value> =
                astralia_protocol::resource::catalogs::read_profile_resource_file("energy-effects.json")
                    .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                    .unwrap_or_default();
            let mut legacy = HashMap::new();
            if energy_modifiers().values().all(|m| m.periodic_effects.is_empty())
                && let Some(table) = astralia_world::runtime::combat_authority::reference_talent_values()
            {
                for value in &table.rows {
                    legacy
                        .entry(value.ability.as_str())
                        .or_insert_with(Vec::new)
                        .push(value);
                }
            }
            let mut map = HashMap::new();
            let mut source_fallbacks = Vec::new();
            for mut row in entries {
                let Some(ability) = row["ability"].as_str() else {
                    continue;
                };
                let Some(action) = row["local"].as_u64() else {
                    continue;
                };
                let hash = astralia_protocol::resource::ability_hash(ability);
                if action & 7 == 3
                    && (action >> 9) & 63 == 5
                    && action >> 15 != 0
                    && row["talent_specials"].is_null()
                    && let Some(values) = legacy.get(ability)
                {
                    for value in values {
                        if row["specials"][&value.special].as_f64() == Some(0.) {
                            row["talent_specials"][value.proud_skill.to_string()][&value.special] =
                                serde_json::Value::from(value.value.get());
                        }
                    }
                }
                if let Some(src_local) = row["source_local"].as_u64()
                    && src_local != action
                {
                    source_fallbacks.push(((hash, src_local as u32), row.clone()));
                }
                map.insert((hash, action as u32), row);
            }
            for (key, row) in source_fallbacks {
                map.entry(key).or_insert(row);
            }
            map
        });
        let modifier = entry.modifier_instance();
        let mod_source = (modifier != 0)
            .then(|| self.active_modifiers.get(&(entry.entity, modifier)).map(|&(_, s, _)| s))
            .flatten()
            .unwrap_or(0);
        let candidates = self.ability_candidates_with_modifier(Some(team), entry.entity, source, id, modifier);
        let resolved = candidates.into_iter().find_map(|hash| {
            let row = rows.get(&(hash, local))?;
            let owner = [source, mod_source, entry.entity]
                .into_iter()
                .find(|&e| {
                    e != 0
                        && (self.bindings.get(&(e, id)) == Some(&hash)
                            || team.avatars.iter().any(|m| {
                                (m.avatar_entity == e || m.weapon_entity == e)
                                    && m.control
                                        .as_ref()
                                        .is_some_and(|c| c.embryos.iter().any(|em| em.name_hash == hash))
                            }))
                })
                .or_else(|| (source != 0).then_some(source))
                .or_else(|| (mod_source != 0).then_some(mod_source))
                .unwrap_or(entry.entity);
            Some((owner, hash, row))
        });
        let Some((owner, hash, row)) = resolved else {
            return vec![];
        };
        let canonical = row["local"]
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(local);
        if canonical & 7 == 3 && (canonical >> 9) & 63 == 5 && canonical >> 15 != 0 {
            let config = (canonical >> 3) & 63;
            if let Some(def) = energy_modifiers().get(&(hash, config))
                && self
                    .active_periodic
                    .iter()
                    .any(|(&(entity, parent, instance, index), tick)| {
                        entity == entry.entity
                            && parent == hash
                            && (if modifier != 0 {
                                instance == modifier
                            } else {
                                tick.ability_id == id
                            })
                            && tick.config == def.config
                            && def
                                .periodic_effects
                                .get(index)
                                .is_some_and(|p| p["kind"] == "think_interval")
                            && tick.action == row["action"]
                            && now <= tick.expires_ms
                    })
            {
                return vec![];
            }
        }
        let callback = energy_callback(hash, canonical, &row["action"]);
        let fired_key = callback
            .filter(|_| modifier != 0)
            .map(|(added, index, _)| (entry.entity, hash, modifier, added, index));
        if fired_key.is_some_and(|key| self.modifier_effects_fired.contains(&key)) {
            return vec![];
        }
        let key = (entry.entity, id, canonical, modifier, sequence);
        if sequence != 0 && self.effect_invocations.contains(&key) {
            return vec![];
        }
        let ability_name = row["ability"].as_str().unwrap_or("");
        let (updates, processed) = self.apply_revive_action(
            callback.map_or(&row["action"], |(_, _, action)| action),
            &row["specials"],
            &row["talent_specials"],
            &row["skill_specials"],
            ability_name,
            hash,
            owner,
            entry.entity,
            id,
            canonical,
            team,
            now,
            full,
        );
        if processed && let Some(key) = fired_key {
            self.remember_modifier_effect(key);
        }
        if processed && sequence != 0 {
            if self.effect_invocations.len() >= 256 {
                self.effect_invocations.pop_front();
            }
            self.effect_invocations.push_back(key);
        }
        updates
    }
    pub fn reset_battle_team(&mut self, team: &cn::SceneTeamBootstrap) {
        self.invocations.clear();
        self.special.clear();
        self.unique_particle_adds.clear();
        self.burst_started.clear();
        self.awaiting_burst.clear();
        self.native_burst_start.clear();
        self.pending_gauge.clear();
        self.danica_refunds.clear();
        self.weapon_energy_ready.clear();
        self.exile_bursts.clear();
        self.exile.reset();
        self.favonius.clear();
        self.electro_resonance_ready_ms = 0;
        self.barbara_regen_at = None;
        self.recharge_modifiers.clear();
        self.active_modifiers.clear();
        self.modifier_effects_fired.clear();
        self.effect_invocations.clear();
        self.skill_particles.clear();
        self.parameters.clear();
        self.entity_globals.clear();
        self.active_periodic.clear();
        self.health = Default::default();
        self.stamina_starts = Default::default();
        for member in &team.avatars {
            if let Some(info) = &member.avatar_info {
                self.special_update(member.avatar_guid, info.avatar_id, 0.);
                self.current.insert((member.avatar_guid, info.skill_depot), 0.);
            }
        }
    }
    pub fn clear_scene(&mut self) -> Vec<u32> {
        self.burst_started.clear();
        self.awaiting_burst.clear();
        self.native_burst_start.clear();
        self.pending_gauge.clear();
        self.bindings.clear();
        self.invocations.clear();
        self.unique_particle_adds.clear();
        self.recharge_modifiers.clear();
        self.gadget_owners.clear();
        self.active_modifiers.clear();
        self.modifier_effects_fired.clear();
        self.skill_particles.clear();
        self.parameters.clear();
        self.effect_invocations.clear();
        self.entity_globals.clear();
        self.active_periodic.clear();
        self.health = Default::default();
        self.stamina_starts = Default::default();
        self.danica_refunds.clear();
        self.weapon_energy_ready.clear();
        self.exile_bursts.clear();
        self.exile.reset();
        std::mem::take(&mut self.particles).into_keys().collect()
    }

    pub fn overlay(&self, member: &mut cn::SceneTeamAvatarProbe, full: bool) {
        if let Some(info) = member.avatar_info.as_mut() {
            if astralia_combat::profile::special_energy(info.avatar_id).is_some() {
                self.overlay_special(member.avatar_guid, info.avatar_id, &mut info.fight_properties);
                if let Some(entity) = member.entity.as_mut() {
                    entity
                        .fight_properties
                        .retain(|prop| !astralia_protocol::combat::wire().is_energy(prop.kind));
                    use astralia_protocol::values as v;
                    for kind in [
                        v::FIGHT_MAX_SPECIAL_ENERGY,
                        v::FIGHT_MIN_SPECIAL_ENERGY,
                        v::FIGHT_CUR_SPECIAL_ENERGY,
                    ] {
                        let value = info.fight_properties[&kind];
                        if let Some(prop) = entity.fight_properties.iter_mut().find(|v| v.kind == kind) {
                            prop.value = value;
                        } else {
                            entity.fight_properties.push(cn::FightPropertyProbe { kind, value });
                        }
                    }
                }
                return;
            }
        }
        let Some((key, maximum)) = energy_key(member) else {
            return;
        };
        let info = member.avatar_info.as_mut().unwrap();
        let current = if full {
            maximum
        } else {
            self.current
                .get(&(member.avatar_guid, info.skill_depot))
                .copied()
                .unwrap_or(0.)
                .min(maximum)
        };
        info.fight_properties.insert(key, current);
        if let Some(entity) = &mut member.entity {
            if let Some(prop) = entity.fight_properties.iter_mut().find(|prop| prop.kind == key) {
                prop.value = current;
            } else {
                entity.fight_properties.push(cn::FightPropertyProbe {
                    kind: key,
                    value: current,
                });
            }
        }
    }

    pub fn overlay_properties(&self, guid: u64, depot: u32, properties: &mut HashMap<u32, f32>, full: bool) {
        if let Some(&(avatar, _)) = self.special.get(&guid) {
            self.overlay_special(guid, avatar, properties);
            return;
        }
        for &(_, key, cur) in &astralia_protocol::combat::wire().energy {
            if let Some(maximum) = properties.get(&key).copied().filter(|max| max.is_finite() && *max > 0.) {
                let current = if full {
                    maximum
                } else {
                    self.current.get(&(guid, depot)).copied().unwrap_or(0.).min(maximum)
                };
                properties.insert(cur, current);
            }
        }
    }

    pub fn cast(&mut self, member: &mut cn::SceneTeamAvatarProbe, skill: u32, now: u64, full: bool) -> Cast {
        self.cast_with_confirmation(member, skill, now, full, false)
    }

    fn first_invocation(&mut self, entity: u32, ability: Option<u32>, action: u32, sequence: u32) -> bool {
        if sequence == 0 {
            return true;
        }
        let key = (entity, ability, action, sequence);
        if self.invocations.contains(&key) {
            return false;
        }
        if self.invocations.len() >= 128 {
            self.invocations.pop_front();
        }
        self.invocations.push_back(key);
        true
    }

    pub fn skill_report(
        &mut self,
        member: &mut cn::SceneTeamAvatarProbe,
        skill: u32,
        sequence: u32,
        now: u64,
        full: bool,
    ) -> Cast {
        if member
            .avatar_info
            .as_ref()
            .is_some_and(|info| astralia_combat::profile::special_energy(info.avatar_id).is_some())
            && !self.first_invocation(member.avatar_entity, None, skill, sequence)
        {
            return Cast::Duplicate;
        }
        self.skill_succeeded(member, skill, now, full)
    }

    pub fn skill_succeeded(
        &mut self,
        member: &mut cn::SceneTeamAvatarProbe,
        skill: u32,
        now: u64,
        full: bool,
    ) -> Cast {
        use astralia_protocol::resource::{legend_actions::LegendActions, stamina};
        if member.current
            && let Some(info) = member.avatar_info.as_ref()
            && let Some(cast) = stamina_cast(info.avatar_id, skill)
        {
            let lookup = |key: &str| {
                let base = skill_parameter(member, &cast.skill_specials, key)
                    .or_else(|| {
                        let rows = cast.skill_specials.get(skill.to_string())?.as_object()?;
                        if rows.len() != 1 {
                            return None;
                        }
                        rows.values().next()?[key].as_f64().map(|v| v as f32)
                    })
                    .or_else(|| cast.specials[key].as_f64().map(|v| v as f32));
                let delta = talent_parameter(member, &cast.talent_specials, key);
                match (base, delta) {
                    (Some(v), Some(d)) => Some(v + d),
                    _ => base.or(delta),
                }
            };
            let cost = LegendActions::property_value(&cast.ratio, &lookup)
                .zip(stamina::rules().and_then(|r| r.skill_costs.get(&skill)))
                .map(|(ratio, &base)| ratio * base as f32);
            match cost {
                Some(cost) if cost.is_finite() && cost > 0. => {
                    self.stamina_starts
                        .observe(now, skill, cost, (member.avatar_entity, 0), None, true)
                }
                Some(0.) => {}
                _ => (),
            }
        } else if member.current {
            self.stamina_skill_start(member, skill, now);
        }
        self.cast_with_confirmation(member, skill, now, full, true)
    }

    fn cast_with_confirmation(
        &mut self,
        member: &mut cn::SceneTeamAvatarProbe,
        skill: u32,
        now: u64,
        full: bool,
        succeeded: bool,
    ) -> Cast {
        let Some(info) = member.avatar_info.as_ref() else {
            return Cast::Other;
        };
        let Some(definition) = avatar_definition(member) else {
            return Cast::Other;
        };
        let key = (member.avatar_guid, info.skill_depot);
        if definition.skill_ids.as_slice().get(1) == Some(&skill) {
            if energy_key(member).is_some() {
                self.native_burst_start.remove(&key);
                let due = now.saturating_add(CAST_SETTLE_MS);
                self.pending_gauge
                    .entry(key)
                    .and_modify(|at| *at = (*at).max(due))
                    .or_insert(due);
            }
            static HITS: OnceLock<Vec<serde_json::Value>> = OnceLock::new();
            let rows = HITS.get_or_init(|| {
                astralia_protocol::resource::catalogs::read_profile_resource_file("energy-particle-hits.json")
                    .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                    .unwrap_or_default()
            });
            if let Some(rule) = rows
                .iter()
                .find(|r| r["avatar"].as_u64() == Some(u64::from(info.avatar_id)))
                && let Some(item) = rule["item"].as_u64().and_then(|x| u32::try_from(x).ok())
                && let Some(gadget) = routes().values().find(|r| r.drop.item == item).map(|r| r.drop.gadget)
            {
                let spec = DropSpec {
                    item,
                    gadget,
                    count: rule["count"].as_u64().unwrap() as u32,
                };
                self.skill_particles.insert(
                    member.avatar_entity,
                    (
                        spec,
                        now,
                        false,
                        astralia_protocol::resource::ability_hash(rule["ability"].as_str().unwrap()),
                    ),
                );
            }
        }
        let special = astralia_protocol::resource::catalogs::special_energy::definition(info.avatar_id)
            .filter(|definition| definition.skill == skill);
        let elemental = elemental_cost(definition.skill_depot, skill).zip(energy_key(member));
        let (cost, current) = if let Some((cost, (_, maximum))) = elemental {
            let current = if full {
                maximum
            } else {
                self.current.get(&key).copied().unwrap_or_default().min(maximum)
            };
            (cost, current)
        } else if let Some(energy) = special {
            (energy.minimum, self.special_current(member.avatar_guid, info.avatar_id))
        } else {
            return Cast::Other;
        };
        if self
            .burst_started
            .get(&key)
            .is_some_and(|&started| now.saturating_sub(started) < CAST_SETTLE_MS || current < cost)
        {
            return Cast::Duplicate;
        }
        if current < cost {
            if elemental.is_some() {
                self.pending_gauge.insert(key, now.saturating_add(CAST_SETTLE_MS));
            }
            return Cast::InsufficientEnergy;
        }
        let confirmed = (succeeded
            && special.is_none()
            && elemental.is_some()
            && cost.is_finite()
            && cost > 0.
            && Self::is_unambiguous_burst(member, skill))
            || self
                .native_burst_start
                .get(&key)
                .is_some_and(|(start, at)| start.matches(skill) && now.saturating_sub(*at) <= CAST_SETTLE_MS);
        if !confirmed {
            let deadline = now.saturating_add(BURST_START_WAIT_MS);
            self.awaiting_burst.insert(key, (skill, deadline));
            if elemental.is_some() {
                self.pending_gauge
                    .entry(key)
                    .or_insert(now.saturating_add(CAST_SETTLE_MS));
            }
            return Cast::AwaitingBurstStart;
        }
        self.awaiting_burst.remove(&key);
        self.native_burst_start.remove(&key);
        self.burst_started.insert(key, now);
        if wears_exile(member) {
            self.exile_bursts.push((member.avatar_guid, now));
        }
        if elemental.is_some() {
            self.pending_gauge.insert(key, now.saturating_add(CAST_SETTLE_MS));
            if !full {
                self.current.insert(key, current - cost);
            }
            self.overlay(member, full);
        }
        Cast::Burst
    }

    pub fn gauge_pending(&self, member: &cn::SceneTeamAvatarProbe) -> bool {
        member
            .avatar_info
            .as_ref()
            .is_some_and(|info| self.pending_gauge.contains_key(&(member.avatar_guid, info.skill_depot)))
    }

    pub fn is_unambiguous_burst(member: &cn::SceneTeamAvatarProbe, skill: u32) -> bool {
        avatar_definition(member).is_some_and(|definition| {
            definition.is_primary_burst(skill) && definition.skill_ids.as_slice().get(1) != Some(&skill)
        })
    }

    pub fn confirm_burst(
        &mut self,
        member: &mut cn::SceneTeamAvatarProbe,
        command: &astralia_core::domain::Command,
        now: u64,
        full: bool,
    ) -> Option<u32> {
        let astralia_core::domain::Command::AvatarModifier {
            ability,
            action: 0,
            parent_hash,
            config: Some(config),
            ..
        } = command
        else {
            return None;
        };
        let info = member.avatar_info.as_ref()?;
        let definition = avatar_definition(member)?;
        let parent = parent_hash
            .filter(|hash| *hash != astralia_protocol::resource::ability_hash("Default"))
            .or_else(|| {
                member
                    .control
                    .as_ref()?
                    .embryos
                    .iter()
                    .find(|entry| entry.id == *ability)
                    .map(|entry| entry.name_hash)
            })
            .or_else(|| {
                let index = ability.checked_sub(1)? as usize;
                definition.ability_hashes.as_slice().get(index).copied()
            })
            .or_else(|| self.bindings.get(&(member.avatar_entity, *ability)).copied())?;
        let state = (parent, *config);
        let invulnerable = burst_animation_parent(state.0)
            && astralia_protocol::resource::catalogs::invulnerability::is_invulnerable(state.0, state.1);
        let dynamic_anim = dynamic_burst_animation().is_some_and(|d| d.modifiers.binary_search(&state).is_ok());
        if !invulnerable && !dynamic_anim {
            return None;
        }
        let key = (member.avatar_guid, info.skill_depot);
        self.finish_burst(member, key, BurstStart::Animation, now, full)
    }

    pub fn confirm_burst_gadget(
        &mut self,
        member: &mut cn::SceneTeamAvatarProbe,
        gadget: u32,
        now: u64,
        full: bool,
    ) -> Option<u32> {
        let depot = avatar_definition(member)?.skill_depot;
        let key = (member.avatar_guid, member.avatar_info.as_ref()?.skill_depot);
        if !burst_gadgets()
            .iter()
            .any(|&(skill, resource)| resource == gadget && elemental_cost(depot, skill).is_some())
        {
            return None;
        }
        self.finish_burst(member, key, BurstStart::Gadget(gadget), now, full)
    }

    fn finish_burst(
        &mut self,
        member: &mut cn::SceneTeamAvatarProbe,
        key: (u64, u32),
        start: BurstStart,
        now: u64,
        full: bool,
    ) -> Option<u32> {
        if self
            .burst_started
            .get(&key)
            .is_some_and(|&committed| now.saturating_sub(committed) < BURST_START_WAIT_MS)
        {
            return None;
        }
        self.native_burst_start.insert(key, (start, now));
        let &(skill, deadline) = self.awaiting_burst.get(&key)?;
        if now > deadline || !start.matches(skill) {
            return None;
        }
        (self.cast(member, skill, now, full) == Cast::Burst).then_some(skill)
    }

    pub fn settle_gauges(&mut self, team: &mut cn::SceneTeamBootstrap, now: u64, full: bool) -> Vec<EnergyUpdate> {
        let mut updates = Vec::new();
        for member in &mut team.avatars {
            let Some(info) = member.avatar_info.as_ref() else {
                continue;
            };
            let key = (member.avatar_guid, info.skill_depot);
            if !self.pending_gauge.get(&key).is_some_and(|&due| now >= due) {
                continue;
            }
            let Some((property, _)) = energy_key(member) else {
                continue;
            };
            self.overlay(member, full);
            let properties = member.avatar_info.as_ref().unwrap().fight_properties.clone();
            updates.push(EnergyUpdate {
                guid: member.avatar_guid,
                entity: member.avatar_entity,
                current: properties[&property],
                property,
                properties,
            });
        }
        self.pending_gauge.retain(|_, due| *due > now);
        self.awaiting_burst.retain(|_, (_, due)| *due > now);
        self.native_burst_start
            .retain(|_, (_, at)| now.saturating_sub(*at) <= CAST_SETTLE_MS);
        updates
    }

    pub fn tick_exile(&mut self, team: &mut cn::SceneTeamBootstrap, now: u64, full: bool) -> Vec<EnergyUpdate> {
        use astralia_combat::{artifact::exile, core::EntityId};
        let time = |millis: u64| CombatTime(millis.saturating_mul(1000));
        let mut changes = BTreeMap::new();
        let bursts = std::mem::take(&mut self.exile_bursts);
        static PARAMS: OnceLock<exile::FourPieceParams> = OnceLock::new();
        let params = PARAMS.get_or_init(|| exile::FourPieceParams {
            energy_per_tick: CombatFloat::new(exile::four_piece_energy_per_tick()).unwrap(),
            buff_duration: CombatFloat::new(exile::four_piece_duration_secs()).unwrap(),
            tick_interval: CombatFloat::new(exile::tick_interval_secs()).unwrap(),
        });
        for (at, holder) in bursts
            .into_iter()
            .map(|(holder, at)| (at, Some(holder)))
            .chain([(now, None)])
        {
            for tick in self.exile.collect_due_ticks(time(at)).unwrap_or_default() {
                if full
                    || !team
                        .avatars
                        .iter()
                        .any(|member| member.avatar_guid == tick.source.0 && wears_exile(member))
                {
                    continue;
                }
                let Some(member) = team
                    .avatars
                    .iter_mut()
                    .find(|member| member.avatar_guid == tick.recipient.0)
                else {
                    continue;
                };
                let Some((property, maximum)) = energy_key(member) else {
                    continue;
                };
                let info = member.avatar_info.as_ref().unwrap();
                let key = (member.avatar_guid, info.skill_depot);
                let previous = self.current.get(&key).copied().unwrap_or(0.);
                let current = (previous + tick.amount.get() as f32).min(maximum);
                if current <= previous {
                    continue;
                }
                self.current.insert(key, current);
                self.overlay(member, full);
                if !self.gauge_pending(member) {
                    changes.insert(
                        member.avatar_guid,
                        EnergyUpdate {
                            guid: member.avatar_guid,
                            entity: member.avatar_entity,
                            property,
                            current,
                            properties: member.avatar_info.as_ref().unwrap().fight_properties.clone(),
                        },
                    );
                }
            }
            if let Some(holder) = holder {
                let recipients: Vec<_> = team
                    .avatars
                    .iter()
                    .filter(|member| energy_key(member).is_some())
                    .map(|member| EntityId(member.avatar_guid))
                    .collect();
                let _ = self.exile.on_burst_use(params, EntityId(holder), time(at), &recipients);
            }
        }
        changes.into_values().collect()
    }

    pub fn tick_barbara(
        &mut self,
        team: &mut cn::SceneTeamBootstrap,
        now: std::time::Instant,
        full: bool,
    ) -> Option<EnergyUpdate> {
        use astralia_combat::character::barbara;
        let Some(member) = team.avatars.iter_mut().find(|member| {
            member.avatar_info.as_ref().is_some_and(|info| {
                info.avatar_id == barbara::avatar_id() && info.talents.contains(&barbara::constellation_ids()[0])
            })
        }) else {
            self.barbara_regen_at = None;
            return None;
        };
        let interval = barbara::constellation1_interval_secs() as u64;
        let last = self.barbara_regen_at.get_or_insert(now);
        let ticks = now.saturating_duration_since(*last).as_secs() / interval;
        if ticks == 0 {
            return None;
        }
        *last += std::time::Duration::from_secs(ticks * interval);
        if full {
            return None;
        }
        let (property, maximum) = energy_key(member)?;
        let depot = member.avatar_info.as_ref()?.skill_depot;
        let current = self.current.entry((member.avatar_guid, depot)).or_default();
        let next = (*current + ticks as f32 * barbara::constellation1_energy_per_tick() as f32).min(maximum);
        if next == *current {
            return None;
        }
        *current = next;
        self.overlay(member, full);
        Some(EnergyUpdate {
            guid: member.avatar_guid,
            entity: member.avatar_entity,
            current: next,
            property,
            properties: member.avatar_info.as_ref()?.fight_properties.clone(),
        })
    }

    pub fn favonius_hit(
        &mut self,
        member: &cn::SceneTeamAvatarProbe,
        target: u32,
        hit_token: Option<u32>,
        now: u64,
    ) -> Option<DropSpec> {
        let weapon = member.scene_avatar.as_ref()?.weapon.as_ref()?;
        if !member.current {
            return None;
        }
        let table = astralia_world::runtime::combat_authority::reference_equipment_parameters()?;
        let (ability, params) = weapon.affixes.iter().find_map(|(&affix, &level)| {
            let row = table.affix(affix, u8::try_from(level).ok()?).ok()?;
            favonius_sword::resolve_particle_passive(row).ok()
        })?;
        let hash = astralia_protocol::resource::ability_hash(ability);
        let mut drop = routes().get(&(hash, 0))?.drop;
        let mut rng = CombatRng::seeded(
            now ^ weapon.guid.rotate_left(17)
                ^ (u64::from(target) << 32)
                ^ u64::from(hit_token.unwrap_or_default()),
        );
        let state = self.favonius.entry(weapon.guid).or_default();
        if let ProcOutcome::Procced { particles, .. } = state
            .on_crit_hit(&params, CombatTime(now.saturating_mul(1000)), true, &mut rng)
            .ok()?
        {
            drop.count = u32::from(particles);
            return Some(drop);
        }
        None
    }

    pub fn native_action(
        &mut self,
        entry: &cn::native_abilities::Entry,
        team: Option<&cn::SceneTeamBootstrap>,
        packet_sequence: u32,
        now: u64,
    ) -> Option<DropSpec> {
        self.observe_binding(entry);
        let (id, local, source) = entry.particle_action()?;
        let modifier = entry.modifier_instance();
        let candidates = self.ability_candidates_with_modifier(team, entry.entity, source, id, modifier);
        let hash = candidates
            .iter()
            .copied()
            .find(|&hash| routes().contains_key(&(hash, local)))
            .or_else(|| {
                if entry.argument != 57 {
                    return None;
                }
                candidates
                    .iter()
                    .copied()
                    .find(|&hash| routes().contains_key(&(hash, 0)))
            });
        let Some(hash) = hash else {
            return None;
        };
        if crit_particle_abilities().contains(&hash) {
            return None;
        }
        let resonance = hash == astralia_protocol::resource::ability_hash("TeamResonance_Electric_Lv2");
        if entry.entity == cn::LOCAL_TEAM_ENTITY && !resonance {
            return None;
        }
        let exact = routes().get(&(hash, local)).copied();
        let via_fallback = exact.is_none();
        let route = exact.or_else(|| {
            (entry.argument == 57)
                .then(|| routes().get(&(hash, 0)).copied())
                .flatten()
        })?;
        let spec = route.drop;
        let owner = if self.skill_particles.contains_key(&entry.entity) {
            entry.entity
        } else {
            source
        };
        if let Some((_, at, used, parent)) = self.skill_particles.get_mut(&owner) {
            if *parent == hash && now.saturating_sub(*at) <= 2500 {
                if *used {
                    return None;
                }
                *used = true;
            }
        }
        if !self.first_invocation(entry.entity, Some(id), local, packet_sequence) {
            return None;
        }
        if resonance {
            let drop = self.electro_resonance(team, now)?;
            return Some(drop);
        }
        if !via_fallback && let Some((origin, duration)) = route.unique_add {
            self.unique_particle_adds.retain(|_, (until, _)| *until > now);
            let key = (entry.entity, hash, origin);
            if self.unique_particle_adds.contains_key(&key) {
                return None;
            }
            self.unique_particle_adds
                .insert(key, (now.saturating_add(duration), modifier));
        }
        Some(spec)
    }

    pub fn native_modifier(&mut self, entry: &cn::native_abilities::Entry, team: Option<&cn::SceneTeamBootstrap>) {
        self.observe_binding(entry);
        let Some(cn::native_abilities::EnergyModifierEvent {
            added,
            parent,
            config,
            instance,
            ability,
            source,
        }) = entry.energy_modifier()
        else {
            return;
        };
        if !added {
            if instance != 0 {
                self.active_modifiers.remove(&(entry.entity, instance));
                self.stamina_starts.detach((entry.entity, instance));
                self.unique_particle_adds
                    .retain(|&(entity, _, _), (_, owner)| entity != entry.entity || *owner != instance);
            }
            let is_other = |&(entity, hash, active_config, active): &ModifierKey| {
                entity != entry.entity
                    || active != instance
                    || (instance == 0
                        && active_config
                            != energy_modifiers().get(&(hash, config)).map_or(config, |row| row.config))
                    || parent.is_some_and(|parent| parent != hash)
            };
            self.recharge_modifiers.retain(|key, _| is_other(key));
            return;
        }
        let candidates = self.ability_candidates_with_modifier(team, entry.entity, source, ability, 0);
        let resolved_parent = parent.or_else(|| candidates.first().copied());
        if instance != 0
            && let Some(hash) = resolved_parent
        {
            if self.active_modifiers.len() >= 4096
                && !self.active_modifiers.contains_key(&(entry.entity, instance))
            {
                self.active_modifiers.clear();
                self.stamina_starts.paid.clear();
                for activation in &mut self.stamina_starts.pending {
                    activation.source = None;
                }
            }
            self.active_modifiers
                .insert((entry.entity, instance), (hash, source, config));
        }
        let recharge = |hash| {
            energy_modifiers()
                .get(&(hash, config))
                .is_some_and(|row| !row.recharge.is_empty())
        };
        if let Some(hash) = parent.or_else(|| candidates.into_iter().find(|&hash| recharge(hash)))
            && let Some(row) = energy_modifiers().get(&(hash, config))
            && !row.recharge.is_empty()
        {
            let key = (entry.entity, hash, row.config, instance);
            if self.recharge_modifiers.len() < 4096 || self.recharge_modifiers.contains_key(&key) {
                self.recharge_modifiers.insert(key, (source, ability));
            }
        }
    }

    pub(super) fn report_stamina_cost(&mut self, now: u64, skill: u32) -> bool {
        self.stamina_starts.report(now, skill)
    }

    pub(super) fn due_stamina_costs(&mut self, now: u64, entity_id: u32) -> Vec<astralia_core::domain::Command> {
        let mut commands = Vec::new();
        while self.stamina_starts.pending.front().is_some_and(|p| p.due <= now) {
            if let Some(StaminaActivation {
                skill,
                cost,
                source,
                minimum,
                ..
            }) = self.stamina_starts.pending.pop_front()
            {
                if let Some(key) = source.filter(|id| self.active_modifiers.contains_key(id)) {
                    self.stamina_starts.paid.push_back((key, skill));
                }
                commands.push(astralia_core::domain::Command::SkillStaminaSpent {
                    entity_id,
                    skill,
                    cost,
                    computed: true,
                    minimum,
                });
            }
        }
        commands
    }

    fn stamina_parameter(
        &self,
        owner: &cn::SceneTeamAvatarProbe,
        row: &EnergyModifier,
        entity: u32,
        source: u32,
        ability: Option<u32>,
        key: &str,
    ) -> Option<f32> {
        use astralia_protocol::resource::ability_hash;
        let hash = ability_hash(&row.ability);
        let name = ability_hash(key);
        weapon_parameter(owner, hash, key)
            .or_else(|| self.parameters.get(&(owner.avatar_entity, ability?, name)).copied())
            .or_else(|| {
                [entity, owner.avatar_entity, source, cn::LOCAL_TEAM_ENTITY]
                    .iter()
                    .find_map(|e| self.entity_globals.get(&(*e, name)).copied())
            })
            .or_else(|| {
                let base = skill_parameter(owner, &row.skill_specials, key).or_else(|| {
                    let mut values = row
                        .skill_specials
                        .as_object()
                        .into_iter()
                        .flat_map(|o| o.values())
                        .filter_map(|levels| levels.as_object())
                        .flat_map(|o| o.values())
                        .filter_map(|v| v[key].as_f64());
                    if let Some(value) = values.next() {
                        if values.all(|x| x == value) {
                            return Some(value as f32);
                        }
                        return None;
                    }
                    row.specials[key].as_f64().map(|v| v as f32)
                });
                let delta = talent_parameter(owner, &row.talent_specials, key);
                match (base, delta) {
                    (Some(v), Some(d)) => Some(v + d),
                    _ => base.or(delta),
                }
            })
    }

    fn stamina_start_costs(
        &self,
        row: &EnergyModifier,
        avatar: u32,
        entity: u32,
        requested: Option<u32>,
        lookup: impl Fn(&str) -> Option<f32>,
    ) -> Vec<(u32, f32, Option<f32>)> {
        use astralia_protocol::resource::{ability_hash, legend_actions::LegendActions, stamina};
        let (Some(starts), Some(rules)) = (row.stamina["starts"].as_array(), stamina::rules()) else {
            return vec![];
        };
        let _config = row.source_config.unwrap_or(row.config);
        let mut costs = Vec::new();
        'start: for action in starts {
            let Some(skill) = action["skill"].as_u64().and_then(|n| u32::try_from(n).ok()) else {
                continue;
            };
            if requested.is_some_and(|id| id != skill) {
                continue;
            }
            let mut minimum: Option<f32> = None;
            for gate in action["predicates"].as_array().into_iter().flatten() {
                let resolve = |expr: &serde_json::Value| {
                    LegendActions::property_value(expr, &lookup).filter(|v| v.is_finite())
                };
                match gate["$type"].as_str() {
                    Some("ByTargetGlobalValue")
                        if gate.get("target").is_none_or(|v| v == "Target" || v == "Self")
                            && gate
                                .get("compareType")
                                .is_none_or(|v| v == "Equal" || v == "NoneOrEqual") =>
                    {
                        let Some(key) = gate["key"].as_str() else {
                            continue 'start;
                        };
                        let Some(expected) = gate.get("value").map_or(Some(0.), resolve) else {
                            continue 'start;
                        };
                        let actual = self
                            .entity_globals
                            .get(&(entity, ability_hash(key)))
                            .copied()
                            .or_else(|| {
                                stamina_actions()?
                                    .initial_flags
                                    .get(&avatar)?
                                    .get(key)
                                    .copied()
                                    .flatten()
                            })
                            .or_else(|| (gate["compareType"] == "NoneOrEqual").then_some(0.));
                        if actual.is_none_or(|v| (v - expected).abs() > f32::EPSILON) {
                            continue 'start;
                        }
                    }
                    Some("ByLocalAvatarStamina") if gate["logic"] == "GreaterOrEqual" => {
                        let Some(limit) = resolve(&gate["stamina"]) else {
                            continue 'start;
                        };
                        minimum = Some(minimum.map_or(limit, |n| n.max(limit)));
                    }
                    _ => continue 'start,
                }
            }
            let amount = rules
                .skill_costs
                .get(&skill)
                .zip(LegendActions::property_value(&action["ratio"], &lookup))
                .map(|(&base, ratio)| base as f32 * ratio);
            match amount {
                Some(cost) if cost.is_finite() && cost > 0. => costs.push((skill, cost, minimum)),
                Some(0.) => {}
                _ => (),
            }
        }
        costs
    }

    fn stamina_skill_start(&mut self, member: &cn::SceneTeamAvatarProbe, skill: u32, now: u64) {
        let Some(info) = member.avatar_info.as_ref() else {
            return;
        };
        let avatar = info.avatar_id;
        let entity = member.avatar_entity;
        let Some(rows) = stamina_skills().get(&(avatar, skill)) else {
            return;
        };
        let mut ranked = Vec::new();
        for row in rows {
            let hash = astralia_protocol::resource::ability_hash(&row.ability);
            let ability = member
                .control
                .as_ref()
                .and_then(|c| c.embryos.iter().find(|e| e.name_hash == hash).map(|e| e.id));
            let equipped = info
                .skill_levels
                .keys()
                .any(|id| row.skill_specials.get(id.to_string()).is_some());
            ranked.push(((equipped, ability.is_some()), row, ability));
        }
        let best = ranked.iter().map(|r| r.0).max();
        let mut results = ranked
            .into_iter()
            .filter(|r| Some(r.0) == best)
            .map(|(_, row, ability)| {
                self.stamina_start_costs(row, avatar, entity, Some(skill), |key| {
                    self.stamina_parameter(member, row, entity, entity, ability, key)
                })
            });
        let Some(costs) = results.next() else { return };
        if results.any(|other| other != costs) {
            return;
        }
        for (id, cost, minimum) in costs {
            self.stamina_starts.observe(now, id, cost, (entity, 0), minimum, true);
        }
    }

    pub(super) fn stamina_effect(
        &mut self,
        entry: &cn::native_abilities::Entry,
        team: &cn::SceneTeamBootstrap,
        now: u64,
    ) -> Option<astralia_core::domain::Command> {
        use astralia_protocol::resource::{ability_hash, legend_actions::LegendActions, stamina};
        let change = entry.energy_modifier()?;
        let shared = entry.is_client_team_entry(cn::LOCAL_TEAM_ENTITY);
        let member = team.avatars.iter().find(|m| {
            (shared && m.current)
                || m.avatar_entity == entry.entity
                || (entry.entity != 0 && m.weapon_entity == entry.entity)
        })?;
        let avatar = member.avatar_info.as_ref()?.avatar_id;
        let previous =
            self.active_modifiers
                .get(&(entry.entity, change.instance))
                .filter(|&&(parent, _, config)| {
                    !change.added || (change.config == config && change.parent.is_none_or(|hash| hash == parent))
                });
        let config = if change.added {
            change.config
        } else {
            previous.map_or(change.config, |v| v.2)
        };
        let parent = change
            .parent
            .or_else(|| previous.filter(|_| !change.added).map(|v| v.0));
        let candidates = parent.map(|h| vec![h]).unwrap_or_else(|| {
            self.ability_candidates_with_modifier(Some(team), entry.entity, change.source, change.ability, 0)
        });
        static INDEX: OnceLock<BTreeMap<(u32, u32), &'static EnergyModifier>> = OnceLock::new();
        let rows = INDEX.get_or_init(|| {
            energy_modifiers()
                .values()
                .filter(|r| !r.stamina.is_null())
                .map(|row| {
                    (
                        (ability_hash(&row.ability), row.source_config.unwrap_or(row.config)),
                        row,
                    )
                })
                .collect()
        });
        let transition = if change.added {
            previous.is_none()
        } else {
            previous.is_some_and(|&(hash, _, _)| parent == Some(hash))
        };
        if member.current && transition && !shared && entry.entity == member.avatar_entity {
            static SIBLINGS: OnceLock<BTreeMap<(u32, u32, bool), Vec<&'static EnergyModifier>>> = OnceLock::new();
            let siblings = SIBLINGS.get_or_init(|| {
                let mut index = BTreeMap::<_, Vec<_>>::new();
                for (&(hash, _), &row) in rows {
                    for (key, added) in [("state_siblings", true), ("release_siblings", false)] {
                        for slot in row.stamina[key]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|id| id.as_u64().and_then(|v| u32::try_from(v).ok()))
                        {
                            index.entry((hash, slot, added)).or_default().push(row);
                        }
                    }
                }
                index
            });
            let mut starts = candidates
                .iter()
                .filter_map(|&hash| siblings.get(&(hash, config, change.added)))
                .flatten()
                .copied()
                .filter(|r| {
                    r.stamina["avatars"]
                        .as_array()
                        .is_some_and(|owners| owners.iter().any(|owner| owner == &avatar))
                });
            if let Some(start) = starts.next() {
                if starts.next().is_none() {
                    let costs = self.stamina_start_costs(start, avatar, entry.entity, None, |key| {
                        self.stamina_parameter(
                            member,
                            start,
                            entry.entity,
                            change.source,
                            Some(change.ability),
                            key,
                        )
                    });
                    for (skill, cost, minimum) in costs {
                        self.stamina_starts.observe_signal(
                            now,
                            skill,
                            cost,
                            (entry.entity, 0),
                            minimum,
                            StaminaSignal::Sibling(config),
                        );
                    }
                } else {
                }
            }
        }
        let mut matches = candidates
            .into_iter()
            .filter_map(|hash| rows.get(&(hash, config)).map(|row| (hash, *row)));
        let (_, row) = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        if world_managed_melody(&row.ability)
            || stamina::rules()?
                .innate_reductions
                .iter()
                .any(|r| r.ability == row.ability)
        {
            return None;
        }
        let party_ratio =
            |key: &str| {
                row.stamina[key].as_str().is_some_and(|special| {
                    astralia_world::runtime::combat_authority::reference_resonances().is_some_and(|table| {
                        table.rows.iter().flat_map(|r| &r.values).any(|v| {
                            v.ability == row.ability && v.special == special && v.stamina_property.is_some()
                        })
                    })
                })
            };
        if let Some(flags) = row.stamina["flags"].as_object() {
            for (name, value) in flags {
                let key = (entry.entity, ability_hash(name));
                if !change.added {
                    self.entity_globals.insert(key, 0.);
                } else if let Some(v) = value.as_f64().map(|n| n as f32).filter(|v| v.is_finite()) {
                    self.entity_globals.insert(key, v);
                }
            }
        }
        let mut flow = None;
        let ratios = if change.added {
            let owner = team
                .avatars
                .iter()
                .find(|m| {
                    m.avatar_entity == change.source || (change.source != 0 && m.weapon_entity == change.source)
                })
                .unwrap_or(member);
            let parameter = |energy: &Self, key: &str| {
                energy.stamina_parameter(owner, row, entry.entity, change.source, Some(change.ability), key)
            };
            let lookup = |key: &str| parameter(self, key);
            let ratio = |key: &str| match row.stamina.get(key) {
                Some(_) if party_ratio(key) => Some(0.),
                None => Some(0.),
                Some(expr) => LegendActions::property_value(expr, &lookup)
                    .filter(|v| v.is_finite())
                    .or_else(|| None),
            };
            let ratios = (ratio("Actor_CostStaminaRatio")?, ratio("Actor_RecoverStaminaRatio")?);
            if member.current && previous.is_none() && row.stamina.get("starts").is_some() {
                let costs = self.stamina_start_costs(row, avatar, entry.entity, None, lookup);
                for (skill, cost, minimum) in costs {
                    self.stamina_starts
                        .observe(now, skill, cost, (entry.entity, change.instance), minimum, false);
                }
            }
            let disable_recovery = row.stamina["disable_recovery"] == true;
            let remove_movement_cost = row.stamina["remove_movement_cost"] == true;
            if change.instance == 0 {
                if row.stamina.get("changes").is_none() {
                    return None;
                }
            }
            if previous.is_none()
                && (row.stamina.get("rates").is_some()
                    || row.stamina.get("changes").is_some()
                    || disable_recovery
                    || remove_movement_cost
                    || row.stamina.get("duration").is_some())
            {
                use astralia_core::domain::{StaminaChange, StaminaFlow};
                let lookup = |key: &str| parameter(self, key);
                let resolve = |expr: &serde_json::Value| {
                    LegendActions::property_value(expr, &lookup)
                        .filter(|v| v.is_finite())
                        .or_else(|| None)
                };
                let duration = |expr: &serde_json::Value| {
                    std::time::Duration::try_from_secs_f32(resolve(expr)?)
                        .ok()
                        .filter(|d| !d.is_zero())
                };
                let mut data = StaminaFlow {
                    disable_recovery,
                    remove_movement_cost,
                    ..Default::default()
                };
                if let Some(expr) = row.stamina.get("duration") {
                    data.duration = duration(expr);
                }
                for rate in row.stamina["rates"].as_array().into_iter().flatten() {
                    let term = |key: &str| rate.get(key).map_or(Some(0.), resolve);
                    if let (Some(points), Some(fraction)) = (term("costStaminaDelta"), term("costStaminaRatio")) {
                        data.points_per_second += points;
                        data.max_ratio_per_second += fraction;
                    }
                }
                for change in row.stamina["changes"].as_array().into_iter().flatten() {
                    if let Some(condition) = change.get("global") {
                        let Some(key) = condition["key"].as_str() else {
                            continue;
                        };
                        if let Some(value) = self.entity_globals.get(&(entry.entity, ability_hash(key))) {
                            let Some(expected) = condition.get("value").map_or(Some(0.), resolve) else {
                                continue;
                            };
                            if *value != expected {
                                continue;
                            }
                        }
                    }
                    let Some(points) = resolve(&change["amount"]) else {
                        continue;
                    };
                    let below = change.get("below").and_then(resolve);
                    let period = change.get("period").and_then(duration);
                    if (change.get("period").is_some() && period.is_none())
                        || (change.get("below").is_some() && below.is_none())
                    {
                        continue;
                    }
                    data.changes.push(StaminaChange {
                        excluded_states: change["excluded_states"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|state| state.as_str().map(str::to_owned))
                            .collect(),
                        points: if change["restore"] == true { points } else { -points },
                        below,
                        period,
                    });
                }
                if disable_recovery
                    || remove_movement_cost
                    || data.duration.is_some()
                    || !data.changes.is_empty()
                    || data.points_per_second != 0.
                    || data.max_ratio_per_second != 0.
                {
                    flow = Some(Box::new(data));
                }
            }
            if flow.is_none()
                && row.stamina.get("Actor_CostStaminaRatio").is_none()
                && row.stamina.get("Actor_RecoverStaminaRatio").is_none()
            {
                return None;
            }
            Some(ratios)
        } else {
            None
        };
        let instance = if change.instance == 0 {
            0
        } else {
            (u64::from(entry.entity) << 32) | u64::from(change.instance)
        };
        Some(astralia_core::domain::Command::StaminaEffect {
            avatar: (!shared).then_some(avatar),
            instance,
            ratios,
            flow,
        })
    }

    pub fn native_modifier_with_effects(
        &mut self,
        entry: &cn::native_abilities::Entry,
        team: Option<&mut cn::SceneTeamBootstrap>,
        now: u64,
        full: bool,
    ) -> Vec<EnergyUpdate> {
        self.observe_binding(entry);
        let Some(cn::native_abilities::EnergyModifierEvent {
            added,
            parent,
            config,
            instance,
            ability,
            source,
        }) = entry.energy_modifier()
        else {
            return Vec::new();
        };
        let previous = (!added && instance != 0)
            .then(|| self.active_modifiers.get(&(entry.entity, instance)).copied())
            .flatten();
        {
            let team_ref = team.as_deref();
            self.native_modifier(entry, team_ref);
        }
        let Some(team) = team else {
            return Vec::new();
        };
        let (hash, eff_source, eff_config) = if added {
            let hash = parent
                .or_else(|| {
                    (instance != 0)
                        .then(|| self.active_modifiers.get(&(entry.entity, instance)).map(|&(h, _, _)| h))
                        .flatten()
                })
                .or_else(|| {
                    self.ability_candidates_with_modifier(Some(team), entry.entity, source, ability, 0)
                        .into_iter()
                        .find(|&h| {
                            energy_modifiers()
                                .get(&(h, config))
                                .is_some_and(|r| !r.on_added_effects.is_empty() || !r.periodic_effects.is_empty())
                        })
                });
            let Some(hash) = hash else {
                return Vec::new();
            };
            (hash, source, config)
        } else {
            let hash = parent.or_else(|| previous.map(|(h, _, _)| h)).or_else(|| {
                self.ability_candidates_with_modifier(Some(team), entry.entity, source, ability, 0)
                    .into_iter()
                    .find(|&h| {
                        energy_modifiers()
                            .get(&(h, config))
                            .is_some_and(|r| !r.on_removed_effects.is_empty() || !r.periodic_effects.is_empty())
                    })
            });
            let Some(hash) = hash else {
                return Vec::new();
            };
            let eff_source = if source != 0 {
                source
            } else {
                previous.map_or(0, |(_, s, _)| s)
            };
            let eff_config = previous.map_or(config, |(_, _, c)| c);
            (hash, eff_source, eff_config)
        };
        if !added {
            self.active_periodic.retain(|&(ent, h, inst, _), _| {
                !(ent == entry.entity && h == hash && (instance == 0 || inst == instance))
            });
        }
        let Some(row) = energy_modifiers().get(&(hash, eff_config)) else {
            return Vec::new();
        };
        let owner = if eff_source != 0 { eff_source } else { entry.entity };
        if added
            && !row.periodic_effects.is_empty()
            && row.ability != astralia_combat::artifact::exile::passive_4pc_open_config()
            && !row.ability.starts_with("Relic_Exile")
        {
            let resolved_owner = self.gadget_owners.get(&owner).copied().unwrap_or(owner);
            let owner_member = team.avatars.iter().find(|member| {
                member.avatar_entity == resolved_owner
                    || member.weapon_entity == resolved_owner
                    || member.avatar_entity == owner
                    || member.weapon_entity == owner
            });
            let lookup = |name: &str| {
                let name_hash = astralia_protocol::resource::ability_hash(name);
                owner_member
                    .and_then(|member| weapon_parameter(member, hash, name))
                    .or_else(|| {
                        owner_member.and_then(|member| talent_parameter(member, &row.talent_specials, name))
                    })
                    .or_else(|| owner_member.and_then(|member| skill_parameter(member, &row.skill_specials, name)))
                    .or_else(|| self.parameters.get(&(owner, ability, name_hash)).copied())
                    .or_else(|| self.parameters.get(&(resolved_owner, ability, name_hash)).copied())
                    .or_else(|| self.entity_globals.get(&(owner, name_hash)).copied())
                    .or_else(|| row.specials[name].as_f64().map(|v| v as f32))
            };
            for (idx, p) in row.periodic_effects.iter().enumerate() {
                let period_secs = p
                    .get("period")
                    .and_then(|v| {
                        astralia_protocol::resource::legend_actions::LegendActions::property_value(v, &lookup)
                    })
                    .unwrap_or(0.0);
                if !(period_secs.is_finite() && period_secs >= 0.1 && period_secs <= 120.0) {
                    continue;
                }
                let period_ms = (period_secs * 1000.0).round() as u64;
                let duration_secs = p
                    .get("duration")
                    .and_then(|v| {
                        astralia_protocol::resource::legend_actions::LegendActions::property_value(v, &lookup)
                    })
                    .filter(|d| d.is_finite() && *d > 0.0 && *d <= 600.0);
                let expires_ms = duration_secs.map_or(now.saturating_add(30_000), |d| {
                    now.saturating_add((d * 1000.0).round() as u64).saturating_add(150)
                });
                let action = if p["kind"].as_str() == Some("revive_mixin") {
                    serde_json::json!({
                        "$type": "ReviveElemEnergy",
                        "target": p["target"].as_str().unwrap_or("Self"),
                        "value": p["baseEnergy"],
                        "ratio": 0.0,
                    })
                } else {
                    p["action"].clone()
                };
                if self.active_periodic.len() < 256 {
                    self.active_periodic.insert(
                        (entry.entity, hash, instance, idx),
                        PeriodicEnergyEntry {
                            ability: row.ability.clone(),
                            hash,
                            owner,
                            entry_entity: entry.entity,
                            ability_id: ability,
                            config: row.config,
                            period_ms,
                            next_tick_ms: now.saturating_add(period_ms),
                            expires_ms,
                            action,
                        },
                    );
                }
            }
        }
        let effects = if added {
            &row.on_added_effects
        } else {
            &row.on_removed_effects
        };
        if effects.is_empty() {
            return Vec::new();
        }
        let mut all_updates = Vec::new();
        for (index, action) in effects.iter().enumerate() {
            let dedup_key = (entry.entity, hash, instance, added, index);
            if instance != 0 && self.modifier_effects_fired.contains(&dedup_key) {
                continue;
            }
            let (updates, processed) = self.apply_revive_action(
                action,
                &row.specials,
                &row.talent_specials,
                &row.skill_specials,
                &row.ability,
                hash,
                owner,
                entry.entity,
                ability,
                eff_config,
                team,
                now,
                full,
            );
            if processed && instance != 0 {
                self.remember_modifier_effect(dedup_key);
            }
            all_updates.extend(updates);
        }
        all_updates
    }

    pub fn tick_periodic_energy(
        &mut self,
        team: &mut cn::SceneTeamBootstrap,
        now: u64,
        full: bool,
    ) -> Vec<EnergyUpdate> {
        if self.active_periodic.is_empty() {
            return Vec::new();
        }
        self.active_periodic.retain(|_, entry| now <= entry.expires_ms);
        let due_keys: Vec<_> = self
            .active_periodic
            .iter()
            .filter(|(_, entry)| now >= entry.next_tick_ms)
            .map(|(&key, _)| key)
            .collect();
        if due_keys.is_empty() {
            return Vec::new();
        }
        let mut updates = Vec::new();
        for key in due_keys {
            let Some(mut entry) = self.active_periodic.remove(&key) else {
                continue;
            };
            let Some(row) = energy_modifiers().get(&(entry.hash, entry.config)) else {
                continue;
            };
            let mut ticks = 0u32;
            while now >= entry.next_tick_ms && entry.next_tick_ms <= entry.expires_ms && ticks < 8 {
                let (u, _) = self.apply_revive_action(
                    &entry.action,
                    &row.specials,
                    &row.talent_specials,
                    &row.skill_specials,
                    &entry.ability,
                    entry.hash,
                    entry.owner,
                    entry.entry_entity,
                    entry.ability_id,
                    entry.config,
                    team,
                    now,
                    full,
                );
                updates.extend(u);
                entry.next_tick_ms = entry.next_tick_ms.saturating_add(entry.period_ms);
                ticks += 1;
            }
            self.active_periodic.insert(key, entry);
        }
        updates
    }

    fn recharge_bonus(&self, member: &cn::SceneTeamAvatarProbe, teammates: &[cn::SceneTeamAvatarProbe]) -> f64 {
        self.recharge_modifiers
            .iter()
            .filter(|&(&(entity, _, _, _), _)| {
                entity == member.avatar_entity || (entity != 0 && entity == member.weapon_entity)
            })
            .filter_map(|(&(_, hash, config, _), &(source, ability))| {
                let row = energy_modifiers().get(&(hash, config))?;
                let equipped_owner = teammates
                    .iter()
                    .find(|owner| source == owner.avatar_entity || source == owner.weapon_entity)
                    .unwrap_or(member);
                let lookup = |name: &str| {
                    let name_hash = astralia_protocol::resource::ability_hash(name);
                    weapon_parameter(equipped_owner, hash, name)
                        .or_else(|| talent_parameter(equipped_owner, &row.talent_specials, name))
                        .or_else(|| self.parameters.get(&(source, ability, name_hash)).copied())
                        .or_else(|| {
                            self.parameters
                                .get(&(member.avatar_entity, ability, name_hash))
                                .copied()
                        })
                        .or_else(|| row.specials[name].as_f64().map(|value| value as f32))
                };
                Some(
                    row.recharge
                        .iter()
                        .filter_map(|expr| {
                            astralia_protocol::resource::legend_actions::LegendActions::property_value(
                                expr, &lookup,
                            )
                        })
                        .map(f64::from)
                        .sum::<f64>(),
                )
            })
            .sum()
    }

    pub fn electro_resonance(&mut self, team: Option<&cn::SceneTeamBootstrap>, now: u64) -> Option<DropSpec> {
        let team = team?;
        let eligible = team.avatars.iter().filter(|member| member.resonance_eligible());
        let electro = astralia_protocol::combat::wire()
            .energy
            .iter()
            .find_map(|&(element, _, current)| {
                (element == astralia_combat::core::Element::Electro).then_some(current)
            })?;
        if now < self.electro_resonance_ready_ms
            || eligible.clone().count() != 4
            || eligible
                .filter(|member| energy_key(member).is_some_and(|(key, _)| key == electro))
                .count()
                < 2
        {
            return None;
        }
        let hash = astralia_protocol::resource::ability_hash("TeamResonance_Electric_Lv2");
        let spec = routes().get(&(hash, 0))?.drop;
        self.electro_resonance_ready_ms = now.saturating_add(5000);
        Some(spec)
    }

    pub fn spawn(&mut self, spec: DropSpec, position: &cn::SceneVector, now: u64) -> cn::EntityAppearProbe {
        self.spawn_with_gain(spec, position, now, None)
    }

    pub fn spawn_field_drop(
        &mut self,
        spec: DropSpec,
        position: &cn::SceneVector,
        now: u64,
        native_element: &str,
        matching: u32,
        other: u32,
    ) -> Option<cn::EntityAppearProbe> {
        let element = match native_element {
            "neutral" => None,
            "pyro" => Some(Element::Pyro),
            "hydro" => Some(Element::Hydro),
            "dendro" => Some(Element::Dendro),
            "electro" => Some(Element::Electro),
            "cryo" => Some(Element::Cryo),
            "anemo" => Some(Element::Anemo),
            "geo" => Some(Element::Geo),
            _ => {
                return None;
            }
        };
        Some(self.spawn_with_gain(spec, position, now, Some((element, matching, other))))
    }

    pub(super) fn spawn_regional(
        &mut self,
        drop: &astralia_protocol::resource::world_placements::RegionalDrop,
        position: &cn::SceneVector,
        now: u64,
    ) -> cn::EntityAppearProbe {
        let spec = DropSpec {
            item: drop.item,
            gadget: drop.gadget,
            count: drop.count,
        };
        if self.particles.len().saturating_add(spec.count as usize) > 128 {
            return Default::default();
        }
        let result = self.spawn(spec, position, now);
        for entity in &result.entities {
            if let Some(p) = self.particles.get_mut(&entity.entity_id) {
                p.regional = Some(drop.gain.clone());
            }
        }
        result
    }

    pub(super) fn regional_gain(
        &self,
        request: &cn::world::ParticlePickRequest,
        position: &cn::SceneVector,
    ) -> Option<cn::profile_resources::SnezhnayaGaugePickup> {
        self.pickable(request, position)?.regional.clone()
    }

    pub(super) fn commit_regional(&mut self, entity: u32) {
        if self.particles.get(&entity).is_some_and(|p| p.regional.is_some()) {
            self.particles.remove(&entity);
        }
    }

    fn spawn_with_gain(
        &mut self,
        spec: DropSpec,
        position: &cn::SceneVector,
        now: u64,
        profile_gain: Option<(Option<Element>, u32, u32)>,
    ) -> cn::EntityAppearProbe {
        let mut entities = Vec::new();
        for index in 0..spec.count.min(128usize.saturating_sub(self.particles.len()) as u32) {
            self.serial = (self.serial + 1) & 0x000f_ffff;
            let entity = cn::entity_id(4, 0x0700_0000 | self.serial);
            let mut at = position.clone();
            at.axis_a += 0.25 * index as f32;
            self.particles.insert(
                entity,
                Particle {
                    spec,
                    regional: None,
                    profile_gain,
                    born_ms: now,
                    position: at.clone(),
                },
            );
            entities.push(cn::world::energy_particle(entity, spec.item, spec.gadget, at));
        }
        cn::EntityAppearProbe {
            vision: 12,
            param: 0,
            entities,
        }
    }

    pub fn expire(&mut self, now: u64) -> Vec<u32> {
        let mut expired = Vec::new();
        self.particles.retain(|entity, particle| {
            let keep = now.saturating_sub(particle.born_ms) < 15_000;
            if !keep {
                expired.push(*entity);
            }
            keep
        });
        expired
    }

    fn pickable(&self, request: &cn::world::ParticlePickRequest, position: &cn::SceneVector) -> Option<&Particle> {
        if !position.is_valid_position() {
            return None;
        }
        let particle = self.particles.get(&request.entity)?;
        let at = &particle.position;
        let distance = (at.axis_a - position.axis_a).powi(2)
            + (at.axis_b - position.axis_b).powi(2)
            + (at.axis_c - position.axis_c).powi(2);
        if request.operation != 0
            || (request.gadget != 0 && request.gadget != particle.spec.gadget)
            || distance > 400.
        {
            return None;
        }
        Some(particle)
    }

    pub fn pickup(
        &mut self,
        request: &cn::world::ParticlePickRequest,
        position: &cn::SceneVector,
        team: &mut cn::SceneTeamBootstrap,
        full: bool,
    ) -> Option<(bool, Vec<EnergyUpdate>)> {
        let particle = self.pickable(request, position)?;
        if particle.regional.is_some() {
            return None;
        }
        let item = particle.spec.item;
        let profile_gain = particle.profile_gain;
        let (kind, particle_element) = if let Some((element, _, _)) = profile_gain {
            (None, element)
        } else {
            let &(kind, element) = astralia_protocol::combat::wire().drops.get(&item)?;
            (Some(kind), element)
        };
        self.particles.remove(&request.entity);
        let party_size = team
            .avatars
            .len()
            .min(astralia_combat::profile::rules().values.party_capacity) as u8;
        let bonuses: Vec<_> = team
            .avatars
            .iter()
            .map(|member| self.recharge_bonus(member, &team.avatars))
            .collect();
        let mut updates = Vec::new();
        for (member, bonus) in team.avatars.iter_mut().zip(bonuses) {
            let Some((key, maximum)) = energy_key(member) else {
                continue;
            };
            let Some(receiver) = astralia_protocol::combat::wire()
                .energy
                .iter()
                .find_map(|&(element, _, current)| (key == current).then_some(element))
            else {
                continue;
            };
            let info = member.avatar_info.as_ref().unwrap();
            let field = if member.current || party_size == 1 {
                EnergyField::OnField
            } else {
                EnergyField::OffField { party_size }
            };
            let Ok(recharge) = CombatFloat::new(
                (f64::from(
                    *info
                        .fight_properties
                        .get(&astralia_protocol::values::FIGHT_CHARGE_EFFICIENCY)
                        .unwrap_or(&1.),
                ) + bonus)
                    .max(0.),
            ) else {
                continue;
            };
            let matched = EnergyMatch::classify(particle_element, receiver);
            let gain = if let Some((_, same, other)) = profile_gain {
                let amount = if matched == EnergyMatch::DifferentElement {
                    other
                } else {
                    same
                };
                scale_particle_gain(f64::from(amount), field, recharge)
            } else if let Some(kind) = kind {
                particle_gain(kind, matched, field, recharge)
            } else {
                continue;
            };
            let Ok(gain) = gain else {
                continue;
            };
            let current = self.current.entry((member.avatar_guid, info.skill_depot)).or_default();
            *current = if full {
                maximum
            } else {
                (*current + gain.get() as f32).min(maximum)
            };
            let current = *current;
            self.overlay(member, full);
            updates.push(EnergyUpdate {
                guid: member.avatar_guid,
                entity: member.avatar_entity,
                current,
                property: key,
                properties: member.avatar_info.as_ref().unwrap().fight_properties.clone(),
            });
        }
        Some((particle_element.is_some(), updates))
    }
}

fn crit_particle_abilities() -> &'static std::collections::BTreeSet<u32> {
    static ABILITIES: OnceLock<std::collections::BTreeSet<u32>> = OnceLock::new();
    ABILITIES.get_or_init(|| {
        astralia_world::runtime::combat_authority::reference_equipment_parameters()
            .into_iter()
            .flat_map(|table| &table.affixes)
            .filter_map(|row| favonius_sword::resolve_particle_passive(row).ok())
            .map(|(name, _)| astralia_protocol::resource::ability_hash(name))
            .collect()
    })
}

fn wears_exile(member: &cn::SceneTeamAvatarProbe) -> bool {
    use astralia_combat::artifact::exile;
    member.scene_avatar.as_ref().is_some_and(|avatar| {
        avatar
            .reliquaries
            .iter()
            .filter_map(|item| astralia_protocol::resource::catalogs::artifact_sets::piece_identity(item.item_id))
            .filter_map(|(set, slot)| (set == exile::set_id()).then_some(slot))
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            >= 4
    })
}
