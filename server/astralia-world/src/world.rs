use crate::settings::current as runtime_rules;
use astralia_combat::character::mavuika::{self, FightingSpirit};
use astralia_core::MAX_TRANSFORM_COMPONENT;
use astralia_core::domain::{Command, Event, LiveCheckpoint, PlayerSnapshot, SpawnedGadget};
use astralia_core::entity::{EntityHandle, EntityStore};
use astralia_core::{PlayerId, Vec3};
mod aq {
    use crate::settings::current as runtime_rules;
    use crate::world::World;
    use astralia_core::Vec3;
    use astralia_core::domain::Event;
    use astralia_core::domain::{ProtagonistElement, RosterPolicy, TransferPoint};
    use astralia_protocol::resource::avatars::AvatarCatalog;

    #[derive(Debug)]
    pub(super) struct MirrorReturn {
        entity: u32,
        team: [u32; 4],
        selected: u32,
        element: Option<ProtagonistElement>,
        maximum: bool,
        origin: TransferPoint,
        hp: std::collections::HashMap<u32, f32>,
        bonds: std::collections::HashMap<u32, astralia_combat::bond_of_life::BondOfLifeState>,
    }

    impl MirrorReturn {
        pub(super) fn restore(&self, roster: &mut RosterPolicy) {
            roster.team = self.team;
            roster.selected = self.selected;
            roster.protagonist_element = self.element;
            roster.maximum = self.maximum;
        }
        pub(super) fn origin(&self) -> TransferPoint {
            self.origin
        }
    }

    impl World {
        pub(crate) fn mirror_locked(&self) -> bool {
            self.mirror_return.is_some()
        }

        pub(crate) fn normal_team(&self) -> Option<([u32; 4], u32)> {
            self.mirror_return
                .as_ref()
                .map(|saved| (saved.team, saved.selected))
                .or_else(|| self.stygian.return_team.map(|v| (v.0, v.1)))
        }

        fn reset_mirror_combat(&mut self) {
            self.avatar_hit_sequences.clear();
            self.clear_avatar_invulnerability();
            self.stamina.set_avatar(self.roster.selected);
            self.sync_stamina_party(std::time::Instant::now());
        }

        pub(super) fn leave_mirror_team(&mut self) {
            if let Some(saved) = self.mirror_return.take() {
                saved.restore(&mut self.roster);
                self.entity_id = saved.entity;
                self.avatar_hp = saved.hp;
                self.avatar_bonds = saved.bonds;
                self.reset_mirror_combat();
            }
        }

        pub(crate) fn quest_transfer(
            &mut self,
            destination: TransferPoint,
            initial: u32,
            avatars: Option<&AvatarCatalog>,
        ) -> bool {
            use astralia_protocol::canonical::quests;
            if destination.scene != quests::metatron_arena()
                || destination.point == astralia_core::domain::ARENA_TRIAL_TRANSFER_POINT
            {
                return self.transfer(destination);
            }
            let Some(sub) = [
                runtime_rules().opening_battle,
                runtime_rules().arena_step_11,
                runtime_rules().final_battle,
            ]
            .into_iter()
            .find(|&sub| {
                quests::metatron_phase_arrival(sub).is_some_and(|at| at.position == destination.position)
            }) else {
                return self.transfer(destination);
            };
            self.apply_quest_party(sub, Some(destination), initial, avatars)
        }

        pub(crate) fn apply_quest_party(
            &mut self,
            sub: u32,
            destination: Option<TransferPoint>,
            initial: u32,
            avatars: Option<&AvatarCatalog>,
        ) -> bool {
            let source = astralia_protocol::resource::legend_actions::catalog();
            if sub == 0 && destination.is_none() && self.mirror_locked() {
                self.leave_mirror_team();
                return true;
            }
            let Some(lock) = source.mirror_teams.get(&sub.to_string()) else {
                return source.mirror_teams.is_empty() && destination.is_some_and(|at| self.transfer(at));
            };
            if destination.is_none() && self.scene_id() != lock.scene {
                return false;
            }
            let Some(avatars) = avatars else { return false };
            let traveler = self
                .mirror_return
                .as_ref()
                .map_or(self.roster.team, |saved| saved.team)
                .into_iter()
                .find(|&id| [runtime_rules().traveler_boy, runtime_rules().traveler_girl].contains(&id))
                .unwrap_or(initial);
            let Some(party) = lock.party(traveler) else {
                return false;
            };
            let mut team = [0; 4];
            let mut element = None;
            for (slot, member) in party.iter().enumerate() {
                let Some(row) = avatars.get(member.avatar) else {
                    return false;
                };
                if !member.dynamic && member.level != row.level {
                    return false;
                }
                if member.depot != row.maximum.skill_depot {
                    let Some(depot) = row
                        .depot_variants
                        .as_slice()
                        .iter()
                        .find(|v| v.maximum.skill_depot == member.depot)
                    else {
                        return false;
                    };
                    let Some(variant) = ProtagonistElement::from_resource_key(&depot.element) else {
                        return false;
                    };
                    element = Some(variant);
                }
                team[slot] = member.avatar;
            }
            let Some(entity) = avatars.entity_id(team[0], initial) else {
                return false;
            };
            let Some(position) = self.position() else {
                return false;
            };
            let origin = TransferPoint {
                scene: self.scene_id(),
                point: 0,
                position,
                rotation: self
                    .entities
                    .rotation(self.avatar)
                    .unwrap_or(crate::settings::current().spawn.rotation()),
            };
            if let Some(destination) = destination {
                if lock.scene != destination.scene || !self.transfer(destination) {
                    return false;
                }
            } else if self.mirror_locked()
                && self.roster.team == team
                && self.roster.protagonist_element == element
            {
                return false;
            }
            if self.mirror_return.is_none() {
                self.mirror_return = Some(MirrorReturn {
                    entity: self.entity_id,
                    team: self.roster.team,
                    selected: self.roster.selected,
                    element: self.roster.protagonist_element,
                    maximum: self.roster.maximum,
                    origin,
                    hp: std::mem::take(&mut self.avatar_hp),
                    bonds: std::mem::take(&mut self.avatar_bonds),
                });
            }
            self.avatar_hp.clear();
            self.avatar_bonds.clear();
            self.entity_id = entity;
            self.roster.maximum = true;
            self.roster.protagonist_element = element;
            self.roster.team = team;
            self.roster.selected = team[0];
            self.reset_mirror_combat();
            true
        }

        pub fn quest_encounter(
            &mut self,
            quest: u32,
            monster_id: u32,
            level: u16,
            position: Option<Vec3>,
        ) -> Event {
            let monsters = (|| {
                if let Some((active, entity)) = self.chat.quest_encounter
                    && active == quest
                    && let Some(monster) = self.chat.spawned.iter().find(|row| row.entity_id == entity)
                {
                    return Some(*monster);
                }
                let rotation =
                    if quest == runtime_rules().final_battle && monster_id == runtime_rules().metatron_s03 {
                        Vec3 {
                            x: 0.0,
                            y: 180.0,
                            z: 0.0,
                        }
                    } else {
                        crate::settings::current().spawn.rotation()
                    };
                let monster = self.spawn_quest_monster(monster_id, level, position, rotation)?;
                self.chat.quest_encounter = Some((quest, monster.entity_id));
                if quest == runtime_rules().final_battle {
                    self.reset_metatron_s03();
                }
                Some(monster)
            })();
            Event::ChatReply {
                inventory_changed: false,
                roster_changed: false,
                messages: Vec::new(),
                monsters: monsters.into_iter().collect(),
                gadgets: Vec::new(),
                removed: Vec::new(),
                killed: false,
            }
        }

        fn spawn_quest_monster(
            &mut self,
            monster_id: u32,
            level: u16,
            position: Option<Vec3>,
            rotation: Vec3,
        ) -> Option<astralia_core::domain::SpawnedMonster> {
            if self.stygian.state.active || self.chat.spawned.len() >= crate::world::chat::MAX_LIVE_MONSTERS {
                return None;
            }
            let stats = self.chat.catalog.as_ref()?.stats(monster_id, level)?;
            let position = position.or_else(|| {
                self.position()
                    .map(|at| crate::world::chat::nearby_spawn_position(at, 1, &[]))
            })?;
            let entity_id = self.chat.next_entity.max(2);
            let next = entity_id.checked_add(1)?;
            if stats[0] <= 0.0 || !position.within_bounds(astralia_core::MAX_TRANSFORM_COMPONENT) {
                return None;
            }
            self.entities.insert(entity_id, position, rotation)?;
            let monster = astralia_core::domain::SpawnedMonster {
                entity_id,
                monster_id,
                level,
                position,
                stats,
            };
            self.chat.next_entity = next;
            self.chat.spawned.push(monster);
            Some(monster)
        }

        pub fn quest_wave(&mut self, quest: u32, placements: &[(u32, Option<Vec3>, Vec3, u16)]) -> Event {
            let mut monsters = Vec::new();
            if self.chat.quest_wave.is_none() {
                for &(id, position, rotation, level) in placements {
                    if let Some(monster) = self.spawn_quest_monster(id, level, position, rotation) {
                        monsters.push(monster);
                    } else {
                    }
                }
                self.chat.quest_wave = Some((quest, monsters.iter().map(|m| m.entity_id).collect()));
            }
            Event::ChatReply {
                inventory_changed: false,
                roster_changed: false,
                messages: Vec::new(),
                monsters,
                gadgets: Vec::new(),
                removed: Vec::new(),
                killed: false,
            }
        }

        pub fn dismiss_quest_encounter(&mut self, quest: u32) -> Event {
            if let Some((_, ids)) = self.chat.quest_wave.take_if(|(active, _)| *active == quest) {
                let mut removed = Vec::new();
                for id in ids {
                    if let Some(index) = self.chat.spawned.iter().position(|row| row.entity_id == id) {
                        self.chat.spawned.remove(index);
                        self.chat.health.remove(&id);
                        if let Some(handle) = self.entities.handle_by_id(id) {
                            self.entities.remove(handle);
                        }
                        removed.push(id);
                    }
                }
                return Event::ChatReply {
                    inventory_changed: false,
                    roster_changed: false,
                    messages: Vec::new(),
                    monsters: Vec::new(),
                    gadgets: Vec::new(),
                    removed,
                    killed: false,
                };
            }
            let removed = (|| {
                let (_, entity) = self.chat.quest_encounter.filter(|&(active, _)| active == quest)?;
                if quest == runtime_rules().final_battle {
                    self.stop_metatron_s03();
                }
                self.chat.quest_encounter = None;
                let index = self.chat.spawned.iter().position(|row| row.entity_id == entity)?;
                self.chat.spawned.remove(index);
                self.chat.health.remove(&entity);
                if let Some(handle) = self.entities.handle_by_id(entity) {
                    self.entities.remove(handle);
                }
                Some(entity)
            })();
            Event::ChatReply {
                inventory_changed: false,
                roster_changed: false,
                messages: Vec::new(),
                monsters: Vec::new(),
                gadgets: Vec::new(),
                removed: removed.into_iter().collect(),
                killed: false,
            }
        }

    }
}

mod artifact {
    use astralia_core::domain::ArtifactEdit;

    fn approximate_sub_rolls(
        catalog: &astralia_protocol::resource::artifacts::Catalog,
        prop: u32,
        target: f64,
        capacity: usize,
        item: u32,
    ) -> Result<(Vec<u32>, f64), &'static str> {
        let depot = catalog.append_depots.iter().find(|r| r.0 == item).map(|r| r.1);
        let valid_ids: std::collections::BTreeSet<_> = catalog
            .sub_depots
            .iter()
            .filter(|row| Some(row.1) == depot)
            .map(|row| row.0)
            .collect();
        let mut candidates = catalog
            .subs
            .iter()
            .filter(|r| {
                r.1 == prop && r.2.is_finite() && r.2 > 0.0 && (depot.is_none() || valid_ids.contains(&r.0))
            })
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return Err("");
        }
        if !target.is_finite() || target < 0.0 {
            return Err("");
        }
        if target == 0.0 || capacity == 0 {
            return Ok((Vec::new(), 0.0));
        }
        if depot.is_none() && candidates.iter().any(|r| r.0 / 1000 == 501) {
            candidates.retain(|r| r.0 / 1000 == 501);
        }
        candidates.sort_by_key(|r| r.0);
        if candidates.len() > 4 {
            return Err("");
        }
        let tiers: [_; 4] = std::array::from_fn(|index| candidates[index.min(candidates.len() - 1)]);
        let values = tiers.map(|r| f64::from(r.2));
        let min = values.into_iter().fold(f64::INFINITY, f64::min);
        let max_index = (0..4).max_by(|a, b| values[*a].total_cmp(&values[*b])).unwrap_or(0);
        if target >= values[max_index] * capacity as f64 {
            return Ok((vec![tiers[max_index].0; capacity], values[max_index] * capacity as f64));
        }
        let capacity = capacity.min(((target / min).floor().min(capacity as f64) as usize).saturating_add(1));
        let mut best = (f64::INFINITY, usize::MAX, [0usize; 4], 0.0);
        let mut right = std::collections::BTreeMap::<u64, (usize, usize)>::new();
        for left_count in (0..=capacity).rev() {
            let right_count = capacity - left_count;
            for n in 0..=right_count {
                let m = right_count - n;
                right
                    .entry((values[2] * n as f64 + values[3] * m as f64).to_bits())
                    .or_insert((n, m));
            }
            for n in 0..=left_count {
                let m = left_count - n;
                let left = values[0] * n as f64 + values[1] * m as f64;
                let key = (target - left).max(0.0).to_bits();
                for (bits, (a, b)) in right
                    .range(..=key)
                    .next_back()
                    .into_iter()
                    .chain(right.range(key..).next())
                {
                    let count = left_count + a + b;
                    if count == 0 {
                        continue;
                    }
                    let actual = left + f64::from_bits(*bits);
                    let error = (actual - target).abs();
                    if (error, count) < (best.0, best.1) {
                        best = (error, count, [n, m, *a, *b], actual);
                    }
                }
            }
        }
        let mut rolls = Vec::new();
        for (tier, count) in tiers.into_iter().zip(best.2) {
            rolls.extend(std::iter::repeat_n(tier.0, count));
        }
        Ok((rolls, best.3))
    }
    impl super::World {
        pub fn repair_artifact_edits(&mut self) -> Result<usize, &'static str> {
            let Some(catalog) = self.chat.artifacts else {
                return Ok(0);
            };
            if catalog.append_depots.is_empty() {
                return Ok(0);
            }
            let mut edits = self.roster.artifact_edits.to_vec();
            let mut repaired = 0;
            for edit in &mut edits {
                let item = ArtifactEdit::catalog_id(edit.item);
                let Some(depot) = catalog.append_depots.iter().find(|row| row.0 == item).map(|row| row.1) else {
                    continue;
                };
                let mut changed = false;
                if !catalog.options.iter().any(|row| row.0 == item && row.1 == edit.main)
                    && let Some(option) = catalog.options.iter().find(|row| row.0 == item)
                {
                    edit.main = option.1;
                    changed = true;
                }
                if edit
                    .rolls
                    .iter()
                    .any(|id| !catalog.sub_depots.iter().any(|row| row.0 == *id && row.1 == depot))
                    || edit.rolls.len() > 9
                {
                    let mut totals = Vec::<(u32, f64)>::new();
                    for id in &edit.rolls {
                        if let Some(row) = catalog
                            .subs
                            .iter()
                            .find(|row| row.0 == *id && row.2.is_finite() && row.2 > 0.)
                        {
                            if let Some((_, value)) = totals.iter_mut().find(|(prop, _)| *prop == row.1) {
                                *value += f64::from(row.2);
                            } else if totals.len() < 4 {
                                totals.push((row.1, f64::from(row.2)));
                            }
                        }
                    }
                    let main_prop = catalog
                        .options
                        .iter()
                        .find(|row| row.0 == item && row.1 == edit.main)
                        .map(|row| row.2);
                    totals.retain(|(prop, _)| Some(*prop) != main_prop);
                    let mut rolls = Vec::new();
                    for (index, (prop, target)) in totals.iter().enumerate() {
                        let capacity = 9usize.saturating_sub(rolls.len() + totals.len() - index - 1);
                        if capacity == 0 {
                            continue;
                        }
                        if let Ok((more, _)) = approximate_sub_rolls(catalog, *prop, *target, capacity, item) {
                            rolls.extend(more);
                        }
                    }
                    edit.rolls = rolls;
                    changed = true;
                }
                repaired += usize::from(changed);
            }
            if repaired > 0 {
                let epoch = self.mutation_epoch.checked_add(1).ok_or("")?;
                self.roster.artifact_edits = edits.into();
                self.mutation_epoch = epoch;
            }
            Ok(repaired)
        }
        pub(crate) fn edit_artifact(
            &mut self,
            slot: u32,
            main: bool,
            prop: u32,
            value: Option<f32>,
        ) -> Result<(), &'static str> {
            let catalog = self
                .chat
                .artifacts
                .unwrap_or(astralia_protocol::resource::artifacts::default_catalog());
            let avatar = if self.roster.selected != 0 {
                self.roster.selected
            } else {
                self.chat.initial_avatar
            };
            let key = self
                .roster
                .equipment
                .iter()
                .find(|e| e.avatar == avatar && e.slot == slot)
                .map(|e| e.item & ArtifactEdit::ITEM_MASK)
                .ok_or("")?;
            let item = ArtifactEdit::catalog_id(key);
            let mut edit = self
                .roster
                .artifact_edits
                .iter()
                .find(|e| e.item == key)
                .cloned()
                .or_else(|| {
                    catalog
                        .definitions
                        .iter()
                        .find(|r| r.0 == item)
                        .map(|source| ArtifactEdit {
                            item: key,
                            main: source.1,
                            exact_subs: Vec::new(),
                            rolls: catalog.default_rolls(&source.2).to_vec(),
                        })
                })
                .ok_or("")?;
            if main {
                let option = catalog.options.iter().find(|r| r.0 == item && r.2 == prop).ok_or("")?;
                edit.main = option.1;
                if !edit.exact_subs.is_empty() {
                    edit.exact_subs.retain(|row| row.0 != prop);
                    edit.rolls
                        .retain(|id| catalog.subs.iter().any(|row| row.0 == *id && row.1 != prop));
                }
            } else {
                let target = f64::from(value.ok_or("")?);
                let main_prop = catalog
                    .options
                    .iter()
                    .find(|r| r.0 == item && r.1 == edit.main)
                    .map(|r| r.2);
                if Some(prop) == main_prop {
                    return Err("");
                }
                edit.rolls
                    .retain(|id| catalog.subs.iter().find(|r| r.0 == *id).is_some_and(|r| r.1 != prop));
                const MAX_ROLLS_PER_ITEM: usize = 9;
                let capacity = MAX_ROLLS_PER_ITEM.saturating_sub(edit.rolls.len());
                let (mut rolls, _) = approximate_sub_rolls(catalog, prop, target, capacity, item)?;
                edit.rolls.append(&mut rolls);
                if !edit.exact_subs.is_empty() {
                    if edit.exact_subs.len() == 4 && !edit.exact_subs.iter().any(|row| row.0 == prop) {
                        return Err("");
                    }
                    let value = target as f32;
                    edit.exact_subs.retain(|row| row.0 != prop);
                    edit.exact_subs.push((prop, value.to_bits()));
                }
            }
            let epoch = self.mutation_epoch.checked_add(1).ok_or("")?;
            let mut edits = self.roster.artifact_edits.to_vec();
            edits.retain(|e| e.item != key);
            edits.push(edit);
            edits.sort_by_key(|e| e.item);
            self.roster.artifact_edits = edits.into();
            self.mutation_epoch = epoch;
            Ok(())
        }

        pub(crate) fn grant_artifact_set(
            &mut self,
            set: u32,
            main_prop: u32,
            subs: [(u32, f32); 4],
        ) -> Result<(), &'static str> {
            self.grant_artifact_pieces(set, None, main_prop, subs)
        }
        pub(crate) fn grant_artifact_pieces(
            &mut self,
            set: u32,
            slot: Option<u32>,
            main_prop: u32,
            subs: [(u32, f32); 4],
        ) -> Result<(), &'static str> {
            if slot.is_some_and(|slot| !(1..=5).contains(&slot)) {
                return Err("");
            }
            let catalog = self
                .chat
                .artifacts
                .unwrap_or(astralia_protocol::resource::artifacts::default_catalog());
            if !catalog.options.iter().any(|row| row.2 == main_prop) {
                return Err("");
            }
            let pieces = astralia_protocol::resource::artifacts::sets::set_pieces()
                .iter()
                .find(|(id, _)| *id == set)
                .map(|(_, pieces)| *pieces)
                .ok_or("")?;
            let mut edits = self.roster.artifact_edits.to_vec();

            for (index, item) in pieces.iter().enumerate() {
                if slot.is_some_and(|slot| slot != index as u32 + 1) {
                    continue;
                }
                if *item == 0 {
                    if slot.is_some() {
                        return Err("");
                    }
                    continue;
                }
                if slot.is_some() && !catalog.options.iter().any(|row| row.0 == *item && row.2 == main_prop) {
                    return Err("");
                }
                let option = catalog
                    .options
                    .iter()
                    .find(|r| r.0 == *item && r.2 == main_prop)
                    .or_else(|| catalog.options.iter().find(|r| r.0 == *item && r.2 == 6))
                    .or_else(|| catalog.options.iter().find(|r| r.0 == *item && r.2 == 5))
                    .or_else(|| {
                        let mut rows = catalog.options.iter().filter(|r| r.0 == *item);
                        match (rows.next(), rows.next()) {
                            (Some(only), None) => Some(only),
                            _ => None,
                        }
                    })
                    .ok_or("")?;
                const MAX_ROLLS_PER_ITEM: usize = 9;
                let wanted: Vec<(u32, f32)> = subs.into_iter().filter(|(prop, _)| *prop != option.2).collect();
                let mut rolls = Vec::new();
                let exact_subs: Vec<_> = wanted.iter().map(|&(prop, value)| (prop, value.to_bits())).collect();
                for (sub_index, (prop, value)) in wanted.iter().copied().enumerate() {
                    let reserve = wanted[sub_index + 1..].iter().filter(|(_, value)| *value > 0.0).count();
                    let capacity = MAX_ROLLS_PER_ITEM.saturating_sub(rolls.len() + reserve);
                    let (more, _) = approximate_sub_rolls(catalog, prop, f64::from(value), capacity, *item)?;
                    rolls.extend(more);
                }
                let key = if slot.is_some() {
                    ArtifactEdit::copies(*item)
                        .find(|key| {
                            self.roster
                                .artifact_edits
                                .binary_search_by_key(key, |edit| edit.item)
                                .is_err()
                        })
                        .ok_or("")?
                } else {
                    edits.retain(|e| e.item != *item);
                    *item
                };
                edits.push(ArtifactEdit {
                    exact_subs,
                    item: key,
                    main: option.1,
                    rolls,
                });
            }
            edits.sort_by_key(|e| e.item);
            if edits.len() > 4352 {
                return Err("");
            }
            let epoch = self.mutation_epoch.checked_add(1).ok_or("")?;
            self.roster.artifact_edits = edits.into();
            self.mutation_epoch = epoch;
            Ok(())
        }
    }
}

pub mod chat {
    use astralia_core::Vec3;
    use astralia_core::command::{GiveTarget, Parsed, Target};
    use astralia_core::domain::{ChatMessage, Event, SpawnedMonster};

    use astralia_protocol::resource::monsters::MonsterCatalog;
    use std::{collections::VecDeque, sync::Arc};
    pub const MAX_LIVE_MONSTERS: usize = astralia_core::domain::MAX_WORLD_ENEMIES;
    const HISTORY_LIMIT: usize = 64;
    const HISTORY_BYTE_LIMIT: usize = 32 * 1024;
    const FIRST_MONSTER_ENTITY: u32 = 2;
    pub enum Action {
        StaminaFull,
        StaminaConsumption(bool),
        NpcClear,
        UidWatermark(Option<String>),
        Npc(usize),
        SetMonsterElement(Option<astralia_core::domain::ProtagonistElement>),
        Spam,
        ScreenPreset(u8),
        Artifact {
            slot: u32,
            main: bool,
            prop: u32,
            value: Option<f32>,
        },
        ArtifactSet {
            set: u32,
            main: u32,
            subs: [(u32, f32); 4],
        },
        ArtifactPiece {
            set: u32,
            slot: u32,
            main: u32,
            subs: [(u32, f32); 4],
        },
        Clear(char),
        SpawnSet(u8),
        Help,
        Training(astralia_core::command::TrainingSetting),
        GiveItem {
            id: u32,
            count: u32,
        },
        GiveItems,
        GiveArtifacts,
        GiveWeapons {
            level: Option<u16>,
            id: Option<u32>,
            maximum: bool,
            refinement: u8,
            count: u16,
        },
        Position,
        Spawn(Vec<SpawnedMonster>),

        Kill(bool),
        Give {
            target: GiveTarget,
            maximum: bool,
            constellation: u8,
        },
        Status(astralia_core::command::StatusRequest),
        Teleport {
            position: Vec3,
            scene: Option<u32>,
        },
        Warp {
            scene: u32,
            position: Vec3,
            rotation: Option<Vec3>,
            dungeon_id: u32,
            special_tags: &'static [u32],
        },
        Energy {
            enabled: bool,
        },
        EnergyFull,
        SkillCooldown {
            enabled: bool,
        },
        GodMode {
            enabled: bool,
        },
    }
    #[derive(Debug, Default)]
    pub struct Chat {
        pub language: astralia_core::replies::Language,
        pub element_locks: std::collections::BTreeMap<u32, astralia_core::domain::ProtagonistElement>,
        pub artifacts: Option<&'static astralia_protocol::resource::artifacts::Catalog>,
        pub avatar_catalog: Option<Arc<astralia_protocol::resource::avatars::AvatarCatalog>>,
        pub warp_destination: Option<fn(u32) -> Option<astralia_core::domain::TransferPoint>>,
        pub initial_avatar: u32,
        pub weapons: Option<Arc<astralia_protocol::resource::weapons::WeaponCatalog>>,
        history: VecDeque<ChatMessage>,
        history_bytes: usize,
        last_request: Option<u32>,
        sequence: u32,
        pub catalog: Option<Arc<MonsterCatalog>>,
        pub spawned: Vec<SpawnedMonster>,
        pub(crate) quest_encounter: Option<(u32, u32)>,
        pub(crate) quest_wave: Option<(u32, Vec<u32>)>,
        pub(crate) spawn_slots: std::collections::BTreeMap<u8, Vec<u32>>,
        pub health: std::collections::BTreeMap<u32, f32>,
        pub godmode: bool,
        pub(crate) legends: super::legends::LegendState,
        pub next_entity: u32,
    }
    impl Chat {
        pub fn new() -> Self {
            Self::default()
        }
        pub fn append(&mut self, from_player: bool, text: String) -> Option<ChatMessage> {
            if (!from_player && text.is_empty()) || text.len() > astralia_core::command::MAX_TEXT_BYTES {
                return None;
            }
            self.sequence = self.sequence.checked_add(1)?;
            let message = ChatMessage {
                from_player,
                sequence: self.sequence,
                text,
            };
            while self.history.len() == HISTORY_LIMIT
                || self.history_bytes + message.text.len() > HISTORY_BYTE_LIMIT
            {
                if let Some(old) = self.history.pop_front() {
                    self.history_bytes -= old.text.len();
                } else {
                    break;
                }
            }
            self.history_bytes += message.text.len();
            self.history.push_back(message.clone());
            Some(message)
        }
        pub fn history(&self) -> Event {
            Event::ChatHistory {
                messages: self.history.iter().cloned().collect(),
            }
        }
        pub fn prepare(&mut self, sequence: u32, text: &str, at: Vec3) -> Result<Option<Action>, &'static str> {
            self.prepare_parsed(sequence, text, at, astralia_core::command::parse(text))
        }
        pub(super) fn prepare_parsed(
            &mut self,
            sequence: u32,
            text: &str,
            at: Vec3,
            parsed: Result<Parsed, &'static str>,
        ) -> Result<Option<Action>, &'static str> {
            if sequence == 0 {
                return Err("");
            }
            if self.last_request.is_some_and(|previous| {
                let delta = sequence.wrapping_sub(previous);
                delta == 0 || delta >= 1 << 31
            }) {
                return Ok(None);
            }
            self.last_request = Some(sequence);
            let parsed = parsed?;
            let spec = match parsed {
                Parsed::Quest(_) => return Err("disabled"),
                Parsed::Help => return Ok(Some(Action::Help)),
                Parsed::StaminaFull => return Ok(Some(Action::StaminaFull)),
                Parsed::StaminaConsumption(v) => return Ok(Some(Action::StaminaConsumption(v))),
                Parsed::NpcClear => return Ok(Some(Action::NpcClear)),
                Parsed::UidWatermark => {
                    return Ok(Some(Action::UidWatermark(astralia_core::command::parse_uid_watermark(
                        text,
                    )?)));
                }
                Parsed::Npc { index } => return Ok(Some(Action::Npc(index))),
                Parsed::SetMonsterElement(v) => return Ok(Some(Action::SetMonsterElement(v))),
                Parsed::Spam => return Ok(Some(Action::Spam)),
                Parsed::ScreenPreset(v) => return Ok(Some(Action::ScreenPreset(v))),
                Parsed::Artifact {
                    slot,
                    main,
                    prop,
                    value,
                } => {
                    return Ok(Some(Action::Artifact {
                        slot,
                        main,
                        prop,
                        value,
                    }));
                }
                Parsed::ArtifactSet { set, main, subs } => return Ok(Some(Action::ArtifactSet { set, main, subs })),
                Parsed::ArtifactPiece { set, slot, main, subs } => {
                    return Ok(Some(Action::ArtifactPiece { set, slot, main, subs }));
                }
                Parsed::Clear { kind } => return Ok(Some(Action::Clear(kind))),
                Parsed::Training(v) => return Ok(Some(Action::Training(v))),
                Parsed::GiveItem { id, count } => return Ok(Some(Action::GiveItem { id, count })),
                Parsed::GiveItems => return Ok(Some(Action::GiveItems)),
                Parsed::GiveArtifacts => return Ok(Some(Action::GiveArtifacts)),
                Parsed::GiveWeapons {
                    level,
                    id,
                    maximum,
                    refinement,
                    count,
                } => {
                    return Ok(Some(Action::GiveWeapons {
                        level,
                        id,
                        maximum,
                        refinement,
                        count,
                    }));
                }
                Parsed::Give {
                    target,
                    maximum,
                    constellation,
                } => {
                    return Ok(Some(Action::Give {
                        target,
                        maximum,
                        constellation,
                    }));
                }
                Parsed::Status(v) => return Ok(Some(Action::Status(v))),
                Parsed::GodMode { enabled } => return Ok(Some(Action::GodMode { enabled })),
                Parsed::SpawnSet(slot) => {
                    if self.spawned.is_empty() || self.spawned.len() > MAX_LIVE_MONSTERS {
                        return Err("unavailable");
                    }
                    self.spawn_slots
                        .insert(slot, self.spawned.iter().map(|m| m.monster_id).collect());
                    return Ok(Some(Action::SpawnSet(slot)));
                }
                Parsed::SpawnSlotClear(slot) => {
                    self.spawn_slots.remove(&slot);
                    return Ok(Some(Action::SpawnSet(slot)));
                }
                Parsed::Kill { all } => return Ok(Some(Action::Kill(all))),
                Parsed::Position => return Ok(Some(Action::Position)),
                Parsed::Teleport { x, y, z, scene } => {
                    if let (Some(resolve), Some(id)) = (self.warp_destination, scene) {
                        resolve(id).ok_or("unavailable")?;
                    }
                    return Ok(Some(Action::Teleport {
                        position: Vec3 { x, y, z },
                        scene,
                    }));
                }
                Parsed::Warp { scene } => {
                    let row = astralia_protocol::resource::warp::scene(scene);
                    let arrival = self.warp_destination.and_then(|resolve| resolve(scene));
                    let vector = |[x, y, z]: [f32; 3]| Vec3 { x, y, z };
                    let position = row
                        .and_then(|r| r.position)
                        .map(vector)
                        .or_else(|| arrival.as_ref().map(|p| p.position))
                        .ok_or("unavailable")?;
                    let rotation = row
                        .and_then(|r| r.rotation)
                        .map(vector)
                        .or_else(|| arrival.map(|p| p.rotation));
                    return Ok(Some(Action::Warp {
                        scene,
                        position,
                        rotation,
                        dungeon_id: row.map_or(0, |r| r.dungeon_id),
                        special_tags: row.map_or(&[], |r| r.special_tags.as_slice()),
                    }));
                }
                Parsed::Energy { enabled } => return Ok(Some(Action::Energy { enabled })),
                Parsed::EnergyFull => return Ok(Some(Action::EnergyFull)),
                Parsed::SkillCooldown { enabled } => return Ok(Some(Action::SkillCooldown { enabled })),
                Parsed::Spawn(spec) => spec,
            };
            let saved = if let Target::Slot(slot) = spec.target {
                Some(self.spawn_slots.get(&slot).filter(|v| !v.is_empty()).ok_or("empty")?)
            } else {
                None
            };
            let total = usize::from(spec.count) * saved.map_or(1, |v| v.len());
            if self.spawned.len() + total > MAX_LIVE_MONSTERS {
                return Err("limit");
            }
            let catalog = self.catalog.as_ref().ok_or("unavailable")?;
            if let Target::Id(id) = spec.target
                && catalog.get(id).is_none()
            {
                return Err("unavailable");
            }
            let next = self.next_entity.max(FIRST_MONSTER_ENTITY);
            if next.checked_add(total as u32).is_none() {
                return Err("unavailable");
            }
            let mut rows = Vec::with_capacity(total);
            for i in 0..total {
                let id = match spec.target {
                    Target::Id(id) => id,
                    Target::Slot(_) => saved.unwrap()[i % saved.unwrap().len()],
                    Target::Random => {
                        let ids = catalog.hostile_ids.as_slice();
                        if ids.is_empty() {
                            return Err("unavailable");
                        }
                        ids[rand::random_range(0..ids.len())]
                    }
                };
                let stats = catalog.stats(id, spec.level).ok_or("unavailable")?;
                if stats[0] <= 0. {
                    return Err("unavailable");
                }
                let positions: Vec<_> = rows.iter().map(|r: &SpawnedMonster| r.position).collect();
                let position = nearby_spawn_position(at, spec.count, &positions);
                if !position.within_bounds(astralia_core::MAX_TRANSFORM_COMPONENT) {
                    return Err("unavailable");
                }
                rows.push(SpawnedMonster {
                    entity_id: next + i as u32,
                    monster_id: id,
                    level: spec.level,
                    position,
                    stats,
                });
            }
            Ok(Some(Action::Spawn(rows)))
        }
    }

    pub(crate) fn npc_grid_position(at: Vec3, index: usize) -> Vec3 {
        Vec3 {
            x: at.x + ((index % 12) as f32 - 5.5) * 3.0,
            y: at.y,
            z: at.z + ((index / 12) as f32 - 5.5) * 3.0,
        }
    }

    pub(crate) fn nearby_spawn_position(at: Vec3, count: u8, existing: &[Vec3]) -> Vec3 {
        if count == 1 {
            return Vec3 { z: at.z + 3.0, ..at };
        }
        let mut best = at;
        let mut clearance = -1.0f32;
        for _ in 0..64 {
            let angle = rand::random_range(0.0..std::f32::consts::TAU);
            let radius = rand::random_range(9.0f32..144.0).sqrt();
            let candidate = Vec3 {
                x: at.x + radius * angle.cos(),
                y: at.y,
                z: at.z + radius * angle.sin(),
            };
            let distance = existing
                .iter()
                .map(|p| (p.x - candidate.x).powi(2) + (p.z - candidate.z).powi(2))
                .fold(f32::INFINITY, f32::min);
            if distance > clearance {
                best = candidate;
                clearance = distance;
            }
            if distance >= 9.0 {
                return candidate;
            }
        }
        best
    }
}

mod training {
    use crate::world::{World, chat::MAX_LIVE_MONSTERS};
    use astralia_core::MAX_TRANSFORM_COMPONENT;
    use astralia_core::domain::{
        CombatHitEvidence, Event, PlacementEntity, SpawnedMonster, TrainingContributor, TrainingReaction,
        TrainingSnapshot, TrainingTarget,
    };
    use std::time::{Duration, Instant};

    #[derive(Debug)]
    pub(crate) struct ReturnRoster {
        pub(crate) entity: u32,
        pub(crate) scene: u32,
        pub(crate) position: astralia_core::Vec3,
        pub(crate) rotation: astralia_core::Vec3,
        selected: u32,
        team: [u32; 4],
        current_team: u32,
        saved_teams: [[u32; 4]; 4],
        all_owned: bool,
    }

    impl ReturnRoster {
        pub(crate) fn restore(&self, roster: &mut astralia_core::domain::RosterPolicy) {
            roster.selected = self.selected;
            roster.team = self.team;
            roster.current_team = self.current_team;
            roster.saved_teams = self.saved_teams;
            roster.all_owned = self.all_owned;
        }
    }

    #[derive(Debug)]
    pub(crate) struct Run {
        scene: u32,
        target: u32,
        first_hit: Option<Instant>,
        next_update: Instant,
        damage: f64,
        hits: u64,
        max_hit: f32,
        contributors: [TrainingContributor; 5],
        buckets: [(u64, f64); 50],
        peak_second: f64,
    }

    impl Run {
        fn snapshot(&self, now: Instant, active: bool) -> Event {
            let elapsed_ms = self.first_hit.map_or(0, |start| {
                u64::try_from(now.saturating_duration_since(start).as_millis())
                    .unwrap_or(u64::MAX)
                    .max(1)
            });
            let bucket = elapsed_ms / 100;
            let recent_damage: f64 = self
                .buckets
                .iter()
                .filter(|&&(stamp, _)| bucket.saturating_sub(stamp) < 50)
                .map(|&(_, damage)| damage)
                .sum();
            Event::TrainingUpdated(TrainingSnapshot {
                scene: self.scene,
                target: self.target,
                active,
                elapsed_ms,
                damage: self.damage,
                hits: self.hits,
                max_hit: self.max_hit,
                recent_dps: recent_damage / (elapsed_ms.clamp(100, 5000) as f64 / 1000.0),
                peak_second: self.peak_second,
                contributors: self.contributors,
            })
        }

        pub(crate) fn record(&mut self, defender: u32, damage: f32, now: Instant) -> bool {
            if defender != self.target || !damage.is_finite() || damage <= 0.0 {
                return false;
            }
            self.damage += f64::from(damage);
            self.hits = self.hits.saturating_add(1);
            self.max_hit = self.max_hit.max(damage);
            let elapsed = now
                .saturating_duration_since(*self.first_hit.get_or_insert(now))
                .as_millis()
                / 100;
            let stamp = u64::try_from(elapsed).unwrap_or(u64::MAX);
            let slot = &mut self.buckets[(elapsed % self.buckets.len() as u128) as usize];
            if slot.0 != stamp {
                *slot = (stamp, 0.0);
            }
            slot.1 += f64::from(damage);
            self.peak_second = self.peak_second.max(
                self.buckets
                    .iter()
                    .filter(|&&(time, _)| stamp.saturating_sub(time) < 10)
                    .map(|&(_, amount)| amount)
                    .sum(),
            );
            true
        }
    }

    impl World {
        pub(crate) fn leave_training_roster(&mut self) {
            if let Some(saved) = self.training_roster.take() {
                self.chat.godmode = false;
                self.entity_id = saved.entity;
                saved.restore(&mut self.roster);
            }
        }

        pub fn enter_training_stage(&mut self, destination: astralia_core::domain::TransferPoint) -> bool {
            let Some(position) = self.entities.position(self.avatar) else {
                return false;
            };
            let Some(rotation) = self.entities.rotation(self.avatar) else {
                return false;
            };
            let saved = ReturnRoster {
                entity: self.entity_id,
                scene: self.scene_id(),
                position,
                rotation,
                selected: self.roster.selected,
                team: self.roster.team,
                current_team: self.roster.current_team,
                saved_teams: self.roster.saved_teams,
                all_owned: self.roster.all_owned,
            };
            let previous = self.training_roster.take();
            if !self.transfer(destination) {
                self.training_roster = previous;
                return false;
            }
            self.training_roster = Some(previous.unwrap_or(saved));
            self.chat.godmode = true;
            self.roster.all_owned = true;
            true
        }

        pub fn attribute_training_hit(
            &mut self,
            defender: u32,
            source: Option<u32>,
            damage: f32,
            evidence: Option<CombatHitEvidence>,
        ) {
            if !damage.is_finite() || damage <= 0.0 {
                return;
            }
            let Some(run) = self.training.as_mut().filter(|run| run.target == defender) else {
                return;
            };
            let index = source
                .filter(|id| *id != 0)
                .and_then(|id| {
                    run.contributors[..4]
                        .iter()
                        .position(|row| row.entity == id)
                        .or_else(|| run.contributors[..4].iter().position(|row| row.entity == 0))
                        .map(|index| {
                            run.contributors[index].entity = id;
                            index
                        })
                })
                .unwrap_or(4);
            let row = &mut run.contributors[index];
            row.damage += f64::from(damage);
            row.hits = row.hits.saturating_add(1);
            if let Some(hit) = evidence {
                if hit.critical {
                    row.critical = row.critical.saturating_add(1);
                }
                if let Some(reaction) = TrainingReaction::from_evidence(hit) {
                    let count = &mut row.reactions[reaction as usize];
                    *count = count.saturating_add(1);
                }
            }
        }

        pub fn start_training(
            &mut self,
            target: TrainingTarget,
            now: Instant,
            events: &mut Vec<Event>,
        ) -> Result<(), &'static str> {
            if target.scene != self.scene_id()
                || !target.position.within_bounds(MAX_TRANSFORM_COMPONENT)
                || !target.rotation.within_bounds(MAX_TRANSFORM_COMPONENT)
            {
                return Err("");
            }
            if self.training.is_some() {
                return Ok(());
            }
            if self.chat.spawned.len() >= MAX_LIVE_MONSTERS {
                return Err("");
            }
            let stats = self
                .chat
                .catalog
                .as_ref()
                .and_then(|catalog| catalog.stats(target.monster, target.level))
                .filter(|stats| stats[0] > 0.0 && stats.iter().all(|value| value.is_finite()))
                .ok_or("")?;
            let entity = self.chat.next_entity.max(2);
            let next = entity.checked_add(1).ok_or("")?;
            self.entities
                .insert(entity, target.position, target.rotation)
                .ok_or("")?;
            self.chat.next_entity = next;
            let monster = SpawnedMonster {
                entity_id: entity,
                monster_id: target.monster,
                level: target.level,
                position: target.position,
                stats,
            };
            self.chat.spawned.push(monster);
            let run = Run {
                scene: target.scene,
                target: entity,
                first_hit: None,
                next_update: now + Duration::from_millis(500),
                damage: 0.0,
                hits: 0,
                max_hit: 0.0,
                contributors: [TrainingContributor::default(); 5],
                buckets: [(0, 0.0); 50],
                peak_second: 0.0,
            };
            events.push(run.snapshot(now, true));
            events.push(Event::WorldPlacements {
                scene: target.scene,
                added: vec![PlacementEntity::Monster {
                    monster,
                    rotation: target.rotation,
                    current_health: None,
                    pose: 0,
                    ai_config: 0,
                    route: 0,
                }],
                removed: Vec::new(),
            });
            self.training = Some(run);
            Ok(())
        }

        pub fn stop_training(&mut self, scene: u32, now: Instant, events: &mut Vec<Event>) {
            if scene != self.scene_id() {
                return;
            }
            let Some(run) = self.training.take() else {
                return;
            };
            let maximum = self
                .chat
                .spawned
                .iter()
                .find(|monster| monster.entity_id == run.target)
                .map(|monster| monster.stats[0]);
            self.chat.spawned.retain(|monster| monster.entity_id != run.target);
            self.chat.health.remove(&run.target);
            if let Some(handle) = self.entities.handle_by_id(run.target) {
                self.entities.remove(handle);
                if let Some(maximum) = maximum {
                    events.push(Event::MonsterHealthChanged {
                        entity: run.target,
                        current: 0.0,
                        maximum,
                        killed: true,
                        defeated: None,
                    });
                }
            }
            events.push(run.snapshot(now, false));
        }

        pub fn tick_training(&mut self, now: Instant, events: &mut Vec<Event>) {
            let Some(run) = self.training.as_mut() else {
                return;
            };
            if self.entities.handle_by_id(run.target).is_none() {
                let scene = run.scene;
                self.stop_training(scene, now, events);
            } else if now >= run.next_update {
                events.push(run.snapshot(now, true));
                run.next_update = now + Duration::from_millis(500);
            }
        }
    }
}

mod gacha {
    use crate::world::World;
    use astralia_core::domain::Event;
    use std::collections::BTreeMap;
    #[derive(Debug)]
    pub struct WishOffer {
        pub schedule: u32,
        pub kind: u32,
        pub featured: u32,
        pub cost_item: u32,
    }

    impl WishOffer {
        pub fn catalog() -> std::sync::Arc<[Self]> {
            astralia_protocol::canonical::gacha::info()
                .banners
                .into_iter()
                .flat_map(|banner| {
                    let count = if banner.uses_featured_pool() {
                        banner.five_stars.len()
                    } else {
                        1
                    };
                    banner
                        .five_stars
                        .into_iter()
                        .take(count)
                        .map(move |featured| WishOffer {
                            schedule: banner.schedule,
                            kind: banner.kind,
                            featured,
                            cost_item: banner.cost_item,
                        })
                })
                .collect()
        }
    }
    impl World {
        pub fn do_gacha(&mut self, schedule_id: u32, gacha_type: u32, times: u32, random: u32) -> Event {
            self.do_gacha_with_catalog(schedule_id, gacha_type, times, random, None)
        }

        pub fn do_gacha_with_catalog(
            &mut self,
            schedule_id: u32,
            gacha_type: u32,
            times: u32,
            random: u32,
            catalog: Option<&[WishOffer]>,
        ) -> Event {
            let fail = |retcode| Event::DoGachaDone {
                schedule_id,
                gacha_type,
                times,
                retcode,
                rewards: vec![],
            };
            let available;
            let catalog = if let Some(rows) = catalog {
                rows
            } else {
                available = WishOffer::catalog();
                &available
            };
            let pool: Vec<_> = catalog
                .iter()
                .filter(|b| b.schedule == schedule_id && b.kind == gacha_type)
                .collect();
            let Some(banner) = pool.first() else {
                return fail(1403);
            };
            if pool.iter().any(|other| other.cost_item != banner.cost_item) {
                return fail(1403);
            }
            use rand::seq::IndexedRandom;
            let mut rng = rand::rng();
            if !matches!(times, 1 | 10) {
                return fail(1404);
            };
            if random != 12345 {
                return fail(1402);
            };
            let mut roster = self.roster.clone();
            let mut materials: BTreeMap<_, _> = roster.materials.iter().copied().collect();
            let cost_item = banner.cost_item;
            let Some(balance) = materials.get(&cost_item).copied().unwrap_or(0).checked_sub(times) else {
                return fail(1405);
            };
            materials.insert(cost_item, balance);
            let mut rewards = vec![];
            for _ in 0..times {
                let Some(offer) = pool.choose(&mut rng) else {
                    return fail(1403);
                };
                let id = offer.featured;
                roster.gacha_state[0] = 0;
                roster.gacha_state[1] = 0;
                rewards.push((id, true, vec![]));
                roster.gacha_state[3] = roster.gacha_state[3].saturating_add(1);
            }
            roster.materials = materials.into_iter().filter(|(_, n)| *n > 0).collect::<Vec<_>>().into();
            if !roster.valid() {
                return fail(617);
            };
            let Some(epoch) = self.mutation_epoch.checked_add(1) else {
                return fail(617);
            };
            self.roster = roster;
            self.mutation_epoch = epoch;
            Event::DoGachaDone {
                schedule_id,
                gacha_type,
                times,
                retcode: 0,
                rewards,
            }
        }
    }
}

pub use gacha::WishOffer;
mod legends;
mod placements {
    use crate::settings::current as runtime_rules;
    use crate::world::World;
    use astralia_core::Vec3;
    use astralia_core::domain::{
        Event, FIRST_FIXED_PLACEMENT_INSTANCE, PlacementChestUnlock, PlacementEntity, PlacementEntityKey,
        PlacementGatherError, SpawnedMonster,
    };
    use astralia_protocol::resource::world_placements::{Catalog, Kind, Placement, ScriptedLoot};
    use std::{
        collections::{BTreeMap, BTreeSet},
        sync::Arc,
        time::{Duration, Instant},
    };

    const FIELD_OPEN_ANIMATION: Duration = Duration::from_millis(2800);
    const DROP_VISIBILITY_DISTANCE: f32 = 64.0;
    const FIELD_DROP_LIFETIME: Duration = Duration::from_secs(5 * 60);

    fn distance_squared(a: Vec3, b: Vec3) -> f32 {
        (a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)
    }

    #[derive(Debug, Clone)]
    struct DailyPlatformState {
        task: u32,
        group: u32,
        config: u32,
        route_id: u32,
        is_started: bool,
        point_idx: usize,
        position: Vec3,
        last_tick: Instant,
    }

    #[derive(Debug, Default)]
    pub(super) struct Stream {
        catalog: Option<Arc<Catalog>>,
        visible: BTreeSet<usize>,
        defeated: BTreeSet<usize>,
        gathered: BTreeSet<usize>,
        unlocked_chests: BTreeSet<usize>,
        pending_chest_unlocks: BTreeMap<usize, u32>,
        visible_drops: BTreeSet<u32>,
        drop_expiry: BTreeMap<u32, Instant>,
        next_drop_offset: u32,
        pending_reward_events: Vec<Event>,
        monster_energy_lowest_hp: BTreeMap<u32, f32>,
        pending_removals: BTreeMap<usize, (Instant, bool)>,
        pending_refresh: BTreeMap<usize, Instant>,
        defeated_bosses: BTreeMap<usize, (Instant, Instant)>,
        gadget_health: BTreeMap<usize, f32>,
        elemental_gadget_states: BTreeMap<usize, u32>,
        wave_dirty: bool,
        activated: BTreeSet<usize>,
        last: Option<(u32, i32, i32)>,
        world_level: u32,
        arrival: Option<astralia_core::Vec3>,
        daily_encounters: BTreeMap<u32, Vec<PlacementEntityKey>>,
        daily_commission_boards: BTreeMap<u32, (u64, u64)>,
        daily_monster_sources: BTreeMap<u32, (u32, u32, u32)>,
        daily_gadget_sources: BTreeMap<u32, (u32, u32, u32, u32)>,
        daily_gadget_health: BTreeMap<u32, (f32, f32)>,
        daily_defeated_configs: BTreeSet<(u32, u32, u32)>,
        daily_entered_regions: BTreeSet<(u32, u32, u32)>,
        daily_group_states: BTreeMap<(u32, u32), crate::script::GroupScriptState>,
        daily_challenge_targets: BTreeMap<(u32, u32), DailyChallengeProgress>,
        daily_scripted_challenges: BTreeSet<(u32, u32)>,
        daily_challenge_modes: BTreeSet<u32>,
        daily_target_gadgets: BTreeMap<u32, u32>,
        daily_scripts: BTreeMap<(u32, u32), Arc<str>>,
        daily_routes: BTreeMap<u32, astralia_core::domain::DailyRoute>,
        daily_worktops: BTreeMap<(u32, u32, u32), Vec<u32>>,
        daily_platforms: BTreeMap<u32, DailyPlatformState>,
        daily_timers: BTreeMap<(u32, u32, String), Instant>,
        daily_pending_events: Vec<Event>,
        daily_reinforcements: BTreeMap<(u32, u32, u32), (Instant, astralia_core::domain::DailyMonsterPlacement)>,
        daily_object_spawns: Vec<(u32, astralia_core::domain::DailyObjectPlacement)>,
        daily_pending_removals: BTreeMap<u32, Instant>,
    }

    #[derive(Debug)]
    struct DailyChallengeProgress {
        index: u32,
        current: u32,
        target: u32,
        deadline: Option<Instant>,
    }

    fn key(index: usize, kind: Kind) -> PlacementEntityKey {
        PlacementEntityKey {
            instance: FIRST_FIXED_PLACEMENT_INSTANCE + index as u32,
            monster: kind == Kind::Monster,
            npc: false,
        }
    }

    fn roll_loot_count(rng: &mut impl rand::Rng, [min, max]: [u16; 2], round_up: Option<f64>) -> u16 {
        match round_up {
            Some(chance) => {
                if rng.random_bool(chance) {
                    max
                } else {
                    min
                }
            }
            None => rng.random_range(min..=max),
        }
    }

    fn roll_scripted_loot(
        rule: &ScriptedLoot,
        rng: &mut impl rand::Rng,
        budget: &mut u32,
        rewards: &mut Vec<(u32, u32)>,
    ) -> Option<()> {
        *budget = budget.checked_sub(1)?;
        match rule {
            ScriptedLoot::Nothing => {}
            ScriptedLoot::Item { id, count, round_up } => {
                let count = roll_loot_count(rng, *count, *round_up);
                if count != 0 {
                    rewards.push((*id, u32::from(count)));
                }
            }
            ScriptedLoot::Table {
                mode,
                count,
                round_up,
                entries,
            } => {
                let draws = roll_loot_count(rng, *count, *round_up);
                if *mode == 0 {
                    let total: u32 = entries.iter().map(|entry| entry.weight).sum();
                    for _ in 0..draws {
                        let mut ticket = rng.random_range(0..total);
                        for entry in entries {
                            if ticket < entry.weight {
                                roll_scripted_loot(&entry.drop, rng, budget, rewards)?;
                                break;
                            }
                            ticket -= entry.weight;
                        }
                    }
                } else {
                    for _ in 0..draws {
                        for entry in entries {
                            if rng.random_range(0..10_000) < entry.weight {
                                roll_scripted_loot(&entry.drop, rng, budget, rewards)?;
                            }
                        }
                    }
                }
            }
        }
        Some(())
    }

    pub fn roll_chest_loot(rule: &ScriptedLoot) -> Option<std::collections::BTreeMap<u32, u32>> {
        let mut rewards = Vec::new();
        roll_scripted_loot(rule, &mut rand::rng(), &mut 4096, &mut rewards)?;
        let mut totals = std::collections::BTreeMap::<u32, u32>::new();
        for (id, count) in rewards {
            let total = totals.entry(id).or_default();
            *total = total.checked_add(count)?;
        }
        (!totals.is_empty()).then_some(totals)
    }

    impl World {
        pub(super) fn is_fixed_placement_monster(&self, entity: u32) -> bool {
            let Some(index) = entity.checked_sub(FIRST_FIXED_PLACEMENT_INSTANCE).map(|id| id as usize) else {
                return false;
            };
            self.placements.visible.contains(&index)
                && self
                    .placements
                    .catalog
                    .as_ref()
                    .and_then(|catalog| catalog.entries().get(index))
                    .is_some_and(|row| row.kind == Kind::Monster && row.scene == self.scene_id())
        }

        pub fn bind_world_placements(&mut self, catalog: Arc<Catalog>) {
            self.placements.catalog = Some(catalog);
        }

        pub fn set_placement_context(
            &mut self,
            scene: u32,
            arrival: Option<astralia_core::Vec3>,
            world_level: u32,
            out: &mut Vec<Event>,
        ) {
            let Some(catalog) = self.placements.catalog.clone() else {
                return;
            };
            if scene != self.scene_id() {
                return;
            }

            if let Some(position) = arrival {
                self.placements.arrival = Some(position);
            }
            if self.placements.world_level == world_level {
                return;
            }
            self.placements.world_level = world_level;
            let Some(monsters) = self.chat.catalog.as_ref() else {
                return;
            };
            let mut added = Vec::new();
            let mut removed = Vec::new();
            for &index in &self.placements.visible {
                let row = &catalog.entries()[index];
                if row.kind != Kind::Monster || row.animal {
                    continue;
                }
                let key = key(index, row.kind);
                let Some(monster) = self.chat.spawned.iter_mut().find(|m| m.entity_id == key.instance) else {
                    continue;
                };
                let level = catalog.placement_level(row, world_level);
                if level == monster.level {
                    continue;
                }
                let Some(stats) = monsters.stats(row.id, level) else {
                    continue;
                };
                if let Some(health) = self.chat.health.get_mut(&key.instance) {
                    *health = (*health / monster.stats[0]) * stats[0];
                }
                monster.level = level;
                monster.stats = stats;
                removed.push(key);
                added.push(PlacementEntity::Monster {
                    monster: *monster,
                    rotation: row.rotation(),
                    current_health: self.chat.health.get(&key.instance).copied(),
                    pose: row.pose,
                    ai_config: row.ai_config,
                    route: row.route,
                });
            }
            if !added.is_empty() {
                out.push(Event::WorldPlacements { scene, added, removed });
            }
        }

        pub(super) fn placement_monster_defeated(&mut self, entity: u32) {
            if !self.stygian.state.active
                && let Some(monster) = self.chat.spawned.iter().find(|row| row.entity_id == entity).copied()
                && let Some(catalog) = self.placements.catalog.clone()
                && !catalog.has_boss_reward(self.scene_id(), monster.monster_id)
            {
                use rand::Rng;
                let mut rng = rand::rng();
                let mut rewards = Vec::new();
                if let Some(rule) = catalog.ranked_monster_drop(monster.monster_id, monster.level) {
                    if roll_scripted_loot(rule, &mut rng, &mut 4096, &mut rewards).is_none() {
                        rewards.clear();
                    }
                    rewards.retain(|&(item, _)| {
                        item == catalog.character_exp_item || self.supports_placement_reward(item)
                    });
                } else if let Some(table) = catalog.monster_drops.get(&monster.monster_id) {
                    rewards.extend(table.iter().filter_map(|&[item, low, high, start, end]| {
                        let ticket = rng.random_range(0..10_000);
                        (start <= ticket
                            && ticket < end
                            && low <= high
                            && (item == catalog.character_exp_item || self.supports_placement_reward(item)))
                        .then(|| (item, rng.random_range(low..=high)))
                    }));
                } else {
                }
                let mut experience = 0u32;
                rewards.retain(|&(item, count)| {
                    if item == catalog.character_exp_item {
                        experience = experience.saturating_add(count);
                        return false;
                    }
                    true
                });
                if experience > 0 {
                    self.placements
                        .pending_reward_events
                        .push(Event::FieldCharacterExperience { amount: experience });
                }
                let _ = self.stage_field_drops(&catalog, monster.position, &rewards);
            }
            self.placements.monster_energy_lowest_hp.remove(&entity);
            if let Some(index) = entity.checked_sub(FIRST_FIXED_PLACEMENT_INSTANCE).map(|id| id as usize)
                && self.placements.visible.remove(&index)
            {
                self.placements.defeated.insert(index);
                if let Some(catalog) = &self.placements.catalog {
                    if let Some((delay, lifetime)) = catalog
                        .entries()
                        .get(index)
                        .and_then(|row| catalog.boss_respawn(row.id))
                    {
                        let now = Instant::now();
                        let deadlines = (now + Duration::from_secs(delay), now + Duration::from_secs(lifetime));
                        for peer in std::iter::once(index).chain(catalog.linked_bosses(index).iter().copied()) {
                            if self.placements.defeated.contains(&peer) {
                                self.placements.defeated_bosses.insert(peer, deadlines);
                            }
                        }
                    }
                    self.placements.wave_dirty |= catalog.enemy_starts_wave(index);
                    for &chest in catalog.chests_waiting_on(index) {
                        if catalog
                            .chest_requirements(chest)
                            .iter()
                            .any(|suite| suite.iter().all(|enemy| self.placements.defeated.contains(enemy)))
                            && self.placements.unlocked_chests.insert(chest)
                            && self.placements.visible.contains(&chest)
                        {
                            self.placements
                                .pending_chest_unlocks
                                .entry(chest)
                                .or_insert(catalog.entries()[chest].state);
                        }
                    }
                }
            }
        }

        pub(super) fn stage_monster_energy(&mut self, entity: u32, previous: f32, current: f32, maximum: f32) {
            if !maximum.is_finite() || maximum <= 0. || !previous.is_finite() || !current.is_finite() {
                return;
            }
            let Some(monster) = self.chat.spawned.iter().find(|row| row.entity_id == entity) else {
                return;
            };
            let Some(catalog) = &self.placements.catalog else {
                return;
            };
            let Some(tables) = catalog.monster_energy_drops.get(&monster.monster_id) else {
                return;
            };
            let lowest = self
                .placements
                .monster_energy_lowest_hp
                .entry(entity)
                .or_insert(previous);
            let previous = *lowest;
            *lowest = current.min(previous);
            let mut rng = rand::rng();
            for table in tables {
                let threshold = maximum * table.threshold;
                if previous <= threshold || current > threshold {
                    continue;
                }
                let mut rewards = Vec::new();
                if roll_scripted_loot(&table.loot, &mut rng, &mut 4096, &mut rewards).is_none() {
                    continue;
                }
                for (item, count) in rewards {
                    let Some(spec) = catalog.energy_drop_items.get(&item) else {
                        continue;
                    };
                    self.placements.pending_reward_events.push(Event::FieldEnergyDrop {
                        item,
                        count,
                        gadget: spec.gadget,
                        element: spec.element.clone(),
                        matching: spec.matching,
                        other: spec.other,
                        position: monster.position,
                    });
                }
            }
        }

        pub fn publish_placement_chest_unlocks(&mut self, out: &mut Vec<Event>) {
            out.append(&mut self.placements.pending_reward_events);
            let Some(catalog) = &self.placements.catalog else {
                return;
            };
            let chests: Vec<_> = std::mem::take(&mut self.placements.pending_chest_unlocks)
                .into_iter()
                .filter(|(chest, _)| self.placements.visible.contains(chest))
                .map(|(index, previous_state)| {
                    let row = &catalog.entries()[index];
                    PlacementChestUnlock {
                        instance: key(index, Kind::Chest).instance,
                        gadget: catalog.placement_gadget_model(row),
                        previous_state,
                        interactive: self.can_collect_chest(catalog, row),
                    }
                })
                .collect();
            if !chests.is_empty() {
                out.push(Event::PlacementChestsUnlocked {
                    scene: self.scene_id(),
                    chests,
                });
            }
        }

        pub fn expire_placement_appearances(&mut self, now: Instant, out: &mut Vec<Event>) {
            out.append(&mut self.placements.pending_reward_events);
            let deadlines = &mut self.placements.drop_expiry;
            if deadlines.values().any(|&at| now >= at) {
                let mut drops = self.roster.field_drops.to_vec();
                drops.retain(|row| deadlines.get(&row.instance).is_none_or(|&at| now < at));
                deadlines.retain(|_, at| now < *at);
                self.roster.field_drops = drops.into();
                self.mutation_epoch = self.mutation_epoch.saturating_add(1);
            }
            self.publish_field_drops(out);
            self.publish_daily_reinforcements(now, out);
            let mut opened = Vec::new();
            let mut broken = Vec::new();
            let mut effects = Vec::new();
            let catalog = self.placements.catalog.as_ref();
            self.placements
                .pending_removals
                .retain(|&index, &mut (deadline, chest)| {
                    if now < deadline {
                        return true;
                    }
                    if chest
                        && self.placements.visible.contains(&index)
                        && let Some(ms) = catalog.and_then(|catalog| catalog.entries()[index].chest_effect_ms)
                    {
                        effects.push((index, ms));
                        return false;
                    }
                    if self.placements.visible.remove(&index) {
                        let instances = if chest { &mut opened } else { &mut broken };
                        instances.push(key(index, Kind::Gadget).instance);
                    }
                    false
                });
            for &(index, ms) in &effects {
                self.placements
                    .pending_removals
                    .insert(index, (now + Duration::from_millis(u64::from(ms)), false));
            }
            if !opened.is_empty() || !broken.is_empty() || !effects.is_empty() {
                out.push(Event::PlacementGadgetsExpired {
                    scene: self.scene_id(),
                    broken,
                    opened,
                    effects: effects
                        .into_iter()
                        .map(|(index, _)| key(index, Kind::Chest).instance)
                        .collect(),
                });
            }
            let mut refreshed = false;
            self.placements.pending_refresh.retain(|&index, &mut deadline| {
                if now < deadline || self.placements.pending_removals.contains_key(&index) {
                    return true;
                }
                refreshed |= self.placements.gathered.remove(&index);
                false
            });
            let scene = self.scene_id();
            let position = self.position();
            let nearby = (!self.placements.defeated_bosses.is_empty())
                .then_some(())
                .and_then(|_| self.placements.catalog.as_ref())
                .and_then(|catalog| {
                    let pos = position?;
                    Some(
                        catalog
                            .streaming_neighbors(catalog.streaming_cell(scene, pos))
                            .into_iter()
                            .collect::<BTreeSet<_>>(),
                    )
                });
            self.placements.defeated_bosses.retain(|index, (ready, deadline)| {
                if now < *deadline && (now < *ready || nearby.as_ref().is_none_or(|active| active.contains(index)))
                {
                    return true;
                }
                refreshed |= self.placements.defeated.remove(index);
                false
            });
            if refreshed || std::mem::take(&mut self.placements.wave_dirty) {
                self.stream_world_placements(true, out);
            }
        }

        pub fn release_field_boss(&mut self, instance: u32, out: &mut Vec<Event>) {
            let Some(index) = instance
                .checked_sub(FIRST_FIXED_PLACEMENT_INSTANCE)
                .map(|id| id as usize)
            else {
                return;
            };
            let peers = self
                .placements
                .catalog
                .as_ref()
                .map_or(&[][..], |catalog| catalog.linked_bosses(index));
            let mut changed = false;
            for defeated in std::iter::once(index).chain(peers.iter().copied()) {
                if self.placements.defeated_bosses.remove(&defeated).is_some() {
                    changed |= self.placements.defeated.remove(&defeated);
                }
            }
            if changed {
                self.stream_world_placements(true, out);
            }
        }

        pub fn is_damageable_placement(&self, instance: u32) -> bool {
            if self.placements.daily_gadget_health.contains_key(&instance) {
                return true;
            }
            instance
                .checked_sub(FIRST_FIXED_PLACEMENT_INSTANCE)
                .and_then(|index| self.placements.catalog.as_ref()?.entries().get(index as usize))
                .is_some_and(|row| row.scene == self.scene_id() && row.durability.is_some())
        }

        pub fn hit_placement_gadget(&mut self, instance: u32, damage: f32, now: Instant) -> Option<Event> {
            self.hit_placement_gadget_with_heavy(instance, damage, false, now)
        }

        pub fn hit_placement_gadget_with_heavy(
            &mut self,
            instance: u32,
            damage: f32,
            heavy: bool,
            now: Instant,
        ) -> Option<Event> {
            if let Some((current, maximum)) = self.placements.daily_gadget_health.get_mut(&instance) {
                let max = *maximum;
                let applied = if damage.is_finite() && damage > 0.0 {
                    damage
                } else if heavy {
                    (max * 0.34).max(1.0)
                } else {
                    (max * 0.12).max(1.0)
                };
                *current = (*current - applied).max(0.0);
                let cur = *current;
                if cur == 0.0 {
                    self.placements.daily_gadget_health.remove(&instance);
                    self.placements
                        .daily_pending_removals
                        .insert(instance, now + Duration::from_millis(600));
                }
                return Some(Event::PlacementGadgetDamaged {
                    scene: self.scene_id(),
                    instance,
                    current: cur,
                    maximum: max,
                });
            }
            let index = instance.checked_sub(FIRST_FIXED_PLACEMENT_INSTANCE)? as usize;
            if !self.placements.visible.contains(&index) || self.placements.gathered.contains(&index) {
                return None;
            }
            let catalog = self.placements.catalog.clone()?;
            let row = catalog.entries().get(index)?;
            if row.scene != self.scene_id() {
                return None;
            }
            let maximum = row.durability?;
            let applied = if damage.is_finite() && damage > 0.0 {
                damage
            } else if heavy {
                (maximum * 0.34).max(1.0)
            } else {
                (maximum * 0.12).max(1.0)
            };
            let health = self.placements.gadget_health.entry(index).or_insert(maximum);
            *health = (*health - applied).max(0.0);
            let current = *health;
            if current == 0.0 {
                self.deactivate_broken_placement(&catalog, index, now);
            }
            Some(Event::PlacementGadgetDamaged {
                scene: self.scene_id(),
                instance,
                current,
                maximum,
            })
        }

        pub(crate) fn reclaim_field_ice(&mut self, instances: &[u32], now: Instant) -> Vec<(u32, u32)> {
            let Some(catalog) = self.placements.catalog.clone() else {
                return vec![];
            };
            let Some(profile) = astralia_protocol::canonical::profile_resources::loaded() else {
                return vec![];
            };
            let Some(region) = &profile.snezhnaya_content else {
                return vec![];
            };
            let mut accepted = Vec::new();
            for &instance in instances {
                let Some(index) = instance.checked_sub(FIRST_FIXED_PLACEMENT_INSTANCE).map(|i| i as usize) else {
                    continue;
                };
                let Some(row) = catalog.entries().get(index) else {
                    continue;
                };
                if row.scene != self.scene_id()
                    || !self.placements.visible.contains(&index)
                    || self.placements.gathered.contains(&index)
                    || !matches!(row.kind, Kind::Gadget | Kind::Chest | Kind::Gather)
                    || !region.gauges.true_ice_refunds.contains_key(&row.id.to_string())
                {
                    continue;
                }
                self.deactivate_broken_placement(&catalog, index, now);
                self.placements.pending_removals.remove(&index);
                self.placements.visible.remove(&index);
                accepted.push((instance, row.id));
            }
            accepted
        }

        pub fn confirm_native_placement_break(&mut self, instance: u32, now: Instant) -> Option<Event> {
            if let Some((_, maximum)) = self.placements.daily_gadget_health.remove(&instance) {
                self.placements
                    .daily_pending_removals
                    .insert(instance, now + Duration::from_millis(300));
                return Some(Event::PlacementGadgetDamaged {
                    scene: self.scene_id(),
                    instance,
                    current: 0.0,
                    maximum,
                });
            }
            if self.placements.daily_gadget_sources.contains_key(&instance) {
                self.placements
                    .daily_pending_removals
                    .insert(instance, now + Duration::from_millis(300));
                return Some(Event::PlacementGadgetDamaged {
                    scene: self.scene_id(),
                    instance,
                    current: 0.0,
                    maximum: 1.0,
                });
            }
            let index = instance
                .checked_sub(FIRST_FIXED_PLACEMENT_INSTANCE)
                .map(|index| index as usize)?;
            let catalog = self.placements.catalog.clone()?;
            if self.placements.visible.contains(&index)
                && !self.placements.gathered.contains(&index)
                && let Some(row) = catalog.entries().get(index)
                && row.scene == self.scene_id()
                && (row.native_break || row.durability.is_some())
            {
                let maximum = row.durability.unwrap_or(1.0);
                self.deactivate_broken_placement(&catalog, index, now);
                return Some(Event::PlacementGadgetDamaged {
                    scene: self.scene_id(),
                    instance,
                    current: 0.0,
                    maximum,
                });
            }
            None
        }

        fn deactivate_broken_placement(&mut self, catalog: &Catalog, index: usize, now: Instant) {
            self.placements.gathered.insert(index);
            self.placements.gadget_health.remove(&index);
            for &chest in catalog.chests_waiting_on_destruction(index) {
                if self.placements.unlocked_chests.insert(chest) && self.placements.visible.contains(&chest) {
                    self.placements
                        .pending_chest_unlocks
                        .entry(chest)
                        .or_insert(catalog.entries()[chest].state);
                }
            }
            let row = &catalog.entries()[index];
            if row.item != 0 {
                use rand::Rng;
                let mut rng = rand::rng();
                let count: u32 = if row.durability.unwrap_or(0.0) >= 80.0 {
                    rng.random_range(1..=3)
                } else if row.durability.unwrap_or(0.0) >= 20.0 {
                    rng.random_range(1..=2)
                } else {
                    1
                };
                let origin = Vec3 {
                    x: row.position[0],
                    y: row.position[1] + 0.35,
                    z: row.position[2],
                };
                for i in 0..count {
                    let angle = (i as f32) * (std::f32::consts::TAU / (count as f32)) + rng.random_range(0.0..0.9);
                    let radius = if count == 1 { 0.25 } else { rng.random_range(0.55..1.15) };
                    let drop_pos = Vec3 {
                        x: origin.x + angle.cos() * radius,
                        y: origin.y,
                        z: origin.z + angle.sin() * radius,
                    };
                    if let Err(_) = self.stage_field_drops(catalog, drop_pos, &[(row.item, 1)]) {
                        break;
                    }
                }
            }
            let delay = row
                .despawn_ms
                .map_or(Duration::ZERO, |ms| Duration::from_millis(u64::from(ms)));
            self.placements.pending_removals.insert(index, (now + delay, false));
            if let Some(seconds) = row.refresh_seconds {
                self.placements
                    .pending_refresh
                    .insert(index, now + Duration::from_secs(u64::from(seconds)));
            }
        }
        fn placement_gadget_state(&self, index: usize, source_state: u32) -> u32 {
            if self.placements.unlocked_chests.contains(&index) {
                return 0;
            }
            self.placements
                .elemental_gadget_states
                .get(&index)
                .copied()
                .unwrap_or(source_state)
        }

        pub fn execute_placement_elemental_gadget_lua(&mut self, instance: u32, params: [i32; 3]) -> Event {
            let scene = self.scene_id();
            let result = (|| {
                let index = instance.checked_sub(FIRST_FIXED_PLACEMENT_INSTANCE)? as usize;
                let catalog = self.placements.catalog.as_ref()?;
                let row = catalog.entries().get(index)?;
                if row.scene != scene
                    || row.kind == Kind::Monster
                    || !self.placements.visible.contains(&index)
                    || self.placements.gathered.contains(&index)
                {
                    return None;
                }
                let current = self.placement_gadget_state(index, row.state);
                let next = if let Some(rules) = catalog.elemental_gadgets.get(&row.id) {
                    let unique = |source| {
                        let targets = rules
                            .iter()
                            .filter(|rule| rule.params == Some(params) && rule.from == Some(source))
                            .map(|rule| rule.to)
                            .collect::<BTreeSet<_>>();
                        if targets.len() == 1 {
                            targets.first().copied()
                        } else {
                            None
                        }
                    };
                    unique(current).or_else(|| {
                        rules
                            .iter()
                            .any(|rule| rule.params == Some(params) && rule.to == current)
                            .then_some(current)
                    })?
                } else {
                    let fire = catalog.cooking_fires.get(&row.id)?;
                    if current != fire.unlit && current != fire.lit {
                        return None;
                    }
                    if params == fire.ignite {
                        fire.lit
                    } else if fire.extinguish == Some(params) {
                        fire.unlit
                    } else {
                        return None;
                    }
                };
                let changed = (current != next)
                    .then(|| self.set_elemental_gadget_state(index, next))
                    .flatten();
                Some(changed)
            })();
            Event::PlacementElementalGadgetLua {
                scene,
                instance,
                accepted: result.is_some(),
                changed: result.flatten(),
            }
        }

        fn set_elemental_gadget_state(&mut self, index: usize, next: u32) -> Option<(u32, bool)> {
            let catalog = self.placements.catalog.as_ref()?;
            let row = catalog.entries().get(index)?;
            let interactive = self.elemental_gadget_interactive(catalog, row, next);
            let previous = self.placement_gadget_state(index, row.state);
            self.placements.elemental_gadget_states.insert(index, next);
            if row.kind == Kind::Chest && next == 0 && previous != 0 {
                self.placements.pending_chest_unlocks.entry(index).or_insert(previous);
                return None;
            }
            self.placements.pending_chest_unlocks.remove(&index);
            Some((next, interactive))
        }

        fn elemental_gadget_interactive(&self, catalog: &Catalog, row: &Placement, state: u32) -> bool {
            match row.kind {
                Kind::Chest => state == 0 && self.can_collect_chest(catalog, row),
                Kind::Gather => {
                    state != 1
                        && Self::material_storage(row.item).is_some()
                        && catalog
                            .elemental_gadget_interaction
                            .get(&row.id)
                            .and_then(|states| states.get(&state))
                            .copied()
                            .unwrap_or(true)
                }
                _ => catalog
                    .elemental_gadget_interaction
                    .get(&row.id)
                    .and_then(|states| states.get(&state))
                    .copied()
                    .or_else(|| {
                        catalog.cooking_fires.get(&row.id).and_then(|fire| {
                            (state == fire.lit || state == fire.unlit).then_some(state == fire.lit)
                        })
                    })
                    .unwrap_or(row.interactive),
            }
        }

        pub fn is_placement_elemental_gadget(&self, instance: u32) -> bool {
            let Some(catalog) = self.placements.catalog.as_ref() else {
                return false;
            };
            instance
                .checked_sub(FIRST_FIXED_PLACEMENT_INSTANCE)
                .and_then(|index| catalog.entries().get(index as usize))
                .is_some_and(|row| {
                    row.scene == self.scene_id()
                        && row.kind != Kind::Monster
                        && catalog.has_elemental_gadget(row.id)
                })
        }

        pub fn hit_placement_elemental_gadget(
            &mut self,
            instance: u32,
            element: astralia_core::domain::CombatElement,
        ) -> Option<Event> {
            use astralia_core::domain::CombatElement::*;
            let element = match element {
                Pyro => "Fire",
                Hydro => "Water",
                Dendro => "Grass",
                Electro => "Electric",
                Cryo => "Ice",
                Anemo => "Wind",
                Geo => "Rock",
                Physical => return None,
            };
            let index = instance.checked_sub(FIRST_FIXED_PLACEMENT_INSTANCE)? as usize;
            let catalog = self.placements.catalog.as_ref()?;
            let row = catalog.entries().get(index)?;
            if row.kind == Kind::Monster
                || row.scene != self.scene_id()
                || !self.placements.visible.contains(&index)
                || self.placements.gathered.contains(&index)
            {
                return None;
            }
            let current = self.placement_gadget_state(index, row.state);
            let next = if let Some(rules) = catalog.elemental_gadgets.get(&row.id) {
                let targets = rules
                    .iter()
                    .filter(|rule| {
                        rule.from.is_none_or(|from| from == current)
                            && rule.elements.iter().any(|name| name == element)
                    })
                    .map(|rule| rule.to)
                    .collect::<BTreeSet<_>>();
                if targets.len() != 1 {
                    return None;
                }
                *targets.first()?
            } else {
                let fire = catalog.cooking_fires.get(&row.id)?;
                if element != "Fire" || current != fire.unlit {
                    return None;
                }
                fire.lit
            };
            if current == next {
                return None;
            }
            let (state, interactive) = self.set_elemental_gadget_state(index, next)?;
            Some(Event::GadgetStateChanged {
                instance,
                state,
                interactive,
            })
        }

        pub(super) fn reset_placement_visibility(&mut self) {
            self.placements.monster_energy_lowest_hp.clear();
            self.placements.pending_reward_events.clear();
            self.placements.visible_drops.clear();
            self.placements.daily_monster_sources.clear();
            self.placements.daily_gadget_sources.clear();
            self.placements.daily_gadget_health.clear();
            self.placements.daily_entered_regions.clear();
            self.placements.daily_scripts.clear();
            self.placements.daily_reinforcements.clear();
            self.placements.daily_object_spawns.clear();
            self.placements.daily_pending_removals.clear();
            for ids in std::mem::take(&mut self.placements.daily_encounters).into_values() {
                for entry in ids {
                    if entry.monster {
                        self.remove_placement_monster(entry.instance);
                    }
                }
            }
            if let Some(catalog) = self.placements.catalog.clone() {
                for index in std::mem::take(&mut self.placements.visible) {
                    if catalog.entries()[index].kind == Kind::Monster {
                        self.remove_placement_monster(key(index, Kind::Monster).instance);
                    }
                }
            }
            self.placements.visible.clear();
            self.placements.last = None;
            self.placements.arrival = None;
            self.placements.pending_chest_unlocks.clear();
            self.placements.pending_removals.clear();
        }

        pub fn sync_daily_encounters(
            &mut self,
            encounters: &[astralia_core::domain::DailyEncounter],
            out: &mut Vec<Event>,
        ) {
            let scene = self.scene_id();
            let Some(position) = self.position() else {
                return;
            };
            let commission_board = encounters
                .iter()
                .filter_map(|encounter| encounter.commission.as_ref())
                .map(|commission| (commission.day, commission.board_revision))
                .max();
            let expired: BTreeSet<_> = self
                .placements
                .daily_commission_boards
                .iter()
                .filter_map(|(&task, &board)| commission_board.filter(|&current| current > board).map(|_| task))
                .collect();
            if !expired.is_empty() {
                self.placements
                    .daily_commission_boards
                    .retain(|task, _| !expired.contains(task));
                self.placements
                    .daily_defeated_configs
                    .retain(|(task, _, _)| !expired.contains(task));
                self.placements
                    .daily_group_states
                    .retain(|(task, _), _| !expired.contains(task));
                self.placements
                    .daily_challenge_targets
                    .retain(|(task, _), _| !expired.contains(task));
                self.placements
                    .daily_scripted_challenges
                    .retain(|(task, _)| !expired.contains(task));
                self.placements
                    .daily_challenge_modes
                    .retain(|task| !expired.contains(task));
                self.placements
                    .daily_target_gadgets
                    .retain(|task, _| !expired.contains(task));
            }
            for encounter in encounters {
                if let Some(commission) = &encounter.commission {
                    self.placements
                        .daily_commission_boards
                        .insert(encounter.task, (commission.day, commission.board_revision));
                    self.placements.daily_defeated_configs.extend(
                        commission
                            .defeated
                            .iter()
                            .map(|&(group, config)| (encounter.task, group, config)),
                    );
                }
            }
            let nearby: BTreeMap<_, _> = encounters
                .iter()
                .filter(|encounter| {
                    let center = encounter.center;
                    let radius = if self.placements.daily_encounters.contains_key(&encounter.task)
                        && encounter.exit_radius.is_finite()
                        && encounter.exit_radius >= encounter.radius
                    {
                        encounter.exit_radius
                    } else {
                        encounter.radius
                    };
                    encounter.scene == scene
                        && radius.is_finite()
                        && radius > 0.0
                        && (position.x - center.x).powi(2)
                            + (position.y - center.y).powi(2)
                            + (position.z - center.z).powi(2)
                            <= radius.powi(2)
                        && !self.stygian.state.active
                })
                .map(|encounter| (encounter.task, encounter))
                .collect();
            let mut removed = Vec::new();
            let mut added = Vec::new();
            for task in self.placements.daily_encounters.keys().copied().collect::<Vec<_>>() {
                if nearby.contains_key(&task) && !expired.contains(&task) {
                    continue;
                }
                self.placements.daily_scripts.retain(|&(owner, _), _| owner != task);
                self.placements
                    .daily_reinforcements
                    .retain(|&(owner, _, _), _| owner != task);
                self.placements
                    .daily_entered_regions
                    .retain(|&(owner, _, _)| owner != task);
                self.placements.daily_object_spawns.retain(|&(owner, _)| owner != task);
                self.placements.daily_worktops.retain(|&(owner, _, _), _| owner != task);
                self.placements.daily_timers.retain(|&(owner, _, _), _| owner != task);
                self.placements.daily_platforms.retain(|_, p| p.task != task);
                for entry in self.placements.daily_encounters.remove(&task).into_iter().flatten() {
                    if entry.monster {
                        self.placements.daily_monster_sources.remove(&entry.instance);
                        if !self
                            .chat
                            .spawned
                            .iter()
                            .any(|monster| monster.entity_id == entry.instance)
                        {
                            continue;
                        }
                        self.remove_placement_monster(entry.instance);
                    } else if !entry.npc {
                        self.placements.daily_gadget_sources.remove(&entry.instance);
                        self.placements.daily_gadget_health.remove(&entry.instance);
                        self.placements.daily_pending_removals.remove(&entry.instance);
                    }
                    removed.push(entry);
                }
            }
            for (task, encounter) in nearby {
                if self.placements.daily_encounters.contains_key(&task) {
                    for region in &encounter.regions {
                        let rkey = (task, region.group, region.config);
                        if self.placements.daily_entered_regions.contains(&rkey) {
                            continue;
                        }
                        let rad = region.radius.max(12.0);
                        let d2 = (position.x - region.position.x).powi(2)
                            + (position.y - region.position.y).powi(2)
                            + (position.z - region.position.z).powi(2);
                        if d2 <= rad.powi(2) {
                            self.placements.daily_entered_regions.insert(rkey);
                            self.run_daily_script_event(
                                task,
                                region.group,
                                &crate::script::GroupEvent::EnterRegion {
                                    config_id: region.config,
                                },
                            );
                        }
                    }
                    continue;
                }
                let remaining_monsters: Vec<_> = encounter
                    .monsters
                    .iter()
                    .filter(|row| {
                        !self
                            .placements
                            .daily_defeated_configs
                            .contains(&(task, row.group, row.config))
                    })
                    .copied()
                    .collect();
                let remaining_objects: Vec<_> = encounter
                    .objects
                    .iter()
                    .filter(|obj| match obj {
                        astralia_core::domain::DailyObjectPlacement::Gadget { group, config, .. } => !self
                            .placements
                            .daily_defeated_configs
                            .contains(&(task, *group, *config)),
                        astralia_core::domain::DailyObjectPlacement::Npc { .. } => true,
                    })
                    .copied()
                    .collect();
                if (remaining_monsters.is_empty() && remaining_objects.is_empty())
                    || remaining_monsters.len()
                        > crate::world::chat::MAX_LIVE_MONSTERS.saturating_sub(self.chat.spawned.len())
                {
                    continue;
                }
                let world_level = self.placements.world_level;
                let resolved_levels: Vec<u16> = remaining_monsters
                    .iter()
                    .map(|row| {
                        self.placements.catalog.as_ref().map_or(row.level.max(1), |catalog| {
                            catalog.monster_level(row.level, world_level)
                        })
                    })
                    .collect();
                let stats: Vec<[f32; 3]> = remaining_monsters
                    .iter()
                    .zip(&resolved_levels)
                    .map(|(row, &level)| {
                        self.chat
                            .catalog
                            .as_ref()
                            .and_then(|catalog| catalog.stats(row.monster, level))
                            .unwrap_or_else(|| {
                                let lv = f32::from(level.max(1));
                                [2000.0 + lv * 180.0, 50.0 + lv * 6.0, 500.0 + lv * 5.0]
                            })
                    })
                    .collect();
                let mut ids = Vec::new();
                let mut entries = Vec::new();
                for ((row, &level), stats) in remaining_monsters.iter().zip(&resolved_levels).zip(stats) {
                    let entity_id = self.chat.next_entity.max(2);
                    let Some(next) = entity_id.checked_add(1) else {
                        break;
                    };
                    if self.entities.insert(entity_id, row.position, row.rotation).is_none() {
                        break;
                    }
                    self.chat.next_entity = next;
                    ids.push(PlacementEntityKey {
                        instance: entity_id,
                        monster: true,
                        npc: false,
                    });
                    let monster = SpawnedMonster {
                        entity_id,
                        monster_id: row.monster,
                        level,
                        position: row.position,
                        stats,
                    };
                    self.chat.spawned.push(monster);
                    entries.push(PlacementEntity::Monster {
                        monster,
                        rotation: row.rotation,
                        current_health: None,
                        pose: 0,
                        ai_config: 0,
                        route: 0,
                    });
                }
                if ids.len() == remaining_monsters.len() {
                    for (entry, row) in ids.iter().zip(&remaining_monsters) {
                        self.placements
                            .daily_monster_sources
                            .insert(entry.instance, (task, row.group, row.config));
                    }
                    self.placements
                        .daily_routes
                        .extend(encounter.routes.iter().map(|(&rid, route)| (rid, route.clone())));
                    self.placements.daily_scripts.extend(
                        encounter
                            .group_scripts
                            .iter()
                            .map(|(&group, script)| ((task, group), script.clone())),
                    );
                    self.placements.daily_scripted_challenges.extend(
                        encounter
                            .group_scripts
                            .iter()
                            .filter(|(_, script)| {
                                script.contains("ScriptLib.StartChallenge")
                                    || script.contains("ScriptLib.StopChallenge")
                            })
                            .map(|(&group, _)| (task, group)),
                    );
                    let gadget_hp = 1500.0 + (self.placements.world_level as f32) * 400.0;
                    let now = Instant::now();
                    let mut created_gadgets = Vec::new();
                    for &object in &remaining_objects {
                        use astralia_core::domain::DailyObjectPlacement;
                        let instance = self.chat.next_entity.max(2);
                        let Some(next) = instance.checked_add(1) else {
                            break;
                        };
                        self.chat.next_entity = next;
                        let npc = matches!(object, DailyObjectPlacement::Npc { .. });
                        ids.push(PlacementEntityKey {
                            instance,
                            monster: false,
                            npc,
                        });
                        entries.push(match object {
                            DailyObjectPlacement::Npc { id, position, rotation } => PlacementEntity::Npc {
                                instance,
                                npc: id,
                                position,
                                rotation,
                            },
                            DailyObjectPlacement::Gadget {
                                id,
                                group,
                                config,
                                state,
                                position,
                                rotation,
                                route_id,
                                start_route,
                            } => {
                                let script_has_gadget_die = encounter
                                    .group_scripts
                                    .get(&group)
                                    .is_some_and(|src| src.contains("EVENT_ANY_GADGET_DIE"));
                                let is_worktop_operator = id == runtime_rules().worktop;
                                let destructible = encounter.target_gadget_id == Some(id)
                                    || (script_has_gadget_die && !is_worktop_operator && route_id == 0);
                                self.placements
                                    .daily_gadget_sources
                                    .insert(instance, (task, group, config, id));
                                created_gadgets.push((group, config, instance));
                                let health = if destructible {
                                    self.placements
                                        .daily_gadget_health
                                        .insert(instance, (gadget_hp, gadget_hp));
                                    Some((gadget_hp, gadget_hp))
                                } else {
                                    None
                                };
                                let platform = (route_id != 0).then(|| {
                                    self.placements.daily_platforms.insert(
                                        instance,
                                        DailyPlatformState {
                                            task,
                                            group,
                                            config,
                                            route_id,
                                            is_started: start_route,
                                            point_idx: 0,
                                            position,
                                            last_tick: now,
                                        },
                                    );
                                    astralia_core::domain::PlatformRouteInfo {
                                        route_id,
                                        is_started: start_route,
                                        start_index: 0,
                                        point_id: 0,
                                    }
                                });
                                PlacementEntity::Gadget {
                                    instance,
                                    gadget: id,
                                    group,
                                    config,
                                    state,
                                    position,
                                    rotation,
                                    item: None,
                                    chest: false,
                                    interactive: !destructible,
                                    health,
                                    worktop_options: Vec::new(),
                                    platform,
                                }
                            }
                        });
                    }
                    if let Some(target_gid) = encounter.target_gadget_id {
                        self.placements.daily_target_gadgets.insert(task, target_gid);
                    }
                    if encounter.challenge_mode {
                        self.placements.daily_challenge_modes.insert(task);
                    }
                    self.placements.daily_encounters.insert(task, ids);
                    for &group in encounter.group_scripts.keys() {
                        self.run_daily_script_event(task, group, &crate::script::GroupEvent::GroupLoad);
                    }
                    for &(group, config, _) in &created_gadgets {
                        self.run_daily_script_event(
                            task,
                            group,
                            &crate::script::GroupEvent::GadgetCreate { config_id: config },
                        );
                    }
                    for region in &encounter.regions {
                        let rkey = (task, region.group, region.config);
                        if self.placements.daily_entered_regions.contains(&rkey) {
                            continue;
                        }
                        let rad = region.radius.max(12.0);
                        let d2 = (position.x - region.position.x).powi(2)
                            + (position.y - region.position.y).powi(2)
                            + (position.z - region.position.z).powi(2);
                        if d2 <= rad.powi(2) {
                            self.placements.daily_entered_regions.insert(rkey);
                            self.run_daily_script_event(
                                task,
                                region.group,
                                &crate::script::GroupEvent::EnterRegion {
                                    config_id: region.config,
                                },
                            );
                        }
                    }
                    for entry in &mut entries {
                        if let PlacementEntity::Gadget {
                            instance,
                            group,
                            config,
                            worktop_options,
                            platform,
                            ..
                        } = entry
                        {
                            if let Some(opts) = self.placements.daily_worktops.get(&(task, *group, *config)) {
                                *worktop_options = opts.clone();
                            }
                            if let Some(pf) = self.placements.daily_platforms.get(instance) {
                                *platform = Some(astralia_core::domain::PlatformRouteInfo {
                                    route_id: pf.route_id,
                                    is_started: pf.is_started,
                                    start_index: pf.point_idx as i32,
                                    point_id: pf.point_idx as u32,
                                });
                            }
                        }
                    }
                    added.extend(entries);
                } else {
                    for entry in ids {
                        self.remove_placement_monster(entry.instance);
                    }
                }
            }
            if !added.is_empty() || !removed.is_empty() {
                out.push(Event::WorldPlacements { scene, added, removed });
            }
            out.extend(self.placements.daily_pending_events.drain(..));
            self.publish_daily_reinforcements(Instant::now(), out);
        }

        fn run_daily_script_event(&mut self, task: u32, group: u32, event: &crate::script::GroupEvent) -> bool {
            self.run_daily_script_event_depth(task, group, event, 0)
        }

        fn run_daily_script_event_depth(
            &mut self,
            task: u32,
            group: u32,
            event: &crate::script::GroupEvent,
            depth: u8,
        ) -> bool {
            if depth > 6 {
                return false;
            }
            let Some(source) = self.placements.daily_scripts.get(&(task, group)).cloned() else {
                return false;
            };
            let living = self
                .placements
                .daily_monster_sources
                .values()
                .filter(|&&(owner, scope, _)| owner == task && scope == group)
                .count() as u32;
            let living_gadgets: BTreeMap<u32, u32> = self
                .placements
                .daily_gadget_sources
                .values()
                .filter(|&&(owner, scope, _, _)| owner == task && scope == group)
                .map(|&(_, _, cfg, gid)| (cfg, gid))
                .collect();
            let state = self.placements.daily_group_states.entry((task, group)).or_default();
            state.living_monsters = living;
            state.living_gadgets = living_gadgets;
            let Ok(effects) = crate::script::run_group_event(&source, group, state, event) else {
                return false;
            };
            let mut challenge_stopped_success = false;
            let mut var_changes = Vec::new();
            let now = Instant::now();
            let event_config = match event {
                crate::script::GroupEvent::GadgetCreate { config_id }
                | crate::script::GroupEvent::SelectOption { config_id, .. }
                | crate::script::GroupEvent::AnyGadgetDie { config_id }
                | crate::script::GroupEvent::GadgetStateChange { config_id, .. }
                | crate::script::GroupEvent::PlatformReachPoint { config_id, .. } => *config_id,
                _ => 0,
            };
            let has_reinforcement_cue = effects.iter().any(|e| {
                matches!(
                    e,
                    crate::script::GroupRuntimeEffect::ShowReminder { .. }
                        | crate::script::GroupRuntimeEffect::ScenePlaySound { .. }
                )
            });
            for effect in effects {
                match effect {
                    crate::script::GroupRuntimeEffect::ShowReminder { reminder_id } => {
                        self.placements
                            .daily_pending_events
                            .push(Event::DailyReminder { reminder_id });
                    }
                    crate::script::GroupRuntimeEffect::ScenePlaySound {
                        sound_name,
                        pos,
                        play_type,
                    } => {
                        self.placements.daily_pending_events.push(Event::DailySceneAudio {
                            sound_name,
                            position: Vec3 {
                                x: pos[0],
                                y: pos[1],
                                z: pos[2],
                            },
                            play_type,
                        });
                    }
                    crate::script::GroupRuntimeEffect::CreateMonster { config, delay_seconds } => {
                        let key = (task, group, config);
                        if self.placements.daily_defeated_configs.contains(&key)
                            || self.placements.daily_monster_sources.values().any(|&src| src == key)
                        {
                            continue;
                        }
                        let effective_delay = if has_reinforcement_cue && delay_seconds <= 0.0 {
                            1.8
                        } else {
                            delay_seconds.max(0.0)
                        };
                        if let Ok(row) = crate::script::resolve_monster_placement(&source, group, config)
                            && let Some(due) = Duration::try_from_secs_f64(effective_delay)
                                .ok()
                                .and_then(|delay| now.checked_add(delay))
                        {
                            self.placements.daily_reinforcements.entry(key).or_insert((
                                due,
                                astralia_core::domain::DailyMonsterPlacement {
                                    group,
                                    config: row.config,
                                    monster: row.monster,
                                    level: row.level,
                                    position: row.position,
                                    rotation: row.rotation,
                                },
                            ));
                        }
                    }
                    crate::script::GroupRuntimeEffect::CreateGadget { config } => {
                        let key = (task, group, config);
                        if !self.placements.daily_defeated_configs.contains(&key)
                            && !self
                                .placements
                                .daily_gadget_sources
                                .values()
                                .any(|&(t, g, c, _)| (t, g, c) == key)
                            && let Ok(obj) = crate::script::resolve_gadget_placement(&source, group, config)
                        {
                            self.placements.daily_object_spawns.push((
                                task,
                                astralia_core::domain::DailyObjectPlacement::Gadget {
                                    id: obj.id,
                                    group,
                                    config: obj.config,
                                    state: obj.state,
                                    position: obj.position,
                                    rotation: obj.rotation,
                                    route_id: obj.route_id,
                                    start_route: obj.start_route,
                                },
                            ));
                        }
                    }
                    crate::script::GroupRuntimeEffect::AddSuite { suite }
                    | crate::script::GroupRuntimeEffect::GoToSuite { suite }
                    | crate::script::GroupRuntimeEffect::RefreshGroup { suite } => {
                        if let Some(st) = self.placements.daily_group_states.get_mut(&(task, group)) {
                            st.active_suites.insert(suite);
                        }
                        if let Ok(resolved) = crate::script::resolve_suite_placements(&source, group, suite) {
                            let due = if has_reinforcement_cue {
                                now + Duration::from_millis(1800)
                            } else {
                                now
                            };
                            for row in resolved.monsters {
                                let key = (task, group, row.config);
                                if self.placements.daily_defeated_configs.contains(&key)
                                    || self.placements.daily_monster_sources.values().any(|&src| src == key)
                                {
                                    continue;
                                }
                                self.placements.daily_reinforcements.entry(key).or_insert((
                                    due,
                                    astralia_core::domain::DailyMonsterPlacement {
                                        group,
                                        config: row.config,
                                        monster: row.monster,
                                        level: row.level,
                                        position: row.position,
                                        rotation: row.rotation,
                                    },
                                ));
                            }
                            for obj in resolved.gadgets {
                                let key = (task, group, obj.config);
                                if !self.placements.daily_defeated_configs.contains(&key)
                                    && !self
                                        .placements
                                        .daily_gadget_sources
                                        .values()
                                        .any(|&(t, g, c, _)| (t, g, c) == key)
                                {
                                    self.placements.daily_object_spawns.push((
                                        task,
                                        astralia_core::domain::DailyObjectPlacement::Gadget {
                                            id: obj.id,
                                            group,
                                            config: obj.config,
                                            state: obj.state,
                                            position: obj.position,
                                            rotation: obj.rotation,
                                            route_id: obj.route_id,
                                            start_route: obj.start_route,
                                        },
                                    ));
                                }
                            }
                            for obj in resolved.npcs {
                                self.placements.daily_object_spawns.push((
                                    task,
                                    astralia_core::domain::DailyObjectPlacement::Npc {
                                        id: obj.id,
                                        position: obj.position,
                                        rotation: obj.rotation,
                                    },
                                ));
                            }
                        }
                    }
                    crate::script::GroupRuntimeEffect::RemoveSuite { suite } => {
                        if let Some(st) = self.placements.daily_group_states.get_mut(&(task, group)) {
                            st.active_suites.remove(&suite);
                        }
                    }
                    crate::script::GroupRuntimeEffect::SetWorktopOptions { config, options } => {
                        let cfg = if config == 0 { event_config } else { config };
                        if cfg != 0 {
                            self.placements
                                .daily_worktops
                                .insert((task, group, cfg), options.clone());
                            if let Some((&instance, _)) = self
                                .placements
                                .daily_gadget_sources
                                .iter()
                                .find(|&(_, &(t, g, c, _))| (t, g, c) == (task, group, cfg))
                            {
                                self.placements
                                    .daily_pending_events
                                    .push(Event::WorktopOptionsUpdated { instance, options });
                            }
                        }
                    }
                    crate::script::GroupRuntimeEffect::DelWorktopOption { config, option } => {
                        let cfg = if config == 0 { event_config } else { config };
                        if cfg != 0 {
                            let opts = self.placements.daily_worktops.entry((task, group, cfg)).or_default();
                            opts.retain(|&o| o != option);
                            let updated = opts.clone();
                            if let Some((&instance, _)) = self
                                .placements
                                .daily_gadget_sources
                                .iter()
                                .find(|&(_, &(t, g, c, _))| (t, g, c) == (task, group, cfg))
                            {
                                self.placements.daily_pending_events.push(Event::WorktopOptionsUpdated {
                                    instance,
                                    options: updated,
                                });
                            }
                        }
                    }
                    crate::script::GroupRuntimeEffect::SetGadgetState { config, state: st } => {
                        if let Some((&instance, _)) = self
                            .placements
                            .daily_gadget_sources
                            .iter()
                            .find(|&(_, &(t, g, c, _))| (t, g, c) == (task, group, config))
                        {
                            self.placements.daily_pending_events.push(Event::GadgetStateChanged {
                                instance,
                                state: st,
                                interactive: st == 0,
                            });
                        }
                    }
                    crate::script::GroupRuntimeEffect::StartPlatform { config } => {
                        if let Some((&instance, _)) = self
                            .placements
                            .daily_gadget_sources
                            .iter()
                            .find(|&(_, &(t, g, c, _))| (t, g, c) == (task, group, config))
                            && let Some(pf) = self.placements.daily_platforms.get_mut(&instance)
                        {
                            pf.is_started = true;
                            pf.last_tick = now;
                            self.placements.daily_pending_events.push(Event::PlatformRouteChanged {
                                instance,
                                action: astralia_core::domain::PlatformRouteAction::Start,
                                platform: astralia_core::domain::PlatformRouteInfo {
                                    route_id: pf.route_id,
                                    is_started: true,
                                    start_index: pf.point_idx as i32,
                                    point_id: pf.point_idx as u32,
                                },
                                position: pf.position,
                            });
                        }
                    }
                    crate::script::GroupRuntimeEffect::StopPlatform { config } => {
                        if let Some((&instance, _)) = self
                            .placements
                            .daily_gadget_sources
                            .iter()
                            .find(|&(_, &(t, g, c, _))| (t, g, c) == (task, group, config))
                            && let Some(pf) = self.placements.daily_platforms.get_mut(&instance)
                        {
                            pf.is_started = false;
                            self.placements.daily_pending_events.push(Event::PlatformRouteChanged {
                                instance,
                                action: astralia_core::domain::PlatformRouteAction::Stop,
                                platform: astralia_core::domain::PlatformRouteInfo {
                                    route_id: pf.route_id,
                                    is_started: false,
                                    start_index: pf.point_idx as i32,
                                    point_id: pf.point_idx as u32,
                                },
                                position: pf.position,
                            });
                        }
                    }
                    crate::script::GroupRuntimeEffect::SetPlatformRouteId { config, route_id } => {
                        if let Some((&instance, _)) = self
                            .placements
                            .daily_gadget_sources
                            .iter()
                            .find(|&(_, &(t, g, c, _))| (t, g, c) == (task, group, config))
                            && let Some(pf) = self.placements.daily_platforms.get_mut(&instance)
                        {
                            pf.route_id = route_id;
                            pf.point_idx = 0;
                            pf.last_tick = now;
                            self.placements.daily_pending_events.push(Event::PlatformRouteChanged {
                                instance,
                                action: astralia_core::domain::PlatformRouteAction::Change,
                                platform: astralia_core::domain::PlatformRouteInfo {
                                    route_id,
                                    is_started: pf.is_started,
                                    start_index: 0,
                                    point_id: 0,
                                },
                                position: pf.position,
                            });
                        }
                    }
                    crate::script::GroupRuntimeEffect::CreateGroupTimerEvent {
                        source: timer_src,
                        delay_seconds,
                    } => {
                        if let Some(due) = Duration::try_from_secs_f64(delay_seconds)
                            .ok()
                            .and_then(|delay| now.checked_add(delay))
                        {
                            self.placements.daily_timers.insert((task, group, timer_src), due);
                        }
                    }
                    crate::script::GroupRuntimeEffect::CancelGroupTimerEvent { source: timer_src } => {
                        self.placements.daily_timers.remove(&(task, group, timer_src));
                    }
                    crate::script::GroupRuntimeEffect::KillEntity { config }
                    | crate::script::GroupRuntimeEffect::RemoveEntity { config } => {
                        if let Some((&instance, _)) = self
                            .placements
                            .daily_gadget_sources
                            .iter()
                            .find(|&(_, &(t, g, c, _))| (t, g, c) == (task, group, config))
                        {
                            self.placements.daily_pending_removals.insert(instance, now);
                        }
                    }
                    crate::script::GroupRuntimeEffect::ActiveChallenge {
                        challenge_index,
                        challenge_id,
                        duration_seconds,
                        target_count,
                        ..
                    } => {
                        let target = target_count.max(1);
                        self.placements.daily_scripted_challenges.insert((task, group));
                        self.placements.daily_challenge_targets.insert(
                            (task, group),
                            DailyChallengeProgress {
                                index: challenge_index,
                                current: 0,
                                target,
                                deadline: (duration_seconds != 0)
                                    .then(|| now + Duration::from_secs(u64::from(duration_seconds))),
                            },
                        );
                        self.placements.daily_pending_events.push(Event::DailyChallengeStarted {
                            task,
                            group,
                            challenge_index,
                            challenge_id,
                            duration_seconds,
                            target_count: target,
                        });
                    }
                    crate::script::GroupRuntimeEffect::StopChallenge {
                        challenge_index,
                        success,
                    } => {
                        let current = self
                            .placements
                            .daily_challenge_targets
                            .remove(&(task, group))
                            .map_or(0, |progress| progress.current);
                        self.placements
                            .daily_pending_events
                            .push(Event::DailyChallengeFinished {
                                task,
                                group,
                                challenge_index,
                                is_success: success,
                                current,
                            });
                        if success {
                            challenge_stopped_success = true;
                        }
                    }
                    crate::script::GroupRuntimeEffect::SetVariable { name, value } => {
                        var_changes.push((name, value));
                    }
                    crate::script::GroupRuntimeEffect::AddQuestProgress { .. } => {}
                }
            }
            for (name, value) in var_changes {
                if self.run_daily_script_event_depth(
                    task,
                    group,
                    &crate::script::GroupEvent::VariableChange { name, value },
                    depth + 1,
                ) {
                    challenge_stopped_success = true;
                }
            }
            challenge_stopped_success
        }

        pub fn take_daily_monster_defeat(&mut self, id: u32) -> Vec<Event> {
            let Some((task, group, config)) = self.placements.daily_monster_sources.remove(&id) else {
                return Vec::new();
            };
            self.placements.daily_defeated_configs.insert((task, group, config));
            let mut out = Vec::new();
            self.expire_daily_challenges(Instant::now(), &mut out);
            out.push(Event::DailyMonsterDefeated {
                task,
                scene: self.scene_id(),
                group,
                config,
            });
            let stopped_success = self.run_daily_script_event(
                task,
                group,
                &crate::script::GroupEvent::AnyMonsterDie { config_id: config },
            );
            let living = self
                .placements
                .daily_monster_sources
                .values()
                .filter(|&&(owner, scope, _)| owner == task && scope == group)
                .count() as u32;
            let has_pending = self
                .placements
                .daily_reinforcements
                .keys()
                .any(|&(owner, scope, _)| owner == task && scope == group);
            if living == 0
                && !has_pending
                && let Some(source) = self.placements.daily_scripts.get(&(task, group)).cloned()
            {
                let active = self
                    .placements
                    .daily_group_states
                    .get(&(task, group))
                    .map(|st| st.active_suites.clone())
                    .unwrap_or_else(|| BTreeSet::from([1u32]));
                if let Ok(Some(next_suite)) = crate::script::next_monster_suite(&source, group, &active) {
                    self.placements
                        .daily_group_states
                        .entry((task, group))
                        .or_default()
                        .active_suites
                        .insert(next_suite.suite_index);
                    let now = Instant::now();
                    for row in next_suite.monsters {
                        let key = (task, group, row.config);
                        if !self.placements.daily_defeated_configs.contains(&key) {
                            self.placements.daily_reinforcements.entry(key).or_insert((
                                now,
                                astralia_core::domain::DailyMonsterPlacement {
                                    group,
                                    config: row.config,
                                    monster: row.monster,
                                    level: row.level,
                                    position: row.position,
                                    rotation: row.rotation,
                                },
                            ));
                        }
                    }
                }
            }
            let mut challenge_done = stopped_success;
            if let Some(progress) = self.placements.daily_challenge_targets.get_mut(&(task, group)) {
                progress.current = progress.current.saturating_add(1);
                let (idx, cur, tgt) = (progress.index, progress.current, progress.target);
                out.push(Event::DailyChallengeUpdated {
                    task,
                    group,
                    challenge_index: idx,
                    current: cur,
                });
                if cur >= tgt {
                    self.placements.daily_challenge_targets.remove(&(task, group));
                    out.push(Event::DailyChallengeFinished {
                        task,
                        group,
                        challenge_index: idx,
                        is_success: true,
                        current: cur,
                    });
                    self.run_daily_script_event(
                        task,
                        group,
                        &crate::script::GroupEvent::ChallengeSuccess { challenge_index: idx },
                    );
                    challenge_done = true;
                }
            } else if self.placements.daily_challenge_modes.contains(&task)
                && !self.placements.daily_scripted_challenges.contains(&(task, group))
                && living == 0
                && !self
                    .placements
                    .daily_reinforcements
                    .keys()
                    .any(|&(owner, scope, _)| owner == task && scope == group)
            {
                challenge_done = true;
            }
            out.extend(self.placements.daily_pending_events.drain(..));
            self.publish_daily_reinforcements(Instant::now(), &mut out);
            if challenge_done {
                out.push(Event::DailyChallengeCompleted {
                    task,
                    scene: self.scene_id(),
                    group,
                });
            }
            out
        }

        pub fn take_daily_gadget_defeat(&mut self, instance: u32) -> Vec<Event> {
            let Some((task, group, config, gadget_id)) = self.placements.daily_gadget_sources.remove(&instance)
            else {
                return Vec::new();
            };
            self.placements.daily_platforms.remove(&instance);
            self.placements.daily_defeated_configs.insert((task, group, config));
            let mut out = vec![Event::DailyGadgetDefeated {
                task,
                scene: self.scene_id(),
                group,
                config,
                gadget_id,
            }];
            let stopped_success = self.run_daily_script_event(
                task,
                group,
                &crate::script::GroupEvent::AnyGadgetDie { config_id: config },
            );
            out.extend(self.placements.daily_pending_events.drain(..));
            self.publish_daily_reinforcements(Instant::now(), &mut out);
            if stopped_success {
                out.push(Event::DailyChallengeCompleted {
                    task,
                    scene: self.scene_id(),
                    group,
                });
            }
            out
        }

        pub fn interact_daily_gadget(&mut self, instance: u32, option_id: u32) -> Vec<Event> {
            let Some(&(task, group, config, _gadget_id)) = self.placements.daily_gadget_sources.get(&instance)
            else {
                return Vec::new();
            };
            let mut out = Vec::new();
            let done_opt = if option_id != 0 {
                self.run_daily_script_event(
                    task,
                    group,
                    &crate::script::GroupEvent::SelectOption {
                        config_id: config,
                        option_id,
                    },
                )
            } else {
                false
            };
            let done_state = if option_id == 0 {
                let mut fired = self.run_daily_script_event(
                    task,
                    group,
                    &crate::script::GroupEvent::GadgetStateChange {
                        config_id: config,
                        state: 201,
                    },
                );
                if let Some(pf) = self.placements.daily_platforms.get_mut(&instance)
                    && !pf.is_started
                {
                    pf.is_started = true;
                    pf.last_tick = Instant::now();
                    let route_id = pf.route_id;
                    let start_index = pf.point_idx as i32;
                    let point_id = pf.point_idx as u32;
                    let position = pf.position;
                    self.placements.daily_pending_events.push(Event::PlatformRouteChanged {
                        instance,
                        platform: astralia_core::domain::PlatformRouteInfo {
                            route_id,
                            is_started: true,
                            start_index,
                            point_id,
                        },
                        position,
                        action: astralia_core::domain::PlatformRouteAction::Start,
                    });
                    fired = fired || false;
                }
                fired
            } else {
                false
            };
            out.extend(self.placements.daily_pending_events.drain(..));
            self.publish_daily_reinforcements(Instant::now(), &mut out);
            if done_opt || done_state {
                out.push(Event::DailyChallengeCompleted {
                    task,
                    scene: self.scene_id(),
                    group,
                });
            }
            out
        }

        fn publish_daily_reinforcements(&mut self, now: Instant, out: &mut Vec<Event>) {
            self.expire_daily_challenges(now, out);
            let due_timers: Vec<_> = self
                .placements
                .daily_timers
                .iter()
                .filter_map(|(k, &due)| (due <= now).then(|| k.clone()))
                .collect();
            for (task, group, source) in due_timers {
                self.placements.daily_timers.remove(&(task, group, source.clone()));
                if self.run_daily_script_event(task, group, &crate::script::GroupEvent::TimerEvent { source }) {
                    out.push(Event::DailyChallengeCompleted {
                        task,
                        scene: self.scene_id(),
                        group,
                    });
                }
            }
            let mut reach_events = Vec::new();
            for (&instance, pf) in &mut self.placements.daily_platforms {
                if !pf.is_started {
                    pf.last_tick = now;
                    continue;
                }
                let dt = now
                    .saturating_duration_since(pf.last_tick)
                    .as_secs_f32()
                    .clamp(0.0, 1.0);
                pf.last_tick = now;
                if dt <= 0.0 {
                    continue;
                }
                let Some(route) = self.placements.daily_routes.get(&pf.route_id) else {
                    continue;
                };
                if route.points.is_empty() {
                    continue;
                }
                let target_idx = (pf.point_idx + 1).min(route.points.len() - 1);
                let target = route.points[target_idx];
                let dx = target.position.x - pf.position.x;
                let dy = target.position.y - pf.position.y;
                let dz = target.position.z - pf.position.z;
                let dist = (dx * dx + dy * dy + dz * dz).sqrt();
                let step = target.velocity.max(1.0) * dt;
                let arrive = route.arrive_range.max(0.5);
                if dist <= step.max(arrive) {
                    pf.position = target.position;
                    pf.point_idx = target_idx;
                    let is_last = target_idx + 1 >= route.points.len();
                    if is_last {
                        pf.is_started = false;
                    }
                    if target.has_reach_event || is_last {
                        reach_events.push((
                            pf.task,
                            pf.group,
                            pf.config,
                            pf.route_id,
                            (target_idx + 1) as u32,
                            instance,
                        ));
                    }
                } else if dist > 0.001 {
                    let ratio = step / dist;
                    pf.position.x += dx * ratio;
                    pf.position.y += dy * ratio;
                    pf.position.z += dz * ratio;
                }
            }
            for (task, group, config, route_id, point_id, _instance) in reach_events {
                if self.run_daily_script_event(
                    task,
                    group,
                    &crate::script::GroupEvent::PlatformReachPoint {
                        config_id: config,
                        route_id,
                        point_id,
                    },
                ) {
                    out.push(Event::DailyChallengeCompleted {
                        task,
                        scene: self.scene_id(),
                        group,
                    });
                }
            }
            let mut added = Vec::new();
            let mut removed = Vec::new();
            let ready: Vec<_> = self
                .placements
                .daily_reinforcements
                .iter()
                .filter_map(|(&key, &(deadline, row))| (deadline <= now).then_some((key, row)))
                .collect();
            let player_pos = self.position();
            let world_level = self.placements.world_level;
            for (key, row) in ready {
                if self.chat.spawned.len() >= crate::world::chat::MAX_LIVE_MONSTERS {
                    break;
                }
                self.placements.daily_reinforcements.remove(&key);
                let Some(ids) = self.placements.daily_encounters.get_mut(&key.0) else {
                    continue;
                };
                let level = self.placements.catalog.as_ref().map_or(row.level.max(1), |catalog| {
                    catalog.monster_level(row.level, world_level)
                });
                let stats = self
                    .chat
                    .catalog
                    .as_ref()
                    .and_then(|catalog| catalog.stats(row.monster, level))
                    .unwrap_or_else(|| {
                        let lv = f32::from(level.max(1));
                        [2000.0 + lv * 180.0, 50.0 + lv * 6.0, 500.0 + lv * 5.0]
                    });
                let rotation = if let Some(p) = player_pos {
                    let yaw = (p.x - row.position.x).atan2(p.z - row.position.z).to_degrees();
                    Vec3 {
                        x: 0.0,
                        y: yaw.rem_euclid(360.0),
                        z: 0.0,
                    }
                } else {
                    row.rotation
                };
                let entity_id = self.chat.next_entity.max(2);
                let Some(next) = entity_id.checked_add(1) else {
                    break;
                };
                if self.entities.insert(entity_id, row.position, rotation).is_none() {
                    continue;
                }
                self.chat.next_entity = next;
                let monster = SpawnedMonster {
                    entity_id,
                    monster_id: row.monster,
                    level,
                    position: row.position,
                    stats,
                };
                self.chat.spawned.push(monster);
                ids.push(PlacementEntityKey {
                    instance: entity_id,
                    monster: true,
                    npc: false,
                });
                self.placements.daily_monster_sources.insert(entity_id, key);
                added.push(PlacementEntity::Monster {
                    monster,
                    rotation,
                    current_health: None,
                    pose: 0,
                    ai_config: 0,
                    route: 0,
                });
            }
            let gadget_hp = 1500.0 + (self.placements.world_level as f32) * 400.0;
            let mut created_gadgets = Vec::new();
            for (task, object) in std::mem::take(&mut self.placements.daily_object_spawns) {
                let Some(ids) = self.placements.daily_encounters.get_mut(&task) else {
                    continue;
                };
                let instance = self.chat.next_entity.max(2);
                let Some(next) = instance.checked_add(1) else {
                    break;
                };
                self.chat.next_entity = next;
                let npc = matches!(object, astralia_core::domain::DailyObjectPlacement::Npc { .. });
                ids.push(PlacementEntityKey {
                    instance,
                    monster: false,
                    npc,
                });
                added.push(match object {
                    astralia_core::domain::DailyObjectPlacement::Npc { id, position, rotation } => {
                        PlacementEntity::Npc {
                            instance,
                            npc: id,
                            position,
                            rotation,
                        }
                    }
                    astralia_core::domain::DailyObjectPlacement::Gadget {
                        id,
                        group,
                        config,
                        state,
                        position,
                        rotation,
                        route_id,
                        start_route,
                    } => {
                        let script_has_gadget_die = self
                            .placements
                            .daily_scripts
                            .get(&(task, group))
                            .is_some_and(|src| src.contains("EVENT_ANY_GADGET_DIE"));
                        let is_worktop_operator = id == runtime_rules().worktop;
                        let destructible = self.placements.daily_target_gadgets.get(&task) == Some(&id)
                            || (script_has_gadget_die && !is_worktop_operator && route_id == 0);
                        self.placements
                            .daily_gadget_sources
                            .insert(instance, (task, group, config, id));
                        created_gadgets.push((task, group, config));
                        let health = if destructible {
                            self.placements
                                .daily_gadget_health
                                .insert(instance, (gadget_hp, gadget_hp));
                            Some((gadget_hp, gadget_hp))
                        } else {
                            None
                        };
                        let platform = (route_id != 0).then(|| {
                            self.placements.daily_platforms.insert(
                                instance,
                                DailyPlatformState {
                                    task,
                                    group,
                                    config,
                                    route_id,
                                    is_started: start_route,
                                    point_idx: 0,
                                    position,
                                    last_tick: now,
                                },
                            );
                            astralia_core::domain::PlatformRouteInfo {
                                route_id,
                                is_started: start_route,
                                start_index: 0,
                                point_id: 0,
                            }
                        });
                        PlacementEntity::Gadget {
                            instance,
                            gadget: id,
                            group,
                            config,
                            state,
                            position,
                            rotation,
                            item: None,
                            chest: false,
                            interactive: !destructible,
                            health,
                            worktop_options: Vec::new(),
                            platform,
                        }
                    }
                });
            }
            for (task, group, config) in created_gadgets {
                self.run_daily_script_event(
                    task,
                    group,
                    &crate::script::GroupEvent::GadgetCreate { config_id: config },
                );
            }
            for entry in &mut added {
                if let PlacementEntity::Gadget {
                    instance,
                    group,
                    config,
                    worktop_options,
                    platform,
                    ..
                } = entry
                {
                    if let Some(&(task, _, _, _)) = self.placements.daily_gadget_sources.get(instance)
                        && let Some(opts) = self.placements.daily_worktops.get(&(task, *group, *config))
                    {
                        *worktop_options = opts.clone();
                    }
                    if let Some(pf) = self.placements.daily_platforms.get(instance) {
                        *platform = Some(astralia_core::domain::PlatformRouteInfo {
                            route_id: pf.route_id,
                            is_started: pf.is_started,
                            start_index: pf.point_idx as i32,
                            point_id: pf.point_idx as u32,
                        });
                    }
                }
            }
            let due_removals: Vec<_> = self
                .placements
                .daily_pending_removals
                .iter()
                .filter_map(|(&instance, &deadline)| (deadline <= now).then_some(instance))
                .collect();
            for instance in due_removals {
                self.placements.daily_pending_removals.remove(&instance);
                self.placements.daily_platforms.remove(&instance);
                removed.push(PlacementEntityKey {
                    instance,
                    monster: false,
                    npc: false,
                });
            }
            if !added.is_empty() || !removed.is_empty() {
                out.push(Event::WorldPlacements {
                    scene: self.scene_id(),
                    added,
                    removed,
                });
            }
            out.extend(self.placements.daily_pending_events.drain(..));
        }

        fn expire_daily_challenges(&mut self, now: Instant, out: &mut Vec<Event>) {
            let expired: Vec<_> = self
                .placements
                .daily_challenge_targets
                .iter()
                .filter_map(|(&key, progress)| progress.deadline.filter(|&end| end <= now).map(|_| key))
                .collect();
            for (task, group) in expired {
                let Some(progress) = self.placements.daily_challenge_targets.remove(&(task, group)) else {
                    continue;
                };
                let challenge_index = progress.index;
                out.push(Event::DailyChallengeFinished {
                    task,
                    group,
                    challenge_index,
                    is_success: false,
                    current: progress.current,
                });
                self.run_daily_script_event(
                    task,
                    group,
                    &crate::script::GroupEvent::ChallengeFail { challenge_index },
                );
            }
        }

        fn remove_placement_monster(&mut self, entity: u32) {
            self.placements.monster_energy_lowest_hp.remove(&entity);
            if let Some(handle) = self.entities.handle_by_id(entity) {
                self.entities.remove(handle);
            }
            self.chat.spawned.retain(|monster| monster.entity_id != entity);
            self.chat.health.remove(&entity);
        }

        pub fn stream_world_placements(&mut self, force: bool, out: &mut Vec<Event>) {
            let Some(pos) = self.position() else { return };
            self.stream_world_placements_at(pos, force, out);
        }

        fn stream_world_placements_at(&mut self, pos: astralia_core::Vec3, force: bool, out: &mut Vec<Event>) {
            let Some(catalog) = self.placements.catalog.clone() else {
                return;
            };
            let scene = self.scene_id();
            let cell = catalog.streaming_cell(scene, pos);
            let mut entered = false;
            for index in catalog.activating(cell, pos) {
                entered |= self.placements.activated.insert(index);
            }
            if !force && !entered && self.placements.last == Some(cell) {
                return;
            }
            self.placements.last = Some(cell);
            let nearby: BTreeSet<_> = catalog.streaming_neighbors(cell).into_iter().collect();
            let mut removed = Vec::new();

            self.placements.visible.retain(|&index| {
                if nearby.contains(&index) {
                    return true;
                }
                removed.push(key(index, catalog.entries()[index].kind));
                false
            });
            for entry in &removed {
                if entry.monster {
                    self.remove_placement_monster(entry.instance);
                } else {
                    self.placements
                        .pending_removals
                        .remove(&((entry.instance - FIRST_FIXED_PLACEMENT_INSTANCE) as usize));
                }
            }

            let mut added = Vec::new();
            if !nearby.is_empty() {
                let mut nearby: Vec<_> = nearby.into_iter().collect();
                nearby.sort_unstable_by(|&a, &b| {
                    catalog.entries()[a]
                        .distance_squared(pos)
                        .total_cmp(&catalog.entries()[b].distance_squared(pos))
                        .then(a.cmp(&b))
                });
                for index in nearby {
                    if self.placements.visible.contains(&index)
                        || self.placements.defeated.contains(&index)
                        || self.placements.gathered.contains(&index)
                    {
                        continue;
                    }
                    let row = &catalog.entries()[index];
                    if row.activation.is_some() && !self.placements.activated.contains(&index) {
                        continue;
                    }
                    let wave = catalog.wave_requirements(index);
                    if !wave.is_empty()
                        && !wave
                            .iter()
                            .any(|suite| suite.iter().all(|enemy| self.placements.defeated.contains(enemy)))
                    {
                        continue;
                    }
                    if row.kind == Kind::Chest
                        && self
                            .roster
                            .opened_field_chests
                            .binary_search(&row.persistent_key())
                            .is_ok()
                    {
                        continue;
                    }
                    let instance = key(index, row.kind).instance;
                    let entity = if row.kind == Kind::Monster {
                        if self.chat.spawned.len() >= crate::world::chat::MAX_LIVE_MONSTERS {
                            continue;
                        }
                        let level = catalog.placement_level(row, self.placements.world_level);
                        let Some(stats) = self.chat.catalog.as_ref().and_then(|c| c.stats(row.id, level)) else {
                            continue;
                        };
                        let monster = SpawnedMonster {
                            entity_id: instance,
                            monster_id: row.id,
                            level,
                            position: row.position(),
                            stats,
                        };
                        if self.entities.insert(instance, row.position(), row.rotation()).is_none() {
                            continue;
                        }
                        if astralia_protocol::canonical::stygian::mare_position(row.id).is_some() {
                            self.reset_mare_encounter(monster);
                        }
                        self.chat.spawned.push(monster);
                        PlacementEntity::Monster {
                            monster,
                            rotation: row.rotation(),
                            current_health: None,
                            pose: row.pose,
                            ai_config: row.ai_config,
                            route: row.route,
                        }
                    } else {
                        let state = self.placement_gadget_state(index, row.state);
                        let interactive = self.elemental_gadget_interactive(&catalog, row, state);
                        PlacementEntity::Gadget {
                            instance,
                            gadget: catalog.placement_gadget_model(row),
                            position: row.position(),
                            rotation: row.rotation(),
                            group: if row.native_break { 0 } else { row.group },
                            config: if row.native_break { 0 } else { row.config },
                            state,
                            item: (row.kind == Kind::Gather && row.item != 0).then_some(row.item),
                            chest: row.kind == Kind::Chest,
                            interactive,
                            health: row.durability.map(|maximum| {
                                (
                                    self.placements.gadget_health.get(&index).copied().unwrap_or(maximum),
                                    maximum,
                                )
                            }),
                            worktop_options: Vec::new(),
                            platform: None,
                        }
                    };
                    self.placements.visible.insert(index);
                    added.push(entity);
                }
            }
            if !added.is_empty() || !removed.is_empty() {
                out.push(Event::WorldPlacements { scene, added, removed });
            }
        }

        pub fn enter_world_placements(&mut self, out: &mut Vec<Event>) {
            let arrival = self.placements.arrival.take().or_else(|| self.position());
            self.reset_placement_visibility();
            if let Some(position) = arrival {
                self.stream_world_placements_at(position, true, out);
            }
            self.publish_field_drops(out);
        }

        pub fn gather_placement(&mut self, instance: u32, gadget: u32, finish: bool) -> Event {
            use PlacementGatherError::*;
            if astralia_core::domain::is_field_drop_instance(instance) {
                return self.pick_field_drop(instance, gadget, finish);
            }
            let mut chest = false;
            let mut animal = false;
            let mut response_gadget = gadget;
            let mut source = (0, 0);
            let mut position = None;
            let result = (|| {
                let index = instance
                    .checked_sub(FIRST_FIXED_PLACEMENT_INSTANCE)
                    .ok_or(NotAvailable)? as usize;
                let catalog = self.placements.catalog.as_ref().ok_or(NotAvailable)?;
                let row = catalog
                    .entries()
                    .get(index)
                    .filter(|row| {
                        matches!(row.kind, Kind::Gather | Kind::Chest)
                            && row.scene == self.scene_id()
                            && (gadget == 0 || gadget == row.id)
                    })
                    .ok_or(NotAvailable)?;
                chest = row.kind == Kind::Chest;
                response_gadget = catalog.placement_gadget_model(row);
                animal = row.animal_gather;
                source = (row.group, row.config);
                if self.placements.gathered.contains(&index) {
                    return Err(AlreadyCollected);
                }
                if !self.placements.visible.contains(&index) {
                    return Err(NotAvailable);
                }
                let pos = self.position().ok_or(OutOfRange)?;
                if row.distance_squared(pos) > 6.0f32.powi(2) {
                    return Err(OutOfRange);
                }
                let chest_key = row.persistent_key();
                let rewards = if chest {
                    if self.placement_gadget_state(index, row.state) != 0 {
                        return Err(Locked);
                    }
                    if self.roster.opened_field_chests.binary_search(&chest_key).is_ok() {
                        return Err(NotAvailable);
                    }
                    if !self.can_collect_chest(catalog, row) {
                        return Err(RewardUnavailable);
                    }
                    if self.roster.opened_field_chests.len() >= astralia_core::domain::MAX_OPENED_FIELD_CHESTS {
                        return Err(InventoryFull);
                    }
                    if !finish {
                        return Ok(None);
                    }
                    use rand::{Rng, SeedableRng};
                    let mut rng = rand::rngs::StdRng::seed_from_u64(chest_key ^ u64::from(self.player.0));
                    if let Some(rule) = row
                        .scripted_loot
                        .as_ref()
                        .filter(|rule| rule.items_supported(&|id| self.supports_chest_reward(catalog, id)))
                    {
                        let mut rewards = Vec::new();
                        roll_scripted_loot(rule, &mut rng, &mut 4096, &mut rewards).ok_or(RewardUnavailable)?;
                        rewards
                    } else {
                        let table = catalog.placement_chest_reward(row).ok_or(RewardUnavailable)?;
                        let mut rewards = table.fixed.clone();
                        for _ in 0..table.rolls {
                            rewards.push(table.pool[rng.random_range(0..table.pool.len())]);
                        }
                        rewards
                    }
                } else {
                    let state = self.placement_gadget_state(index, row.state);
                    if row.item == 0 || !self.elemental_gadget_interactive(catalog, row, state) {
                        return Err(RewardUnavailable);
                    }
                    if !finish {
                        return Ok(None);
                    }
                    vec![(row.item, 1)]
                };
                let refresh = row.refresh_seconds;
                let [x, y, z] = row.position;
                let at = Vec3 { x, y, z };
                let rewards = if chest {
                    let prior_epoch = self.mutation_epoch;
                    let next_epoch = prior_epoch.checked_add(1).ok_or(InventoryFull)?;
                    let catalog = self.placements.catalog.clone().ok_or(RewardUnavailable)?;
                    let staged = self.stage_field_drops(&catalog, at, &rewards)?;
                    self.mutation_epoch = self.mutation_epoch.max(next_epoch);
                    staged
                } else {
                    self.grant_placement_rewards(&rewards)?
                };
                position = Some(at);
                if chest {
                    let mut opened = self.roster.opened_field_chests.to_vec();
                    let index = opened.partition_point(|&id| id < chest_key);
                    opened.insert(index, chest_key);
                    self.roster.opened_field_chests = opened.into();
                }
                let now = Instant::now();
                if chest {
                    self.placements
                        .pending_removals
                        .insert(index, (now + FIELD_OPEN_ANIMATION, true));
                } else {
                    self.placements.visible.remove(&index);
                }
                if let Some(seconds) = refresh {
                    self.placements
                        .pending_refresh
                        .insert(index, now + Duration::from_secs(u64::from(seconds)));
                }
                self.placements.gathered.insert(index);
                Ok(Some(rewards))
            })();
            Event::PlacementGathered {
                instance,
                gadget: response_gadget,
                finish,
                chest,
                animal,
                group: source.0,
                config: source.1,
                position,
                result,
            }
        }

        fn can_collect_chest(&self, catalog: &Catalog, row: &Placement) -> bool {
            row.scripted_loot
                .as_ref()
                .is_some_and(|rule| rule.items_supported(&|id| self.supports_chest_reward(catalog, id)))
                || catalog.placement_chest_reward(row).is_some_and(|table| {
                    (!table.fixed.is_empty() || table.rolls > 0)
                        && table
                            .fixed
                            .iter()
                            .chain(&table.pool)
                            .all(|&(item, _)| self.supports_chest_reward(catalog, item))
                })
        }

        fn supports_chest_reward(&self, catalog: &Catalog, item: u32) -> bool {
            item == catalog.character_exp_item
                || (self.supports_placement_reward(item)
                    && (catalog.drop_gadgets.contains_key(&item)
                        || catalog.direct_virtual_reward_items.contains(&item)))
        }

        fn supports_placement_reward(&self, item: u32) -> bool {
            Self::material_storage(item).is_some()
                || self
                    .chat
                    .weapons
                    .as_ref()
                    .is_some_and(|weapons| weapons.get(item).is_some())
        }

        fn stage_field_drops(
            &mut self,
            catalog: &Catalog,
            position: Vec3,
            rewards: &[(u32, u32)],
        ) -> Result<Vec<(u32, u32)>, PlacementGatherError> {
            use PlacementGatherError::*;
            let mut totals = BTreeMap::<u32, u32>::new();
            for &(item, count) in rewards.iter().filter(|row| row.1 != 0) {
                if item != catalog.character_exp_item
                    && !catalog.drop_gadgets.contains_key(&item)
                    && !catalog.direct_virtual_reward_items.contains(&item)
                {
                    return Err(RewardUnavailable);
                }
                let total = totals.entry(item).or_default();
                *total = total.checked_add(count).ok_or(InventoryFull)?;
            }
            if totals.is_empty() {
                return Ok(Vec::new());
            }
            let epoch = self.mutation_epoch.checked_add(1).ok_or(InventoryFull)?;
            let xp = totals.remove(&catalog.character_exp_item);
            let mut direct = Vec::new();
            totals.retain(|&item, count| {
                if catalog.direct_virtual_reward_items.contains(&item) {
                    direct.push((item, *count));
                    return false;
                }
                true
            });
            let weapon = |item| {
                self.chat
                    .weapons
                    .as_ref()
                    .is_some_and(|catalog| catalog.get(item).is_some())
            };
            let drop_count: u64 = totals
                .iter()
                .map(|(&item, &count)| if weapon(item) { u64::from(count) } else { 1 })
                .sum();
            let mut drops = self.roster.field_drops.to_vec();
            if drops.len() as u64 + drop_count > astralia_core::domain::MAX_FIELD_DROPS as u64 {
                return Err(InventoryFull);
            }
            let used = drops.iter().map(|row| row.instance).collect::<BTreeSet<_>>();
            let start = astralia_core::domain::FIRST_FIELD_DROP_INSTANCE;
            let slots = astralia_core::domain::FIELD_DROP_INSTANCE_COUNT;
            let cursor = self.placements.next_drop_offset;
            let mut free = (0..slots)
                .map(|offset| start + (cursor + offset) % slots)
                .filter(|id| !used.contains(id));
            let scene = self.scene_id();
            let mut next = cursor;
            let stacks = totals.iter().flat_map(|(&item, &count)| {
                let (entities, stack) = if weapon(item) { (count, 1) } else { (1, count) };
                (0..entities).map(move |_| (item, stack))
            });
            for (index, (item, count)) in stacks.enumerate() {
                let instance = free.next().ok_or(InventoryFull)?;
                next = (instance - start + 1) % slots;
                let angle = index as f32 * 2.399_963_1;
                let (z, x) = angle.sin_cos();
                let at = Vec3 {
                    x: position.x + x,
                    z: position.z + z,
                    ..position
                };
                if !at.within_bounds(astralia_core::MAX_TRANSFORM_COMPONENT) {
                    return Err(OutOfRange);
                }
                drops.push(astralia_core::domain::FieldDrop {
                    instance,
                    scene,
                    item,
                    count,
                    position_bits: [at.x.to_bits(), at.y.to_bits(), at.z.to_bits()],
                });
            }
            drops.sort_unstable_by_key(|row| row.instance);
            if !direct.is_empty() {
                self.grant_placement_rewards(&direct)?;
            }
            self.placements.next_drop_offset = next;
            let expires = Instant::now() + FIELD_DROP_LIFETIME;
            for row in &drops {
                self.placements.drop_expiry.entry(row.instance).or_insert(expires);
            }
            self.roster.field_drops = drops.into();
            self.mutation_epoch = self.mutation_epoch.max(epoch);
            if let Some(amount) = xp {
                self.placements
                    .pending_reward_events
                    .push(Event::FieldCharacterExperience { amount });
            }
            Ok(direct)
        }

        pub fn publish_field_drops(&mut self, out: &mut Vec<Event>) {
            let Some(player) = self.position() else {
                return;
            };
            let scene = self.scene_id();
            let mut nearby = BTreeSet::new();
            let mut added = Vec::new();
            for drop in self.roster.field_drops.iter().filter(|drop| drop.scene == scene) {
                let position = drop.position();
                if distance_squared(position, player) <= DROP_VISIBILITY_DISTANCE.powi(2) {
                    let Some(&gadget) = self
                        .placements
                        .catalog
                        .as_ref()
                        .and_then(|catalog| catalog.drop_gadgets.get(&drop.item))
                    else {
                        continue;
                    };
                    nearby.insert(drop.instance);
                    if !self.placements.visible_drops.contains(&drop.instance) {
                        added.push(PlacementEntity::Drop {
                            instance: drop.instance,
                            gadget,
                            item: drop.item,
                            count: drop.count,
                            weapon: self
                                .chat
                                .weapons
                                .as_ref()
                                .is_some_and(|catalog| catalog.get(drop.item).is_some()),
                            position,
                        });
                    }
                }
            }
            let removed = self
                .placements
                .visible_drops
                .difference(&nearby)
                .map(|&instance| PlacementEntityKey {
                    instance,
                    npc: false,
                    monster: false,
                })
                .collect::<Vec<_>>();
            self.placements.visible_drops = nearby;
            if !added.is_empty() || !removed.is_empty() {
                out.push(Event::WorldPlacements { scene, added, removed });
            }
        }

        fn pick_field_drop(&mut self, instance: u32, gadget: u32, finish: bool) -> Event {
            use PlacementGatherError::*;
            let mut position = None;
            let result = (|| {
                let index = self
                    .roster
                    .field_drops
                    .binary_search_by_key(&instance, |row| row.instance)
                    .map_err(|_| NotAvailable)?;
                if !self.placements.visible_drops.contains(&instance) {
                    return Err(NotAvailable);
                }
                let drop = self.roster.field_drops[index];
                let expected = self
                    .placements
                    .catalog
                    .as_ref()
                    .and_then(|catalog| catalog.drop_gadgets.get(&drop.item))
                    .copied();
                if drop.scene != self.scene_id() || expected.is_none() || (gadget != 0 && expected != Some(gadget))
                {
                    return Err(NotAvailable);
                }
                let at = drop.position();
                if !self
                    .position()
                    .is_some_and(|player| distance_squared(at, player) <= 25.)
                {
                    return Err(OutOfRange);
                }
                if !finish {
                    return Ok(None);
                }
                let rewards = self.grant_placement_rewards(&[(drop.item, drop.count)])?;
                let mut drops = self.roster.field_drops.to_vec();
                drops.remove(index);
                self.roster.field_drops = drops.into();
                self.placements.visible_drops.remove(&instance);
                self.placements.drop_expiry.remove(&instance);
                position = Some(at);
                Ok(Some(rewards))
            })();
            Event::PlacementGathered {
                instance,
                gadget,
                finish,
                chest: false,
                animal: false,
                group: 0,
                config: 0,
                position,
                result,
            }
        }

        fn grant_placement_rewards(
            &mut self,
            rewards: &[(u32, u32)],
        ) -> Result<Vec<(u32, u32)>, PlacementGatherError> {
            use PlacementGatherError::*;
            if rewards.is_empty() {
                return Err(RewardUnavailable);
            }
            let previous = self.roster.clone();
            let epoch = self.mutation_epoch;
            let mut totals = std::collections::BTreeMap::<u32, u32>::new();
            for &(id, count) in rewards {
                let total = totals.entry(id).or_default();
                *total = total.checked_add(count).ok_or(InventoryFull)?;
            }
            for (&id, &count) in &totals {
                let result = if Self::material_storage(id).is_some() {
                    self.grant_material(id, count)
                        .ok()
                        .filter(|&added| added == count)
                        .map(|_| ())
                        .ok_or(InventoryFull)
                } else if self
                    .chat
                    .weapons
                    .as_ref()
                    .is_some_and(|catalog| catalog.get(id).is_some())
                {
                    u16::try_from(count)
                        .ok()
                        .and_then(|count| self.grant_weapons(Some(id), false, 1, count, None).ok())
                        .map(|_| ())
                        .ok_or(InventoryFull)
                } else {
                    Err(RewardUnavailable)
                };
                if let Err(error) = result {
                    self.roster = previous;
                    self.mutation_epoch = epoch;
                    return Err(error);
                }
            }
            Ok(totals.into_iter().collect())
        }
    }
}

pub use placements::roll_chest_loot;
mod shops {
    use crate::world::World;
    use astralia_core::domain::Event;
    use std::collections::BTreeMap;
    impl World {
        pub fn sync_material_balances(&mut self, balances: &[(u32, u32)]) -> bool {
            let mut roster = self.roster.clone();
            let mut items: BTreeMap<_, _> = roster.materials.iter().copied().collect();
            for &(id, count) in balances {
                if id == 0 {
                    return false;
                }
                if let Some(slot) = astralia_protocol::resource::ores::MATERIAL_IDS
                    .iter()
                    .position(|&item| item == id)
                {
                    roster.ore_materials[slot] = count;
                    items.remove(&id);
                } else if count == 0 {
                    items.remove(&id);
                } else {
                    items.insert(id, count);
                }
            }
            roster.materials = items.into_iter().collect::<Vec<_>>().into();
            if !roster.valid() {
                return false;
            }
            if roster == self.roster {
                return true;
            }
            let Some(epoch) = self.mutation_epoch.checked_add(1) else {
                return false;
            };
            self.roster = roster;
            self.mutation_epoch = epoch;
            true
        }

        pub fn purchase(&mut self, shop_type: u32, goods_id: u32, quantity: u32) -> Event {
            let fail = |retcode| Event::ShopPurchased {
                shop_type,
                count: quantity,
                retcode,
                changes: Vec::new(),
            };
            let Some(goods) = astralia_protocol::resource::shops::catalogue()
                .get(&shop_type)
                .and_then(|rows| rows.iter().find(|g| g.goods_id == goods_id))
            else {
                return fail(701);
            };
            if quantity == 0 || quantity > 99999 {
                return fail(705);
            }
            if goods.stack_limit == 0 {
                return fail(701);
            }
            if !goods.precondition.is_empty()
                && !(goods.precondition == "SHOP_PRECONDITION_REST"
                    && astralia_protocol::resource::shops::remainder_available(
                        shop_type,
                        &self.roster.shop_purchases,
                    ))
            {
                return fail(710);
            }
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            if (goods.begin_time != 0 && now < u64::from(goods.begin_time))
                || (goods.end_time != 0 && now >= u64::from(goods.end_time))
            {
                return fail(703);
            }
            let mut stock: BTreeMap<_, _> = self.roster.shop_purchases.iter().copied().collect();
            let Some(bought) = stock.get(&goods_id).copied().unwrap_or(0).checked_add(quantity) else {
                return fail(701);
            };
            if goods.buy_limit > 0 && bought > goods.buy_limit {
                return fail(704);
            }
            let mut items: BTreeMap<_, _> = self.roster.materials.iter().copied().collect();
            let ids = astralia_protocol::resource::ores::MATERIAL_IDS;
            for (id, count) in ids.into_iter().zip(self.roster.ore_materials) {
                items.insert(id, count);
            }
            let mut changed = std::collections::BTreeSet::new();
            for cost in &goods.costs {
                let Some(required) = cost.count.checked_mul(quantity) else {
                    return fail(701);
                };
                let Some(remaining) = items.get(&cost.id).copied().unwrap_or(0).checked_sub(required) else {
                    return fail(702);
                };
                items.insert(cost.id, remaining);
                changed.insert(cost.id);
            }
            let Some(total) = goods
                .item_count
                .checked_mul(quantity)
                .and_then(|n| items.get(&goods.item_id).copied().unwrap_or(0).checked_add(n))
                .filter(|n| *n <= goods.stack_limit)
            else {
                return fail(701);
            };
            items.insert(goods.item_id, total);
            changed.insert(goods.item_id);
            stock.insert(goods_id, bought);
            let mut roster = self.roster.clone();
            for (i, id) in ids.into_iter().enumerate() {
                roster.ore_materials[i] = items.get(&id).copied().unwrap_or(0);
            }
            roster.materials = items
                .iter()
                .filter(|(id, n)| !ids.contains(id) && **n > 0)
                .map(|(id, n)| (*id, *n))
                .collect::<Vec<_>>()
                .into();
            roster.shop_purchases = stock.into_iter().collect::<Vec<_>>().into();
            if !roster.valid() {
                return fail(701);
            }
            let Some(epoch) = self.mutation_epoch.checked_add(1) else {
                return fail(701);
            };
            self.roster = roster;
            self.mutation_epoch = epoch;
            Event::ShopPurchased {
                shop_type,
                count: quantity,
                retcode: 0,
                changes: changed.into_iter().map(|id| (id, items[&id])).collect(),
            }
        }

        pub fn credit_material(&mut self, item_id: u32, count: u32) -> bool {
            if item_id == 0 || count == 0 {
                return false;
            }
            let mut mats: BTreeMap<u32, u32> = self.roster.materials.iter().copied().collect();
            let entry = mats.entry(item_id).or_insert(0);
            *entry = entry.saturating_add(count).min(999_999);
            let mut roster = self.roster.clone();
            roster.materials = mats.into_iter().collect::<Vec<_>>().into();
            if !roster.valid() {
                return false;
            }
            let Some(epoch) = self.mutation_epoch.checked_add(1) else {
                return false;
            };
            self.roster = roster;
            self.mutation_epoch = epoch;
            true
        }
    }
}

pub mod stamina {
    use astralia_core::domain::{StaminaChange, StaminaFlow};
    use std::time::{Duration, Instant};
    #[derive(Debug)]
    struct ActiveFlow {
        disable_recovery: bool,
        remove_movement_cost: bool,
        drain: f64,
        end: Option<Instant>,
        pulses: Vec<(StaminaChange, Instant)>,
    }
    #[derive(Debug)]
    pub struct Stamina {
        active_avatar: u32,
        effects: std::collections::BTreeMap<(u32, u64), (f64, f64)>,
        flows: std::collections::BTreeMap<(u32, u64), ActiveFlow>,
        current: f64,
        maximum: u32,
        motion: i32,
        clock: Option<Instant>,
        recover_after: Option<Instant>,
        recovery: f64,
        last_sent: u32,
        special_modifiers: std::collections::BTreeSet<u32>,
        team: [u32; 4],
        resonance_cost_ratio: f64,
        resonance_recovery_ratio: f64,
        encounter_cost_ratio: f64,
        timed_cost_reduction: Option<(Instant, f64)>,
        dash_restart: bool,
        native_dash_entries: bool,
        consumption_enabled: bool,
        dash_modifiers: std::collections::BTreeSet<u32>,
    }
    impl Default for Stamina {
        fn default() -> Self {
            Self::new(
                astralia_protocol::resource::stamina::rules()
                    .and_then(|r| r.maximum())
                    .unwrap_or(0),
            )
        }
    }
    impl Stamina {
        pub fn new(maximum: u32) -> Self {
            Self {
                active_avatar: 0,
                effects: Default::default(),
                flows: Default::default(),
                current: maximum as f64,
                maximum,
                motion: astralia_protocol::resource::stamina::rules()
                    .and_then(|rules| rules.motion_id("MotionStandby"))
                    .unwrap_or_default(),
                clock: None,
                recover_after: None,
                recovery: 0.,
                last_sent: maximum,
                special_modifiers: Default::default(),
                team: [0; 4],
                resonance_cost_ratio: 0.0,
                resonance_recovery_ratio: 0.0,
                encounter_cost_ratio: 0.0,
                timed_cost_reduction: None,
                dash_restart: false,
                native_dash_entries: false,
                consumption_enabled: true,
                dash_modifiers: Default::default(),
            }
        }
        pub fn current(&self) -> u32 {
            self.current.round().clamp(0., self.maximum as f64) as u32
        }
        pub fn fill(&mut self, now: Instant) {
            self.advance(now);
            self.current = self.maximum as f64;
            self.last_sent = self.maximum;
        }
        pub fn activity(&self) -> i32 {
            self.motion
        }
        pub fn set_consumption(&mut self, enabled: bool, now: Instant) {
            self.advance(now);
            self.consumption_enabled = enabled;
        }
        pub fn use_native_dash_entries(&mut self) {
            self.native_dash_entries = true;
        }
        pub fn dash_event(&mut self, id: u32, added: bool, now: Instant) {
            self.advance(now);
            if !added {
                self.dash_modifiers.remove(&id);
                return;
            }
            if !self.dash_modifiers.insert(id) {
                return;
            }
            if let Some(r) = astralia_protocol::resource::stamina::rules() {
                self.cost(
                    (r.constant("DASH_BS_COST_STAMINA") + self.delta("Actor_CostDashBsStaminaDelta"))
                        * self.cost_ratio("MotionDashBeforeShake")
                        * 100.,
                    now,
                );
            }
        }
        pub fn set_team(&mut self, team: [u32; 4]) {
            self.effects.retain(|&(id, _), _| team.contains(&id));
            self.flows.retain(|&(id, _), _| team.contains(&id));
            self.team = team;
        }
        pub fn set_team_resonance(&mut self, team: [u32; 4], ratios: (f64, f64), now: Instant) {
            if self.team != team || (self.resonance_cost_ratio, self.resonance_recovery_ratio) != ratios {
                self.advance(now);
                self.set_team(team);
                (self.resonance_cost_ratio, self.resonance_recovery_ratio) = ratios;
            }
        }
        fn movement_state(&self, motion: &str) -> &'static str {
            let special = !self.special_modifiers.is_empty();
            match motion {
                "MotionDash" | "MotionDangerDash" if special => "SpecialSprint",
                "MotionDashBeforeShake" if special => "SpecialSprintBS",
                "MotionDash" | "MotionDangerDash" => "Sprint",
                "MotionDashBeforeShake" => "SprintBS",
                "MotionClimb" | "MotionClimbJump" => "Climb",
                "MotionFly" | "MotionFlyIdle" | "MotionFlySlow" | "MotionFlyFast" => "Fly",
                "MotionSwimMove" | "MotionSwimIdle" | "MotionSwimJump" | "MotionSwimDash" => "Swim",
                _ => "",
            }
        }
        fn cost_ratio(&self, motion: &str) -> f64 {
            if !motion.is_empty()
                && self
                    .flows
                    .iter()
                    .any(|(&(id, _), flow)| id == self.active_avatar && flow.remove_movement_cost)
            {
                return 0.;
            }
            let state = self.movement_state(motion);
            let innate = astralia_protocol::resource::stamina::rules()
                .map_or(0., |r| r.innate_cost_ratio(&self.team, state));
            let reduction = self.timed_cost_reduction.map_or(0., |(_, ratio)| ratio);
            let extra = self
                .effects
                .iter()
                .filter(|((avatar, _), _)| *avatar == self.active_avatar)
                .map(|(_, &(cost, _))| cost)
                .sum::<f64>();
            (1. + self.resonance_cost_ratio + self.encounter_cost_ratio + innate + extra - reduction).max(0.)
        }
        pub(super) fn set_encounter_cost_ratio(&mut self, ratio: f64, now: Instant) {
            if ratio.is_finite() && ratio != self.encounter_cost_ratio {
                self.advance(now);
                self.encounter_cost_ratio = ratio;
            }
        }
        pub fn set_timed_cost_reduction(&mut self, reduction: Option<(Instant, f64)>, now: Instant) {
            self.advance(now);
            self.timed_cost_reduction = reduction.filter(|(expires, _)| *expires > now);
        }
        pub fn special_modifier(&mut self, id: u32, added: bool, now: Instant) {
            self.advance(now);
            if added {
                self.special_modifiers.insert(id);
            } else {
                self.special_modifiers.remove(&id);
            }
        }
        fn delta(&self, key: &str) -> f64 {
            if self.special_modifiers.is_empty() {
                return 0.;
            }
            astralia_protocol::resource::stamina::rules()
                .and_then(|r| r.anastasya.properties.get(key))
                .copied()
                .unwrap_or(0.)
        }
        pub(crate) fn effect(&mut self, avatar: u32, instance: u64, ratios: Option<(f32, f32)>, now: Instant) {
            if instance == 0 || avatar == 0 {
                return;
            }
            self.advance(now);
            match ratios {
                Some((cost, regen)) if cost.is_finite() && regen.is_finite() => {
                    self.effects
                        .insert((avatar, instance), (f64::from(cost), f64::from(regen)));
                }
                None => {
                    self.effects.remove(&(avatar, instance));
                    self.flows.remove(&(avatar, instance));
                }
                _ => {}
            }
        }
        pub(crate) fn clear_effects(&mut self) {
            self.effects.clear();
            self.flows.clear();
        }
        fn apply_change(&mut self, change: &StaminaChange, at: Instant) {
            if !change.excluded_states.is_empty() {
                let Some(motion) =
                    astralia_protocol::resource::stamina::rules().and_then(|r| r.motion(self.motion))
                else {
                    return;
                };
                if change.excluded_states.iter().any(|s| s == self.movement_state(motion)) {
                    return;
                }
            }
            if change
                .below
                .is_some_and(|limit| self.current >= f64::from(limit) * 100.)
            {
                return;
            }
            let amount = f64::from(change.points) * 100.;
            if amount < 0. {
                self.cost(-amount * self.cost_ratio(""), at);
            } else if amount.is_finite() {
                self.current = (self.current + amount).min(f64::from(self.maximum));
            }
        }
        pub(crate) fn start_flow(&mut self, avatar: u32, instance: u64, flow: &StaminaFlow, now: Instant) {
            if instance == 0 {
                if avatar == self.active_avatar {
                    for change in flow.changes.iter().filter(|c| c.period.is_none()) {
                        self.apply_change(change, now);
                    }
                }
                return;
            }
            let key = (avatar, instance);
            if !self.effects.contains_key(&key) || self.flows.contains_key(&key) {
                return;
            }
            let mut pulses = Vec::new();
            for change in &flow.changes {
                if let Some(interval) = change.period {
                    if !interval.is_zero()
                        && let Some(next) = now.checked_add(interval)
                    {
                        pulses.push((change.clone(), next));
                    }
                } else if avatar == self.active_avatar {
                    self.apply_change(change, now);
                }
            }
            let drain = f64::from(flow.points_per_second) * 100.
                + f64::from(flow.max_ratio_per_second) * f64::from(self.maximum);
            self.flows.insert(
                key,
                ActiveFlow {
                    disable_recovery: flow.disable_recovery,
                    remove_movement_cost: flow.remove_movement_cost,
                    drain,
                    end: flow.duration.and_then(|duration| now.checked_add(duration)),
                    pulses,
                },
            );
        }
        pub fn set_avatar(&mut self, avatar: u32) {
            self.active_avatar = avatar;
            self.recovery =
                astralia_protocol::resource::stamina::rules().map_or(0., |r| r.recovery(avatar) * 100.);
        }
        pub(crate) fn spend_base_skill(&mut self, points: f32, now: Instant) {
            if !points.is_finite() || points <= 0. || f64::from(points) * 100. > f64::from(self.maximum) {
                return;
            }
            self.advance(now);
            self.cost(f64::from(points) * 100. * self.cost_ratio(""), now);
        }
        pub(crate) fn spend_skill(&mut self, points: f32, now: Instant) {
            if !points.is_finite() || points <= 0. || f64::from(points) * 100. > f64::from(self.maximum) {
                return;
            }
            self.advance(now);
            self.cost(f64::from(points) * 100. * (1. + self.encounter_cost_ratio).max(0.), now);
        }
        fn cost(&mut self, amount: f64, now: Instant) {
            if amount <= 0. || !self.consumption_enabled {
                return;
            }
            self.current = (self.current - amount).max(0.);
            self.delay_recovery(now);
        }
        fn delay_recovery(&mut self, now: Instant) {
            let wait = astralia_protocol::resource::stamina::rules()
                .map_or(0., |r| r.constant("STAMINA_RECOVER_WAIT_TIME"));
            self.recover_after = now.checked_add(Duration::from_secs_f64(wait));
        }
        pub fn advance(&mut self, now: Instant) {
            while let Some(boundary) = self
                .flows
                .values()
                .flat_map(|f| f.end.into_iter().chain(f.pulses.iter().map(|(_, next)| *next)))
                .filter(|&at| at <= now)
                .min()
            {
                self.advance_timed(boundary);
                let mut changes = Vec::new();
                self.flows.retain(|&(avatar, instance), flow| {
                    flow.pulses.retain_mut(|(change, next)| {
                        if *next > boundary {
                            return true;
                        }
                        if avatar == self.active_avatar {
                            changes.push(change.clone());
                        }
                        let Some(period) = change.period else {
                            return false;
                        };
                        let Some(at) = next.checked_add(period) else {
                            return false;
                        };
                        *next = at;
                        true
                    });
                    if flow.end == Some(boundary) {
                        self.effects.remove(&(avatar, instance));
                        return false;
                    }
                    true
                });
                for change in changes {
                    self.apply_change(&change, boundary);
                }
            }
            self.advance_timed(now);
        }
        fn advance_timed(&mut self, now: Instant) {
            if let Some((expires, _)) = self.timed_cost_reduction
                && now >= expires
            {
                self.advance_activity(expires);
                self.timed_cost_reduction = None;
            }
            self.advance_activity(now);
        }
        fn advance_activity(&mut self, now: Instant) {
            let Some(previous) = self.clock else {
                self.clock = Some(now);
                return;
            };
            if now <= previous {
                return;
            }
            self.clock = Some(now);
            let Some(rules) = astralia_protocol::resource::stamina::rules() else {
                return;
            };
            let Some(motion) = rules.motion(self.motion) else {
                return;
            };
            let rate = match motion {
                "MotionDashBeforeShake" if self.dash_restart || !self.special_modifiers.is_empty() => {
                    rules.constant("DASH_COST_STAMINA") + self.delta("Actor_CostDashStaminaDelta")
                }
                "MotionDash" | "MotionDangerDash" => {
                    rules.constant("DASH_COST_STAMINA") + self.delta("Actor_CostDashStaminaDelta")
                }
                "MotionFly" | "MotionFlySlow" | "MotionFlyFast" => rules.constant("FLY_COST_STAMINA"),
                "MotionSwimMove" => rules.constant("SWIM_COST_STAMINA"),
                "MotionSwimDash" => rules.constant("SWIM_DASH_COST_STAMINA_PER_SECOND"),
                _ => 0.,
            };
            if motion == "MotionDashBeforeShake" && self.consumption_enabled {
                self.delay_recovery(now);
            }
            let held_rate = self
                .flows
                .iter()
                .filter(|((avatar, _), _)| *avatar == self.active_avatar)
                .map(|(_, flow)| flow.drain)
                .sum::<f64>();
            if rate > 0. || held_rate > 0. {
                self.cost(
                    (rate * self.cost_ratio(motion) * 100. + held_rate * self.cost_ratio(""))
                        * now.duration_since(previous).as_secs_f64(),
                    now,
                );
            } else if matches!(
                motion,
                "MotionStandby"
                    | "MotionStandbyMove"
                    | "MotionWalk"
                    | "MotionRun"
                    | "MotionJump"
                    | "MotionPoweredFly"
                    | "MotionLadderToStandby"
                    | "MotionDangerStandby"
                    | "MotionDangerStandbyMove"
                    | "MotionDangerWalk"
                    | "MotionDangerRun"
                    | "MotionCrouchIdle"
                    | "MotionCrouchMove"
                    | "MotionSitIdle"
            ) {
                if self
                    .flows
                    .iter()
                    .any(|(&(id, _), flow)| id == self.active_avatar && flow.disable_recovery)
                {
                    return;
                }
                let start = if motion == "MotionPoweredFly" {
                    previous
                } else {
                    self.recover_after.unwrap_or(previous).max(previous)
                };
                if now > start {
                    self.current = (self.current
                        + self.recovery
                            * (1.
                                + self.resonance_recovery_ratio
                                + self
                                    .effects
                                    .iter()
                                    .filter(|((avatar, _), _)| *avatar == self.active_avatar)
                                    .map(|(_, v)| v.1)
                                    .sum::<f64>())
                            .max(0.)
                            * now.duration_since(start).as_secs_f64())
                    .min(self.maximum as f64);
                }
            }
        }
        pub fn step(&mut self, pitch: f32, now: Instant) {
            if !pitch.is_finite() {
                return;
            }
            self.advance(now);
            let Some(rules) = astralia_protocol::resource::stamina::rules() else {
                return;
            };
            let Some(name) = rules.motion(self.motion) else {
                return;
            };
            let points = match name {
                "MotionClimb" => rules.climb_cost(pitch, false),
                "MotionSwimMove" | "MotionSwimIdle" | "MotionSwimJump" => {
                    Some(rules.constant("SWIM_COST_STAMINA"))
                }
                _ => return,
            };
            if let Some(cost) = points {
                self.cost(cost * self.cost_ratio(name) * 100., now);
            } else {
            }
        }

        pub fn motion_at(&mut self, motion: i32, pitch: f32, now: Instant) {
            self.advance(now);
            if motion == self.motion {
                return;
            }
            let Some(rules) = astralia_protocol::resource::stamina::rules() else {
                return;
            };
            let previous = rules.motion(self.motion);
            self.motion = motion;
            let Some(name) = rules.motion(motion) else {
                return;
            };
            self.dash_restart =
                name == "MotionDashBeforeShake" && matches!(previous, Some("MotionDash" | "MotionDangerDash"));
            let cost = match name {
                "MotionDashBeforeShake" if !self.native_dash_entries => {
                    rules.constant("DASH_BS_COST_STAMINA") + self.delta("Actor_CostDashBsStaminaDelta")
                }
                "MotionClimbJump" => {
                    let Some(amount) = rules.climb_cost(pitch, true) else {
                        return;
                    };
                    amount
                }
                "MotionSwimDash" => rules.constant("SWIM_DASH_COST_STAMINA"),
                "MotionCrouchRoll" => rules.constant("CROUCH_ROLL_COST_STAMINA"),
                _ => 0.,
            };
            self.cost(cost * self.cost_ratio(name) * 100., now);
        }
        pub fn suspend(&mut self, now: Instant) {
            self.advance(now);
            for key in self.flows.keys() {
                self.effects.remove(key);
            }
            self.flows.clear();
            self.motion = 0;
            self.dash_restart = false;
            self.special_modifiers.clear();
            self.dash_modifiers.clear();
            self.native_dash_entries = false;
        }
        pub fn notification(&mut self) -> Option<u32> {
            let value = self.current();
            if value == self.last_sent && self.consumption_enabled {
                return None;
            }
            self.last_sent = value;
            Some(value)
        }
    }
}

pub mod stygian {
    use super::*;
    use astralia_core::domain::{SpawnedMonster, TimedChallengePhase, TimedChallengeState, TransferPoint};
    pub use astralia_protocol::canonical::stygian::is_stygian_scene;
    use astralia_protocol::resource::catalogs::stygian as catalog;
    use std::time::{Duration, Instant};
    const READY_DIGIT: Duration = Duration::from_secs(1);
    pub const FINAL_READY_DIGIT: Duration = Duration::from_millis(1650);
    const READY_DURATION_MS: u32 = (READY_DIGIT.as_millis() * 2 + FINAL_READY_DIGIT.as_millis()) as u32;
    pub const BATTLE_SECONDS: u32 = astralia_core::domain::TIMED_CHALLENGE_BATTLE_SECONDS;
    pub const ULTIMATE_BATTLE_SECONDS: u32 = 180;
    pub fn battle_seconds(_difficulty: u32) -> u32 {
        BATTLE_SECONDS
    }
    use astralia_protocol::canonical::world::ARENA_CENTER;
    pub use astralia_protocol::canonical::world::PLAYER_SPAWN;

    fn preload_position(center: Vec3, player: Vec3, radius: Option<f32>) -> Vec3 {
        let mut preview = center;
        preview.y -= 8.;
        if let Some(radius) = radius {
            let dx = center.x - player.x;
            let dz = center.z - player.z;
            let distance = dx.hypot(dz);
            if distance > 0. {
                preview.x += radius * dx / distance;
                preview.z += radius * dz / distance;
            } else {
                preview.x += radius * 2.;
            }
        }
        preview
    }
    pub fn arena(round: u32) -> Option<TransferPoint> {
        Some(TransferPoint {
            scene: astralia_protocol::canonical::stygian::arena_for(round)?.scene,
            point: 0,
            position: PLAYER_SPAWN,
            rotation: Vec3 { x: 0., y: 90., z: 0. },
        })
    }
    #[derive(Debug, Default)]
    pub struct Challenge {
        boss_health: Option<(f64, f64)>,
        pub state: TimedChallengeState,
        pub return_to: Option<TransferPoint>,
        pub return_team: Option<([u32; 4], u32, u32)>,
        pub temporary_team: Option<[u32; 4]>,
        pub start_after_load: bool,
        pub preload_entity: Option<u32>,
        pub preload_ready: bool,
        pub spawned: bool,
        pub boss_entity: Option<u32>,
        pub phase: Option<TimedChallengePhase>,
        pub deadline: Option<Instant>,
        pub started: Option<Instant>,
        pub last_hud: Option<Instant>,
        pub hud_boots: u8,
        pub hud_second: Option<u32>,
        pub countdown_second: u32,
    }
    impl Challenge {
        fn health_pool(&mut self, entity: u32, previous: f32) -> Option<&mut (f64, f64)> {
            if self.boss_entity != Some(entity) {
                return None;
            }
            let pool = self.boss_health.as_mut()?;
            let (maximum, remaining) = pool;
            if previous != *remaining as f32 {
                *remaining = if previous == *maximum as f32 {
                    *maximum
                } else {
                    f64::from(previous)
                };
            }
            Some(pool)
        }

        pub(super) fn hp_amount(
            &mut self,
            entity: u32,
            maximum: f32,
            previous: f32,
            ratio: f32,
            current_ratio: f32,
            flat: f32,
        ) -> f64 {
            match self.health_pool(entity, previous) {
                Some((max, hp)) => *max * f64::from(ratio) + *hp * f64::from(current_ratio) + f64::from(flat),
                None => f64::from(maximum * ratio + previous * current_ratio + flat),
            }
        }

        pub(super) fn adjust_hp(&mut self, entity: u32, previous: f32, delta: f64, floor: f32) -> Option<f32> {
            let (maximum, remaining) = self.health_pool(entity, previous)?;
            *remaining = (*remaining + delta).max(f64::from(floor).min(*remaining)).min(*maximum);
            Some(*remaining as f32)
        }
    }
    impl World {
        pub fn replace_stygian_teams(&mut self, teams: [[u32; 4]; 3]) {
            for (index, team) in teams.iter().enumerate() {
                if *team != self.stygian.state.teams[index] {
                    self.clear_stygian_round_record(index);
                }
            }
            if self.stygian.state.teams != teams {
                self.mutation_epoch += 1;
            }
            self.stygian.state.teams = teams;
        }
        pub fn clear_stygian_round_record(&mut self, index: usize) {
            let difficulty = self.stygian.state.difficulty.clamp(1, 6) as usize - 1;
            if self.stygian.state.completed[difficulty][index]
                || self.stygian.state.best_times[difficulty][index] > 0
            {
                self.stygian.state.best_times[difficulty][index] = 0;
                self.stygian.state.completed[difficulty][index] = false;
                let bit = difficulty * 3 + index;
                self.roster.timed_challenge_completed[bit / 32] &= !(1 << (bit % 32));
                self.mutation_epoch += 1;
            }
        }
        pub fn prepare_stygian(&mut self, difficulty: u32, teams: [[u32; 4]; 3]) -> bool {
            if !(1..=6).contains(&difficulty) {
                return false;
            }
            if difficulty >= 5 && catalog::high_hp().is_none() {
                return false;
            }
            for round in 1..=teams.len() as u32 {
                if arena(round).is_none() {
                    return false;
                }
            }
            let Some(catalog) = &self.chat.catalog else {
                return false;
            };
            if catalog::monsters_grid()[difficulty as usize - 1]
                .iter()
                .any(|id| catalog.get(*id).is_none())
            {
                return false;
            }
            if self.stygian.return_to.is_none() {
                self.stygian.return_to = Some(if is_stygian_scene(self.scene_id()) {
                    TransferPoint {
                        scene: crate::settings::current().spawn.scene,
                        point: 0,
                        position: crate::settings::current().spawn.position(),
                        rotation: crate::settings::current().spawn.rotation(),
                    }
                } else {
                    TransferPoint {
                        scene: self.scene_id(),
                        point: 0,
                        position: self.position().unwrap_or(crate::settings::current().spawn.position()),
                        rotation: self
                            .snapshot()
                            .map_or(crate::settings::current().spawn.rotation(), |s| s.rotation),
                    }
                });
            }
            let fallback = self.roster.team;
            let saved = self.stygian.state;
            self.stygian.state = TimedChallengeState {
                record_improved: false,
                previous_best: None,
                difficulty,
                round: 1,
                active: true,
                teams: std::array::from_fn(|i| {
                    if teams[i][0] != 0 {
                        teams[i]
                    } else if saved.teams[i][0] != 0 {
                        saved.teams[i]
                    } else {
                        fallback
                    }
                }),
                completed: saved.completed,
                best_times: saved.best_times,
            };
            if self.stygian.state.teams != saved.teams {
                self.mutation_epoch += 1;
            }
            self.reset_stygian_round();
            true
        }
        pub fn enforce_stygian_rules(&mut self) {
            self.chat.godmode = false;
            self.roster.skill_cooldown = false;
            self.roster.energy_full = false;
        }

        pub fn reset_stygian_round(&mut self) {
            self.enforce_stygian_rules();
            self.skirk_subtlety = astralia_combat::character::skirk::SerpentSubtlety::new();
            self.observe_mavuika_spirit(0.);
            self.stygian.state.record_improved = false;
            self.stygian.state.previous_best = None;
            self.stygian.preload_entity = None;
            self.stygian.preload_ready = false;
            self.stygian.boss_health = None;
            self.stygian.last_hud = None;
            self.stygian.hud_boots = 0;
            self.stygian.hud_second = None;
            self.stygian.countdown_second = 3;
            self.stygian.temporary_team = None;
            self.stygian.start_after_load = false;
            self.stygian.phase = Some(TimedChallengePhase::Prepared);
            self.stygian.deadline = None;
            self.stygian.started = None;
            self.stygian.spawned = false;
            self.stygian.boss_entity = None;
        }

        pub fn clear_stygian_combat_state(&mut self, now: Instant, events: &mut Vec<Event>) {
            self.clear_avatar_combat_state();
            self.stop_mitya_core();
            self.avatar_bonds.clear();
            self.revive_ready.clear();
            self.skirk_subtlety = astralia_combat::character::skirk::SerpentSubtlety::new();
            self.observe_mavuika_spirit(0.);
            let boss = self.stygian_boss().map(|monster| monster.entity_id);
            let mut removed = Vec::new();
            self.chat.spawned.retain(|monster| {
                if Some(monster.entity_id) == boss {
                    return true;
                }
                removed.push(monster.entity_id);
                false
            });
            for entity in &removed {
                if let Some(handle) = self.entities.handle_by_id(*entity) {
                    self.entities.remove(handle);
                }
                self.chat.health.remove(entity);
                self.chat.element_locks.remove(entity);
            }
            self.tick_monster_gadgets(now, events);
            if !removed.is_empty() {
                events.push(Event::ChatReply {
                    inventory_changed: false,
                    roster_changed: false,
                    messages: vec![],
                    monsters: vec![],
                    gadgets: vec![],
                    removed,
                    killed: false,
                });
            }
        }

        pub fn clear_stygian_transfer_state(&mut self) {
            self.clear_avatar_combat_state();
            self.stop_mitya_core();
            self.avatar_bonds.clear();
            self.revive_ready.clear();
        }
        pub fn preload_stygian_assets(&mut self, events: &mut Vec<Event>) {
            if self.stygian.phase != Some(TimedChallengePhase::Prepared) || self.stygian.preload_entity.is_some() {
                return;
            }
            if let Some(Event::ChatReply { mut monsters, .. }) = self.spawn_stygian() {
                let mut monster = monsters.remove(0);
                self.chat.spawned.retain(|m| m.entity_id != monster.entity_id);
                if let Some(h) = self.entities.handle_by_id(monster.entity_id) {
                    self.entities.remove(h);
                }
                let radius = astralia_protocol::resource::legend_actions::catalog()
                    .monster_configs
                    .get(&monster.monster_id.to_string())
                    .and_then(|cfg| cfg.get("preload_camera"))
                    .and_then(|zone| {
                        ["enter", "exit"]
                            .iter()
                            .filter_map(|key| zone.get(*key)?.as_f64().map(|r| r as f32))
                            .reduce(f32::max)
                    });
                monster.position = preload_position(monster.position, PLAYER_SPAWN, radius);
                self.stygian.spawned = false;
                self.stygian.boss_entity = None;
                self.stygian.preload_entity = Some(monster.entity_id);
                self.stygian.preload_ready = false;
                self.stygian.boss_health = None;
                events.push(Event::TimedChallengePreload { monster });
            }
        }
        pub fn load_stygian_boss(&mut self, now: Instant, events: &mut Vec<Event>) {
            if self.stygian.phase != Some(TimedChallengePhase::Prepared) {
                return;
            }
            self.preload_stygian_assets(events);
            if self.stygian.preload_entity.is_some() {
                self.stygian.phase = Some(TimedChallengePhase::Loading);
                self.stygian.deadline = Some(now + Duration::from_secs(30));
                events.push(Event::TimedChallengePhase {
                    state: self.stygian.state,
                    phase: TimedChallengePhase::Loading,
                    remaining_ms: 30000,
                    elapsed_seconds: 0,
                    success: false,
                });
            }
        }
        pub fn stygian_asset_ready(&mut self, entities: &[u32]) {
            if matches!(
                self.stygian.phase,
                Some(TimedChallengePhase::Loading | TimedChallengePhase::Prepared)
            ) && !self.stygian.preload_ready
                && self.stygian.preload_entity.is_some_and(|id| {
                    entities.contains(&astralia_protocol::canonical::world::monster_entity_id(id))
                })
            {
                self.stygian.preload_ready = true;
            }
        }
        pub fn begin_stygian_countdown(&mut self, now: Instant) -> Option<Event> {
            if !self.stygian.state.active || self.stygian.phase != Some(TimedChallengePhase::Prepared) {
                return None;
            }
            self.stygian.phase = Some(TimedChallengePhase::Countdown);
            self.enforce_stygian_rules();
            self.stamina.fill(now);
            self.stygian.countdown_second = 3;
            self.stygian.last_hud = Some(now);
            let remaining_ms = READY_DURATION_MS;
            self.stygian.deadline = Some(now + Duration::from_millis(u64::from(remaining_ms)));
            Some(Event::TimedChallengePhase {
                state: self.stygian.state,
                phase: TimedChallengePhase::Countdown,
                remaining_ms,
                elapsed_seconds: 0,
                success: false,
            })
        }
        pub fn tick_stygian(&mut self, now: Instant, events: &mut Vec<Event>) {
            if !self.stygian.state.active {
                return;
            }
            self.enforce_stygian_rules();
            match self.stygian.phase {
                Some(TimedChallengePhase::Loading)
                    if self.stygian.preload_ready || self.stygian.deadline.is_some_and(|d| now >= d) =>
                {
                    if let Some(id) = self.stygian.preload_entity.take() {
                        events.push(Event::ChatReply {
                            inventory_changed: false,
                            roster_changed: false,
                            messages: vec![],
                            monsters: vec![],
                            gadgets: vec![],
                            removed: vec![id],
                            killed: false,
                        });
                    }
                    self.stygian.phase = Some(TimedChallengePhase::Prepared);
                    self.stygian.deadline = None;
                    if self.stygian.preload_ready {
                        if let Some(e) = self.begin_stygian_countdown(now) {
                            events.push(Event::StaminaChanged {
                                current: self.stamina.current(),
                            });
                            events.push(e);
                        }
                    } else {
                        self.stygian.phase = Some(TimedChallengePhase::Finished);
                        events.push(Event::TimedChallengePhase {
                            state: self.stygian.state,
                            phase: TimedChallengePhase::Finished,
                            remaining_ms: 0,
                            elapsed_seconds: 0,
                            success: false,
                        });
                    }
                }
                Some(TimedChallengePhase::Countdown) => {
                    let Some(battle_start) = self.stygian.deadline else {
                        return;
                    };
                    let next = self.stygian.countdown_second;
                    if next > 1 {
                        let following_window = FINAL_READY_DIGIT + READY_DIGIT * (next - 2);
                        if now >= battle_start - FINAL_READY_DIGIT {
                            self.stygian.deadline = Some(now + following_window);
                        }
                    }
                    let battle_start = self.stygian.deadline.unwrap_or(battle_start);
                    if now < battle_start {
                        let remaining = battle_start - now;
                        let digit = if remaining <= FINAL_READY_DIGIT {
                            1
                        } else if remaining <= FINAL_READY_DIGIT + READY_DIGIT {
                            2
                        } else {
                            3
                        };
                        let refresh = digit == self.stygian.countdown_second;
                        if !refresh
                            || (digit > 1
                                && self
                                    .stygian
                                    .last_hud
                                    .is_some_and(|last| now.saturating_duration_since(last) >= READY_DIGIT / 4))
                        {
                            self.stygian.last_hud = Some(now);
                            self.stygian.countdown_second = digit;
                            events.push(Event::TimedChallengeHud {
                                phase: TimedChallengePhase::Countdown,
                                battle_start: Some(battle_start),
                                monster_entity: 0,
                                monster_id: 0,
                                current_hp: 0.,
                                maximum_hp: 0.,
                                level: 0,
                                elapsed_seconds: 0,
                                seconds: digit,
                                bootstrap: false,
                                discover: refresh,
                            });
                        }
                        return;
                    }
                    self.stygian.phase = Some(TimedChallengePhase::Battle);
                    self.stygian.started = Some(battle_start);
                    self.stygian.hud_second = Some(now.saturating_duration_since(battle_start).as_secs() as u32);
                    self.stygian.hud_boots = 1;
                    self.stygian.last_hud = Some(now);
                    let duration = Duration::from_secs(u64::from(battle_seconds(self.stygian.state.difficulty)));
                    let battle_end = battle_start + duration;
                    self.stygian.deadline = Some(battle_end);
                    events.push(Event::TimedChallengePhase {
                        state: self.stygian.state,
                        phase: TimedChallengePhase::Battle,
                        remaining_ms: battle_end.saturating_duration_since(now).as_millis() as u32,
                        elapsed_seconds: now.duration_since(battle_start).as_secs().min(duration.as_secs()) as u32,
                        success: false,
                    });
                    if let Some(event) = self.spawn_stygian() {
                        events.push(event);
                    }
                }
                Some(TimedChallengePhase::Battle) => {
                    let defeated = self.stygian.spawned
                        && self.stygian.boss_entity.map_or_else(
                            || self.chat.spawned.is_empty(),
                            |id| !self.chat.spawned.iter().any(|m| m.entity_id == id),
                        );
                    let expired = self.stygian.deadline.is_some_and(|d| now >= d);
                    if defeated || expired {
                        let elapsed = self.stygian.started.map_or(0, |t| {
                            now.saturating_duration_since(t).as_secs().min(u64::from(u32::MAX)) as u32
                        });
                        let elapsed = if expired {
                            elapsed.min(battle_seconds(self.stygian.state.difficulty))
                        } else {
                            elapsed
                        };
                        let elapsed = if defeated { elapsed.max(1) } else { elapsed };
                        if defeated {
                            let index = (self.stygian.state.round - 1) as usize;
                            let difficulty = (self.stygian.state.difficulty - 1) as usize;
                            let previous = self.stygian.state.best_times[difficulty][index];
                            self.stygian.state.previous_best = (previous > 0).then_some(previous);
                            self.stygian.state.record_improved = self
                                .stygian
                                .state
                                .previous_best
                                .is_some_and(|previous| elapsed < previous);
                            if previous == 0 || self.stygian.state.record_improved {
                                self.stygian.state.best_times[difficulty][index] = elapsed;
                                self.mutation_epoch += 1;
                            }
                            self.stygian.state.completed[difficulty][index] = true;
                            let bit = difficulty * 3 + index;
                            self.roster.timed_challenge_completed[bit / 32] |= 1u32 << (bit % 32);
                        }
                        self.stygian.phase = Some(TimedChallengePhase::Finished);
                        self.stygian.deadline = None;
                        let removed: Vec<_> = self.chat.spawned.drain(..).map(|m| m.entity_id).collect();
                        for id in &removed {
                            if let Some(h) = self.entities.handle_by_id(*id) {
                                self.entities.remove(h);
                            }
                        }
                        if !removed.is_empty() {
                            events.push(Event::ChatReply {
                                inventory_changed: false,
                                roster_changed: false,
                                messages: Vec::new(),
                                monsters: Vec::new(),
                                gadgets: Vec::new(),
                                removed,
                                killed: false,
                            });
                        }
                        events.push(Event::TimedChallengePhase {
                            state: self.stygian.state,
                            phase: TimedChallengePhase::Finished,
                            remaining_ms: 0,
                            elapsed_seconds: elapsed,
                            success: defeated,
                        });
                    }
                }
                _ => {}
            }
            if self.stygian.phase == Some(TimedChallengePhase::Battle)
                && self
                    .stygian
                    .last_hud
                    .is_none_or(|last| now.saturating_duration_since(last) >= Duration::from_millis(250))
                && let Some(monster) = self
                    .chat
                    .spawned
                    .iter()
                    .find(|m| self.stygian.boss_entity.is_none_or(|id| m.entity_id == id))
            {
                let elapsed = now
                    .saturating_duration_since(self.stygian.started.unwrap_or(now))
                    .as_secs()
                    .min(u64::from(u32::MAX)) as u32;
                let discover = self.stygian.hud_second != Some(elapsed);
                if !discover {
                    return;
                }
                let boot = self.stygian.hud_boots == 0;
                self.stygian.hud_boots = 1;
                self.stygian.hud_second = Some(elapsed);
                self.stygian.last_hud = Some(now);
                let seconds = self.stygian.deadline.map_or(elapsed, |d| {
                    d.saturating_duration_since(now).as_millis().div_ceil(1000) as u32
                });
                events.push(Event::TimedChallengeHud {
                    phase: TimedChallengePhase::Battle,
                    battle_start: None,
                    monster_entity: monster.entity_id,
                    monster_id: monster.monster_id,
                    current_hp: self
                        .chat
                        .health
                        .get(&monster.entity_id)
                        .copied()
                        .unwrap_or(monster.stats[0]),
                    maximum_hp: monster.stats[0],
                    level: monster.level,
                    elapsed_seconds: elapsed,
                    seconds,
                    bootstrap: boot,
                    discover,
                });
            }
        }
        pub fn stygian_boss(&self) -> Option<SpawnedMonster> {
            let id = self.stygian.boss_entity?;
            self.chat
                .spawned
                .iter()
                .find(|monster| monster.entity_id == id)
                .copied()
        }
        pub fn spawn_stygian(&mut self) -> Option<Event> {
            let state = self.stygian.state;
            if !state.active
                || self.stygian.spawned
                || arena(state.round).is_none_or(|a| a.scene != self.scene_id())
            {
                return None;
            }
            let difficulty = usize::try_from(state.difficulty.checked_sub(1)?).ok()?;
            let round = usize::try_from(state.round.checked_sub(1)?).ok()?;
            let monster_id = *catalog::monsters_grid().get(difficulty)?.get(round)?;
            let levels = catalog::levels_array();
            let level = *levels.get(difficulty)?;
            let mut stats = self.chat.catalog.as_ref()?.stats(monster_id, level)?;
            let rows = catalog::high_hp().unwrap_or_default();
            let first = levels.len().checked_sub(rows.len())?;
            let max = if difficulty >= first {
                let hp = *rows.get(difficulty - first)?.get(round)?;
                stats[0] = hp as f32;
                f64::from(hp)
            } else if difficulty >= 4 {
                return None;
            } else {
                f64::from(stats[0])
            };
            self.stygian.boss_health = Some((max, max));
            let position = ARENA_CENTER;
            let entity_id = self.chat.next_entity.max(2);
            let next = entity_id.checked_add(1)?;
            self.entities
                .insert(entity_id, position, crate::settings::current().spawn.rotation())?;
            self.chat.next_entity = next;
            let monster = SpawnedMonster {
                entity_id,
                monster_id,
                level,
                position,
                stats,
            };
            self.chat.spawned.push(monster);
            self.stygian.boss_entity = Some(entity_id);
            if self.stygian.phase == Some(TimedChallengePhase::Battle) {
                self.initialize_encounter(monster);
            }
            self.stygian.spawned = true;
            Some(Event::ChatReply {
                inventory_changed: false,
                roster_changed: false,
                messages: Vec::new(),
                monsters: vec![monster],
                gadgets: Vec::new(),
                removed: Vec::new(),
                killed: false,
            })
        }
    }
}

pub const STYGIAN_EARLY_DASH: std::time::Duration = std::time::Duration::from_millis(50);
pub mod tps_scene {
    use astralia_core::domain::{RosterPolicy, TransferPoint};
    #[derive(Debug, Default)]
    pub struct TpsScene {
        pub return_to: Option<TransferPoint>,
        pub return_roster: Option<RosterPolicy>,
        pub return_entity: Option<u32>,
        pub return_train: Option<(Vec<u8>, u32, bool)>,
        pub restore_train: bool,
        pub train_doors_at: Option<(std::time::Instant, bool)>,
        pub spawned: bool,
        pub ammo_refresh_at: Option<std::time::Instant>,
        pub level: u32,
        pub factors: Vec<u32>,
        pub targets: std::collections::BTreeMap<u32, (f32, f32, Option<std::time::Instant>)>,
    }

    impl TpsScene {
        pub fn initialize_targets(&mut self) {
            self.targets = (2..=6)
                .map(|index| {
                    let hp = if index < 5 { 100.0 } else { 5000.0 };
                    (0x27fe1000 + index, (hp, hp, None))
                })
                .collect();
        }
        pub fn hit_target(
            &mut self,
            entity: u32,
            damage: f32,
            now: std::time::Instant,
            out: &mut Vec<astralia_core::domain::Event>,
        ) {
            if !damage.is_finite() || damage <= 0.0 {
                return;
            }
            if let Some((current, maximum, revive)) = self.targets.get_mut(&entity)
                && revive.is_none()
            {
                let threshold = *maximum * 0.01;
                *current = (*current - damage).max(threshold);
                if *current <= threshold {
                    *revive = Some(now + std::time::Duration::from_secs(2));
                }
                out.push(astralia_core::domain::Event::TpsTargetHealth {
                    entity,
                    current: *current,
                    maximum: *maximum,
                });
            }
        }
        pub fn tick(&mut self, now: std::time::Instant, out: &mut Vec<astralia_core::domain::Event>) {
            if self.ammo_refresh_at.is_some_and(|deadline| now >= deadline) {
                self.ammo_refresh_at = None;
                out.push(astralia_core::domain::Event::TpsRefill);
            }
            for (&entity, (current, maximum, revive)) in &mut self.targets {
                if revive.is_some_and(|deadline| now >= deadline) {
                    *revive = None;
                    *current = *maximum;
                    out.push(astralia_core::domain::Event::TpsTargetHealth {
                        entity,
                        current: *current,
                        maximum: *maximum,
                    });
                }
            }
        }
    }
}

mod train {
    use super::World;
    use astralia_core::domain::Event;
    use astralia_protocol::resource::train_arrivals::Journey;
    use std::time::{Duration, Instant};
    const UPDATE_INTERVAL: Duration = Duration::from_millis(500);
    const DOOR_DELAY: Duration = Duration::from_millis(250);
    #[derive(Debug)]
    pub(super) struct Run {
        path: Vec<u8>,
        journey: Journey,
        started: Instant,
        next_update: Instant,
        open_at: Option<Instant>,
    }
    impl World {
        pub fn schedule_train(&mut self, path: Vec<u8>, journey: Option<Journey>, now: Instant) {
            self.train = journey.map(|journey| Run {
                path,
                journey,
                started: now,
                next_update: now,
                open_at: None,
            });
        }
        pub fn tick_train(&mut self, now: Instant, events: &mut Vec<Event>) {
            let Some(run) = self.train.as_mut() else {
                return;
            };
            if let Some(open_at) = run.open_at {
                if now >= open_at {
                    events.push(Event::TrainDoorsOpened { left: run.journey.left });
                    self.train = None;
                }
                return;
            }
            let seconds = now.saturating_duration_since(run.started).as_secs_f32();
            if seconds >= run.journey.duration() {
                self.last_train = Some((run.path.clone(), run.journey.endpoint(), run.journey.left));
                events.push(Event::TrainArrived {
                    path: run.path.clone(),
                    point: run.journey.endpoint(),
                    left: run.journey.left,
                });
                run.open_at = Some(now + DOOR_DELAY);
            } else if now >= run.next_update {
                let m = run.journey.sample(seconds);
                events.push(Event::TrainMoved {
                    path: run.path.clone(),
                    point: m.point,
                    progress: m.progress,
                    speed: m.speed,
                });
                run.next_update = now + UPDATE_INTERVAL;
            }
        }
    }
}

const INITIAL_AVATAR_ID: u32 = 1;
const MIRROR_RESTORE_DELAY: std::time::Duration = std::time::Duration::from_millis(1000);
#[derive(Debug, Clone, PartialEq)]
struct PendingMirrorRestore {
    deadline: std::time::Instant,
    expires: std::time::Instant,
    entity: u32,
    globals: Vec<(u32, f32)>,
    modifiers: Vec<(u32, u32, i32, Option<u32>)>,
}
#[derive(Debug, Clone, PartialEq)]
struct MityaWindowRestore {
    deadline: std::time::Instant,
    expires: std::time::Instant,
    entity: u32,
    mode: u8,
    restored: bool,
    reinitialized: bool,
}
#[derive(Debug)]
struct MiningCore {
    entity: u32,
    expires: std::time::Instant,
    mode: f32,
    follow_modifiers: Vec<(u32, u32, i32)>,
    ready_at: std::time::Instant,
}
const MITYA_CORE_LIFETIME: std::time::Duration = std::time::Duration::from_secs(20);
const MITYA_CORE_READY_DELAY: std::time::Duration = std::time::Duration::from_millis(750);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MetatronDeathHpEffect {
    Hit(f32),
    Heal,
}

#[derive(Debug)]
pub struct World {
    placements: placements::Stream,
    training: Option<training::Run>,
    training_roster: Option<training::ReturnRoster>,
    mirror_return: Option<aq::MirrorReturn>,
    pub stamina: stamina::Stamina,
    combat_gadgets: std::collections::BTreeMap<u32, (astralia_core::domain::CombatSource, bool)>,
    pub stygian: stygian::Challenge,
    pub tps_scene: tps_scene::TpsScene,
    pub chat: chat::Chat,
    pub ore_nodes: Vec<SpawnedGadget>,
    pub train_present: bool,
    pub last_train: Option<(Vec<u8>, u32, bool)>,
    train: Option<train::Run>,
    ore_drops: Vec<astralia_core::domain::OreDrop>,
    mining_core: Option<MiningCore>,

    ice_pickaxe: bool,
    ice_pickaxe_entity: Option<u32>,
    voxel_progress: std::collections::BTreeMap<u32, u16>,
    voxel_positions: std::collections::BTreeMap<u32, Vec3>,
    voxel_destroy_at: std::collections::BTreeMap<u32, std::time::Instant>,
    pending_mitya_stop: Option<u32>,
    avatar_globals: std::collections::BTreeMap<(u32, u32), f32>,
    anastasya_seal_releases: std::collections::BTreeMap<u32, std::time::Instant>,
    avatar_modifiers: std::collections::BTreeMap<(u32, u32), (u32, i32, Option<u32>, std::time::Instant)>,
    avatar_abilities: std::collections::BTreeMap<(u32, u32), u32>,
    avatar_invulnerable: std::collections::BTreeMap<(u32, u32, u32), std::time::Instant>,
    avatar_transient_modifiers: std::collections::BTreeSet<(u32, u32)>,
    burst_cast_protection: std::collections::BTreeMap<u32, (u32, std::time::Instant)>,
    skill_casts: std::collections::BTreeMap<(u32, u32), std::time::Instant>,
    arlecchino_absorption: Option<(
        std::time::Instant,
        astralia_combat::character::arlecchino::DirectiveAbsorptionBudget,
        std::collections::BTreeSet<u32>,
    )>,
    arlecchino_directives: std::collections::BTreeMap<u32, (std::time::Instant, f64)>,
    mitya_window_restore: Option<MityaWindowRestore>,
    pending_restores: Vec<PendingMirrorRestore>,
    pub gacha_banner_ready: Option<std::time::Instant>,
    pub avatar_hp: std::collections::HashMap<u32, f32>,
    pub avatar_bonds: std::collections::HashMap<u32, astralia_combat::bond_of_life::BondOfLifeState>,
    pub barbara_melody_loop: Option<astralia_combat::character::barbara::MelodyLoop>,
    pub barbara_skill_ready: [Option<std::time::Instant>; 2],
    pub furina_endless_waltz: astralia_combat::character::furina::EndlessWaltz,
    pub corrosion_ticks: std::collections::BTreeMap<u32, (std::time::Instant, u32)>,
    revive_ready: std::collections::HashMap<u32, std::time::Instant>,
    arlecchino_healing_block: Option<(u32, u32)>,
    healing_reductions: std::collections::BTreeSet<(u32, u32)>,
    avatar_hit_sequences: std::collections::VecDeque<(u32, u32, u64)>,
    pub avatar_hp_at: std::collections::HashMap<(u32, u32), std::time::Instant>,
    pub wrio_e_expiry: Option<std::time::Instant>,
    pub wrio_burst_at: std::collections::HashMap<u32, std::time::Instant>,
    pub wrio_special_at: std::collections::HashMap<u32, std::time::Instant>,
    mavuika_spirit: Option<FightingSpirit>,
    pub skirk_subtlety: astralia_combat::character::skirk::SerpentSubtlety,
    mavuika_clock_origin: Option<std::time::Instant>,
    pub roster: astralia_core::domain::RosterPolicy,
    pub player: PlayerId,
    pub entity_id: u32,
    pub speed: Vec3,
    pub motion_state: i32,
    avatar: EntityHandle,
    entities: EntityStore,
    last_move_seq: Option<u32>,
    scene_id: u32,
    revision: u64,
    mutation_epoch: u64,
    saved_epoch: u64,
}
#[derive(Debug, PartialEq, Eq)]
pub enum MoveError {
    ForeignEntity,
    InvalidCoordinates,
    StaleSequence,
    MutationExhausted,
}

impl World {
    pub fn new(player: PlayerId) -> Option<Self> {
        Self::restore(PlayerSnapshot {
            roster: astralia_core::domain::RosterPolicy::default(),
            player,
            revision: 0,
            scene_id: crate::settings::current().spawn.scene,
            position: crate::settings::current().spawn.position(),
            rotation: crate::settings::current().spawn.rotation(),
        })
    }
    pub fn restore(snapshot: PlayerSnapshot) -> Option<Self> {
        Self::restore_with_dirty(snapshot, false)
    }
    pub fn restore_with_dirty(mut snapshot: PlayerSnapshot, mut dirty: bool) -> Option<Self> {
        if !Self::valid_snapshot(&snapshot) {
            return None;
        }
        snapshot.roster.material_avatar_grants = astralia_protocol::resource::snezhnaya_content::range()
            .into_iter()
            .flat_map(|r| r.travelers.values().map(|&avatar| (r.glasses, avatar)))
            .collect::<Vec<_>>()
            .into();
        if stygian::is_stygian_scene(snapshot.scene_id)
            || astralia_protocol::resource::snezhnaya_content::is_range(snapshot.scene_id)
            || astralia_protocol::resource::snezhnaya_content::content()
                .is_some_and(|c| c.mercenaries.iter().any(|r| r.scene == snapshot.scene_id))
        {
            snapshot.scene_id = crate::settings::current().spawn.scene;
            snapshot.position = crate::settings::current().spawn.position();
            snapshot.rotation = crate::settings::current().spawn.rotation();
            let saved = snapshot.roster.saved_teams[snapshot.roster.current_team as usize - 1];
            if saved[0] != 0 {
                snapshot.roster.team = saved;
                snapshot.roster.selected = saved[0];
            }
            dirty = true;
        }
        let mut entities =
            EntityStore::with_capacity(1 + chat::MAX_LIVE_MONSTERS + astralia_core::domain::MAX_WORLD_GADGETS);
        let entity_id = INITIAL_AVATAR_ID;
        let avatar = entities.insert(entity_id, snapshot.position, snapshot.rotation)?;
        Some(Self {
            placements: Default::default(),
            training: None,
            training_roster: None,
            mirror_return: None,
            combat_gadgets: Default::default(),
            stygian: stygian::Challenge::default(),
            tps_scene: Default::default(),
            chat: {
                let mut chat = chat::Chat::new();
                for (index, ids) in snapshot.roster.spawn_slots.iter().enumerate() {
                    if !ids.is_empty() {
                        chat.spawn_slots.insert(index as u8 + 1, ids.to_vec());
                    }
                }
                chat
            },
            train_present: false,
            last_train: None,
            train: None,
            ore_nodes: Vec::with_capacity(astralia_core::domain::MAX_WORLD_GADGETS),
            ore_drops: Vec::new(),
            mining_core: None,

            ice_pickaxe: false,
            ice_pickaxe_entity: None,
            voxel_progress: Default::default(),
            voxel_positions: Default::default(),
            voxel_destroy_at: Default::default(),
            pending_mitya_stop: None,
            avatar_globals: Default::default(),
            anastasya_seal_releases: Default::default(),
            avatar_modifiers: Default::default(),
            avatar_abilities: Default::default(),
            avatar_invulnerable: Default::default(),
            avatar_transient_modifiers: Default::default(),
            burst_cast_protection: Default::default(),
            skill_casts: Default::default(),
            arlecchino_absorption: None,
            arlecchino_directives: Default::default(),
            barbara_melody_loop: None,
            barbara_skill_ready: [None; 2],
            furina_endless_waltz: Default::default(),
            corrosion_ticks: Default::default(),
            revive_ready: Default::default(),
            arlecchino_healing_block: None,
            healing_reductions: Default::default(),
            avatar_hp: Default::default(),
            avatar_bonds: Default::default(),
            avatar_hit_sequences: Default::default(),
            avatar_hp_at: Default::default(),
            wrio_e_expiry: None,
            wrio_burst_at: Default::default(),
            wrio_special_at: Default::default(),
            mavuika_spirit: None,
            skirk_subtlety: astralia_combat::character::skirk::SerpentSubtlety::new(),
            mavuika_clock_origin: None,
            mitya_window_restore: None,
            pending_restores: Default::default(),
            gacha_banner_ready: None,
            roster: snapshot.roster,
            player: snapshot.player,
            entity_id,
            speed: Vec3 { x: 0.0, y: 0.0, z: 0.0 },
            motion_state: 2,
            stamina: stamina::Stamina::default(),
            avatar,
            entities,
            last_move_seq: None,
            scene_id: snapshot.scene_id,
            revision: snapshot.revision,
            mutation_epoch: u64::from(dirty),
            saved_epoch: 0,
        })
        .map(|mut world| {
            world.stygian.state.teams = world.roster.timed_challenge_teams;
            world.stygian.state.best_times = world.roster.timed_challenge_best_times;
            world.stygian.state.completed = std::array::from_fn(|difficulty| {
                std::array::from_fn(|round| {
                    let bit = difficulty * 3 + round;
                    world.roster.timed_challenge_completed[bit / 32] & (1 << (bit % 32)) != 0
                })
            });
            if world.roster.team.contains(&mavuika::avatar_id()) || world.roster.selected == mavuika::avatar_id() {
                world.note_mavuika_party(mavuika::avatar_id());
            }
            world
        })
    }
    pub fn valid_snapshot(snapshot: &PlayerSnapshot) -> bool {
        snapshot.roster.valid()
            && snapshot.player.0 != 0
            && snapshot.scene_id != 0
            && snapshot.position.within_bounds(MAX_TRANSFORM_COMPONENT)
            && snapshot.rotation.within_bounds(MAX_TRANSFORM_COMPONENT)
    }
    pub fn position(&self) -> Option<Vec3> {
        self.entities.position(self.avatar)
    }
    pub fn select_cosmetic(&mut self, kind: astralia_core::domain::CosmeticKind, guids: &[u64], id: u32) -> bool {
        use astralia_core::domain::CosmeticKind as Kind;
        let Some(epoch) = self.mutation_epoch.checked_add(1) else {
            return false;
        };
        let mut proposed = self.roster.clone();
        let rows = match kind {
            Kind::Costume => Some(&mut proposed.avatar_costumes),
            Kind::Flycloak => Some(&mut proposed.avatar_flycloaks),
            Kind::Trace => Some(&mut proposed.avatar_traces),
            Kind::WeaponSkin => Some(&mut proposed.avatar_weapon_skins),
            Kind::ProfilePicture => {
                proposed.profile_picture_id = id;
                None
            }
            Kind::ProfileFrame => {
                proposed.profile_frame_id = id;
                None
            }
            Kind::NameCard => {
                proposed.name_card_id = id;
                None
            }
        };
        if let Some(target) = rows {
            if guids.is_empty() {
                return false;
            }
            let mut selected = target.to_vec();
            for guid in guids {
                match selected.binary_search_by_key(guid, |row| row.0) {
                    Ok(index) => selected[index].1 = id,
                    Err(index) => selected.insert(index, (*guid, id)),
                }
            }
            *target = selected.into();
        }
        if !proposed.valid() {
            return false;
        }
        self.roster = proposed;
        self.mutation_epoch = epoch;
        true
    }
    pub fn observe_combat_gadget(
        &mut self,
        entity: u32,
        owner: astralia_core::domain::CombatSource,
        hyperbloom: bool,
    ) {
        if entity == 0 {
            return;
        }
        let parent = |source| match source {
            astralia_core::domain::CombatSource::ClientGadget(id) => Some(id),
            _ => None,
        };
        astralia_core::domain::reserve_combat_gadget(&mut self.combat_gadgets, entity, parent(owner), |entry| {
            parent(entry.0)
        });
        self.combat_gadgets.insert(entity, (owner, hyperbloom));
    }
    pub fn remove_combat_gadget(&mut self, entity: u32) {
        self.combat_gadgets.remove(&entity);
    }
    pub fn is_hyperbloom_gadget(&self, entity: u32) -> bool {
        self.combat_gadgets.get(&entity).is_some_and(|entry| entry.1)
    }
    pub fn combat_gadget_avatar(&self, entity: u32) -> Option<u32> {
        match self.combat_gadget_source(entity)? {
            astralia_core::domain::CombatSource::Avatar(id) => Some(id),
            _ => None,
        }
    }
    pub fn combat_gadget_source(&self, entity: u32) -> Option<astralia_core::domain::CombatSource> {
        let mut source = astralia_core::domain::CombatSource::ClientGadget(entity);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..16 {
            match source {
                astralia_core::domain::CombatSource::Avatar(_)
                | astralia_core::domain::CombatSource::NativeMonster(_) => return Some(source),
                astralia_core::domain::CombatSource::ReactionAbility(_) => return None,
                astralia_core::domain::CombatSource::ClientGadget(id) => {
                    if !seen.insert(id) {
                        return None;
                    }
                    source = self.combat_gadgets.get(&id).map(|entry| entry.0).or_else(|| {
                        self.monster_projectile_owner(id)
                            .map(astralia_core::domain::CombatSource::NativeMonster)
                    })?;
                }
            }
        }
        None
    }
    pub fn spawned_monster_level(&self, entity: u32) -> Option<u16> {
        self.chat
            .spawned
            .iter()
            .find(|row| row.entity_id == entity)
            .map(|row| row.level)
    }
    pub(super) fn clear_avatar_combat_state(&mut self) {
        self.speed = astralia_core::Vec3 { x: 0., y: 0., z: 0. };
        self.motion_state = 2;
        self.avatar_hit_sequences.clear();
        self.clear_avatar_invulnerability();
        self.combat_gadgets.clear();
        self.avatar_globals.clear();
        self.anastasya_seal_releases.clear();
        self.avatar_modifiers.clear();
        self.avatar_abilities.clear();
        self.skill_casts.clear();
        self.arlecchino_absorption = None;
        self.arlecchino_directives.clear();
        self.barbara_melody_loop = None;
        self.furina_endless_waltz = Default::default();
        self.corrosion_ticks.clear();
        self.barbara_skill_ready = [None; 2];
        self.arlecchino_healing_block = None;
        self.healing_reductions.clear();
        self.stamina.set_timed_cost_reduction(None, std::time::Instant::now());
        self.pending_restores.clear();
        self.mitya_window_restore = None;
        self.avatar_hp_at.clear();
        self.wrio_e_expiry = None;
        self.wrio_burst_at.clear();
        self.wrio_special_at.clear();
    }

    pub fn spawned_monster_hp(&self, entity: u32) -> Option<(f32, f32)> {
        let monster = self.chat.spawned.iter().find(|row| row.entity_id == entity)?;
        let current = self.chat.health.get(&entity).copied().unwrap_or(monster.stats[0]);
        Some((current, self.monster_hp_floor(monster)))
    }

    pub fn damage_monster(&mut self, defender: u32, damage: f32) -> Option<Event> {
        self.damage_monster_hit(defender, damage, None)
    }

    pub(crate) fn damage_monster_hit(
        &mut self,
        defender: u32,
        damage: f32,
        reported_hp: Option<f32>,
    ) -> Option<Event> {
        if self.scene_id() == runtime_rules().mare_scene
            && damage.is_finite()
            && damage > 0.
            && self.mare_block(defender, damage)
        {
            let current = self.spawned_monster_hp(defender)?.0;
            let maximum = self.chat.spawned.iter().find(|m| m.entity_id == defender)?.stats[0];
            return Some(Event::MonsterHealthChanged {
                entity: defender,
                current,
                maximum,
                killed: false,
                defeated: None,
            });
        }
        let absorbed = if self.stygian.state.active {
            self.native_shield_absorption(defender)
        } else {
            0.
        };
        let multiplier = if absorbed < 1. { 1. - absorbed } else { 1. };
        let fallback = f64::from(damage) * f64::from(multiplier);
        if self.stygian.state.active && self.seasonal_binding(defender) {
            let net = reported_hp
                .filter(|&v| absorbed > 0. && damage.is_finite() && v.is_finite() && v > 0. && v < damage);
            let monster = self.chat.spawned.iter().find(|m| m.entity_id == defender)?;
            let floor = self.monster_hp_floor_with_shield(monster, net.is_none() && absorbed >= 1.);
            let event = self.damage_monster_with_floor(defender, net.map_or(fallback, f64::from), Some(floor))?;
            return Some(event);
        }
        self.damage_monster_with_floor(defender, fallback, None)
    }

    fn damage_monster_with_floor(
        &mut self,
        defender: u32,
        damage: impl Into<f64>,
        floor: Option<f32>,
    ) -> Option<Event> {
        let exact_damage = damage.into();
        let damage = exact_damage as f32;
        if !damage.is_finite() || damage <= 0.0 {
            return None;
        }
        let monster = self.chat.spawned.iter().find(|row| row.entity_id == defender)?;
        let maximum = monster.stats[0];
        let defeated_model = *monster;
        let cicin = monster.monster_id == runtime_rules().cicin_ice_01;
        let opening_floor = self.metatron_opening_floor(monster);
        let floor = floor
            .unwrap_or_else(|| self.monster_hp_floor(monster))
            .max(opening_floor.unwrap_or_default());
        if !maximum.is_finite() || maximum <= 0.0 {
            return None;
        }
        self.chat
            .health
            .retain(|entity, _| self.chat.spawned.iter().any(|m| m.entity_id == *entity));
        let previous = self.chat.health.get(&defender).copied().unwrap_or(maximum);
        if self
            .training
            .as_mut()
            .is_some_and(|run| run.record(defender, damage, std::time::Instant::now()))
        {
            return Some(Event::MonsterHealthChanged {
                entity: defender,
                current: previous,
                maximum,
                killed: false,
                defeated: None,
            });
        }
        if self.training_roster.is_some() || self.chat.godmode
        {
            self.chat.health.insert(defender, previous);
            return Some(Event::MonsterHealthChanged {
                entity: defender,
                current: previous,
                maximum,
                killed: false,
                defeated: None,
            });
        }
        let mut current = self
            .stygian
            .adjust_hp(defender, previous, -exact_damage, floor)
            .unwrap_or_else(|| (previous - damage).max(floor.min(previous)));
        if self.is_metatron_life_underling(defender) && current <= maximum * 0.01 {
            current = 0.;
        }
        self.chat.health.insert(defender, current);
        if opening_floor.is_some_and(|threshold| current <= threshold) {
            self.metatron_begin_trial(defender);
        }
        self.metatron_begin_rip_space(defender, current, maximum);
        let killed = current == 0.0;
        self.stage_monster_energy(defender, previous, current, maximum);
        if killed {
            self.native_defeat_watchers(defender);
            if cicin {
                self.sync_cicin_owner_after_defeat(defender);
            }
            self.on_metatron_s03_underling_killed(defender);
            self.placement_monster_defeated(defender);
            self.chat.spawned.retain(|row| row.entity_id != defender);
            if self.chat.quest_encounter.is_some_and(|(_, entity)| entity == defender) {
                self.chat.quest_encounter = None;
            }
            self.chat.health.remove(&defender);
            if let Some(handle) = self.entities.handle_by_id(defender) {
                self.entities.remove(handle);
            }
        }
        Some(Event::MonsterHealthChanged {
            entity: defender,
            current,
            maximum,
            killed,
            defeated: killed.then_some(astralia_core::domain::MonsterDefeat {
                monster: defeated_model,
                avatar: None,
            }),
        })
    }

    fn restore_party_on_stygian_exit(&mut self, destination: u32) -> bool {
        if (!self.stygian.state.active && self.stygian.return_team.is_none())
            || stygian::is_stygian_scene(destination)
        {
            return true;
        }
        if let Some((team, selected, entity)) = self.stygian.return_team {
            if let Err(_) = self.set_team(team, selected) {
                return false;
            }
            self.roster.selected = selected;
            self.entity_id = entity;
        }
        self.stygian.return_team = None;
        self.stygian.return_to = None;
        self.stygian.state.active = false;
        self.stygian.temporary_team = None;
        self.stygian.start_after_load = false;
        self.stygian.spawned = false;
        self.stygian.phase = None;
        self.stygian.deadline = None;
        self.stygian.started = None;
        self.stygian.boss_entity = None;
        self.stygian.preload_entity = None;
        self.stygian.preload_ready = false;
        true
    }

    pub fn transfer(&mut self, point: astralia_core::domain::TransferPoint) -> bool {
        if point.scene == 0
            || !point.position.within_bounds(MAX_TRANSFORM_COMPONENT)
            || !point.rotation.within_bounds(MAX_TRANSFORM_COMPONENT)
        {
            return false;
        }
        if point.point == astralia_core::domain::ARENA_TRIAL_TRANSFER_POINT {
            let previous_scene = self.scene_id;
            let success = self.metatron_trial_transfer(point);
            if success && self.scene_id != previous_scene {
                self.leave_training_roster();
            }
            return success;
        }
        if !self.restore_party_on_stygian_exit(point.scene) {
            return false;
        }
        let Some(epoch) = self.mutation_epoch.checked_add(1) else {
            return false;
        };
        if !self.entities.move_to(self.avatar, point.position, point.rotation) {
            return false;
        }
        for monster in &self.chat.spawned {
            if let Some(handle) = self.entities.handle_by_id(monster.entity_id) {
                self.entities.remove(handle);
            }
        }
        self.chat.spawned.clear();
        self.training = None;
        if point.scene != self.scene_id {
            self.leave_training_roster();
            self.leave_mirror_team();
        }
        self.reset_placement_visibility();
        self.chat.quest_encounter = None;
        self.chat.quest_wave = None;
        self.combat_gadgets.clear();
        self.chat.health.clear();
        self.clear_monster_gadgets();
        self.chat.legends = Default::default();
        self.remove_ore_nodes();
        self.scene_id = point.scene;
        self.barbara_melody_loop = None;
        self.arlecchino_healing_block = None;
        self.stamina.set_timed_cost_reduction(None, std::time::Instant::now());
        self.last_move_seq = None;
        self.mutation_epoch = epoch;
        true
    }
    pub fn set_team(&mut self, members: [u32; 4], selected: u32) -> Result<(), MoveError> {
        let selected = if selected == 0 { members[0] } else { selected };
        if self.roster.team == members && self.roster.selected == selected {
            return Ok(());
        }
        let epoch = self.mutation_epoch.checked_add(1).ok_or(MoveError::MutationExhausted)?;
        self.roster.team = members;
        let now = std::time::Instant::now();
        self.stamina.suspend(now);
        if !members.contains(&astralia_combat::character::barbara::avatar_id()) {
            self.barbara_melody_loop = None;
            self.stamina.set_timed_cost_reduction(None, now);
        }
        if !members.contains(&astralia_combat::character::arlecchino::avatar_id()) {
            self.arlecchino_healing_block = None;
        }
        self.stamina.set_avatar(selected);
        self.sync_stamina_party(now);
        if self.roster.selected != selected {
            self.motion_state = 2;
            self.speed = Vec3 { x: 0., y: 0., z: 0. };
        }
        self.roster.selected = selected;
        self.mutation_epoch = epoch;
        Ok(())
    }
    pub fn sync_stamina_party(&mut self, now: std::time::Instant) {
        let ratios = self.chat.avatar_catalog.as_ref().map_or((0., 0.), |catalog| {
            crate::runtime::combat_authority::party_stamina_ratios(&self.roster, catalog)
                .unwrap_or_else(|_| (0., 0.))
        });
        self.stamina.set_team_resonance(self.roster.team, ratios, now);
    }
    pub fn set_saved_team(&mut self, team: u32, members: [u32; 4], selected: u32) -> Result<(), MoveError> {
        let epoch = self.mutation_epoch.checked_add(1).ok_or(MoveError::MutationExhausted)?;
        if !self.stygian.state.active {
            self.roster.saved_teams[self.roster.current_team as usize - 1] = self.roster.team;
        }
        self.roster.saved_teams[team as usize - 1] = members;
        self.set_team(members, selected)?;
        self.roster.current_team = team;
        self.mutation_epoch = epoch;
        Ok(())
    }

    pub fn choose_saved_team(&mut self, team: u32) -> Result<bool, MoveError> {
        if self.stygian.state.active || !(1..=4).contains(&team) {
            return Ok(false);
        }
        if team == self.roster.current_team {
            return Ok(self.roster.team[0] != 0);
        }
        let members = self.roster.saved_teams[team as usize - 1];
        if members[0] == 0 {
            return Ok(false);
        }
        let epoch = self.mutation_epoch.checked_add(1).ok_or(MoveError::MutationExhausted)?;
        let previous_team = self.roster.team;
        let previous_id = self.roster.current_team;
        let selected = self.roster.selected;
        self.set_team(
            members,
            if members.contains(&selected) {
                selected
            } else {
                members[0]
            },
        )?;
        self.roster.saved_teams[previous_id as usize - 1] = previous_team;
        self.roster.current_team = team;
        self.mutation_epoch = epoch;
        Ok(true)
    }

    pub fn edit_inactive_team(&mut self, slot: usize, members: [u32; 4]) -> Result<(), MoveError> {
        let saved = self.roster.saved_teams.get_mut(slot).ok_or(MoveError::ForeignEntity)?;
        if *saved != members {
            let epoch = self.mutation_epoch.checked_add(1).ok_or(MoveError::MutationExhausted)?;
            *saved = members;
            self.mutation_epoch = epoch;
        }
        Ok(())
    }

    pub fn unlock_avatar_constellation(&mut self, avatar: u32, level: u8) -> Result<bool, MoveError> {
        let current = self.roster.constellation_for(avatar, self.chat.initial_avatar);
        if level <= current {
            return Ok(true);
        }
        if level > 6 {
            return Ok(false);
        }
        let epoch = self.mutation_epoch.checked_add(1).ok_or(MoveError::MutationExhausted)?;
        let mut overrides = self.roster.overrides.to_vec();
        match overrides.binary_search_by_key(&avatar, |&(id, _)| id) {
            Ok(index) => overrides[index].1 = level,
            Err(index) if overrides.len() < 256 => overrides.insert(index, (avatar, level)),
            Err(_) => return Ok(false),
        }
        self.roster.overrides = overrides.into();
        self.mutation_epoch = epoch;
        Ok(true)
    }
    pub fn teleport_coords(&mut self, position: Vec3, scene: Option<u32>) -> bool {
        let target_scene = scene.unwrap_or(self.scene_id);
        let rotation = self
            .entities
            .rotation(self.avatar)
            .unwrap_or(crate::settings::current().spawn.rotation());
        self.teleport_to(position, rotation, target_scene)
    }
    pub(crate) fn stamina_step(&mut self, pitch: Option<f32>, now: std::time::Instant) {
        if let Some(pitch) = pitch.or_else(|| self.entities.rotation(self.avatar).map(|v| v.x)) {
            self.stamina.step(pitch, now);
        } else {
        }
    }

    pub fn teleport_warp(&mut self, scene: u32, position: Vec3, rotation: Option<Vec3>) -> bool {
        let rotation = rotation.unwrap_or_else(|| {
            self.entities
                .rotation(self.avatar)
                .unwrap_or(crate::settings::current().spawn.rotation())
        });
        self.teleport_to(position, rotation, scene)
    }
    fn teleport_to(&mut self, position: Vec3, rotation: Vec3, target_scene: u32) -> bool {
        if !position.within_bounds(MAX_TRANSFORM_COMPONENT) {
            return false;
        }
        if target_scene == 0 || !self.restore_party_on_stygian_exit(target_scene) {
            return false;
        }
        let Some(epoch) = self.mutation_epoch.checked_add(1) else {
            return false;
        };
        if !self.entities.move_to(self.avatar, position, rotation) {
            return false;
        }
        self.stop_mitya_core();
        self.stamina.suspend(std::time::Instant::now());
        self.stamina.clear_effects();
        if target_scene != self.scene_id {
            for monster in &self.chat.spawned {
                if let Some(handle) = self.entities.handle_by_id(monster.entity_id) {
                    self.entities.remove(handle);
                }
            }
            self.chat.spawned.clear();
            self.training = None;
            self.leave_training_roster();
            self.leave_mirror_team();
            self.reset_placement_visibility();
            self.remove_ore_nodes();
            self.train_present = false;
            self.train = None;
            self.scene_id = target_scene;
            self.barbara_melody_loop = None;
            self.stamina.set_timed_cost_reduction(None, std::time::Instant::now());
        }
        self.last_move_seq = None;
        self.mutation_epoch = epoch;
        true
    }
    pub fn command_chat(&mut self, sequence: u32, text: &str) -> Event {
        self.command_chat_with_events(sequence, text, &mut Vec::new())
    }
    pub fn command_chat_with_events(&mut self, sequence: u32, text: &str, out: &mut Vec<Event>) -> Event {
        if text.len() > astralia_core::command::MAX_TEXT_BYTES {
            return Event::ChatReply {
                inventory_changed: false,
                roster_changed: false,
                messages: self
                    .chat
                    .append(false, self.chat.language.msg("length"))
                    .into_iter()
                    .collect(),
                monsters: Vec::new(),
                gadgets: Vec::new(),
                removed: Vec::new(),
                killed: false,
            };
        }
        let lang = self.chat.language;
        let parsed = astralia_core::command::parse(text);
        let arg = |i| text.split_whitespace().nth(i).unwrap_or_default().to_string();
        let avatar = if self.roster.selected == 0 {
            self.roster.team[0]
        } else {
            self.roster.selected
        };
        let coords = |key, scene: u32, p: Vec3| {
            lang.render(
                key,
                &[
                    ("scene", scene.to_string()),
                    ("x", format!("{:.3}", p.x)),
                    ("y", format!("{:.3}", p.y)),
                    ("z", format!("{:.3}", p.z)),
                    ("avatar", avatar.to_string()),
                ],
            )
        };
        let at = self.position().unwrap_or(crate::settings::current().spawn.position());
        let slot_mutation = matches!(
            parsed,
            Ok(astralia_core::command::Parsed::SpawnSet(_) | astralia_core::command::Parsed::SpawnSlotClear(_))
        );
        let result = if slot_mutation && self.mutation_epoch == u64::MAX {
            Err("unavailable")
        } else {
            self.chat.prepare_parsed(sequence, text, at, parsed)
        };
        if matches!(result, Ok(None)) {
            return Event::ChatReply {
                inventory_changed: false,
                roster_changed: false,
                messages: Vec::new(),
                monsters: Vec::new(),
                gadgets: Vec::new(),
                removed: Vec::new(),
                killed: false,
            };
        }
        let mut roster_changed = false;
        let mut inventory_changed = false;
        let mut monsters = Vec::new();
        let gadgets = Vec::new();

        let mut removed = Vec::new();
        let mut killed = false;
        let response = match result {
            Ok(Some(chat::Action::NpcClear)) => {
                out.push(Event::NpcClear);
                lang.msg("npc_clear")
            }
            Ok(Some(chat::Action::UidWatermark(text))) => {
                let reply = text
                    .as_ref()
                    .map_or_else(|| lang.msg("reset"), |uid| lang.render("uid", &[("uid", uid.clone())]));
                out.push(Event::UidWatermark(text));
                reply
            }
            Ok(Some(chat::Action::Npc(index))) => {
                let rows: Vec<_> = astralia_core::command::added_npc_ids()
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| index == 0 || i + 1 == index)
                    .map(|(i, &npc_id)| {
                        let position = if index == 0 {
                            chat::npc_grid_position(at, i)
                        } else {
                            chat::nearby_spawn_position(at, 1, &[])
                        };
                        (i + 1, npc_id, position)
                    })
                    .collect();
                if rows.is_empty() || rows.iter().any(|(_, _, p)| !p.within_bounds(MAX_TRANSFORM_COMPONENT)) {
                    lang.msg("unavailable")
                } else {
                    for (number, npc_id, position) in rows {
                        out.push(Event::NpcSpawn {
                            entity: 0x700000 | number as u32,
                            npc_id,
                            position,
                        });
                    }
                    if index == 0 {
                        lang.render(
                            "npcs",
                            &[("count", astralia_core::command::added_npc_ids().len().to_string())],
                        )
                    } else {
                        lang.render("npc", &[("index", index.to_string())])
                    }
                }
            }
            Ok(Some(chat::Action::SetMonsterElement(element))) => {
                self.chat
                    .element_locks
                    .retain(|entity, _| self.chat.spawned.iter().any(|m| m.entity_id == *entity));
                if let Some(element) = element {
                    let nearest = self
                        .chat
                        .spawned
                        .iter()
                        .filter(|m| self.chat.health.get(&m.entity_id).is_none_or(|hp| *hp > 0.))
                        .filter(|m| {
                            self.chat
                                .catalog
                                .as_ref()
                                .and_then(|c| c.get(m.monster_id))
                                .is_none_or(|row| row.hostile)
                        })
                        .min_by(|a, b| {
                            let distance = |m: &astralia_core::domain::SpawnedMonster| {
                                (m.position.x - at.x).powi(2)
                                    + (m.position.y - at.y).powi(2)
                                    + (m.position.z - at.z).powi(2)
                            };
                            distance(a).total_cmp(&distance(b)).then(a.entity_id.cmp(&b.entity_id))
                        })
                        .map(|m| m.entity_id);
                    if let Some(entity) = nearest {
                        self.chat.element_locks.insert(entity, element);
                        out.push(Event::MonsterElementLock {
                            entity,
                            element: Some(element),
                        });
                        lang.render("lock", &[("element", arg(2))])
                    } else {
                        lang.msg("unavailable")
                    }
                } else {
                    for (entity, _) in std::mem::take(&mut self.chat.element_locks) {
                        out.push(Event::MonsterElementLock { entity, element: None });
                    }
                    lang.msg("unlock")
                }
            }
            Ok(Some(chat::Action::ScreenPreset(preset))) => {
                out.push(Event::ScreenPresetRequested { preset });
                lang.render(
                    "screen",
                    &[(
                        "ratio",
                        ["", "auto", "16:9", "4:3", "21:9", "3:2"][usize::from(preset)].into(),
                    )],
                )
            }
            Ok(Some(chat::Action::Spam)) => {
                let mut messages = Vec::with_capacity(31);
                if let Some(message) = self.chat.append(true, text.to_owned()) {
                    messages.push(message);
                }
                for _ in 0..30 {
                    if let Some(message) = self.chat.append(false, ". ".into()) {
                        messages.push(message);
                    }
                }
                return Event::ChatReply {
                    inventory_changed: false,
                    roster_changed: false,
                    messages,
                    monsters,
                    gadgets,
                    removed,
                    killed,
                };
            }
            Ok(Some(chat::Action::Clear(kind))) => {
                let active = if self.roster.selected != 0 {
                    self.roster.selected
                } else {
                    self.roster.team[0]
                };
                if active == 0 || (kind == 'c' && self.stygian.state.active) {
                    lang.msg("unavailable")
                } else if let Some(epoch) = self.mutation_epoch.checked_add(1) {
                    let mut proposed = self.roster.clone();
                    match kind {
                        'c' => {
                            proposed.all_default_weapons |= proposed.all_owned;
                            proposed.all_owned = false;
                            proposed.retained_avatar = active;
                            proposed.selected = active;
                            proposed.team = [active, 0, 0, 0];
                            proposed.saved_teams = [[active, 0, 0, 0]; 4];
                            proposed.team_constellation = [255; 4];
                        }
                        'w' => {
                            let default = if self.chat.initial_avatar == active {
                                2
                            } else {
                                active * 2 + 1
                            };
                            let keep = proposed
                                .equipment
                                .iter()
                                .find(|e| e.avatar == active && e.slot == 6)
                                .map_or(default, |e| e.item);
                            proposed.weapons = proposed
                                .weapons
                                .iter()
                                .copied()
                                .filter(|w| (0x8000_0000 | w.serial) == keep)
                                .collect::<Vec<_>>()
                                .into();
                            let mut equipped = proposed
                                .equipment
                                .iter()
                                .copied()
                                .filter(|e| e.slot != 6)
                                .collect::<Vec<_>>();
                            equipped.push(astralia_core::domain::EquippedItem {
                                avatar: active,
                                slot: 6,
                                item: keep,
                            });
                            proposed.equipment = equipped.into();
                            proposed.weapons_cleared = true;
                        }
                        'a' => {
                            proposed.all_artifacts_max = false;
                            proposed.artifacts_cleared = true;
                            proposed.equipment = proposed
                                .equipment
                                .iter()
                                .copied()
                                .filter(|e| e.slot == 6 || e.avatar == active)
                                .collect::<Vec<_>>()
                                .into();
                        }
                        'i' => {
                            proposed.materials = std::sync::Arc::from([]);
                            proposed.ore_materials = [0; 5];
                            proposed.selected_ornament = astralia_core::profile::current().ornament.normal;
                        }
                        _ => unreachable!(),
                    }
                    if proposed.valid() {
                        self.roster = proposed;
                        self.mutation_epoch = epoch;
                        inventory_changed = true;
                        roster_changed = true;
                        if kind == 'c' {
                            let _ = self.set_team([active, 0, 0, 0], active);
                            self.stygian.return_team = None;
                        }
                        lang.msg(&format!("cl_{kind}"))
                    } else {
                        lang.msg("unavailable")
                    }
                } else {
                    lang.msg("unavailable")
                }
            }
            Ok(Some(chat::Action::GiveItem { id, count })) => {
                if astralia_protocol::resource::items::stack_limits()
                    .binary_search_by_key(&id, |(item, _)| *item)
                    .is_ok()
                {
                    match self.grant_material(id, count) {
                        Ok(added) => {
                            inventory_changed = added > 0;
                            lang.render("item", &[("id", id.to_string()), ("count", added.to_string())])
                        }
                        Err(_) => lang.msg("unavailable"),
                    }
                } else if self
                    .chat
                    .weapons
                    .as_ref()
                    .is_some_and(|catalog| catalog.get(id).is_some())
                {
                    match u16::try_from(count).ok().filter(|n| *n <= 100) {
                        Some(count) => match self.grant_weapons(Some(id), false, 1, count, None) {
                            Ok(_) => {
                                inventory_changed = true;
                                lang.render(
                                    "weapon",
                                    &[
                                        ("id", id.to_string()),
                                        ("lv", "1".into()),
                                        ("ref", "1".into()),
                                        ("count", count.to_string()),
                                    ],
                                )
                            }
                            Err(_) => lang.msg("unavailable"),
                        },
                        None => lang.msg("unavailable"),
                    }
                } else {
                    lang.msg("unavailable")
                }
            }
            Ok(Some(chat::Action::GiveItems)) => {
                if let Some(epoch) = self.mutation_epoch.checked_add(1) {
                    let mut proposed = self.roster.clone();
                    let mut items: std::collections::BTreeMap<u32, u32> = proposed.materials.iter().copied().collect();
                    let all_items = astralia_protocol::resource::items::all_items();
                    for &(id, count) in all_items {
                        if let Some(slot) = astralia_protocol::resource::ores::MATERIAL_IDS
                            .iter()
                            .position(|ore| *ore == id)
                        {
                            proposed.ore_materials[slot] = proposed.ore_materials[slot].max(count);
                            items.remove(&id);
                        } else {
                            let owned = items.entry(id).or_default();
                            *owned = (*owned).max(count);
                        }
                    }
                    proposed.materials = items.into_iter().collect::<Vec<_>>().into();
                    if proposed.valid() {
                        self.roster = proposed;
                        self.mutation_epoch = epoch;
                        inventory_changed = true;
                        lang.msg("items")
                    } else {
                        lang.msg("unavailable")
                    }
                } else {
                    lang.msg("unavailable")
                }
            }
            Ok(Some(chat::Action::Artifact {
                slot,
                main,
                prop,
                value,
            })) => match self.edit_artifact(slot, main, prop, value) {
                Ok(_) => {
                    inventory_changed = true;
                    roster_changed = true;
                    lang.render(
                        if main { "main" } else { "sub" },
                        &[("part", arg(1)), ("stat", arg(3)), ("val", arg(4))],
                    )
                }
                Err(_) => lang.msg("unavailable"),
            },
            Ok(Some(chat::Action::ArtifactSet { set, main, subs })) => match self.grant_artifact_set(set, main, subs) {
                Ok(_) => {
                    inventory_changed = true;
                    roster_changed = true;
                    lang.render("set", &[("set_id", set.to_string())])
                }
                Err(_) => lang.msg("unavailable"),
            },
            Ok(Some(chat::Action::ArtifactPiece { set, slot, main, subs })) => {
                match self.grant_artifact_pieces(set, Some(slot), main, subs) {
                    Ok(_) => {
                        inventory_changed = true;
                        roster_changed = true;
                        lang.render("piece", &[("set_id", set.to_string()), ("part", arg(1))])
                    }
                    Err(_) => lang.msg("unavailable"),
                }
            }
            Ok(Some(chat::Action::GiveArtifacts)) => {
                if let Some(epoch) = self.mutation_epoch.checked_add(1) {
                    self.roster.all_artifacts_max = true;
                    self.roster.artifacts_cleared = false;
                    self.mutation_epoch = epoch;
                    inventory_changed = true;
                    lang.msg("artifacts")
                } else {
                    lang.msg("unavailable")
                }
            }
            Ok(Some(chat::Action::GiveWeapons {
                level,
                id,
                maximum,
                refinement,
                count,
            })) => match self.grant_weapons(id, maximum, refinement, count, level) {
                Ok(_) => {
                    inventory_changed = true;
                    lang.render(
                        if id.is_some() { "weapon" } else { "weapons" },
                        &[
                            ("id", id.unwrap_or_default().to_string()),
                            ("lv", level.unwrap_or(1).to_string()),
                            ("ref", if maximum { "max".into() } else { refinement.to_string() }),
                            ("count", count.to_string()),
                        ],
                    )
                }
                Err(_) => {
                    if let Some(catalog) = &self.chat.weapons {
                        let mut rows = catalog
                            .rows
                            .as_slice()
                            .iter()
                            .filter(|row| id.is_none_or(|id| id == row.id));
                        if let Some(max) = rows
                            .clone()
                            .map(|row| row.max_refinement)
                            .min()
                            .filter(|&max| !maximum && refinement > max)
                        {
                            lang.range(1, i64::from(max))
                        } else if let Some(row) = rows.find(|row| level.is_some_and(|lv| u32::from(lv) > row.level)) {
                            lang.range(1, i64::from(row.level))
                        } else {
                            lang.msg("unavailable")
                        }
                    } else {
                        lang.msg("unavailable")
                    }
                }
            },

            Ok(Some(chat::Action::Position)) => coords("pos", self.scene_id, at),
            Err(error) => lang.error(text, error),
            Ok(None) => String::new(),
            Ok(Some(chat::Action::Give {
                target,
                maximum,
                constellation,
            })) => {
                let active = if self.roster.selected == 0 {
                    self.roster.team[0]
                } else {
                    self.roster.selected
                };
                if target == astralia_core::command::GiveTarget::ActiveCharacter && active == 0 {
                    lang.msg("unavailable")
                } else if let Some(epoch) = self.mutation_epoch.checked_add(1) {
                    match target {
                        astralia_core::command::GiveTarget::AllCharacters => {
                            self.roster.all_owned = true;
                            self.roster.retained_avatar = 0;
                            self.roster.maximum |= maximum;
                            self.roster.constellation = constellation;
                            self.roster.overrides = std::sync::Arc::from([]);
                            self.roster.team_constellation = [255; 4];
                        }
                        astralia_core::command::GiveTarget::CurrentTeam => {
                            let mut updates = self.roster.overrides.to_vec();
                            for id in self.roster.team.iter().copied().filter(|id| *id != 0) {
                                match updates.binary_search_by_key(&id, |r| r.0) {
                                    Ok(i) => updates[i].1 = constellation,
                                    Err(i) => updates.insert(i, (id, constellation)),
                                }
                            }
                            self.roster.overrides = updates.into();
                            self.roster.team_constellation = [constellation; 4];
                        }
                        astralia_core::command::GiveTarget::ActiveCharacter => {
                            let mut updates = self.roster.overrides.to_vec();
                            match updates.binary_search_by_key(&active, |r| r.0) {
                                Ok(i) => updates[i].1 = constellation,
                                Err(i) => updates.insert(i, (active, constellation)),
                            }
                            self.roster.overrides = updates.into();
                        }
                    }
                    self.mutation_epoch = epoch;
                    roster_changed = true;
                    use astralia_core::command::GiveTarget::*;
                    lang.render(
                        match target {
                            AllCharacters if maximum => "max",
                            AllCharacters => "all",
                            CurrentTeam => "team",
                            ActiveCharacter => "active",
                        },
                        &[("n", constellation.to_string())],
                    )
                } else {
                    lang.msg("unavailable")
                }
            }
            Ok(Some(chat::Action::Status(request))) => {
                let active = if self.roster.selected == 0 {
                    self.roster.team[0]
                } else {
                    self.roster.selected
                };
                if active == 0 {
                    lang.msg("unavailable")
                } else {
                    match request {
                        astralia_core::command::StatusRequest::Show => {
                            let fixed: Vec<(u32, f32)> = self.roster.status_overrides(active).collect();
                            if fixed.is_empty() {
                                format!("{active} 0")
                            } else {
                                format!("{active} {}", astralia_core::command::describe_status_overrides(&fixed))
                            }
                        }
                        astralia_core::command::StatusRequest::Buffs => {
                            let mut modifiers = self.avatar_mirror_modifiers(self.entity_id);
                            modifiers.sort_unstable();
                            modifiers.dedup();
                            let mut globals = self.avatar_mirror_globals(self.entity_id);
                            globals.sort_unstable_by_key(|(k, _)| *k);
                            globals.retain(|(_, v)| *v != 0.0);
                            let mut buff_lines: Vec<String> = Vec::new();
                            let props = &astralia_core::profile::current().props;
                            let base_stat = |id| {
                                ["BASE_HP", "BASE_ATTACK", "BASE_DEFENSE"]
                                    .iter()
                                    .any(|name| props.get(*name) == Some(&id))
                            };
                            let try_artifact = |catalog: &astralia_protocol::resource::artifacts::Catalog| -> std::collections::BTreeMap<u32, f32> {
                                let mut buffs = std::collections::BTreeMap::<u32, f32>::new();
                                for e in self.roster.equipment.iter().filter(|e| e.avatar == active && e.slot != 6) {
                                    let key = e.item & astralia_core::domain::ArtifactEdit::ITEM_MASK;
                                    let id = astralia_core::domain::ArtifactEdit::catalog_id(key);
                                    if let Some(edit) = self.roster.artifact_edits.iter().find(|e| e.item == key) {
                                        if let Some(r) = catalog.options.iter().find(|r| r.0 == id && r.1 == edit.main) {
                                            *buffs.entry(r.2).or_default() += r.3;
                                        }
                                        for (prop, value) in edit.sub_values(catalog.subs) {
                                            *buffs.entry(prop).or_default() += value;
                                        }
                                        continue;
                                    }
                                    if let Some(r) = catalog.definitions.iter().find(|r| r.0 == id) {
                                        if let Some(&(_, _, key, value)) = catalog.options.iter().find(|option| option.0 == id && option.1 == r.1) {
                                            *buffs.entry(key).or_default() += value;
                                        }
                                        for roll in catalog.default_rolls(&r.2) {
                                            if let Some(&(_, key, value)) = catalog.subs.iter().find(|r| r.0 == *roll) {
                                                *buffs.entry(key).or_default() += value;
                                            }
                                        }
                                    }
                                }
                                if let Some(wep_equip) = self.roster.equipment.iter().find(|e| e.avatar == active && e.slot == 6 && e.item != 0) {
                                    let serial = wep_equip.item & 0x7fff_ffff;
                                    if let Some(w) = self.roster.weapons.iter().find(|w| w.serial == serial) {
                                        if let Some((level,_))=self.chat.weapons.as_ref().and_then(|catalog|catalog.progression(w.id,w.level,w.maximum))
                                            && let Some(growth) = astralia_protocol::resource::catalogs::weapon_growth::at(w.id,level)
                                            .or_else(|| astralia_protocol::resource::weapon_growth::at(w.id,level))
                                        {
                                            for (key, value) in growth.props {
                                                if !base_stat(key) {
                                                    *buffs.entry(key).or_default() += value;
                                                }
                                            }
                                        }
                                        for &(key, value) in astralia_protocol::resource::catalogs::weapon_growth::affix_props(w.id, w.refinement).unwrap_or(&[]) {
                                            *buffs.entry(key).or_default() += value;
                                        }
                                    } else {
                                        let wid = wep_equip.item & 0x1fff_ffff;
                                        if let Some(weapon)=self.chat.weapons.as_ref().and_then(|catalog|catalog.get(wid))
                                            && let Some(growth) = astralia_protocol::resource::catalogs::weapon_growth::at(wid, weapon.level)
                                            .or_else(|| astralia_protocol::resource::weapon_growth::at(wid,weapon.level))
                                        {
                                            for (key, value) in growth.props {
                                                if !base_stat(key) {
                                                    *buffs.entry(key).or_default() += value;
                                                }
                                            }
                                        }
                                    }
                                }
                                buffs
                            };
                            let mut gear_buffs =
                                try_artifact(astralia_protocol::resource::catalogs::artifacts_catalog());
                            if gear_buffs.is_empty() {
                                gear_buffs = try_artifact(astralia_protocol::resource::artifacts::default_catalog());
                            }
                            for (key, value) in gear_buffs {
                                if value == 0.0 {
                                    continue;
                                }
                                let name = props
                                    .iter()
                                    .find(|(_, id)| **id == key)
                                    .map_or_else(|| key.to_string(), |(name, _)| name.clone());
                                let amount = if astralia_core::command::artifact_flat(key) || !props.contains_key(&name)
                                {
                                    format!("{value:+}")
                                } else {
                                    format!("{:+.1}%", value * 100.0)
                                };
                                buff_lines.push(format!("- {name} {amount}"));
                            }
                            if modifiers.is_empty() && globals.is_empty() && buff_lines.is_empty() {
                                format!("{active} 0")
                            } else {
                                let mut lines = vec![format!("{active}")];
                                for b in buff_lines {
                                    lines.push(b);
                                }
                                for (ability, modifier, local, parent) in modifiers {
                                    if let Some(parent) = parent {
                                        lines.push(format!(
                                            "- ability={ability} id={modifier} local={local} parent={parent}"
                                        ));
                                    } else {
                                        lines.push(format!("- ability={ability} id={modifier} local={local}"));
                                    }
                                }
                                for (key, value) in globals {
                                    lines.push(format!("- [global] {key}={value}"));
                                }
                                lines.join("\n")
                            }
                        }
                        astralia_core::command::StatusRequest::Clear => {
                            if let Some(epoch) = self.mutation_epoch.checked_add(1) {
                                let mut proposed = self.roster.clone();
                                proposed.clear_status_overrides(active);
                                if let Some(saved) = self.tps_scene.return_roster.as_mut() {
                                    saved.clear_status_overrides(active);
                                }
                                self.roster = proposed;
                                self.mutation_epoch = epoch;
                                roster_changed = true;
                                lang.msg("unset")
                            } else {
                                lang.msg("unavailable")
                            }
                        }
                        astralia_core::command::StatusRequest::Set(values, len) => {
                            let changes = values[..len as usize].to_vec();
                            if let Some(epoch) = self.mutation_epoch.checked_add(1) {
                                let mut proposed = self.roster.clone();
                                proposed.set_status_overrides(active, &changes);
                                if !proposed.valid() {
                                    lang.msg("unavailable")
                                } else {
                                    if let Some(saved) = self.tps_scene.return_roster.as_mut() {
                                        saved.set_status_overrides(active, &changes);
                                    }
                                    self.roster = proposed;
                                    self.mutation_epoch = epoch;
                                    roster_changed = true;
                                    lang.render(
                                        "status",
                                        &[("summary", astralia_core::command::describe_status_overrides(&changes))],
                                    )
                                }
                            } else {
                                lang.msg("unavailable")
                            }
                        }
                    }
                }
            }
            Ok(Some(chat::Action::SpawnSet(slot))) => {
                let ids = self.chat.spawn_slots.get(&slot).cloned().unwrap_or_default();

                self.roster.spawn_slots[usize::from(slot - 1)] = ids.into();
                if let Some(saved) = self.tps_scene.return_roster.as_mut() {
                    saved.spawn_slots.clone_from(&self.roster.spawn_slots);
                }
                self.mutation_epoch += 1;
                roster_changed = true;
                lang.render(
                    if matches!(parsed, Ok(astralia_core::command::Parsed::SpawnSet(_))) {
                        "save"
                    } else {
                        "clear"
                    },
                    &[
                        ("slot", slot.to_string()),
                        ("count", self.chat.spawned.len().to_string()),
                    ],
                )
            }
            Ok(Some(chat::Action::Kill(all))) => {
                let eligible = |m: &astralia_core::domain::SpawnedMonster| {
                    !self.is_fixed_placement_monster(m.entity_id)
                        && self
                            .chat
                            .catalog
                            .as_ref()
                            .and_then(|c| c.get(m.monster_id))
                            .is_some_and(|d| d.hostile)
                };
                let nearest = self
                    .chat
                    .spawned
                    .iter()
                    .filter(|m| eligible(m))
                    .min_by(|a, b| {
                        let distance = |m: &astralia_core::domain::SpawnedMonster| {
                            (m.position.x - at.x).powi(2)
                                + (m.position.y - at.y).powi(2)
                                + (m.position.z - at.z).powi(2)
                        };
                        distance(a).total_cmp(&distance(b)).then(a.entity_id.cmp(&b.entity_id))
                    })
                    .map(|m| m.entity_id);
                for m in &self.chat.spawned {
                    if eligible(m) && (all || Some(m.entity_id) == nearest) {
                        removed.push(m.entity_id);
                    }
                }
                for id in &removed {
                    if let Some(handle) = self.entities.handle_by_id(*id) {
                        self.entities.remove(handle);
                    }
                }
                self.chat.spawned.retain(|m| !removed.contains(&m.entity_id));
                killed = !removed.is_empty();
                lang.render("kill", &[("count", removed.len().to_string())])
            }
            Ok(Some(chat::Action::Teleport { position, scene })) => {
                let target_scene = scene.unwrap_or(self.scene_id);
                let cross_scene = target_scene != self.scene_id;
                if self.teleport_coords(position, scene) {
                    let mut messages = Vec::with_capacity(2);
                    if let Some(m) = self.chat.append(true, text.to_owned()) {
                        messages.push(m);
                    }
                    messages.extend(self.chat.append(false, coords("tp", target_scene, position)));
                    return Event::ChatTeleport {
                        scene: target_scene,
                        cross_scene,
                        dungeon_id: 0,
                        tags: None,
                        messages,
                    };
                }
                lang.msg("unavailable")
            }
            Ok(Some(chat::Action::Warp {
                scene,
                position,
                rotation,
                dungeon_id,
                special_tags,
            })) => {
                let cross_scene = scene != self.scene_id;
                if self.teleport_warp(scene, position, rotation) {
                    let mut messages = Vec::with_capacity(2);
                    if let Some(m) = self.chat.append(true, text.to_owned()) {
                        messages.push(m);
                    }
                    messages.extend(self.chat.append(false, coords("tp", scene, position)));
                    return Event::ChatTeleport {
                        scene,
                        cross_scene,
                        dungeon_id,
                        tags: (!special_tags.is_empty()).then(|| special_tags.to_vec()),
                        messages,
                    };
                }
                lang.msg("unavailable")
            }
            Ok(Some(chat::Action::Energy { enabled })) => {
                if let Some(epoch) = self.mutation_epoch.checked_add(1) {
                    self.roster.energy_full = enabled;
                    self.mutation_epoch = epoch;
                    roster_changed = true;
                    lang.toggle("energy", enabled)
                } else {
                    lang.msg("unavailable")
                }
            }
            Ok(Some(chat::Action::EnergyFull)) => {
                out.push(Event::ElementalEnergyFilled);
                lang.msg("full")
            }
            Ok(Some(chat::Action::StaminaFull)) => {
                self.stamina.fill(std::time::Instant::now());
                out.push(Event::StaminaChanged {
                    current: self.stamina.current(),
                });
                lang.msg("refill")
            }
            Ok(Some(chat::Action::StaminaConsumption(enabled))) => {
                self.stamina.set_consumption(enabled, std::time::Instant::now());
                out.push(Event::StaminaChanged {
                    current: self.stamina.current(),
                });
                lang.toggle("stamina", enabled)
            }
            Ok(Some(chat::Action::SkillCooldown { enabled: true } | chat::Action::GodMode { enabled: true }))
                if self.stygian.state.active =>
            {
                lang.msg("unavailable")
            }
            Ok(Some(chat::Action::SkillCooldown { enabled })) => {
                if let Some(epoch) = self.mutation_epoch.checked_add(1) {
                    self.roster.skill_cooldown = enabled;
                    self.mutation_epoch = epoch;
                    roster_changed = true;
                    lang.toggle("cooldown", enabled)
                } else {
                    lang.msg("unavailable")
                }
            }
            Ok(Some(chat::Action::Training(setting))) => {
                if self.training_roster.is_some() {
                    out.push(Event::TrainingSettingChanged {
                        scene: self.scene_id(),
                        setting,
                    });
                    let astralia_core::command::TrainingSetting::Hud(enabled) = setting;
                    lang.toggle("hud", enabled)
                } else {
                    lang.msg("unavailable")
                }
            }
            Ok(Some(chat::Action::GodMode { .. })) if self.training_roster.is_some() => lang.msg("unavailable"),
            Ok(Some(chat::Action::GodMode { enabled })) => {
                self.chat.godmode = enabled;
                lang.toggle("god", enabled)
            }
            Ok(Some(chat::Action::Help)) => astralia_core::replies::HELP.into(),
            Ok(Some(chat::Action::Spawn(rows))) => {
                let mut handles = Vec::with_capacity(rows.len());
                for row in &rows {
                    if let Some(handle) =
                        self.entities
                            .insert(row.entity_id, row.position, crate::settings::current().spawn.rotation())
                    {
                        handles.push(handle);
                    } else {
                        for handle in handles {
                            self.entities.remove(handle);
                        }
                        return Event::ChatReply {
                            inventory_changed: false,
                            roster_changed: false,
                            messages: self.chat.append(false, lang.msg("unavailable")).into_iter().collect(),
                            monsters: Vec::new(),
                            gadgets: Vec::new(),
                            removed: Vec::new(),
                            killed: false,
                        };
                    }
                }
                self.chat.next_entity = rows.last().map_or(2, |r| r.entity_id + 1);
                use astralia_core::command::{Parsed, Target};
                let Ok(Parsed::Spawn(spec)) = parsed else {
                    unreachable!()
                };
                let (key, id) = match spec.target {
                    Target::Slot(slot) => ("load", u32::from(slot)),
                    Target::Id(id) => ("spawn", id),
                    Target::Random => ("random", 0),
                };
                let message = lang.render(
                    key,
                    &[
                        ("id", id.to_string()),
                        ("slot", id.to_string()),
                        ("count", spec.count.to_string()),
                        ("lv", spec.level.to_string()),
                    ],
                );
                self.chat.spawned.extend_from_slice(&rows);
                monsters = rows;
                message
            }
        };
        if self.stygian.state.active {
            self.enforce_stygian_rules();
        }
        let mut messages = Vec::with_capacity(2);
        if let Some(m) = self.chat.append(true, text.to_owned()) {
            messages.push(m);
        }
        for chunk in astralia_core::replies::chunks(&response) {
            messages.extend(self.chat.append(false, chunk.to_owned()));
        }
        Event::ChatReply {
            inventory_changed,
            roster_changed,
            messages,
            monsters,
            gadgets,
            removed,
            killed,
        }
    }
    pub fn scene_id(&self) -> u32 {
        self.scene_id
    }
    pub fn observe_ice_pickaxe_create(&mut self, owner: u32, gadget: u32, entity: u32, position: Vec3) {
        if gadget != astralia_protocol::resource::ores::CARRIED_PICKAXE_ID
            || entity >> 27 != 20
            || (owner != 0 && owner != self.entity_id)
            || !position.within_bounds(MAX_TRANSFORM_COMPONENT)
        {
            return;
        }
        if self
            .position()
            .is_some_and(|at| distance_squared(at, position) <= 100.0)
            && self.ore_nodes.iter().any(|base| {
                base.gadget_id == runtime_rules().pickaxe && distance_squared(base.position, position) <= 100.0
            })
        {
            self.ice_pickaxe_entity = Some(entity);
            self.ice_pickaxe = true;
        }
    }
    pub fn observe_ice_pickaxe_destroy(&mut self, entity: u32) {
        if self.ice_pickaxe_entity == Some(entity) {
            self.ice_pickaxe_entity = None;
            self.ice_pickaxe = false;
        }
    }
    pub fn create_mitya_core(&mut self, owner: u32, gadget: u32, entity: u32) {
        if owner == 0
            || !self
                .roster
                .team
                .contains(&astralia_core::profile::current().ornament.avatar)
        {
            return;
        }
        if gadget == runtime_rules().core_stop {
            self.stop_mitya_core();
            return;
        }
        if gadget == runtime_rules().core_start {
            if self.mining_core.as_ref().is_some_and(|core| core.entity == entity) {
                return;
            }
            self.stop_mitya_core();
            let now = std::time::Instant::now();
            self.mining_core = Some(MiningCore {
                entity,
                expires: now + MITYA_CORE_LIFETIME,
                mode: 0.0,
                follow_modifiers: Vec::new(),
                ready_at: now + MITYA_CORE_READY_DELAY,
            });
        }
    }
    fn stop_mitya_core(&mut self) {
        if let Some(core) = self.mining_core.take() {
            self.pending_mitya_stop = Some(core.entity);
        }
    }
    pub fn flush_mitya_stop(&mut self, out: &mut Vec<Event>) {
        if let Some(entity) = self.pending_mitya_stop.take() {
            out.push(Event::MiningCoreStopped { entity });
        }
    }
    pub fn remove_mitya_core(&mut self, entity: u32) {
        if self.mining_core.as_ref().is_some_and(|core| core.entity == entity) {
            self.stop_mitya_core();
        }
    }
    pub fn report_mitya_modifier(&mut self, entity: u32, ability: u32, modifier: u32, local: i32, action: i32) {
        let Some(core) = self.mining_core.as_mut().filter(|c| c.entity == entity) else {
            return;
        };
        if matches!(local, 1 | 4 | 6 | 7 | 8) && modifier != 60000 {
            core.follow_modifiers.retain(|(_, id, _)| *id != modifier);
            if action == 0 {
                core.follow_modifiers.push((ability, modifier, local));
            }
        }
    }
    pub fn report_mitya_mode(&mut self, entity: u32, mode: f32) {
        if let Some(core) = self.mining_core.as_mut().filter(|core| core.entity == entity) {
            core.mode = mode;
        }
    }
    pub fn avatar_global(&self, entity: u32, key: u32) -> Option<f32> {
        self.avatar_globals.get(&(entity, key)).copied()
    }
    pub fn observe_avatar_invulnerability(
        &mut self,
        entity: u32,
        ability: u32,
        modifier: u32,
        action: i32,
        parent: Option<u32>,
        config: Option<i32>,
    ) {
        self.observe_avatar_invulnerability_at(
            entity,
            ability,
            modifier,
            action,
            parent,
            config,
            std::time::Instant::now(),
        );
    }
    pub fn observe_avatar_invulnerability_at(
        &mut self,
        entity: u32,
        ability: u32,
        modifier: u32,
        action: i32,
        parent: Option<u32>,
        config: Option<i32>,
        now: std::time::Instant,
    ) {
        let entity = entity & 0x07ff_ffff;
        let key = (entity, ability, modifier);
        self.avatar_invulnerable.retain(|_, deadline| *deadline > now);
        if action == 1 {
            self.avatar_invulnerable
                .retain(|(id, _, m), _| *id != entity || *m != modifier);
            self.avatar_transient_modifiers.remove(&(entity, modifier));
            return;
        }
        if action == 0
            && parent.zip(config).is_some_and(|(p, c)| {
                astralia_protocol::resource::catalogs::invulnerability::is_invulnerable(p, c)
            })
            && self.avatar_invulnerable.len() < 256
        {
            self.avatar_invulnerable
                .entry(key)
                .or_insert(now + std::time::Duration::from_secs(8));
            if self.avatar_transient_modifiers.len() < 512 {
                self.avatar_transient_modifiers.insert((entity, modifier));
            }
        }
    }
    pub fn avatar_is_invulnerable(&self, entity: u32, now: std::time::Instant) -> bool {
        let entity = entity & 0x07ff_ffff;
        (entity == (self.entity_id & 0x07ff_ffff) && self.metatron_shielded(now))
            || self
                .burst_cast_protection
                .get(&entity)
                .is_some_and(|(_, deadline)| *deadline > now)
            || self
                .avatar_invulnerable
                .iter()
                .any(|((id, _, _), deadline)| *id == entity && *deadline > now)
    }
    pub fn observe_burst_cast_protection(
        &mut self,
        entity: u32,
        skill: u32,
        burst: bool,
        abilities: &[u32],
        now: std::time::Instant,
    ) {
        let entity = entity & 0x07ff_ffff;
        self.burst_cast_protection.retain(|_, (_, deadline)| *deadline > now);
        if !burst {
            self.burst_cast_protection.remove(&entity);
            return;
        }
        if abilities.iter().any(|&hash| {
            hash != astralia_protocol::resource::ability_hash("Avatar_SprintBS_Invincible")
                && astralia_protocol::resource::catalogs::invulnerability::has_parent(hash)
        }) {
            self.burst_cast_protection
                .entry(entity)
                .or_insert((skill, now + std::time::Duration::from_secs(2)));
        }
    }
    pub fn clear_avatar_invulnerability(&mut self) {
        self.avatar_invulnerable.clear();
        self.avatar_transient_modifiers.clear();
        self.burst_cast_protection.clear();
    }
    pub fn clear_avatar_animation_protection(&mut self, entity: u32) {
        let entity = entity & 0x07ff_ffff;
        self.avatar_invulnerable.retain(|(id, _, _), _| *id != entity);
        self.burst_cast_protection.remove(&entity);
    }
    pub fn observe_healing_restriction(
        &mut self,
        entity: u32,
        modifier: u32,
        action: i32,
        parent: Option<u32>,
        config: Option<i32>,
    ) {
        use astralia_combat::character::arlecchino::avatar_id;
        if action == 1 {
            self.healing_reductions.remove(&(entity, modifier));
        } else if action == 0
            && config == Some(7)
            && parent
                == Some(astralia_protocol::resource::ability_hash(
                    "Monster_Magbeast_Gecko_01_Stage01_MagnetAttack",
                ))
            && self
                .chat
                .spawned
                .iter()
                .any(|monster| astralia_protocol::resource::catalogs::moon_gecko(monster.monster_id))
            && self.chat.avatar_catalog.as_ref().is_some_and(|catalog| {
                self.roster
                    .team
                    .iter()
                    .any(|&avatar| catalog.entity_id(avatar, self.chat.initial_avatar) == Some(entity))
            })
        {
            self.healing_reductions.retain(|(id, _)| *id != entity);
            self.healing_reductions.insert((entity, modifier));
        }
        if action == 1 && self.arlecchino_healing_block == Some((entity, modifier)) {
            self.arlecchino_healing_block = None;
        } else if action == 0
            && config == Some(4)
            && parent
                == Some(astralia_protocol::resource::ability_hash(
                    "Avatar_Arlecchino_HealToHpDebts",
                ))
            && self.roster.team.contains(&avatar_id())
            && self
                .chat
                .avatar_catalog
                .as_ref()
                .and_then(|catalog| catalog.entity_id(avatar_id(), self.chat.initial_avatar))
                == Some(entity)
        {
            self.arlecchino_healing_block = Some((entity, modifier));
        }
    }
    pub fn external_heal_blocked(&self, avatar: u32) -> bool {
        avatar == astralia_combat::character::arlecchino::avatar_id() && self.arlecchino_healing_block.is_some()
    }

    pub fn avatar_can_receive_normal_healing(&self, avatar: u32) -> bool {
        !self.external_heal_blocked(avatar) && self.avatar_hp.get(&avatar).is_none_or(|&hp| hp > 0.)
    }

    pub fn incoming_healing_delta(&self, avatar: u32) -> f64 {
        let entity = self
            .chat
            .avatar_catalog
            .as_ref()
            .and_then(|catalog| catalog.entity_id(avatar, self.chat.initial_avatar));
        if entity.is_some_and(|entity| self.healing_reductions.iter().any(|(id, _)| *id == entity))
            && self
                .chat
                .spawned
                .iter()
                .any(|monster| astralia_protocol::resource::catalogs::moon_gecko(monster.monster_id))
        {
            -0.4
        } else {
            0.
        }
    }
    pub fn note_avatar_global(&mut self, entity: u32, key: u32, value: f32) {
        if entity == 0 || key == 0 || !value.is_finite() {
            return;
        }
        if key == astralia_protocol::resource::ability_hash("_ABILITY_Mitya_Partner_Mode")
            && matches!(value, 1.0 | 2.0)
            && let Some(window) = self.mitya_window_restore.as_mut()
            && window.entity == entity
        {
            if window.mode != value as u8 {
                window.mode = value as u8;
                window.restored = false;
                window.deadline = std::time::Instant::now();
            }
        }
        if !self.avatar_globals.contains_key(&(entity, key)) && self.avatar_globals.len() >= 512 {
            return;
        }
        if value == 0.0 {
            self.avatar_globals.remove(&(entity, key));
        } else {
            self.avatar_globals.insert((entity, key), value);
        }
    }
    pub fn note_avatar_modifier(
        &mut self,
        entity: u32,
        ability: u32,
        modifier: u32,
        local: i32,
        action: i32,
        parent_hash: Option<u32>,
    ) -> bool {
        if entity == 0 || modifier == 0 || !matches!(action, 0 | 1) {
            return false;
        }
        let key = (entity, modifier);
        if action == 1 {
            self.avatar_modifiers.remove(&key);
            return false;
        }
        if let Some(binding) = self.avatar_modifiers.get_mut(&key) {
            if (binding.0, binding.1) != (ability, local) {
                *binding = (ability, local, parent_hash, std::time::Instant::now());
            } else if parent_hash.is_some() {
                binding.2 = parent_hash;
            }
            return false;
        }
        if self.avatar_modifiers.len() >= 512 {
            return false;
        }
        self.avatar_modifiers
            .insert(key, (ability, local, parent_hash, std::time::Instant::now()));
        true
    }
    pub fn avatar_ability_name(&self, entity: u32, ability: u32) -> Option<u32> {
        self.avatar_abilities.get(&(entity, ability)).copied()
    }

    pub fn note_avatar_ability(&mut self, entity: u32, ability: u32, name_hash: u32) {
        if entity == 0 || ability == 0 || name_hash == 0 {
            return;
        }
        if !self.avatar_abilities.contains_key(&(entity, ability)) && self.avatar_abilities.len() >= 1024 {
            return;
        }
        self.avatar_abilities.insert((entity, ability), name_hash);
        if name_hash == astralia_protocol::resource::ability_hash("Avatar_Mitya_ElementalArt")
            && let Some(window) = self.mitya_window_restore.as_mut()
            && window.entity == entity
            && !window.restored
        {
            window.deadline = std::time::Instant::now() + std::time::Duration::from_millis(200);
            window.reinitialized = true;
        }
    }
    pub fn avatar_mirror_globals(&self, entity: u32) -> Vec<(u32, f32)> {
        self.avatar_globals
            .iter()
            .filter_map(|((owner, key), value)| (*owner == entity).then_some((*key, *value)))
            .collect()
    }
    pub fn avatar_mirror_modifiers(&self, entity: u32) -> Vec<(u32, u32, i32, Option<u32>)> {
        self.avatar_modifiers
            .iter()
            .filter_map(|((owner, modifier), (ability, local, parent, _))| {
                (*owner == entity
                    && !self.avatar_transient_modifiers.contains(&(*owner, *modifier))
                    && *parent
                        != Some(astralia_protocol::resource::ability_hash(
                            "Avatar_Odette_ElementalBurst",
                        )))
                .then_some((*ability, *modifier, *local, *parent))
            })
            .collect()
    }
    pub fn is_avatar_sealed(&self, entity: u32) -> bool {
        let key = astralia_protocol::resource::ability_hash("_ABILITY_Anastasya_IsSealed");
        self.avatar_globals
            .get(&(entity, key))
            .is_some_and(|value| *value == 1.0)
    }

    pub fn observe_anastasya_seal(&mut self, owner: u32, member: u32, value: f32) {
        let now = std::time::Instant::now();
        self.anastasya_seal_releases
            .retain(|_, at| now.duration_since(*at).as_secs() < 30);
        if value == 1. {
            self.anastasya_seal_releases.remove(&member);
        } else if value == 0. && self.is_avatar_sealed(member) {
            self.anastasya_seal_releases.insert(member, now);
            if member != owner {
                self.note_avatar_global(
                    owner,
                    astralia_protocol::resource::ability_hash("_ABILITY_Anastasya_C6_VirtualSealed_Active"),
                    0.,
                );
            }
        }
    }

    pub fn anastasya_seal_released_within(&self, member: u32, grace: std::time::Duration) -> bool {
        self.anastasya_seal_releases
            .get(&member)
            .is_some_and(|at| at.elapsed() < grace)
    }

    pub(crate) fn special_energy_snapshot(&self) -> std::collections::BTreeMap<u32, f32> {
        let mut result = std::collections::BTreeMap::new();
        if let Some(spirit) = self.mavuika_spirit {
            result.insert(mavuika::avatar_id(), spirit.current as f32);
        }
        result.insert(
            astralia_combat::character::skirk::avatar_id(),
            self.skirk_subtlety.current as f32,
        );
        result
    }
    pub fn mavuika_spirit(&self, avatar_id: u32) -> Option<f32> {
        self.mavuika_spirit
            .filter(|_| avatar_id == mavuika::avatar_id())
            .map(|spirit| spirit.current as f32)
    }
    pub fn observe_mavuika_spirit(&mut self, value: f32) {
        if value.is_finite() && (0.0..=mavuika::fighting_spirit_max() as f32).contains(&value) {
            self.mavuika_spirit.get_or_insert_with(Default::default).current = value.into();
        }
    }
    pub fn reset_special_energy(&mut self) {
        self.skirk_subtlety = astralia_combat::character::skirk::SerpentSubtlety::new();
        self.mavuika_clock_origin = None;
        self.mavuika_spirit = self.mavuika_spirit.map(|_| FightingSpirit::default());
        let source = astralia_protocol::resource::ability_hash(
            &astralia_combat::profile::rules().values.mavuika_energy_source,
        );
        self.avatar_globals.retain(|(_, key), _| *key != source);
    }
    pub(crate) fn energy_global_change(
        &mut self,
        entity: u32,
        key: u32,
        value: f32,
        initial: u32,
    ) -> Option<(u32, f32)> {
        use astralia_combat::character::skirk;
        use astralia_protocol::resource::ability_hash;
        let rules = astralia_combat::profile::rules();
        let v = &rules.values;
        if !value.is_finite() || value < 0. {
            return None;
        }
        let mav = mavuika::avatar_id();
        let catalog = self.chat.avatar_catalog.as_ref()?;
        let member = |avatar| {
            self.roster.team.contains(&avatar)
                || self.roster.selected == avatar
                || (self.roster.selected == 0 && initial == avatar)
        };
        if key == ability_hash(&v.mavuika_energy_source) {
            if !member(mav)
                || !self
                    .roster
                    .team
                    .iter()
                    .copied()
                    .filter(|id| *id != 0)
                    .chain([self.roster.selected])
                    .map(|id| if id == 0 { initial } else { id })
                    .any(|id| catalog.entity_id(id, initial) == Some(entity))
            {
                return None;
            }
            let previous = self.avatar_global(entity, key)?;
            if previous <= value {
                return None;
            }
            let rank = self.roster.constellation_for(mav, initial).min(6);
            let spirit = self.mavuika_spirit.get_or_insert_with(Default::default);
            return spirit
                .gain_nyx(f64::from(previous - value), rank)
                .then_some((mav, spirit.current as f32));
        }
        for avatar in [mav, skirk::avatar_id()] {
            if key != ability_hash(rules.energy_global(avatar)?)
                || !member(avatar)
                || catalog.entity_id(avatar, initial) != Some(entity)
                || value > rules.energy(avatar)?.maximum
            {
                continue;
            }
            if avatar == mav {
                if self.mavuika_spirit(mav) == Some(value) {
                    return None;
                }
                self.observe_mavuika_spirit(value);
            } else {
                if self.skirk_subtlety.current as f32 == value {
                    return None;
                }
                self.skirk_subtlety.current = f64::from(value);
            }
            return Some((avatar, value));
        }
        None
    }
    pub(crate) fn special_skill(&mut self, entity: u32, skill: u32, initial: u32) -> Option<(u32, f32)> {
        use astralia_combat::character::skirk;
        if entity != self.entity_id {
            return None;
        }
        let avatar = if self.roster.selected == 0 {
            initial
        } else {
            self.roster.selected
        };
        if avatar == skirk::avatar_id() {
            if skill == skirk::skill_elemental() {
                let rank = self.roster.constellation_for(avatar, initial).min(6);
                let bonus = rank >= astralia_combat::profile::rules().values.skirk_energy_rank;
                if self.skirk_subtlety.gain_from_skill(bonus).ok()? <= 0. {
                    return None;
                }
            } else if skill == skirk::skill_burst() {
                self.skirk_subtlety.spend_for_burst().ok()?;
            } else {
                return None;
            }
            Some((avatar, self.skirk_subtlety.current as f32))
        } else if avatar == mavuika::avatar_id() && skill == mavuika::skill_burst() {
            self.note_mavuika_burst(avatar)?;
            Some((avatar, 0.))
        } else {
            None
        }
    }
    pub fn mavuika_special_energy(&self, avatar_id: u32) -> Option<(f32, f32)> {
        self.mavuika_spirit(avatar_id)
            .map(|current| (mavuika::fighting_spirit_max() as f32, current))
    }
    pub fn note_mavuika_normal_hit_with_constellation(
        &mut self,
        avatar_id: u32,
        now: std::time::Instant,
        constellation: u8,
    ) -> Option<f32> {
        if avatar_id != mavuika::avatar_id() {
            return None;
        }
        let spirit = self.mavuika_spirit.as_mut()?;
        let origin = *self.mavuika_clock_origin.get_or_insert(now);
        let micros = now.checked_duration_since(origin)?.as_micros().try_into().ok()?;
        spirit
            .gain_normal_hit(micros, constellation)
            .then_some(spirit.current as f32)
    }
    pub fn note_mavuika_burst(&mut self, avatar_id: u32) -> Option<f32> {
        if avatar_id != mavuika::avatar_id() {
            return None;
        }
        self.mavuika_spirit
            .as_mut()?
            .try_spend_for_burst()
            .map(|spent| spent as f32)
    }
    pub fn note_mavuika_party(&mut self, avatar_id: u32) {
        if avatar_id != mavuika::avatar_id() {
            return;
        }
        self.mavuika_spirit.get_or_insert_with(FightingSpirit::default);
    }
    pub fn wrio_heal_params(cons: u8) -> (f32, std::time::Duration) {
        let cons = if cons == 255 { 6 } else { cons };
        (
            if cons >= 4 {
                runtime_rules().wrio_heal_ratio_c4
            } else {
                runtime_rules().wrio_heal_ratio_c0
            },
            if cons >= 1 {
                std::time::Duration::from_millis(runtime_rules().wrio_heal_window_c1_ms)
            } else {
                std::time::Duration::from_millis(runtime_rules().wrio_heal_window_c0_ms)
            },
        )
    }

    pub fn note_wrio_e(&mut self, _avatar: u32, now: std::time::Instant) {
        self.wrio_e_expiry = Some(now + std::time::Duration::from_millis(runtime_rules().wrio_e_duration_ms));
    }
    pub fn wrio_extend_e_window(&mut self, cons: u8, now: std::time::Instant) {
        let cons = if cons == 255 { 6 } else { cons };
        if cons < 1 {
            return;
        }
        let Some(expiry) = self.wrio_e_expiry else {
            return;
        };
        if now >= expiry {
            return;
        }
        let pool = expiry.saturating_duration_since(now)
            + std::time::Duration::from_millis(runtime_rules().wrio_c1_extend_ms);
        let pool = pool.min(
            std::time::Duration::from_millis(runtime_rules().wrio_e_duration_ms)
                + std::time::Duration::from_millis(runtime_rules().wrio_c1_extend_ms),
        );
        self.wrio_e_expiry = Some(now + pool);
    }
    pub fn note_wrio_burst(&mut self, avatar: u32, now: std::time::Instant) {
        self.wrio_burst_at.insert(avatar, now);
    }
    pub fn note_wrio_special(&mut self, avatar: u32, now: std::time::Instant) {
        self.wrio_special_at.insert(avatar, now);
    }
    pub fn wrio_enhanced_hit_cost(
        &mut self,
        avatar: u32,
        maximum: f32,
        now: std::time::Instant,
    ) -> Option<(f32, f32)> {
        if !maximum.is_finite() || maximum <= 0. {
            return None;
        }
        if !self.wrio_e_expiry.is_some_and(|expiry| now < expiry) {
            return None;
        }
        if self.wrio_burst_at.get(&avatar).is_some_and(|cast| {
            now < *cast + std::time::Duration::from_millis(runtime_rules().wrio_burst_cost_suppress_ms)
        }) {
            return None;
        }
        if self.wrio_special_at.get(&avatar).is_some_and(|consumed| {
            now < *consumed + std::time::Duration::from_millis(runtime_rules().wrio_special_cost_suppress_ms)
        }) {
            return None;
        }
        let previous = self.avatar_hp.get(&avatar).copied().unwrap_or(maximum);
        if previous <= maximum * runtime_rules().wrio_half_hp {
            return None;
        }
        self.avatar_hp_cost(
            avatar,
            runtime_rules().wrio_skill_e,
            maximum,
            runtime_rules().wrio_e_cost_ratio,
            now,
            std::time::Duration::from_millis(runtime_rules().wrio_e_cost_window_ms),
        )
    }
    pub fn wrio_armed_heavy_heal(
        &mut self,
        entity: u32,
        maximum: f32,
        ratio: f32,
        window: std::time::Duration,
        now: std::time::Instant,
    ) -> Option<(f32, f32)> {
        if !self.wrio_e_expiry.is_some_and(|expiry| now < expiry) {
            return None;
        }
        if self.avatar_global(entity, runtime_rules().wrio_buff_flag) != Some(1.0) {
            return None;
        }
        self.avatar_hp_heal(
            runtime_rules().wrio_avatar_id,
            runtime_rules().wrio_skill_extra,
            maximum,
            ratio,
            now,
            window,
        )
    }
    pub fn avatar_reported_hit(
        &mut self,
        attacker: u32,
        defender: u32,
        avatar: u32,
        maximum: f32,
        damage: f32,
        sequence: u64,
    ) -> Option<(f32, f32)> {
        if defender != self.entity_id
            || self.avatar_is_invulnerable(defender, std::time::Instant::now())
            || !self.chat.spawned.iter().any(|row| row.entity_id == attacker)
        {
            return None;
        }
        self.apply_reported_avatar_damage(attacker, defender, avatar, maximum, damage, sequence)
    }

    pub fn avatar_core_recoil(
        &mut self,
        core: u32,
        defender: u32,
        avatar: u32,
        maximum: f32,
        damage: f32,
        sequence: u64,
    ) -> Option<(f32, f32)> {
        if defender != self.entity_id || core >> 27 != 20 || self.combat_gadget_source(core).is_none() {
            return None;
        }
        self.apply_reported_avatar_damage(core, defender, avatar, maximum, damage, sequence)
    }

    pub fn avatar_redirected_hit(
        &mut self,
        defender: u32,
        avatar: u32,
        maximum: f32,
        damage: f32,
        sequence: u64,
    ) -> Option<(f32, f32)> {
        if !self.roster.team.contains(&avatar) {
            return None;
        }
        self.apply_reported_avatar_damage(defender, defender, avatar, maximum, damage, sequence)
    }

    pub fn avatar_environment_hit(
        &mut self,
        defender: u32,
        avatar: u32,
        maximum: f32,
        damage: f32,
        sequence: u64,
    ) -> Option<(f32, f32)> {
        if defender != self.entity_id {
            return None;
        }
        self.apply_reported_avatar_damage(0, defender, avatar, maximum, damage, sequence)
    }

    pub fn avatar_environment_drain(
        &mut self,
        avatar: u32,
        maximum: f32,
        damage: f32,
        active: bool,
        off_field_threshold: f64,
    ) -> Option<(f32, f32)> {
        let previous = self.avatar_hp.get(&avatar).copied().unwrap_or(maximum);
        if !active && f64::from(previous) <= f64::from(maximum) * off_field_threshold {
            return None;
        }
        let permitted = if active {
            damage
        } else {
            damage.min((previous - 1.).max(0.))
        };
        self.apply_reported_avatar_damage(0, self.entity_id, avatar, maximum, permitted, 0)
    }

    fn apply_reported_avatar_damage(
        &mut self,
        source: u32,
        defender: u32,
        avatar: u32,
        maximum: f32,
        damage: f32,
        sequence: u64,
    ) -> Option<(f32, f32)> {
        if (source != 0 && source != defender && self.avatar_is_invulnerable(defender, std::time::Instant::now()))
            || !maximum.is_finite()
            || maximum <= 0.
            || !damage.is_finite()
            || damage <= 0.
        {
            return None;
        }
        let key = (source, defender, sequence);
        if sequence != 0 && self.avatar_hit_sequences.contains(&key) {
            return None;
        }
        let previous = self
            .avatar_hp
            .get(&avatar)
            .copied()
            .unwrap_or(maximum)
            .clamp(0., maximum);
        let metatron_active = self.scene_id() == astralia_core::profile::current().arena.scene
            && self.chat.quest_encounter.is_some_and(|(quest, boss)| {
                [runtime_rules().opening_battle, runtime_rules().final_battle].contains(&quest)
                    && self.chat.spawned.iter().any(|row| {
                        row.entity_id == boss
                            && [
                                runtime_rules().metatron_s01,
                                runtime_rules().metatron_s03,
                                runtime_rules().metatron_s01_echo,
                            ]
                            .contains(&row.monster_id)
                    })
            });
        let floor = if self.is_metatron_space_stage() {
            previous.min((maximum * 0.01).max(1.))
        } else if metatron_active {
            previous.min(1.)
        } else {
            0.
        };
        let current = (previous - damage).max(floor);
        if current == previous {
            return None;
        }
        if sequence != 0 {
            if self.avatar_hit_sequences.len() == 128 {
                self.avatar_hit_sequences.pop_front();
            }
            self.avatar_hit_sequences.push_back(key);
        }
        self.avatar_hp.insert(avatar, current);
        Some((current, maximum))
    }

    pub fn avatar_is_defeated(&self, avatar: u32) -> bool {
        self.avatar_hp.get(&avatar).is_some_and(|hp| *hp <= 0.)
    }

    pub fn add_avatar_bond(
        &mut self,
        avatar: u32,
        source: u32,
        amount: f64,
        maximum_hp: f64,
        now: astralia_combat::time::CombatTime,
    ) -> Result<Option<Event>, astralia_combat::core::CombatError> {
        use astralia_combat::{bond_of_life::BondSource, core::*, time::CombatTime};
        if !self.roster.team.contains(&avatar) || self.avatar_is_defeated(avatar) {
            return Ok(None);
        }
        let bond = self.avatar_bonds.entry(avatar).or_default();
        bond.expire(now);
        let cap = CombatFloat::new(maximum_hp * 2.)?;
        if bond.amount()? >= cap.get() {
            return Ok(None);
        }
        let expires = Some(CombatTime(now.0.saturating_add(600_000_000)));
        let gained = bond.gain(
            BondSource {
                source: EntityId(u64::from(source)),
                amount: CombatFloat::new(amount)?,
                expires,
            },
            cap,
        )?;
        if gained == 0. {
            return Ok(None);
        }
        for source in &mut bond.sources {
            source.expires = expires;
        }
        Ok(Some(Event::AvatarBondChanged {
            avatar_id: avatar,
            current: bond.amount()? as f32,
        }))
    }

    pub fn observe_arlecchino_directive(&mut self, target: u32, ratio: f64) {
        use astralia_combat::character::arlecchino as a;
        let Some(&cast) = self.skill_casts.get(&(self.entity_id, a::skill_elemental())) else {
            return;
        };
        if self.roster.selected != a::avatar_id() {
            return;
        }
        self.arlecchino_directives
            .retain(|id, (at, _)| *at == cast && self.chat.spawned.iter().any(|monster| monster.entity_id == *id));
        if self.chat.spawned.iter().any(|monster| monster.entity_id == target) {
            self.arlecchino_directives.insert(target, (cast, ratio));
        }
    }

    pub fn absorb_arlecchino_directive(
        &mut self,
        target: u32,
        ratio: f64,
        maximum_hp: f64,
        now: std::time::Instant,
        clock: astralia_combat::time::CombatTime,
    ) -> Result<Option<Event>, astralia_combat::core::CombatError> {
        use astralia_combat::{character::arlecchino as a, core::CombatFloat};
        let Some(&cast) = self.skill_casts.get(&(self.entity_id, a::skill_elemental())) else {
            return Ok(None);
        };
        if self.roster.selected != a::avatar_id()
            || self.avatar_is_defeated(a::avatar_id())
            || self.spawned_monster_level(target).is_none()
            || !self.chat.spawned.iter().any(|monster| monster.entity_id == target)
            || now.saturating_duration_since(cast).as_secs_f64() >= a::absorb_window_secs()
            || self.arlecchino_directives.get(&target) != Some(&(cast, ratio))
            || !maximum_hp.is_finite()
            || maximum_hp <= 0.
        {
            return Ok(None);
        }
        let state = self
            .arlecchino_absorption
            .get_or_insert_with(|| (cast, a::DirectiveAbsorptionBudget::open(clock), Default::default()));
        if state.0 != cast {
            *state = (cast, a::DirectiveAbsorptionBudget::open(clock), Default::default());
        }
        if state.1.remaining_ratio() == 0. || !state.2.insert(target) {
            return Ok(None);
        }
        let amount = state.1.grant_amount(ratio, CombatFloat::new(maximum_hp)?)?;
        self.arlecchino_directives.remove(&target);
        self.add_avatar_bond(a::avatar_id(), target, amount.get(), maximum_hp, clock)
    }

    pub fn expire_avatar_bonds(&mut self, now: astralia_combat::time::CombatTime, out: &mut Vec<Event>) {
        self.avatar_bonds.retain(|&avatar_id, bond| {
            let before = bond.sources.len();
            bond.expire(now);
            if bond.sources.len() != before
                && let Ok(current) = bond.amount()
            {
                out.push(Event::AvatarBondChanged {
                    avatar_id,
                    current: current as f32,
                });
            }
            !bond.sources.is_empty()
        });
    }

    pub fn avatar_bond_amounts(&self) -> std::collections::HashMap<u32, f32> {
        self.avatar_bonds
            .iter()
            .filter_map(|(&avatar, bond)| {
                let current = bond.amount().ok()? as f32;
                (current > 0.).then_some((avatar, current))
            })
            .collect()
    }

    pub fn apply_metatron_death_hp(
        &mut self,
        avatar: u32,
        maximum: f32,
        effect: MetatronDeathHpEffect,
    ) -> Option<Event> {
        if !self.roster.team.contains(&avatar) || !maximum.is_finite() || maximum < 1. {
            return None;
        }
        let previous = self.avatar_hp.get(&avatar).copied().unwrap_or(maximum);
        let current = match effect {
            MetatronDeathHpEffect::Hit(ratio) if previous > 0. => (previous.min(maximum) * (1. - ratio)).max(1.),
            MetatronDeathHpEffect::Hit(_) => return None,
            MetatronDeathHpEffect::Heal => maximum,
        };
        self.avatar_hp.insert(avatar, current);
        Some(Event::AvatarHpChanged {
            avatar_id: avatar,
            current,
            maximum,
        })
    }

    pub fn apply_regional_cold(&mut self, avatar: u32, maximum: f32, flat: f32, ratio: f32) -> Option<Event> {
        if !self.roster.team.contains(&avatar)
            || !maximum.is_finite()
            || maximum <= 0.
            || !(0.0..=1.0).contains(&ratio)
            || !flat.is_finite()
            || flat < 0.
        {
            return None;
        }
        let previous = self.avatar_hp.get(&avatar).copied().unwrap_or(maximum).min(maximum);
        let current = (previous - flat - maximum * ratio).max(0.);
        if current >= previous {
            return None;
        }
        self.avatar_hp.insert(avatar, current);
        Some(Event::AvatarHpChanged {
            avatar_id: avatar,
            current,
            maximum,
        })
    }

    pub fn revive_party_member(&mut self, avatar: u32, maximum: f32, ratio: f32) -> Option<Event> {
        if !self.roster.team.contains(&avatar)
            || !self.avatar_is_defeated(avatar)
            || !maximum.is_finite()
            || maximum <= 0.
            || !(ratio > 0. && ratio <= 1.)
        {
            return None;
        }
        let current = maximum * ratio;
        self.avatar_bonds.remove(&avatar);
        self.avatar_hp.insert(avatar, current);
        Some(Event::AvatarRevived {
            avatar_id: avatar,
            item: None,
            current,
            maximum,
        })
    }

    pub fn recover_avatar_hp(&mut self, avatar: u32, maximum: f32, revive: bool) -> Option<f32> {
        let previous = self.avatar_hp.get(&avatar).copied().unwrap_or(maximum);
        if !maximum.is_finite() || maximum <= 0. || !previous.is_finite() || previous >= maximum {
            return None;
        }
        if previous <= 0. {
            if !revive {
                return None;
            }
            self.revive_party_member(avatar, maximum, 1.)?;
            return Some(0.);
        }
        self.avatar_hp.insert(avatar, maximum);
        Some(previous)
    }

    pub fn party_revive_ready(&self, source: u32, now: std::time::Instant) -> bool {
        let timers = &self.revive_ready;
        timers.get(&source).is_none_or(|until| now >= *until)
    }

    pub fn start_party_revive_cooldown(
        &mut self,
        source: u32,
        now: std::time::Instant,
        cooldown: std::time::Duration,
    ) {
        let timers = &mut self.revive_ready;
        timers.insert(source, now + cooldown);
    }

    pub fn avatar_hp_cost(
        &mut self,
        avatar: u32,
        skill: u32,
        maximum: f32,
        ratio: f32,
        now: std::time::Instant,
        window: std::time::Duration,
    ) -> Option<(f32, f32)> {
        if !maximum.is_finite() || maximum <= 0. || !(0.0..=1.0).contains(&ratio) || ratio <= 0. {
            return None;
        }
        if self
            .avatar_hp_at
            .get(&(avatar, skill))
            .is_some_and(|at| now < *at + window)
        {
            return None;
        }
        let previous = self.avatar_hp.get(&avatar).copied().unwrap_or(maximum);
        let current = (previous - maximum * ratio).max(1.0).min(maximum);
        if current >= previous {
            return None;
        }
        self.avatar_hp.insert(avatar, current);
        self.avatar_hp_at.insert((avatar, skill), now);
        Some((current, maximum))
    }
    pub fn avatar_hp_heal(
        &mut self,
        avatar: u32,
        skill: u32,
        maximum: f32,
        ratio: f32,
        now: std::time::Instant,
        window: std::time::Duration,
    ) -> Option<(f32, f32)> {
        if !maximum.is_finite() || maximum <= 0. || !(0.0..=1.0).contains(&ratio) || ratio <= 0. {
            return None;
        }
        if self
            .avatar_hp_at
            .get(&(avatar, skill))
            .is_some_and(|at| now < *at + window)
        {
            return None;
        }
        let previous = self.avatar_hp.get(&avatar).copied().unwrap_or(maximum);
        if previous <= 0. || previous >= maximum {
            return None;
        }
        let current = (previous + maximum * ratio).min(maximum);
        if current <= previous {
            return None;
        }
        self.avatar_hp.insert(avatar, current);
        self.avatar_hp_at.insert((avatar, skill), now);
        Some((current, maximum))
    }
    pub fn note_skill_cast(&mut self, entity: u32, skill: u32, now: std::time::Instant) {
        if entity == 0 || skill == 0 {
            return;
        }
        if !self.skill_casts.contains_key(&(entity, skill)) && self.skill_casts.len() >= 128 {
            return;
        }
        self.skill_casts.insert((entity, skill), now);
        use astralia_combat::character::odette;
        if [
            odette::skill_elemental(),
            odette::skill_burst(),
            odette::sub_skill_coda(),
        ]
        .contains(&skill)
        {
            self.pending_restores.retain(|pending| pending.entity != entity);
        }
    }
    fn switch_window(avatar: u32) -> Option<(u32, std::time::Duration, &'static str, Option<&'static str>)> {
        use astralia_combat::character::odette;
        match avatar {
            _ if avatar == odette::avatar_id() => Some((
                odette::skill_elemental(),
                std::time::Duration::from_secs_f64(odette::coda_window_secs()),
                odette::ability_elemental_art(),
                None,
            )),
            _ => None,
        }
    }
    pub fn schedule_window_restore(&mut self, entity: u32, avatar: u32, now: std::time::Instant) -> bool {
        if avatar == astralia_core::profile::current().ornament.avatar {
            let Some(cast) = self.skill_casts.get(&(entity, runtime_rules().ornament_skill)).copied() else {
                return false;
            };
            let expires = cast
                + std::time::Duration::from_secs(
                    astralia_protocol::resource::catalogs::skill_windows::mitya_window_seconds(),
                );
            if now >= expires {
                return false;
            }
            let mode_key = astralia_protocol::resource::ability_hash("_ABILITY_Mitya_Partner_Mode");
            let mode = self
                .avatar_globals
                .get(&(entity, mode_key))
                .copied()
                .filter(|v| matches!(*v, 1.0 | 2.0))
                .map(|v| v as u8)
                .or_else(|| {
                    self.mitya_window_restore
                        .as_ref()
                        .filter(|w| w.entity == entity && w.expires == expires)
                        .map(|w| w.mode)
                });
            let Some(mode) = mode else {
                return false;
            };
            self.mitya_window_restore = Some(MityaWindowRestore {
                deadline: now + std::time::Duration::from_millis(200),
                expires,
                entity,
                mode,
                restored: false,
                reinitialized: false,
            });
            return true;
        }
        let Some((anchor, window, anchor_ability_name, mode_key)) = Self::switch_window(avatar) else {
            return false;
        };
        use astralia_combat::character::odette;
        let Some(cast) = [anchor, odette::skill_burst()]
            .into_iter()
            .filter_map(|skill| self.skill_casts.get(&(entity, skill)).copied())
            .max()
        else {
            return false;
        };
        let expires = cast + window;
        let deadline = now + MIRROR_RESTORE_DELAY;
        if deadline >= expires
            || self
                .skill_casts
                .get(&(entity, odette::sub_skill_coda()))
                .is_some_and(|used| *used >= cast)
        {
            return false;
        }
        let anchor_hash = astralia_protocol::resource::ability_hash(anchor_ability_name);
        let anchor_ability = self
            .avatar_abilities
            .iter()
            .find(|((owner, _), name)| *owner == entity && **name == anchor_hash)
            .map(|((_, ability), _)| *ability);
        let Some(anchor_ability) = anchor_ability else {
            return false;
        };
        let modifiers: Vec<(u32, u32, i32, Option<u32>)> = self
            .avatar_modifiers
            .iter()
            .filter_map(|((owner, modifier), (ability, local, parent, noted))| {
                (*owner == entity
                    && *ability == anchor_ability
                    && !self.avatar_transient_modifiers.contains(&(*owner, *modifier))
                    && noted
                        .checked_add(std::time::Duration::from_secs(2))
                        .is_some_and(|fresh| fresh >= cast))
                .then_some((*ability, *modifier, *local, *parent))
            })
            .collect();
        if modifiers.is_empty() {
            return false;
        }
        let mut globals = Vec::new();
        if let Some(mode_name) = mode_key {
            let key = astralia_protocol::resource::ability_hash(mode_name);
            let Some(value) = self.avatar_globals.get(&(entity, key)) else {
                return false;
            };
            globals.push((key, *value));
        }
        self.pending_restores.retain(|pending| pending.entity != entity);
        self.pending_restores.push(PendingMirrorRestore {
            deadline,
            expires,
            entity,
            globals,
            modifiers,
        });
        true
    }
    pub fn drain_mirror_restores(&mut self, now: std::time::Instant, active: u32, out: &mut Vec<Event>) {
        if let Some(mut window) = self.mitya_window_restore.take() {
            let anchor = astralia_protocol::resource::ability_hash("Avatar_Mitya_ElementalArt");
            let ability = self
                .avatar_abilities
                .iter()
                .find(|((entity, _), hash)| *entity == window.entity && **hash == anchor)
                .map(|((_, id), _)| *id);
            if now >= window.expires {
                if window.restored
                    && let Some(ability) = ability
                {
                    out.push(Event::MiningSkillWindow {
                        entity: window.entity,
                        ability,
                        mode: window.mode,
                        active: false,
                    });
                }
            } else {
                if !window.restored
                    && window.reinitialized
                    && window.entity == active
                    && now >= window.deadline
                    && let Some(ability) = ability
                {
                    out.push(Event::MiningSkillWindow {
                        entity: window.entity,
                        ability,
                        mode: window.mode,
                        active: true,
                    });
                    window.restored = true;
                }
                self.mitya_window_restore = Some(window);
            }
        }
        let mut index = 0;
        while index < self.pending_restores.len() {
            if self.pending_restores[index].deadline > now {
                index += 1;
                continue;
            }
            let pending = self.pending_restores.remove(index);
            if pending.entity != active || now >= pending.expires {
                continue;
            }
            let live_modifiers = self.avatar_mirror_modifiers(pending.entity);
            let modifiers: Vec<(u32, u32, i32, Option<u32>)> = pending
                .modifiers
                .into_iter()
                .filter(|entry| live_modifiers.contains(entry))
                .collect();
            if modifiers.is_empty() {
                continue;
            }
            let live_globals = self.avatar_mirror_globals(pending.entity);
            let globals: Vec<(u32, f32)> = pending
                .globals
                .into_iter()
                .filter(|entry| live_globals.contains(entry))
                .collect();
            out.push(Event::AvatarMirrorRestored {
                entity: pending.entity,
                globals,
                modifiers,
            });
        }
    }
    pub fn report_voxel_position(&mut self, entity: u32, axis: u8, value: f32) {
        if axis > 2 || !value.is_finite() || value.abs() > MAX_TRANSFORM_COMPONENT {
            return;
        }
        let Some(node) = self
            .ore_nodes
            .iter()
            .find(|n| n.entity_id == entity && n.gadget_id == runtime_rules().ice_node)
        else {
            return;
        };
        let position = self.voxel_positions.entry(entity).or_insert(node.position);
        match axis {
            0 => position.x = value,
            1 => position.y = value,
            _ => position.z = value,
        }
    }
    pub fn native_voxel_excavated(&mut self, entity: u32, cells: &[u32], initial: u32, out: &mut Vec<Event>) {
        if initial != 12 || cells.is_empty() || cells.len() > 12 || cells.iter().any(|c| !(1..=12).contains(c)) {
            return;
        }
        let Some(node) = self
            .ore_nodes
            .iter()
            .find(|n| n.entity_id == entity && n.gadget_id == runtime_rules().ice_node)
            .copied()
        else {
            return;
        };
        let old = self.voxel_progress.get(&entity).copied().unwrap_or_default();
        let mask = cells.iter().fold(old, |m, c| m | (1u16 << (c - 1)));
        if mask == old {
            return;
        }
        let required = 1;
        if self.ore_drops.len() + required > astralia_core::domain::MAX_WORLD_ORE_DROPS
            || self.chat.next_entity.checked_add(required as u32).is_none()
        {
            return;
        }
        self.voxel_progress.insert(entity, mask);
        use astralia_protocol::resource::ores as definitions;
        use rand::Rng;
        let rewards = definitions::VOXEL_EQUAL_REWARDS;
        let (item, gadget) = rewards[rand::rng().random_range(0..rewards.len())];
        let at = self.voxel_positions.get(&entity).copied().unwrap_or(node.position);
        let drop = astralia_core::domain::OreDrop {
            voxel: true,
            entity: self.chat.next_entity,
            gadget,
            item,
            position: at,
        };
        self.chat.next_entity += 1;
        self.ore_drops.push(drop);
        out.push(Event::OreDropped { drop });
        if mask.count_ones() == initial {
            self.voxel_destroy_at.insert(
                entity,
                std::time::Instant::now() + std::time::Duration::from_millis(definitions::VOXEL_DESTROY_DELAY_MS),
            );
        }
    }
    pub fn tick_mitya_mode(&mut self, now: std::time::Instant, out: &mut Vec<Event>) {
        let finished: Vec<_> = self
            .voxel_destroy_at
            .iter()
            .filter_map(|(&entity, &deadline)| (now >= deadline).then_some(entity))
            .collect();
        for entity in finished {
            if let Some(event) = self.destroy_ore(entity) {
                out.push(event);
            }
            self.voxel_destroy_at.remove(&entity);
        }
        if self.mining_core.as_ref().is_some_and(|core| now >= core.expires)
            || !self
                .roster
                .team
                .contains(&astralia_core::profile::current().ornament.avatar)
        {
            self.stop_mitya_core();
        }
        self.flush_mitya_stop(out);
        if let Some(core) = self.mining_core.as_mut().filter(|core| now >= core.ready_at) {
            core.follow_modifiers.clear();
        }
    }
    pub fn native_ore_durability(&mut self, entity: u32, remaining: f32) -> Option<Event> {
        if !remaining.is_finite() || remaining < 0.0 {
            return None;
        }
        let node = self.ore_nodes.iter_mut().find(|ore| ore.entity_id == entity)?;
        let definition = astralia_protocol::resource::ores::get(node.gadget_id)?;
        if definition.voxel || remaining > node.durability {
            return None;
        }
        node.durability = remaining;
        if remaining == 0.0 {
            self.destroy_ore(entity)
        } else {
            None
        }
    }
    pub fn destroy_ore(&mut self, entity: u32) -> Option<Event> {
        let index = self.ore_nodes.iter().position(|ore| ore.entity_id == entity)?;
        self.destroy_ore_with_drop(index, None)
    }
    fn destroy_ore_with_drop(&mut self, index: usize, override_drop: Option<(u32, u32)>) -> Option<Event> {
        let node = self.ore_nodes.remove(index);
        self.voxel_progress.remove(&node.entity_id);
        self.voxel_destroy_at.remove(&node.entity_id);
        self.voxel_positions.remove(&node.entity_id);
        let entity = node.entity_id;
        let drop = override_drop
            .or_else(|| {
                runtime_rules()
                    .ores
                    .iter()
                    .find(|row| row.0 == node.gadget_id)
                    .map(|row| row.1)
            })
            .and_then(|(item, gadget)| {
                if self.ore_drops.len() >= astralia_core::domain::MAX_WORLD_ORE_DROPS {
                    return None;
                }
                let entity = self.chat.next_entity;
                self.chat.next_entity = entity.checked_add(1)?;
                let drop = astralia_core::domain::OreDrop {
                    voxel: astralia_protocol::resource::ores::get(node.gadget_id).is_some_and(|ore| ore.voxel),
                    entity,
                    gadget,
                    item,
                    position: Vec3 {
                        y: node.position.y + 0.5,
                        ..node.position
                    },
                };
                self.ore_drops.push(drop);
                Some(drop)
            });
        if let Some(handle) = self.entities.handle_by_id(entity) {
            self.entities.remove(handle);
        }
        Some(Event::OreDestroyed { entity, drop })
    }

    pub fn ore_shield_removed(&mut self, entity: u32) -> Option<Event> {
        let node = self.ore_nodes.iter().find(|node| node.entity_id == entity)?;
        if astralia_protocol::resource::ores::get(node.gadget_id)?.voxel {
            return None;
        }
        self.destroy_ore(entity)
    }
    pub fn pick_ore(&mut self, entity: u32, gadget: u32) -> Event {
        let fail = || Event::OrePicked {
            entity,
            gadget,
            item: 0,
            count: 0,
            retcode: -1,
        };
        let Some(index) = self
            .ore_drops
            .iter()
            .position(|drop| drop.entity == entity && drop.gadget == gadget)
        else {
            return fail();
        };
        let drop = self.ore_drops[index];
        let Some(position) = self.position() else {
            return fail();
        };
        let distance = (position.x - drop.position.x).powi(2)
            + (position.y - drop.position.y).powi(2)
            + (position.z - drop.position.z).powi(2);
        if distance > 100.0 {
            return fail();
        }
        let Some(epoch) = self.mutation_epoch.checked_add(1) else {
            return fail();
        };
        let Some(slot) = astralia_protocol::resource::ores::MATERIAL_IDS
            .iter()
            .position(|id| *id == drop.item)
        else {
            return fail();
        };
        let Some(count) = self.roster.ore_materials[slot]
            .checked_add(1)
            .filter(|count| *count <= if slot == 4 { 9999 } else { 99999 })
        else {
            return fail();
        };
        self.roster.ore_materials[slot] = count;
        self.mutation_epoch = epoch;
        self.ore_drops.remove(index);
        Event::OrePicked {
            entity,
            gadget,
            item: drop.item,
            count,
            retcode: 0,
        }
    }
    fn remove_ore_nodes(&mut self) {
        self.voxel_progress.clear();
        self.voxel_destroy_at.clear();
        self.voxel_positions.clear();
        self.ice_pickaxe = false;
        self.ice_pickaxe_entity = None;
        self.ore_drops.clear();
        self.stop_mitya_core();
        for gadget in &self.ore_nodes {
            if let Some(handle) = self.entities.handle_by_id(gadget.entity_id) {
                self.entities.remove(handle);
            }
        }
        self.ore_nodes.clear();
    }
    pub fn set_tps_loadout(&mut self, avatar: u32, items: &[u32]) {
        if let Some(saved) = self.tps_scene.return_roster.as_mut() {
            Self::apply_tps_loadout(saved, avatar, items);
        }
        self.set_tps_trial_loadout(avatar, items);
    }
    pub(crate) fn set_tps_trial_loadout(&mut self, avatar: u32, items: &[u32]) {
        Self::apply_tps_loadout(&mut self.roster, avatar, items);
        self.mutation_epoch = self.mutation_epoch.saturating_add(1);
    }
    fn apply_tps_loadout(roster: &mut astralia_core::domain::RosterPolicy, avatar: u32, items: &[u32]) {
        let mut equipment = roster.equipment.to_vec();
        equipment.retain(|e| {
            (e.avatar != avatar || !(100..103).contains(&e.slot))
                && (!(100..103).contains(&e.slot) || !items.contains(&e.item))
        });
        equipment.extend(
            items
                .iter()
                .enumerate()
                .map(|(i, item)| astralia_core::domain::EquippedItem {
                    avatar,
                    slot: 100 + i as u32,
                    item: *item,
                }),
        );
        roster.equipment = equipment.into();
    }
    pub fn set_graeae_slot(&mut self, material: u32, detach: bool, tags: Vec<i32>) -> Event {
        let glasses = astralia_protocol::resource::snezhnaya_content::range().map(|r| r.glasses);

        let owned = self
            .roster
            .materials
            .iter()
            .any(|&(id, count)| Some(id) == glasses && count > 0);
        let valid = (Some(material) == glasses || detach && material == 0)
            && tags.iter().all(|tag| matches!(tag, 0 | 1))
            && (detach || owned);
        let retcode = if !valid {
            1
        } else if self.roster.glasses_equipped == !detach {
            0
        } else if let Some(epoch) = self.mutation_epoch.checked_add(1) {
            self.roster.glasses_equipped = !detach;
            self.mutation_epoch = epoch;
            0
        } else {
            1
        };
        Event::WidgetSlotChanged {
            material,
            detach,
            tags,
            retcode,
        }
    }
    fn material_storage(id: u32) -> Option<(Option<usize>, u32)> {
        let stack_limits = astralia_protocol::resource::items::stack_limits();
        let index = stack_limits.binary_search_by_key(&id, |(item, _)| *item).ok()?;
        let configured = stack_limits[index].1;
        let ore_slot = astralia_protocol::resource::ores::MATERIAL_IDS
            .iter()
            .position(|ore| *ore == id);
        let limit = if let Some(slot) = ore_slot {
            let storage_limit = if slot == 4 { 9999 } else { 99999 };
            if configured == 0 {
                storage_limit
            } else {
                configured.min(storage_limit)
            }
        } else if configured == 0 {
            u32::MAX
        } else {
            configured
        };
        Some((ore_slot, limit))
    }

    pub fn exchange_materials(
        &mut self,
        inputs: &[(u32, u32)],
        output: (u32, u32),
    ) -> Result<(), astralia_core::domain::MaterialExchangeError> {
        use astralia_core::domain::MaterialExchangeError as Error;

        let mut roster = self.roster.clone();
        let mut items: std::collections::BTreeMap<_, _> = roster.materials.iter().copied().collect();
        for &(id, cost) in inputs {
            let (slot, _) = Self::material_storage(id).ok_or(Error::InvalidItem)?;
            let balance = if let Some(slot) = slot {
                &mut roster.ore_materials[slot]
            } else {
                items.entry(id).or_default()
            };
            *balance = balance.checked_sub(cost).ok_or(Error::Insufficient(id))?;
        }
        let (id, count) = output;
        let (slot, limit) = Self::material_storage(id).ok_or(Error::InvalidItem)?;
        let balance = if let Some(slot) = slot {
            &mut roster.ore_materials[slot]
        } else {
            items.entry(id).or_default()
        };
        *balance = balance
            .checked_add(count)
            .filter(|&n| n <= limit)
            .ok_or(Error::Capacity)?;
        items.retain(|_, count| *count > 0);
        roster.materials = items.into_iter().collect::<Vec<_>>().into();
        if !roster.valid() {
            return Err(Error::Capacity);
        }
        let epoch = self.mutation_epoch.checked_add(1).ok_or(Error::Capacity)?;
        self.roster = roster;
        self.mutation_epoch = epoch;
        Ok(())
    }

    fn grant_material(&mut self, id: u32, count: u32) -> Result<u32, &'static str> {
        let (ore_slot, limit) = Self::material_storage(id).ok_or("")?;
        let mut proposed = self.roster.clone();
        let mut items: std::collections::BTreeMap<u32, u32> = proposed.materials.iter().copied().collect();
        let old = ore_slot.map_or_else(
            || items.get(&id).copied().unwrap_or(0),
            |slot| proposed.ore_materials[slot],
        );
        let added = count.min(limit.saturating_sub(old));
        if added == 0 {
            return Ok(0);
        }
        if let Some(slot) = ore_slot {
            proposed.ore_materials[slot] = old + added;
            items.remove(&id);
        } else {
            items.insert(id, old + added);
        }
        proposed.materials = items.into_iter().collect::<Vec<_>>().into();
        if !proposed.valid() {
            return Err("");
        }
        let epoch = self.mutation_epoch.checked_add(1).ok_or("")?;
        self.roster = proposed;
        self.mutation_epoch = epoch;
        Ok(added)
    }

    fn grant_weapons(
        &mut self,
        id: Option<u32>,
        maximum: bool,
        refinement: u8,
        count: u16,
        level: Option<u16>,
    ) -> Result<usize, &'static str> {
        use astralia_core::domain::{MAX_GRANTED_WEAPONS, WeaponInstance};
        let catalog = self.chat.weapons.as_ref().ok_or("")?;
        if count == 0 || count > 100 {
            return Err("");
        }
        if id.is_some_and(|id| catalog.get(id).is_none()) {
            return Err("");
        }
        let rows: Vec<_> = catalog
            .rows
            .as_slice()
            .iter()
            .filter(|r| id.is_none_or(|id| id == r.id))
            .collect();
        if rows
            .iter()
            .any(|r| !maximum && (refinement == 0 || refinement > r.max_refinement))
        {
            return Err("");
        }
        if level.is_some_and(|lv| lv == 0 || rows.iter().any(|r| u32::from(lv) > r.level)) {
            return Err("");
        }
        let mut items = self.roster.weapons.to_vec();
        let mut serial = items.last().map_or(0, |w| w.serial);
        let mut changed = 0;
        for row in rows {
            let r = if maximum { row.max_refinement } else { refinement };
            if id.is_none() {
                let mut found = false;
                for item in items.iter_mut().filter(|w| w.id == row.id) {
                    item.refinement = r;
                    item.maximum |= maximum;
                    if maximum {
                        item.level = 0;
                    }
                    found = true;
                    changed += 1;
                }
                if found {
                    continue;
                }
            }
            for _ in 0..if id.is_none() { 1 } else { count } {
                if items.len() >= MAX_GRANTED_WEAPONS {
                    return Err("");
                }
                serial = serial.checked_add(1).filter(|s| *s < 0x8000_0000).ok_or("")?;
                items.push(WeaponInstance {
                    level: level.unwrap_or(0),
                    serial,
                    id: row.id,
                    refinement: r,
                    maximum,
                });
                changed += 1;
            }
        }
        let epoch = self.mutation_epoch.checked_add(1).ok_or("")?;
        self.roster.weapons = items.into();
        self.mutation_epoch = epoch;
        Ok(changed)
    }
    pub fn unequip_item(&mut self, avatar: u32, slot: u32) -> bool {
        if !(1..=6).contains(&slot) {
            return false;
        }
        let Some(epoch) = self.mutation_epoch.checked_add(1) else {
            return false;
        };
        let mut equipment = self.roster.equipment.to_vec();
        equipment.retain(|entry| entry.avatar != avatar || entry.slot != slot);
        if slot == 6 {
            equipment.push(astralia_core::domain::EquippedItem { avatar, slot, item: 0 });
        }
        let mut policy = self.roster.clone();
        policy.equipment = equipment.into();
        if !policy.valid() {
            return false;
        }
        self.roster = policy;
        self.mutation_epoch = epoch;
        true
    }

    pub fn equip_item(
        &mut self,
        avatar: u32,
        slot: u32,
        item: u32,
        default_weapon: u32,
        initial_avatar: u32,
    ) -> Option<Vec<u32>> {
        let epoch = self.mutation_epoch.checked_add(1)?;
        let mut equipment = self.roster.equipment.to_vec();
        let starter_holder = if slot == 6 && !self.roster.weapons_cleared && item & 0xe000_0000 == 0 {
            let owner = if item == 2 {
                initial_avatar
            } else {
                item.saturating_sub(1) / 2
            };
            (self.roster.owns_avatar(owner, initial_avatar)
                && !equipment.iter().any(|e| e.avatar == owner && e.slot == slot))
            .then_some(owner)
        } else {
            None
        };
        let previous = if slot == 6 {
            self.roster.equipped_weapon_item(avatar, default_weapon)
        } else {
            equipment
                .iter()
                .find(|e| e.avatar == avatar && e.slot == slot)
                .map_or(0, |e| e.item)
        };
        let affected = Self::swap_equipment(&mut equipment, avatar, slot, item, previous, starter_holder);
        let mut policy = self.roster.clone();
        policy.equipment = equipment.into();
        if !policy.valid() {
            return None;
        }
        self.roster = policy;
        self.mutation_epoch = epoch;
        Some(affected)
    }

    fn swap_equipment(
        equipment: &mut Vec<astralia_core::domain::EquippedItem>,
        avatar: u32,
        slot: u32,
        item: u32,
        previous: u32,
        implicit_holder: Option<u32>,
    ) -> Vec<u32> {
        use astralia_core::domain::EquippedItem;
        let source = equipment
            .iter()
            .find(|e| e.item == item)
            .map(|e| e.avatar)
            .or(implicit_holder);
        equipment.retain(|e| !(e.avatar == avatar && e.slot == slot) && e.item != item);
        let mut affected = vec![avatar];
        if let Some(owner) = source.filter(|owner| *owner != avatar) {
            affected.push(owner);
            if previous != 0 || slot == 6 {
                equipment.push(EquippedItem {
                    avatar: owner,
                    slot,
                    item: previous,
                });
            }
        }
        equipment.push(EquippedItem { avatar, slot, item });
        affected
    }

    pub fn plan_artifact_equipment(
        &self,
        avatar: u32,
        items: &[(u32, u32)],
    ) -> Option<(astralia_core::domain::RosterPolicy, Vec<(u32, u32)>)> {
        let mut equipment = self.roster.equipment.to_vec();
        let mut slots = std::collections::BTreeSet::new();
        let mut changes = Vec::new();
        for &(slot, item) in items {
            if !(1..=5).contains(&slot) || item == 0 || !slots.insert(slot) {
                return None;
            }
            let previous = equipment
                .iter()
                .find(|e| e.avatar == avatar && e.slot == slot)
                .map_or(0, |e| e.item);
            if previous == item {
                continue;
            }
            changes.extend(
                Self::swap_equipment(&mut equipment, avatar, slot, item, previous, None)
                    .into_iter()
                    .map(|affected| (affected, slot)),
            );
        }
        let mut policy = self.roster.clone();
        policy.equipment = equipment.into();
        policy.valid().then_some((policy, changes))
    }

    pub fn equip_artifacts(&mut self, avatar: u32, items: &[(u32, u32)]) -> Option<Vec<(u32, u32)>> {
        let (policy, changes) = self.plan_artifact_equipment(avatar, items)?;
        if changes.is_empty() {
            return Some(changes);
        }
        let epoch = self.mutation_epoch.checked_add(1)?;
        self.roster = policy;
        self.mutation_epoch = epoch;
        Some(changes)
    }
    pub fn presentation_snapshot(&self) -> Option<PlayerSnapshot> {
        let mut roster = self.roster.clone();
        roster.timed_challenge_teams = self.stygian.state.teams;
        roster.timed_challenge_best_times = self.stygian.state.best_times;
        Some(PlayerSnapshot {
            roster,
            player: self.player,
            revision: self.revision,
            scene_id: self.scene_id,
            position: self.entities.position(self.avatar)?,
            rotation: self.entities.rotation(self.avatar)?,
        })
    }
    pub fn set_traveler_element(&mut self, element: astralia_core::domain::ProtagonistElement) -> bool {
        if self.mirror_locked() {
            return false;
        }
        let selected = if self.roster.selected == 0 {
            self.roster.team[0]
        } else {
            self.roster.selected
        };
        let supported = self
            .chat
            .avatar_catalog
            .as_deref()
            .or_else(|| astralia_protocol::resource::catalogs::cached_avatars().map(|c| c.as_ref()))
            .and_then(|catalog| catalog.get(selected))
            .is_some_and(|row| row.variant_for_element(element.resource_key()).is_some());
        if !supported || self.avatar_is_defeated(selected) {
            return false;
        }
        if self.roster.protagonist_element == Some(element) {
            return true;
        }
        let Some(epoch) = self.mutation_epoch.checked_add(1) else {
            return false;
        };
        let mut proposed = self.roster.clone();
        proposed.protagonist_element = Some(element);
        if !proposed.valid() {
            return false;
        }
        self.roster = proposed;
        self.mutation_epoch = epoch;
        self.clear_avatar_animation_protection(self.entity_id);
        true
    }

    pub fn snapshot(&self) -> Option<PlayerSnapshot> {
        let mut snapshot = self.presentation_snapshot()?;
        if let Some(saved) = &self.mirror_return {
            saved.restore(&mut snapshot.roster);
            let origin = saved.origin();
            snapshot.scene_id = origin.scene;
            snapshot.position = origin.position;
            snapshot.rotation = origin.rotation;
        }
        if let Some(saved) = &self.training_roster {
            saved.restore(&mut snapshot.roster);
            snapshot.scene_id = saved.scene;
            snapshot.position = saved.position;
            snapshot.rotation = saved.rotation;
        }
        if let Some(roster) = &self.tps_scene.return_roster {
            let progress = (
                snapshot.roster.timed_challenge_completed,
                snapshot.roster.timed_challenge_best_times,
                snapshot.roster.timed_challenge_teams,
            );
            snapshot.roster = roster.clone();
            (
                snapshot.roster.timed_challenge_completed,
                snapshot.roster.timed_challenge_best_times,
                snapshot.roster.timed_challenge_teams,
            ) = progress;
            if let Some(destination) = self.tps_scene.return_to {
                snapshot.scene_id = destination.scene;
                snapshot.position = destination.position;
                snapshot.rotation = destination.rotation;
            }
        }
        if let Some((team, selected, _)) = self.stygian.return_team {
            snapshot.roster.team = team;
            snapshot.roster.selected = selected;
            if let Some(destination) = self.stygian.return_to {
                snapshot.scene_id = destination.scene;
                snapshot.position = destination.position;
                snapshot.rotation = destination.rotation;
            }
        }
        snapshot.roster.material_avatar_grants = Default::default();
        Some(snapshot)
    }
    pub fn last_move_sequence(&self) -> Option<u32> {
        self.last_move_seq
    }
    pub fn mutation_epoch(&self) -> u64 {
        self.mutation_epoch
    }
    pub fn live_checkpoint(&self) -> Option<LiveCheckpoint> {
        if self.mutation_epoch == self.saved_epoch {
            return None;
        }
        Some(LiveCheckpoint {
            snapshot: self.snapshot()?,
            mutation_epoch: self.mutation_epoch,
        })
    }
    pub fn acknowledge_checkpoint(&mut self, issued: LiveCheckpoint, committed_revision: u64) -> bool {
        if issued.snapshot.player != self.player
            || issued.snapshot.revision != self.revision
            || self.revision.checked_add(1) != Some(committed_revision)
            || issued.mutation_epoch <= self.saved_epoch
            || issued.mutation_epoch > self.mutation_epoch
        {
            return false;
        }
        self.revision = committed_revision;
        self.saved_epoch = issued.mutation_epoch;
        true
    }
    pub fn validate_movement(&self, command: &Command, previous_sequence: Option<u32>) -> Result<(), MoveError> {
        let Command::Move {
            entity_id,
            position,
            rotation,
            speed,
            motion_state,
            sequence,
            ..
        } = command
        else {
            return Err(MoveError::ForeignEntity);
        };
        if *entity_id != self.entity_id {
            return Err(MoveError::ForeignEntity);
        }
        if !position.within_bounds(MAX_TRANSFORM_COMPONENT)
            || !rotation.within_bounds(MAX_TRANSFORM_COMPONENT)
            || !speed.within_bounds(MAX_TRANSFORM_COMPONENT)
        {
            return Err(MoveError::InvalidCoordinates);
        }
        if self.stygian.state.active
            && matches!(
                self.stygian.phase,
                Some(
                    astralia_core::domain::TimedChallengePhase::Loading
                        | astralia_core::domain::TimedChallengePhase::Countdown
                )
            )
            && !(self.stygian.phase == Some(astralia_core::domain::TimedChallengePhase::Countdown)
                && self.stygian.deadline.is_some_and(|deadline| {
                    deadline.saturating_duration_since(std::time::Instant::now()) <= STYGIAN_EARLY_DASH
                }))
            && (matches!(motion_state, 6 | 33 | 41)
                || (position.x - stygian::PLAYER_SPAWN.x).abs() > 2.
                || (position.z - stygian::PLAYER_SPAWN.z).abs() > 2.)
        {
            return Err(MoveError::InvalidCoordinates);
        }
        if let Some(previous) = previous_sequence {
            let delta = sequence.wrapping_sub(previous);
            if delta == 0 || delta >= 1 << 31 {
                return Err(MoveError::StaleSequence);
            }
        }
        Ok(())
    }
    pub fn apply_movement(&mut self, command: &Command) -> Result<Event, MoveError> {
        self.validate_movement(command, self.last_move_seq)?;
        let Command::Move {
            entity_id,
            position,
            rotation,
            sequence,
            ..
        } = command
        else {
            return Err(MoveError::ForeignEntity);
        };
        let changed = self.entities.position(self.avatar) != Some(*position)
            || self.entities.rotation(self.avatar) != Some(*rotation);
        let next_epoch = if changed {
            self.mutation_epoch.checked_add(1).ok_or(MoveError::MutationExhausted)?
        } else {
            self.mutation_epoch
        };
        if !self.entities.move_to(self.avatar, *position, *rotation) {
            return Err(MoveError::ForeignEntity);
        }
        self.last_move_seq = Some(*sequence);
        if let Command::Move {
            speed, motion_state, ..
        } = command
        {
            self.speed = *speed;
            self.motion_state = *motion_state;
            self.stamina.set_avatar(self.roster.selected);
            let now = std::time::Instant::now();
            self.sync_stamina_party(now);
            self.stamina.motion_at(*motion_state, rotation.x, now);
        }
        self.mutation_epoch = next_epoch;
        Ok(Event::Moved {
            entity_id: *entity_id,
            position: *position,
        })
    }
}
fn distance_squared(a: Vec3, b: Vec3) -> f32 {
    (a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)
}

impl World {
    pub fn select_ornament(&mut self, choices: &[u32]) -> Event {
        let id = choices
            .first()
            .copied()
            .unwrap_or(astralia_core::profile::current().ornament.normal);
        let retcode = if choices.len() > 1 || !astralia_core::profile::current().ornament.contains(id) {
            23302
        } else if id == astralia_core::profile::current().ornament.special
            && !self
                .roster
                .materials
                .iter()
                .any(|(id, n)| *id == astralia_core::profile::current().ornament.item && *n > 0)
        {
            23301
        } else if self.roster.selected_ornament != id {
            if let Some(epoch) = self.mutation_epoch.checked_add(1) {
                self.roster.selected_ornament = id;
                self.mutation_epoch = epoch;
                0
            } else {
                -1
            }
        } else {
            0
        };
        Event::OrnamentSelected {
            retcode,
            ornaments: vec![self.roster.selected_ornament],
        }
    }
}
