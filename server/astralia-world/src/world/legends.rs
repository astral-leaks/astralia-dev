use crate::settings::current as runtime_rules;
mod native {
    use crate::settings::current as runtime_rules;
    use astralia_core::domain::{Event, SpawnedMonster};
    use astralia_core::{MAX_TRANSFORM_COMPONENT, Vec3};
    use astralia_protocol::resource::legend_actions::{NativeServerAction, catalog};
    use std::time::{Duration, Instant};

    pub(crate) struct MonsterMitigation {
        properties: std::collections::BTreeMap<String, f32>,
    }

    impl MonsterMitigation {
        pub(crate) fn defense(&self, base: f32) -> f32 {
            let rules = &astralia_combat::profile::rules().values;
            let ratio = self.properties.get("Actor_DefenceRatio").copied().unwrap_or_default();
            base * (1. + ratio.max(-(rules.defense_reduction_cap as f32)))
        }

        fn keys(element: astralia_combat::core::Element) -> (&'static str, &'static str) {
            use astralia_combat::core::Element::*;
            match element {
                Physical => ("Actor_PhysicalSubHurtDelta", "Actor_PhysicalMuteHurtDelta"),
                Pyro => ("Actor_FireSubHurtDelta", "Actor_FireMuteHurtDelta"),
                Hydro => ("Actor_WaterSubHurtDelta", "Actor_WaterMuteHurtDelta"),
                Electro => ("Actor_ElecSubHurtDelta", "Actor_ElecMuteHurtDelta"),
                Cryo => ("Actor_IceSubHurtDelta", "Actor_IceMuteHurtDelta"),
                Dendro => ("Actor_GrassSubHurtDelta", "Actor_GrassMuteHurtDelta"),
                Anemo => ("Actor_WindSubHurtDelta", "Actor_WindMuteHurtDelta"),
                Geo => ("Actor_RockSubHurtDelta", "Actor_RockMuteHurtDelta"),
            }
        }

        pub(crate) fn delta(&self, element: astralia_combat::core::Element) -> f64 {
            f64::from(self.properties.get(Self::keys(element).0).copied().unwrap_or_default())
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(super) enum GadgetBirth {
        Ability {
            origin: u32,
            ability: u32,
            local: u32,
            event: u32,
        },
        Defeat {
            victim: u32,
            rule: astralia_core::domain::MonsterDeathGadget,
        },
    }

    #[derive(Debug)]
    pub(super) struct OwnedGadget {
        pub(super) birth: Option<GadgetBirth>,
        pub owner: u32,
        pub gadget: u32,
        pub expires: Option<Instant>,
        pub health: Option<f32>,
    }
    impl crate::world::World {
        pub(crate) fn sync_cicin_owner_after_defeat(&mut self, child: u32) {
            let Some((&slot, _)) =
                self.chat.legends.native_summons.iter().find(|&((owner, _), &id)| {
                    id == child
                        && self.chat.spawned.iter().any(|row| {
                            row.entity_id == *owner && row.monster_id == runtime_rules().fatuus_mage_ice_01
                        })
                })
            else {
                return;
            };
            let (owner, _) = slot;
            self.chat.legends.native_summons.remove(&slot);
            let remaining = self
                .chat
                .legends
                .native_summons
                .iter()
                .filter(|&(&(parent, _), &id)| {
                    parent == owner
                        && self
                            .chat
                            .spawned
                            .iter()
                            .any(|row| row.entity_id == id && row.monster_id == runtime_rules().cicin_ice_01)
                })
                .count() as f32;
            let key = astralia_protocol::resource::ability_hash("_CICIN_ICE_COUNT");
            self.chat.legends.globals.insert((owner, key), remaining);
            let pending = &mut self.chat.legends.pending_native_events;
            pending.retain(|event| {
                !matches!(event, Event::MonsterGlobalSynced { entity, key: current, .. }
            if *entity == owner && *current == key)
            });
            pending.push(Event::MonsterGlobalSynced {
                entity: owner,
                key,
                value: remaining,
            });
        }

        fn mare_gadget(&self, parent: &SpawnedMonster, gadget: u32) -> bool {
            self.scene_id() == runtime_rules().mare_scene
                && self.is_fixed_placement_monster(parent.entity_id)
                && astralia_protocol::canonical::stygian::mare_position(parent.monster_id).is_some()
                && catalog().owns_gadget(parent.monster_id, gadget)
        }

        pub(crate) fn mare_projectile_contact(&mut self, wire: u32) {
            let Some(owner) = self.monster_projectile_owner(wire) else {
                return;
            };
            let Some(g) = self.native_owned_gadget(wire) else {
                return;
            };
            let (model, key, value) = match g.gadget {
                id if id == runtime_rules().watcher_ground_wave => {
                    (runtime_rules().watcher_01, "_WATCHER_SHOCKWAVE_NO_HIT_", 0.)
                }
                id if id == runtime_rules().samurai_kairagi_legend_shadow_ghost_attack_plus => {
                    (runtime_rules().samurai_kairagi, "_SHADOW_HIT", 1.)
                }
                _ => return,
            };
            if self
                .chat
                .spawned
                .iter()
                .any(|m| m.entity_id == owner && m.monster_id == model)
            {
                self.monster_global(owner, super::hash(key), value);
            }
        }

        pub(crate) fn monster_projectile_owner(&self, entity: u32) -> Option<u32> {
            let gadget = self.native_owned_gadget(entity)?;
            if gadget.expires.is_some_and(|end| end <= Instant::now()) {
                return None;
            }
            let monster = self.chat.spawned.iter().find(|row| row.entity_id == gadget.owner)?;
            if self.mare_gadget(monster, gadget.gadget) {
                return Some(gadget.owner);
            }
            if entity >> 27 == 4
                && catalog().owns_gadget(monster.monster_id, gadget.gadget)
                && gadget.gadget != astralia_protocol::resource::ores::STAR_SUPERCONDUCTOR_FIELD.id
            {
                return Some(gadget.owner);
            }
            if entity >> 27 == 20
                && catalog()
                    .gadgets
                    .get(&gadget.gadget.to_string())
                    .is_some_and(|g| g["gadget"]["type"] == "Bullet")
            {
                return Some(gadget.owner);
            }
            None
        }

        pub fn monster_summon(
            &mut self,
            entity: u32,
            ability: u32,
            local: u32,
            position: Vec3,
            rotation: Vec3,
        ) -> Option<Event> {
            self.monster_scoped_summon(entity, ability, 0, local, position, rotation)
        }

        pub(crate) fn monster_scoped_summon(
            &mut self,
            wire: u32,
            ability: u32,
            modifier: u32,
            local: u32,
            position: Vec3,
            rotation: Vec3,
        ) -> Option<Event> {
            if ability == 0 || local == 0 {
                return None;
            }
            let source = catalog();
            let slot = (wire, ability, modifier);
            let scoped = self.chat.legends.scoped_abilities.get(&slot).copied();
            let now = Instant::now();
            let pending = self
                .chat
                .legends
                .encounter
                .pending_summons
                .get(&slot)
                .copied()
                .filter(|p| {
                    p.deadline > now
                        && self.native_legend_exists(wire)
                        && scoped.is_none_or(|(name, id)| name == p.name && id == p.wire)
                });
            let origin = scoped.map_or(wire, |(_, id)| id);
            let gadget = if pending.is_some() {
                None
            } else if matches!(origin >> 27, 4 | 20) {
                Some(self.native_owned_gadget(origin)?)
            } else {
                if origin != wire {
                    return None;
                }
                None
            };
            let entity = gadget.map_or(wire, |g| g.owner);
            let parent = *self.chat.spawned.iter().find(|row| row.entity_id == entity)?;
            let projectile = pending
                .map(|p| (p.wire, p.deadline))
                .or_else(|| gadget.and_then(|g| Some((origin, g.expires?))));
            if let Some((id, _)) = projectile
                && self
                    .chat
                    .legends
                    .encounter
                    .consumed_projectiles
                    .get(&id)
                    .is_some_and(|end| *end > now)
            {
                return None;
            }
            let name = if let Some(p) = pending {
                p.name
            } else if let Some(g) = gadget {
                if (wire != origin && wire != entity)
                    || g.expires.is_some_and(|end| end <= Instant::now())
                    || !source.owns_gadget(parent.monster_id, g.gadget)
                {
                    return None;
                }
                let name = scoped
                    .map(|(name, _)| name)
                    .or_else(|| self.chat.legends.gadget_abilities.get(&(origin, ability)).copied())
                    .or_else(|| {
                        let names =
                            source.gadgets.get(&g.gadget.to_string())?["definition"]["abilities"].as_array()?;
                        let [only] = names.as_slice() else {
                            return None;
                        };
                        Some(astralia_protocol::resource::ability_hash(only["abilityName"].as_str()?))
                    })?;
                if !source.gadget_ability(g.gadget, name) {
                    return None;
                }
                name
            } else {
                scoped
                    .map(|(name, _)| name)
                    .or_else(|| self.native_monster_ability(entity, ability))?
            };
            let local = self.encounter_local(entity, name, local)?;
            if pending.is_some_and(|p| p.local != local) {
                return None;
            }
            let route = source.route(name, local)?;
            if route.definition["$type"] != "Summon" {
                return None;
            }
            if parent.monster_id == runtime_rules().magbeast_steppenwolf_02_wind
                && route.definition["born"]["$type"] == "ConfigBornBySelf"
            {
                return self.stygian_native_summon(entity, name, local);
            }
            if (pending.is_none() && gadget.is_none() && !source.accepts(parent.monster_id, name))
                || self.chat.spawned.len() >= crate::world::chat::MAX_LIVE_MONSTERS
            {
                return None;
            }
            let lookup = |key: &str| {
                if key == "LeyLineChallenge_MonsterLevelHigh"
                    && self.stygian.state.active
                    && matches!(self.stygian.state.difficulty, 5 | 6)
                {
                    Some(1.)
                } else {
                    self.chat
                        .legends
                        .globals
                        .get(&(entity, astralia_protocol::resource::ability_hash(key)))
                        .copied()
                }
            };
            if source.route_predicates(route, &lookup) == Some(false) {
                return None;
            }
            self.chat.legends.native_summons.retain(|(owner, _), child| {
                self.chat.spawned.iter().any(|m| m.entity_id == *owner)
                    && self.chat.spawned.iter().any(|m| m.entity_id == *child)
            });
            if self
                .chat
                .legends
                .native_summons
                .get(&(entity, local))
                .is_some_and(|child| self.chat.spawned.iter().any(|row| row.entity_id == *child))
            {
                return None;
            }
            let born = &route.definition["born"];
            let (spawn_pos, spawn_rot) = if born["$type"] == "ConfigBornBySelf" {
                let offset = &born["offset"];
                let axis = |key: &str| offset.get(key).and_then(|v| v.as_f64()).unwrap_or(0.) as f32;
                let (ox, oy, oz) = (axis("x"), axis("y"), axis("z"));
                let rot = self
                    .entities
                    .handle_by_id(entity)
                    .and_then(|h| self.entities.rotation(h))
                    .unwrap_or(rotation);
                let pos = if born["useRotation"] == true {
                    let (sin, cos) = rot.y.to_radians().sin_cos();
                    Vec3 {
                        x: parent.position.x + ox * cos + oz * sin,
                        y: parent.position.y + oy,
                        z: parent.position.z - ox * sin + oz * cos,
                    }
                } else {
                    Vec3 {
                        x: parent.position.x + ox,
                        y: parent.position.y + oy,
                        z: parent.position.z + oz,
                    }
                };
                (pos, rot)
            } else {
                if !position.within_bounds(MAX_TRANSFORM_COMPONENT)
                    || !rotation.within_bounds(MAX_TRANSFORM_COMPONENT)
                    || (position.x - parent.position.x).abs() > 60.
                    || (position.y - parent.position.y).abs() > 60.
                    || (position.z - parent.position.z).abs() > 60.
                {
                    return None;
                }
                (position, rotation)
            };
            if !spawn_pos.within_bounds(MAX_TRANSFORM_COMPONENT)
                || !spawn_rot.within_bounds(MAX_TRANSFORM_COMPONENT)
            {
                return None;
            }
            let monster_id = u32::try_from(route.definition["monsterID"].as_u64()?).ok()?;
            let monsters = self.chat.catalog.as_ref()?;
            let mut stats = monsters.stats(monster_id, parent.level)?;
            if self.seasonal_binding(entity) {
                let base = monsters.stats(parent.monster_id, parent.level)?[0];
                let hp = (f64::from(stats[0]) * f64::from(parent.stats[0]) / f64::from(base)) as f32;
                if !hp.is_finite() || hp <= 0. || base <= 0. {
                    return None;
                }
                stats[0] = hp;
            }
            let id = self.chat.next_entity.max(2);
            let next = id.checked_add(1).filter(|id| *id < 0x07ff_ffff)?;
            self.entities.insert(id, spawn_pos, spawn_rot)?;
            let monster = SpawnedMonster {
                entity_id: id,
                monster_id,
                level: parent.level,
                position: spawn_pos,
                stats,
            };
            self.chat.next_entity = next;
            self.chat.spawned.push(monster);
            self.chat.legends.native_summons.insert((entity, local), id);
            if self.seasonal_binding(id) {
                self.chat.legends.encounter.bind_summon(entity, monster_id);
            }
            if let Some((wire, deadline)) = projectile {
                let encounter = &mut self.chat.legends.encounter;
                encounter.consumed_projectiles.retain(|_, end| *end > now);
                encounter.consumed_projectiles.insert(wire, deadline);
                encounter
                    .pending_summons
                    .retain(|_, p| p.wire != wire && p.deadline > now);
            }
            Some(Event::MonsterSupporterBorn {
                monster,
                rotation: spawn_rot,
                parent: entity,
            })
        }

        pub(super) fn native_owned_gadget(&self, wire: u32) -> Option<&OwnedGadget> {
            if wire >> 27 == 4 {
                self.chat.legends.native_gadgets.get(&(wire & 0x07ff_ffff))
            } else {
                self.chat.legends.client_gadgets.get(&wire)
            }
        }
        fn stygian_native_summon(&mut self, entity: u32, name: u32, local: u32) -> Option<Event> {
            if !self.stygian.state.active
                || !matches!(self.stygian.state.difficulty, 5 | 6)
                || self.stygian.state.round != 3
                || self.stygian.boss_entity != Some(entity)
                || self.stygian.phase != Some(astralia_core::domain::TimedChallengePhase::Battle)
            {
                return None;
            }
            let parent =
                *self.chat.spawned.iter().find(|m| {
                    m.entity_id == entity && m.monster_id == runtime_rules().magbeast_steppenwolf_02_wind
                })?;
            let source = catalog();
            if !source.accepts(parent.monster_id, name) {
                return None;
            }
            let route = source.route(name, local)?;
            if route.definition["$type"] != "Summon"
                || route.definition["monsterID"] != runtime_rules().magbeast_steppenwolf_02_ice
                || route.ability != "Monster_Magbeast_Steppenwolf_Wind_Summon"
            {
                return None;
            }
            let lookup = |key: &str| {
                if key == "LeyLineChallenge_MonsterLevelHigh" {
                    Some(1.)
                } else {
                    self.chat
                        .legends
                        .globals
                        .get(&(entity, astralia_protocol::resource::ability_hash(key)))
                        .copied()
                }
            };
            if source.route_predicates(route, &lookup) != Some(true) {
                return None;
            }
            let born = &route.definition["born"];
            if born["$type"] != "ConfigBornBySelf" || born["useRotation"] != true || born["onGround"] != true {
                return None;
            }
            let offset = &born["offset"];
            let axis = |key: &str| offset.get(key).map_or(Some(0.), |v| v.as_f64().map(|v| v as f32));
            let (x, y, z) = (axis("x")?, axis("y")?, axis("z")?);
            let handle = self.entities.handle_by_id(entity)?;
            let rotation = self.entities.rotation(handle)?;
            let (sin, cos) = rotation.y.to_radians().sin_cos();
            let position = Vec3 {
                x: parent.position.x + x * cos + z * sin,
                y: parent.position.y + y,
                z: parent.position.z - x * sin + z * cos,
            };
            if !position.within_bounds(MAX_TRANSFORM_COMPONENT) {
                return None;
            }
            self.chat.legends.native_summons.retain(|(owner, _), child| {
                self.chat.spawned.iter().any(|m| m.entity_id == *owner)
                    && self.chat.spawned.iter().any(|m| m.entity_id == *child)
            });
            if self.chat.legends.native_summons.contains_key(&(entity, local))
                || self.chat.spawned.len() >= crate::world::chat::MAX_LIVE_MONSTERS
            {
                return None;
            }
            let mut stats = self
                .chat
                .catalog
                .as_ref()?
                .stats(runtime_rules().magbeast_steppenwolf_02_ice, parent.level)?;
            stats[0] =
                parent.stats[0] * astralia_protocol::resource::catalogs::stygian::ULTIMATE_WOLF_CHILD_HP_RATIO;
            let next = self.chat.next_entity.max(2);
            let successor = next.checked_add(1)?;
            self.entities.insert(next, position, rotation)?;
            let monster = SpawnedMonster {
                entity_id: next,
                monster_id: runtime_rules().magbeast_steppenwolf_02_ice,
                level: parent.level,
                position,
                stats,
            };
            self.chat.next_entity = successor;
            self.chat.spawned.push(monster);
            self.chat.legends.native_summons.insert((entity, local), next);
            Some(Event::MonsterSupporterBorn {
                monster,
                rotation,
                parent: entity,
            })
        }
        pub(super) fn stygian_native_remove_children(
            &mut self,
            entity: u32,
            name: u32,
            local: u32,
        ) -> Option<Event> {
            let parent = self.chat.spawned.iter().find(|m| m.entity_id == entity)?;
            let source = catalog();
            let route = source.route(name, local)?;
            if parent.monster_id != runtime_rules().magbeast_steppenwolf_02_wind
                || !source.accepts(parent.monster_id, name)
                || route.definition["$type"] != "KillSelf"
                || !astralia_protocol::resource::legend_actions::is_select_targets_by_children(
                    &route.definition["otherTargets"],
                )
                || route.definition["otherTargets"]["configID"] != runtime_rules().magbeast_steppenwolf_02_ice
                || !astralia_protocol::resource::legend_actions::kill_self_allowlist(&route.definition)
                    .is_some_and(|ids| {
                        ids.len() == 1
                            && ids[0].as_u64() == Some(u64::from(runtime_rules().magbeast_steppenwolf_02_ice))
                    })
            {
                return None;
            }
            let removed: Vec<_> = self
                .chat
                .legends
                .native_summons
                .iter()
                .filter_map(|(&(owner, _), &child)| {
                    (owner == entity
                        && self.chat.spawned.iter().any(|m| {
                            m.entity_id == child && m.monster_id == runtime_rules().magbeast_steppenwolf_02_ice
                        }))
                    .then_some(child)
                })
                .collect();
            self.remove_stygian_summons(removed)
        }

        pub(super) fn is_stygian_ice_guardian(&self, entity: u32) -> bool {
            self.stygian.phase == Some(astralia_core::domain::TimedChallengePhase::Battle)
                && self
                    .chat
                    .legends
                    .native_summons
                    .iter()
                    .any(|(&(owner, _), &child)| child == entity && self.stygian.boss_entity == Some(owner))
                && self.chat.spawned.iter().any(|row| {
                    row.entity_id == entity && row.monster_id == runtime_rules().magbeast_steppenwolf_02_ice
                })
        }

        pub(super) fn stygian_guardian_self_kill(&mut self, entity: u32) -> Option<Event> {
            if !self.is_stygian_ice_guardian(entity) {
                return None;
            }
            self.remove_stygian_summons(vec![entity])
        }

        fn expire_stygian_summons(&mut self, removed: Vec<u32>) -> Option<Event> {
            if removed.is_empty() {
                return None;
            }
            let mut event = self.remove_stygian_summons(removed)?;
            if let Event::ChatReply { killed, .. } = &mut event {
                *killed = true;
            }
            Some(event)
        }

        fn remove_stygian_summons(&mut self, removed: Vec<u32>) -> Option<Event> {
            if removed.is_empty() {
                return None;
            }
            self.chat.spawned.retain(|m| !removed.contains(&m.entity_id));
            self.chat.health.retain(|id, _| !removed.contains(id));
            self.chat
                .legends
                .native_summons
                .retain(|_, child| !removed.contains(child));
            for id in &removed {
                self.take_death_gadgets(*id);
                if let Some(h) = self.entities.handle_by_id(*id) {
                    self.entities.remove(h);
                }
            }
            Some(Event::ChatReply {
                inventory_changed: false,
                roster_changed: false,
                messages: Vec::new(),
                monsters: Vec::new(),
                gadgets: Vec::new(),
                removed,
                killed: false,
            })
        }
        pub(super) fn native_monster_properties(&self, entity: u32) -> std::collections::BTreeMap<String, f32> {
            let state = &self.chat.legends;
            let mut properties = std::collections::BTreeMap::<String, f32>::new();
            let mut selected = self.encounter_properties(entity);
            let mut copies = std::collections::BTreeMap::new();
            let defaults = self.actor_steps(entity, &mut selected, &mut copies);
            self.native_hp_phase_configs(entity, &mut selected);
            let mut sources = std::collections::BTreeSet::new();
            for (&slot, &config) in state
                .native_modifier_configs
                .range((entity, 0, 0)..=(entity, u32::MAX, u32::MAX))
            {
                let Some(&(name, owner)) = state.scoped_abilities.get(&slot) else {
                    continue;
                };
                if owner == entity && selected.get(&(name, config)) == Some(&false) {
                    continue;
                }
                if owner != entity
                    && self.spawned_monster_level(owner).is_none()
                    && self.native_owned_gadget(owner).is_none()
                {
                    continue;
                }
                sources.insert((owner, name, config));
            }
            sources.extend(
                selected
                    .into_iter()
                    .filter_map(|((name, index), active)| active.then_some((entity, name, index))),
            );
            sources.extend(
                self.summon_properties(entity)
                    .map(|(name, index)| (entity, name, index)),
            );
            sources.extend(self.encounter_owner_modifiers(entity));
            for (owner, ability, config) in sources {
                let lookup = |name: &str| {
                    let key = astralia_protocol::resource::ability_hash(name);
                    (owner == entity)
                        .then(|| copies.get(&(ability, config, key)).copied())
                        .flatten()
                        .or_else(|| state.encounter.special(owner, ability, key))
                        .or_else(|| state.globals.get(&(owner, key)).copied())
                        .or_else(|| state.globals.get(&(entity, key)).copied())
                        .or_else(|| {
                            (owner == entity)
                                .then(|| defaults.get(&(ability, key)).copied())
                                .flatten()
                        })
                };
                if let Some(values) = catalog().modifier_properties(ability, config, &lookup) {
                    for (key, value) in values {
                        *properties.entry(key).or_default() += value;
                    }
                }
            }
            properties
        }

        pub(crate) fn monster_mitigation(&self, entity: u32) -> MonsterMitigation {
            MonsterMitigation {
                properties: self.native_monster_properties(entity),
            }
        }
        pub fn native_monster_resistance_delta(
            &self,
            entity: u32,
            element: astralia_combat::core::Element,
        ) -> f64 {
            self.monster_mitigation(entity).delta(element)
        }

        pub fn native_monster_defense(&self, monster: &SpawnedMonster) -> f32 {
            self.monster_mitigation(monster.entity_id).defense(monster.stats[2])
        }

        pub(super) fn native_monster_hp_floor(&self, monster: &SpawnedMonster) -> f32 {
            let ratio = self
                .native_monster_properties(monster.entity_id)
                .get("Actor_HpThresholdRatio")
                .copied()
                .unwrap_or_default();
            let ratio = if monster.monster_id == runtime_rules().snegurochka_contessa_02
                && self.stygian.state.active
                && self.stygian.boss_entity == Some(monster.entity_id)
            {
                let limbo = self
                    .chat
                    .legends
                    .globals
                    .get(&(
                        monster.entity_id,
                        astralia_protocol::resource::ability_hash("Snegurochka_Limbo_State"),
                    ))
                    .copied()
                    .unwrap_or_default();
                if limbo < 0.5 { ratio.max(0.8) } else { 0.0 }
            } else {
                ratio
            };
            monster.stats[0] * ratio.clamp(0., 1.)
        }

        pub fn native_monster_hp_phase(&self, entity: u32) -> Vec<u32> {
            self.native_hp_phase_configs(entity, &mut Default::default())
                .into_iter()
                .map(|(_, _, name)| name)
                .collect()
        }

        pub(crate) fn native_shield_absorption(&self, entity: u32) -> f32 {
            use astralia_protocol::resource::{ability_hash, legend_actions::LegendActions};
            let state = &self.chat.legends;
            let mut absorption = 0_f32;
            for (slot, &(name, source)) in state
                .scoped_abilities
                .range((entity, 0, 0)..=(entity, u32::MAX, u32::MAX))
            {
                if source != entity {
                    continue;
                }
                let Some(&index) = state.native_modifier_configs.get(slot) else {
                    continue;
                };
                let Some(root) = catalog().ability_by_hash(name) else {
                    continue;
                };
                let Some(mixins) = root["modifiers"]
                    .as_object()
                    .and_then(|m| m.values().nth(usize::try_from(index).ok()?))
                    .and_then(|m| m["modifierMixins"].as_array())
                else {
                    continue;
                };
                for mixin in mixins {
                    let default = match mixin["$type"].as_str() {
                        Some("ElementShieldMixin") if !self.seasonal_binding(entity) => return 1.,
                        Some("ElementShieldMixin") => 1.,
                        Some("DamageShieldBarMixin") if !self.seasonal_binding(entity) => {
                            if mixin["damageRatio"].as_f64().is_some_and(|r| r >= 1.) {
                                return 1.;
                            }
                            continue;
                        }
                        Some("DamageShieldBarMixin") => 0.,
                        _ => continue,
                    };
                    let ratio = match mixin.get("damageRatio") {
                        None => default,
                        Some(expr) => LegendActions::property_value(expr, &|k| {
                            let key = ability_hash(k);
                            state
                                .encounter
                                .special(entity, name, key)
                                .or_else(|| state.globals.get(&(entity, key)).copied())
                                .or_else(|| root["abilitySpecials"][k].as_f64().map(|v| v as f32))
                        })
                        .unwrap_or(default),
                    };
                    if ratio.is_finite() {
                        absorption = absorption.max(ratio.clamp(0., 1.));
                    }
                }
            }
            absorption
        }

        pub(super) fn native_elemental_barrier(&self, entity: u32) -> bool {
            self.native_shield_absorption(entity) >= 1.
        }

        fn native_hp_phase_configs(
            &self,
            entity: u32,
            selected: &mut std::collections::BTreeMap<(u32, i32), bool>,
        ) -> std::collections::BTreeSet<(u32, i32, u32)> {
            let Some(monster) = self.chat.spawned.iter().find(|monster| monster.entity_id == entity) else {
                return Default::default();
            };
            let maximum = monster.stats[0];
            if maximum <= 0. || !maximum.is_finite() {
                return Default::default();
            }
            let hp = self.chat.health.get(&entity).copied().unwrap_or(maximum);
            let ratio = f64::from(hp) / f64::from(maximum);
            let resource = catalog();
            let state = &self.chat.legends;
            let mut active = std::collections::BTreeMap::<_, std::collections::BTreeSet<_>>::new();
            for (key, &config) in state
                .native_modifier_configs
                .range((entity, 0, 0)..=(entity, u32::MAX, u32::MAX))
            {
                if let Some(&(name, owner)) = state.scoped_abilities.get(key)
                    && owner == entity
                {
                    active.entry(name).or_default().insert(config);
                }
            }
            let mut phase = std::collections::BTreeSet::new();
            for name in resource.monster_ability_hashes(monster.monster_id) {
                let Some(ability) = resource.ability_by_hash(name) else {
                    continue;
                };
                let lookup = |key: &str| {
                    let hash = super::hash(key);
                    state
                        .encounter
                        .special(entity, name, hash)
                        .or_else(|| state.globals.get(&(entity, hash)).copied())
                        .or_else(|| {
                            resource.monster_configs.get(&monster.monster_id.to_string())?["pre_add_globals"][key]
                                .as_f64()
                                .map(|v| v as f32)
                        })
                };
                let mut modifiers = std::collections::BTreeMap::new();
                resource.hp_band_states(ability, None, ratio, &lookup, &mut modifiers);
                for &config in active.get(&name).into_iter().flatten() {
                    resource.hp_band_states(ability, Some(config), ratio, &lookup, &mut modifiers);
                }
                if modifiers.is_empty() {
                    continue;
                }
                if let Some(definitions) = ability["modifiers"].as_object() {
                    for (index, modifier) in definitions.keys().enumerate() {
                        let Some(&enabled) = modifiers.get(modifier) else {
                            continue;
                        };
                        *selected.entry((name, index as i32)).or_default() |= enabled;
                        if enabled {
                            phase.insert((name, index as i32, super::hash(modifier)));
                        }
                    }
                }
            }
            phase
        }
        pub fn native_monster_self_hit(&mut self, source: u32, defender: u32, damage: f32) -> Option<Event> {
            if source != defender || !damage.is_finite() || damage <= 0.0 {
                return None;
            }
            let monster = self
                .chat
                .spawned
                .iter()
                .find(|m| m.entity_id == source && catalog().supports_self_damage(m.monster_id))?;
            if self.seasonal_binding(source) && self.chat.legends.encounter.expects_recoil(source) {
                let (index, value) = self.encounter_recoil(monster, damage)?;
                let event = self.damage_monster_with_floor(defender, value, Some(0.))?;
                let ability_name = self.chat.legends.encounter.commit_recoil(index);
                self.end_recoil_shield(source, ability_name);
                return Some(event);
            }
            if monster.monster_id == runtime_rules().samurai_kairagi && self.is_fixed_placement_monster(source) {
                return None;
            }
            if monster.monster_id == runtime_rules().watcher_01 && self.is_fixed_placement_monster(source) {
                let ability = catalog()
                    .monster_abilities
                    .get(&runtime_rules().watcher_01.to_string())?
                    .iter()
                    .find_map(|name| {
                        catalog().abilities.get(name)?["abilitySpecials"]["FrozenExplosionDamage"].as_f64()
                    })?;
                let amount = monster.stats[0] * ability as f32;
                if !amount.is_finite() || amount <= 0. {
                    return None;
                }
                let b = self.chat.legends.mare.entry(source).or_default();
                if std::mem::replace(&mut b.reflected, true) {
                    return None;
                }
                self.monster_global(source, super::hash("_WATCHER_HIT_BY_OWN_TRACKING_BULLET_"), 1.);
                return self.damage_monster(defender, amount.min(damage));
            }
            let value = |name| {
                self.chat
                    .legends
                    .globals
                    .get(&(source, astralia_protocol::resource::ability_hash(name)))
                    .copied()
            };
            let damage = match monster.monster_id {
                id if id == runtime_rules().snegurochka_contessa_02 => {
                    let maximum = monster.stats[0];
                    if self.stygian.boss_entity == Some(source) {
                        return None;
                    }
                    let mut capped = damage.min(maximum * 0.1);
                    if let Some(remaining) = value("_MONSTER_Snegurochka_Contessa_IceShield_RemainDuability")
                        && remaining > 0.0
                    {
                        capped = capped.min(maximum * 0.09 * (remaining / 1050.0).min(1.0));
                    }
                    capped
                }
                id if id == runtime_rules().magbeast_steppenwolf_02_wind => {
                    let maximum = monster.stats[0];
                    let capped = damage.min(maximum * 0.4);
                    if value("_MONSTER_MAGBEAST_STEPPENWOLF_WIND_STAGE_").is_some_and(|stage| stage == 2.0) {
                        let recoil = value("_LEYLINECHALLENGE_TOTAL_DAMAGE")
                            .filter(|total| (0.0..=maximum * 0.4).contains(total))
                            .map_or(capped, |total| total.min(capped));
                        return self.damage_monster_with_floor(defender, recoil, Some(0.0));
                    }
                    capped
                }
                _ => damage,
            };
            self.damage_monster(defender, damage)
        }

        pub(super) fn contessa_shield_recoil(&mut self, entity: u32) -> Option<Event> {
            let maximum = self
                .chat
                .spawned
                .iter()
                .find(|m| m.entity_id == entity && m.monster_id == runtime_rules().snegurochka_contessa_02)?
                .stats[0];
            let bonus = self
                .chat
                .legends
                .globals
                .get(&(
                    entity,
                    astralia_protocol::resource::ability_hash(
                        "_MONSTER_Snegurochka_Contessa_IceShield_RemainDuability",
                    ),
                ))
                .copied()
                .filter(|&remaining| remaining > 0.)
                .map_or(0.0, |remaining| 0.09 * (remaining / 1050.0).min(1.0));
            if !self.commit_contessa_shield_outcome(entity) {
                return None;
            }
            self.damage_monster_with_floor(entity, maximum * (0.10 + bonus), Some(0.0))
        }

        fn commit_contessa_shield_outcome(&mut self, entity: u32) -> bool {
            let cycle = self
                .chat
                .legends
                .globals
                .get(&(entity, astralia_protocol::resource::ability_hash("_SHIELD_OPEN_NUMS")))
                .copied()
                .unwrap_or(0.0);
            if self
                .chat
                .legends
                .contessa_shield_outcomes
                .get(&entity)
                .is_some_and(|&(previous, at)| {
                    if cycle > 0.0 && previous > 0.0 {
                        cycle <= previous
                    } else {
                        at.elapsed() < Duration::from_secs(1)
                    }
                })
            {
                return false;
            }
            self.chat
                .legends
                .contessa_shield_outcomes
                .insert(entity, (cycle, Instant::now()));
            self.chat.legends.globals.remove(&(
                entity,
                astralia_protocol::resource::ability_hash(
                    "_MONSTER_Snegurochka_Contessa_IceShield_RemainDuability",
                ),
            ));
            true
        }

        pub(super) fn native_heal_monster(&mut self, entity: u32, ratio: f32, flat: f32) -> Option<Event> {
            let monster = self.chat.spawned.iter().find(|m| m.entity_id == entity)?;
            let maximum = monster.stats[0];
            if monster.monster_id == runtime_rules().snegurochka_contessa_02 {
                return self.contessa_shield_timeout(entity, ratio);
            }
            let previous = self.chat.health.get(&entity).copied().unwrap_or(maximum);
            let delta = self.stygian.hp_amount(entity, maximum, previous, ratio, 0., flat);
            if !(delta.is_finite() && delta > 0.0) {
                return None;
            }
            let current = self
                .stygian
                .adjust_hp(entity, previous, delta, 0.)
                .unwrap_or_else(|| (previous + delta as f32).clamp(0.0, maximum));
            self.chat.health.insert(entity, current);
            Some(Event::MonsterHealthChanged {
                entity,
                current,
                maximum,
                killed: false,
                defeated: None,
            })
        }

        pub(super) fn native_lose_monster_hp(
            &mut self,
            entity: u32,
            ratio: f32,
            current_ratio: f32,
            flat: f32,
            lethal: bool,
            limbo_ratio: f32,
        ) -> Option<Event> {
            let maximum = self.chat.spawned.iter().find(|m| m.entity_id == entity)?.stats[0];
            let previous = self.chat.health.get(&entity).copied().unwrap_or(maximum);
            let amount = self
                .stygian
                .hp_amount(entity, maximum, previous, ratio, current_ratio, flat);
            if !(amount.is_finite() && amount > 0.0) {
                return None;
            }
            let floor = if !lethal {
                Some((maximum * limbo_ratio).max(1.0))
            } else if limbo_ratio > 0.0 {
                Some(maximum * limbo_ratio)
            } else if self.seasonal_binding(entity) || (self.stygian.boss_entity == Some(entity) && flat > 0.) {
                Some(0.)
            } else {
                None
            };
            self.damage_monster_with_floor(entity, amount, floor)
        }

        pub(super) fn native_kill_summoned_children(
            &mut self,
            entity: u32,
            monster_id: Option<u32>,
        ) -> Option<Event> {
            let removed: Vec<_> = self
                .chat
                .legends
                .native_summons
                .iter()
                .filter_map(|(&(owner, _), &child)| {
                    (owner == entity
                        && self
                            .chat
                            .spawned
                            .iter()
                            .any(|m| m.entity_id == child && monster_id.is_none_or(|mid| m.monster_id == mid)))
                    .then_some(child)
                })
                .collect();
            if self.seasonal_binding(entity) {
                self.expire_stygian_summons(removed)
            } else {
                self.remove_stygian_summons(removed)
            }
        }

        pub(super) fn native_kill_self_monster(&mut self, entity: u32) -> Option<Event> {
            if self
                .mare_actor(entity)
                .is_some_and(|m| m.monster_id == runtime_rules().samurai_kairagi)
            {
                return None;
            }
            let is_summon = self.chat.legends.native_summons.values().any(|&c| c == entity);
            if is_summon {
                return self.expire_stygian_summons(vec![entity]);
            }
            let maximum = self.chat.spawned.iter().find(|m| m.entity_id == entity)?.stats[0];
            let previous = self.chat.health.get(&entity).copied().unwrap_or(maximum);
            let amount = self.stygian.hp_amount(entity, maximum, previous, 1., 0., 0.);
            self.damage_monster_with_floor(entity, amount, Some(0.0))
        }

        pub(super) fn contessa_shield_timeout(&mut self, entity: u32, ratio: f32) -> Option<Event> {
            let maximum = self
                .chat
                .spawned
                .iter()
                .find(|m| m.entity_id == entity && m.monster_id == runtime_rules().snegurochka_contessa_02)?
                .stats[0];
            if self.stygian.boss_entity == Some(entity) && !self.commit_contessa_shield_outcome(entity) {
                return None;
            }
            let previous = self.chat.health.get(&entity).copied().unwrap_or(maximum);
            let delta = self.stygian.hp_amount(entity, maximum, previous, ratio, 0., 0.);
            let current = self
                .stygian
                .adjust_hp(entity, previous, delta, 0.)
                .unwrap_or_else(|| (previous + delta as f32).min(maximum));
            self.chat.health.insert(entity, current);
            Some(Event::MonsterHealthChanged {
                entity,
                current,
                maximum,
                killed: false,
                defeated: None,
            })
        }
        fn summon_death_gadgets(&mut self, entity: u32) {
            let seasonal = self.seasonal_binding(entity);
            let Some(boss) = (if seasonal {
                self.stygian.boss_entity
            } else {
                self.chat
                    .legends
                    .native_summons
                    .iter()
                    .find_map(|(&(owner, _), &child)| (child == entity).then_some(owner))
            }) else {
                return;
            };
            if entity == boss
                || !self.chat.spawned.iter().any(|m| {
                    m.entity_id == boss && self.chat.health.get(&boss).copied().unwrap_or(m.stats[0]) > 0.
                })
            {
                return;
            }
            let Some(child) = self.chat.spawned.iter().find(|m| m.entity_id == entity).copied() else {
                return;
            };
            let data = catalog();
            let Some(config) = data.monster_configs.get(&child.monster_id.to_string()) else {
                return;
            };
            let mut ids = self.take_death_gadgets(entity);
            let state = &self.chat.legends;
            for (slot, &index) in state
                .native_modifier_configs
                .range((entity, 0, 0)..=(entity, u32::MAX, u32::MAX))
            {
                let Some(&(name, owner)) = state.scoped_abilities.get(slot) else {
                    continue;
                };
                if owner != entity || index < 0 || !data.accepts(child.monster_id, name) {
                    continue;
                }
                let Some(modifier) = data
                    .ability_by_hash(name)
                    .and_then(|a| a["modifiers"].as_object()?.values().nth(index as usize))
                else {
                    continue;
                };
                super::mechanics::collect_death_gadgets(&mut ids, modifier);
            }
            let rotation = self
                .entities
                .handle_by_id(entity)
                .and_then(|h| self.entities.rotation(h))
                .unwrap_or(crate::settings::current().spawn.rotation());
            for (id, camp) in ids {
                let Some(camp) = camp else { continue };
                if !config["owned_gadgets"]
                    .as_array()
                    .is_some_and(|ls| ls.iter().any(|v| v.as_u64() == Some(id.into())))
                {
                    continue;
                }
                let Some(gadget) = data.gadgets.get(&id.to_string()) else {
                    continue;
                };
                let timer = &gadget["definition"]["timer"];
                let lifetime = if astralia_protocol::resource::legend_actions::timer_is_infinite(timer) {
                    None
                } else if let Some(seconds) = timer["lifeTime"].as_f64() {
                    Some(seconds as f32)
                } else {
                    continue;
                };
                let birth = GadgetBirth::Defeat {
                    victim: entity,
                    rule: camp,
                };
                if let Some(event) =
                    self.spawn_native_gadget_at(boss, id, child.position, rotation, lifetime, Some(birth))
                {
                    if seasonal {
                        self.schedule_return_hit(boss, id);
                    }
                    self.chat.legends.pending_native_events.push(event);
                } else {
                }
            }
        }

        fn legend_defeat_watchers(&mut self, entity: u32) {
            if !self.is_fixed_placement_monster(entity) {
                return;
            }
            let Some(monster) = self.chat.spawned.iter().find(|m| m.entity_id == entity) else {
                return;
            };
            let Some(profile) = astralia_protocol::canonical::profile_resources::loaded() else {
                return;
            };
            let Some(legend) = profile.local_legends.as_ref().and_then(|data| {
                data.legends.iter().find(|l| {
                    l.models().any(|id| id == monster.monster_id)
                        && data
                            .locations
                            .get(&monster.monster_id)
                            .map_or(l.scene_id == 0 || l.scene_id == self.scene_id(), |loc| {
                                loc.scene == self.scene_id()
                            })
                })
            }) else {
                return;
            };
            let data = catalog();
            let state = &mut self.chat.legends;
            for ability in data
                .monster_abilities
                .get(&monster.monster_id.to_string())
                .into_iter()
                .flatten()
            {
                let Some(mixins) = data.abilities.get(ability).and_then(|a| a["abilityMixins"].as_array()) else {
                    continue;
                };
                for mixin in mixins {
                    if mixin["$type"] != "ServerFinishWatcherMixin" {
                        continue;
                    }
                    let Some(watcher) = mixin["watcherId"].as_u64().and_then(|v| u32::try_from(v).ok()) else {
                        continue;
                    };
                    if !legend.watcher_ids.contains(&watcher) {
                        continue;
                    }
                    let lookup = |name: &str| state.globals.get(&(entity, super::hash(name))).copied();
                    if mixin["predicates"].as_array().is_some_and(|ps| {
                        !ps.is_empty()
                            && ps.iter().all(|p| {
                                if p["logic"] == "GreaterOrEqual"
                                    && data
                                        .monster_configs
                                        .get(&monster.monster_id.to_string())
                                        .and_then(|cfg| cfg["watcher_level_type"].as_str())
                                        .is_some_and(|kind| p["$type"] == kind)
                                {
                                    return p["value"].as_f64().is_some_and(|min| f64::from(monster.level) >= min);
                                }
                                astralia_protocol::resource::legend_actions::LegendActions::global_predicate(
                                    p, &lookup,
                                ) == Some(true)
                            })
                    }) && state.completed_watchers.insert((entity, watcher))
                    {
                        state.pending_native_events.push(Event::MonsterLegendWatcher {
                            entity,
                            watcher,
                            role: 0,
                        });
                    }
                }
            }
        }

        pub(crate) fn native_defeat_watchers(&mut self, entity: u32) {
            self.summon_death_gadgets(entity);
            self.legend_defeat_watchers(entity);
            let Some(m) = self.chat.spawned.iter().find(|m| m.entity_id == entity) else {
                return;
            };
            let data = catalog();
            let mut completed = std::collections::BTreeSet::new();
            for name in data.monster_ability_hashes(m.monster_id) {
                let Some(root) = data.ability_by_hash(name) else {
                    continue;
                };
                let Some(mods) = root["modifiers"].as_object() else {
                    continue;
                };
                let lookup = |key: &str| {
                    self.chat
                        .legends
                        .globals
                        .get(&(entity, super::hash(key)))
                        .copied()
                        .or_else(|| {
                            data.monster_configs.get(&m.monster_id.to_string())?["pre_add_globals"][key]
                                .as_f64()
                                .map(|n| n as f32)
                        })
                };
                let allowed = |op: &serde_json::Value| {
                    op.get("otherTargets").is_none()
                        && op.get("targetPredicates").is_none()
                        && op.get("target").is_none_or(|target| target == "Self")
                        && op.get("predicates").is_none_or(|ps| {
                            ps.as_array().is_some_and(|ps| {
                                ps.iter().all(|p| {
                                    astralia_protocol::resource::legend_actions::LegendActions::global_predicate(
                                        p, &lookup,
                                    ) == Some(true)
                                })
                            })
                        })
                };
                for (index, (key, modifier)) in mods.iter().enumerate() {
                    let Some(mixins) = modifier["modifierMixins"].as_array() else {
                        continue;
                    };
                    for mix in mixins {
                        if mix["$type"] != "ServerFinishWatcherMixin" || !allowed(mix) {
                            continue;
                        }
                        let live = self.self_modifiers(entity).any(|(_, cfg)| cfg == (name, index as i32));
                        let attached = modifier.get("duration").is_none()
                            && root["onAdded"].as_array().into_iter().flatten().any(|op| {
                                matches!(op["$type"].as_str(), Some("ApplyModifier" | "AttachModifier"))
                                    && op["modifierName"] == *key
                                    && allowed(op)
                            });
                        if (live || attached)
                            && let Some(watcher) = mix["watcherId"].as_u64().and_then(|id| u32::try_from(id).ok())
                        {
                            completed.insert(watcher);
                        }
                    }
                }
            }
            for watcher in completed {
                if self.chat.legends.completed_watchers.insert((entity, watcher)) {
                    self.chat
                        .legends
                        .pending_native_events
                        .push(Event::MonsterLegendWatcher {
                            entity,
                            watcher,
                            role: 0,
                        });
                }
            }
        }
        pub fn native_legend_exists(&self, entity: u32) -> bool {
            self.chat.spawned.iter().any(|m| {
                m.entity_id == entity && catalog().monster_configs.contains_key(&m.monster_id.to_string())
            })
        }
        pub(super) fn native_monster_ability(&self, entity: u32, instance: u32) -> Option<u32> {
            let monster = self.chat.spawned.iter().find(|m| m.entity_id == entity)?;
            if super::identity(monster.monster_id).is_some() {
                return None;
            }
            self.chat
                .legends
                .native_abilities
                .get(&(entity, instance))
                .copied()
                .or_else(|| catalog().startup_ability(monster.monster_id, instance))
                .or_else(|| catalog().startup_affix_ability(monster.monster_id, instance))
        }
        fn modifier_projectiles(name: u32, index: i32) -> std::collections::BTreeSet<u32> {
            let data = catalog();
            let Some(a) = data.ability_by_hash(name) else {
                return Default::default();
            };
            let Some((key, modifier)) = a["modifiers"].as_object().and_then(|m| m.iter().nth(index as usize))
            else {
                return Default::default();
            };
            if let Some(compiled) = &data.removal_projectiles {
                return a["abilityName"]
                    .as_str()
                    .and_then(|n| compiled.get(n))
                    .and_then(|rules| rules.get(key))
                    .into_iter()
                    .flatten()
                    .copied()
                    .collect();
            }
            let mut selected = std::collections::BTreeSet::new();
            for mixin in modifier["modifierMixins"].as_array().into_iter().flatten() {
                if mixin["$type"] != "AttachActionToModifierMixin" || mixin.get("predicates").is_some() {
                    continue;
                }
                for op in mixin["onRemoved"].as_array().into_iter().flatten() {
                    if op["$type"] != "KillGadgetV2"
                        || op.get("predicates").is_some()
                        || op.get("target").is_some()
                        || op.get("otherTargets").is_some()
                    {
                        continue;
                    }
                    let Some(id) = op["gadgetInfo"]["configID"].as_u64() else {
                        continue;
                    };
                    if !mixin["onAdded"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|a| a["$type"] == "TriggerBullet" && a["bulletID"].as_u64() == Some(id))
                    {
                        continue;
                    }
                    if let Ok(id) = u32::try_from(id) {
                        selected.insert(id);
                    }
                }
            }
            selected
        }

        fn remove_modifier_projectiles(&mut self, slot: (u32, u32, u32)) {
            let (entity, _, _) = slot;
            if !self.native_legend_exists(entity) {
                return;
            }
            let state = &self.chat.legends;
            let Some(&(name, owner)) = state.scoped_abilities.get(&slot) else {
                return;
            };
            let Some(&index) = state.native_modifier_configs.get(&slot) else {
                return;
            };
            if owner != entity || index < 0 || state.client_gadgets.is_empty() {
                return;
            }
            let mut ids = Self::modifier_projectiles(name, index);
            if ids.is_empty() {
                return;
            }
            for (other, &cfg) in state
                .native_modifier_configs
                .range((entity, 0, 0)..=(entity, u32::MAX, u32::MAX))
            {
                if *other == slot {
                    continue;
                }
                if let Some(&(source, origin)) = state.scoped_abilities.get(other)
                    && origin == entity
                {
                    for shared in Self::modifier_projectiles(source, cfg) {
                        ids.remove(&shared);
                    }
                    if ids.is_empty() {
                        return;
                    }
                }
            }
            let selected: Vec<_> = state
                .client_gadgets
                .iter()
                .filter_map(|(&wire, g)| (g.owner == entity && ids.contains(&g.gadget)).then_some(wire))
                .collect();
            for wire in selected {
                self.forget_monster_client_gadget(wire);
                self.chat
                    .legends
                    .pending_native_events
                    .push(Event::MonsterClientGadgetKilled { entity: wire });
            }
        }

        fn remember_projectile_summon(&mut self, slot: (u32, u32, u32), origin: u32, name: u32, index: i32) {
            let now = Instant::now();
            let encounter = &mut self.chat.legends.encounter;
            encounter.pending_summons.remove(&slot);
            if origin == slot.0 || index < 0 {
                return;
            }
            let Some(g) = self.native_owned_gadget(origin) else {
                return;
            };
            let Some(deadline) = g.expires.filter(|end| *end > now) else {
                return;
            };
            let Some(parent) = self.chat.spawned.iter().find(|m| m.entity_id == slot.0) else {
                return;
            };
            if g.owner != slot.0
                || !catalog().owns_gadget(parent.monster_id, g.gadget)
                || !catalog().gadget_ability(g.gadget, name)
            {
                return;
            }
            let data = catalog();
            let Some(root) = data.ability_by_hash(name) else {
                return;
            };
            let Some((key, modifier)) = root["modifiers"].as_object().and_then(|m| m.iter().nth(index as usize))
            else {
                return;
            };
            let Some(duration) = modifier["duration"].as_f64().filter(|d| d.is_finite() && *d > 0.) else {
                return;
            };
            let mut routes = data.native_routes.iter().filter(|r| {
                root["abilityName"] == r.ability
                    && r.definition["$type"] == "Summon"
                    && r.pointer.starts_with(&format!("/modifiers/{key}/onRemoved/"))
            });
            let Some(route) = routes.next() else {
                return;
            };
            if routes.next().is_some() {
                return;
            }
            let pending = &mut self.chat.legends.encounter.pending_summons;
            pending.retain(|_, p| p.deadline > now);
            if pending.len() < 256
                && let Ok(dt) = Duration::try_from_secs_f64(duration)
                && let Some(end) = deadline.checked_add(dt)
            {
                pending.insert(
                    slot,
                    super::encounter::PendingSummon {
                        wire: origin,
                        name,
                        local: route.local_id,
                        deadline: end,
                    },
                );
            }
        }

        pub(crate) fn remove_stygian_ability(&mut self, entity: u32, ability: u32) {
            if ability == 0 || !self.native_legend_exists(entity) {
                return;
            }
            let instances: Vec<_> = self
                .chat
                .legends
                .scoped_abilities
                .range((entity, ability, 0)..=(entity, ability, u32::MAX))
                .filter_map(|(&(_, _, id), &(_, owner))| (owner == entity).then_some(id))
                .collect();
            for modifier in instances {
                self.observe_native_modifier(entity, ability, modifier, 0, 1, None, Some(entity));
            }
            self.chat.legends.native_abilities.remove(&(entity, ability));
        }

        pub(super) fn observe_native_modifier(
            &mut self,
            entity: u32,
            ability: u32,
            modifier: u32,
            config: i32,
            action: i32,
            name: Option<u32>,
            source: Option<u32>,
        ) {
            if action == 1 {
                let state = &self.chat.legends;
                let mut slots = state
                    .scoped_abilities
                    .range((entity, 0, 0)..=(entity, u32::MAX, u32::MAX))
                    .filter(|((_, a, mid), (_, origin))| {
                        *mid == modifier && (ability == 0 || ability == *a) && source.is_none_or(|s| s == *origin)
                    });
                let Some((&slot, &(hash, owner))) = slots.next() else {
                    return;
                };
                if slots.next().is_some() {
                    return;
                }
                if owner == entity
                    && let Some(&index) = state.native_modifier_configs.get(&slot)
                {
                    if let Some(root) = catalog().ability_by_hash(hash)
                        && let Some(rules) = root["abilityName"]
                            .as_str()
                            .and_then(|n| catalog().property_sources.get(n))
                        && let Some(key) = root["modifiers"].as_object().and_then(|m| m.keys().nth(index as usize))
                        && (rules.startup.contains(key)
                            || rules.targets.contains(key)
                            || rules.links.contains_key(key))
                    {
                        self.chat.legends.removed_passives.insert((entity, hash, index));
                    }
                    self.mare_modifier(entity, hash, index, false);
                    self.shield_transition(slot, (hash, index), false);
                    self.encounter_modifier(slot, hash, index, false);
                }
                self.remove_modifier_projectiles(slot);
                let state = &mut self.chat.legends;
                state.native_modifier_configs.remove(&slot);
                state.native_hp_locks.remove(&slot);
                state.scoped_abilities.remove(&slot);
                return;
            }
            if self.spawned_monster_level(entity).is_none() {
                return;
            }
            let Some(name) = name
                .filter(|hash| *hash != astralia_protocol::resource::ability_hash("Default"))
                .or_else(|| self.native_monster_ability(entity, ability))
            else {
                return;
            };
            let origin = source.unwrap_or(entity);
            let valid = if let Some(origin) = self.chat.spawned.iter().find(|row| row.entity_id == origin) {
                catalog().accepts(origin.monster_id, name)
            } else {
                self.native_owned_gadget(origin)
                    .is_some_and(|g| catalog().gadget_ability(g.gadget, name))
            };
            let owned_gadget = self
                .native_owned_gadget(origin)
                .is_some_and(|gadget| gadget.owner == entity);
            if !valid
                || ability == 0
                || modifier == 0
                || action != 0
                || (origin != entity && !owned_gadget && !catalog().modifier_can_affect_other(name, config))
            {
                return;
            }
            self.chat
                .legends
                .scoped_abilities
                .retain(|(id, _, _), _| self.chat.spawned.iter().any(|m| m.entity_id == *id));
            let slot = (entity, ability, modifier);
            if !self.chat.legends.scoped_abilities.contains_key(&slot)
                && self
                    .chat
                    .legends
                    .scoped_abilities
                    .keys()
                    .filter(|(id, _, _)| *id == entity)
                    .count()
                    >= 256
            {
                return;
            }
            self.remember_projectile_summon((entity, ability, modifier), origin, name, config);
            let fresh = self.chat.legends.scoped_abilities.get(&slot) != Some(&(name, origin))
                || self.chat.legends.native_modifier_configs.get(&slot) != Some(&config);
            if fresh && owned_gadget && origin != entity {
                self.note_return_impact(entity, origin, name, config);
            }
            self.chat.legends.native_hp_locks.remove(&slot);
            if origin == entity && fresh {
                self.chat.legends.removed_passives.remove(&(entity, name, config));
                let data = catalog();
                if (!data.hp_rearm.is_empty() || !data.attachment_children.is_empty())
                    && let Some(root) = data.ability_by_hash(name)
                    && let Some(ability_name) = root["abilityName"].as_str()
                    && let Some(key) = root["modifiers"]
                        .as_object()
                        .and_then(|m| m.keys().nth(config as usize))
                {
                    if let Some(values) = data.hp_rearm.get(ability_name).and_then(|r| r.get(key)) {
                        for (k, &v) in values {
                            self.chat.legends.globals.insert((entity, super::hash(k)), v);
                        }
                    }
                    if let Some(ids) = data.attachment_children.get(ability_name).and_then(|r| r.get(key))
                        && let Some(parent) = self.chat.spawned.iter().find(|m| m.entity_id == entity)
                    {
                        let owned: Vec<_> = ids
                            .iter()
                            .copied()
                            .filter(|&id| data.owns_gadget(parent.monster_id, id))
                            .collect();
                        let removed = self.retire_selected_gadgets(entity, &owned);
                        self.chat.legends.pending_native_events.extend(removed);
                    }
                }
                self.mare_modifier(entity, name, config, true);
                self.chat.legends.encounter.start_modifier(entity, name, config);
                self.shield_transition(slot, (name, config), true);
                self.encounter_modifier(slot, name, config, true);
                if self.spawned_monster_level(entity).is_none() {
                    return;
                }
            }
            self.chat
                .legends
                .scoped_abilities
                .insert((entity, ability, modifier), (name, origin));
            self.chat
                .legends
                .native_modifier_configs
                .insert((entity, ability, modifier), config);
            if origin == entity
                && self.is_stygian_ice_guardian(entity)
                && name == astralia_protocol::resource::ability_hash("Monster_Magbeast_Steppenwolf_Ice_IceShield")
            {
                self.chat.legends.native_abilities.insert((entity, ability), name);
            }
            if owned_gadget && config >= 0 {
                self.metatron_star_hit(entity, name, config as usize, Instant::now());
            }
            if origin == entity && config >= 0 {
                self.metatron_modifier(entity, name, config as usize);
                let locked = catalog()
                    .ability_by_hash(name)
                    .and_then(|a| a["modifiers"].as_object())
                    .and_then(|m| m.values().nth(config as usize))
                    .is_some_and(|m| matches!(m["state"].as_str(), Some("LockHP" | "Invincible")));
                if locked {
                    self.chat.legends.native_hp_locks.insert(slot);
                }
            }
        }
        pub fn monster_scoped_action(
            &mut self,
            entity: u32,
            ability: u32,
            modifier: u32,
            local: u32,
        ) -> Option<Event> {
            if let Some(&(name, source)) = self.chat.legends.scoped_abilities.get(&(entity, ability, modifier)) {
                let parent = *self.chat.spawned.iter().find(|m| m.entity_id == entity)?;
                if source != entity && !self.native_owned_gadget(source).is_some_and(|g| g.owner == entity) {
                    return None;
                }
                if catalog()
                    .route(name, self.encounter_local(entity, name, local)?)
                    .is_some_and(|r| r.definition["$type"] == "Summon")
                {
                    if source != entity {
                        return None;
                    }
                    let rot = self
                        .entities
                        .handle_by_id(entity)
                        .and_then(|h| self.entities.rotation(h))
                        .unwrap_or(Vec3 { x: 0., y: 0., z: 0. });
                    return self.monster_scoped_summon(entity, ability, modifier, local, parent.position, rot);
                }
                if source == entity
                    && let Some(event) = self.stygian_native_remove_children(entity, name, local)
                {
                    return Some(event);
                }
                if source == entity
                    && let Some(event) = self.native_metatron_teleport(entity, name, local)
                {
                    return Some(event);
                }
                if source == entity && self.note_metatron_death_wave(entity, name, local) {
                    return None;
                }
                if source == entity {
                    let (handled_s03, event_s03) = self.handle_metatron_s03_action(entity, name, local);
                    if handled_s03 {
                        return event_s03;
                    }
                }
                let action = if source == entity {
                    self.encounter_action(entity, name, local)?
                } else {
                    let canonical = self.encounter_local(entity, name, local)?;
                    let action = catalog().server_action(name, canonical)?;
                    if matches!(action, NativeServerAction::LoseHp { .. })
                        && !self.claim_return_hit(source, name, canonical)
                    {
                        return None;
                    }
                    action
                };
                return match action {
                    NativeServerAction::Log(params) => Some(Event::MonsterLegendLog { entity, params }),
                    NativeServerAction::ContessaShieldBreak if source == entity => {
                        self.contessa_shield_recoil(entity)
                    }
                    NativeServerAction::ForceLeaveCombat => Some(Event::MonsterGroupEvent {
                        entity,
                        name: "ForceLeaveCombat",
                    }),
                    NativeServerAction::FinishWatcher { .. } => None,
                    NativeServerAction::LoseHp {
                        ratio,
                        current_ratio,
                        flat,
                        lethal,
                        limbo_ratio,
                    } => self.native_lose_monster_hp(entity, ratio, current_ratio, flat, lethal, limbo_ratio),
                    NativeServerAction::HealHp { ratio, flat } if source == entity => {
                        self.native_heal_monster(entity, ratio, flat)
                    }
                    NativeServerAction::KillStygianGuardian if source == entity => {
                        self.stygian_guardian_self_kill(entity)
                    }
                    NativeServerAction::KillChildren { monster_id } if source == entity => {
                        self.native_kill_summoned_children(entity, monster_id)
                    }
                    NativeServerAction::KillSelfMonster if source == entity => {
                        self.native_kill_self_monster(entity)
                    }
                    NativeServerAction::CopyGlobalOverride { key, override_key } => {
                        let value = self.chat.legends.globals.get(&(entity, key)).copied().unwrap_or(0.0);
                        Some(if source == entity {
                            Event::MonsterHpOverride {
                                entity,
                                ability,
                                key: override_key,
                                value,
                            }
                        } else {
                            Event::MonsterAbilityOverride {
                                entity: source,
                                ability,
                                key: override_key,
                                value,
                            }
                        })
                    }
                    NativeServerAction::SyncHpGlobal { maximum, key } => {
                        let value = if maximum {
                            parent.stats[0]
                        } else {
                            self.chat.health.get(&entity).copied().unwrap_or(parent.stats[0])
                        };
                        self.chat.legends.globals.insert((entity, key), value);
                        Some(if source == entity {
                            Event::MonsterHpOverride {
                                entity,
                                ability,
                                key,
                                value,
                            }
                        } else {
                            Event::MonsterAbilityOverride {
                                entity: source,
                                ability,
                                key,
                                value,
                            }
                        })
                    }
                    _ => None,
                };
            }
            self.monster_server_action(entity, ability, local)
        }
        fn projectile_gadget_action(&self, wire: u32, instance: u32, local: u32) -> Option<(u32, u32)> {
            use astralia_protocol::resource::legend_actions::LegendActions;
            let origin = self.native_owned_gadget(wire)?;
            let owner = self.monster_projectile_owner(wire)?;
            let parent = self.chat.spawned.iter().find(|m| m.entity_id == owner)?;
            if !catalog().owns_gadget(parent.monster_id, origin.gadget) {
                return None;
            }
            let data = catalog();
            let name = match self.chat.legends.gadget_abilities.get(&(wire, instance)) {
                Some(&name) => name,
                None => {
                    if instance != 1 {
                        return None;
                    }
                    let rows =
                        data.gadgets.get(&origin.gadget.to_string())?["definition"]["abilities"].as_array()?;
                    let [only] = rows.as_slice() else { return None };
                    super::hash(only["abilityName"].as_str()?)
                }
            };
            if !data.gadget_ability(origin.gadget, name) {
                return None;
            }
            let lookup = |key: &str| self.chat.legends.globals.get(&(owner, super::hash(key))).copied();
            let mut selected = None;
            for op in data.ability_by_hash(name)?["onAbilityStart"].as_array()? {
                if op["$type"] != "Predicated" || op["target"] != "Owner" || op.get("predicates").is_some() {
                    continue;
                }
                let predicates = op["targetPredicates"].as_array()?;
                let mut pass = true;
                for predicate in predicates {
                    if predicate["target"] != "Target" {
                        return None;
                    }
                    pass &= LegendActions::global_predicate(predicate, &lookup)?;
                }
                let branch = if pass { "successActions" } else { "failActions" };
                for trigger in op[branch].as_array()? {
                    if trigger["$type"] != "TriggerAbility"
                        || trigger["target"] != "Owner"
                        || trigger.get("predicates").is_some()
                    {
                        continue;
                    }
                    let ability = super::hash(trigger["abilityName"].as_str()?);
                    if !data.accepts(parent.monster_id, ability) {
                        continue;
                    }
                    let Some(route) = data.route(ability, local) else {
                        continue;
                    };
                    if route.definition["$type"] != "CreateGadget"
                        || route.definition["target"] != "Target"
                        || route.definition["born"]["$type"] != "ConfigBornByTarget"
                        || route.definition.get("predicates").is_some()
                        || data.route_predicates(route, &lookup) != Some(true)
                        || !data.owns_gadget(
                            parent.monster_id,
                            u32::try_from(route.definition["gadgetID"].as_u64()?).ok()?,
                        )
                    {
                        continue;
                    }
                    if selected.replace((owner, ability)).is_some() {
                        return None;
                    }
                }
            }
            selected
        }

        pub fn monster_create_gadget(
            &mut self,
            entity: u32,
            ability: u32,
            local: u32,
            position: Vec3,
            rotation: Vec3,
        ) -> Option<Event> {
            self.monster_create_gadget_event(entity, 0, ability, local, position, rotation)
        }

        pub(crate) fn monster_create_gadget_event(
            &mut self,
            origin: u32,
            event: u32,
            ability: u32,
            local: u32,
            position: Vec3,
            rotation: Vec3,
        ) -> Option<Event> {
            if ability == 0 || local == 0 {
                return None;
            }
            let projectile = matches!(origin >> 27, 4 | 20);
            let (entity, name) = if projectile {
                self.projectile_gadget_action(origin, ability, local)?
            } else {
                let name = self.native_monster_ability(origin, ability)?;
                (origin, name)
            };
            let local = self.encounter_local(entity, name, local)?;
            let action = catalog().server_action(name, local).or_else(|| {
                let [from, to] = runtime_rules().stage_gadget_redirect;
                if name != super::hash("Monster_Metatron_S01_StageControl") || local != from {
                    return None;
                }
                catalog().server_action(name, to)
            });
            let NativeServerAction::CreateGadget {
                gadget,
                by_server,
                lifetime,
            } = action?
            else {
                return None;
            };
            if !by_server
                || !position.within_bounds(MAX_TRANSFORM_COMPONENT)
                || !rotation.within_bounds(MAX_TRANSFORM_COMPONENT)
            {
                return None;
            }
            if gadget == runtime_rules().metatron_s01_flower {
                return self.spawn_metatron_flower(entity);
            }
            if let Some(zone) = astralia_protocol::resource::legend_actions::metatron_trial_gadget_zone(gadget)
                && self.chat.quest_encounter == Some((runtime_rules().opening_battle, entity))
                && self.chat.legends.metatron_arrived != Some((entity, zone))
            {
                return None;
            }
            let parent = self.chat.spawned.iter().find(|m| m.entity_id == entity)?;
            let bound = if parent.monster_id == runtime_rules().metatron_s03 {
                400.
            } else {
                100.
            };
            if (position.x - parent.position.x).abs() > bound
                || (position.y - parent.position.y).abs() > bound
                || (position.z - parent.position.z).abs() > bound
            {
                return None;
            }
            let birth = (event != 0 || projectile).then_some(GadgetBirth::Ability {
                origin,
                ability,
                local,
                event,
            });
            self.spawn_native_gadget_at(entity, gadget, position, rotation, lifetime, birth)
        }

        pub(super) fn spawn_owned_native_gadget(
            &mut self,
            entity: u32,
            gadget: u32,
            position: Vec3,
            rotation: Vec3,
            lifetime: Option<f32>,
        ) -> Option<Event> {
            self.spawn_native_gadget_at(entity, gadget, position, rotation, lifetime, None)
        }

        fn spawn_native_gadget_at(
            &mut self,
            entity: u32,
            gadget: u32,
            position: Vec3,
            rotation: Vec3,
            lifetime: Option<f32>,
            birth: Option<GadgetBirth>,
        ) -> Option<Event> {
            if self.chat.legends.native_gadgets.len() >= 64
                || self.chat.legends.native_gadgets.iter().any(|(id, g)| {
                    if g.owner != entity || g.gadget != gadget {
                        return false;
                    }
                    use GadgetBirth::{Ability, Defeat};
                    match (birth, g.birth) {
                        (Some(Defeat { victim: a, .. }), Some(Defeat { victim: b, .. })) => a == b,
                        (Some(Defeat { .. }), _) | (_, Some(Defeat { .. })) => false,
                        _ if [
                            runtime_rules().metatron_s01_revive_buff,
                            runtime_rules().metatron_s01_hour_glass,
                            runtime_rules().metatron_s01_eonothem_cube_array,
                        ]
                        .contains(&gadget) =>
                        {
                            true
                        }
                        (
                            Some(Ability {
                                origin: a, local: x, ..
                            }),
                            Some(Ability {
                                origin: b, local: y, ..
                            }),
                        ) if a != entity && b != entity => a == b && x == y,
                        (Some(Ability { origin: a, .. }), Some(Ability { origin: b, .. }))
                            if a == entity && b == entity && birth != g.birth =>
                        {
                            false
                        }
                        _ => self
                            .entities
                            .handle_by_id(*id)
                            .and_then(|h| self.entities.position(h))
                            .is_some_and(|p| {
                                (p.x - position.x).abs() < 0.01
                                    && (p.y - position.y).abs() < 0.01
                                    && (p.z - position.z).abs() < 0.01
                            }),
                    }
                })
            {
                return None;
            }
            let expires = match lifetime {
                None => None,
                Some(t) if t.is_finite() && t > 0. && t <= 3600. => {
                    let t = super::mechanics::delayed_attack_deadline(gadget).map_or(t, |bound| t.max(bound));
                    if t > 3600. {
                        return None;
                    }
                    Some(Instant::now().checked_add(Duration::from_secs_f32(t))?)
                }
                _ => return None,
            };
            let expires = if self.mare_actor(entity).is_some() {
                Self::mare_projectile_duration(gadget, false)
                    .map(|d| Instant::now() + d)
                    .or(expires)
            } else {
                expires
            };
            let id = self.chat.next_entity.max(2);
            let next = id.checked_add(1)?;
            self.entities.insert(id, position, rotation)?;
            self.chat.next_entity = next;
            self.chat.legends.native_gadgets.insert(
                id,
                OwnedGadget {
                    owner: entity,
                    birth,
                    gadget,
                    expires,
                    health: if gadget == runtime_rules().metatron_s01_revive_buff
                        && self.chat.quest_encounter == Some((runtime_rules().opening_battle, entity))
                    {
                        astralia_protocol::resource::legend_actions::metatron_quest_gadget_stats(gadget)
                            .map(|stats| stats[0])
                    } else {
                        None
                    },
                },
            );
            self.mare_record_afterimage(entity, gadget);
            Some(Event::MonsterGadgetBorn {
                on_kill: match birth {
                    Some(GadgetBirth::Defeat { rule, .. }) => Some(rule),
                    _ => None,
                },
                entity: id,
                gadget,
                owner: entity,
                position,
                rotation,
            })
        }
        pub fn observe_monster_client_gadget(&mut self, owner: u32, entity: u32, gadget: u32, position: Vec3) {
            let Some(parent) = self.chat.spawned.iter().find(|m| m.entity_id == owner) else {
                return;
            };
            if self.chat.quest_encounter == Some((runtime_rules().opening_battle, owner))
                && let Some(zone) = astralia_protocol::resource::legend_actions::metatron_trial_gadget_zone(gadget)
                && self.chat.legends.metatron_arrived != Some((owner, zone))
            {
                return;
            }
            let origin = if [
                runtime_rules().metatron_s01_eonothem_cube01,
                runtime_rules().metatron_s01_eonothem_cube02,
            ]
            .contains(&gadget)
                && self.chat.quest_encounter == Some((runtime_rules().opening_battle, owner))
                && self.chat.legends.metatron_arrived == Some((owner, 4))
            {
                astralia_core::domain::arena_stage_arrival()
            } else {
                parent.position
            };
            let bound = if parent.monster_id == runtime_rules().metatron_s03 {
                400.
            } else {
                100.
            };
            if entity >> 27 != 20
                || entity & 0x07ff_ffff == 0
                || !position.within_bounds(MAX_TRANSFORM_COMPONENT)
                || (position.x - origin.x).abs() > bound
                || (position.y - origin.y).abs() > bound
                || (position.z - origin.z).abs() > bound
            {
                return;
            }
            let Some(raw) = catalog().gadgets.get(&gadget.to_string()) else {
                return;
            };
            let mare = self.mare_gadget(parent, gadget);
            let level_actor = self.chat.quest_encounter.is_some_and(|(_, entity)| entity == owner);
            let owned = catalog().observes_gadget(parent.monster_id, gadget, level_actor)
                || self.chat.legends.native_gadgets.values().any(|g| {
                    g.owner == owner
                        && g.expires.is_none_or(|end| end > Instant::now())
                        && catalog().triggers_projectile(g.gadget, gadget)
                });
            if !owned {
                return;
            }
            let infinite =
                astralia_protocol::resource::legend_actions::timer_is_infinite(&raw["definition"]["timer"]);
            let expires = if infinite {
                None
            } else {
                match raw["definition"]["timer"]["lifeTime"].as_f64() {
                    None => None,
                    Some(seconds) if seconds.is_finite() && seconds > 0. && seconds <= 3600. => {
                        let Some(deadline) = Instant::now().checked_add(Duration::from_secs_f64(seconds)) else {
                            return;
                        };
                        Some(deadline)
                    }
                    _ => return,
                }
            };
            if self.chat.legends.client_gadgets.len() >= 256
                || self.chat.legends.client_gadgets.contains_key(&entity)
            {
                return;
            }
            let health = if ((runtime_rules().metatron_s03_constrain_sting01
                ..=runtime_rules().metatron_s03_constrain_sting03)
                .contains(&gadget)
                || [runtime_rules().metatron_s03_sting].contains(&gadget))
                && self.chat.quest_encounter == Some((runtime_rules().final_battle, owner))
            {
                astralia_protocol::resource::legend_actions::metatron_quest_gadget_stats(gadget)
                    .map(|stats| stats[0])
            } else {
                None
            };
            let expires = if mare {
                Self::mare_projectile_duration(gadget, false)
                    .map(|d| Instant::now() + d)
                    .or(expires)
            } else {
                expires
            };
            self.chat.legends.client_gadgets.insert(
                entity,
                OwnedGadget {
                    birth: None,
                    owner,
                    gadget,
                    expires,
                    health,
                },
            );
            self.mare_record_afterimage(owner, gadget);
            self.metatron_s03_gadget_seen(owner, entity, gadget, Instant::now());
        }
        pub fn legend_gadget_ability(&mut self, entity: u32, ability: u32, name_hash: u32) {
            let Some(g) = self.native_owned_gadget(entity) else {
                return;
            };
            if ability == 0 || !catalog().gadget_ability(g.gadget, name_hash) {
                return;
            }
            if self
                .chat
                .legends
                .gadget_abilities
                .keys()
                .filter(|(id, _)| *id == entity)
                .count()
                >= 32
            {
                return;
            }
            self.chat.legends.gadget_abilities.insert((entity, ability), name_hash);
        }
        pub fn legend_gadget_action(&mut self, entity: u32, ability: u32, local: u32) -> Option<Event> {
            let &OwnedGadget {
                owner,
                gadget: resource,
                ..
            } = self.native_owned_gadget(entity)?;
            if !self.chat.spawned.iter().any(|m| m.entity_id == owner) {
                return None;
            }
            let name = *self.chat.legends.gadget_abilities.get(&(entity, ability))?;
            if resource == runtime_rules().metatron_s01_revive_buff
                && name == super::hash("Metatron_S01_ReviveBuff_CommonSettings")
                && local == runtime_rules().star_call
                && self.chat.quest_encounter == Some((runtime_rules().opening_battle, owner))
                && self.chat.legends.metatron_arrived == Some((owner, 2))
            {
                self.complete_metatron_death(owner, Instant::now());
            }
            let local = self.encounter_local(owner, name, local)?;
            let route = catalog().route(name, local)?;
            let action = if catalog().gadget_ability(resource, name) && catalog().kills_own_caster(route, resource)
            {
                if let Some(delay) = route.definition.get("duration") {
                    let delay = Duration::try_from_secs_f64(delay.as_f64()?).ok()?;
                    if !delay.is_zero() {
                        let deadline = Instant::now().checked_add(delay)?;
                        let g = if entity >> 27 == 4 {
                            self.chat.legends.native_gadgets.get_mut(&(entity & 0x07ff_ffff))?
                        } else {
                            self.chat.legends.client_gadgets.get_mut(&entity)?
                        };
                        g.expires = Some(g.expires.map_or(deadline, |prior| prior.min(deadline)));
                        return None;
                    }
                }
                NativeServerAction::KillLocalSelf { gadget: resource }
            } else if route.definition["$type"] == "KillSelf"
                && route.definition.get("otherTargets").is_none()
                && route.definition.get("target").is_none_or(|v| v == "Self")
                && astralia_protocol::resource::legend_actions::kill_self_allowlist(&route.definition)
                    .is_some_and(|list| list.iter().any(|id| id.as_u64() == Some(resource.into())))
                && catalog().gadget_ability(resource, name)
            {
                NativeServerAction::KillLocalSelf { gadget: resource }
            } else {
                catalog().server_action(name, local)?
            };
            match action {
                NativeServerAction::CopyGlobalOverride { key, override_key } => {
                    let value = *self.chat.legends.globals.get(&(entity, key))?;
                    self.chat
                        .legends
                        .gadget_overrides
                        .insert((entity, ability, override_key), value);
                    Some(Event::MonsterAbilityOverride {
                        entity,
                        ability,
                        key: override_key,
                        value,
                    })
                }
                NativeServerAction::KillLocalSelf { gadget } if gadget == resource => {
                    if entity >> 27 == 4 {
                        if resource == runtime_rules().metatron_s01_revive_buff
                            && local == runtime_rules().revive_call
                            && self.metatron_death_succeeded(owner)
                        {
                            return None;
                        }
                    }
                    self.retire_owned_gadget(owner, entity)
                }
                _ => None,
            }
        }
        pub fn legend_gadget_target_action(
            &mut self,
            entity: u32,
            ability: u32,
            local: u32,
            target: u32,
        ) -> Option<Event> {
            let source = self.chat.legends.client_gadgets.get(&entity)?;
            let name = *self.chat.legends.gadget_abilities.get(&(entity, ability))?;
            let route = catalog().route(name, local)?;
            if route.ability != "Monster_Litolestes_Spine_Init"
                || local != runtime_rules().spine_call
                || route.definition["$type"] != "KillSelf"
                || entity == target
            {
                return None;
            }
            let selector = &catalog().abilities[&route.ability]["modifiers"]["Monster_Litolestes_Spine_DelayCheckScene"]
                ["onRemoved"][1]["otherTargets"];
            if selector["campTargetType"] != "AllExceptSelf"
                || selector["shapeName"] != "CircleR4H2"
                || !astralia_protocol::resource::legend_actions::kill_self_allowlist(&route.definition)
                    .is_some_and(|ids| {
                        ids.len() == 1 && ids[0].as_u64() == Some(u64::from(runtime_rules().litolestes_spine))
                    })
            {
                return None;
            }
            let victim = self.chat.legends.client_gadgets.get(&target)?;
            if source.gadget != runtime_rules().litolestes_spine
                || victim.gadget != runtime_rules().litolestes_spine
                || !self.native_legend_exists(source.owner)
                || !self.native_legend_exists(victim.owner)
            {
                return None;
            }
            self.forget_monster_client_gadget(target);
            Some(Event::MonsterClientGadgetKilled { entity: target })
        }
        pub fn forget_monster_client_gadget(&mut self, entity: u32) {
            self.chat
                .legends
                .metatron_action_times
                .retain(|(wire, _, _), _| *wire != entity);
            if let Some(gadget) = self.chat.legends.client_gadgets.remove(&entity)
                && gadget.gadget == runtime_rules().metatron_s03_barrier
                && self.chat.quest_encounter == Some((runtime_rules().final_battle, gadget.owner))
                && !self
                    .chat
                    .legends
                    .client_gadgets
                    .values()
                    .any(|g| g.owner == gadget.owner && g.gadget == gadget.gadget)
            {
                self.chat.legends.metatron_s03_barrier = None;
            }
            self.chat.legends.globals.retain(|(id, _), _| *id != entity);
            self.chat.legends.gadget_overrides.retain(|(id, _, _), _| *id != entity);
            self.chat.legends.gadget_abilities.retain(|(id, _), _| *id != entity);
            self.chat
                .legends
                .scoped_abilities
                .retain(|_, (_, source)| *source != entity);
        }
        pub(super) fn retire_owned_gadget(&mut self, owner: u32, wire: u32) -> Option<Event> {
            if self.native_owned_gadget(wire)?.owner != owner {
                return None;
            }
            if wire >> 27 != 4 {
                self.forget_monster_client_gadget(wire);
                return Some(Event::MonsterClientGadgetKilled { entity: wire });
            }
            let id = wire & 0x07ff_ffff;
            self.chat.legends.native_gadgets.remove(&id)?;
            if let Some(handle) = self.entities.handle_by_id(id) {
                self.entities.remove(handle);
            }
            self.chat.legends.gadget_abilities.retain(|(key, _), _| *key != wire);
            self.chat.legends.gadget_overrides.retain(|(key, _, _), _| *key != wire);
            self.chat.legends.globals.retain(|(key, _), _| *key != wire);
            self.chat
                .legends
                .scoped_abilities
                .retain(|_, (_, source)| *source != wire);
            Some(Event::MonsterGadgetRemoved { entity: id })
        }
        pub fn monster_target_action(
            &mut self,
            entity: u32,
            ability: u32,
            local: u32,
            target: u32,
        ) -> Option<Event> {
            let name = self.native_monster_ability(entity, ability)?;
            let local = self.encounter_local(entity, name, local)?;
            let resource = self.native_owned_gadget(target)?.gadget;
            match catalog().server_action(name, local) {
                Some(NativeServerAction::KillSpine) if resource == runtime_rules().litolestes_spine => {}
                Some(NativeServerAction::KillSelectedGadget { gadget }) if resource == gadget => {}
                None if catalog()
                    .selected_child_gadgets(catalog().route(name, local)?)
                    .is_some_and(|ids| ids.contains(&resource)) => {}
                _ => return None,
            }
            self.retire_owned_gadget(entity, target)
        }
        pub fn monster_selected_gadget_actions(
            &mut self,
            entity: u32,
            ability: u32,
            modifier: u32,
            local: u32,
        ) -> Option<Vec<Event>> {
            let name = self
                .chat
                .legends
                .scoped_abilities
                .get(&(entity, ability, modifier))
                .filter(|(_, source)| *source == entity)
                .map(|(name, _)| *name)
                .or_else(|| self.native_monster_ability(entity, ability))?;
            let local = self.encounter_local(entity, name, local)?;
            let route = catalog().route(name, local)?;
            if !matches!(route.definition["$type"].as_str(), Some("KillGadgetV2" | "KillSelf")) {
                return None;
            }
            let resources = match catalog().server_action(name, local) {
                Some(NativeServerAction::KillSelectedGadget { gadget }) => vec![gadget],
                None => catalog().selected_child_gadgets(route)?,
                _ => return None,
            };
            if !self.native_legend_exists(entity) {
                return None;
            }
            Some(self.retire_selected_gadgets(entity, &resources))
        }

        pub(super) fn retire_selected_gadgets(&mut self, entity: u32, resources: &[u32]) -> Vec<Event> {
            let selected: Vec<_> = self
                .chat
                .legends
                .client_gadgets
                .iter()
                .filter_map(|(&id, row)| (row.owner == entity && resources.contains(&row.gadget)).then_some(id))
                .chain(self.chat.legends.native_gadgets.iter().filter_map(|(&id, row)| {
                    (row.owner == entity && resources.contains(&row.gadget)).then_some((4 << 27) | id)
                }))
                .collect();
            selected
                .into_iter()
                .filter_map(|id| self.retire_owned_gadget(entity, id))
                .collect()
        }
        pub(crate) fn clear_monster_gadgets(&mut self) {
            self.stamina.set_encounter_cost_ratio(0., Instant::now());
            for id in self.chat.legends.native_gadgets.keys() {
                if let Some(handle) = self.entities.handle_by_id(*id) {
                    self.entities.remove(handle);
                }
            }
            self.chat.legends.native_gadgets.clear();
            self.chat.legends.native_summons.clear();
            let client_ids: std::collections::BTreeSet<_> =
                self.chat.legends.client_gadgets.keys().copied().collect();
            self.chat.legends.globals.retain(|(id, _), _| !client_ids.contains(id));
            self.chat.legends.client_gadgets.clear();
            self.chat.legends.gadget_abilities.clear();
            self.chat.legends.gadget_overrides.clear();
        }

        pub fn tick_monster_gadgets(&mut self, now: Instant, out: &mut Vec<Event>) {
            self.mare_tick(now);
            self.tick_encounter_effects(now);
            if !self.chat.legends.encounter.expiring_summons.is_empty() {
                let state = &mut self.chat.legends;
                let mut due = Vec::new();
                state.encounter.expiring_summons.retain(|&id, deadline| {
                    if !state
                        .native_summons
                        .iter()
                        .any(|(&(owner, _), &child)| Some(owner) == self.stygian.boss_entity && child == id)
                    {
                        return false;
                    }
                    if *deadline > now {
                        return true;
                    }
                    due.push(id);
                    false
                });
                if let Some(event) = self.expire_stygian_summons(due) {
                    out.push(event);
                }
            }
            if let Some(boss) = self.stygian.boss_entity {
                self.sync_summon_modifiers(boss);
            }
            if let Some(event) = self.observe_metatron_trial_arrival() {
                out.push(event);
            }
            out.append(&mut self.chat.legends.pending_native_events);
            if let Some((owner, 0, started)) = self.chat.legends.metatron_trial
                && now.saturating_duration_since(started) >= Duration::from_secs(25)
                && let Some(event) = self.metatron_stage_teleport(owner, 1)
            {
                out.push(event);
            }
            if let Some((owner, next, at)) = self.chat.legends.metatron_next_trial
                && now >= at
            {
                self.chat.legends.metatron_next_trial = None;
                if let Some(event) = self.metatron_stage_teleport(owner, next) {
                    out.append(&mut self.chat.legends.pending_native_events);
                    out.push(event);
                }
            }
            if let Some((owner, 5, _)) = self.chat.legends.metatron_trial
                && self.chat.legends.metatron_arrived == Some((owner, 5))
                && let Some(weak_at) = self.chat.legends.metatron_stage2_weak_at
                && now.saturating_duration_since(weak_at) >= Duration::from_secs(5)
            {
                self.chat.legends.metatron_stage2_weak_at = None;
                self.set_metatron_global(owner, "_MONSTER_METATRON_S01_STAGE_", 2.);
                out.append(&mut self.chat.legends.pending_native_events);
            }
            self.tick_other_metatron_zones(now, out);
            self.tick_metatron_life(now, out);
            self.tick_metatron_s03(now, out);
            out.append(&mut self.chat.legends.pending_native_events);
            let removed: Vec<_> = self
                .chat
                .legends
                .client_gadgets
                .iter()
                .filter_map(|(&id, g)| {
                    ((g.gadget != astralia_protocol::resource::ores::STAR_SUPERCONDUCTOR_FIELD.id
                        && !self.chat.spawned.iter().any(|m| m.entity_id == g.owner))
                        || g.expires.is_some_and(|deadline| now >= deadline))
                    .then_some(id)
                })
                .collect();
            for entity in removed {
                let owner_missing = self
                    .chat
                    .legends
                    .client_gadgets
                    .get(&entity)
                    .is_some_and(|g| !self.chat.spawned.iter().any(|m| m.entity_id == g.owner));
                self.forget_monster_client_gadget(entity);
                if owner_missing {
                    out.push(Event::MonsterClientGadgetKilled { entity });
                }
            }

            let removed: Vec<_> = self
                .chat
                .legends
                .native_gadgets
                .iter()
                .filter_map(|(&id, g)| {
                    ((g.gadget != astralia_protocol::resource::ores::STAR_SUPERCONDUCTOR_FIELD.id
                        && !self.chat.spawned.iter().any(|m| m.entity_id == g.owner))
                        || g.expires.is_some_and(|deadline| now >= deadline))
                    .then_some(id)
                })
                .collect();
            for id in removed {
                self.chat.legends.native_gadgets.remove(&id);
                if let Some(handle) = self.entities.handle_by_id(id) {
                    self.entities.remove(handle);
                }
                out.push(Event::MonsterGadgetRemoved { entity: id });
            }
            let live: std::collections::BTreeSet<_> = self.chat.spawned.iter().map(|m| m.entity_id).collect();
            let state = &mut self.chat.legends;
            state.contessa_shield_outcomes.retain(|entity, _| live.contains(entity));
            state.abyss_wards.retain(|entity, _| live.contains(entity));
            state.native_abilities.retain(|(id, _), _| live.contains(id));
            state.native_hp_locks.retain(|(id, _, _)| live.contains(id));
            state
                .native_modifier_configs
                .retain(|key, _| state.scoped_abilities.contains_key(key) && live.contains(&key.0));
            state.completed_watchers.retain(|(id, _)| live.contains(id));
            state.actor_health.retain(|id, _| live.contains(id));
            state.removed_passives.retain(|&(id, _, _)| live.contains(&id));
            state
                .native_summons
                .retain(|(owner, _), child| live.contains(owner) && live.contains(child));
            state.scoped_abilities.retain(|(id, _, _), (_, source)| {
                live.contains(id)
                    && (*source == *id
                        || state.client_gadgets.contains_key(source)
                        || (*source >> 27 == 4 && state.native_gadgets.contains_key(&(*source & 0x07ff_ffff))))
            });
            state.globals.retain(|(id, _), _| {
                live.contains(id)
                    || state.client_gadgets.contains_key(id)
                    || (*id >> 27 == 4 && state.native_gadgets.contains_key(&(*id & 0x07ff_ffff)))
            });
            state.gadget_abilities.retain(|(id, _), _| {
                state.client_gadgets.contains_key(id)
                    || (*id >> 27 == 4 && state.native_gadgets.contains_key(&(*id & 0x07ff_ffff)))
            });
            state.gadget_overrides.retain(|(id, _, _), _| {
                state.client_gadgets.contains_key(id)
                    || (*id >> 27 == 4 && state.native_gadgets.contains_key(&(*id & 0x07ff_ffff)))
            });
        }
    }
}

mod mare {
    use super::hash;
    use crate::settings::current as runtime_rules;
    use crate::world::World;
    use astralia_core::domain::SpawnedMonster;
    use astralia_protocol::resource::legend_actions::{LegendActions, catalog};
    use serde_json::Value;

    use std::time::{Duration, Instant};

    const POWER: &str = "Monster_Samurai_Kairagi_Legend_PowerUp";
    const BREAK: &str = "Monster_Samurai_Kairagi_Lengend_DefenBreak";
    const TIME: &str = "Monster_Human_Male_Standard_Sword_Monitor_TimeControl_Logic";
    const ESCAPE: &str = "Monster_Human_Male_Standard_Sword_Monitor_TimeControl_HitEscape";

    #[derive(Debug, Default)]
    pub(super) struct Battle {
        blocked: f32,
        broken: bool,
        reset_at: Option<Instant>,
        afterimage_hp: Option<f32>,
        warp_until: Option<Instant>,
        pub(super) reflected: bool,
        recoil_display: Option<f32>,
        native_charge: bool,
        native_total: Option<f32>,
        escape_listener: bool,
        escape_until: Option<Instant>,
    }
    impl Battle {
        pub(super) fn observe(&mut self, key: u32, value: f32) {
            if key == hash("_DEFEND_SUM_ALL_DAMAGE") && value >= 0. {
                self.native_total = Some(value);
            }
            if key == hash("_CHARGEBAR_VALUE") {
                self.native_charge = true;
            }
            if key == hash("_ANGRY_STATE") && value <= 0. {
                self.blocked = 0.;
                self.native_charge = false;
            }
        }
    }

    impl World {
        fn mare_active(&self, id: u32, ability: &str, modifier: &str) -> bool {
            let state = &self.chat.legends;
            let Some(index) = catalog()
                .abilities
                .get(ability)
                .and_then(|a| a["modifiers"].as_object())
                .and_then(|mods| mods.keys().position(|k| k == modifier))
            else {
                return false;
            };
            state
                .native_modifier_configs
                .range((id, 0, 0)..=(id, u32::MAX, u32::MAX))
                .any(|(slot, &config)| {
                    config == index as i32 && state.scoped_abilities.get(slot) == Some(&(hash(ability), id))
                })
        }
        pub(crate) fn mare_block(&mut self, id: u32, damage: f32) -> bool {
            let Some(m) = self.mare_actor(id) else {
                return false;
            };
            if m.monster_id == runtime_rules().watcher_01 {
                return self.chat.legends.mare.get(&id).is_some_and(|b| b.warp_until.is_some());
            }
            if let Some(b) = self.chat.legends.mare.get(&id).filter(|b| b.broken) {
                return b.reset_at.is_some_and(|t| Instant::now() < t);
            }
            let continued = self
                .chat
                .legends
                .globals
                .get(&(id, hash("_IN_DEFEND")))
                .copied()
                .unwrap_or_default()
                > 0.;
            if !continued && !self.mare_active(id, POWER, "Monster_Samurai_Kairagi_Legend_DefendCheckAtk") {
                return false;
            }
            let state = &mut self.chat.legends;
            let b = state.mare.entry(id).or_default();
            b.blocked = (b.blocked + damage).min(m.stats[0] * 6.);
            let key = if continued {
                "_DEFEND_SUM_DAMAGE"
            } else {
                "_DEFEND_SUM_DAMAGE_FIRST"
            };
            let slot = state.globals.entry((id, hash(key))).or_default();
            *slot = (*slot + damage).min(m.stats[0] * 6.);
            true
        }
        pub(super) fn mare_record_afterimage(&mut self, id: u32, gadget: u32) {
            if gadget != runtime_rules().watcher_time_item
                || self
                    .mare_actor(id)
                    .is_none_or(|m| m.monster_id != runtime_rules().watcher_01)
            {
                return;
            }
            if let Some((hp, _)) = self.spawned_monster_hp(id) {
                let b = self.chat.legends.mare.entry(id).or_default();
                if b.warp_until.is_none() {
                    b.reflected = false;
                    b.afterimage_hp.get_or_insert(hp);
                    self.chat
                        .legends
                        .globals
                        .insert((id, hash("_HAS_TIME_AFTERIMAGE_")), 1.);
                }
            }
        }

        fn mare_restore_hp(&mut self, id: u32, target: f32) {
            if let Some((hp, _)) = self.spawned_monster_hp(id)
                && hp > 0.
                && target > hp
                && let Some(event) = self.native_heal_monster(id, 0., target - hp)
            {
                self.chat.legends.pending_native_events.push(event);
            }
        }

        fn mare_break(&mut self, m: SpawnedMonster, root: &Value) {
            let id = m.entity_id;
            let state = &mut self.chat.legends;
            let battle = state.mare.entry(id).or_default();
            if battle.broken {
                return;
            }
            battle.broken = true;
            let total = state.globals.entry((id, hash("_DEFEND_SUM_ALL_DAMAGE"))).or_default();
            *total = battle.native_total.unwrap_or(*total).max(battle.blocked);
            state.globals.insert((id, hash("_IN_DEFEND")), 0.);
            state.globals.remove(&(id, hash("_ALL_DAMAGE")));
            self.mare_actions(m, root, &root["modifiers"][BREAK]["onAdded"]);
            let delay = root["modifiers"]["Monster_Samurai_Kairagi_Legend_ResetPowerState_Delay"]["duration"]
                .as_f64()
                .unwrap_or(0.03);
            self.chat.legends.mare.entry(id).or_default().reset_at =
                Some(Instant::now() + Duration::from_secs_f64(delay));
            if let Some(&amount) = self.chat.legends.globals.get(&(id, hash("_ALL_DAMAGE")))
                && let Some((hp, _)) = self.spawned_monster_hp(id)
                && let Some(event) =
                    self.damage_monster_with_floor(id, amount.min(hp * 0.9), Some((hp * 0.1).max(1.).min(hp)))
            {
                if let astralia_core::domain::Event::MonsterHealthChanged { current, .. } = &event {
                    self.chat.legends.mare.entry(id).or_default().recoil_display = Some(hp - *current);
                }
                self.chat.legends.pending_native_events.push(event);
            }
        }

        pub(crate) fn mare_recoil_scale(&mut self, id: u32, reported: f32) -> Option<f32> {
            if !(reported.is_finite() && reported > 0.) {
                return None;
            }
            self.chat
                .legends
                .mare
                .get_mut(&id)?
                .recoil_display
                .take()
                .map(|v| v / reported)
                .filter(|s| s.is_finite() && *s > 0.)
        }

        pub(super) fn mare_projectile_duration(gadget: u32, frozen: bool) -> Option<Duration> {
            let (name, key) = match gadget {
                id if id == runtime_rules().watcher_tracking_bullet && !frozen => (
                    "Monster_Human_Male_Standard_Sword_Monitor_TrackingBullet",
                    "TrackingLifetime",
                ),
                id if id == runtime_rules().watcher_ground_wave => (
                    "Monster_Human_Male_Standard_Sword_Monitor_GroundWave",
                    if frozen {
                        "GroundWaveFrozenDuration"
                    } else {
                        "GroundWaveLifetime"
                    },
                ),
                _ => return None,
            };
            let specials = &catalog().abilities.get(name)?["abilitySpecials"];
            let mut seconds = specials[key].as_f64()?;
            if frozen {
                seconds += specials["GroundWaveFrozenEndDelay"].as_f64()?;
            }
            Duration::try_from_secs_f64(seconds).ok()
        }

        fn mare_finish_warp(&mut self, id: u32) {
            let Some(b) = self.chat.legends.mare.get_mut(&id) else {
                return;
            };
            if b.warp_until.take().is_none() {
                return;
            }
            b.escape_until = None;
            let saved = b.afterimage_hp.take();
            if self.chat.legends.globals.get(&(id, hash("_MONITOR_OUT_OF_COMBAT_"))) == Some(&1.) {
                return;
            }
            if let Some(saved) = saved {
                self.mare_restore_hp(id, saved);
            }
            for key in [
                "_HAS_TIME_AFTERIMAGE_",
                "_TIME_HIT_ESCAPE_HIT_COUNT_",
                "_CAN_WARP_TO_AFTERIMAGE_",
            ] {
                self.chat.legends.globals.insert((id, hash(key)), 0.);
            }
            let state = &self.chat.legends;
            let frozen: Vec<_> = state
                .client_gadgets
                .iter()
                .map(|(&wire, g)| (wire, g))
                .chain(
                    state
                        .native_gadgets
                        .iter()
                        .map(|(&instance, g)| ((4 << 27) | instance, g)),
                )
                .filter_map(|(wire, g)| {
                    (g.owner == id
                        && g.gadget == runtime_rules().watcher_tracking_bullet
                        && state.globals.get(&(wire, hash("_TRACKING_BULLET_FROZEN_"))) == Some(&1.))
                    .then_some(wire)
                })
                .collect();
            if !frozen.is_empty() {
                for wire in frozen {
                    if let Some(event) = self.retire_owned_gadget(id, wire) {
                        self.chat.legends.pending_native_events.push(event);
                    }
                }
                if let Some(event) = self.native_monster_self_hit(id, id, f32::MAX) {
                    self.chat.legends.pending_native_events.push(event);
                }
            }
        }
        pub(super) fn mare_signal(&mut self, id: u32, key: u32, value: f32) {
            let Some(m) = self.mare_actor(id) else { return };
            if m.monster_id == runtime_rules().watcher_01 {
                if key == hash("_HAS_TIME_AFTERIMAGE_") && value == 1. {
                    self.mare_record_afterimage(id, runtime_rules().watcher_time_item);
                }
                if key == hash("_HAS_TIME_AFTERIMAGE_") && value == 0. {
                    self.mare_finish_warp(id);
                }
                return;
            }
            if m.monster_id != runtime_rules().samurai_kairagi {
                return;
            };
            if key == hash("_ANGRY_STATE")
                && value == 1.
                && self.chat.legends.mare.get(&id).is_some_and(|b| b.broken)
            {
                self.chat.legends.mare.insert(id, Battle::default());
                for name in [
                    "_DEFEND_SUM_ALL_DAMAGE",
                    "_ALL_DAMAGE",
                    "_CHARGEBAR_VALUE",
                    "_IN_DEFEND",
                ] {
                    self.chat.legends.globals.remove(&(id, hash(name)));
                }
            }
            if key == hash("_CHARGEBAR_VALUE")
                && value == 0.
                && self.chat.legends.globals.get(&(id, hash("_ANGRY_STATE"))) == Some(&1.)
                && let Some(root) = catalog().abilities.get(POWER)
            {
                self.mare_break(m, root);
            }
        }
        pub(crate) fn mare_tick(&mut self, now: Instant) {
            let state = &mut self.chat.legends;
            state.mare.retain(|id, _| {
                self.scene_id == runtime_rules().mare_scene && self.chat.spawned.iter().any(|m| m.entity_id == *id)
            });
            let mut returns = Vec::new();
            for (&id, battle) in &mut state.mare {
                if battle.warp_until.is_some_and(|t| now >= t) {
                    returns.push(id);
                }
                if battle.reset_at.is_some_and(|t| now >= t) {
                    battle.reset_at = None;
                    state.globals.insert((id, hash("_ANGRY_STATE")), 0.);
                    state.globals.insert((id, hash("_IN_DEFEND")), 0.);
                }
                if battle.escape_until.is_some_and(|t| now >= t) {
                    battle.escape_until = None;
                    state.globals.insert((id, hash("_TIME_HIT_ESCAPE_HIT_COUNT_")), 0.);
                }
            }
            for id in returns {
                self.mare_finish_warp(id);
            }
        }
        pub(crate) fn mare_player_hit(&mut self, id: u32, damage: f32, impact: Option<(f32, bool)>) {
            let Some(m) = self.mare_actor(id) else { return };
            if !damage.is_finite() || damage <= 0. {
                return;
            }
            if m.monster_id == runtime_rules().watcher_01 {
                if !self.chat.legends.mare.get(&id).is_some_and(|b| b.escape_listener)
                    || self.mare_active(
                        id,
                        "Monster_Human_Male_Standard_Sword_Monitor_TimeControl_Logic",
                        "Monitor_TimeControl_HitEscapeArm",
                    )
                    || self
                        .chat
                        .legends
                        .globals
                        .get(&(id, hash("_TIME_HIT_ESCAPE_TRACKING_LOCK_")))
                        == Some(&1.)
                {
                    return;
                }
                let now = Instant::now();
                let state = &mut self.chat.legends;
                if !state
                    .native_gadgets
                    .values()
                    .chain(state.client_gadgets.values())
                    .any(|g| {
                        g.owner == id
                            && g.gadget == runtime_rules().watcher_time_item
                            && g.expires.is_none_or(|t| t > now)
                    })
                {
                    return;
                }
                let Some(root) = catalog().abilities.get(ESCAPE) else {
                    return;
                };
                let specials = &root["abilitySpecials"];
                let (Some(limit), Some(seconds)) = (
                    specials["HitEscapeCount"].as_f64(),
                    specials["HitEscapeWindow"].as_f64(),
                ) else {
                    return;
                };
                let b = state.mare.entry(id).or_default();
                let count = state
                    .globals
                    .entry((id, hash("_TIME_HIT_ESCAPE_HIT_COUNT_")))
                    .or_default();
                if b.escape_until.is_none_or(|t| now >= t) {
                    *count = 0.;
                    b.escape_until = Some(now + Duration::from_secs_f64(seconds));
                }
                *count += 1.;
                if *count >= limit as f32 {
                    b.escape_until = None;
                    self.mare_actions(m, root, &root["modifiers"]["Monitor_TimeHitEscape_Execute"]["onAdded"]);
                }
                return;
            }
            let state = &mut self.chat.legends;
            if state.globals.get(&(id, hash("_ANGRY_STATE"))) != Some(&1.)
                || state.mare.get(&id).is_some_and(|b| b.broken || b.native_charge)
            {
                return;
            }
            let Some((en, blunt)) = impact else { return };
            let Some(root) = catalog().abilities.get(POWER) else {
                return;
            };
            let lookup = |key: &str| root["abilitySpecials"][key].as_f64().map(|v| v as f32);
            let Some(max) = lookup("ChargeBarMax") else {
                return;
            };
            let bar = state.globals.entry((id, hash("_CHARGEBAR_VALUE"))).or_insert(max);
            for rule in root["modifiers"]["Kairagi_Legend_PowerUp_Angry_02"]["onBeingHit"]
                .as_array()
                .into_iter()
                .flatten()
            {
                if !rule["targetPredicates"].as_array().is_some_and(|ps| {
                    ps.iter().all(|p| match p["$type"].as_str() {
                        Some("ByHitStrikeType") => blunt && p["strikeType"] == "Blunt",
                        Some("ByHitEnBreak") => {
                            p["hitEnBreak"].as_f64().is_some_and(|v| match p["logic"].as_str() {
                                Some("Lesser") => en < v as f32,
                                Some("GreaterOrEqual") => en >= v as f32,
                                _ => false,
                            })
                        }
                        Some("ByHitDamage") => p["damage"].as_f64().is_some_and(|v| damage >= v as f32),
                        _ => false,
                    })
                }) {
                    continue;
                }
                for op in rule["successActions"].as_array().into_iter().flatten() {
                    if op["$type"] == "AddChargeBarValue"
                        && let Some(delta) = LegendActions::property_value(&op["value"], &lookup)
                    {
                        *bar = (*bar + delta).clamp(0., max);
                    }
                }
            }
            if *bar == 0. {
                self.mare_break(m, root);
            }
        }
    }

    impl World {
        pub(crate) fn mare_actor(&self, id: u32) -> Option<SpawnedMonster> {
            if self.scene_id() != runtime_rules().mare_scene || !self.is_fixed_placement_monster(id) {
                return None;
            }
            self.chat.spawned.iter().copied().find(|m| {
                m.entity_id == id && astralia_protocol::canonical::stygian::mare_position(m.monster_id).is_some()
            })
        }

        pub(crate) fn reset_mare_encounter(&mut self, monster: SpawnedMonster) {
            let entity = monster.entity_id;
            let state = &mut self.chat.legends;
            state.mare.insert(entity, Battle::default());
            state.globals.retain(|(id, _), _| *id != entity);
            state.completed_watchers.retain(|(id, _)| *id != entity);
            state.native_modifier_configs.retain(|(id, _, _), _| *id != entity);
            state.native_hp_locks.retain(|(id, _, _)| *id != entity);
            state.scoped_abilities.retain(|(id, _, _), _| *id != entity);
            state.native_abilities.retain(|(id, _), _| *id != entity);
            if let Some(row) = self.chat.catalog.as_ref().and_then(|c| c.get(monster.monster_id)) {
                for item in row.initial_globals.as_slice() {
                    state.globals.insert((entity, hash(&item.name)), item.value);
                }
            }
            let data = catalog();
            for name in data
                .monster_abilities
                .get(&monster.monster_id.to_string())
                .into_iter()
                .flatten()
            {
                if let Some(root) = data.abilities.get(name) {
                    self.mare_actions(monster, root, &root["onAdded"]);
                }
            }
        }

        fn mare_actions(&mut self, m: SpawnedMonster, root: &Value, actions: &Value) {
            let id = m.entity_id;
            for op in actions.as_array().into_iter().flatten() {
                if op.get("target").is_some_and(|v| v != "Self") || op.get("delay").is_some() {
                    continue;
                }
                let lookup = |key: &str| match key {
                    "FIGHT_PROP_MAX_HP" => Some(m.stats[0]),
                    "FIGHT_PROP_CUR_HP" => Some(self.chat.health.get(&id).copied().unwrap_or(m.stats[0])),
                    _ => self
                        .chat
                        .legends
                        .globals
                        .get(&(id, hash(key)))
                        .copied()
                        .or_else(|| root["abilitySpecials"][key].as_f64().map(|v| v as f32)),
                };
                if op.get("predicates").is_some_and(|p| {
                    !p.as_array().is_some_and(|ps| {
                        ps.iter()
                            .all(|p| LegendActions::global_predicate(p, &lookup) == Some(true))
                    })
                }) {
                    continue;
                }
                match op["$type"].as_str() {
                    Some("ApplyModifier") if op["modifierName"] == "Monitor_TimeHitEscape_HitListener" => {
                        self.chat.legends.mare.entry(id).or_default().escape_listener = true;
                    }
                    Some("Predicated") => {
                        let Some(checks) = op["targetPredicates"].as_array() else {
                            continue;
                        };
                        let Some(results) = checks
                            .iter()
                            .map(|p| LegendActions::global_predicate(p, &lookup))
                            .collect::<Option<Vec<_>>>()
                        else {
                            continue;
                        };
                        let branch = if results.into_iter().all(|x| x) {
                            "successActions"
                        } else {
                            "failActions"
                        };
                        self.mare_actions(m, root, &op[branch]);
                    }
                    Some("ApplyModifier") if op["modifierName"] == "Monitor_PhaseLogic_ClearSummons" => {
                        self.mare_actions(
                            m,
                            root,
                            &root["modifiers"]["Monitor_PhaseLogic_ClearSummons"]["onAdded"],
                        );
                    }
                    Some("SetGlobalValue" | "AddGlobalValue" | "SetGlobalValueV2" | "AddGlobalValueV2") => {
                        let Some(key) = op["key"].as_str() else {
                            continue;
                        };
                        let mut v = match op.get("value") {
                            None => 0.,
                            Some(raw) => match LegendActions::property_value(raw, &lookup) {
                                Some(v) => v,
                                None => continue,
                            },
                        };
                        if op["$type"] == "AddGlobalValue" || op["$type"] == "AddGlobalValueV2" {
                            v += lookup(key).unwrap_or_default();
                            if op["useLimitRange"] == true {
                                v = v.max(op["minValue"].as_f64().unwrap_or(0.) as f32);
                                if let Some(max) = op["maxValue"].as_f64() {
                                    v = v.min(max as f32);
                                }
                            }
                        }
                        if v.is_finite() {
                            self.chat.legends.globals.insert((id, hash(key)), v);
                        }
                    }
                    Some("KillSelf") if op["otherTargets"]["$type"] == "SelectTargetsByChildren" => {
                        if let Some(gid) = op["otherTargets"]["configID"]
                            .as_u64()
                            .and_then(|v| u32::try_from(v).ok())
                        {
                            let removed = self.retire_selected_gadgets(id, &[gid]);
                            self.chat.legends.pending_native_events.extend(removed);
                        }
                    }
                    _ => {}
                }
            }
        }

        pub(super) fn mare_modifier(&mut self, id: u32, ability: u32, index: i32, added: bool) {
            let Some(m) = self.mare_actor(id) else { return };
            let Some(root) = catalog().ability_by_hash(ability) else {
                return;
            };
            let Some((key, modifier)) = root["modifiers"].as_object().and_then(|v| v.iter().nth(index as usize))
            else {
                return;
            };
            if key == "Monitor_TimeHitEscape_HitListener" {
                self.chat.legends.mare.entry(id).or_default().escape_listener = added;
            }
            if key == "Monitor_PhaseLogic_LeaveCombat" && added {
                let battle = self.chat.legends.mare.entry(id).or_default();
                battle.escape_until = None;
                battle.warp_until = None;
                battle.reflected = false;
                battle.afterimage_hp = None;
                self.mare_restore_hp(id, m.stats[0]);
            }
            if ability == hash(TIME) && m.monster_id == runtime_rules().watcher_01 {
                if added && key == "Monitor_TimeControl_RecordBranch" {
                    let state = &mut self.chat.legends;
                    let exists = state
                        .native_gadgets
                        .values()
                        .chain(state.client_gadgets.values())
                        .any(|g| {
                            g.owner == id
                                && g.gadget == runtime_rules().watcher_time_item
                                && g.expires.is_none_or(|t| t > Instant::now())
                        });
                    state.globals.insert(
                        (id, hash("_TIME_CONTROL_LEAVE_AFTERIMAGE_")),
                        if exists { 0. } else { 1. },
                    );
                    return;
                }
                if key == "Monitor_TimeWarp_HideDelay" {
                    if added {
                        let delay = modifier["duration"].as_f64().unwrap_or(0.2);
                        self.chat.legends.mare.entry(id).or_default().warp_until =
                            Some(Instant::now() + Duration::from_secs_f64(delay));
                    } else {
                        self.mare_finish_warp(id);
                    }
                }
            }
            if added && ability == hash(POWER) {
                match key.as_str() {
                    BREAK => return self.mare_break(m, root),
                    "Kairagi_Legend_PowerUp_Angry_02" | "Monster_Samurai_Kairagi_Legend_OutBattle_ClearGV" => {
                        self.chat.legends.mare.insert(id, Battle::default());
                        for name in [
                            "_IN_DEFEND",
                            "_DEFEND_SUM_DAMAGE_FIRST",
                            "_DEFEND_SUM_DAMAGE",
                            "_ALL_DAMAGE",
                            "_CHARGEBAR_VALUE",
                        ] {
                            self.chat.legends.globals.remove(&(id, hash(name)));
                        }
                    }
                    _ => {}
                }
            }
            if added
                && let Some(key) = modifier["modifierMixins"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|a| a["$type"] == "MonsterDefendMixin")
                    .and_then(|a| a["MGGLNDNHECK"].as_str())
            {
                self.chat.legends.globals.insert((id, hash(key)), 0.);
            }
            self.mare_actions(m, root, &modifier[if added { "onAdded" } else { "onRemoved" }]);
        }
    }
}

mod shields {
    use super::hash;
    use astralia_protocol::resource::legend_actions::catalog;
    use serde_json::Value;
    use std::collections::{BTreeMap, BTreeSet};

    type Slot = (u32, u32, u32);
    type Config = (u32, i32);

    #[derive(Debug)]
    pub(super) struct ElementWard {
        pub element: astralia_combat::core::Element,
        pub damage_ratio: f32,
        pub pools: astralia_combat::elemental::physical_ward::WardPools,
    }

    pub(super) fn ward_key(monster: u32) -> Option<u32> {
        let ward = &catalog().monster_configs.get(&monster.to_string())?["element_ward"];
        Some(hash(ward["key"].as_str()?))
    }

    impl crate::world::World {
        pub(super) fn open_element_ward(
            &self,
            monster: &astralia_core::domain::SpawnedMonster,
        ) -> Option<ElementWard> {
            use astralia_combat::core::Element::*;
            use astralia_protocol::resource::legend_actions::LegendActions;
            let data = catalog();
            let cfg = data.monster_configs.get(&monster.monster_id.to_string())?;
            let ward = &cfg["element_ward"];
            let ability = ward["ability"].as_str()?;
            let root = data.abilities.get(ability)?;
            let entity = monster.entity_id;
            let state = &self.chat.legends;
            let value = |field: &str| {
                LegendActions::property_value(&ward[field], &|name| {
                    let key = hash(name);
                    state
                        .encounter
                        .special(entity, hash(ability), key)
                        .or_else(|| state.globals.get(&(entity, key)).copied())
                        .or_else(|| cfg["pre_add_globals"][name].as_f64().map(|v| v as f32))
                        .or_else(|| root["abilitySpecials"][name].as_f64().map(|v| v as f32))
                })
            };
            let element = match ward["element"].as_str()? {
                "Fire" => Pyro,
                "Frozen" | "Ice" => Cryo,
                "Water" => Hydro,
                "Electric" => Electro,
                _ => return None,
            };
            let damage_ratio = value("damage_ratio")?;
            if damage_ratio < 0. {
                return None;
            }
            let pools = astralia_combat::elemental::physical_ward::WardPools::new(
                f64::from(monster.stats[0]) * f64::from(value("hp_ratio")?),
                f64::from(value("durability")?) / 25.,
            )
            .ok()?;
            Some(ElementWard {
                element,
                damage_ratio,
                pools,
            })
        }
    }

    fn actions<'a>(node: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
        node[key].as_array().into_iter().flatten()
    }

    fn assignment(action: &Value) -> Option<(u32, f32)> {
        if !matches!(action["$type"].as_str(), Some("SetGlobalValue" | "SetGlobalValueV2"))
            || action.get("otherTargets").is_some()
            || action.get("target").is_some_and(|t| t != "Self")
        {
            return None;
        }
        let value = match action.get("value") {
            Some(v) => v.as_f64()? as f32,
            None => 0.,
        };
        Some((hash(action["key"].as_str()?), value))
    }

    #[derive(Default, Debug)]
    pub(super) struct ShieldRules {
        removed: BTreeMap<Config, BTreeSet<Config>>,
        broken: BTreeMap<Config, BTreeSet<Config>>,
        phase: BTreeMap<u32, Vec<(f32, Config)>>,
        active: BTreeMap<u32, Vec<(f32, Config)>>,
    }

    impl ShieldRules {
        pub(super) fn register(&mut self, name: u32, root: &Value) {
            let Some(mods) = root["modifiers"].as_object() else {
                return;
            };
            let index = |key: &str| mods.keys().position(|k| k == key).map(|i| (name, i as i32));
            for (i, m) in mods.values().enumerate() {
                let current = (name, i as i32);
                for a in actions(m, "onAdded").filter(|a| a["$type"] == "AttachModifier") {
                    let Some(key) = a["modifierName"].as_str() else {
                        continue;
                    };
                    if matches!(
                        mods.get(key).and_then(|v| v["state"].as_str()),
                        Some("LockHP" | "Invincible")
                    ) && let Some(child) = index(key)
                    {
                        self.removed.entry(current).or_default().insert(child);
                    }
                }
                for mixin in actions(m, "modifierMixins") {
                    match mixin["$type"].as_str() {
                        Some("ElementShieldMixin" | "DamageShieldBarMixin") => {
                            for a in actions(mixin, "onShieldBroken") {
                                if a["$type"] == "ApplyModifier"
                                    && let Some(trigger) = a["modifierName"].as_str().and_then(index)
                                {
                                    self.broken.entry(trigger).or_default().insert(current);
                                }
                            }
                            for (key, value) in actions(m, "onAdded")
                                .filter(|a| a.get("predicates").is_none())
                                .filter_map(assignment)
                            {
                                if value != 0. {
                                    self.active.entry(key).or_default().push((value, current));
                                }
                            }
                        }
                        Some("MultiElementShieldUIMixin") => {
                            let group = self.removed.entry(current).or_default();
                            for key in mixin
                                .as_object()
                                .into_iter()
                                .flat_map(|v| v.values())
                                .filter_map(Value::as_array)
                                .flatten()
                                .filter_map(Value::as_str)
                            {
                                let Some(member) = mods.get(key) else {
                                    continue;
                                };
                                if (matches!(member["state"].as_str(), Some("Invincible" | "LockHP"))
                                    || actions(member, "modifierMixins")
                                        .any(|v| v["$type"] == "ElementShieldMixin"))
                                    && let Some(id) = index(key)
                                {
                                    group.insert(id);
                                }
                            }
                            for a in actions(m, "onRemoved") {
                                let Some((key, end)) = assignment(a) else {
                                    continue;
                                };
                                let paired = actions(m, "onAdded")
                                    .filter_map(assignment)
                                    .any(|(k, v)| k == key && v != end);
                                let phase = actions(a, "predicates").any(|p| {
                                    p["$type"] == "ByTargetGlobalValue"
                                        && p["key"] == a["key"]
                                        && p["value"].as_f64().is_some_and(|v| v as f32 != end)
                                });
                                if paired || phase {
                                    self.phase
                                        .entry(key)
                                        .or_default()
                                        .extend(group.iter().map(|&id| (end, id)));
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    impl crate::world::World {
        pub(super) fn self_modifiers(&self, entity: u32) -> impl Iterator<Item = (Slot, Config)> + '_ {
            let state = &self.chat.legends;
            state
                .native_modifier_configs
                .range((entity, 0, 0)..=(entity, u32::MAX, u32::MAX))
                .filter_map(move |(&slot, &i)| {
                    let &(name, owner) = state.scoped_abilities.get(&slot)?;
                    (owner == entity && i >= 0).then_some((slot, (name, i)))
                })
        }

        pub(super) fn end_protection(&mut self, slot: Slot, _: &str) {
            let state = &mut self.chat.legends;
            if let Some(_config) = state.native_modifier_configs.remove(&slot) {
                state.native_hp_locks.remove(&slot);
            }
        }

        pub(crate) fn observe_monster_shield_break(
            &mut self,
            entity: u32,
            ability: u32,
            modifier: u32,
            damage_bar: bool,
        ) {
            if !self.native_legend_exists(entity) || (ability == 0 && modifier == 0) {
                return;
            }
            let kind = if damage_bar {
                "DamageShieldBarMixin"
            } else {
                "ElementShieldMixin"
            };
            let mut selected = None;
            for (slot, (name, i)) in self.self_modifiers(entity) {
                if (ability != 0 && slot.1 != ability) || (modifier != 0 && slot.2 != modifier) {
                    continue;
                }
                let Some(m) = catalog()
                    .ability_by_hash(name)
                    .and_then(|a| a["modifiers"].as_object()?.values().nth(i as usize))
                else {
                    continue;
                };
                if actions(m, "modifierMixins").any(|v| v["$type"] == kind) && selected.replace(slot).is_some() {
                    return;
                }
            }
            if let Some(slot) = selected {
                if self.seasonal_binding(entity) {
                    self.confirm_layer_break(slot);
                }
                self.end_protection(slot, kind);
            }
        }

        pub(super) fn shield_global(&mut self, entity: u32, key: u32, value: f32) {
            if self.stygian.boss_entity != Some(entity) {
                return;
            }
            let rules = &self.chat.legends.encounter.shields;
            let phase = rules.phase.get(&key);
            let active = rules.active.get(&key);
            if let Some(stops) = phase {
                for &(end, (name, _)) in stops {
                    if value == end {
                        self.chat.legends.encounter.effects.end_layers(name);
                    }
                }
            }
            if phase.is_none() && active.is_none() {
                return;
            }
            let slots: Vec<_> = self
                .self_modifiers(entity)
                .filter_map(|(slot, id)| {
                    (phase.is_some_and(|list| list.contains(&(value, id)))
                        || active.is_some_and(|list| list.iter().any(|&(v, c)| c == id && v != value)))
                    .then_some(slot)
                })
                .collect();
            for slot in slots {
                self.end_protection(slot, "phase changed");
            }
        }

        pub(super) fn shield_transition(&mut self, slot: Slot, config: Config, added: bool) {
            let (entity, ability, _) = slot;
            if self.stygian.boss_entity != Some(entity) {
                return;
            }
            let enc = &self.chat.legends.encounter;
            let group = if added {
                enc.shields.broken.get(&config)
            } else {
                enc.shields.removed.get(&config)
            };
            if let Some(group) = group {
                let targets: Vec<_> = self
                    .self_modifiers(entity)
                    .filter_map(|(s, id)| (s.1 == ability && group.contains(&id)).then_some(s))
                    .collect();
                if !added || targets.len() == 1 {
                    for target in targets {
                        if added {
                            if self.layer_effect_echo(config.0) {
                                continue;
                            }
                            self.confirm_layer_break(target);
                        }
                        self.end_protection(target, "linked modifier");
                    }
                }
            }
            if added
                && let Some(m) = catalog().ability_by_hash(config.0).and_then(|a| {
                    a["modifiers"]
                        .as_object()?
                        .values()
                        .nth(usize::try_from(config.1).ok()?)
                })
            {
                for (key, value) in actions(m, "onAdded")
                    .filter(|a| a.get("predicates").is_none())
                    .filter_map(assignment)
                {
                    self.shield_global(entity, key, value);
                }
                if self.chat.legends.encounter.is_recoil_modifier(config.0, config.1) {
                    self.end_recoil_shield(entity, config.0);
                }
            }
        }

        pub(super) fn end_recoil_shield(&mut self, entity: u32, ability_name: u32) {
            let mut selected = None;
            for (slot, (name, i)) in self.self_modifiers(entity) {
                if name != ability_name {
                    continue;
                }
                let Some(m) = catalog()
                    .ability_by_hash(name)
                    .and_then(|a| a["modifiers"].as_object()?.values().nth(i as usize))
                else {
                    continue;
                };
                if actions(m, "modifierMixins").any(|v| v["$type"] == "ElementShieldMixin")
                    && selected.replace(slot).is_some()
                {
                    return;
                }
            }
            if let Some(slot) = selected {
                self.end_protection(slot, "shield recoil");
            }
        }
    }
}

mod mechanics {
    use super::hash;
    use crate::world::World;
    use astralia_core::domain::Event;
    use astralia_protocol::resource::legend_actions::{LegendActions, NativeServerAction};
    use astralia_protocol::resource::{
        legend_actions::{catalog, kill_self_allowlist},
        ores::STAR_SUPERCONDUCTOR_FIELD,
    };
    use serde_json::Value;
    use std::collections::{BTreeMap, BTreeSet};
    use std::time::{Duration, Instant};

    pub(super) type DeathGadgets = BTreeMap<u32, Option<astralia_core::domain::MonsterDeathGadget>>;

    pub(super) fn collect_death_gadgets(out: &mut DeathGadgets, modifier: &Value) {
        for mix in list(modifier, "modifierMixins").filter(|mix| {
            mix["$type"] == "ServerCreateGadgetOnKillMixin"
                && mix.get("predicates").is_none()
                && mix.get("target").is_none()
        }) {
            let camp = catalog().death_gadget_camp(mix);

            for id in list(mix, "gadgetIDList").filter_map(|v| u32::try_from(v.as_u64()?).ok()) {
                merge_death_gadget(out, id, camp);
            }
        }
    }

    pub(super) fn merge_death_gadget(
        out: &mut DeathGadgets,
        id: u32,
        camp: Option<astralia_core::domain::MonsterDeathGadget>,
    ) {
        let current = out.entry(id).or_insert(camp);
        if *current != camp {
            *current = None;
        }
    }

    #[derive(Debug, Default)]
    pub(super) struct Effects {
        linked: BTreeMap<u32, (u32, i32, DeathGadgets)>,
        returns: BTreeMap<(u32, u32), Vec<Instant>>,
        returned: BTreeSet<(u32, u32, u32)>,
        impacts: BTreeSet<(u32, u32, u32)>,
        pub(super) owned: BTreeSet<(u32, u32, u32)>,
        periodic: BTreeMap<(u32, u32), (Instant, Duration)>,
        timed_removals: BTreeMap<(u32, u32, u32), (Instant, u32, u32)>,
        owner_orders: BTreeMap<u32, (f32, Duration)>,
        issued_orders: BTreeMap<u32, Instant>,
        detonation_orders: BTreeMap<(u32, u32), (u32, Instant)>,
        child_abilities: BTreeMap<(u32, u32), u32>,
        pub(super) sent: BTreeMap<(u32, u32, u32, i32), (u32, u32)>,
        last_instance: u32,
        phase_cleanup: BTreeMap<u32, BTreeSet<u32>>,
        weak_reset: BTreeSet<u32>,
        layers: BTreeMap<u32, Layers>,
        transitions: BTreeMap<u32, Vec<(u32, usize, usize, String)>>,
        snapshots: BTreeMap<u32, u32>,
        pulse_aliases: BTreeMap<u32, (u32, u32)>,
        tickers: BTreeMap<(u32, String), u32>,
        active_tickers: BTreeSet<(u32, u32, u32)>,
        previous_counts: BTreeMap<u32, u32>,
        pulses: BTreeSet<u32>,
    }

    #[derive(Debug)]
    struct Layers {
        counter: u32,
        break_signal: Option<(u32, f32)>,
        break_hook_seen: bool,
        before_ui: Option<u32>,
        converting: bool,
        capacity: u32,
        remaining: u32,
        cost: u32,
        active: bool,
        filling: bool,
        observed: bool,
        last_confirmed: Option<(u32, u32, u32)>,
    }

    pub(super) fn hp_route(name: u32, key: &str, hook: &str) -> Option<u32> {
        let root = catalog().ability_by_hash(name)?;
        let ability = root["abilityName"].as_str()?;
        let prefix = format!("/modifiers/{key}/{hook}/");
        let mut matches = catalog().native_routes.iter().filter(|r| {
            r.ability == ability
                && r.pointer.starts_with(&prefix)
                && matches!(r.definition["$type"].as_str(), Some("LoseHP" | "HealHP"))
        });
        let first = matches.next()?;
        matches.next().is_none().then_some(first.local_id)
    }

    impl Effects {
        pub(super) fn end_layers(&mut self, name: u32) {
            let Some(layer) = self.layers.get_mut(&name) else {
                return;
            };
            if !layer.active {
                return;
            }
            layer.active = false;
            layer.before_ui = None;
            layer.break_hook_seen = false;
            layer.filling = false;
            layer.observed = false;
            layer.last_confirmed = None;
            let counter = layer.counter;
            for (&signal, routes) in &self.transitions {
                if !routes.iter().any(|(source, i, j, _)| {
                    catalog()
                        .ability_by_hash(*source)
                        .and_then(|root| root["onAbilityStart"][*i]["successActions"][*j]["key"].as_str())
                        .map(hash)
                        == Some(counter)
                }) {
                    continue;
                }
                self.previous_counts.remove(&signal);
                self.pulses.remove(&signal);
                for (&pulse, &(alias, _)) in &self.pulse_aliases {
                    if alias == signal {
                        self.pulses.remove(&pulse);
                    }
                }
            }
        }
        pub(super) fn register(&mut self, name: u32, root: &Value) {
            if let Some(mods) = root["modifiers"].as_object() {
                for m in mods.values() {
                    if let Some((key, value, dt)) = owner_signal(m) {
                        self.owner_orders.insert(key, (value, dt));
                    }
                    if m["state"] == "DefenseDown" {
                        for op in list(m, "onAdded").filter(|a| {
                            a["$type"] == "SetGlobalValueV2"
                                && a["value"].as_f64().unwrap_or(0.) == 0.
                                && a.get("predicates").is_none()
                        }) {
                            if let Some(k) = op["key"].as_str() {
                                self.weak_reset.insert(hash(k));
                            }
                        }
                    }
                }
                let ids: BTreeSet<_> = mods
                    .values()
                    .flat_map(|m| child_cleanup(root, m, "onRemoved"))
                    .collect();
                if !ids.is_empty() {
                    for op in mods
                        .values()
                        .flat_map(|m| list(m, "onRemoved").chain(list(m, "onAdded")))
                        .chain(list(root, "onAbilityStart"))
                        .flat_map(|op| std::iter::once(op).chain(list(op, "successActions")))
                        .filter(|a| {
                            a["$type"] == "SetGlobalValueV2" && a["value"].as_f64().is_some_and(|v| v > 0.)
                        })
                    {
                        if let Some(key) = op["key"].as_str() {
                            self.phase_cleanup.entry(hash(key)).or_default().extend(&ids);
                        }
                    }
                }
            }
            for (i, branch) in list(root, "onAbilityStart")
                .enumerate()
                .filter(|(_, a)| a["$type"] == "Predicated")
            {
                for (j, op) in list(branch, "successActions").enumerate() {
                    if op["$type"] != "AddGlobalValueV2" || op["useLimitRange"] != true {
                        continue;
                    }
                    let Some(expr) = op["value"].as_array() else {
                        continue;
                    };
                    if expr.len() != 3 || expr[0] != 0.0 || expr[2] != "SUB" {
                        continue;
                    }
                    let Some(amount) = expr[1].as_str() else {
                        continue;
                    };
                    for signal in list(branch, "successActions")
                        .take(j)
                        .filter(|a| a["$type"] == "SetGlobalValueV2" && a["value"] == amount)
                    {
                        if let Some(k) = signal["key"].as_str() {
                            for before in list(branch, "successActions")
                                .take(j)
                                .filter(|p| p["$type"] == "SetGlobalValueV2" && p["value"] == op["key"])
                            {
                                if let Some(key) = before["key"].as_str() {
                                    self.snapshots.insert(hash(key), hash(k));
                                }
                            }
                            for pulse in list(branch, "successActions").skip(j + 1).filter(|op| {
                                op["$type"] == "AddGlobalValueV2"
                                    && op["value"] == 1.0
                                    && op["useLimitRange"] != true
                            }) {
                                if let Some(key) = pulse["key"].as_str() {
                                    self.pulse_aliases.insert(hash(key), (hash(k), hash(amount)));
                                }
                            }
                            self.transitions
                                .entry(hash(k))
                                .or_default()
                                .push((name, i, j, amount.into()));
                        }
                    }
                }
            }
            for mix in list(root, "abilityMixins").filter(|a| a["$type"] == "DoActionOnGlobalValueChangeMixin") {
                let Some(signal) = mix["globalValueKey"].as_str() else {
                    continue;
                };
                for op in list(mix, "actions")
                    .flat_map(|a| list(a, "successActions"))
                    .filter(|a| a["$type"] == "ApplyModifier")
                {
                    if let Some(key) = op["modifierName"].as_str() {
                        self.tickers.insert((name, key.to_owned()), hash(signal));
                    }
                }
            }
            for m in root["modifiers"].as_object().into_iter().flat_map(|mods| mods.values()) {
                for mixin in list(m, "modifierMixins").filter(|v| v["$type"] == "ElementShieldMixin") {
                    let actions = || list(mixin, "onShieldBroken");
                    let Some(counter) = actions().find(|a| a["$type"] == "AddGlobalValueV2" && a["value"] == -1.0)
                    else {
                        continue;
                    };
                    let Some(key) = counter["key"].as_str() else {
                        continue;
                    };
                    let Some(limit) = counter["maxValue"]
                        .as_str()
                        .and_then(|k| root["abilitySpecials"][k].as_f64())
                        .filter(|v| *v > 0. && v.fract() == 0. && *v <= u32::MAX as f64)
                    else {
                        continue;
                    };
                    let Some(cost) = actions()
                        .filter(|a| a["$type"] == "ApplyModifier")
                        .filter_map(|a| hp_route(name, a["modifierName"].as_str()?, "onAdded"))
                        .find(|&id| {
                            catalog()
                                .route(name, id)
                                .is_some_and(|r| r.definition["$type"] == "LoseHP")
                        })
                    else {
                        continue;
                    };
                    self.layers.insert(
                        name,
                        Layers {
                            counter: hash(key),
                            break_signal: actions().find_map(|a| {
                                let level = a["value"].as_f64()? as f32;
                                (a["$type"] == "SetGlobalValueV2" && level > 0.)
                                    .then_some((hash(a["key"].as_str()?), level))
                            }),
                            break_hook_seen: false,
                            before_ui: None,
                            converting: false,
                            capacity: limit as u32,
                            remaining: limit as u32,
                            active: false,
                            filling: true,
                            observed: false,
                            cost,
                            last_confirmed: None,
                        },
                    );
                }
            }
        }
    }

    pub(super) fn delayed_attack_deadline(gadget: u32) -> Option<f32> {
        let definition = &catalog().gadgets.get(&gadget.to_string())?["definition"];
        let direct = |a: &Value| {
            a.get("target").is_none_or(|v| v == "Self")
                && a.get("otherTargets").is_none()
                && a.get("predicates").is_none()
        };
        list(definition, "abilities")
            .filter_map(|entry| {
                let root = catalog().ability_by_hash(hash(entry["abilityName"].as_str()?))?;
                let mut ranges = BTreeMap::new();
                let mut longest = None::<f32>;
                for op in list(root, "onAdded").filter(|op| direct(op)) {
                    if op["$type"] == "SetRandomOverrideMapValue" {
                        let low = op["valueRangeMin"].as_f64()? as f32;
                        let high = op["valueRangeMax"].as_f64()? as f32;
                        if low > high || low < 0. || !high.is_finite() {
                            return None;
                        }
                        ranges.insert(op["overrideMapKey"].as_str()?, high);
                    }
                    if op["$type"] != "ApplyModifier" {
                        continue;
                    }
                    let attack = &root["modifiers"][op["modifierName"].as_str()?];
                    let removed = || list(attack, "onRemoved");
                    if !removed().any(|a| a["$type"] == "TriggerAttackEvent") {
                        continue;
                    }
                    let duration = &attack["duration"];
                    if duration.as_array().is_some_and(|tokens| {
                        tokens
                            .iter()
                            .any(|v| v.as_str().is_some_and(|s| s != "ADD" && !ranges.contains_key(s)))
                    }) {
                        continue;
                    }
                    let Some(delay) =
                        LegendActions::property_value(duration, &|s| ranges.get(s).copied()).filter(|v| *v >= 0.)
                    else {
                        continue;
                    };
                    for next in removed().filter(|a| direct(a) && a["$type"] == "ApplyModifier") {
                        let timer = &root["modifiers"][next["modifierName"].as_str()?];
                        if !list(timer, "onRemoved").any(|a| a["$type"] == "KillSelf" && direct(a)) {
                            continue;
                        }
                        let tail = timer["duration"].as_f64()? as f32;
                        if tail >= 0. && (delay + tail).is_finite() {
                            longest = Some(longest.unwrap_or(0.).max(delay + tail));
                        }
                    }
                }
                longest
            })
            .max_by(f32::total_cmp)
    }

    fn list<'a>(v: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
        v[key].as_array().into_iter().flatten()
    }

    fn owner_signal(m: &Value) -> Option<(u32, f32, Duration)> {
        let dt = Duration::try_from_secs_f64(m["duration"].as_f64()?).ok()?;
        let a = list(m, "onAdded").find(|a| {
            a["$type"] == "SetGlobalValue"
                && a.get("predicates").is_none()
                && list(m, "onRemoved").any(|b| {
                    b["$type"] == "SetGlobalValue"
                        && b["key"] == a["key"]
                        && b["value"].as_f64().unwrap_or(0.) == 0.
                })
        })?;
        Some((hash(a["key"].as_str()?), a["value"].as_f64()? as f32, dt))
    }

    fn stepped_modifier<'a>(
        root: &'a Value,
        key: u32,
        value: f32,
        owner: Option<&str>,
    ) -> Option<(i32, &'a str, &'a Value)> {
        let mods = root["modifiers"].as_object()?;
        for mix in list(root, "abilityMixins").filter(|a| {
            matches!(
                a["$type"].as_str(),
                Some("AttachModifierToSelfGlobalValueMixin" | "AttachModifierToGlobalValueMixin")
            ) && a["globalValueTarget"].as_str() == owner
                && a["globalValueKey"].as_str().map(hash) == Some(key)
                && a.get("predicates").is_none()
        }) {
            for (k, range) in list(mix, "modifierNameSteps").zip(mix["valueSteps"].as_array()?.windows(2)) {
                if (range[0].as_f64()?..range[1].as_f64()?).contains(&f64::from(value)) {
                    let k = k.as_str()?;
                    return Some((mods.keys().position(|n| n == k)? as i32, k, mods.get(k)?));
                }
            }
        }
        None
    }

    fn child_cleanup(root: &Value, modifier: &Value, hook: &str) -> Vec<u32> {
        list(modifier, hook)
            .filter_map(|a| {
                if a["$type"] != "ApplyModifier"
                    || a.get("predicates").is_some()
                    || a["otherTargets"]["$type"] != "SelectTargetsByChildren"
                {
                    return None;
                }
                let id = &a["otherTargets"]["configID"];
                let child = &root["modifiers"][a["modifierName"].as_str()?];
                list(child, "onAdded")
                    .any(|op| {
                        op["$type"] == "KillSelf"
                            && op.get("predicates").is_none()
                            && kill_self_allowlist(op).is_some_and(|ids| ids.contains(id))
                    })
                    .then_some(u32::try_from(id.as_u64()?).ok()?)
            })
            .collect()
    }

    impl World {
        pub(crate) fn summon_attacked(&mut self, entity: u32, attacker: u32) {
            if !self.stygian.state.active
                || self.stygian.boss_entity == Some(entity)
                || self.summon_properties(entity).is_some()
                || !self.seasonal_binding(entity)
            {
                return;
            }
            let data = catalog();
            let Some(child) = self.chat.spawned.iter().find(|m| m.entity_id == entity) else {
                return;
            };
            let listeners = data.monster_ability_hashes(child.monster_id).flat_map(|name| {
                data.ability_by_hash(name).into_iter().flat_map(move |root| {
                    list(root, "abilityMixins").filter_map(move |mix| {
                        if mix["$type"] != "AttachToAIAlertnessMixin"
                            || mix.get("predicates").is_some()
                            || ![2, 3]
                                .iter()
                                .all(|n| list(mix, "alertness").any(|v| v.as_i64() == Some(*n)))
                        {
                            return None;
                        }
                        let k = mix["modifierName"].as_str()?;
                        let idx = root["modifiers"].as_object()?.keys().position(|x| x == k)?;
                        Some((name, idx as i32))
                    })
                })
            });
            let signal = self
                .self_modifiers(entity)
                .map(|(_, m)| m)
                .chain(listeners)
                .find_map(|(name, index)| {
                    let root = catalog().ability_by_hash(name)?;
                    let m = root["modifiers"].as_object()?.values().nth(index as usize)?;
                    list(m, "onBeingHit").find_map(|op| {
                        if op["$type"] != "Predicated"
                            || op["target"] != "Other"
                            || op.get("predicates").is_some()
                            || list(op, "targetPredicates").next().is_none()
                            || !list(op, "targetPredicates").all(|p| {
                                p["$type"] == "ByTargetGlobalValue"
                                    && p["target"] == "Target"
                                    && self
                                        .avatar_global(attacker, hash(p["key"].as_str().unwrap_or("")))
                                        .is_some()
                                    && LegendActions::global_predicate(p, &|k| {
                                        self.avatar_global(attacker, hash(k))
                                    }) == Some(true)
                            })
                        {
                            return None;
                        }
                        let action = list(op, "successActions").find(|a| {
                            a["$type"] == "SetGlobalValue"
                                && a.get("predicates").is_none()
                                && a.get("target").is_none()
                        })?;
                        let key = hash(action["key"].as_str()?);
                        let value = action["value"].as_f64()? as f32;
                        let (_, _, target) = stepped_modifier(root, key, value, None)?;
                        (target["state"] == "DefenseDown").then_some((key, value))
                    })
                });
            if let Some((key, value)) = signal {
                self.monster_global(entity, key, value);
                if self.spawned_monster_level(entity).is_some() {
                    self.chat
                        .legends
                        .pending_native_events
                        .push(Event::MonsterGlobalSynced { entity, key, value });
                }
            }
        }
        pub(super) fn summon_properties(&self, entity: u32) -> Option<(u32, i32)> {
            let (name, config, _) = self.chat.legends.encounter.effects.linked.get(&entity)?;
            Some((*name, *config))
        }

        pub(super) fn take_death_gadgets(&mut self, entity: u32) -> DeathGadgets {
            let enc = &mut self.chat.legends.encounter;
            enc.expiring_summons.remove(&entity);
            enc.effects.child_abilities.retain(|&(child, _), _| child != entity);
            enc.effects.detonation_orders.retain(|&(child, _), _| child != entity);
            enc.effects.linked.remove(&entity).map(|r| r.2).unwrap_or_default()
        }

        pub(super) fn claim_summon_loss(&mut self, entity: u32, name: u32, local: u32) -> bool {
            let Some(route) = catalog().route(name, local) else {
                return false;
            };
            if route.definition["$type"] != "LoseHP" {
                return false;
            }
            let Some((key, _)) = route
                .pointer
                .strip_prefix("/modifiers/")
                .and_then(|p| p.split_once("/onAdded/"))
            else {
                return false;
            };
            let Some(root) = catalog().ability_by_hash(name) else {
                return false;
            };
            let Some(index) = root["modifiers"]
                .as_object()
                .and_then(|ms| ms.keys().position(|k| k == key))
            else {
                return false;
            };
            self.summon_modifier(entity, name, index as i32, key, &root["modifiers"][key]);
            self.chat
                .legends
                .encounter
                .effects
                .owned
                .contains(&(entity, name, local))
        }

        pub(super) fn summon_can_detonate(&self, entity: u32, name: u32) -> bool {
            let enc = &self.chat.legends.encounter;
            enc.effects
                .detonation_orders
                .get(&(entity, name))
                .is_some_and(|(_, until)| *until > Instant::now())
                || !catalog().ability_by_hash(name).is_some_and(|a| {
                    list(a, "abilityMixins").any(|mix| {
                        mix["globalValueTarget"] == "Owner"
                            && mix["globalValueKey"]
                                .as_str()
                                .is_some_and(|k| enc.effects.owner_orders.contains_key(&hash(k)))
                    })
                })
        }

        fn summon_modifier(&mut self, entity: u32, name: u32, index: i32, key: &str, m: &Value) {
            let Some(root) = catalog().ability_by_hash(name) else {
                return;
            };
            if let Some(boss) = self.stygian.boss_entity
                && let Some((signal, v, dt)) =
                    self.chat
                        .legends
                        .encounter
                        .effects
                        .owner_orders
                        .iter()
                        .find_map(|(&signal, &(v, dt))| {
                            let (_, receiver, _) = stepped_modifier(root, signal, v, Some("Owner"))?;
                            (receiver == key).then_some((signal, v, dt))
                        })
            {
                self.order_summons(boss, signal, v, dt, Some(entity));
            }
            if let Some((position, _)) = list(m, "onAdded").enumerate().find(|(_, a)| {
                a["$type"] == "KillSelf" && a["target"] == "Caster" && a.get("predicates").is_none()
            }) && let Some(monster) = self.chat.spawned.iter().find(|s| s.entity_id == entity)
                && let Some(route) = catalog().native_routes.iter().find(|r| {
                    r.ability == root["abilityName"]
                        && r.pointer == format!("/modifiers/{key}/onAdded/{position}")
                        && catalog().kills_own_caster(r, monster.monster_id)
                })
            {
                if !self.summon_can_detonate(entity, name) {
                    return;
                }
                if matches!(
                    self.resolved_encounter_action(entity, name, route.local_id),
                    Some(NativeServerAction::KillSelfMonster)
                ) {
                    self.chat
                        .legends
                        .encounter
                        .expiring_summons
                        .entry(entity)
                        .or_insert_with(Instant::now);
                }
                return;
            }
            let mut ids = DeathGadgets::new();
            for nested in list(m, "onAdded")
                .filter(|a| {
                    a["$type"] == "AttachModifier" && a.get("target").is_none() && a.get("predicates").is_none()
                })
                .filter_map(|a| root["modifiers"].get(a["modifierName"].as_str()?))
            {
                collect_death_gadgets(&mut ids, nested);
            }
            if ids.is_empty() {
                return;
            }
            let effects = &mut self.chat.legends.encounter.effects;
            if effects.linked.insert(entity, (name, index, ids)).is_some() {
                return;
            }
            if let Some(id) = hp_route(name, key, "onAdded")
                && effects.owned.insert((entity, name, id))
                && let Some(event) = self.run_health(entity, name, id)
            {
                self.chat.legends.pending_native_events.push(event);
            }
        }

        fn order_summons(
            &mut self,
            boss: u32,
            signal: u32,
            value: f32,
            duration: Duration,
            only_child: Option<u32>,
        ) {
            let Some(until) = Instant::now().checked_add(duration) else {
                return;
            };
            let mut selected = vec![];
            for (&(owner, _), &child) in &self.chat.legends.native_summons {
                if owner != boss || only_child.is_some_and(|id| id != child) {
                    continue;
                }
                let Some(monster) = self.chat.spawned.iter().find(|m| m.entity_id == child) else {
                    continue;
                };
                for name in catalog().monster_ability_hashes(monster.monster_id) {
                    let Some(a) = catalog().ability_by_hash(name) else {
                        continue;
                    };
                    if stepped_modifier(a, signal, value, Some("Owner")).is_some_and(|(_, _, m)| {
                        list(m, "onAdded").any(|op| op["$type"] == "SetAnimatorTrigger")
                            && a["modifiers"].as_object().is_some_and(|ms| {
                                ms.values().any(|s| {
                                    list(s, "onAdded")
                                        .any(|op| op["$type"] == "KillSelf" && op["target"] == "Caster")
                                })
                            })
                    }) {
                        selected.push((child, name));
                    }
                }
            }
            if selected.is_empty() {
                return;
            }
            let state = &mut self.chat.legends;
            if only_child.is_none() && !state.encounter.effects.issued_orders.contains_key(&signal) {
                state.encounter.effects.issued_orders.insert(signal, until);
                state.globals.insert((boss, signal), value);
                if !state.pending_native_events.iter().any(|event| matches!(event,
                Event::MonsterGlobalSynced { entity, key, value: v } if *entity == boss && *key == signal && *v == value)) {
                state.pending_native_events.push(Event::MonsterGlobalSynced {
                    entity: boss,
                    key: signal,
                    value,
                });
            }
            }
            for &recipient in &selected {
                state
                    .encounter
                    .effects
                    .detonation_orders
                    .entry(recipient)
                    .or_insert((signal, until));
            }
        }

        pub(super) fn schedule_return_hit(&mut self, boss: u32, gadget: u32) {
            let data = catalog();
            let lookup = |k: &str| self.chat.legends.globals.get(&(boss, hash(k))).copied();
            for fire in data.gadget_startup_bullets(gadget) {
                let Some(b) = data.gadgets.get(&fire["bulletID"].to_string()) else {
                    continue;
                };
                for a in list(&b["definition"], "abilities")
                    .filter_map(|v| data.abilities.get(v["abilityName"].as_str()?))
                {
                    let Some(name) = a["abilityName"].as_str().map(hash) else {
                        continue;
                    };
                    let Some(at) = b["definition"]["timer"]["lifeTime"]
                        .as_f64()
                        .and_then(|t| Duration::try_from_secs_f64(t).ok())
                        .and_then(|dt| Instant::now().checked_add(dt))
                    else {
                        continue;
                    };
                    for branch in list(a, "onAbilityStart")
                        .filter(|p| p["$type"] == "Predicated" && p["targetPredicates"].is_array())
                    {
                        if !list(branch, "targetPredicates")
                            .all(|p| LegendActions::global_predicate(p, &lookup) == Some(true))
                        {
                            continue;
                        }
                        for op in list(branch, "successActions").filter(|op| {
                            op["$type"] == "ApplyModifier"
                                && op["target"] == "Other"
                                && op.get("predicates").is_none()
                        }) {
                            if let Some(local) =
                                op["modifierName"].as_str().and_then(|k| hp_route(name, k, "onAdded"))
                                && matches!(
                                    data.server_action(name, local),
                                    Some(NativeServerAction::LoseHp { .. })
                                )
                            {
                                self.chat
                                    .legends
                                    .encounter
                                    .effects
                                    .returns
                                    .entry((name, local))
                                    .or_default()
                                    .push(at);
                                return;
                            }
                        }
                    }
                }
            }
        }

        pub(super) fn note_return_impact(&mut self, entity: u32, source: u32, name: u32, config: i32) {
            if Some(entity) != self.stygian.boss_entity || !self.seasonal_binding(entity) {
                return;
            }
            let Some((key, _)) = catalog()
                .ability_by_hash(name)
                .and_then(|a| a["modifiers"].as_object()?.iter().nth(usize::try_from(config).ok()?))
            else {
                return;
            };
            let Some(local) = hp_route(name, key, "onAdded") else {
                return;
            };
            let effects = &mut self.chat.legends.encounter.effects;
            if effects.returns.contains_key(&(name, local)) {
                effects.impacts.insert((source, name, local));
            }
        }

        pub(super) fn claim_return_hit(&mut self, source: u32, name: u32, local: u32) -> bool {
            let effects = &mut self.chat.legends.encounter.effects;
            let Some(times) = effects.returns.get_mut(&(name, local)) else {
                return true;
            };
            times.retain(|expires| *expires > Instant::now());
            if times.is_empty() || !effects.returned.insert((source, name, local)) {
                return false;
            }
            times.remove(0);
            true
        }

        pub(super) fn sync_summon_modifiers(&mut self, boss: u32) {
            let state = &self.chat.legends;
            let effects = &state.encounter.effects;
            if effects.child_abilities.is_empty() && effects.sent.is_empty() {
                return;
            }
            let mut wanted = BTreeMap::new();
            for (child, name, index) in self.encounter_owner_modifiers(boss) {
                if let Some(&ability) = effects.child_abilities.get(&(child, name)) {
                    wanted.insert((boss, child, name, index), ability);
                }
            }
            for (&(child, name), &(signal, _)) in &effects.detonation_orders {
                if let Some(&ability) = effects.child_abilities.get(&(child, name))
                    && let Some(&(level, _)) = effects.owner_orders.get(&signal)
                    && let Some(root) = catalog().ability_by_hash(name)
                    && let Some((index, _, _)) = stepped_modifier(root, signal, level, Some("Owner"))
                {
                    wanted.insert((child, child, name, index), ability);
                }
            }
            let state = &mut self.chat.legends;
            let effects = &mut state.encounter.effects;
            effects
                .sent
                .retain(|&(entity, caster, parent, config), &mut (ability, instance)| {
                    if wanted.get(&(entity, caster, parent, config)) == Some(&ability) {
                        return true;
                    }
                    if entity == boss || effects.child_abilities.contains_key(&(entity, parent)) {
                        state.pending_native_events.push(Event::MonsterModifierSynced {
                            entity,
                            caster,
                            ability,
                            parent,
                            config,
                            instance,
                            added: false,
                        });
                    }
                    false
                });
            for (binding @ (entity, caster, parent, config), ability) in wanted {
                if effects.sent.contains_key(&binding)
                    || state
                        .scoped_abilities
                        .range((entity, 0, 0)..=(entity, u32::MAX, u32::MAX))
                        .any(|(slot, &scope)| {
                            scope == (parent, caster) && state.native_modifier_configs.get(slot) == Some(&config)
                        })
                {
                    continue;
                }
                let Some(instance) = (1..=u32::from(u16::MAX).saturating_sub(effects.last_instance))
                    .rev()
                    .find(|&i| !state.scoped_abilities.keys().any(|&(e, _, m)| e == entity && m == i))
                else {
                    continue;
                };
                effects.last_instance = u32::from(u16::MAX) - instance + 1;
                effects.sent.insert(binding, (ability, instance));
                if entity == caster
                    && let Some(&(signal, _)) = effects.detonation_orders.get(&(entity, parent))
                    && let Some(&(level, _)) = effects.owner_orders.get(&signal)
                    && let Some(root) = catalog().ability_by_hash(parent)
                    && let Some((index, _, receiver)) = stepped_modifier(root, signal, level, Some("Owner"))
                    && index == config
                {
                    for action in list(receiver, "onAdded").take_while(|op| op["$type"] != "SetAnimatorTrigger") {
                        if action["$type"] != "SetGlobalValue"
                            || action.get("target").is_some_and(|t| t != "Self" && t != "Caster")
                            || ["predicates", "targetPredicates", "otherTargets"]
                                .iter()
                                .any(|k| action.get(*k).is_some())
                        {
                            continue;
                        }
                        let (Some(key), Some(level)) = (action["key"].as_str(), action["value"].as_f64()) else {
                            continue;
                        };
                        let (key, value) = (hash(key), level as f32);
                        if value.is_finite() && state.globals.get(&(entity, key)) != Some(&value) {
                            state.globals.insert((entity, key), value);
                            state
                                .pending_native_events
                                .push(Event::MonsterGlobalSynced { entity, key, value });
                        }
                    }
                }
                state.pending_native_events.push(Event::MonsterModifierSynced {
                    entity,
                    caster,
                    ability,
                    parent,
                    config,
                    instance,
                    added: true,
                });
            }
        }

        fn tick_summons(&mut self, entity: u32, now: Instant) {
            let state = &mut self.chat.legends;
            state
                .encounter
                .effects
                .detonation_orders
                .retain(|_, (_, deadline)| *deadline > now);
            state.encounter.effects.issued_orders.retain(|&key, deadline| {
                if *deadline > now {
                    return true;
                }
                if state.globals.insert((entity, key), 0.).is_some_and(|v| v != 0.) {
                    state
                        .pending_native_events
                        .push(Event::MonsterGlobalSynced { entity, key, value: 0. });
                }
                false
            });
            for times in state.encounter.effects.returns.values_mut() {
                times.retain(|expires| *expires > now);
            }
            for (source, name, local) in std::mem::take(&mut state.encounter.effects.impacts) {
                if let Some(NativeServerAction::LoseHp {
                    ratio,
                    current_ratio,
                    flat,
                    lethal,
                    limbo_ratio,
                }) = catalog().server_action(name, local)
                    && self.claim_return_hit(source, name, local)
                    && let Some(event) =
                        self.native_lose_monster_hp(entity, ratio, current_ratio, flat, lethal, limbo_ratio)
                {
                    self.chat.legends.pending_native_events.push(event);
                }
            }
        }
        pub(super) fn stellar_field(&mut self, entity: u32, now: Instant) -> Option<Event> {
            let position = self.chat.spawned.iter().find(|m| m.entity_id == entity)?.position;
            let id = STAR_SUPERCONDUCTOR_FIELD.id;
            let lifetime = Duration::from_secs(6);
            for (&instance, g) in &mut self.chat.legends.native_gadgets {
                if g.gadget != id || g.expires.is_some_and(|until| until <= now) {
                    continue;
                }
                let Some(p) = self
                    .entities
                    .handle_by_id(instance)
                    .and_then(|h| self.entities.position(h))
                else {
                    continue;
                };
                if (p.y - position.y).abs() <= 10. && (p.x - position.x).hypot(p.z - position.z) <= 15. {
                    g.expires = now.checked_add(lifetime);
                    return None;
                }
            }
            let event = self.spawn_owned_native_gadget(
                entity,
                id,
                position,
                crate::settings::current().spawn.rotation(),
                Some(lifetime.as_secs_f32()),
            )?;
            Some(event)
        }

        pub(super) fn encounter_modifier(&mut self, slot: (u32, u32, u32), name: u32, index: i32, added: bool) {
            let entity = slot.0;
            if index < 0 || !self.seasonal_binding(entity) {
                return;
            }
            let Some(root) = catalog().ability_by_hash(name) else {
                return;
            };
            let Some((key, m)) = root["modifiers"]
                .as_object()
                .and_then(|ms| ms.iter().nth(index as usize))
            else {
                return;
            };
            let hook = if added { "onAdded" } else { "onRemoved" };
            if self.stygian.boss_entity == Some(entity) {
                if added && self.chat.legends.encounter.entry_exhausted(name, key) {
                    return;
                }
                if added {
                    for predicate in list(root, "onAbilityStart")
                        .flat_map(|b| list(b, "targetPredicates"))
                        .filter(|p| {
                            p["$type"] == "ByTargetGlobalValue"
                                && p["compareType"] == "MoreThanAndEqual"
                                && p["value"] == 1.0
                        })
                    {
                        let Some(signal) = predicate["key"].as_str().map(hash) else {
                            continue;
                        };
                        if let (Some((off, _, _)), Some((on, _, _))) = (
                            stepped_modifier(root, signal, 0., None),
                            stepped_modifier(root, signal, 1., None),
                        ) && off != on
                            && (index == off || index == on)
                        {
                            self.chat
                                .legends
                                .globals
                                .insert((entity, signal), f32::from(index == on));
                        }
                    }
                }
                if let Some((signal, lo, hi)) = self.chat.legends.encounter.attack_window(name, index) {
                    let state = &mut self.chat.legends;
                    let current = state.globals.get(&(entity, signal)).copied();
                    if added && lo.ceil() < hi && lo.ceil() + 1. >= hi {
                        state.encounter.step_changed(signal);
                        state.globals.insert((entity, signal), lo.ceil());
                    } else if !added && current.is_some_and(|v| (lo..hi).contains(&v)) {
                        state.encounter.step_changed(signal);
                        state.globals.remove(&(entity, signal));
                    }
                }
                for op in list(m, hook).filter(|a| {
                    a["$type"] == "SetGlobalValueV2"
                        && ["target", "predicates", "otherTargets", "useLimitRange"]
                            .iter()
                            .all(|k| a.get(*k).is_none())
                }) {
                    let Some(k) = op["key"].as_str().map(hash) else {
                        continue;
                    };
                    let Some(v) = op.get("value").map_or(Some(0.), Value::as_f64) else {
                        continue;
                    };
                    let state = &mut self.chat.legends;
                    if state.encounter.controls_step(k) && (v as f32).is_finite() {
                        state.encounter.step_changed(k);
                        state.globals.insert((entity, k), v as f32);
                    }
                }
                self.modifier_health(slot, name, key, m, added);
                if let Some(&pulse) = self.chat.legends.encounter.effects.tickers.get(&(name, key.clone())) {
                    let effects = &mut self.chat.legends.encounter.effects;
                    if effects.pulse_aliases.contains_key(&pulse) {
                        if added {
                            effects.active_tickers.insert(slot);
                        } else {
                            effects.active_tickers.remove(&slot);
                        }
                    }
                    self.layer_pulse(entity, pulse, added);
                }
                if added && m["onAttackLanded"].is_array() {
                    let state = &mut self.chat.legends;
                    for op in list(m, "onAdded")
                        .filter(|op| op["$type"] == "AddGlobalValueV2" && op.get("predicates").is_none())
                    {
                        if let (Some(k), Some(step)) = (op["key"].as_str(), op["value"].as_f64())
                            && list(m, "onAttackLanded")
                                .flat_map(|b| list(b, "successActions"))
                                .flat_map(|op| list(op, "predicates"))
                                .any(|p| p["key"] == k)
                            && step == 1.
                        {
                            let n = state.encounter.entry_counts.entry(hash(k)).or_default();
                            *n = n.saturating_add(1);
                            let entry = state.globals.entry((entity, hash(k))).or_default();
                            *entry = entry.max(*n as f32);
                        }
                    }
                }
                if added {
                    for op in list(m, hook).filter(|op| {
                        op["$type"] == "ApplyModifier"
                            && ["target", "otherTargets", "predicates", "delay"]
                                .iter()
                                .all(|k| op.get(*k).is_none())
                    }) {
                        if let Some((signal, level, duration)) = op["modifierName"]
                            .as_str()
                            .and_then(|k| root["modifiers"].get(k))
                            .and_then(owner_signal)
                        {
                            self.order_summons(entity, signal, level, duration, None);
                        }
                    }
                }
                if let Some((signal, level, duration)) = owner_signal(m) {
                    if added {
                        self.order_summons(entity, signal, level, duration, None);
                    } else if self
                        .chat
                        .legends
                        .encounter
                        .effects
                        .issued_orders
                        .remove(&signal)
                        .is_some()
                    {
                        self.chat
                            .legends
                            .encounter
                            .effects
                            .detonation_orders
                            .retain(|_, (key, _)| *key != signal);
                        self.chat.legends.globals.insert((entity, signal), 0.);
                        self.chat
                            .legends
                            .pending_native_events
                            .push(Event::MonsterGlobalSynced {
                                entity,
                                key: signal,
                                value: 0.,
                            });
                    }
                }
            } else if added {
                self.chat
                    .legends
                    .encounter
                    .effects
                    .child_abilities
                    .insert((entity, name), slot.1);
                self.summon_modifier(entity, name, index, key, m);
            }
            let mut ids = child_cleanup(root, m, hook);
            for op in list(m, hook).filter(|a| {
                a["$type"] == "RemoveUniqueModifier" && a.get("predicates").is_none() && a.get("target").is_none()
            }) {
                if let Some(state) = op["modifierName"].as_str().and_then(|key| root["modifiers"].get(key)) {
                    ids.extend(child_cleanup(root, state, "onRemoved"));
                }
            }
            if added && m["state"] == "DefenseDown" && self.stygian.boss_entity == Some(entity) {
                for op in list(m, hook)
                    .filter(|op| op["$type"] == "SetGlobalValueV2" && op["value"].as_f64().unwrap_or(0.) == 0.)
                {
                    if let Some(ids_to_remove) = op["key"]
                        .as_str()
                        .and_then(|k| self.chat.legends.encounter.effects.phase_cleanup.get(&hash(k)))
                    {
                        ids.extend(ids_to_remove);
                    }
                }
            }
            if !ids.is_empty() {
                let events = self.retire_selected_gadgets(entity, &ids);
                self.chat.legends.pending_native_events.extend(events);
            }
        }

        fn run_health(&mut self, entity: u32, name: u32, local: u32) -> Option<Event> {
            let action = self.resolved_encounter_action(entity, name, local);
            let state = &mut self.chat.legends;
            state.encounter.landed.remove(&(name, local));
            if let Some(&key) = state.encounter.hit_inputs.get(&(name, local)) {
                state.encounter.derived.remove(&key);
                state.globals.remove(&(entity, key));
                state
                    .encounter
                    .effects
                    .timed_removals
                    .retain(|_, (_, n, id)| (*n, *id) != (name, local));
            }
            match action? {
                NativeServerAction::LoseHp {
                    ratio,
                    current_ratio,
                    flat,
                    lethal,
                    limbo_ratio,
                } => self.native_lose_monster_hp(entity, ratio, current_ratio, flat, lethal, limbo_ratio),
                NativeServerAction::HealHp { ratio, flat } => self.native_heal_monster(entity, ratio, flat),
                _ => None,
            }
        }

        fn modifier_health(&mut self, slot: (u32, u32, u32), name: u32, key: &str, m: &Value, added: bool) {
            let entity = slot.0;
            let encounter = &mut self.chat.legends.encounter;
            let effects = &mut encounter.effects;
            if let Some(layer) = effects.layers.get_mut(&name) {
                effects.owned.insert((entity, name, layer.cost));
                let ui = list(m, "modifierMixins").any(|v| v["$type"] == "MultiElementShieldUIMixin");
                let top = list(m, "modifierMixins").any(|v| v["$type"] == "ElementShieldMixin");
                if added && (ui || top) {
                    if !layer.active {
                        layer.observed = layer.before_ui.is_some();
                        layer.remaining = layer.before_ui.take().unwrap_or(layer.capacity);
                        layer.filling = true;
                    }
                    layer.active = true;
                    layer.last_confirmed = None;
                } else if !added && ui {
                    effects.end_layers(name);
                }
            }
            let periodic = m
                .get("thinkInterval")
                .and_then(Value::as_f64)
                .and_then(|t| Duration::try_from_secs_f64(t).ok())
                .filter(|d| !d.is_zero())
                .filter(|_| list(m, "onAdded").any(|a| matches!(a["$type"].as_str(), Some("LoseHP" | "HealHP"))))
                .and_then(|t| hp_route(name, key, "onThinkInterval").map(|id| (t, id)));
            let mut execute = None;
            for hook in ["onAdded", "onRemoved"] {
                if !m[hook].is_array() {
                    continue;
                }
                let Some(id) = hp_route(name, key, hook) else {
                    continue;
                };
                let Some(route) = catalog().route(name, id) else {
                    continue;
                };
                if effects.layers.get(&name).is_some_and(|l| l.cost == id) {
                    if added
                        && hook == "onAdded"
                        && let Some(layer) = effects.layers.get_mut(&name)
                    {
                        layer.break_hook_seen = layer.active
                            && layer.break_signal.is_some_and(|(signal, level)| {
                                self.chat.legends.globals.get(&(entity, signal)) == Some(&level)
                            });
                    }
                    continue;
                }
                if periodic.is_none()
                    && route.definition["$type"] != "HealHP"
                    && !(hook == "onRemoved"
                        && route.definition["$type"] == "LoseHP"
                        && m.get("modifierMixins").is_none())
                {
                    continue;
                }
                effects.owned.insert((entity, name, id));
                if hook == "onRemoved"
                    && periodic.is_none()
                    && let Some(duration) =
                        m["duration"].as_f64().and_then(|s| Duration::try_from_secs_f64(s).ok())
                    && let Some(until) = Instant::now().checked_add(duration)
                {
                    if added {
                        if m["stacking"] == "Unique" {
                            effects.timed_removals.retain(|_, (_, n, l)| (*n, *l) != (name, id));
                        }
                        effects.timed_removals.insert(slot, (until, name, id));
                    } else if effects.timed_removals.remove(&slot).is_none()
                        || encounter.landed.contains_key(&(name, id))
                    {
                        continue;
                    }
                }
                if (hook == "onAdded") == added {
                    execute = Some(id);
                }
            }
            if let Some((interval, local)) = periodic {
                effects.owned.insert((entity, name, local));
                if let Some(layer) = effects.layers.get_mut(&name) {
                    layer.converting = added;
                    layer.before_ui = None;
                }
                if added {
                    if let Some(next) = Instant::now().checked_add(interval) {
                        effects.periodic.insert((name, local), (next, interval));
                    }
                } else {
                    effects.periodic.remove(&(name, local));
                    if let Some(layer) = effects.layers.get_mut(&name) {
                        layer.filling = false;
                    }
                }
            }
            if let Some(local) = execute
                && let Some(event) = self.run_health(entity, name, local)
            {
                self.chat.legends.pending_native_events.push(event);
            }
        }

        pub(super) fn tick_encounter_effects(&mut self, now: Instant) {
            let Some(entity) = self.stygian.boss_entity else {
                return;
            };
            if !self.seasonal_binding(entity) {
                return;
            }
            self.tick_summons(entity, now);
            let state = &mut self.chat.legends;
            let mut due = vec![];
            state
                .encounter
                .effects
                .timed_removals
                .retain(|slot, (until, name, local)| {
                    if *until > now {
                        return true;
                    }
                    if state.scoped_abilities.get(slot) == Some(&(*name, entity))
                        && !state.encounter.landed.contains_key(&(*name, *local))
                    {
                        due.push((*name, *local));
                    }
                    false
                });
            due.extend(
                state
                    .encounter
                    .landed
                    .iter()
                    .filter_map(|(key, (deadline, _, _))| (*deadline <= now).then_some(*key)),
            );
            due.sort_unstable();
            due.dedup();
            for (name, id) in due {
                if let Some(event) = self.run_health(entity, name, id) {
                    self.chat.legends.pending_native_events.push(event);
                }
            }
            if self.chat.legends.encounter.effects.periodic.is_empty() {
                return;
            }
            let pending = std::mem::take(&mut self.chat.legends.encounter.effects.periodic);
            for ((name, id), (mut next, interval)) in pending {
                let mut last = None;
                let mut running = true;
                while next <= now {
                    let Some(event) = self.run_health(entity, name, id) else {
                        running = false;
                        break;
                    };
                    let killed = matches!(event, Event::MonsterHealthChanged { killed: true, .. });
                    last = Some(event);
                    if killed {
                        running = false;
                        break;
                    }
                    let Some(t) = next.checked_add(interval) else {
                        running = false;
                        break;
                    };
                    next = t;
                }
                if running {
                    self.chat
                        .legends
                        .encounter
                        .effects
                        .periodic
                        .insert((name, id), (next, interval));
                }
                if let Some(e) = last {
                    self.chat.legends.pending_native_events.push(e);
                }
            }
        }

        pub(super) fn layer_effect_echo(&self, name: u32) -> bool {
            let e = &self.chat.legends.encounter.effects;
            if e.active_tickers
                .iter()
                .any(|slot| self.chat.legends.scoped_abilities.get(slot) == Some(&(name, slot.0)))
            {
                return true;
            }
            e.layers
                .get(&name)
                .is_some_and(|l| l.filling && l.active && l.converting)
        }

        pub(super) fn confirm_layer_break(&mut self, slot: (u32, u32, u32)) {
            let state = &mut self.chat.legends;
            let Some(&(name, owner)) = state.scoped_abilities.get(&slot) else {
                return;
            };
            let Some(l) = state.encounter.effects.layers.get_mut(&name) else {
                return;
            };
            if owner != slot.0 || !l.active || l.remaining == 0 || l.last_confirmed == Some(slot) {
                return;
            }
            l.last_confirmed = Some(slot);
            let next = l.remaining - 1;
            self.set_layers(owner, name, next);
        }

        fn set_layers(&mut self, entity: u32, name: u32, count: u32) {
            let state = &mut self.chat.legends;
            let Some(l) = state.encounter.effects.layers.get_mut(&name) else {
                return;
            };
            if !l.active || count >= l.remaining {
                return;
            }
            let (key, cost, delta) = (l.counter, l.cost, l.remaining - count);
            l.remaining = count;
            l.break_hook_seen = false;
            l.filling &= l.converting;
            state.globals.insert((entity, key), count as f32);
            let mut last = None;
            for _ in 0..delta {
                let Some(event) = self.run_health(entity, name, cost) else {
                    break;
                };
                last = Some(event);
            }
            if let Some(e) = last {
                self.chat.legends.pending_native_events.push(e);
            }
        }

        fn layer_pulse(&mut self, entity: u32, pulse: u32, active: bool) {
            let state = &mut self.chat.legends;
            let e = &mut state.encounter.effects;
            let Some(&(key, amount)) = e.pulse_aliases.get(&pulse) else {
                return;
            };
            if !active {
                e.pulses.remove(&pulse);
                e.previous_counts.remove(&key);
                return;
            }
            if e.pulses.contains(&pulse) {
                return;
            }
            let Some(&value) = state.globals.get(&(entity, amount)) else {
                return;
            };
            if let Some((name, count)) = self.layer_transition(entity, key, value) {
                self.chat.legends.encounter.effects.pulses.insert(pulse);
                self.set_layers(entity, name, count);
            }
        }

        fn layer_transition(&self, entity: u32, key: u32, value: f32) -> Option<(u32, u32)> {
            let state = &self.chat.legends;
            let effects = &state.encounter.effects;
            if effects.pulses.contains(&key) {
                return None;
            }
            for (source, i, j, amount) in effects.transitions.get(&key)? {
                let root = catalog().ability_by_hash(*source)?;
                let branch = &root["onAbilityStart"][*i];
                let op = &branch["successActions"][*j];
                let read = |k: &str| state.globals.get(&(entity, hash(k))).copied();
                if read(amount) != Some(value)
                    || value <= 0.
                    || value.fract() != 0.
                    || !list(branch, "targetPredicates")
                        .chain(list(op, "predicates"))
                        .all(|p| LegendActions::global_predicate(p, &read) == Some(true))
                {
                    continue;
                }
                let counter = hash(op["key"].as_str()?);
                let Some((&name, l)) = effects.layers.iter().find(|(_, l)| l.active && l.counter == counter)
                else {
                    continue;
                };
                let min = LegendActions::property_value(&op["minValue"], &read)?;
                if min < 0. || min.fract() != 0. {
                    continue;
                }
                return Some((
                    name,
                    effects
                        .previous_counts
                        .get(&key)
                        .copied()
                        .unwrap_or(l.remaining)
                        .min(l.capacity)
                        .saturating_sub(value as u32)
                        .max(min as u32),
                ));
            }
            None
        }

        pub(super) fn encounter_signal(&mut self, entity: u32, key: u32, value: f32) {
            if !self.seasonal_binding(entity) {
                return;
            }
            if self.stygian.boss_entity != Some(entity) {
                let Some(child) = self.chat.spawned.iter().find(|m| m.entity_id == entity).copied() else {
                    return;
                };
                for name in catalog().monster_ability_hashes(child.monster_id) {
                    let Some(root) = catalog().ability_by_hash(name) else {
                        continue;
                    };
                    if value > 0.
                        && let Some(boss) = self.stygian.boss_entity
                    {
                        let order = self.chat.legends.encounter.effects.owner_orders.iter().find_map(
                            |(&signal, &(v, dt))| {
                                let (_, _, step) = stepped_modifier(root, signal, v, Some("Owner"))?;
                                list(step, "onAdded")
                                    .any(|a| {
                                        a["$type"] == "SetGlobalValue"
                                            && a["key"].as_str().map(hash) == Some(key)
                                            && a["value"].as_f64() == Some(f64::from(value))
                                    })
                                    .then_some((signal, v, dt))
                            },
                        );
                        if let Some((signal, v, dt)) = order {
                            self.order_summons(boss, signal, v, dt, Some(entity));
                        }
                    }
                    if let Some((index, k, m)) = stepped_modifier(root, key, value, None) {
                        if self
                            .summon_properties(entity)
                            .is_some_and(|(n, i)| n == name && i != index)
                        {
                            self.chat.legends.encounter.effects.linked.remove(&entity);
                        }
                        self.summon_modifier(entity, name, index, k, m);
                    }
                }
                return;
            }
            if let Some(&(expected, dt)) = self.chat.legends.encounter.effects.owner_orders.get(&key) {
                if value == expected {
                    self.order_summons(entity, key, value, dt, None);
                } else if value == 0. {
                    let effects = &mut self.chat.legends.encounter.effects;
                    effects.issued_orders.remove(&key);
                    effects.detonation_orders.retain(|_, (signal, _)| *signal != key);
                }
            }
            if value == 0.
                && self.chat.legends.encounter.effects.weak_reset.contains(&key)
                && let Some(ids) = self.chat.legends.encounter.effects.phase_cleanup.get(&key)
            {
                let removed = self.retire_selected_gadgets(entity, &ids.iter().copied().collect::<Vec<_>>());
                self.chat.legends.pending_native_events.extend(removed);
            }
            let effects = &mut self.chat.legends.encounter.effects;
            for layer in effects.layers.values_mut() {
                if layer.break_signal.is_some_and(|(signal, _)| signal == key) {
                    layer.break_hook_seen = false;
                }
                if !layer.active && layer.counter == key {
                    layer.before_ui =
                        (value.fract() == 0. && value >= 1. && value <= layer.capacity as f32 && layer.converting)
                            .then_some(value as u32);
                }
            }
            if let Some(&signal) = effects.snapshots.get(&key) {
                if value.fract() == 0.
                    && value >= 1.
                    && effects.layers.values().any(|l| l.active && value <= l.capacity as f32)
                {
                    effects.previous_counts.insert(signal, value as u32);
                }
                return;
            }
            if effects.pulse_aliases.contains_key(&key) {
                self.layer_pulse(entity, key, value > 0.);
                return;
            }
            if value == 0. {
                self.chat.legends.encounter.effects.pulses.remove(&key);
            } else if let Some((name, count)) = self.layer_transition(entity, key, value) {
                let effects = &mut self.chat.legends.encounter.effects;
                effects.pulses.insert(key);
                for (&pulse, &(signal, _)) in &effects.pulse_aliases {
                    if signal == key {
                        effects.pulses.insert(pulse);
                    }
                }
                effects.previous_counts.remove(&key);
                self.set_layers(entity, name, count);
                return;
            }
            let state = &mut self.chat.legends;
            if let Some((&name, layer)) = state
                .encounter
                .effects
                .layers
                .iter_mut()
                .find(|(_, l)| l.counter == key && l.active)
            {
                let physical_break = std::mem::take(&mut layer.break_hook_seen);
                if layer.filling
                    && value.fract() == 0.
                    && value >= 1.
                    && value <= layer.capacity as f32
                    && (!layer.observed || value >= layer.remaining as f32)
                {
                    layer.observed = true;
                    layer.remaining = value as u32;
                    return;
                }
                let initializing = layer.filling && value == 0. && !physical_break && layer.converting;
                if !initializing
                    && value.fract() == 0.
                    && value < layer.remaining as f32
                    && (value >= 1. || (value == 0. && layer.remaining == 1))
                {
                    let single = layer.remaining == value as u32 + 1;
                    let slots: Vec<_> = self
                        .self_modifiers(entity)
                        .filter_map(|(slot, (n, i))| {
                            if n != name {
                                return None;
                            }
                            let m = catalog().ability_by_hash(n)?["modifiers"]
                                .as_object()?
                                .values()
                                .nth(i as usize)?;
                            list(m, "modifierMixins")
                                .any(|v| v["$type"] == "ElementShieldMixin")
                                .then_some(slot)
                        })
                        .collect();
                    if single && let [slot] = slots.as_slice() {
                        self.end_protection(*slot, "layer counter");
                    }
                    self.set_layers(entity, name, value as u32);
                } else {
                    state.globals.insert((entity, key), layer.remaining as f32);
                }
            }
        }
    }
}

mod encounter {
    use super::hash;
    use crate::settings::current as runtime_rules;
    use astralia_core::domain::SpawnedMonster;
    use astralia_protocol::resource::legend_actions::{LegendActions, NativeServerAction, catalog};
    use serde_json::Value;
    use std::collections::BTreeMap;

    #[derive(Default, Debug)]
    pub(super) struct Encounter {
        remaining: BTreeMap<(u32, String), u32>,
        entity: u32,
        pub(super) shields: super::shields::ShieldRules,
        pub(super) effects: super::mechanics::Effects,
        pub(super) derived: BTreeMap<u32, f32>,
        overrides: BTreeMap<u32, BTreeMap<u32, f32>>,
        pub(super) pending_summons: BTreeMap<(u32, u32, u32), PendingSummon>,
        pub(super) consumed_projectiles: BTreeMap<u32, std::time::Instant>,
        pub(super) expiring_summons: BTreeMap<u32, std::time::Instant>,
        running: std::collections::BTreeSet<(u32, String)>,
        last_hit: Option<u64>,
        heal_inputs: BTreeMap<u32, bool>,
        pub(super) landed: BTreeMap<(u32, u32), (std::time::Instant, u32, f32)>,
        pub(super) hit_inputs: BTreeMap<(u32, u32), u32>,
        pub(super) entry_counts: BTreeMap<u32, u32>,
        steps: Vec<(u32, i32, u32, f32, f32)>,
        attack_steps: Vec<(u32, i32, u32, f32, f32)>,
        property_keys: std::collections::BTreeSet<u32>,
        observed_steps: std::collections::BTreeSet<u32>,
        permanent: Vec<(u32, i32)>,
        summon_links: BTreeMap<u32, Vec<(u32, i32)>>,
        recoil: Vec<(u32, String, String)>,
        spent_recoil: std::collections::BTreeSet<usize>,
    }

    #[derive(Clone, Copy, Debug)]
    pub(super) struct PendingSummon {
        pub wire: u32,
        pub name: u32,
        pub local: u32,
        pub deadline: std::time::Instant,
    }

    fn find_recoil(name: u32, node: &Value, path: &str, out: &mut Vec<(u32, String, String)>) {
        match node {
            Value::Object(map) => {
                let prop = &node["attackInfo"]["attackProperty"];
                if node["$type"] == "DamageByAttackValue"
                    && prop["trueDamage"] == true
                    && prop["ignoreModifyDamage"] == true
                    && node.get("otherTargets").is_none()
                    && ["target", "attacker"]
                        .iter()
                        .all(|key| node.get(key).is_none_or(|v| v == "Self"))
                    && let Some(key) = prop["damageExtra"].as_str()
                {
                    out.push((name, path.to_owned(), key.to_owned()));
                }
                for (key, v) in map.iter().filter(|(_, v)| v.is_object() || v.is_array()) {
                    find_recoil(
                        name,
                        v,
                        &format!("{path}/{}", key.replace('~', "~0").replace('/', "~1")),
                        out,
                    );
                }
            }
            Value::Array(list) => {
                for (i, v) in list.iter().enumerate() {
                    find_recoil(name, v, &format!("{path}/{i}"), out);
                }
            }
            _ => {}
        }
    }

    #[derive(Clone)]
    struct Frame<'a> {
        owner: u32,
        hp: f32,
        max: f32,
        ability: &'a Value,
        input: &'a BTreeMap<(u32, u32), f32>,
        values: BTreeMap<u32, f32>,
        overrides: BTreeMap<u32, f32>,
    }
    impl Frame<'_> {
        fn read(&self, key: &str) -> Option<f32> {
            match key {
                "FIGHT_PROP_CUR_HP" => Some(self.hp),
                "FIGHT_PROP_MAX_HP" => Some(self.max),
                _ => self
                    .overrides
                    .get(&hash(key))
                    .or_else(|| self.values.get(&hash(key)))
                    .or_else(|| self.input.get(&(self.owner, hash(key))))
                    .copied()
                    .or_else(|| self.ability["abilitySpecials"][key].as_f64().map(|n| n as f32)),
            }
        }
        fn eval(&self, v: &Value) -> Option<f32> {
            LegendActions::property_value(v, &|k| self.read(k))
        }
        fn allowed(&self, predicates: &Value) -> Option<bool> {
            if predicates.is_null() {
                return Some(true);
            }
            for p in predicates.as_array()? {
                if !LegendActions::global_predicate(p, &|k| self.read(k))? {
                    return Some(false);
                }
            }
            Some(true)
        }
        fn exhausted_counter(&self, ops: &Value, action: &Value) -> bool {
            action["predicates"].as_array().into_iter().flatten().any(|p| {
                if p["$type"] != "ByTargetGlobalValue" || p["compareType"] != "LessAndEqual" {
                    return false;
                }
                let Some(key) = p["key"].as_str() else {
                    return false;
                };
                let (Some(current), Some(limit)) = (self.read(key), self.eval(&p["value"])) else {
                    return false;
                };
                current >= limit
                    && ops.as_array().into_iter().flatten().any(|op| {
                        op["$type"] == "AddGlobalValueV2"
                            && op["key"] == key
                            && op["value"].as_f64().is_some_and(|n| n > 0.)
                    })
            })
        }
        fn write(&mut self, a: &Value, add: bool) -> Option<()> {
            let key = a["key"].as_str()?;
            let mut v = match a.get("value") {
                None => 0.,
                Some(v) => self.eval(v)?,
            };
            if add {
                v += self.read(key).unwrap_or_default();
            }
            if a["useLimitRange"] == true {
                let min = match a.get("minValue") {
                    None => 0.,
                    Some(v) => self.eval(v)?,
                };
                let max = self.eval(&a["maxValue"])?;
                if min > max {
                    return None;
                }
                v = v.clamp(min, max);
            }
            if !v.is_finite() {
                return None;
            }
            self.values.insert(hash(key), v);
            Some(())
        }
        fn apply(&mut self, a: &Value) -> Option<()> {
            if a.get("otherTargets").is_some()
                || a["target"]
                    .as_str()
                    .is_some_and(|t| !matches!(t, "Self" | "Caster" | "Target"))
                || !self.allowed(&a["predicates"])?
            {
                return Some(());
            }
            match a["$type"].as_str()? {
                "SetGlobalValueToOverrideMap" => {
                    let key = a["overrideMapKey"].as_str()?;
                    let value = self.read(a["globalValueKey"].as_str()?)?;
                    if key.is_empty() || !value.is_finite() {
                        return None;
                    }
                    self.overrides.insert(hash(key), value);
                }
                "SetOverrideMapValue" => {
                    let key = a["overrideMapKey"].as_str()?;
                    let value = match a.get("value") {
                        None => 0.,
                        Some(expr) => self.eval(expr)?,
                    };
                    if key.is_empty() || !value.is_finite() {
                        return None;
                    }
                    self.overrides.insert(hash(key), value);
                }
                "SetGlobalValue" | "SetGlobalValueV2" => self.write(a, false)?,
                "AddGlobalValueV2" => self.write(a, true)?,
                "SetGlobalValueListV2" => {
                    let mut lists = a.as_object()?.values().filter_map(Value::as_array).filter(|v| {
                        !v.is_empty() && v.iter().all(|row| row["key"].is_string() && row.get("$type").is_none())
                    });
                    let list = lists.next()?;
                    if lists.next().is_some() {
                        return None;
                    }
                    for v in list {
                        self.write(v, false)?;
                    }
                }
                "Predicated" if a.get("targetPredicates").is_some() => {
                    let branch = if self.allowed(&a["targetPredicates"])? {
                        "successActions"
                    } else {
                        "failActions"
                    };
                    for action in a[branch].as_array().into_iter().flatten() {
                        self.apply(action)?;
                    }
                }
                _ => {}
            }
            Some(())
        }
        fn before<'a>(&mut self, root: &'a Value, pointer: &str) -> Option<&'a [Value]> {
            let mut node = root;
            let mut tail = &[][..];
            for part in pointer.strip_prefix('/')?.split('/') {
                if let Some(list) = node.as_array() {
                    let index = part.parse::<usize>().ok()?;
                    node = list.get(index)?;
                    for action in &list[..index] {
                        if matches!(
                            action["$type"].as_str(),
                            Some(
                                "SetGlobalValue"
                                    | "SetGlobalValueV2"
                                    | "AddGlobalValueV2"
                                    | "SetGlobalValueListV2"
                                    | "SetOverrideMapValue"
                                    | "Predicated"
                            )
                        ) {
                            self.apply(action)?;
                        }
                    }
                    tail = &list[index + 1..];
                } else {
                    if matches!(part, "successActions" | "failActions")
                        && node["$type"] == "Predicated"
                        && self.allowed(&node["targetPredicates"])? != (part == "successActions")
                    {
                        return None;
                    }
                    node = node.get(part.replace("~1", "/").replace("~0", "~"))?;
                }
            }
            self.allowed(&node["predicates"])?.then_some(tail)
        }
    }

    fn resistance_multiplier(r: f64) -> f64 {
        let rules = &astralia_combat::profile::rules().values;
        if r < 0. {
            1. - r / rules.negative_resistance_divisor
        } else if r >= rules.resistance_threshold {
            1. / (1. + rules.high_resistance_factor * r)
        } else {
            1. - r
        }
    }

    impl crate::world::World {
        pub(crate) fn encounter_contact_damage(
            &self,
            entity: u32,
            anim: Option<u32>,
            projectile: Option<u32>,
            hit: &astralia_core::domain::CombatHitEvidence,
            defense: f64,
            resistances: &[(&str, f64)],
        ) -> Option<f32> {
            use astralia_core::domain::CombatElement::*;
            let mare = self.mare_actor(entity).is_some();
            if (!mare && hit.damage_before_amplification != 0.)
                || hit.reported_hp_damage != 0.
                || hit.kind.is_some()
                || !defense.is_finite()
            {
                return None;
            }
            let monster = self.chat.spawned.iter().find(|m| m.entity_id == entity)?;
            let data = catalog();
            let projectile = projectile.or_else(|| {
                let wire = hit.ability_entity?;
                (self.monster_projectile_owner(wire) == Some(entity)).then_some(wire)
            });
            let mut kind = hit.element;
            if mare {
                if let Some(wire) = projectile {
                    if self.monster_projectile_owner(wire) != Some(entity) {
                        return None;
                    }
                    match self.native_owned_gadget(wire)?.gadget {
                        id if (runtime_rules().watcher_tracking_bullet..=runtime_rules().watcher_ground_wave)
                            .contains(&id) =>
                        {
                            kind = Some(Anemo)
                        }
                        id if id == runtime_rules().watcher_time_item => return None,
                        _ => {}
                    }
                } else if let Some(event) = anim
                    && let Some((_, property)) =
                        data.monster_configs.get(&monster.monster_id.to_string())?["combat"]["attack_properties"]
                            .as_object()?
                            .iter()
                            .find(|(name, _)| hash(name) == event)
                {
                    kind = match property["elementType"].as_str() {
                        Some("Wind") => Some(Anemo),
                        Some("Ice") => Some(Cryo),
                        Some("Electric") => Some(Electro),
                        None => Some(Physical),
                        _ => kind,
                    };
                }
            }
            let (element, native) = match kind? {
                Physical => ("Physical", "Physical"),
                Pyro => ("Pyro", "Fire"),
                Hydro => ("Hydro", "Water"),
                Electro => ("Electro", "Electric"),
                Cryo => ("Cryo", "Ice"),
                Dendro => ("Dendro", "Grass"),
                Geo => ("Geo", "Rock"),
                Anemo => ("Anemo", "Wind"),
            };
            let ratio = if let Some(wire) = projectile {
                if self.monster_projectile_owner(wire) != Some(entity) {
                    return None;
                }
                let g = self.native_owned_gadget(wire)?;
                let def = &data.gadgets.get(&g.gadget.to_string())?["definition"];
                let roots = def["abilities"]
                    .as_array()?
                    .iter()
                    .filter_map(|entry| data.ability_by_hash(hash(entry["abilityName"].as_str()?)));
                if mare && g.gadget == runtime_rules().watcher_ground_wave {
                    let frozen = self.chat.legends.globals.get(&(wire, hash("_GROUND_WAVE_FROZEN_"))) == Some(&1.);
                    let key = if frozen {
                        "GroundWaveFrozenDamage"
                    } else {
                        "GroundWaveDamage"
                    };
                    roots.filter_map(|root| root["abilitySpecials"][key].as_f64()).next()?
                } else {
                    ability_damage_ratio(roots, native, element)?
                }
            } else if let Some(event) = anim {
                let cfg = data.monster_configs.get(&monster.monster_id.to_string())?;
                let mut candidates = cfg["combat"]["attack_properties"]
                    .as_object()?
                    .iter()
                    .filter(|(key, _)| hash(key) == event);
                let (_, property) = candidates.next()?;
                if candidates.next().is_some()
                    || property["trueDamage"] == true
                    || property.get("damageExtra").is_some()
                    || property["elementType"]
                        .as_str()
                        .is_some_and(|v| v != native && v != element)
                {
                    return None;
                }
                property["damagePercentage"].as_f64()?
            } else {
                let origin = hit.ability_entity?;
                let name = hit.ability_parent?;
                if !matches!(origin >> 27, 2 | 9)
                    || (origin & 0x07ff_ffff) != entity
                    || !data.accepts(monster.monster_id, name)
                {
                    return None;
                }
                ability_damage_ratio(std::iter::once(data.ability_by_hash(name)?), native, element)?
            };
            if mare && hit.damage_before_amplification > 0. {
                let amount = hit.damage_before_amplification * hit.amplification.unwrap_or(1.);
                return (amount.is_finite() && amount > 0.).then_some(amount);
            }
            let res = resistances.iter().find(|row| row.0 == element).map_or(0., |row| row.1);
            let mitigation = astralia_protocol::resource::defense::rules()?
                .ordinary_factor(u32::from(monster.level), defense)?;
            let amount = (f64::from(monster.stats[1])
                * ratio
                * mitigation
                * resistance_multiplier(res)
                * f64::from(hit.amplification.unwrap_or(1.))) as f32;
            (amount.is_finite() && amount > 0.).then_some(amount)
        }

        pub(crate) fn encounter_attack_landed(
            &mut self,
            entity: u32,
            anim: Option<u32>,
            projectile: Option<u32>,
            sequence: u64,
        ) {
            if !self.seasonal_binding(entity) || self.stygian.boss_entity != Some(entity) {
                return;
            }
            let state = &self.chat.legends;
            if sequence != 0 && state.encounter.last_hit.is_some_and(|last| last >= sequence) {
                return;
            }
            let Some(m) = self.chat.spawned.iter().find(|m| m.entity_id == entity) else {
                return;
            };
            let data = catalog();
            let Some(cfg) = data.monster_configs.get(&m.monster_id.to_string()) else {
                return;
            };
            let event = anim.filter(|_| projectile.is_none()).and_then(|h| {
                cfg["combat"]["attack_extras"]
                    .as_object()?
                    .iter()
                    .find(|(k, _)| hash(k) == h)
                    .map(|(_, v)| v)
            });
            let bullet = projectile.and_then(|wire| {
                if self.monster_projectile_owner(wire) != Some(entity) {
                    return None;
                }
                let id = self.native_owned_gadget(wire)?.gadget;
                data.gadgets.get(&id.to_string()).map(|g| &g["definition"])
            });
            if event.is_none() && bullet.is_none() && (anim.is_some() || projectile.is_some()) {
                return;
            }
            let hp = self.spawned_monster_hp(entity).map(|p| p.0).unwrap_or(m.stats[0]);
            let mut tickets = Vec::new();
            for &(name, i, phase, lo, hi) in &state.encounter.attack_steps {
                let Some(root) = data.ability_by_hash(name) else {
                    continue;
                };
                let Some(modifier) = root["modifiers"].as_object().and_then(|ms| ms.values().nth(i as usize))
                else {
                    continue;
                };
                let Some(hooks) = modifier["onAttackLanded"].as_array() else {
                    continue;
                };
                let phase_active = state
                    .globals
                    .get(&(entity, phase))
                    .is_some_and(|v| (lo..hi).contains(v));
                let attached = self.self_modifiers(entity).any(|(_, pair)| pair == (name, i));
                if !phase_active && (!attached || state.encounter.observed_steps.contains(&phase)) {
                    continue;
                }
                for branch in hooks {
                    let Some(preds) = branch["targetPredicates"].as_array() else {
                        continue;
                    };
                    if branch["$type"] != "Predicated"
                        || !preds.iter().any(|p| p["$type"] == "ByHitDamage")
                        || !preds.iter().all(|p| {
                            p["$type"] == "ByHitDamage"
                                || (p["$type"] == "ByEntityTypes"
                                    && p["entityTypes"]
                                        .as_array()
                                        .is_some_and(|ts| ts.iter().any(|t| t == "Avatar")))
                        })
                    {
                        continue;
                    }
                    let Some(actions) = branch["successActions"].as_array() else {
                        continue;
                    };
                    let mut frame = Frame {
                        hp,
                        max: m.stats[0],
                        owner: entity,
                        input: &state.globals,
                        ability: root,
                        values: state.encounter.derived.clone(),
                        overrides: state.encounter.overrides.get(&name).cloned().unwrap_or_default(),
                    };
                    let mut dst = None;
                    for a in actions {
                        match a["$type"].as_str() {
                            Some("SetGlobalValueByExtraInfo") => {
                                let (Some(src), Some(key)) = (a["srcKey"].as_str(), a["dstKey"].as_str()) else {
                                    break;
                                };
                                let Some(value) = event
                                    .and_then(|e| e[src].as_f64())
                                    .or_else(|| bullet.and_then(|b| bullet_input(b, src)))
                                    .or_else(|| {
                                        if event.is_some() || bullet.is_some() {
                                            return None;
                                        }
                                        state.globals.get(&(entity, hash(key))).copied().map(f64::from)
                                    })
                                else {
                                    break;
                                };
                                if !value.is_finite() || value <= 0. {
                                    break;
                                }
                                dst = Some(hash(key));
                                frame.values.insert(hash(key), value as f32);
                            }
                            Some("SetGlobalValueV2") if dst.is_some() => {
                                if event.is_none() && bullet.is_none() {
                                    continue;
                                }
                                if frame.apply(a).is_none() {
                                    break;
                                }
                            }
                            Some("ApplyModifier") => {
                                let (Some(key), Some(k)) = (dst, a["modifierName"].as_str()) else {
                                    break;
                                };
                                let modifier = &root["modifiers"][k];
                                if modifier["stacking"] != "Unique"
                                    || frame.allowed(&a["predicates"]) != Some(true)
                                {
                                    break;
                                }
                                let Some(dt) = modifier["duration"]
                                    .as_f64()
                                    .and_then(|s| std::time::Duration::try_from_secs_f64(s).ok())
                                else {
                                    break;
                                };
                                let Some(until) = std::time::Instant::now().checked_add(dt) else {
                                    break;
                                };
                                let Some(id) = super::mechanics::hp_route(name, k, "onRemoved") else {
                                    break;
                                };
                                if data.route(name, id).is_some_and(|r| r.definition["$type"] == "HealHP") {
                                    tickets.push(((name, id), (until, key, frame.values[&key])));
                                }
                                break;
                            }
                            _ => break,
                        }
                    }
                }
            }
            let enc = &mut self.chat.legends.encounter;
            for ((name, id), (until, key, value)) in tickets {
                if sequence != 0 {
                    enc.last_hit = Some(sequence);
                }
                enc.effects.owned.insert((entity, name, id));
                enc.landed.insert((name, id), (until, key, value));
            }
        }

        pub(crate) fn seasonal_binding(&self, entity: u32) -> bool {
            self.stygian.state.active
                && self.stygian.phase == Some(astralia_core::domain::TimedChallengePhase::Battle)
                && self.stygian.boss_entity.is_some_and(|boss| {
                    boss == entity
                        || self
                            .chat
                            .legends
                            .native_summons
                            .iter()
                            .any(|(&(owner, _), &child)| owner == boss && child == entity)
                })
                && self
                    .chat
                    .spawned
                    .iter()
                    .find(|m| m.entity_id == entity)
                    .and_then(|m| catalog().monster_configs.get(&m.monster_id.to_string()))
                    .is_some_and(|cfg| cfg["resolution"].is_string())
        }

        pub(super) fn encounter_local(&self, entity: u32, name: u32, local: u32) -> Option<u32> {
            if !matches!(local & 7, 3 | 4) || !self.seasonal_binding(entity) {
                return Some(local);
            }
            let data = catalog();
            let ability = data.ability_by_hash(name)?["abilityName"].as_str()?;
            match (data.route(name, local), data.source_route(ability, local)) {
                (Some(a), Some(b)) if a.pointer != b.pointer => None,
                (Some(route), _) | (_, Some(route)) => Some(route.local_id),
                _ => None,
            }
        }

        fn actor_frame<'a>(&'a self, m: &SpawnedMonster, ability: &'a Value) -> Frame<'a> {
            let owner = m.entity_id;
            let max = m.stats[0];
            let data = catalog();
            let mut frame = Frame {
                owner,
                max,
                hp: self.chat.health.get(&owner).copied().unwrap_or(max),
                input: &self.chat.legends.globals,
                ability,
                values: BTreeMap::new(),
                overrides: BTreeMap::new(),
            };
            for (key, value) in data.initial_server_globals(m.monster_id) {
                frame.values.insert(hash(key), value);
            }
            if let Some(pre) = data
                .monster_configs
                .get(&m.monster_id.to_string())
                .and_then(|cfg| cfg["pre_add_globals"].as_object())
            {
                for (key, value) in pre {
                    if let Some(value) = value.as_f64() {
                        frame.values.insert(hash(key), value as f32);
                    }
                }
            }
            for op in ability["onAdded"].as_array().into_iter().flatten() {
                if matches!(
                    op["$type"].as_str(),
                    Some("SetGlobalValue" | "SetGlobalValueV2" | "SetGlobalValueListV2" | "SetOverrideMapValue")
                ) && op.get("target").is_none_or(|t| t == "Self")
                    && op.get("targetPredicates").is_none()
                {
                    let _ = frame.apply(op);
                }
            }
            frame.values.retain(|key, _| !frame.input.contains_key(&(owner, *key)));
            frame
        }

        fn property_branches(
            &self,
            monster: &SpawnedMonster,
            name: u32,
            root: &Value,
            rules: &astralia_protocol::resource::legend_actions::PropertySources,
            selected: &mut BTreeMap<(u32, i32), bool>,
            defaults: &mut BTreeMap<(u32, u32), f32>,
            copies: &mut BTreeMap<(u32, i32, u32), f32>,
        ) {
            let Some(mods) = root["modifiers"].as_object() else {
                return;
            };
            let entity = monster.entity_id;
            let state = &self.chat.legends;
            let enc = if state.encounter.entity == entity {
                Some(&state.encounter)
            } else {
                state.actor_health.get(&entity).map(Box::as_ref)
            };
            if !selected.is_empty() {
                for (index, key) in mods.keys().enumerate() {
                    if rules.targets.contains(key) {
                        selected.remove(&(name, index as i32));
                    }
                }
            }
            let frame = self.actor_frame(monster, root);
            let mut pending = Vec::new();
            for key in &rules.startup {
                let Some(index) = mods.keys().position(|k| k == key) else {
                    continue;
                };
                if state.removed_passives.contains(&(entity, name, index as i32)) {
                    selected.remove(&(name, index as i32));
                    continue;
                }
                pending.push((key.as_str(), true, false, frame.clone(), Vec::new()));
            }
            for step in &rules.steps {
                if let Some(manager) = &step.manager {
                    let attached = state
                        .native_modifier_configs
                        .range((entity, 0, 0)..=(entity, u32::MAX, u32::MAX))
                        .any(|(slot, &index)| {
                            state.scoped_abilities.get(slot) == Some(&(name, entity))
                                && mods.keys().nth(index as usize) == Some(manager)
                        });
                    if !attached {
                        continue;
                    }
                }
                let key = hash(&step.key);
                let observed = state
                    .globals
                    .get(&(entity, key))
                    .copied()
                    .filter(|_| enc.is_none_or(|e| e.observed_steps.contains(&key)));
                let value = if step.observed_only {
                    observed
                } else {
                    observed.or_else(|| frame.read(&step.key))
                };
                let Some(value) = value else { continue };
                let enabled = (step.low..step.high).contains(&f64::from(value));
                if enabled || observed.is_some() {
                    pending.push((
                        step.modifier.as_str(),
                        enabled,
                        observed.is_some(),
                        frame.clone(),
                        Vec::new(),
                    ));
                }
            }
            for (&slot, &index) in state
                .native_modifier_configs
                .range((entity, 0, 0)..=(entity, u32::MAX, u32::MAX))
            {
                if state.scoped_abilities.get(&slot) != Some(&(name, entity)) {
                    continue;
                }
                let Some(parent) = mods.keys().nth(index as usize) else {
                    continue;
                };
                if rules.links.contains_key(parent) && !rules.steps.iter().any(|step| &step.modifier == parent) {
                    pending.push((parent.as_str(), true, true, frame.clone(), Vec::new()));
                }
            }
            while let Some((key, enabled, authoritative, mut local, mut stack)) = pending.pop() {
                if stack.contains(&key) {
                    continue;
                }
                stack.push(key);
                let Some(index) = mods.keys().position(|k| k == key).map(|i| i as i32) else {
                    continue;
                };
                if !authoritative && state.removed_passives.contains(&(entity, name, index)) {
                    selected.remove(&(name, index));
                    continue;
                }
                if rules.targets.contains(key) {
                    *selected.entry((name, index)).or_default() |= enabled;
                    if enabled {
                        for (&k, &v) in &local.overrides {
                            copies.insert((name, index, k), v);
                        }
                    }
                }
                let Some(edges) = rules.links.get(key) else {
                    continue;
                };
                for (i, op) in mods[key]["onAdded"].as_array().into_iter().flatten().enumerate() {
                    if edges.contains(&i) {
                        let Some(child) = op["modifierName"].as_str() else {
                            continue;
                        };
                        let Some(allowed) = local.allowed(&op["predicates"]) else {
                            continue;
                        };
                        pending.push((child, enabled && allowed, authoritative, local.clone(), stack.clone()));
                    } else if enabled
                        && matches!(
                            op["$type"].as_str(),
                            Some("SetGlobalValueToOverrideMap" | "SetOverrideMapValue")
                        )
                        && op.get("targetPredicates").is_none()
                        && op.get("target").is_none_or(|target| target == "Self")
                        && local.apply(op).is_none()
                    {
                        break;
                    }
                }
            }
            for (key, value) in frame.values.into_iter().chain(frame.overrides) {
                defaults.insert((name, key), value);
            }
        }

        fn observed_state_properties(&self, monster: &SpawnedMonster, selected: &mut BTreeMap<(u32, i32), bool>) {
            let data = catalog();
            if data.state_properties.is_empty() {
                return;
            }
            let entity = monster.entity_id;
            let state = &self.chat.legends;
            let Some(groups) = data.state_properties.get(&monster.monster_id.to_string()) else {
                return;
            };
            let live = state
                .native_modifier_configs
                .range((entity, 0, 0)..=(entity, u32::MAX, u32::MAX))
                .filter_map(|(slot, &index)| {
                    let &(ability, owner) = state.scoped_abilities.get(slot)?;
                    (owner == entity).then_some((ability, index))
                })
                .collect::<std::collections::BTreeSet<_>>();
            if live.is_empty() {
                return;
            }
            for (_axis, group) in groups {
                let mut listeners = Vec::new();
                let mut observed = Vec::new();
                let mut valid = true;
                for rule in group {
                    let ability = hash(&rule.ability);
                    let index = data
                        .ability_by_hash(ability)
                        .and_then(|root| root["modifiers"].as_object())
                        .and_then(|mods| mods.keys().position(|k| k == &rule.modifier));
                    let Some(index) = index.filter(|_| !rule.values.is_empty()) else {
                        valid = false;
                        break;
                    };
                    let key = (ability, index as i32);
                    if rule.witness && live.contains(&key) {
                        observed.push(&rule.values);
                    }
                    if rule.property {
                        listeners.push((key, &rule.values));
                    }
                }
                if !valid || observed.is_empty() {
                    continue;
                }
                if !observed[0].iter().any(|v| observed.iter().all(|s| s.contains(v))) {
                    continue;
                }
                for ((ability, index), values) in listeners {
                    if live.contains(&(ability, index))
                        || state.removed_passives.contains(&(entity, ability, index))
                    {
                        continue;
                    }
                    if observed.iter().all(|states| states.is_subset(values)) {
                        selected.entry((ability, index)).or_insert(true);
                    }
                }
            }
        }

        pub(super) fn actor_steps(
            &self,
            entity: u32,
            selected: &mut BTreeMap<(u32, i32), bool>,
            copies: &mut BTreeMap<(u32, i32, u32), f32>,
        ) -> BTreeMap<(u32, u32), f32> {
            let mut defaults = BTreeMap::new();
            let Some(m) = self.chat.spawned.iter().find(|m| m.entity_id == entity) else {
                return defaults;
            };
            let data = catalog();
            for name in data.monster_ability_hashes(m.monster_id) {
                let Some(root) = data.ability_by_hash(name) else {
                    continue;
                };
                let Some(mods) = root["modifiers"].as_object() else {
                    continue;
                };
                let properties = root["abilityName"].as_str().and_then(|n| data.property_sources.get(n));
                if let Some(rules) = properties {
                    self.property_branches(m, name, root, rules, selected, &mut defaults, copies);
                }
                for mix in root["abilityMixins"].as_array().into_iter().flatten() {
                    if !matches!(
                        mix["$type"].as_str(),
                        Some("AttachModifierToSelfGlobalValueMixin" | "AttachModifierToGlobalValueMixin")
                    ) || mix.get("predicates").is_some()
                        || mix.get("target").is_some()
                        || mix.get("otherTargets").is_some()
                        || mix.get("targetPredicates").is_some()
                        || mix.get("globalValueTarget").is_some_and(|v| v != "Self")
                    {
                        continue;
                    }
                    let (Some(key), Some(steps), Some(bounds)) = (
                        mix["globalValueKey"].as_str(),
                        mix["modifierNameSteps"].as_array(),
                        mix["valueSteps"].as_array(),
                    ) else {
                        continue;
                    };
                    let Some(&value) = self.chat.legends.globals.get(&(entity, hash(key))) else {
                        continue;
                    };
                    let enc = &self.chat.legends.encounter;
                    if enc.entity == entity && !enc.observed_steps.contains(&hash(key)) {
                        continue;
                    }
                    let Some(bounds) = bounds.iter().map(Value::as_f64).collect::<Option<Vec<_>>>() else {
                        continue;
                    };
                    if bounds.len() != steps.len() + 1 || bounds.windows(2).any(|w| w[0] >= w[1]) {
                        continue;
                    }
                    let frame = self.actor_frame(m, root);
                    for (step, range) in steps.iter().zip(bounds.windows(2)) {
                        let Some(parent) = step.as_str().and_then(|s| mods.get(s)) else {
                            continue;
                        };
                        let active = (range[0]..range[1]).contains(&f64::from(value));
                        let mut mark = |key: &Value, enabled: bool| {
                            let Some(key) = key.as_str() else { return };
                            let Some(def) = mods.get(key) else { return };
                            if !def["properties"].is_object() || def.get("duration").is_some() {
                                return;
                            }
                            if properties.is_some_and(|r| r.targets.contains(key)) {
                                return;
                            }
                            if let Some(index) = mods.keys().position(|k| k == key) {
                                *selected.entry((name, index as i32)).or_default() |= enabled;
                            }
                        };
                        mark(step, active);
                        for op in parent["onAdded"].as_array().into_iter().flatten() {
                            if !matches!(op["$type"].as_str(), Some("AttachModifier" | "ApplyModifier"))
                                || op.get("otherTargets").is_some()
                                || op.get("targetPredicates").is_some()
                                || op.get("target").is_some_and(|t| t != "Self")
                            {
                                continue;
                            }
                            if let Some(allowed) = frame.allowed(&op["predicates"]) {
                                mark(&op["modifierName"], active && allowed);
                            }
                        }
                    }
                    for (key, value) in frame.values.into_iter().chain(frame.overrides) {
                        defaults.insert((name, key), value);
                    }
                }
            }
            self.observed_state_properties(m, selected);
            defaults
        }

        pub(crate) fn initialize_encounter(&mut self, m: SpawnedMonster) {
            let id = m.entity_id;
            let state = &mut self.chat.legends;
            state.globals.insert(
                (id, hash("LeyLineChallenge_MonsterLevelHigh")),
                f32::from(self.stygian.state.difficulty >= 5),
            );
            state.actor_health.remove(&id);
            state.removed_passives.retain(|&(owner, _, _)| owner != id);
            self.chat.legends.encounter = self.prepare_encounter(m, false);
        }

        fn prepare_encounter(&mut self, m: SpawnedMonster, preserve_observed: bool) -> Encounter {
            let id = m.entity_id;
            let state = &mut self.chat.legends;
            let observed: Vec<_> = if preserve_observed {
                state
                    .globals
                    .range((id, 0)..=(id, u32::MAX))
                    .map(|(&k, &v)| (k, v))
                    .collect()
            } else {
                Vec::new()
            };
            let mut enc = Encounter {
                entity: id,
                ..Default::default()
            };
            if let Some(row) = self.chat.catalog.as_ref().and_then(|c| c.get(m.monster_id)) {
                for v in row.initial_globals.as_slice() {
                    state.globals.insert((id, hash(&v.name)), v.value);
                }
            }
            let data = catalog();
            if let Some(rules) = data
                .monster_configs
                .get(&m.monster_id.to_string())
                .and_then(|cfg| cfg["hp_rules"].as_object())
            {
                for (ability, modifiers) in rules {
                    for (key, rule) in modifiers.as_object().into_iter().flatten() {
                        if let Some(input) = rule["heal_key"].as_str() {
                            enc.heal_inputs.insert(hash(input), false);
                        }
                        let Some(bound) = rule.get("max_starts") else {
                            continue;
                        };
                        let limit = bound.as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or(0);

                        enc.remaining.insert((hash(ability), key.clone()), limit);
                    }
                }
            }
            let pre: std::collections::BTreeSet<_> = data
                .monster_definitions
                .get(&m.monster_id.to_string())
                .and_then(|r| r["affix"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|id| data.affix_definitions.get(&id.as_u64()?.to_string()))
                .filter(|a| a["preAdd"] == true)
                .flat_map(|a| {
                    a["abilityName"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                })
                .collect();
            let mut abilities: Vec<_> = data
                .monster_abilities
                .get(&m.monster_id.to_string())
                .into_iter()
                .flatten()
                .collect();
            abilities.sort_by_key(|name| !pre.contains(name.as_str()));
            for name in abilities {
                let Some(a) = data.abilities.get(name) else {
                    continue;
                };
                let h = hash(name);
                if let Some(rules) = data.property_sources.get(name) {
                    enc.property_keys.extend(rules.steps.iter().map(|s| hash(&s.key)));
                }
                find_recoil(h, a, "", &mut enc.recoil);
                enc.shields.register(h, a);
                enc.effects.register(h, a);
                if let Some(actions) = a["onAbilityStart"].as_array()
                    && actions.iter().any(|op| {
                        op["$type"] == "ApplyModifier"
                            && op["modifierName"].as_str().is_some_and(|k| {
                                a["modifiers"][k]["onAdded"]
                                    .as_array()
                                    .is_some_and(|ops| ops.iter().any(|v| v["$type"] == "HealHP"))
                            })
                    })
                {
                    for op in actions {
                        if op["$type"] == "SetGlobalValueV2"
                            && let Some(key) = op["key"].as_str()
                            && op["value"]
                                .as_str()
                                .is_some_and(|v| a["abilitySpecials"][v].is_number())
                        {
                            enc.heal_inputs.insert(hash(key), false);
                        }
                    }
                }
                let config = |modifier: &Value| -> Option<i32> {
                    let key = modifier.as_str()?;
                    let mods = a["modifiers"].as_object()?;
                    mods.get(key)?.get("properties")?;
                    mods.keys().position(|k| k == key)?.try_into().ok()
                };
                let mut frame = Frame {
                    owner: id,
                    hp: m.stats[0],
                    max: m.stats[0],
                    input: &state.globals,
                    values: BTreeMap::new(),
                    overrides: BTreeMap::new(),
                    ability: a,
                };
                for action in a["onAdded"].as_array().into_iter().flatten() {
                    if matches!(action["$type"].as_str(), Some("ApplyModifier" | "AttachModifier"))
                        && ["target", "otherTargets", "predicates"]
                            .iter()
                            .all(|k| action.get(k).is_none())
                        && let Some(index) = config(&action["modifierName"])
                        && a["modifiers"][action["modifierName"].as_str().unwrap()]
                            .get("duration")
                            .is_none()
                    {
                        enc.permanent.push((h, index));
                    }
                    if matches!(
                        action["$type"].as_str(),
                        Some(
                            "SetGlobalValue"
                                | "SetGlobalValueV2"
                                | "SetGlobalValueListV2"
                                | "Predicated"
                                | "SetOverrideMapValue"
                        )
                    ) {
                        let _ = frame.apply(action).is_none();
                    }
                }
                if !frame.overrides.is_empty() {
                    enc.overrides.insert(h, frame.overrides);
                }
                for (k, v) in frame.values {
                    state.globals.insert((id, k), v);
                }
                for mixin in a["abilityMixins"].as_array().into_iter().flatten() {
                    if !matches!(
                        mixin["$type"].as_str(),
                        Some("AttachModifierToSelfGlobalValueMixin" | "AttachModifierToGlobalValueMixin")
                    ) || mixin.get("predicates").is_some()
                        || mixin.get("target").is_some()
                        || mixin.get("otherTargets").is_some()
                        || mixin.get("targetPredicates").is_some()
                        || mixin.get("globalValueTarget").is_some_and(|v| v != "Self")
                    {
                        continue;
                    }
                    let (Some(key), Some(names), Some(bounds)) = (
                        mixin["globalValueKey"].as_str(),
                        mixin["modifierNameSteps"].as_array(),
                        mixin["valueSteps"].as_array(),
                    ) else {
                        continue;
                    };
                    if bounds.len() != names.len() + 1 {
                        continue;
                    }
                    for (modifier, window) in names.iter().zip(bounds.windows(2)) {
                        if let (Some(key_name), Some(low), Some(high)) =
                            (modifier.as_str(), window[0].as_f64(), window[1].as_f64())
                            && let Some(mods) = a["modifiers"].as_object()
                            && mods.get(key_name).is_some_and(|m| m["onAttackLanded"].is_array())
                            && let Some(index) = mods.keys().position(|k| k == key_name)
                        {
                            enc.attack_steps
                                .push((h, index as i32, hash(key), low as f32, high as f32));
                            for branch in mods[key_name]["onAttackLanded"].as_array().into_iter().flatten() {
                                let Some(actions) = branch["successActions"].as_array() else {
                                    continue;
                                };
                                let mut input = None;
                                for action in actions {
                                    if action["$type"] == "SetGlobalValueByExtraInfo" {
                                        input = action["dstKey"].as_str().map(hash);
                                    } else if action["$type"] == "ApplyModifier"
                                        && let (Some(dst), Some(k)) = (input, action["modifierName"].as_str())
                                        && mods[k]["stacking"] == "Unique"
                                        && let Some(id) = super::mechanics::hp_route(h, k, "onRemoved")
                                        && data.route(h, id).is_some_and(|r| r.definition["$type"] == "HealHP")
                                    {
                                        enc.hit_inputs.insert((h, id), dst);
                                    }
                                }
                            }
                        }
                        if let (Some(index), Some(low), Some(high)) =
                            (config(modifier), window[0].as_f64(), window[1].as_f64())
                        {
                            enc.steps.push((h, index, hash(key), low as f32, high as f32));
                        }
                    }
                }
            }
            for ((owner, key), value) in observed {
                enc.observe_step(owner, key);
                state.globals.insert((owner, key), value);
            }
            enc
        }
        pub(super) fn encounter_properties(&self, entity: u32) -> BTreeMap<(u32, i32), bool> {
            let state = &self.chat.legends;
            let enc = &state.encounter;
            let mut active = BTreeMap::new();
            if entity == enc.entity && self.stygian.boss_entity == Some(entity) {
                for &pair in &enc.permanent {
                    active.insert(pair, true);
                }
                for &(h, index, key, lo, hi) in &enc.steps {
                    if let Some(&v) = state.globals.get(&(entity, key))
                        && (enc.observed_steps.contains(&key) || (lo..hi).contains(&v))
                    {
                        *active.entry((h, index)).or_default() |= (lo..hi).contains(&v);
                    }
                }
            }
            active
        }
        pub(super) fn encounter_owner_modifiers(&self, entity: u32) -> Vec<(u32, u32, i32)> {
            let state = &self.chat.legends;
            if self.stygian.boss_entity != Some(entity)
                || state.encounter.entity != entity
                || state.encounter.summon_links.is_empty()
            {
                return Vec::new();
            }
            let mut out = Vec::new();
            for &child in state
                .native_summons
                .range((entity, 0)..=(entity, u32::MAX))
                .map(|(_, v)| v)
            {
                if let Some(m) = self.chat.spawned.iter().find(|m| m.entity_id == child)
                    && let Some(links) = state.encounter.summon_links.get(&m.monster_id)
                {
                    out.extend(links.iter().map(|&(name, index)| (child, name, index)));
                }
            }
            out
        }

        pub(crate) fn summon_hit_scale(&self, entity: u32, element: astralia_core::domain::CombatElement) -> f32 {
            use astralia_combat::core::Element as E;
            use astralia_core::domain::CombatElement as C;
            let state = &self.chat.legends;
            if !self.stygian.state.active || state.native_summons.is_empty() || !self.seasonal_binding(entity) {
                return 1.;
            }
            let mut links = self.encounter_owner_modifiers(entity);
            if let Some((name, config)) = self.summon_properties(entity) {
                links.push((entity, name, config));
            }
            if links.is_empty() {
                return 1.;
            }
            let (el, key, property) = match element {
                C::Physical => (E::Physical, "physicalSubHurt", "Actor_PhysicalSubHurtDelta"),
                C::Pyro => (E::Pyro, "fireSubHurt", "Actor_FireSubHurtDelta"),
                C::Hydro => (E::Hydro, "waterSubHurt", "Actor_WaterSubHurtDelta"),
                C::Cryo => (E::Cryo, "iceSubHurt", "Actor_IceSubHurtDelta"),
                C::Electro => (E::Electro, "elecSubHurt", "Actor_ElecSubHurtDelta"),
                C::Dendro => (E::Dendro, "grassSubHurt", "Actor_GrassSubHurtDelta"),
                C::Anemo => (E::Anemo, "windSubHurt", "Actor_WindSubHurtDelta"),
                C::Geo => (E::Geo, "rockSubHurt", "Actor_RockSubHurtDelta"),
            };
            let data = catalog();
            let Some(base) = self
                .chat
                .spawned
                .iter()
                .find(|m| m.entity_id == entity)
                .and_then(|m| data.monster_definitions.get(&m.monster_id.to_string()))
                .and_then(|m| m[key].as_f64())
            else {
                return 1.;
            };
            links.sort_unstable();
            links.dedup();
            let mut missing = 0.;
            for (source, name, index) in links {
                if state
                    .native_modifier_configs
                    .range((entity, 0, 0)..=(entity, u32::MAX, u32::MAX))
                    .any(|(slot, &i)| i == index && state.scoped_abilities.get(slot) == Some(&(name, source)))
                {
                    continue;
                }
                if let Some(delta) = data
                    .modifier_properties(name, index, &|k| state.globals.get(&(source, hash(k))).copied())
                    .and_then(|v| v.into_iter().find(|(k, _)| k == property))
                {
                    missing += f64::from(delta.1);
                }
            }
            if missing == 0. {
                return 1.;
            }
            let total = base + self.native_monster_resistance_delta(entity, el);
            let scale = (resistance_multiplier(total) / resistance_multiplier(total - missing)) as f32;
            scale
        }
        pub(super) fn encounter_recoil(&self, m: &SpawnedMonster, damage: f32) -> Option<(usize, f32)> {
            let state = &self.chat.legends;
            let id = m.entity_id;
            if self.stygian.boss_entity != Some(id) || state.encounter.entity != id {
                return None;
            }
            let max = m.stats[0];
            for (index, (name, path, key)) in state.encounter.recoil.iter().enumerate() {
                if state.encounter.spent_recoil.contains(&index) {
                    continue;
                }
                let Some(root) = catalog().ability_by_hash(*name) else {
                    continue;
                };
                let mut frame = Frame {
                    owner: id,
                    hp: self.chat.health.get(&id).copied().unwrap_or(max),
                    max,
                    ability: root,
                    input: &state.globals,
                    values: BTreeMap::new(),
                    overrides: state.encounter.overrides.get(name).cloned().unwrap_or_default(),
                };
                if frame.before(root, path).is_none() {
                    continue;
                }
                if let Some(value) = frame.read(key)
                    && value > 0.
                    && value <= max
                    && (value - damage).abs() <= 1_f32.max(value * f32::EPSILON * 4.)
                {
                    return Some((index, value));
                }
            }
            None
        }
        pub(super) fn encounter_action(
            &mut self,
            entity: u32,
            name: u32,
            local: u32,
        ) -> Option<NativeServerAction> {
            let local = self.encounter_local(entity, name, local)?;
            if self.stygian.boss_entity != Some(entity)
                && self.seasonal_binding(entity)
                && self.claim_summon_loss(entity, name, local)
            {
                return None;
            }
            if self.seasonal_binding(entity)
                && self
                    .chat
                    .legends
                    .encounter
                    .effects
                    .owned
                    .contains(&(entity, name, local))
            {
                return None;
            }
            self.resolved_encounter_action(entity, name, local)
        }
        pub(super) fn resolved_encounter_action(
            &mut self,
            entity: u32,
            name: u32,
            local: u32,
        ) -> Option<NativeServerAction> {
            let data = catalog();
            let route = data.route(name, local)?;
            let Some(guard) = &route.hp_guard else {
                return self.evaluate_encounter_action(entity, name, local, route);
            };
            let key = hash(&guard.key);
            let state = &self.chat.legends;
            if !guard.ready.is_finite()
                || !guard.consumed.is_finite()
                || guard.ready == guard.consumed
                || state.globals.get(&(entity, key)).is_some_and(|&v| v != guard.ready)
            {
                return None;
            }
            let result = self.evaluate_encounter_action(entity, name, local, route)?;
            if !matches!(
                result,
                NativeServerAction::LoseHp { .. } | NativeServerAction::HealHp { .. }
            ) {
                return None;
            }
            self.chat.legends.globals.insert((entity, key), guard.consumed);
            Some(result)
        }

        fn evaluate_encounter_action(
            &mut self,
            entity: u32,
            name: u32,
            local: u32,
            route: &astralia_protocol::resource::legend_actions::NativeRoute,
        ) -> Option<NativeServerAction> {
            let data = catalog();
            if route.definition["$type"] == "KillSelf"
                && route.definition["target"] == "Caster"
                && self.stygian.boss_entity != Some(entity)
                && self.seasonal_binding(entity)
            {
                let monster = self.chat.spawned.iter().find(|m| m.entity_id == entity)?;
                if !data.accepts(monster.monster_id, name)
                    || !data.kills_own_caster(route, monster.monster_id)
                    || (route.pointer.contains("/onAdded/") && !self.summon_can_detonate(entity, name))
                {
                    return None;
                }
                if let Some(delay) = route.definition.get("duration") {
                    let delay = std::time::Duration::try_from_secs_f64(delay.as_f64()?).ok()?;
                    if !delay.is_zero() {
                        let deadline = std::time::Instant::now().checked_add(delay)?;
                        self.chat
                            .legends
                            .encounter
                            .expiring_summons
                            .entry(entity)
                            .and_modify(|at| *at = (*at).min(deadline))
                            .or_insert(deadline);
                        return None;
                    }
                }
                return Some(NativeServerAction::KillSelfMonster);
            }
            if route.definition["$type"] == "KillSelf"
                && route.definition.get("otherTargets").is_none()
                && let Some(ids) =
                    astralia_protocol::resource::legend_actions::kill_self_allowlist(&route.definition)
                && !self.chat.spawned.iter().any(|m| {
                    m.entity_id == entity && ids.iter().any(|id| id.as_u64() == Some(m.monster_id.into()))
                })
            {
                return None;
            }
            if !matches!(route.definition["$type"].as_str(), Some("LoseHP" | "HealHP")) {
                return data.server_action(name, local);
            }
            let monster = *self.chat.spawned.iter().find(|m| m.entity_id == entity)?;
            if !data.accepts(monster.monster_id, name) {
                return None;
            }
            let cfg = data.monster_configs.get(&monster.monster_id.to_string())?;
            let boss = self.stygian.boss_entity == Some(entity);
            if !boss && route.definition.get("otherTargets").is_some() {
                return None;
            }
            if !boss
                && route
                    .definition
                    .get("target")
                    .is_some_and(|v| v != "Self" && v != "Caster")
            {
                return None;
            }
            if !boss && !cfg["hp_rules"].is_object() {
                let root = data.ability_by_hash(name)?;
                let mut frame = self.actor_frame(&monster, root);
                frame.before(root, &route.pointer)?;
                return data.server_action_with(name, local, &|key| match key {
                    "FIGHT_PROP_CUR_ATTACK" => Some(monster.stats[1]),
                    _ => frame.read(key),
                });
            }
            if route.hp_guard.is_none()
                && route.definition.get("amount").is_none()
                && !self.seasonal_binding(entity)
            {
                return data.server_action(name, local);
            }
            if !boss && !self.chat.legends.actor_health.contains_key(&entity) {
                let actor = self.prepare_encounter(monster, true);
                self.chat.legends.actor_health.insert(entity, Box::new(actor));
            }
            let state = &mut self.chat.legends;
            let enc = if boss {
                &mut state.encounter
            } else {
                state.actor_health.get_mut(&entity)?.as_mut()
            };
            if enc.entity != entity {
                return None;
            }
            let max = monster.stats[0];
            let hp = self.chat.health.get(&entity).copied().unwrap_or(max);
            let root = data.ability_by_hash(name)?;
            let periodic = route
                .pointer
                .strip_prefix("/modifiers/")
                .and_then(|path| path.split_once('/'))
                .filter(|(modifier, _)| {
                    let m = &root["modifiers"][*modifier];
                    m.get("onThinkInterval").is_some()
                        && m["onAdded"].as_array().is_some_and(|list| {
                            list.iter()
                                .any(|op| matches!(op["$type"].as_str(), Some("LoseHP" | "HealHP")))
                        })
                })
                .map(|(modifier, event)| ((name, modifier.to_owned()), event));
            if let Some((key, event)) = &periodic
                && event.starts_with("onAdded/") == enc.running.contains(key)
            {
                return None;
            }
            let modifier_hook = route
                .pointer
                .strip_prefix("/modifiers/")
                .and_then(|path| path.split_once('/'));
            let rule = modifier_hook.and_then(|(modifier, _)| cfg["hp_rules"].get(&route.ability)?.get(modifier));
            if let Some((key, event)) = &periodic
                && event.starts_with("onAdded/")
                && enc.remaining.get(key) == Some(&0)
            {
                return None;
            }
            let mut frame = Frame {
                owner: entity,
                hp,
                max,
                input: &state.globals,
                ability: root,
                values: enc.derived.clone(),
                overrides: enc.overrides.get(&name).cloned().unwrap_or_default(),
            };
            if route.definition["$type"] == "HealHP" {
                if let Some((_, key, value)) = enc.landed.get(&(name, local)) {
                    frame.values.insert(*key, *value);
                }
                if let Some((key, _)) = route
                    .pointer
                    .strip_prefix("/modifiers/")
                    .and_then(|p| p.split_once("/onAdded/"))
                    && let Some(actions) = root["onAbilityStart"].as_array()
                    && let Some(index) = actions.iter().position(|a| {
                        a["$type"] == "ApplyModifier" && a["modifierName"] == key && a.get("predicates").is_none()
                    })
                {
                    for op in &actions[..index] {
                        if op["$type"] == "SetGlobalValueV2" {
                            if let Some(k) = op["key"].as_str().map(hash)
                                && let Some(seen) = enc.heal_inputs.get_mut(&k)
                                && std::mem::take(seen)
                                && let Some(&value) = state.globals.get(&(entity, k))
                            {
                                frame.values.insert(k, value);
                                continue;
                            }
                            frame.apply(op)?;
                        }
                    }
                }
                if let Some(rule) = rule.filter(|r| r.get("max_input").is_some())
                    && let Some((_, event)) = modifier_hook
                    && event.split('/').next() == rule["hook"].as_str()
                {
                    let input = rule["heal_key"].as_str()?;
                    let cap = rule["max_input"].as_f64()? as f32;
                    if !cap.is_finite() || cap <= 0. {
                        return None;
                    }
                    let amount = frame.read(input)?;
                    if !amount.is_finite() {
                        return None;
                    }
                    frame.values.insert(hash(input), amount.clamp(0., cap));
                }
            }
            let Some(tail) = frame.before(root, &route.pointer) else {
                return None;
            };
            let Some(action) = data.server_action_with(name, local, &|key| match key {
                "FIGHT_PROP_CUR_ATTACK" => Some(monster.stats[1]),
                _ => frame.read(key),
            }) else {
                return None;
            };
            match action {
                NativeServerAction::HealHp { flat, .. } | NativeServerAction::LoseHp { flat, .. }
                    if flat <= max => {}
                _ => return None,
            }
            for op in tail.iter().take_while(|a| a["$type"] == "AddGlobalValueV2") {
                frame.apply(op)?;
            }
            if let Some((key, event)) = periodic {
                if event.starts_with("onAdded/") {
                    if let Some(remaining) = enc.remaining.get_mut(&key) {
                        *remaining -= 1;
                    }
                    enc.running.insert(key);
                } else if event.starts_with("onRemoved/")
                    || (event.starts_with("onThinkInterval/")
                        && frame.exhausted_counter(
                            &root["modifiers"][key.1.as_str()]["onThinkInterval"],
                            &route.definition,
                        ))
                {
                    enc.running.remove(&key);
                }
            }
            let Frame {
                mut values, overrides, ..
            } = frame;
            for key in enc
                .steps
                .iter()
                .chain(&enc.attack_steps)
                .map(|s| s.2)
                .chain(enc.property_keys.iter().copied())
            {
                if let Some(value) = values.remove(&key) {
                    enc.observed_steps.insert(key);
                    if let Some(before) = state.globals.insert((entity, key), value) {
                        for reset in enc.attack_exit_resets(key, before, value) {
                            state.globals.insert((entity, reset), 0.);
                            enc.observed_steps.insert(reset);
                        }
                    }
                }
            }
            enc.derived = values;
            if !overrides.is_empty() {
                enc.overrides.insert(name, overrides);
            }
            Some(action)
        }
    }

    fn ability_damage_ratio<'a>(
        roots: impl Iterator<Item = &'a Value>,
        native: &str,
        element: &str,
    ) -> Option<f64> {
        fn visit(v: &Value, native: &str, element: &str, found: &mut Option<f64>) -> Option<()> {
            if let Some(p) = v.get("attackInfo").and_then(|a| a.get("attackProperty")) {
                let kind = p["elementType"].as_str().unwrap_or("Physical");
                if (kind == native || kind == element)
                    && let Some(value) = p.get("damagePercentage")
                {
                    let ratio = value.as_f64()?;
                    if ratio <= 0.
                        || !ratio.is_finite()
                        || p["trueDamage"] == true
                        || p.get("damageExtra").is_some()
                        || found.is_some_and(|old| old != ratio)
                    {
                        return None;
                    }
                    *found = Some(ratio);
                }
            }
            match v {
                Value::Object(o) => {
                    for c in o.values() {
                        visit(c, native, element, found)?;
                    }
                }
                Value::Array(a) => {
                    for c in a {
                        visit(c, native, element, found)?;
                    }
                }
                _ => {}
            }
            Some(())
        }
        let mut value = None;
        for root in roots {
            visit(root, native, element, &mut value)?;
        }
        value
    }

    fn bullet_input(bullet: &Value, key: &str) -> Option<f64> {
        fn collect(v: &Value, key: &str, out: &mut Vec<f64>) {
            if let Some(attack) = v.get("attackInfo").and_then(Value::as_object) {
                out.extend(attack.values().filter_map(|s| s[key].as_f64()));
            }
            match v {
                Value::Array(items) => {
                    for child in items {
                        collect(child, key, out)
                    }
                }
                Value::Object(items) => {
                    for child in items.values() {
                        collect(child, key, out)
                    }
                }
                _ => {}
            }
        }
        let mut values = Vec::new();
        if let Some(list) = bullet["abilities"].as_array() {
            for a in list {
                if let Some(root) = a["abilityName"]
                    .as_str()
                    .and_then(|n| catalog().ability_by_hash(hash(n)))
                {
                    collect(root, key, &mut values);
                }
            }
        }
        let value = *values.first()?;
        values.iter().all(|v| *v == value).then_some(value)
    }

    impl Encounter {
        pub(super) fn entry_exhausted(&self, name: u32, modifier: &str) -> bool {
            if self.remaining.is_empty() {
                return false;
            }
            let key = (name, modifier.to_owned());
            self.remaining.get(&key) == Some(&0) && !self.running.contains(&key)
        }

        pub(super) fn controls_step(&self, key: u32) -> bool {
            self.property_keys.contains(&key) || self.steps.iter().chain(&self.attack_steps).any(|s| s.2 == key)
        }

        pub(super) fn step_changed(&mut self, key: u32) {
            self.derived.remove(&key);
            self.observed_steps.insert(key);
        }
        pub(super) fn attack_window(&self, name: u32, index: i32) -> Option<(u32, f32, f32)> {
            let mut windows = self.attack_steps.iter().filter(|s| s.0 == name && s.1 == index);
            let &(_, _, key, lo, hi) = windows.next()?;
            windows.next().is_none().then_some((key, lo, hi))
        }

        pub(super) fn attack_exit_resets(&self, signal: u32, previous: f32, value: f32) -> Vec<u32> {
            let mut resets = vec![];
            for &(name, index, key, lo, hi) in &self.attack_steps {
                if key != signal || !(lo..hi).contains(&previous) || (lo..hi).contains(&value) {
                    continue;
                }
                let Some(m) = catalog()
                    .ability_by_hash(name)
                    .and_then(|r| r["modifiers"].as_object()?.values().nth(index as usize))
                else {
                    continue;
                };
                for op in m["onRemoved"].as_array().into_iter().flatten() {
                    if op["$type"] == "SetGlobalValueV2"
                        && ["predicates", "target", "otherTargets", "useLimitRange"]
                            .iter()
                            .all(|k| op.get(*k).is_none())
                        && op.get("value").is_none_or(|v| v.as_f64() == Some(0.))
                        && let Some(k) = op["key"].as_str().map(hash)
                        && self.controls_step(k)
                        && k != signal
                    {
                        resets.push(k);
                    }
                }
            }
            resets
        }
        pub(super) fn bind_summon(&mut self, parent: u32, monster: u32) {
            if parent != self.entity || self.summon_links.contains_key(&monster) {
                return;
            }
            let data = catalog();
            let mut links = Vec::new();
            for name in data.monster_ability_hashes(monster) {
                let Some(a) = data.ability_by_hash(name) else {
                    continue;
                };
                let Some(mods) = a["modifiers"].as_object() else {
                    continue;
                };
                for op in a["onAdded"].as_array().into_iter().flatten() {
                    if op["$type"] == "AttachModifier"
                        && op["target"] == "Owner"
                        && op.get("predicates").is_none()
                        && op.get("otherTargets").is_none()
                        && let Some(key) = op["modifierName"].as_str()
                        && let Some(m) = mods.get(key)
                        && m["properties"].is_object()
                        && m.get("duration").is_none()
                        && let Some(index) = mods.keys().position(|k| k == key)
                    {
                        links.push((name, index as i32));
                    }
                }
            }
            self.summon_links.insert(monster, links);
        }
        pub(super) fn expects_recoil(&self, id: u32) -> bool {
            self.entity == id && !self.recoil.is_empty()
        }
        pub(super) fn commit_recoil(&mut self, index: usize) -> u32 {
            self.spent_recoil.insert(index);
            self.recoil[index].0
        }
        pub(super) fn is_recoil_modifier(&self, ability: u32, config: i32) -> bool {
            if self.recoil.is_empty() || config < 0 {
                return false;
            }
            let Some(key) = catalog()
                .ability_by_hash(ability)
                .and_then(|a| a["modifiers"].as_object()?.keys().nth(config as usize))
            else {
                return false;
            };
            self.recoil.iter().any(|(h, path, _)| {
                *h == ability
                    && path
                        .strip_prefix("/modifiers/")
                        .and_then(|s| s.split_once('/'))
                        .is_some_and(|(k, _)| k == key)
            })
        }
        pub(super) fn start_modifier(&mut self, entity: u32, ability: u32, config: i32) {
            if self.entity != entity || self.spent_recoil.is_empty() || config < 0 {
                return;
            }
            let Some(key) = catalog()
                .ability_by_hash(ability)
                .and_then(|a| a["modifiers"].as_object())
                .and_then(|mods| mods.keys().nth(config as usize))
            else {
                return;
            };
            self.spent_recoil.retain(|&index| {
                let (h, path, _) = &self.recoil[index];
                *h != ability
                    || path
                        .strip_prefix("/modifiers/")
                        .and_then(|s| s.split_once('/'))
                        .is_none_or(|(modifier, _)| modifier != key)
            });
        }
        pub(super) fn special(&self, owner: u32, ability: u32, key: u32) -> Option<f32> {
            if owner != self.entity {
                return None;
            }
            self.overrides.get(&ability)?.get(&key).copied()
        }
        pub(super) fn observe_step(&mut self, id: u32, key: u32) {
            if id == self.entity
                && let Some(seen) = self.heal_inputs.get_mut(&key)
            {
                *seen = true;
                self.derived.remove(&key);
            }
            if id == self.entity && self.controls_step(key) {
                self.observed_steps.insert(key);
            }
        }
    }
}

mod metatron_life {
    use super::native::OwnedGadget;
    use crate::settings::current as runtime_rules;
    use astralia_core::Vec3;
    use astralia_core::domain::{Event, SpawnedMonster};
    use std::time::{Duration, Instant};

    fn life_center() -> Vec3 {
        let [x, y, z] = astralia_core::profile::current().arena.zones[0].1;
        Vec3 { x, y, z }
    }

    #[derive(Debug)]
    pub(super) struct Flower {
        entity: u32,
        owner: u32,
        phase: Phase,
    }

    #[derive(Debug)]
    enum Phase {
        Attackable(f32),
        Shielded(Vec<u32>),
        Cleared,
    }

    impl crate::world::World {
        pub(crate) fn is_metatron_life_underling(&self, entity: u32) -> bool {
            self.chat.legends.metatron_flower.as_ref().is_some_and(|flower| {
                self.chat.quest_encounter == Some((runtime_rules().opening_battle, flower.owner))
                    && matches!(&flower.phase, Phase::Shielded(children) if children.contains(&entity))
            })
        }

        pub(super) fn spawn_metatron_flower(&mut self, owner: u32) -> Option<Event> {
            if self.scene_id() != astralia_core::profile::current().arena.scene
                || self.chat.quest_encounter != Some((runtime_rules().opening_battle, owner))
                || !self
                    .chat
                    .legends
                    .metatron_trial
                    .is_some_and(|(entity, stage, _)| entity == owner && stage == 1)
                || self.chat.legends.metatron_flower.is_some()
                || self.chat.legends.native_gadgets.len() >= 64
                || !self.position().is_some_and(|position| {
                    (position.x - life_center().x).abs() < 100. && (position.z - life_center().z).abs() < 100.
                })
            {
                return None;
            }
            let maximum = astralia_protocol::resource::legend_actions::metatron_quest_flower_hp()?;
            let entity = self.chat.next_entity.max(2);
            let next = entity.checked_add(1)?;
            self.entities
                .insert(entity, life_center(), crate::settings::current().spawn.rotation())?;
            self.chat.next_entity = next;
            self.chat.legends.native_gadgets.insert(
                entity,
                OwnedGadget {
                    owner,
                    gadget: runtime_rules().metatron_s01_flower,
                    birth: None,
                    expires: None,
                    health: None,
                },
            );
            self.chat.legends.metatron_flower = Some(Flower {
                entity,
                owner,
                phase: Phase::Attackable(maximum),
            });
            Some(Event::MonsterGadgetBorn {
                on_kill: None,
                entity,
                owner,
                gadget: runtime_rules().metatron_s01_flower,
                position: life_center(),
                rotation: crate::settings::current().spawn.rotation(),
            })
        }

        pub fn is_metatron_flower(&self, wire: u32) -> bool {
            wire >> 27 == 4
                && self.chat.legends.metatron_flower.as_ref().is_some_and(|flower| {
                    wire & 0x07ff_ffff == flower.entity
                        && self.chat.quest_encounter == Some((runtime_rules().opening_battle, flower.owner))
                })
        }

        pub fn hit_metatron_flower(&mut self, wire: u32, damage: f32, out: &mut Vec<Event>) {
            if !self.is_metatron_flower(wire) || !damage.is_finite() || damage <= 0. {
                return;
            }
            let Some(Flower {
                entity,
                owner,
                phase: Phase::Attackable(previous),
            }) = self.chat.legends.metatron_flower.as_ref()
            else {
                return;
            };
            let (entity, owner, previous) = (*entity, *owner, *previous);
            let Some(stats @ [maximum, _, _]) =
                astralia_protocol::resource::legend_actions::metatron_quest_gadget_stats(
                    runtime_rules().metatron_s01_flower,
                )
            else {
                return;
            };
            let floor = maximum * 0.01;
            let current = (previous - damage).max(floor);
            let phase = if current <= floor {
                let source = astralia_protocol::resource::legend_actions::catalog();
                let mut ring = Vec::new();
                for route in &source.native_routes {
                    let action = &route.definition;
                    if route.ability != "Metatron_S01_Flower_CommonSettings"
                        || action["$type"] != "Summon"
                        || action["born"]["positionKey"] != "_MONSTER_METATRON_S01_LIFE_CENTER_POS_"
                        || !action["predicates"].as_array().is_some_and(|preds| {
                            preds.iter().any(|pred| {
                                pred["key"] == "_MONSTER_METATRON_S01_WEEKLY_"
                                    && pred["compareType"] == "NoneOrEqual"
                            })
                        })
                    {
                        continue;
                    }
                    let bounds = &action["born"]["bornRandom"];
                    let (Some(min), Some(max), Some(id)) = (
                        bounds["minRandomRange"].as_f64(),
                        bounds["maxRandomRange"].as_f64(),
                        action["monsterID"].as_u64(),
                    ) else {
                        return;
                    };
                    if min < 0. || max < min || id > u32::MAX as u64 {
                        return;
                    }
                    let sample = (owner ^ route.local_id).wrapping_mul(0x9e3779b9).rotate_left(13);
                    let radius = min + (max - min) * f64::from(sample) / f64::from(u32::MAX);
                    ring.push((id as u32, radius as f32));
                }
                if ring.is_empty() {
                    return;
                }
                let Some(children) = self.summon_metatron_underlings(owner, life_center(), &ring, out) else {
                    return;
                };
                Phase::Shielded(children)
            } else {
                Phase::Attackable(current)
            };
            let shielded = matches!(phase, Phase::Shielded(_));
            self.chat.legends.metatron_flower = Some(Flower { entity, owner, phase });
            out.push(Event::ArenaGadgetHealth {
                entity,
                current,
                stats,
                previous,
            });
            if shielded {
                out.push(Event::ArenaFlowerStage { entity, stage: 1 });
            }
        }

        pub fn is_metatron_death_gadget(&self, wire: u32) -> bool {
            wire >> 27 == 4
                && self
                    .chat
                    .legends
                    .native_gadgets
                    .get(&(wire & 0x07ff_ffff))
                    .is_some_and(|gadget| {
                        gadget.gadget == runtime_rules().metatron_s01_revive_buff
                            && gadget.health.is_some()
                            && self.chat.quest_encounter == Some((runtime_rules().opening_battle, gadget.owner))
                            && self.chat.legends.metatron_arrived == Some((gadget.owner, 2))
                    })
        }

        pub fn hit_metatron_death_gadget(
            &mut self,
            wire: u32,
            source: astralia_core::domain::CombatSource,
            damage: f32,
            out: &mut Vec<Event>,
        ) {
            use astralia_core::domain::CombatSource;
            if !self.is_metatron_death_gadget(wire) || !damage.is_finite() || damage <= 0. {
                return;
            }
            let entity = wire & 0x07ff_ffff;
            if self
                .chat
                .legends
                .native_gadgets
                .get(&entity)
                .is_some_and(|gadget| self.metatron_death_succeeded(gadget.owner))
            {
                return;
            }
            let valid_source = match source {
                CombatSource::NativeMonster(attacker) => {
                    self.chat
                        .legends
                        .metatron_death_children
                        .as_ref()
                        .is_some_and(|children| children.contains(&attacker))
                        && self.chat.spawned.iter().any(|monster| monster.entity_id == attacker)
                }
                _ => false,
            };
            let Some(stats) = astralia_protocol::resource::legend_actions::metatron_quest_gadget_stats(
                runtime_rules().metatron_s01_revive_buff,
            ) else {
                return;
            };
            if valid_source
                && let Some(current) = self
                    .chat
                    .legends
                    .native_gadgets
                    .get_mut(&entity)
                    .and_then(|gadget| gadget.health.as_mut())
                && *current > 0.
            {
                let previous = *current;
                *current = (*current - damage).max(0.);
                let destroyed = *current <= 0.;
                out.push(Event::ArenaGadgetHealth {
                    entity,
                    current: *current,
                    stats,
                    previous,
                });
                if destroyed && self.chat.legends.native_gadgets.remove(&entity).is_some() {
                    if let Some(handle) = self.entities.handle_by_id(entity) {
                        self.entities.remove(handle);
                    }
                    out.push(Event::MonsterGadgetRemoved { entity });
                }
            }
        }

        pub fn is_metatron_s03_sting(&self, wire: u32) -> bool {
            wire >> 27 == 20
                && self.chat.legends.client_gadgets.get(&wire).is_some_and(|gadget| {
                    ((runtime_rules().metatron_s03_constrain_sting01
                        ..=runtime_rules().metatron_s03_constrain_sting03)
                        .contains(&gadget.gadget)
                        || [runtime_rules().metatron_s03_sting].contains(&gadget.gadget))
                        && gadget.health.is_some()
                        && self.chat.quest_encounter == Some((runtime_rules().final_battle, gadget.owner))
                })
        }

        pub fn hit_metatron_s03_sting(&mut self, wire: u32, damage: f32, out: &mut Vec<Event>) {
            if !self.is_metatron_s03_sting(wire) || !damage.is_finite() || damage <= 0. {
                return;
            }
            let owner = self.chat.legends.client_gadgets[&wire].owner;
            let resource = self.chat.legends.client_gadgets[&wire].gadget;
            let Some(stats @ [maximum, _, _]) =
                astralia_protocol::resource::legend_actions::metatron_quest_gadget_stats(resource)
            else {
                return;
            };
            let (damage, floor) = if resource == runtime_rules().metatron_s03_sting {
                let source = astralia_protocol::resource::legend_actions::catalog();
                let Some(modifiers) = source
                    .abilities
                    .get("Metatron_S03_Sting_CommonSettings")
                    .and_then(|a| a["modifiers"].as_object())
                else {
                    return;
                };
                let Some(threshold) = modifiers.values().find_map(|modif| {
                    let mixin = modif["modifierMixins"]
                        .as_array()?
                        .iter()
                        .find(|m| m["$type"] == "AttachModifierToHPPercentMixinV2")?;
                    let trigger = modifiers.get(mixin["modifierNameSteps"][1].as_str()?)?;
                    trigger["onAdded"]
                        .as_array()?
                        .iter()
                        .find(|a| a["$type"] == "KillSelf")?;
                    mixin["valueSteps"][0].as_f64().filter(|r| (0. ..1.).contains(r))
                }) else {
                    return;
                };
                (damage, maximum * threshold as f32)
            } else {
                let source = astralia_protocol::resource::legend_actions::catalog();
                let Some(ratio) = source.native_routes.iter().find_map(|route| {
                    if route.definition["$type"] != "LoseHP"
                        || !route.pointer.ends_with("/onBeingHit/0")
                        || !source.gadget_ability(resource, super::hash(&route.ability))
                    {
                        return None;
                    }
                    route.definition["amountByTargetMaxHPRatio"].as_f64()
                }) else {
                    return;
                };
                (maximum * ratio as f32, 0.)
            };
            if let Some(current) = self
                .chat
                .legends
                .client_gadgets
                .get_mut(&wire)
                .and_then(|gadget| gadget.health.as_mut())
                && *current > floor
            {
                let previous = *current;
                let remaining = (previous - damage).max(0.);
                let destroyed = remaining <= floor;
                *current = if destroyed { 0. } else { remaining };
                out.push(Event::ArenaGadgetHealth {
                    entity: wire,
                    current: *current,
                    stats,
                    previous,
                });
                if destroyed {
                    self.forget_monster_client_gadget(wire);
                    self.metatron_sting_broken(owner, resource, std::time::Instant::now());
                    out.push(Event::MonsterClientGadgetKilled { entity: wire });
                }
            }
        }

        pub(super) fn summon_metatron_s03_underling(
            &mut self,
            owner: u32,
            center: Vec3,
            slot: usize,
            out: &mut Vec<Event>,
        ) -> Option<u32> {
            let ids = astralia_protocol::resource::legend_actions::catalog().metatron_wave_monsters();
            let monster_id = ids[slot.checked_rem(ids.len())?];
            let pos = (0..6)
                .map(|offset| {
                    let angle = std::f32::consts::TAU * ((slot + offset) % 6) as f32 / 6.0;
                    let (sin, cos) = angle.sin_cos();
                    Vec3 {
                        x: center.x + 10.0 * sin,
                        z: center.z + 10.0 * cos,
                        ..center
                    }
                })
                .find(|p| {
                    !self.chat.spawned.iter().any(|m| {
                        self.chat.legends.metatron_s03_children.contains(&m.entity_id) && m.position == *p
                    })
                })?;
            self.summon_metatron_underlings(owner, pos, &[(monster_id, 0.)], out)
                .and_then(|ids| ids.into_iter().next())
        }

        pub(super) fn summon_metatron_death_underling(
            &mut self,
            owner: u32,
            center: Vec3,
            slot: usize,
            out: &mut Vec<Event>,
        ) -> Option<u32> {
            let angle = std::f32::consts::TAU * (slot % 6) as f32 / 6.0;
            let (sin, cos) = angle.sin_cos();
            let pos = Vec3 {
                x: center.x + 10.0 * sin,
                z: center.z + 10.0 * cos,
                ..center
            };
            self.summon_metatron_underlings(owner, pos, &[(runtime_rules().metatron_s01_underling03, 0.)], out)
                .and_then(|ids| ids.into_iter().next())
        }

        fn summon_metatron_underlings(
            &mut self,
            owner: u32,
            center: Vec3,
            ring: &[(u32, f32)],
            out: &mut Vec<Event>,
        ) -> Option<Vec<u32>> {
            let target = self.position()?;
            if self.chat.spawned.len() + ring.len() > crate::world::chat::MAX_LIVE_MONSTERS {
                return None;
            }
            let level = self.spawned_monster_level(owner)?;
            let catalog = self.chat.catalog.as_ref()?;
            let first = self.chat.next_entity.max(2);
            let next = first.checked_add(ring.len() as u32).filter(|&id| id < 0x07ff_ffff)?;
            let mut rows = Vec::new();
            for (slot, &(monster_id, radius)) in ring.iter().enumerate() {
                let angle = std::f32::consts::TAU * slot as f32 / ring.len() as f32;
                let (sin, cos) = angle.sin_cos();
                let mut stats = catalog.stats(monster_id, level)?;
                let factors =
                    astralia_protocol::resource::legend_actions::catalog().metatron_quest_ratios(monster_id);
                for (stat, factor) in stats.iter_mut().zip(factors) {
                    *stat *= factor;
                }
                rows.push(SpawnedMonster {
                    entity_id: first + slot as u32,
                    monster_id,
                    level,
                    position: Vec3 {
                        x: center.x + radius * sin,
                        z: center.z + radius * cos,
                        ..center
                    },
                    stats,
                });
            }
            let facing = |from: Vec3| Vec3 {
                x: 0.,
                y: (target.x - from.x).atan2(target.z - from.z).to_degrees(),
                z: 0.,
            };
            let mut handles = Vec::new();
            for monster in &rows {
                let Some(handle) =
                    self.entities
                        .insert(monster.entity_id, monster.position, facing(monster.position))
                else {
                    for handle in handles {
                        self.entities.remove(handle);
                    }
                    return None;
                };
                handles.push(handle);
            }
            self.chat.next_entity = next;
            let ids = rows.iter().map(|row| row.entity_id).collect();
            for monster in rows {
                self.chat.spawned.push(monster);
                out.push(Event::MonsterSupporterBorn {
                    monster,
                    rotation: facing(monster.position),
                    parent: owner,
                });
            }
            Some(ids)
        }

        pub(super) fn tick_metatron_life(&mut self, now: Instant, out: &mut Vec<Event>) {
            let life = self.chat.legends.metatron_trial.filter(|(owner, stage, _)| {
                *stage == 1
                    && self.chat.quest_encounter == Some((runtime_rules().opening_battle, *owner))
                    && self.scene_id() == astralia_core::profile::current().arena.scene
            });
            if let Some((owner, _, _)) = life {
                if self
                    .chat
                    .legends
                    .metatron_zone_start
                    .is_some_and(|(entity, zone, _, initialized)| entity == owner && zone == 1 && initialized)
                    && let Some(event) = self.spawn_metatron_flower(owner)
                {
                    out.push(event);
                }
                if let Some(flower) = self.chat.legends.metatron_flower.as_mut()
                    && let Phase::Shielded(ref children) = flower.phase
                    && children
                        .iter()
                        .all(|child| !self.chat.spawned.iter().any(|row| row.entity_id == *child))
                {
                    flower.phase = Phase::Cleared;
                    let flower_entity = flower.entity;
                    self.chat.legends.metatron_next_trial = Some((owner, 2, now + Duration::from_secs(4)));
                    out.push(Event::ArenaFlowerStage {
                        entity: flower_entity,
                        stage: 2,
                    });
                    if self.chat.legends.native_gadgets.remove(&flower_entity).is_some() {
                        if let Some(handle) = self.entities.handle_by_id(flower_entity) {
                            self.entities.remove(handle);
                        }
                        out.push(Event::MonsterGadgetRemoved { entity: flower_entity });
                    }
                    let key = super::hash("_MONSTER_METATRON_S01_LAWS_CLEAR_FINISHED_");
                    self.chat.legends.globals.insert((owner, key), 1.);
                    out.push(Event::MonsterGlobalSynced {
                        entity: owner,
                        key,
                        value: 1.,
                    });
                }
            } else if let Some(flower) = self.chat.legends.metatron_flower.take() {
                if self.chat.legends.native_gadgets.remove(&flower.entity).is_some() {
                    if let Some(handle) = self.entities.handle_by_id(flower.entity) {
                        self.entities.remove(handle);
                    }
                    out.push(Event::MonsterGadgetRemoved { entity: flower.entity });
                }
                if let Phase::Shielded(children) = flower.phase {
                    for child in children {
                        if let Some(index) = self.chat.spawned.iter().position(|row| row.entity_id == child) {
                            let monster = self.chat.spawned.remove(index);
                            self.chat.health.remove(&child);
                            if let Some(handle) = self.entities.handle_by_id(child) {
                                self.entities.remove(handle);
                            }
                            out.push(Event::MonsterHealthChanged {
                                entity: child,
                                current: 0.,
                                maximum: monster.stats[0],
                                killed: true,
                                defeated: None,
                            });
                        }
                    }
                }
            }
        }
    }
}

mod metatron_s03 {
    use super::{Event, hash};
    use crate::settings::current as runtime_rules;
    use astralia_protocol::resource::legend_actions::catalog;
    use std::time::{Duration, Instant};

    pub(super) const STAGE: &str = "_MONSTER_METATRON_S03_STAGE_";
    pub(super) const SEAL: &str = "_MONSTER_METATRON_S03_SEALSTATE_";
    pub(super) const CUTSCENE: &str = "_MONSTER_METATRON_S03_CSTRIGGERED_";
    pub(super) const CHARGE: &str = "MONSTER_METATRON_S03_AVATARSHIELD_CHARGE";
    pub(super) const PROGRESS: &str = "SGV_MONSTER_METATRON_STAGE03_PROGRESS";
    const EXTRA: &str = "_MONSTER_METATRON_S03_AVATAREXTRASKILL_CHARGE_";
    const MODE: &str = "_MONSTER_METATRON_S03_AVATAREXTRASKILL_MODE_";
    const COUNT: &str = "_MONSTER_METATRON_S03_SEALCOUNT_";
    const TEAM: &str = "Monster_Metatron_S03_Team_Constrain";
    const CONSTRAIN: &str = "Monster_Metatron_S03_Constrain";
    const CONTROL: &str = "Monster_Metatron_S03_StageControl";
    const STARS: &str = "Monster_Metatron_S03_Stars";
    const FINAL_STAR: &str = "Metatron_S03_Stars03_Hit";

    #[derive(Debug, Default)]
    pub(super) struct Confinement {
        destroyed: u8,
        change_at: Option<Instant>,
        cutscene_end: Option<Instant>,
        shield_charge: f32,
        first_star_charged: bool,
        final_charge: Option<(u32, Instant, u8)>,
        pub(super) final_shield_cast: bool,
        pub(super) combat_end_reported: bool,
        star_transition: Option<(Instant, u8)>,
        entry_due: Option<Instant>,
        entry_finished: bool,
    }

    fn duration(ability: &str, modifier: &str) -> Option<Duration> {
        let seconds = catalog().abilities.get(ability)?["modifiers"][modifier]["duration"].as_f64()?;
        (seconds > 0. && seconds.is_finite()).then(|| Duration::try_from_secs_f64(seconds).ok())?
    }

    fn wave_charge(progress: u32) -> Option<f32> {
        let data = catalog();
        let control = data.abilities.get(CONTROL)?;
        let wave_name = control["abilityMixins"]
            .as_array()?
            .iter()
            .find(|m| m["globalValueKey"] == STAGE)?["modifierNameSteps"][3]
            .as_str()?;
        let wave = &control["modifiers"][wave_name];
        let inc = wave["modifierMixins"]
            .as_array()?
            .iter()
            .find(|m| m["globalValueKey"] == PROGRESS)?["actions"]
            .as_array()?
            .iter()
            .find(|a| a["$type"] == "AddGlobalValue" && a["key"] == EXTRA && a["target"] == "AllTeams")?;
        let team = data.abilities.get(TEAM)?;
        let handler = team["abilityMixins"]
            .as_array()?
            .iter()
            .find(|m| m["globalValueKey"] == MODE)?["modifierNameSteps"][1]
            .as_str()?;
        let shield = &team["modifiers"][handler];
        let actions = shield["modifierMixins"]
            .as_array()?
            .iter()
            .find(|m| m["globalValueKey"] == EXTRA)?["actions"]
            .as_array()?;
        let add = actions
            .iter()
            .find(|a| a["$type"] == "AddGlobalValue" && a["key"] == CHARGE)?;
        let expr = add["value"].as_array()?;
        if expr.len() != 3 || expr[2] != "MUL" {
            return None;
        }
        let binding = actions
            .iter()
            .find(|a| a["$type"] == "SetGlobalValueToOverrideMap" && a["overrideMapKey"] == expr[1])?;
        let ratio = wave["onAdded"].as_array()?.iter().find(|a| {
            a["$type"] == "SetGlobalValueV2" && a["target"] == "AllTeams" && a["key"] == binding["globalValueKey"]
        })?["value"]
            .as_f64()?;
        let mut cap = add["maxValue"].as_f64()?;
        if !data.extra_skills.is_empty() {
            let skill = shield["onAdded"]
                .as_array()?
                .iter()
                .find(|a| a["$type"] == "ShowExtraAbility")?["skillID"]
                .as_u64()?;
            let activity = data.extra_skills.get(&u32::try_from(skill).ok()?)?;
            if activity["skillTarget"] != "AST_TEAM" || activity["globalValueKey"] != CHARGE {
                return None;
            }
            cap = cap.min(activity["energyMax"].as_f64()?);
        }
        let steps = (f64::from(progress) * inc["value"].as_f64()?).min(inc["maxValue"].as_f64()?);
        let energy = (steps * ratio * expr[0].as_f64()?).min(cap) as f32;
        (energy.is_finite() && energy >= 0.).then_some(energy)
    }

    impl crate::world::World {
        fn ensure_star_anchor(&mut self, boss: u32) -> Option<()> {
            use astralia_protocol::resource::legend_actions::NativeServerAction;
            let data = catalog();
            let create = data.native_routes.iter().find(|r| {
                r.ability == CONTROL
                    && r.pointer.starts_with("/onAdded/")
                    && r.definition["$type"] == "CreateGadget"
                    && r.definition["byServer"] == true
                    && r.definition["born"]["$type"] == "ConfigBornByWorld"
            })?;
            let NativeServerAction::CreateGadget {
                gadget,
                lifetime,
                by_server: true,
            } = data.server_action(hash(CONTROL), create.local_id)?
            else {
                return None;
            };
            let target = &data.abilities.get(STARS)?["modifiers"]["Monster_Metatron_S03_Stars01_CreateStar"]["onAdded"]
                [0]["otherTargets"];
            if target["$type"] != "SelectTargetsByChildren" || target["configID"] != gadget {
                return None;
            }
            if self
                .chat
                .legends
                .native_gadgets
                .values()
                .any(|g| g.owner == boss && g.gadget == gadget)
            {
                return Some(());
            }
            let offset = &create.definition["born"]["offset"];
            let center = astralia_core::Vec3 {
                x: offset["x"].as_f64()? as f32,
                y: offset["y"].as_f64()? as f32,
                z: offset["z"].as_f64()? as f32,
            };
            if Some(center) != astralia_protocol::canonical::quests::metatron_stage_center() {
                return None;
            }
            let rotation = astralia_core::Vec3 { x: 0., y: 0., z: 0. };
            let spawn = self.spawn_owned_native_gadget(boss, gadget, center, rotation, lifetime)?;
            self.chat.legends.pending_native_events.push(spawn);
            Some(())
        }

        pub(crate) fn metatron_required_avatar(&self) -> Option<u32> {
            if !matches!(
                self.chat
                    .quest_encounter
                    .filter(|(q, _)| *q == runtime_rules().final_battle),
                Some((_, _))
            ) || self.scene_id() != astralia_core::profile::current().arena.scene
                || !self.mirror_locked()
            {
                return None;
            }
            let [traveler, companion, 0, 0] = self.roster.team else {
                return None;
            };
            if ![runtime_rules().traveler_boy, runtime_rules().traveler_girl].contains(&traveler)
                || companion != runtime_rules().companion
                || self.avatar_is_defeated(traveler)
                || self.avatar_is_defeated(companion)
            {
                return None;
            }
            match self.chat.legends.metatron_seal {
                1..=3 => Some(companion),
                4 => Some(traveler),
                _ => None,
            }
        }

        fn enforce_metatron_switch(&mut self, out: &mut Vec<Event>) {
            let Some(avatar) = self.metatron_required_avatar() else {
                return;
            };
            if self.roster.selected == avatar {
                return;
            }
            let Some(entity) = self
                .chat
                .avatar_catalog
                .as_ref()
                .and_then(|avatars| avatars.entity_id(avatar, self.chat.initial_avatar))
            else {
                return;
            };
            let previous_entity = self.entity_id;
            if self.set_team(self.roster.team, avatar).is_err() {
                return;
            }
            self.entity_id = entity;
            self.clear_avatar_animation_protection(previous_entity);
            out.push(Event::AvatarSelected {
                previous_entity,
                speed: self.speed,
                motion_state: self.motion_state,
                skill: 0,
                accepted: true,
            });
        }

        pub(super) fn observe_metatron_seal(&mut self, boss: u32, value: u8, now: Instant) {
            let state = &mut self.chat.legends;
            if value > 5
                || state
                    .metatron_s03_stage
                    .is_some_and(|n| n >= 3 || (n == 2 && (1..=4).contains(&value)))
            {
                return;
            }
            let old = state.metatron_seal;
            if value == old || (value != 0 && old > value) || (value == 0 && (1..=4).contains(&old)) {
                return;
            }
            state.metatron_seal = value;
            state.confinement.change_at = (value == 3)
                .then(|| now.checked_add(duration(TEAM, "Monster_Metatron_S03_Constrain_DeadTime_Timer")?))
                .flatten();
            state.globals.insert((boss, hash(SEAL)), f32::from(value));
        }

        fn set_metatron_charge(&mut self, boss: u32, value: f32) {
            self.chat.legends.confinement.shield_charge = value;
            self.set_metatron_global(boss, CHARGE, value);
        }

        pub(super) fn sync_wave_charge(&mut self, boss: u32, progress: u32) {
            if let Some(value) = wave_charge(progress) {
                self.set_metatron_charge(boss, value);
            } else {
            }
        }

        fn first_star_charge(&mut self, boss: u32) {
            if self.chat.legends.metatron_s03_stage != Some(4) || self.chat.legends.confinement.first_star_charged
            {
                return;
            }
            if let Some(value) = catalog()
                .abilities
                .get(STARS)
                .and_then(|a| a["modifiers"]["Monster_Metatron_S03_Stars01_Effect01"]["onAdded"].as_array())
                .and_then(|actions| {
                    actions.iter().find(|a| {
                        a["$type"] == "SetGlobalValueV2" && a["target"] == "AllTeams" && a["key"] == CHARGE
                    })
                })
                .and_then(|a| a["value"].as_f64())
            {
                self.chat.legends.confinement.first_star_charged = true;
                self.set_metatron_charge(boss, value as f32);
            }
        }

        fn final_charge_timer(wire: u32, now: Instant) -> Option<(u32, Instant, u8)> {
            let ability = catalog().abilities.get(FINAL_STAR)?;
            let timer = ability["onAdded"].as_array()?.iter().find_map(|a| {
                let name = a["modifierName"].as_str()?;
                (a["$type"] == "AttachModifier" && name.ends_with("_AvatarChargeTimer"))
                    .then(|| &ability["modifiers"][name])
            })?;
            let seconds = timer["thinkInterval"].as_f64()?;
            if seconds <= 0. || seconds > timer["duration"].as_f64()? {
                return None;
            }
            let action = timer["onThinkInterval"].as_array()?.iter().find(|a| {
                a["$type"] == "SetGlobalValueV2"
                    && a["target"] == "AllTeams"
                    && a["key"] == CHARGE
                    && a["predicates"].as_array().is_some_and(|conditions| {
                        conditions.len() == 2
                            && conditions.iter().all(|p| {
                                p["$type"] == "ByTargetGlobalValue"
                                    && p["target"] == "Team"
                                    && ((p["key"] == "_TEMP_FLAG02_" && p["value"].as_f64() == Some(1.))
                                        || (p["key"] == "SGV_DungeonDifficulty"
                                            && p["compareType"] == "NoneOrEqual"
                                            && p["value"].as_f64().unwrap_or_default() == 0.))
                            })
                    })
            })?;
            let due = now.checked_add(Duration::try_from_secs_f64(seconds).ok()?)?;
            Some((wire, due, action["value"].as_f64()? as u8))
        }

        pub(super) fn metatron_s03_gadget_seen(&mut self, boss: u32, wire: u32, gadget: u32, now: Instant) {
            if self.chat.quest_encounter != Some((runtime_rules().final_battle, boss)) {
                return;
            }
            let stage = self.chat.legends.metatron_s03_stage;
            if gadget == runtime_rules().metatron_s03_barrier && matches!(stage, Some(3..=6)) {
                self.chat.legends.confinement.final_charge = None;
                if stage == Some(4) {
                    self.chat.legends.confinement.first_star_charged = true;
                }
                self.set_metatron_charge(boss, 0.);
                if stage == Some(6) {
                    self.chat.legends.confinement.final_shield_cast = true;
                    if let Some(event) = self.finish_metatron_s03(boss, false) {
                        self.chat.legends.pending_native_events.push(event);
                    }
                }
                return;
            }
            if stage == Some(4) && catalog().gadget_ability(gadget, hash("Metatron_S03_Stars01_Hit")) {
                self.first_star_charge(boss);
            }
            if stage == Some(6)
                && catalog().gadget_ability(gadget, hash(FINAL_STAR))
                && self.chat.legends.confinement.final_charge.is_none()
            {
                self.chat.legends.confinement.final_charge = Self::final_charge_timer(wire, now);
                return;
            }
            if (runtime_rules().metatron_s03_constrain_sting01..=runtime_rules().metatron_s03_constrain_sting03)
                .contains(&gadget)
                || [runtime_rules().metatron_s03_echo].contains(&gadget)
            {
                if self.chat.legends.metatron_s03_stage.is_none_or(|stage| stage < 1) {
                    self.metatron_stage(boss, 1, false);
                }
                if self.chat.legends.metatron_seal < 3 {
                    self.observe_metatron_seal(boss, 3, now);
                }
            }
        }

        pub(super) fn metatron_sting_broken(&mut self, boss: u32, gadget: u32, now: Instant) {
            if self.chat.quest_encounter != Some((runtime_rules().final_battle, boss)) {
                return;
            }
            if gadget == runtime_rules().metatron_s03_sting {
                if self.chat.legends.metatron_s03_stage != Some(5) {
                    return;
                }
                let Some(action) = catalog()
                    .abilities
                    .get("Metatron_S03_Sting_CommonSettings")
                    .and_then(|a| a["modifiers"].as_object())
                    .into_iter()
                    .flat_map(|m| m.values())
                    .filter_map(|m| m["onAdded"].as_array())
                    .flatten()
                    .find(|a| a["$type"] == "AddGlobalValue" && a["key"] == CHARGE)
                else {
                    return;
                };
                let (Some(add), Some(max)) = (action["value"].as_f64(), action["maxValue"].as_f64()) else {
                    return;
                };
                let charge = self.chat.legends.confinement.shield_charge;
                self.set_metatron_charge(boss, (f64::from(charge) + add).min(max) as f32);
                return;
            }
            if !(runtime_rules().metatron_s03_constrain_sting01..=runtime_rules().metatron_s03_constrain_sting03)
                .contains(&gadget)
                || self.chat.legends.metatron_s03_stage != Some(1)
            {
                return;
            }
            let flag = 1 << (gadget - runtime_rules().metatron_s03_constrain_sting01);
            let destroyed = &mut self.chat.legends.confinement.destroyed;
            if *destroyed & flag != 0 {
                return;
            }
            *destroyed |= flag;
            let count = destroyed.count_ones();
            if count == 3 {
                self.chat.legends.globals.insert((boss, hash(COUNT)), count as f32);
                self.observe_metatron_seal(boss, 5, now);
                self.metatron_stage(boss, 2, false);
            }
        }

        pub(super) fn start_metatron_cutscene(&mut self, boss: u32, now: Instant) {
            if self.chat.legends.confinement.cutscene_end.is_some()
                || self.chat.legends.metatron_s03_stage != Some(2)
            {
                return;
            }
            let Some(delay) = duration(CONSTRAIN, "UNIQUE_Monster_Metatron_S03_Constrain_CSFinished") else {
                return;
            };
            self.chat.legends.confinement.cutscene_end = now.checked_add(delay);
            self.observe_metatron_seal(boss, 0, now);
        }

        pub(super) fn metatron_star_hit(&mut self, boss: u32, name: u32, config: usize, now: Instant) {
            if self.chat.quest_encounter != Some((runtime_rules().final_battle, boss)) {
                return;
            }
            let Some(stage @ (4 | 5)) = self.chat.legends.metatron_s03_stage else {
                return;
            };
            let ability = if stage == 4 {
                "Metatron_S03_Stars01_Hit"
            } else {
                "Metatron_S03_Stars02_Hit"
            };
            if hash(ability) != name || self.chat.legends.confinement.star_transition.is_some() {
                return;
            }
            let source = catalog();
            let Some(modifiers) = source.abilities.get(ability).and_then(|a| a["modifiers"].as_object()) else {
                return;
            };
            let original = source.modifier_order.get(ability).and_then(|names| names.get(config));
            let sorted = modifiers.keys().nth(config);
            for modifier in [original, sorted].into_iter().flatten() {
                let action = &modifiers[modifier]["onRemoved"][0];
                if !modifier.ends_with("_SetStage")
                    || action["key"] != STAGE
                    || action["value"].as_f64() != Some(f64::from(stage + 1))
                {
                    continue;
                }
                if let Some(end) = duration(ability, modifier).and_then(|d| now.checked_add(d)) {
                    self.chat.legends.confinement.star_transition = Some((end, stage + 1));
                }
            }
        }

        fn sync_metatron_stage_team(&mut self, boss: u32, stage: u8) {
            let Some(control) = catalog().abilities.get(CONTROL) else {
                return;
            };
            let Some(actions) = control["abilityMixins"]
                .as_array()
                .and_then(|mixins| mixins.iter().find(|m| m["globalValueKey"] == STAGE))
                .and_then(|m| m["modifierNameSteps"][usize::from(stage)].as_str())
                .and_then(|name| control["modifiers"][name]["onAdded"].as_array())
            else {
                return;
            };
            for action in actions {
                if action["$type"] != "SetGlobalValueV2"
                    || action["target"] != "AllTeams"
                    || !action["predicates"].is_null()
                    || !action["targetPredicates"].is_null()
                {
                    continue;
                }
                let Some(key) = action["key"].as_str() else {
                    continue;
                };
                let value = match action.get("value") {
                    None => 0.,
                    Some(v) => match v.as_f64() {
                        Some(n) if (n as f32).is_finite() => n as f32,
                        _ => continue,
                    },
                };
                self.set_metatron_global(boss, key, value);
            }
        }

        pub(super) fn metatron_stage(&mut self, boss: u32, stage: u8, sync: bool) {
            let previous = self.chat.legends.metatron_s03_stage;
            if stage > 6
                || previous.is_some_and(|p| p >= stage)
                || (stage >= 4 && self.chat.legends.metatron_s03_progress < Self::metatron_progress_goal())
            {
                return;
            }
            let state = &mut self.chat.legends;
            state.metatron_s03_stage = Some(stage);
            state.confinement.star_transition = None;
            state.globals.insert((boss, hash(STAGE)), f32::from(stage));
            if stage == 2 {
                state.confinement.change_at = None;
                state.metatron_seal = 5;
                state.globals.insert((boss, hash(SEAL)), 5.);
            }
            if stage >= 3 {
                state.confinement.change_at = None;
                state.confinement.cutscene_end = None;
                state.metatron_seal = 0;
                state.globals.insert((boss, hash(SEAL)), 0.);
            }
            if matches!(stage, 5 | 6) {
                state.confinement.shield_charge = 0.;
            }
            let _ = matches!(stage, 3 | 4) && self.ensure_star_anchor(boss).is_none();
            if sync {
                self.set_metatron_global(boss, STAGE, f32::from(stage));
            }
            if sync || stage == 3 || matches!(stage, 5 | 6) {
                self.sync_metatron_stage_team(boss, stage);
            }
            if stage == 3 {
                if self
                    .chat
                    .legends
                    .globals
                    .get(&(boss, hash("_MONSTER_METATRON_S03_SPAWNMONSTER_STATE_")))
                    == Some(&1.)
                {
                    self.metatron_wave(true);
                }
            } else {
                self.metatron_wave(false);
            }
        }

        pub(super) fn metatron_modifier(&mut self, boss: u32, parent: u32, index: usize) {
            if self.chat.quest_encounter != Some((runtime_rules().final_battle, boss)) {
                return;
            }
            let Some(ability) = [CONTROL, CONSTRAIN, TEAM, STARS, "Monster_Metatron_S03_Barrage"]
                .into_iter()
                .find(|a| hash(a) == parent)
            else {
                return;
            };
            let source = catalog();
            let original = source.modifier_order.get(ability).and_then(|list| list.get(index));
            let sorted = source
                .abilities
                .get(ability)
                .and_then(|d| d["modifiers"].as_object())
                .and_then(|m| m.keys().nth(index));
            let order = &mut self.chat.legends.metatron_s03_source_order;
            if order.is_none()
                && ability == CONTROL
                && original != sorted
                && self.chat.legends.metatron_s03_stage.is_none_or(|s| s == 0)
            {
                let first = "UNIQUE_Monster_Metatron_S03_Stage1";
                if original.is_some_and(|v| v == first) {
                    *order = Some(true);
                } else if sorted.is_some_and(|v| v == first) {
                    *order = Some(false);
                }
            }
            let Some(name) = (match *order {
                Some(true) => original,
                Some(false) => sorted,
                None if sorted == original => sorted,
                _ => None,
            }) else {
                return;
            };

            if ability == TEAM {
                let Some(steps) = source.abilities[TEAM]["abilityMixins"]
                    .as_array()
                    .and_then(|mixins| {
                        mixins.iter().find(|m| {
                            m["globalValueKey"] == SEAL
                                && m["modifierNameSteps"].as_array().is_some_and(|steps| steps.len() == 6)
                        })
                    })
                    .and_then(|m| m["modifierNameSteps"].as_array())
                else {
                    return;
                };
                if let Some(value) = steps.iter().position(|step| step.as_str() == Some(name)) {
                    self.observe_metatron_seal(boss, value as u8, Instant::now());
                }
            } else if ability == CONTROL {
                if let Some(stage) = name
                    .strip_prefix("UNIQUE_Monster_Metatron_S03_Stage")
                    .and_then(|s| s.parse::<u8>().ok())
                    .and_then(|n| n.checked_sub(1))
                {
                    self.metatron_stage(boss, stage, false);
                } else if name.ends_with("_SpawnMonster_Start") && self.chat.legends.metatron_s03_stage == Some(3)
                {
                    self.metatron_wave(true);
                }
            } else if ability == STARS && name.ends_with("_Stars01_Effect01") {
                self.first_star_charge(boss);
            } else if name.ends_with("_Barrage_SetBarrageState") {
                self.monster_global(boss, hash("_MONSTER_METATRON_S03_SPAWNMONSTER_STATE_"), 1.);
            } else if name.ends_with("_Constrain_State") {
                self.metatron_stage(boss, 1, false);
                self.observe_metatron_seal(boss, 1, Instant::now());
            } else if name.ends_with("_Constrain_SealClear") {
                self.metatron_stage(boss, 2, false);
            } else if name.ends_with("_Constrain_CSFinished") {
                self.start_metatron_cutscene(boss, Instant::now());
            }
        }

        fn tick_entry_story(&mut self, now: Instant, out: &mut Vec<Event>) {
            if self.chat.legends.confinement.entry_finished {
                return;
            }
            let Some(entry) = catalog().entry_stories.get(&self.scene_id()) else {
                return;
            };
            let Some(position) = self.position() else {
                return;
            };
            let state = &mut self.chat.legends.confinement;
            if let Some(due) = state.entry_due {
                if now >= due {
                    state.entry_finished = true;
                    for &reminder_id in &entry.reminders {
                        out.push(Event::DailyReminder { reminder_id });
                    }
                }
            } else {
                let [x, y, z] = entry.center;
                if (position.x - x).hypot(position.y - y).hypot(position.z - z) <= entry.radius
                    && let Ok(delay) = Duration::try_from_secs_f64(entry.delay)
                {
                    state.entry_due = now.checked_add(delay);
                }
            }
        }

        pub(super) fn tick_metatron_seal(&mut self, boss: u32, now: Instant, out: &mut Vec<Event>) {
            self.tick_entry_story(now, out);
            if let Some((wire, due, charge)) = self.chat.legends.confinement.final_charge {
                if self.chat.legends.metatron_s03_stage != Some(6)
                    || self
                        .native_owned_gadget(wire)
                        .is_none_or(|g| g.owner != boss || g.expires.is_some_and(|expires| now >= expires))
                {
                    self.chat.legends.confinement.final_charge = None;
                } else if now >= due {
                    self.chat.legends.confinement.final_charge = None;
                    self.set_metatron_charge(boss, f32::from(charge));
                }
            }
            if let Some((end, next)) = self.chat.legends.confinement.star_transition
                && now >= end
            {
                self.metatron_stage(boss, next, true);
            }
            if self.chat.legends.confinement.change_at.is_some_and(|end| now >= end) {
                self.observe_metatron_seal(boss, 4, now);
            }
            self.enforce_metatron_switch(out);
            if self.chat.legends.confinement.cutscene_end.is_some_and(|end| now >= end) {
                self.metatron_stage(boss, 3, false);
            }
        }
    }
}

use astralia_core::domain::{Event, SpawnedMonster, arena_rift_arrival, arena_stage_arrival};
use astralia_core::{MAX_TRANSFORM_COMPONENT, Vec3};
use astralia_protocol::resource::legend_actions::METATRON_LAW_STATES;
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub(crate) struct LegendState {
    encounter: encounter::Encounter,
    actor_health: BTreeMap<u32, Box<encounter::Encounter>>,
    completed_watchers: std::collections::BTreeSet<(u32, u32)>,
    pending_native_events: Vec<Event>,
    metatron_trial: Option<(u32, u8, std::time::Instant)>,
    metatron_flower: Option<metatron_life::Flower>,
    metatron_zone_start: Option<(u32, u8, std::time::Instant, bool)>,
    metatron_arrived: Option<(u32, u8)>,
    metatron_next_trial: Option<(u32, u8, std::time::Instant)>,
    metatron_death_children: Option<Vec<u32>>,
    metatron_death_wave_requested: bool,
    metatron_death_next_spawn: Option<std::time::Instant>,
    metatron_death_spawn_count: usize,
    metatron_death_hit_step: usize,
    metatron_death_heal_at: Option<std::time::Instant>,
    metatron_eon_recenter_at: Option<std::time::Instant>,
    metatron_stage2_weak_at: Option<std::time::Instant>,
    metatron_rip_space_started: Option<u32>,
    metatron_s03_spawn_active: bool,
    metatron_s03_children: Vec<u32>,
    metatron_s03_next_spawn: Option<std::time::Instant>,
    metatron_s03_spawn_count: usize,
    metatron_s03_progress: u32,
    metatron_s03_source_order: Option<bool>,
    metatron_s03_stage: Option<u8>,
    metatron_s03_barrier: Option<std::time::Instant>,
    metatron_buff_due: Option<std::time::Instant>,
    metatron_seal: u8,
    confinement: metatron_s03::Confinement,
    metatron_action_times: BTreeMap<(u32, u32, u32), std::time::Instant>,
    native_modifier_configs: BTreeMap<(u32, u32, u32), i32>,
    removed_passives: std::collections::BTreeSet<(u32, u32, i32)>,
    motion_sequences: BTreeMap<u32, u32>,
    native_abilities: BTreeMap<(u32, u32), u32>,
    scoped_abilities: BTreeMap<(u32, u32, u32), (u32, u32)>,
    native_hp_locks: std::collections::BTreeSet<(u32, u32, u32)>,
    native_gadgets: BTreeMap<u32, native::OwnedGadget>,
    native_summons: BTreeMap<(u32, u32), u32>,
    client_gadgets: BTreeMap<u32, native::OwnedGadget>,
    gadget_overrides: BTreeMap<(u32, u32, u32), f32>,
    gadget_abilities: BTreeMap<(u32, u32), u32>,
    born_positions: BTreeMap<u32, Vec3>,
    originals: BTreeMap<u32, SpawnedMonster>,
    mare: BTreeMap<u32, mare::Battle>,
    globals: BTreeMap<(u32, u32), f32>,
    supporters: BTreeMap<(u32, u32), u32>,
    general_abilities: BTreeMap<u32, u32>,
    reset_abilities: BTreeMap<u32, u32>,
    modifiers: BTreeMap<(u32, u32), i32>,
    limbo_removed: std::collections::BTreeSet<u32>,
    unlocked_supporters: std::collections::BTreeSet<u32>,
    shield_records: std::collections::BTreeSet<(u32, u32)>,
    contessa_shield_outcomes: BTreeMap<u32, (f32, std::time::Instant)>,
    abyss_wards: BTreeMap<u32, shields::ElementWard>,
}
pub fn hash(name: &str) -> u32 {
    name.encode_utf16()
        .fold(0u32, |h, c| h.wrapping_mul(131).wrapping_add(u32::from(c)))
}

fn metatron_rip_space_floor(maximum: f32) -> f32 {
    (maximum * 0.01).max(1.)
}
fn identity(monster: u32) -> Option<u32> {
    match monster {
        id if id == runtime_rules().volkodlak_sheepdog_02 => Some(1),
        id if id == runtime_rules().volkodlak_arctichare_02 => Some(2),
        id if id == runtime_rules().volkodlak_beaver_02 => Some(3),
        _ => None,
    }
}

impl super::World {
    pub fn metatron_quest_presentation(&self) -> Option<(u32, f32, u8)> {
        let (_, boss) = self
            .chat
            .quest_encounter
            .filter(|(q, _)| *q == runtime_rules().opening_battle)?;
        let (hp, _) = self.spawned_monster_hp(boss)?;
        let zone = self
            .chat
            .legends
            .metatron_trial
            .filter(|(entity, _, _)| *entity == boss)
            .map_or(0, |(_, zone, _)| zone);
        Some((boss, hp, zone))
    }

    pub(crate) fn metatron_opening_floor(&self, monster: &SpawnedMonster) -> Option<f32> {
        (self.scene_id() == astralia_core::profile::current().arena.scene
            && monster.monster_id == runtime_rules().metatron_s01
            && self.chat.quest_encounter == Some((runtime_rules().opening_battle, monster.entity_id))
            && !self
                .chat
                .legends
                .metatron_trial
                .is_some_and(|(entity, stage, _)| entity == monster.entity_id && stage != 0))
        .then_some(monster.stats[0] * 0.49)
    }

    pub(crate) fn metatron_begin_trial(&mut self, entity: u32) {
        if self.chat.legends.metatron_trial.is_some_and(|(id, _, _)| id == entity) {
            return;
        }
        let key = hash("_MONSTER_METATRON_S01_STAGE_");
        self.chat.legends.metatron_trial = Some((entity, 0, std::time::Instant::now()));
        self.chat.legends.globals.insert((entity, key), 1.);
        self.chat
            .legends
            .pending_native_events
            .push(Event::MonsterGlobalSynced { entity, key, value: 1. });
    }

    pub(crate) fn metatron_begin_rip_space(&mut self, entity: u32, current: f32, maximum: f32) {
        if self.chat.quest_encounter == Some((runtime_rules().opening_battle, entity))
            && self.chat.legends.metatron_arrived == Some((entity, 5))
            && current <= metatron_rip_space_floor(maximum)
        {
            self.chat.legends.metatron_rip_space_started = Some(entity);
        }
    }

    fn finish_metatron_rip_space(&mut self, entity: u32) -> Option<Event> {
        if self.chat.legends.metatron_rip_space_started != Some(entity)
            || self.chat.quest_encounter != Some((runtime_rules().opening_battle, entity))
        {
            return None;
        }
        let current = self.spawned_monster_hp(entity)?.0;
        self.chat.legends.metatron_rip_space_started = None;
        self.damage_monster_with_floor(entity, current, Some(0.))
    }

    fn metatron_stage_teleport(&mut self, entity: u32, transmit: u8) -> Option<Event> {
        if self.scene_id() != astralia_core::profile::current().arena.scene
            || self.chat.quest_encounter != Some((runtime_rules().opening_battle, entity))
        {
            return None;
        }
        let previous = self
            .chat
            .legends
            .metatron_trial
            .filter(|(id, _, _)| *id == entity)
            .map_or(0, |(_, stage, _)| stage);
        if transmit != previous + 1
            || (transmit == 1
                && !self
                    .chat
                    .legends
                    .metatron_trial
                    .is_some_and(|(owner, _, _)| owner == entity))
        {
            return None;
        }
        let &(player, boss) = astralia_core::profile::current()
            .arena
            .zones
            .get(usize::from(transmit.checked_sub(1)?))?;
        let [x, y, z] = astralia_core::profile::current()
            .arena
            .blink
            .get(usize::from(transmit - 1))
            .copied()
            .unwrap_or(boss);
        let position = Vec3 { x, y, z };
        let monster = self.chat.spawned.iter_mut().find(|row| row.entity_id == entity)?;
        if let Some(handle) = self.entities.handle_by_id(entity) {
            let rotation = self
                .entities
                .rotation(handle)
                .unwrap_or(crate::settings::current().spawn.rotation());
            if !self.entities.move_to(handle, position, rotation) {
                return None;
            }
        }
        monster.position = position;
        {
            use astralia_protocol::resource::legend_actions::metatron_trial_gadget_zone;
            let in_old_zone = |entry: &native::OwnedGadget| {
                entry.owner == entity && metatron_trial_gadget_zone(entry.gadget) == Some(previous)
            };
            let native_ids: Vec<_> = self
                .chat
                .legends
                .native_gadgets
                .iter()
                .filter(|(_, entry)| in_old_zone(entry))
                .map(|(&id, _)| id)
                .collect();
            let local_ids: Vec<_> = self
                .chat
                .legends
                .client_gadgets
                .iter()
                .filter(|(_, entry)| in_old_zone(entry))
                .map(|(&id, _)| id)
                .collect();
            for id in native_ids {
                self.chat.legends.native_gadgets.remove(&id);
                if let Some(handle) = self.entities.handle_by_id(id) {
                    self.entities.remove(handle);
                }
                let wire = (4 << 27) | id;
                self.forget_monster_client_gadget(wire);
                self.chat
                    .legends
                    .pending_native_events
                    .push(Event::ArenaGadgetRetired { wire });
            }
            for wire in local_ids {
                self.forget_monster_client_gadget(wire);
                self.remove_combat_gadget(wire);
                self.chat
                    .legends
                    .pending_native_events
                    .push(Event::ArenaGadgetRetired { wire });
            }
        }
        if let Some(&name) = previous
            .checked_sub(1)
            .and_then(|index| METATRON_LAW_STATES.get(usize::from(index)))
        {
            self.set_metatron_global(entity, name, 0.);
        }
        self.set_metatron_global(entity, "_MONSTER_METATRON_S01_LAWS_CLEAR_FINISHED_", 0.);
        self.chat.legends.metatron_next_trial = None;
        if let Some(children) = self.chat.legends.metatron_death_children.take() {
            let removed: Vec<_> = children
                .into_iter()
                .filter(|id| self.chat.spawned.iter().any(|row| row.entity_id == *id))
                .collect();
            for &id in &removed {
                self.chat.health.remove(&id);
                if let Some(handle) = self.entities.handle_by_id(id) {
                    self.entities.remove(handle);
                }
            }
            if !removed.is_empty() {
                self.chat.spawned.retain(|row| !removed.contains(&row.entity_id));
                self.chat.legends.pending_native_events.push(Event::ChatReply {
                    inventory_changed: false,
                    roster_changed: false,
                    messages: Vec::new(),
                    monsters: Vec::new(),
                    gadgets: Vec::new(),
                    removed,
                    killed: false,
                });
            }
        }
        self.chat.legends.metatron_death_wave_requested = false;
        self.chat.legends.metatron_death_next_spawn = None;
        self.chat.legends.metatron_death_spawn_count = 0;
        self.chat.legends.metatron_death_hit_step = 0;
        self.chat.legends.metatron_death_heal_at = None;
        self.chat.legends.metatron_eon_recenter_at = None;
        self.chat.legends.metatron_stage2_weak_at = None;
        self.chat.legends.metatron_zone_start = None;
        self.chat.legends.metatron_arrived = None;
        self.chat.legends.metatron_trial = Some((entity, transmit, std::time::Instant::now()));
        let [x, y, z] = player;
        Some(Event::ArenaStageTeleport {
            entity,
            transmit,
            destination: astralia_core::domain::TransferPoint {
                scene: astralia_core::profile::current().arena.scene,
                point: astralia_core::domain::ARENA_TRIAL_TRANSFER_POINT,
                position: Vec3 { x, y, z },
                rotation: Vec3 {
                    x: 0.,
                    y: if transmit == 5 { 270. } else { 0. },
                    z: 0.,
                },
            },
        })
    }

    pub fn exit_metatron_space(&mut self) -> Option<Event> {
        let (_, entity) = self
            .chat
            .quest_encounter
            .filter(|(q, _)| *q == runtime_rules().opening_battle)?;
        let center = astralia_core::domain::arena_stage_center();
        if self.chat.legends.metatron_arrived != Some((entity, 4))
            || !self.position().is_some_and(|pos| {
                (pos.x - center.x).hypot(pos.z - center.z) < 8. && (pos.y - center.y).abs() < 8.
            })
        {
            return None;
        }
        self.metatron_stage_teleport(entity, 5)
    }

    pub(crate) fn metatron_trial_transfer(&mut self, point: astralia_core::domain::TransferPoint) -> bool {
        let Some((entity, stage, _)) = self.chat.legends.metatron_trial else {
            return false;
        };
        let Some(&(position, _)) = stage
            .checked_sub(1)
            .and_then(|index| astralia_core::profile::current().arena.zones.get(usize::from(index)))
        else {
            return false;
        };
        if point.scene != astralia_core::profile::current().arena.scene
            || self.scene_id() != point.scene
            || self.chat.quest_encounter != Some((runtime_rules().opening_battle, entity))
            || [point.position.x, point.position.y, point.position.z] != position
        {
            return false;
        }
        self.teleport_warp(point.scene, point.position, Some(point.rotation))
    }

    fn set_metatron_global(&mut self, entity: u32, name: &str, value: f32) {
        let key = hash(name);
        self.chat.legends.globals.insert((entity, key), value);
        self.chat
            .legends
            .pending_native_events
            .push(Event::MonsterGlobalSynced { entity, key, value });
    }

    fn observe_metatron_trial_arrival(&mut self) -> Option<Event> {
        let (_, entity) = self
            .chat
            .quest_encounter
            .filter(|(q, _)| *q == runtime_rules().opening_battle)?;
        let position = self.position()?;
        if self.chat.legends.metatron_rip_space_started == Some(entity) {
            let near_rip_space = (position.x - arena_rift_arrival().x).hypot(position.z - arena_rift_arrival().z)
                < 80.
                && position.y < arena_rift_arrival().y + 12.;
            let ([ox, oy, oz], _) = astralia_core::profile::current().arena.zones[4];
            let left_opening = (position.x - ox).hypot(position.z - oz) > 80. || (position.y - oy).abs() > 80.;
            if near_rip_space || left_opening {
                return self.finish_metatron_rip_space(entity);
            }
        }
        let index = astralia_core::profile::current()
            .arena
            .zones
            .iter()
            .position(|&([x, y, z], _)| {
                (position.x - x).abs() < 35. && (position.z - z).abs() < 35. && (position.y - y).abs() < 25.
            })?;
        let zone = index as u8 + 1;
        let current = self
            .chat
            .legends
            .metatron_trial
            .filter(|(owner, _, _)| *owner == entity)
            .map_or(0, |(_, stage, _)| stage);
        if zone == current {
            if self.chat.legends.metatron_arrived != Some((entity, zone)) {
                self.chat.legends.metatron_arrived = Some((entity, zone));
                if zone == 3 {
                    self.set_metatron_global(entity, "_MONSTER_METATRON_S01_STAGE_", 1.);
                    for name in [
                        "_MONSTER_METATRON_S01_RANDOMATK_STATE_",
                        "_MONSTER_METATRON_S01_LAWS_CLEAR_FINISHED_",
                        "_MONSTER_METATRON_S01_EFFECT_STATE_",
                    ] {
                        self.set_metatron_global(entity, name, 0.);
                    }
                }
                if zone == 5 {
                    self.chat.legends.native_hp_locks.retain(|(id, _, _)| *id != entity);
                    self.set_metatron_global(entity, "SGV_MONSTER_METATRON_STAGE02_END", 1.);
                    self.chat.legends.metatron_stage2_weak_at = Some(std::time::Instant::now());
                }
                let target_laws = if zone == 5 { 0. } else { f32::from(zone) };
                let laws_key = hash("_MONSTER_METATRON_S01_LAWS_STATE_");
                if zone == 3 || self.chat.legends.globals.get(&(entity, laws_key)).copied() != Some(target_laws) {
                    self.set_metatron_global(entity, "_MONSTER_METATRON_S01_LAWS_STATE_", target_laws);
                }
                self.set_metatron_global(entity, "_MONSTER_METATRON_S01_TRANSFORM_STATE_", f32::from(zone));
                if zone >= 2 {
                    let (_, [center_x, _, center_z]) = astralia_core::profile::current().arena.zones[index];
                    let [x, y, z] = astralia_core::profile::current()
                        .arena
                        .blink
                        .get(index)
                        .copied()
                        .unwrap_or(astralia_core::profile::current().arena.zones[index].1);
                    let yaw = if zone == 5 {
                        90.
                    } else {
                        (center_x - x).atan2(center_z - z).to_degrees()
                    };
                    self.chat
                        .legends
                        .pending_native_events
                        .push(Event::ArenaTrialBossPosition {
                            entity,
                            stage: zone,
                            position: Vec3 { x, y, z },
                            rotation: Vec3 { x: 0., y: yaw, z: 0. },
                        });
                }
            }
        }
        None
    }

    fn tick_other_metatron_zones(&mut self, now: std::time::Instant, out: &mut Vec<Event>) {
        let Some((owner, zone, _)) = self.chat.legends.metatron_trial else {
            return;
        };
        if self.scene_id() != astralia_core::profile::current().arena.scene
            || self.chat.quest_encounter != Some((runtime_rules().opening_battle, owner))
        {
            return;
        }
        let (delay, gadget) = match zone {
            1 => (5., None),
            2 => (12.5, Some(runtime_rules().metatron_s01_revive_buff)),
            3 => (4., Some(runtime_rules().metatron_s01_hour_glass)),
            4 => (1.2, None),
            _ => return,
        };
        if self.chat.legends.metatron_arrived != Some((owner, zone)) {
            return;
        }
        let (_, [x, y, z]) = astralia_core::profile::current().arena.zones[usize::from(zone - 1)];
        let Some(position) = self.position() else {
            return;
        };
        let space_arrived = zone == 4
            && (position.x - arena_stage_arrival().x).abs() < 80.
            && (position.y - arena_stage_arrival().y).abs() < 30.
            && (position.z - arena_stage_arrival().z).abs() < 80.;
        if !space_arrived && ((position.x - x).abs() >= 100. || (position.z - z).abs() >= 100.) {
            return;
        }
        let key = hash(METATRON_LAW_STATES[usize::from(zone - 1)]);
        let current = self
            .chat
            .legends
            .globals
            .get(&(owner, key))
            .copied()
            .unwrap_or_default();
        let Some((_, _, started, initialized)) = self
            .chat
            .legends
            .metatron_zone_start
            .filter(|&(entity, stage, _, _)| entity == owner && stage == zone)
        else {
            self.chat.legends.metatron_zone_start = Some((owner, zone, now, false));
            if zone != 2 && current < 1. {
                self.chat.legends.globals.insert((owner, key), 1.);
                out.push(Event::MonsterGlobalSynced {
                    entity: owner,
                    key,
                    value: 1.,
                });
            }
            return;
        };
        if !initialized && zone == 2 && current < 1. && now.saturating_duration_since(started).as_secs_f32() >= 2.0
        {
            self.chat.legends.globals.insert((owner, key), 1.);
            out.push(Event::MonsterGlobalSynced {
                entity: owner,
                key,
                value: 1.,
            });
        }
        if initialized {
            if zone == 2
                && self.chat.legends.metatron_death_wave_requested
                && self.chat.legends.metatron_next_trial.is_none()
                && self
                    .chat
                    .legends
                    .metatron_death_next_spawn
                    .is_none_or(|next| now >= next)
            {
                let live = self
                    .chat
                    .legends
                    .metatron_death_children
                    .as_ref()
                    .map_or(0, |children| {
                        children
                            .iter()
                            .filter(|id| self.chat.spawned.iter().any(|monster| monster.entity_id == **id))
                            .count()
                    });
                if live < 9 {
                    let slot = self.chat.legends.metatron_death_spawn_count;
                    if let Some(child) = self.summon_metatron_death_underling(owner, Vec3 { x, y, z }, slot, out) {
                        self.chat.legends.metatron_death_spawn_count = slot.wrapping_add(1);
                        self.chat.legends.metatron_death_next_spawn =
                            Some(now + std::time::Duration::from_millis(2_500));
                        self.chat
                            .legends
                            .metatron_death_children
                            .get_or_insert_with(Vec::new)
                            .push(child);
                    }
                }
            }
            return;
        }
        if current < 2.
            && now.saturating_duration_since(started).as_secs_f32() < delay
            && !(zone == 2 && self.chat.legends.metatron_death_wave_requested)
        {
            return;
        }
        self.chat.legends.metatron_zone_start = Some((owner, zone, started, true));
        if current < 2. {
            self.chat.legends.globals.insert((owner, key), 2.);
            out.push(Event::MonsterGlobalSynced {
                entity: owner,
                key,
                value: 2.,
            });
        }
        if zone == 4 {
            out.push(Event::ArenaSpaceStageReady { entity: owner });
        } else if let Some(gadget) = gadget
            && !self
                .chat
                .legends
                .native_gadgets
                .values()
                .any(|entry| entry.owner == owner && entry.gadget == gadget)
            && let Some(event) = self.spawn_owned_native_gadget(
                owner,
                gadget,
                Vec3 { x, y, z },
                crate::settings::current().spawn.rotation(),
                None,
            )
        {
            out.push(event);
        }
    }

    pub fn is_metatron_space_stage(&self) -> bool {
        self.scene_id() == astralia_core::profile::current().arena.scene
            && self.chat.legends.metatron_arrived.is_some_and(|(_, zone)| zone == 4)
    }

    pub(crate) fn schedule_metatron_next_trial(&mut self, owner: u32, next: u8, now: std::time::Instant) {
        if self.chat.legends.metatron_next_trial.is_none() {
            if matches!(next, 2 | 3 | 4) {
                self.set_metatron_global(owner, "_MONSTER_METATRON_S01_LAWS_CLEAR_FINISHED_", 1.);
                self.chat.legends.metatron_next_trial =
                    Some((owner, next, now + std::time::Duration::from_secs(12)));
            } else {
                self.chat.legends.metatron_next_trial =
                    Some((owner, next, now + std::time::Duration::from_secs(4)));
            }
        }
    }

    pub(super) fn complete_metatron_death(&mut self, owner: u32, now: std::time::Instant) {
        if self.chat.legends.metatron_next_trial.is_none() {
            self.chat.legends.metatron_death_wave_requested = false;
            self.chat.legends.metatron_death_next_spawn = None;
            self.chat.legends.metatron_death_heal_at = Some(now);
            self.set_metatron_global(owner, "_MONSTER_METATRON_S01_LAWS_DEATH_STATE_", 0.);
            let buff_gadgets: Vec<_> = self
                .chat
                .legends
                .native_gadgets
                .iter()
                .filter_map(|(&id, entry)| {
                    (entry.owner == owner && entry.gadget == runtime_rules().metatron_s01_revive_buff)
                        .then_some(id)
                })
                .collect();
            for id in buff_gadgets {
                self.chat.legends.native_gadgets.remove(&id);
                if let Some(handle) = self.entities.handle_by_id(id) {
                    self.entities.remove(handle);
                }
                let wire = (4 << 27) | id;
                self.chat
                    .legends
                    .gadget_abilities
                    .retain(|(entity, _), _| *entity != wire);
                self.chat
                    .legends
                    .pending_native_events
                    .push(Event::MonsterGadgetRemoved { entity: id });
            }
            if let Some(children) = self.chat.legends.metatron_death_children.take() {
                let removed: Vec<_> = children
                    .into_iter()
                    .filter(|id| self.chat.spawned.iter().any(|row| row.entity_id == *id))
                    .collect();
                for &id in &removed {
                    self.chat.health.remove(&id);
                    if let Some(handle) = self.entities.handle_by_id(id) {
                        self.entities.remove(handle);
                    }
                }
                if !removed.is_empty() {
                    self.chat.spawned.retain(|row| !removed.contains(&row.entity_id));
                    self.chat.legends.pending_native_events.push(Event::ChatReply {
                        inventory_changed: false,
                        roster_changed: false,
                        messages: Vec::new(),
                        monsters: Vec::new(),
                        gadgets: Vec::new(),
                        removed,
                        killed: true,
                    });
                }
            }
            self.schedule_metatron_next_trial(owner, 3, now);
        }
    }

    pub(super) fn metatron_death_succeeded(&self, owner: u32) -> bool {
        self.chat
            .legends
            .metatron_next_trial
            .is_some_and(|(entity, next, _)| entity == owner && next == 3)
    }

    pub fn next_metatron_death_hp_effect(
        &mut self,
        now: std::time::Instant,
    ) -> Option<crate::world::MetatronDeathHpEffect> {
        let (_, 2, entered, _) = self.chat.legends.metatron_zone_start? else {
            return None;
        };
        let state = &mut self.chat.legends;
        if state.metatron_death_heal_at.is_some_and(|deadline| now >= deadline) {
            state.metatron_death_heal_at = None;
            state.metatron_death_hit_step = 2;
            return Some(crate::world::MetatronDeathHpEffect::Heal);
        }
        let &(elapsed, ratio) = runtime_rules().death_steps.get(state.metatron_death_hit_step)?;
        if now.saturating_duration_since(entered).as_millis() < u128::from(elapsed) {
            return None;
        }
        state.metatron_death_hit_step += 1;
        Some(crate::world::MetatronDeathHpEffect::Hit(ratio))
    }

    fn native_metatron_teleport(&mut self, entity: u32, name: u32, local: u32) -> Option<Event> {
        use astralia_protocol::resource::legend_actions::{NativeServerAction, catalog};
        let rip_space = name == hash("Monster_Metatron_S01_RipSpace");
        let stage_control = name == hash("Monster_Metatron_S01_StageControl");
        let combat_settings = [
            "Monster_Metatron_S01_Stage2_Life_CombatSettings",
            "Monster_Metatron_S01_Stage2_Death_CombatSettings",
            "Monster_Metatron_S01_Stage2_Eon_CombatSettings",
            "Monster_Metatron_S01_Stage2_Eonothem_CombatSettings",
        ]
        .iter()
        .any(|ability| name == hash(ability));
        if !rip_space && !stage_control && !combat_settings {
            return None;
        }
        let cfg = runtime_rules();
        let mapped = if rip_space && local == cfg.stage_redirect[0] {
            cfg.stage_redirect[1]
        } else if stage_control && cfg.stage_calls.contains(&local) {
            local.checked_add(cfg.stage_offset)?
        } else {
            local
        };
        let candidates = if mapped == local {
            [Some(local), None]
        } else {
            [Some(local), Some(mapped)]
        };
        candidates
            .into_iter()
            .flatten()
            .find_map(|local| match catalog().server_action(name, local)? {
                NativeServerAction::MetatronTeleport(1) if !stage_control => None,
                NativeServerAction::MetatronTeleport(transmit)
                    if transmit == 1
                        || self
                            .chat
                            .legends
                            .metatron_next_trial
                            .is_some_and(|(owner, next, _)| owner == entity && next == transmit) =>
                {
                    self.metatron_stage_teleport(entity, transmit)
                }
                _ => None,
            })
    }

    fn note_metatron_death_wave(&mut self, entity: u32, ability: u32, local: u32) -> bool {
        if self.chat.quest_encounter != Some((runtime_rules().opening_battle, entity))
            || !self
                .chat
                .legends
                .metatron_trial
                .is_some_and(|(owner, zone, _)| owner == entity && zone == 2)
            || ability != hash("Monster_Metatron_S01_Stage2_Death_CombatSettings")
        {
            return false;
        }
        let Some(route) = astralia_protocol::resource::legend_actions::catalog().route(ability, local) else {
            return false;
        };
        match route.definition["sourceName"].as_str() {
            Some("SpawnMonsters") => {
                if self.chat.legends.metatron_death_children.is_none() {
                    self.chat.legends.metatron_death_wave_requested = true;
                }
            }
            Some("EndMonsterSpawn") => {
                if self.chat.legends.metatron_next_trial.is_some() {
                    self.chat.legends.metatron_death_wave_requested = false;
                }
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn stop_metatron_s03(&mut self) {
        self.metatron_wave(false);
        self.reset_metatron_s03();
    }

    pub(crate) fn reset_metatron_s03(&mut self) {
        if let Some((_, boss)) = self
            .chat
            .quest_encounter
            .filter(|(q, _)| *q == runtime_rules().final_battle)
        {
            self.chat
                .legends
                .pending_native_events
                .retain(|event| !matches!(event, Event::MonsterGlobalSynced { entity, .. } if *entity == boss));
            self.chat.legends.globals.retain(|(entity, _), _| *entity != boss);
        }
        self.chat.legends.metatron_s03_spawn_active = false;
        self.chat.legends.metatron_s03_children.clear();
        self.chat.legends.metatron_s03_next_spawn = None;
        self.chat.legends.metatron_s03_spawn_count = 0;
        self.chat.legends.metatron_s03_progress = 0;
        self.set_metatron_buff(false, std::time::Instant::now());
        self.chat.legends.metatron_seal = 0;
        self.chat.legends.confinement = Default::default();
        self.chat.legends.metatron_action_times.clear();
        self.chat.legends.metatron_s03_source_order = None;
        self.chat.legends.metatron_s03_stage = None;
        self.chat.legends.metatron_s03_barrier = None;
    }

    fn set_metatron_buff(&mut self, enabled: bool, now: std::time::Instant) {
        if enabled == self.chat.legends.metatron_buff_due.is_some() {
            return;
        }
        let Some((interval, _, _, ratio)) = Self::metatron_buff() else {
            return;
        };
        self.chat.legends.metatron_buff_due = enabled.then_some(now + interval);
        self.stamina
            .set_encounter_cost_ratio(if enabled { ratio } else { 0. }, now);
    }

    fn metatron_buff() -> Option<(std::time::Duration, f32, f32, f64)> {
        let ability = astralia_protocol::resource::legend_actions::catalog()
            .abilities
            .get("Monster_Metatron_S03_Team_Constrain")?;
        let mods = &ability["modifiers"];
        let buff = &mods["UNIQUE_Monster_Metatron_S03_Buff"];
        let seconds = buff["thinkInterval"].as_f64()?;
        let actions = buff["onThinkInterval"].as_array()?;
        let heal = actions.iter().find(|a| a["$type"] == "HealHP")?["amountByTargetMaxHPRatio"].as_f64()?;
        let energy = actions.iter().find(|a| a["$type"] == "ReviveElemEnergy")?["value"].as_f64()?;
        let cost = mods["UNIQUE_Monster_Metatron_S03_Buff_ReduceStamina"]["properties"]["Actor_CostStaminaRatio"]
            .as_f64()?;
        if !(seconds > 0. && seconds <= 3600. && (0. ..=1.).contains(&heal) && energy > 0.) {
            return None;
        }
        Some((
            std::time::Duration::from_secs_f64(seconds),
            heal as f32,
            energy as f32,
            cost,
        ))
    }

    pub(crate) fn metatron_party_recovery(&mut self, now: std::time::Instant) -> Option<(f32, f32)> {
        let due = self.chat.legends.metatron_buff_due?;
        if self.scene_id() != astralia_core::profile::current().arena.scene
            || !matches!(
                self.chat
                    .quest_encounter
                    .filter(|(q, _)| *q == runtime_rules().final_battle),
                Some((_, _))
            )
        {
            self.set_metatron_buff(false, now);
            return None;
        }
        if now < due {
            return None;
        }
        let (interval, hp, energy, _) = Self::metatron_buff()?;
        self.chat.legends.metatron_buff_due = Some(now + interval);
        matches!(self.chat.legends.metatron_seal, 0 | 5).then_some((hp, energy))
    }

    pub(crate) fn metatron_party_loss(
        &mut self,
        wire: u32,
        instance: u32,
        local: u32,
        now: std::time::Instant,
    ) -> Option<(bool, f32, f32, bool)> {
        use astralia_protocol::canonical as cn;
        let (_, boss) = self
            .chat
            .quest_encounter
            .filter(|(q, _)| *q == runtime_rules().final_battle)?;
        if self.scene_id() != astralia_core::profile::current().arena.scene || self.chat.godmode {
            return None;
        }
        let source = astralia_protocol::resource::legend_actions::catalog();
        let name = if wire == cn::LOCAL_TEAM_ENTITY && instance == cn::native_abilities::METATRON_CONSTRAIN_ID {
            "Monster_Metatron_S03_Team_Constrain"
        } else {
            let gadget = self.native_owned_gadget(wire)?;
            if gadget.owner != boss || gadget.expires.is_some_and(|expires| expires <= now) {
                return None;
            }
            let bound = self.chat.legends.gadget_abilities.get(&(wire, instance)).copied();
            let abilities =
                source.gadgets.get(&gadget.gadget.to_string())?["definition"]["abilities"].as_array()?;
            abilities.iter().find_map(|a| {
                let name = a["abilityName"].as_str()?;
                (name.starts_with("Metatron_S03_")
                    && (bound == Some(hash(name)) || (bound.is_none() && abilities.len() == 1 && instance != 0)))
                    .then_some(name)
            })?
        };
        let sorted = source.route(hash(name), local);
        let original = source.source_route(name, local);
        let route = match self.chat.legends.metatron_s03_source_order {
            Some(true) => original,
            Some(false) => sorted,
            None => sorted.or(original),
        }?;
        let action = &route.definition;
        if action["$type"] != "LoseHP" {
            return None;
        }
        let whole_party = match action["target"].as_str()? {
            "AllPlayerAvatars" => true,
            "CurLocalAvatar" => false,
            _ => return None,
        };
        if wire == cn::LOCAL_TEAM_ENTITY {
            let seal = self.chat.legends.metatron_seal;
            if !whole_party && (!matches!(seal, 1 | 2) || self.roster.selected != runtime_rules().companion) {
                return None;
            }
            if whole_party
                && (!matches!(seal, 1..=4)
                    || self
                        .roster
                        .team
                        .into_iter()
                        .filter(|&v| v != 0 && !self.avatar_is_defeated(v))
                        .count()
                        != 1)
            {
                return None;
            }
        }
        if let Some(predicates) = action["predicates"].as_array() {
            for pred in predicates {
                let key = pred["key"].as_str()?;
                if key == "_TEMP_FLAG01_" {
                    if self.metatron_shielded(now) {
                        return None;
                    }
                    continue;
                }
                let value = self.chat.legends.globals.get(&(boss, hash(key))).copied().unwrap_or(0.);
                let expected = pred["value"].as_f64().unwrap_or_default() as f32;
                if !match pred["compareType"].as_str() {
                    Some("MoreThan") => value > expected,
                    None | Some("NoneOrEqual" | "Equal") => value == expected,
                    _ => false,
                } {
                    return None;
                }
            }
        }
        let current = action["amountByTargetCurrentHPRatio"].as_f64().unwrap_or_default() as f32;
        let maximum = action["amountByTargetMaxHPRatio"].as_f64().unwrap_or_default() as f32;
        if !(current + maximum > 0. && current + maximum <= 1.) {
            return None;
        }
        let modifier = route.pointer.split('/').nth(2)?;
        let interval = source.abilities.get(name)?["modifiers"][modifier]["thinkInterval"].as_f64();
        let key = (wire, instance, route.local_id);
        let times = &mut self.chat.legends.metatron_action_times;
        if let Some(last) = times.get(&key) {
            if let Some(seconds) = interval {
                if now.saturating_duration_since(*last).as_secs_f64() < seconds {
                    return None;
                }
            } else if wire != cn::LOCAL_TEAM_ENTITY {
                return None;
            }
        }
        times.insert(key, now);
        Some((
            whole_party,
            current,
            maximum,
            action["lethal"].as_bool().unwrap_or(false),
        ))
    }

    fn metatron_wave(&mut self, start: bool) {
        if start {
            if self.chat.legends.metatron_s03_stage != Some(3)
                || self.chat.legends.metatron_s03_progress >= Self::metatron_progress_goal()
                || self.chat.legends.metatron_s03_spawn_active
            {
                return;
            }
            self.chat.legends.metatron_s03_spawn_active = true;
            self.chat.legends.metatron_s03_next_spawn = Some(std::time::Instant::now());
        } else {
            self.chat.legends.metatron_s03_spawn_active = false;
            self.chat.legends.metatron_s03_next_spawn = None;
            self.despawn_metatron_s03_children();
        }
    }

    fn metatron_progress_goal() -> u32 {
        use std::sync::OnceLock;
        static GOAL: OnceLock<u32> = OnceLock::new();
        *GOAL.get_or_init(|| {
            astralia_protocol::resource::legend_actions::catalog()
                .abilities
                .get("Monster_Metatron_S03_StageControl")
                .and_then(|stage| stage["abilityMixins"].as_array())
                .and_then(|mixins| {
                    mixins
                        .iter()
                        .find(|m| m["globalValueKey"] == "SGV_MONSTER_METATRON_STAGE03_PROGRESS")
                })
                .and_then(|m| m["valueSteps"][1].as_f64())
                .filter(|v| *v > 0. && *v < 100.)
                .map_or(40, |v| v.ceil() as u32)
        })
    }

    pub(super) fn metatron_shielded(&self, now: std::time::Instant) -> bool {
        self.scene_id() == astralia_core::profile::current().arena.scene
            && matches!(
                self.chat
                    .quest_encounter
                    .filter(|(q, _)| *q == runtime_rules().final_battle),
                Some((_, _))
            )
            && self
                .chat
                .legends
                .metatron_s03_barrier
                .is_some_and(|deadline| now < deadline)
    }

    fn despawn_metatron_s03_children(&mut self) {
        let children = std::mem::take(&mut self.chat.legends.metatron_s03_children);
        let removed: Vec<_> = children
            .into_iter()
            .filter(|id| self.chat.spawned.iter().any(|row| row.entity_id == *id))
            .collect();
        for &id in &removed {
            self.chat.health.remove(&id);
            if let Some(handle) = self.entities.handle_by_id(id) {
                self.entities.remove(handle);
            }
        }
        if !removed.is_empty() {
            self.chat.spawned.retain(|row| !removed.contains(&row.entity_id));
            self.chat.legends.pending_native_events.push(Event::ChatReply {
                inventory_changed: false,
                roster_changed: false,
                messages: Vec::new(),
                monsters: Vec::new(),
                gadgets: Vec::new(),
                removed,
                killed: true,
            });
        }
    }

    fn finish_metatron_s03(&mut self, entity: u32, end_report: bool) -> Option<Event> {
        if self.chat.quest_encounter != Some((runtime_rules().final_battle, entity))
            || self.chat.legends.metatron_s03_progress < Self::metatron_progress_goal()
            || self.chat.legends.metatron_s03_stage != Some(6)
            || self.chat.legends.globals.get(&(entity, hash("_TEMP_FLAG02_"))) != Some(&1.)
        {
            return None;
        }
        let state = &mut self.chat.legends.confinement;
        state.combat_end_reported |= end_report;
        if !state.final_shield_cast || !state.combat_end_reported {
            return None;
        }
        self.spawned_monster_hp(entity)?;
        self.dismiss_quest_encounter(runtime_rules().final_battle);
        Some(Event::QuestEncounterCompleted {
            quest: runtime_rules().final_battle,
            entity,
        })
    }

    pub(super) fn handle_metatron_s03_action(
        &mut self,
        entity: u32,
        ability: u32,
        local: u32,
    ) -> (bool, Option<Event>) {
        if self.chat.quest_encounter != Some((runtime_rules().final_battle, entity))
            || ability != hash("Monster_Metatron_S03_StageControl")
        {
            return (false, None);
        }
        let catalog = astralia_protocol::resource::legend_actions::catalog();
        let sorted = catalog.route(ability, local);
        let original = catalog.source_route("Monster_Metatron_S03_StageControl", local);
        if self.chat.legends.metatron_s03_source_order.is_none() {
            for (uses_source, candidate, other) in [(true, original, sorted), (false, sorted, original)] {
                if other.is_none()
                    && candidate.is_some_and(|r| {
                        r.definition["sourceName"] == "ChangeStage" && r.definition["param1"].as_f64() == Some(7.)
                    })
                {
                    self.chat.legends.metatron_s03_source_order = Some(uses_source);
                }
            }
        }
        let route = match self.chat.legends.metatron_s03_source_order {
            Some(true) => original,
            Some(false) => sorted,
            None => {
                let spawn = self
                    .chat
                    .legends
                    .globals
                    .get(&(entity, hash("_MONSTER_METATRON_S03_SPAWNMONSTER_STATE_")));
                if let (Some(a), Some(b), Some(&v)) = (original, sorted, spawn)
                    && a.definition["sourceName"] != b.definition["sourceName"]
                    && matches!(
                        a.definition["sourceName"].as_str(),
                        Some("SpawnMonsters" | "EndMonsterSpawn")
                    )
                {
                    self.metatron_wave(v == 1.);
                    return (true, None);
                }
                sorted.or(original)
            }
        };
        let Some(route) = route else {
            return (false, None);
        };
        let source = route.definition["sourceName"].as_str();
        let param = route.definition["param1"].as_f64();
        match (source, param) {
            (Some("ChangeStage"), Some(v)) if (v - 7.0).abs() < 0.01 => {
                self.set_metatron_buff(true, std::time::Instant::now());
                (true, None)
            }
            (Some("SpawnMonsters"), Some(v)) if (v - 4.0).abs() < 0.01 => {
                if self.chat.legends.metatron_s03_stage == Some(2)
                    && self.chat.legends.metatron_s03_source_order.is_some()
                    && route.definition["predicates"].as_array().is_some_and(|predicates| {
                        predicates
                            .iter()
                            .any(|p| p["key"] == metatron_s03::STAGE && p["value"].as_f64() == Some(3.))
                    })
                {
                    self.metatron_stage(entity, 3, false);
                }
                self.metatron_wave(true);
                (true, None)
            }
            (Some("EndMonsterSpawn"), Some(v)) if (v - 4.0).abs() < 0.01 => {
                self.metatron_wave(false);
                (true, None)
            }
            (Some("ChangeStage"), Some(v)) if (v - 9.0).abs() < 0.01 => {
                (true, self.finish_metatron_s03(entity, true))
            }
            _ => (false, None),
        }
    }

    pub(crate) fn on_metatron_s03_underling_killed(&mut self, child: u32) {
        let Some((_, owner)) = self
            .chat
            .quest_encounter
            .filter(|(q, _)| *q == runtime_rules().final_battle)
        else {
            return;
        };
        let Some(pos) = self
            .chat
            .legends
            .metatron_s03_children
            .iter()
            .position(|id| *id == child)
        else {
            return;
        };
        self.chat.legends.metatron_s03_children.swap_remove(pos);
        let old = self.chat.legends.metatron_s03_progress;
        let next = old.saturating_add(4).min(Self::metatron_progress_goal());
        if next > old {
            self.chat.legends.metatron_s03_progress = next;
            let key = hash(metatron_s03::PROGRESS);
            for step in (old + 1)..=next {
                self.chat.legends.globals.insert((owner, key), step as f32);
                self.chat
                    .legends
                    .pending_native_events
                    .push(Event::MonsterGlobalSynced {
                        entity: owner,
                        key,
                        value: step as f32,
                    });
            }
            self.sync_wave_charge(owner, next);
            if next >= Self::metatron_progress_goal() {
                self.chat.legends.metatron_s03_spawn_active = false;
                self.chat.legends.metatron_s03_next_spawn = None;
            }
        }
    }

    pub(super) fn tick_metatron_s03(&mut self, now: std::time::Instant, out: &mut Vec<Event>) {
        let Some((_, owner)) = self
            .chat
            .quest_encounter
            .filter(|(q, _)| *q == runtime_rules().final_battle)
        else {
            if self.chat.legends.metatron_s03_spawn_active || !self.chat.legends.metatron_s03_children.is_empty() {
                self.chat.legends.metatron_s03_spawn_active = false;
                self.chat.legends.metatron_s03_next_spawn = None;
                self.despawn_metatron_s03_children();
                out.append(&mut self.chat.legends.pending_native_events);
            }
            return;
        };
        if self.scene_id() != astralia_core::profile::current().arena.scene {
            return;
        }
        self.tick_metatron_seal(owner, now, out);
        if self.chat.legends.metatron_s03_progress >= Self::metatron_progress_goal()
            && self.chat.legends.metatron_s03_stage == Some(3)
        {
            self.metatron_stage(owner, 4, true);
        }
        self.chat
            .legends
            .metatron_s03_children
            .retain(|id| self.chat.spawned.iter().any(|row| row.entity_id == *id));
        if self.chat.legends.metatron_s03_spawn_active
            && self.chat.legends.metatron_s03_progress < Self::metatron_progress_goal()
            && self.chat.legends.metatron_s03_children.len() < 4
            && self.chat.legends.metatron_s03_next_spawn.is_none_or(|next| now >= next)
        {
            let Some(center) = astralia_protocol::canonical::quests::metatron_stage_center() else {
                return;
            };
            let slot = self.chat.legends.metatron_s03_spawn_count;
            if let Some(child) = self.summon_metatron_s03_underling(owner, center, slot, out) {
                self.chat.legends.metatron_s03_spawn_count = slot.wrapping_add(1);
                self.chat.legends.metatron_s03_next_spawn = Some(now + std::time::Duration::from_millis(1_800));
                self.chat.legends.metatron_s03_children.push(child);
            }
        }
    }

    pub fn monster_move(&mut self, entity: u32, position: Option<Vec3>, rotation: Option<Vec3>, sequence: u32) {
        let Some(index) = self.chat.spawned.iter().position(|m| m.entity_id == entity) else {
            return;
        };
        if position.is_some_and(|v| !v.within_bounds(MAX_TRANSFORM_COMPONENT))
            || rotation.is_some_and(|v| !v.within_bounds(MAX_TRANSFORM_COMPONENT))
        {
            return;
        }
        if let Some((owner, zone @ 1..=5, _)) = self.chat.legends.metatron_trial
            && owner == entity
            && let Some(position) = position
        {
            let (_, [x, y, z]) = astralia_core::profile::current().arena.zones[usize::from(zone - 1)];
            if zone == 3
                && self.chat.legends.metatron_arrived == Some((entity, zone))
                && ((position.x - x).hypot(position.z - z) > 47. || (position.y - y).abs() > 35.)
            {
                let now = std::time::Instant::now();
                if self.chat.legends.metatron_eon_recenter_at.is_none_or(|at| now >= at) {
                    let [x, y, z] = astralia_core::profile::current().arena.blink[2];
                    let position = Vec3 { x, y, z };
                    let rotation = Vec3 { x: 0., y: 180., z: 0. };
                    if let Some(handle) = self.entities.handle_by_id(entity) {
                        self.entities.move_to(handle, position, rotation);
                    }
                    self.chat.spawned[index].position = position;
                    self.chat.legends.metatron_eon_recenter_at = Some(now + std::time::Duration::from_secs(1));
                    self.chat
                        .legends
                        .pending_native_events
                        .push(Event::ArenaTrialBossPosition {
                            entity,
                            stage: 3,
                            position,
                            rotation,
                        });
                }
                return;
            }
            if (position.x - x).abs() > 100. || (position.z - z).abs() > 100. || (position.y - y).abs() > 100. {
                return;
            }
        }
        let state = &mut self.chat.legends;
        state
            .motion_sequences
            .retain(|id, _| self.chat.spawned.iter().any(|m| m.entity_id == *id));
        state
            .born_positions
            .retain(|id, _| self.chat.spawned.iter().any(|m| m.entity_id == *id));
        if let Some(previous) = state.motion_sequences.get(&entity) {
            let delta = sequence.wrapping_sub(*previous);
            if delta == 0 || delta > i32::MAX as u32 {
                return;
            }
        }
        let monster = &mut self.chat.spawned[index];
        if identity(monster.monster_id).is_some() {
            state.born_positions.entry(entity).or_insert(monster.position);
        }
        if let Some(position) = position {
            monster.position = position;
        }
        if let Some(handle) = self.entities.handle_by_id(entity) {
            let rotation =
                rotation
                    .or_else(|| self.entities.rotation(handle))
                    .unwrap_or(Vec3 { x: 0., y: 0., z: 0. });
            self.entities.move_to(handle, monster.position, rotation);
        }
        state.motion_sequences.insert(entity, sequence);
    }
    pub fn monster_ability(&mut self, entity: u32, ability: u32, name_hash: u32) {
        if ability != 0 {
            let catalog = astralia_protocol::resource::legend_actions::catalog();
            if self.chat.spawned.iter().any(|m| {
                m.entity_id == entity
                    && identity(m.monster_id).is_none()
                    && catalog.accepts(m.monster_id, name_hash)
            }) {
                self.chat
                    .legends
                    .native_abilities
                    .retain(|(id, _), _| self.chat.spawned.iter().any(|m| m.entity_id == *id));
                if self
                    .chat
                    .legends
                    .native_abilities
                    .keys()
                    .filter(|(id, _)| *id == entity)
                    .count()
                    < catalog.abilities.len()
                    || self.chat.legends.native_abilities.contains_key(&(entity, ability))
                {
                    self.chat.legends.native_abilities.insert((entity, ability), name_hash);
                }
                return;
            }
        }

        if ability == 0
            || !self
                .chat
                .spawned
                .iter()
                .any(|m| m.entity_id == entity && identity(m.monster_id).is_some())
        {
            return;
        }
        let state = &mut self.chat.legends;
        state
            .general_abilities
            .retain(|id, _| self.chat.spawned.iter().any(|m| m.entity_id == *id));
        state
            .reset_abilities
            .retain(|id, _| self.chat.spawned.iter().any(|m| m.entity_id == *id));
        if name_hash == hash("Monster_Volkodlak_Normal_02_General") {
            state.general_abilities.insert(entity, ability);
        }
        if name_hash == hash("Monster_Volkodlak_Normal_02_ResetBattle") {
            state.reset_abilities.insert(entity, ability);
        }
    }
    pub fn monster_charge_ui_update(&self, entity: u32, key: u32, value: f32) -> Option<Event> {
        if self.stygian.boss_entity == Some(entity)
            && (key == hash("_CHIMERA_STARLUTRA_CHARGEBAR_") || key == hash("_CHARGEBAR_VALUE"))
        {
            return None;
        }
        if !value.is_finite()
            || value.abs() > MAX_TRANSFORM_COMPONENT
            || self.chat.legends.globals.get(&(entity, key)) == Some(&value)
            || !self.chat.spawned.iter().any(|m| {
                m.entity_id == entity
                    && (runtime_rules().chimera_starlutra_01..=runtime_rules().chimera_starlutra_01_last)
                        .contains(&m.monster_id)
            })
            || ![
                "_CHIMERA_STARLUTRA_CHARGEBAR_",
                "_CHARGEBAR_VALUE",
                "_CHARGEBAR_NORMAL_MAX_",
                "_CHARGEBAR_UPSET_MAX_",
                "_ANGRY_DURATION",
            ]
            .iter()
            .any(|name| hash(name) == key)
        {
            return None;
        }
        Some(Event::MonsterGlobalSynced { entity, key, value })
    }
    pub fn monster_global(&mut self, entity: u32, key: u32, value: f32) {
        if !value.is_finite() {
            return;
        }
        if self.stygian.boss_entity == Some(entity) && key == hash("LeyLineChallenge_MonsterLevelHigh") {
            return;
        }
        if self.chat.quest_encounter == Some((runtime_rules().final_battle, entity)) {
            if key == hash("SGV_MONSTER_METATRON_STAGE03_PROGRESS") {
                return;
            }
            if key == hash("_MONSTER_METATRON_S03_COMBAT_END_") {
                if value == 1.
                    && self.chat.legends.metatron_s03_stage == Some(6)
                    && let Some(event) = self.finish_metatron_s03(entity, true)
                {
                    self.chat.legends.pending_native_events.push(event);
                }
                return;
            }
            if key == hash("_MONSTER_METATRON_S03_START_") {
                if matches!(value, 0. | 1.) {
                    self.set_metatron_buff(value == 1., std::time::Instant::now());
                }
                return;
            }
            if key == hash(metatron_s03::SEAL) {
                if (0. ..=5.).contains(&value) && value.fract() == 0. {
                    self.observe_metatron_seal(entity, value as u8, std::time::Instant::now());
                }
                return;
            }
            if key == hash(metatron_s03::CUTSCENE) {
                if value == 1. {
                    self.start_metatron_cutscene(entity, std::time::Instant::now());
                }
                return;
            }
            if key == hash(metatron_s03::STAGE) {
                if value.fract() != 0. || !(0. ..=6.).contains(&value) {
                    return;
                }
                self.metatron_stage(entity, value as u8, false);
                return;
            }
            if key == hash("_MONSTER_METATRON_S03_SPAWNMONSTER_STATE_") {
                if value != 0. && value != 1. {
                    return;
                }
                self.metatron_wave(value == 1.);
            }
            if key == hash("_TEMP_FLAG01_") {
                if value == 0. {
                    self.chat.legends.metatron_s03_barrier = None;
                } else if value == 1.
                    && !self.metatron_shielded(std::time::Instant::now())
                    && let Some(duration) = astralia_protocol::resource::legend_actions::catalog()
                        .abilities
                        .get("Metatron_S03_Barrier")
                        .and_then(|a| a["modifiers"]["Metatron_S03_Barrier_Shield"]["duration"].as_f64())
                        .filter(|d| *d > 0. && *d <= 3600.)
                {
                    self.chat.legends.metatron_s03_barrier =
                        std::time::Instant::now().checked_add(std::time::Duration::from_secs_f64(duration));
                }
                return;
            }
        }
        if self.chat.quest_encounter == Some((runtime_rules().opening_battle, entity))
            && let Some((owner, 5, _)) = self.chat.legends.metatron_trial
            && owner == entity
            && self.chat.legends.metatron_arrived == Some((entity, 5))
        {
            let expected = if key == hash("_MONSTER_METATRON_S01_STAGE_") {
                if value == 2. {
                    self.chat.legends.metatron_stage2_weak_at = None;
                }
                self.chat.legends.metatron_stage2_weak_at.is_none().then_some(2.)
            } else if key == hash("_MONSTER_METATRON_S01_LAWS_STATE_")
                || METATRON_LAW_STATES.iter().any(|name| hash(name) == key)
            {
                Some(0.)
            } else {
                None
            };
            if let Some(expected) = expected
                && value != expected
            {
                self.chat
                    .legends
                    .pending_native_events
                    .push(Event::MonsterGlobalSynced {
                        entity,
                        key,
                        value: expected,
                    });
                return;
            }
        }
        if self.chat.quest_encounter == Some((runtime_rules().opening_battle, entity))
            && let Some((owner, zone @ 1..=4, _)) = self.chat.legends.metatron_trial
            && owner == entity
            && self.chat.legends.metatron_arrived == Some((entity, zone))
        {
            let cleared = self.chat.legends.metatron_next_trial.is_some();
            let phase_key = key == hash("_MONSTER_METATRON_S01_LAWS_STATE_")
                || key == hash("_MONSTER_METATRON_S01_TRANSFORM_STATE_");
            let expected = if zone == 3 && key == hash("_MONSTER_METATRON_S01_STAGE_") {
                Some(1.)
            } else if zone == 3
                && !cleared
                && [
                    "_MONSTER_METATRON_S01_RANDOMATK_STATE_",
                    "_MONSTER_METATRON_S01_LAWS_CLEAR_FINISHED_",
                    "_MONSTER_METATRON_S01_EFFECT_STATE_",
                ]
                .iter()
                .any(|name| hash(name) == key)
            {
                Some(0.)
            } else if phase_key && (!cleared || zone == 3) {
                Some(f32::from(zone))
            } else {
                METATRON_LAW_STATES
                    .iter()
                    .position(|name| hash(name) == key)
                    .filter(|&index| cleared || index != usize::from(zone - 1))
                    .map(|_| 0.)
            };
            if let Some(expected) = expected
                && value != expected
            {
                self.chat
                    .legends
                    .pending_native_events
                    .push(Event::MonsterGlobalSynced {
                        entity,
                        key,
                        value: expected,
                    });
                return;
            }
        }
        if value.abs() > MAX_TRANSFORM_COMPONENT {
            let Some(monster) = self.chat.spawned.iter().find(|monster| monster.entity_id == entity) else {
                return;
            };
            if !(0.0..=monster.stats[0] * 6.0).contains(&value)
                || !astralia_protocol::resource::legend_actions::catalog().accepts_scalar(monster.monster_id, key)
            {
                return;
            }
        }
        if let Some((owner, resource)) = self
            .native_owned_gadget(entity)
            .map(|gadget| (gadget.owner, gadget.gadget))
        {
            if self.scene_id == runtime_rules().mare_scene
                && self.mare_actor(owner).is_some()
                && ((resource == runtime_rules().watcher_ground_wave && key == hash("_GROUND_WAVE_FROZEN_"))
                    || (resource == runtime_rules().watcher_tracking_bullet
                        && key == hash("_TRACKING_BULLET_FROZEN_")))
            {
                let state = &mut self.chat.legends;
                if state.globals.insert((entity, key), value) != Some(value) {
                    let gadget = if entity >> 27 == 4 {
                        state.native_gadgets.get_mut(&(entity & 0x07ff_ffff))
                    } else {
                        state.client_gadgets.get_mut(&entity)
                    };
                    if let Some(g) = gadget {
                        g.expires = Self::mare_projectile_duration(resource, value == 1.)
                            .map(|d| std::time::Instant::now() + d);
                    }
                }
                return;
            }
            if key == hash("_CHARGEBAR_VALUE")
                && (99.5..=100.5).contains(&value)
                && resource == runtime_rules().metatron_s01_revive_buff
                && self.chat.quest_encounter == Some((runtime_rules().opening_battle, owner))
                && self.chat.legends.metatron_arrived == Some((owner, 2))
            {
                self.complete_metatron_death(owner, std::time::Instant::now());
            }
            if key == hash("_MONSTER_METATRON_S01_HOURGLASS_STAGE_")
                && value == 6.
                && resource == runtime_rules().metatron_s01_hour_glass
                && self.chat.quest_encounter == Some((runtime_rules().opening_battle, owner))
                && self.chat.legends.metatron_arrived == Some((owner, 3))
            {
                let failed = self
                    .chat
                    .legends
                    .globals
                    .get(&(entity, hash("_MONSTER_METATRON_S01_HOURGLASS_PROCESS_")))
                    .copied()
                    .unwrap_or_default()
                    > 0.;
                if failed {
                    if self.chat.legends.metatron_next_trial.is_none() {
                        self.chat.legends.metatron_next_trial =
                            Some((owner, 4, std::time::Instant::now() + std::time::Duration::from_secs(11)));
                    }
                } else {
                    self.schedule_metatron_next_trial(owner, 4, std::time::Instant::now());
                }
            }
            if entity >> 27 == 4 {
                if self.chat.legends.globals.keys().filter(|(id, _)| *id == entity).count() < 64
                    || self.chat.legends.globals.contains_key(&(entity, key))
                {
                    self.chat.legends.globals.insert((entity, key), value);
                }
                return;
            }
            if [
                "_Litolestes_Spine_Dist2Player",
                "_Litolestes_Spine_Dist2Owner",
                "_Litolestes_Spine_SelfDist2Owner",
            ]
            .iter()
            .any(|name| hash(name) == key)
            {
                self.chat.legends.globals.insert((entity, key), value);
            }
            return;
        }
        if let Some(monster) = self.chat.spawned.iter().find(|m| {
            m.entity_id == entity
                && astralia_protocol::resource::legend_actions::catalog()
                    .monster_configs
                    .contains_key(&m.monster_id.to_string())
        }) {
            if shields::ward_key(monster.monster_id) == Some(key) {
                self.chat
                    .legends
                    .abyss_wards
                    .retain(|id, _| self.chat.spawned.iter().any(|m| m.entity_id == *id));
                if value == 1. && !self.chat.legends.abyss_wards.contains_key(&entity) {
                    if let Some(ward) = self.open_element_ward(monster) {
                        self.chat.legends.abyss_wards.insert(entity, ward);
                    } else {
                    }
                } else if value == 0. {
                    self.chat.legends.abyss_wards.remove(&entity);
                }
            }
            let state = &mut self.chat.legends;
            state.globals.retain(|(id, _), _| {
                self.chat.spawned.iter().any(|m| m.entity_id == *id)
                    || state.client_gadgets.contains_key(id)
                    || (*id >> 27 == 4 && state.native_gadgets.contains_key(&(*id & 0x07ff_ffff)))
            });
            if state.globals.keys().filter(|(id, _)| *id == entity).count() < 256
                || state.globals.contains_key(&(entity, key))
            {
                if let Some(battle) = state.mare.get_mut(&entity) {
                    battle.observe(key, value);
                }
                state.encounter.observe_step(entity, key);
                if let Some(actor) = state.actor_health.get_mut(&entity) {
                    actor.observe_step(entity, key);
                }
                let previous = state.globals.insert((entity, key), value);
                if self.stygian.boss_entity == Some(entity)
                    && let Some(previous) = previous
                {
                    for reset in state.encounter.attack_exit_resets(key, previous, value) {
                        state.encounter.step_changed(reset);
                        state.globals.insert((entity, reset), 0.);
                    }
                }
                if self.scene_id == runtime_rules().mare_scene && previous != Some(value) {
                    self.mare_signal(entity, key, value);
                }
                self.encounter_signal(entity, key, value);
                self.shield_global(entity, key, value);
            }
            return;
        }
        if !self
            .chat
            .spawned
            .iter()
            .any(|m| m.entity_id == entity && identity(m.monster_id).is_some())
        {
            return;
        }
        if !(0..3).any(|axis| {
            ["_Volkodlak_SummonPos", "_Volkodlak_SummonRot"]
                .iter()
                .any(|prefix| hash(&format!("{prefix}_{axis}")) == key)
        }) {
            return;
        }
        self.chat
            .legends
            .globals
            .retain(|(id, _), _| self.chat.spawned.iter().any(|m| m.entity_id == *id));
        self.chat.legends.globals.insert((entity, key), value);
    }
    pub fn monster_server_action(&mut self, entity: u32, ability: u32, local: u32) -> Option<Event> {
        if ability == 0 && local == runtime_rules().battle_reset {
            if self.chat.legends.metatron_arrived != Some((entity, 5)) {
                return None;
            }
            self.chat.legends.metatron_rip_space_started = Some(entity);
            return self.observe_metatron_trial_arrival();
        }
        let parent = *self.chat.spawned.iter().find(|m| m.entity_id == entity)?;
        if let Some(name_hash) = self.native_monster_ability(entity, ability) {
            use astralia_protocol::resource::legend_actions::NativeServerAction;
            if self.note_metatron_death_wave(entity, name_hash, local) {
                return None;
            }
            let (handled_s03, event_s03) = self.handle_metatron_s03_action(entity, name_hash, local);
            if handled_s03 {
                return event_s03;
            }
            if let Some(event) = self.native_metatron_teleport(entity, name_hash, local) {
                return Some(event);
            }
            if let Some(event) = self.stygian_native_remove_children(entity, name_hash, local) {
                return Some(event);
            }
            return match self.encounter_action(entity, name_hash, local)? {
                NativeServerAction::Log(params) => Some(Event::MonsterLegendLog { entity, params }),
                NativeServerAction::ContessaShieldBreak => self.contessa_shield_recoil(entity),
                NativeServerAction::HealHp { ratio, flat } => self.native_heal_monster(entity, ratio, flat),
                NativeServerAction::KillStygianGuardian => self.stygian_guardian_self_kill(entity),
                NativeServerAction::KillChildren { monster_id } => {
                    self.native_kill_summoned_children(entity, monster_id)
                }
                NativeServerAction::KillSelfMonster => self.native_kill_self_monster(entity),
                NativeServerAction::ForceLeaveCombat => Some(Event::MonsterGroupEvent {
                    entity,
                    name: "ForceLeaveCombat",
                }),
                NativeServerAction::FinishWatcher { .. } => None,
                NativeServerAction::LoseHp {
                    ratio,
                    current_ratio,
                    flat,
                    lethal,
                    limbo_ratio,
                } => self.native_lose_monster_hp(entity, ratio, current_ratio, flat, lethal, limbo_ratio),
                NativeServerAction::CopyGlobalOverride { key, override_key } => {
                    let value = self.chat.legends.globals.get(&(entity, key)).copied().unwrap_or(0.0);
                    Some(Event::MonsterHpOverride {
                        entity,
                        ability,
                        key: override_key,
                        value,
                    })
                }
                NativeServerAction::SyncHpGlobal { maximum, key } => {
                    let value = if maximum {
                        parent.stats[0]
                    } else {
                        self.chat.health.get(&entity).copied().unwrap_or(parent.stats[0])
                    };
                    self.chat.legends.globals.insert((entity, key), value);
                    Some(Event::MonsterHpOverride {
                        entity,
                        ability,
                        key,
                        value,
                    })
                }
                _ => None,
            };
        }
        let original_identity = identity(parent.monster_id)?;
        self.chat
            .legends
            .shield_records
            .retain(|(id, _)| self.chat.spawned.iter().any(|monster| monster.entity_id == *id));
        if self.chat.legends.general_abilities.get(&entity) == Some(&ability) {
            if (local == runtime_rules().wolf_main_call && original_identity == 1)
                || (local == runtime_rules().wolf_copy_call && original_identity != 1)
            {
                if self.chat.legends.shield_records.insert((entity, 3)) {
                    let role = original_identity - 1;
                    self.chat.legends.shield_records.insert((entity, 2));
                    return Some(Event::MonsterLegendWatcher {
                        entity,
                        watcher: 2,
                        role,
                    });
                }
                return None;
            }
            if let Some((_, role, phase)) = runtime_rules()
                .wolf_monster_calls
                .iter()
                .find(|(id, role, _)| *id == local && *role == original_identity)
            {
                if self.chat.legends.shield_records.insert((entity, *phase)) {
                    return Some(Event::MonsterLegendLog {
                        entity,
                        params: [*role - 1, *phase],
                    });
                }
                return None;
            }
        }
        if self.chat.legends.reset_abilities.get(&entity) == Some(&ability)
            && runtime_rules().wolf_reset_calls.contains(&local)
        {
            return self.reset_legend_battle(entity);
        }
        let (index, (_, target_identity)) = runtime_rules()
            .wolf_born_calls
            .iter()
            .enumerate()
            .find(|(_, (id, _))| *id == local)?;
        if index as u32 / 2 + 1 != original_identity {
            return None;
        }
        if self.chat.legends.supporters.values().any(|id| *id == entity) {
            return None;
        }
        self.chat
            .legends
            .general_abilities
            .retain(|id, _| self.chat.spawned.iter().any(|m| m.entity_id == *id));
        self.chat.legends.general_abilities.insert(entity, ability);
        self.chat.legends.supporters.retain(|(id, _), supporter| {
            self.chat
                .spawned
                .iter()
                .any(|m| m.entity_id == *id || m.entity_id == *supporter)
        });
        if self.chat.legends.supporters.contains_key(&(entity, *target_identity)) {
            return None;
        }
        if self.chat.spawned.len() >= super::chat::MAX_LIVE_MONSTERS {
            return None;
        }
        let coordinate = |prefix: &str| -> Option<Vec3> {
            let axis = |n| {
                self.chat
                    .legends
                    .globals
                    .get(&(entity, hash(&format!("{prefix}_{n}"))))
                    .copied()
            };
            Some(Vec3 {
                x: axis(0)?,
                y: axis(1)?,
                z: axis(2)?,
            })
        };
        let position = coordinate("_Volkodlak_SummonPos")?;
        let rotation = coordinate("_Volkodlak_SummonRot")?;
        if !position.within_bounds(MAX_TRANSFORM_COMPONENT) || !rotation.within_bounds(MAX_TRANSFORM_COMPONENT) {
            return None;
        }
        if (position.x - parent.position.x).abs() > 100.
            || (position.y - parent.position.y).abs() > 100.
            || (position.z - parent.position.z).abs() > 100.
        {
            return None;
        }
        let monster_id = match target_identity {
            1 => runtime_rules().volkodlak_sheepdog_02,
            2 => runtime_rules().volkodlak_arctichare_02,
            3 => runtime_rules().volkodlak_beaver_02,
            _ => return None,
        };
        let stats = self.chat.catalog.as_ref()?.stats(monster_id, parent.level)?;
        if stats[0] <= 0. {
            return None;
        }
        let next = self.chat.next_entity.max(2);
        let successor = next.checked_add(1)?;
        self.entities.insert(next, position, rotation)?;
        let monster = SpawnedMonster {
            entity_id: next,
            monster_id,
            level: parent.level,
            position,
            stats,
        };
        self.chat.next_entity = successor;
        self.chat.spawned.push(monster);
        let spawned = &self.chat.spawned;
        let supporters = &self.chat.legends.supporters;
        self.chat.legends.originals.retain(|id, _| {
            spawned.iter().any(|m| m.entity_id == *id)
                || supporters.iter().any(|((parent, _), supporter)| {
                    parent == id && spawned.iter().any(|m| m.entity_id == *supporter)
                })
        });
        let mut template = parent;
        if let Some(position) = self.chat.legends.born_positions.get(&entity) {
            template.position = *position;
        }
        self.chat.legends.originals.entry(entity).or_insert(template);
        self.chat.legends.supporters.insert((entity, *target_identity), next);
        Some(Event::MonsterSupporterBorn {
            monster,
            rotation,
            parent: entity,
        })
    }
    pub fn monster_modifier(
        &mut self,
        entity: u32,
        ability: u32,
        modifier: u32,
        config: i32,
        action: i32,
        parent_hash: Option<u32>,
    ) -> Option<Event> {
        self.monster_modifier_with_source(entity, ability, modifier, config, action, parent_hash, None)
    }
    pub fn monster_modifier_with_source(
        &mut self,
        entity: u32,
        ability: u32,
        modifier: u32,
        config: i32,
        action: i32,
        parent_hash: Option<u32>,
        source_entity: Option<u32>,
    ) -> Option<Event> {
        if entity == astralia_protocol::canonical::LOCAL_TEAM_ENTITY {
            if let Some((_, boss)) = self
                .chat
                .quest_encounter
                .filter(|(q, _)| *q == runtime_rules().final_battle)
                && parent_hash == Some(hash("Monster_Metatron_S03_Team_Constrain"))
                && action == 0
                && config >= 0
                && modifier != 0
            {
                self.metatron_modifier(boss, hash("Monster_Metatron_S03_Team_Constrain"), config as usize);
            }
            return None;
        }
        if action == 0
            && astralia_protocol::canonical::native_abilities::Entry::stellar_target(parent_hash, config)
        {
            return self.stellar_field(entity, std::time::Instant::now());
        }
        self.observe_native_modifier(entity, ability, modifier, config, action, parent_hash, source_entity);
        if !self
            .chat
            .spawned
            .iter()
            .any(|m| m.entity_id == entity && identity(m.monster_id).is_some())
        {
            return None;
        }
        let source = source_entity.filter(|source| {
            self.chat
                .spawned
                .iter()
                .any(|m| m.entity_id == *source && identity(m.monster_id).is_some())
                && (*source == entity
                    || self
                        .chat
                        .legends
                        .supporters
                        .iter()
                        .any(|((parent, _), supporter)| *parent == *source && *supporter == entity))
        });
        let source_general =
            source.is_some_and(|id| self.chat.legends.general_abilities.get(&id) == Some(&ability));
        let caster_max = source
            .and_then(|id| self.chat.spawned.iter().find(|m| m.entity_id == id))
            .map(|m| m.stats[0]);
        let state = &mut self.chat.legends;
        state
            .general_abilities
            .retain(|id, _| self.chat.spawned.iter().any(|m| m.entity_id == *id));
        state
            .modifiers
            .retain(|(id, _), _| self.chat.spawned.iter().any(|m| m.entity_id == *id));
        state
            .limbo_removed
            .retain(|id| self.chat.spawned.iter().any(|m| m.entity_id == *id));
        state
            .unlocked_supporters
            .retain(|id| self.chat.spawned.iter().any(|m| m.entity_id == *id));
        if parent_hash == Some(hash("Monster_Volkodlak_Normal_02_ResetBattle")) && ability != 0 {
            state.reset_abilities.insert(entity, ability);
        }
        if parent_hash == Some(hash("Monster_Volkodlak_Normal_02_General")) && ability != 0 {
            state.general_abilities.insert(entity, ability);
        }
        if action == 0
            && ability != 0
            && (state.general_abilities.get(&entity) == Some(&ability) || source_general)
            && [
                runtime_rules().wolf_limbo_config,
                runtime_rules().wolf_lock_hp_config,
                runtime_rules().wolf_shield_config,
                runtime_rules().wolf_heal_config,
            ]
            .contains(&config)
        {
            if config == runtime_rules().wolf_heal_config && state.modifiers.contains_key(&(entity, modifier)) {
                return None;
            }
            state
                .modifiers
                .retain(|(id, _), existing| *id != entity || *existing != config);
            state.modifiers.insert((entity, modifier), config);
            if config == runtime_rules().wolf_limbo_config {
                state.limbo_removed.remove(&entity);
            }
            if config == runtime_rules().wolf_lock_hp_config {
                state.unlocked_supporters.remove(&entity);
            }
            if config == runtime_rules().wolf_shield_config {
                state.limbo_removed.insert(entity);
                state.shield_records.retain(|(id, _)| *id != entity);
                state.shield_records.insert((entity, 1));
                let role = identity(self.chat.spawned.iter().find(|m| m.entity_id == entity)?.monster_id)? - 1;
                return Some(Event::MonsterLegendLog {
                    entity,
                    params: [role, 1],
                });
            }
            if config == runtime_rules().wolf_heal_config {
                let monster = self.chat.spawned.iter().find(|m| m.entity_id == entity)?;
                let maximum = monster.stats[0];
                let previous = self.chat.health.get(&entity).copied().unwrap_or(maximum);
                let current =
                    (previous + caster_max.unwrap_or(maximum) * runtime_rules().wolf_heal_hp_ratio).min(maximum);
                self.chat.health.insert(entity, current);
                return Some(Event::MonsterHealthChanged {
                    entity,
                    current,
                    maximum,
                    killed: false,
                    defeated: None,
                });
            }
        } else if action == 1
            && let Some(removed) = state.modifiers.remove(&(entity, modifier))
        {
            if removed == runtime_rules().wolf_limbo_config {
                state.limbo_removed.insert(entity);
            }
            if removed == runtime_rules().wolf_lock_hp_config {
                state.unlocked_supporters.insert(entity);
            }
            if removed == runtime_rules().wolf_shield_config {
                for ((parent, _), supporter) in &state.supporters {
                    if *parent == entity {
                        state.unlocked_supporters.insert(*supporter);
                    }
                }
            }
        }
        None
    }
    fn reset_legend_battle(&mut self, entity: u32) -> Option<Event> {
        let original = self
            .chat
            .legends
            .supporters
            .iter()
            .find_map(|((parent, _), id)| (*id == entity).then_some(*parent))
            .unwrap_or(entity);
        if !self.chat.spawned.iter().any(|m| m.entity_id == original) {
            let template = *self.chat.legends.originals.get(&original)?;
            if self.chat.spawned.len() >= super::chat::MAX_LIVE_MONSTERS {
                return None;
            }
            self.entities
                .insert(original, template.position, Vec3 { x: 0., y: 0., z: 0. })?;
            self.chat.spawned.push(template);
        }
        let row = self.chat.spawned.iter_mut().find(|m| m.entity_id == original)?;
        if let Some(position) = self.chat.legends.born_positions.get(&original) {
            row.position = *position;
        }
        let monster = *row;
        if let Some(handle) = self.entities.handle_by_id(original) {
            self.entities
                .move_to(handle, monster.position, Vec3 { x: 0., y: 0., z: 0. });
        }
        let removed: Vec<u32> = self
            .chat
            .legends
            .supporters
            .iter()
            .filter_map(|((parent, _), id)| (*parent == original).then_some(*id))
            .collect();
        for id in &removed {
            if let Some(handle) = self.entities.handle_by_id(*id) {
                self.entities.remove(handle);
            }
        }
        self.chat.spawned.retain(|m| !removed.contains(&m.entity_id));
        self.chat
            .health
            .retain(|id, _| *id != original && !removed.contains(id));
        self.chat
            .legends
            .supporters
            .retain(|(parent, _), _| *parent != original);
        self.chat.legends.originals.remove(&original);
        let affected = |id: &u32| *id == original || removed.contains(id);
        self.chat.legends.shield_records.retain(|(id, _)| !affected(id));
        self.chat.legends.motion_sequences.retain(|id, _| !affected(id));
        self.chat.legends.born_positions.retain(|id, _| !affected(id));
        self.chat.legends.globals.retain(|(id, _), _| !affected(id));
        self.chat.legends.actor_health.retain(|id, _| !affected(id));
        self.chat.legends.removed_passives.retain(|&(id, _, _)| !affected(&id));
        self.chat.legends.abyss_wards.retain(|id, _| !affected(id));
        self.chat.legends.modifiers.retain(|(id, _), _| !affected(id));
        self.chat.legends.general_abilities.retain(|id, _| !affected(id));
        self.chat.legends.reset_abilities.retain(|id, _| !affected(id));
        self.chat.legends.limbo_removed.retain(|id| !affected(id));
        self.chat.legends.unlocked_supporters.retain(|id| !affected(id));
        Some(Event::MonsterBattleReset { monster, removed })
    }
    pub(crate) fn monster_hp_floor(&self, monster: &SpawnedMonster) -> f32 {
        self.monster_hp_floor_with_shield(monster, true)
    }

    pub(super) fn monster_hp_floor_with_shield(
        &self,
        monster: &SpawnedMonster,
        include_native_shield: bool,
    ) -> f32 {
        if self.chat.quest_encounter == Some((runtime_rules().final_battle, monster.entity_id))
            && monster.monster_id == runtime_rules().metatron_s03
        {
            return 1.;
        }
        if self.chat.quest_encounter == Some((runtime_rules().opening_battle, monster.entity_id))
            && self
                .chat
                .legends
                .metatron_trial
                .is_some_and(|(id, _, _)| id == monster.entity_id)
        {
            return if self.chat.legends.metatron_arrived == Some((monster.entity_id, 5)) {
                metatron_rip_space_floor(monster.stats[0])
            } else {
                self.chat
                    .health
                    .get(&monster.entity_id)
                    .copied()
                    .unwrap_or(monster.stats[0])
            };
        }
        if (monster.monster_id == runtime_rules().magbeast_steppenwolf_02_ice
            && self.is_stygian_ice_guardian(monster.entity_id))
            || self.chat.legends.abyss_wards.contains_key(&monster.entity_id)
            || (include_native_shield && self.native_elemental_barrier(monster.entity_id))
            || self
                .chat
                .legends
                .native_hp_locks
                .iter()
                .any(|(entity, _, _)| *entity == monster.entity_id)
        {
            return self
                .chat
                .health
                .get(&monster.entity_id)
                .copied()
                .unwrap_or(monster.stats[0]);
        }
        let native_floor = self.native_monster_hp_floor(monster);
        if identity(monster.monster_id).is_none() {
            return native_floor;
        }
        if self.chat.legends.supporters.values().any(|id| *id == monster.entity_id) {
            if self.chat.legends.unlocked_supporters.contains(&monster.entity_id) {
                native_floor
            } else {
                monster.stats[0]
            }
        } else if self.chat.legends.limbo_removed.contains(&monster.entity_id) {
            native_floor
        } else {
            native_floor.max(monster.stats[0] * runtime_rules().wolf_limbo_hp_ratio)
        }
    }

    pub fn monster_has_elemental_barrier(&self, monster: &SpawnedMonster) -> bool {
        self.chat.legends.abyss_wards.contains_key(&monster.entity_id)
            || self.native_elemental_barrier(monster.entity_id)
    }

    pub fn abyss_ward(&self, entity: u32) -> Option<&astralia_combat::elemental::physical_ward::WardPools> {
        self.chat.legends.abyss_wards.get(&entity).map(|ward| &ward.pools)
    }

    pub fn observe_abyss_ward_hit(
        &mut self,
        entity: u32,
        element: astralia_combat::core::Element,
        damage: f64,
        applied_gauge: f64,
        poise: f64,
    ) -> Result<(), astralia_combat::core::CombatError> {
        use astralia_combat::core::Element::*;
        let Some(ward) = self.chat.legends.abyss_wards.get_mut(&entity) else {
            return Ok(());
        };
        let ward_element = ward.element;
        let coefficient = match (ward_element, element) {
            (Pyro, Hydro) | (Cryo, Pyro) | (Hydro, Dendro) => 2.,
            (Pyro | Cryo, Electro) | (Hydro, Cryo) | (Electro, Pyro | Cryo | Dendro) => 1.,
            (Pyro, Cryo | Dendro) | (Hydro, Pyro) | (_, Anemo | Geo) => 0.5,
            _ => 0.,
        };
        let hp_cost = if ward_element == element {
            0.
        } else {
            f64::from(damage as f32 * ward.damage_ratio)
        };
        let poise_cost = if ward_element == Cryo { poise * 0.15 / 25. } else { 0. };
        ward.pools.absorb(hp_cost, applied_gauge * coefficient + poise_cost)?;
        Ok(())
    }
}
