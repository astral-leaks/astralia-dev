mod engine {
    use super::*;
    use astralia_protocol::canonical::profile_resources::{
        GcgCardMeta, GcgChooseRule, GcgReactionRule, GcgSkillEffect, GcgTriggeredEffect,
    };
    use rand::seq::IndexedRandom;
    use std::borrow::Cow;

    pub(super) const GCG_PHASE_DIE: i32 = 7;
    pub(super) const GCG_PHASE_DISCOVER: i32 = 12;
    pub(super) const GCG_ACTION_USE_VEHICLE_SKILL: i32 = 31;
    pub(super) const GCG_ACTION_DISCOVER: i32 = 33;
    pub(super) const GCG_ACTION_DISCOVER_REFRESH: i32 = 37;
    pub(super) const GCG_REASON_EFFECT_REVIVE: i32 = 12;
    pub(super) const GCG_REASON_REVIVE_WHEN_DEATH: i32 = 17;
    pub(super) const GCG_REASON_USE_VEHICLE_SKILL: i32 = 21;
    pub(super) const GCG_REASON_DISCOVER: i32 = 22;
    pub(super) const MAX_HAND_SIZE: usize = 10;
    pub(super) const MAX_SUMMONS: usize = 4;
    pub(super) const MAX_SUPPORTS: usize = 4;
    const MAX_TRIGGER_DEPTH: u8 = 4;

    #[allow(dead_code)]
    #[derive(Debug, Clone)]
    pub(super) struct GcgActiveEffectCard {
        pub guid: u32,
        pub card_id: u32,
        pub controller_id: u32,
        pub zone: i32,
        pub owner_char_guid: Option<u32>,
        pub usages: u32,
        pub rounds: u32,
        pub shield_points: u32,
        pub shield_token_id: u32,
        pub has_counter_token: bool,
        pub stacks: u32,
        pub max_stacks: u32,
        pub cards_played_while_active: u32,
        pub trigger_uses_this_round: Vec<u32>,
        pub saved_dice: Vec<i32>,
        pub recorded_card_id: u32,
        pub nightsoul: u32,
        pub triggers: Arc<[GcgTriggeredEffect]>,
        pub skills: Vec<u32>,
    }

    impl GcgActiveEffectCard {
        pub(super) fn trigger_uses(&self, idx: usize) -> u32 {
            self.trigger_uses_this_round.get(idx).copied().unwrap_or(0)
        }

        pub(super) fn inc_trigger_uses(&mut self, idx: usize) {
            if self.trigger_uses_this_round.len() <= idx {
                self.trigger_uses_this_round.resize(idx + 1, 0);
            }
            self.trigger_uses_this_round[idx] = self.trigger_uses_this_round[idx].saturating_add(1);
        }
    }

    #[derive(Debug, Clone)]
    pub(super) struct GcgPreparedSkill {
        pub char_guid: u32,
        pub skill_id: u32,
        pub turns_remaining: u32,
        status_guid: Option<u32>,
    }

    #[derive(Debug, Clone)]
    pub(super) struct GcgPendingDiscover {
        pub discover_id: u32,
        pub source_card_id: u32,
        pub source_skill_id: u32,
        pub source_guid: u32,
        pub target_char_guid: Option<u32>,
        pub pool: Vec<u32>,
        pub count: u32,
        pub mode: String,
        pub candidates: Vec<(u32, u32)>,
        pub new_turn_after: bool,
    }

    #[allow(dead_code)]
    #[derive(Debug, Clone, Default)]
    pub(super) struct GcgReactionOutcome {
        pub damage_bonus: u32,
        pub reaction_skill_id: Option<u32>,
        pub force_switch: bool,
        pub aura_removed: Option<u32>,
        pub aura_added: Option<u32>,
        pub rule: Option<GcgReactionRule>,
        pub shattered_freeze: bool,
    }

    impl GcgDuelSession {
        pub(super) fn opponent_of(controller: u32) -> u32 {
            if controller == PLAYER_CONTROLLER {
                AI_CONTROLLER
            } else {
                PLAYER_CONTROLLER
            }
        }

        pub(super) fn chars_of(&self, controller: u32) -> &[GcgCharState] {
            if controller == PLAYER_CONTROLLER {
                &self.player_chars
            } else {
                &self.ai_chars
            }
        }

        pub(super) fn chars_of_mut(&mut self, controller: u32) -> &mut Vec<GcgCharState> {
            if controller == PLAYER_CONTROLLER {
                &mut self.player_chars
            } else {
                &mut self.ai_chars
            }
        }

        pub(super) fn active_idx_of(&self, controller: u32) -> usize {
            if controller == PLAYER_CONTROLLER {
                self.player_active_idx
            } else {
                self.ai_active_idx
            }
        }

        pub(super) fn set_active_idx(&mut self, controller: u32, idx: usize) {
            if controller == PLAYER_CONTROLLER {
                self.player_active_idx = idx;
            } else {
                self.ai_active_idx = idx;
            }
        }

        pub(super) fn dice_of(&self, controller: u32) -> &[i32] {
            if controller == PLAYER_CONTROLLER {
                &self.player_dice
            } else {
                &self.ai_dice
            }
        }

        pub(super) fn dice_of_mut(&mut self, controller: u32) -> &mut Vec<i32> {
            if controller == PLAYER_CONTROLLER {
                &mut self.player_dice
            } else {
                &mut self.ai_dice
            }
        }

        pub(super) fn hand_of(&self, controller: u32) -> &[u32] {
            if controller == PLAYER_CONTROLLER {
                &self.player_hand
            } else {
                &self.opponent_hand
            }
        }

        pub(super) fn hand_of_mut(&mut self, controller: u32) -> &mut Vec<u32> {
            if controller == PLAYER_CONTROLLER {
                &mut self.player_hand
            } else {
                &mut self.opponent_hand
            }
        }

        pub(super) fn draw_pile_mut(&mut self, controller: u32) -> &mut Vec<u32> {
            if controller == PLAYER_CONTROLLER {
                &mut self.player_draw_pile
            } else {
                &mut self.opponent_draw_pile
            }
        }

        pub(super) fn life_token_id(&self) -> u32 {
            if self.token_ids.life != 0 {
                self.token_ids.life
            } else {
                8
            }
        }

        pub(super) fn round_token_id(&self) -> u32 {
            if self.token_ids.round_count != 0 {
                self.token_ids.round_count
            } else {
                6
            }
        }

        pub(super) fn shield_token_id(&self) -> u32 {
            if self.token_ids.shield != 0 {
                self.token_ids.shield
            } else {
                7
            }
        }

        pub(super) fn counter_token_id(&self) -> u32 {
            if self.token_ids.counter != 0 {
                self.token_ids.counter
            } else {
                16
            }
        }

        pub(super) fn nyx_token_id(&self) -> u32 {
            if self.token_ids.nyx_value != 0 {
                self.token_ids.nyx_value
            } else {
                self.life_token_id()
            }
        }

        pub(super) fn cost_increase_token_id(&self) -> u32 {
            if self.token_ids.cost_increase != 0 {
                self.token_ids.cost_increase
            } else {
                32
            }
        }

        pub(super) fn heal_character_respecting_bond(
            &mut self,
            controller: u32,
            char_guid: u32,
            mut amount: u32,
            messages: &mut Vec<ef::GCGMessage>,
        ) -> bool {
            if amount == 0 {
                return false;
            }
            let is_alive = self
                .chars_of(controller)
                .iter()
                .any(|c| c.guid == char_guid && c.hp > 0);
            if !is_alive {
                return false;
            }
            let bond_id = self.token_ids.bond_of_life_id;
            if bond_id != 0 {
                let life_tok = self.life_token_id();
                let mut to_remove = None;
                if let Some(ef) = self.active_effects.iter_mut().find(|c| {
                    c.controller_id == controller
                        && c.owner_char_guid == Some(char_guid)
                        && c.card_id == bond_id
                        && c.usages > 0
                }) {
                    let absorbed = amount.min(ef.usages);
                    if absorbed > 0 {
                        amount -= absorbed;
                        let old = ef.usages;
                        ef.usages -= absorbed;
                        messages.push(Self::token_change(
                            ef.guid,
                            life_tok,
                            GCG_REASON_EFFECT_HEAL,
                            old,
                            ef.usages,
                        ));
                        if ef.usages == 0 {
                            to_remove = Some((ef.guid, ef.controller_id, ef.zone, ef.owner_char_guid));
                        }
                    }
                }
                if let Some((g, ctrl, z, ow)) = to_remove {
                    self.remove_active_effect_card(g, ctrl, z, ow, GCG_REASON_EFFECT_HEAL, messages);
                }
            }
            if amount == 0 {
                return false;
            }
            if let Some(ch) = self
                .chars_of_mut(controller)
                .iter_mut()
                .find(|c| c.guid == char_guid && c.hp > 0)
            {
                let old = ch.hp;
                Self::heal_character(ch, amount, messages);
                ch.hp > old
            } else {
                false
            }
        }

        pub(super) fn apply_moonsign_reaction_conversion(
            &self,
            attacker_ctrl: u32,
            rule: &mut GcgReactionRule,
            aura: u32,
            incoming: u32,
        ) {
            let mut conversions = Vec::new();
            for ch in self.chars_of(attacker_ctrl) {
                if ch.hp == 0 {
                    continue;
                }
                for &psid in ch.passives.iter() {
                    if let Some(p) = self.passive_skills.get(&psid) {
                        for tr in &p.triggers {
                            if !tr.moonsign_conversions.is_empty() {
                                conversions.extend(tr.moonsign_conversions.iter().map(String::as_str));
                            }
                        }
                    }
                }
            }
            if conversions.is_empty() {
                return;
            }
            if rule.kind == "electro_charged" && conversions.contains(&"electro_charged->lunar_charged") {
                rule.kind = "lunar_charged".into();
                if self.token_ids.lunar_charged_skill_id != 0 {
                    rule.skill_id = self.token_ids.lunar_charged_skill_id;
                }
            } else if rule.kind == "bloom" && conversions.contains(&"bloom->lunar_bloom") {
                rule.kind = "lunar_bloom".into();
                if self.token_ids.lunar_bloom_skill_id != 0 {
                    rule.skill_id = self.token_ids.lunar_bloom_skill_id;
                }
            } else if rule.kind == "crystallize"
                && (aura == 2 || incoming == 2)
                && conversions.contains(&"hydro_crystallize->lunar_crystallize")
            {
                rule.kind = "lunar_crystallize".into();
                if self.token_ids.lunar_crystallize_skill_id != 0 {
                    rule.skill_id = self.token_ids.lunar_crystallize_skill_id;
                }
            }
        }

        pub(super) fn switch_cost_for(&self, controller: u32) -> BTreeMap<String, u32> {
            let legacy_discount = if controller == PLAYER_CONTROLLER {
                self.active_switch_effects
                    .values()
                    .map(|(_, effect)| effect.amount)
                    .fold(0, u32::saturating_add)
            } else {
                0
            };
            let extra_switch: u32 = self
                .active_effects
                .iter()
                .filter(|c| {
                    c.controller_id == controller
                        || c.triggers
                            .iter()
                            .any(|t| t.extra_switch_cost > 0 && t.timing == "passive_switch_tax")
                })
                .flat_map(|c| c.triggers.iter())
                .map(|t| t.extra_switch_cost)
                .fold(0, u32::saturating_add);
            let cost = 1u32.saturating_add(extra_switch).saturating_sub(legacy_discount);
            let base = if cost == 0 {
                BTreeMap::new()
            } else {
                [("GCG_COST_DICE_VOID".into(), cost)].into()
            };
            let active_guid = self
                .chars_of(controller)
                .get(self.active_idx_of(controller))
                .map(|c| c.guid);
            self.compute_discounted_costs(controller, active_guid, &base, "switch")
        }

        pub(super) fn is_immune_control_and_force_switch(&self, controller: u32, char_guid: u32) -> bool {
            self.active_effects.iter().any(|ef_card| {
                ef_card.controller_id == controller
                    && ef_card.owner_char_guid == Some(char_guid)
                    && ef_card.triggers.iter().any(|t| t.immune_control_and_force_switch)
            })
        }

        pub(super) fn is_character_frozen(&self, controller: u32, char_guid: u32) -> bool {
            if self.is_immune_control_and_force_switch(controller, char_guid) {
                return false;
            }
            self.active_effects.iter().any(|ef_card| {
                ef_card.controller_id == controller
                    && ef_card.owner_char_guid == Some(char_guid)
                    && (ef_card.card_id == self.token_ids.frozen_status_id
                        || ef_card.triggers.iter().any(|t| t.timing == "passive_frozen"))
            })
        }

        pub(super) fn trigger_round_limit_reached(uses_this_round: u32, tr: &GcgTriggeredEffect) -> bool {
            let limit = if tr.max_uses_per_round > 0 {
                tr.max_uses_per_round
            } else if tr.once_per_round {
                1
            } else {
                0
            };
            limit > 0 && uses_this_round >= limit
        }

        #[allow(clippy::too_many_arguments)]
        pub(super) fn trigger_conditions_met(
            &self,
            controller: u32,
            char_guid: Option<u32>,
            has_counter_token: bool,
            card_stacks: u32,
            card_usages: u32,
            cards_played_while_active: u32,
            tr: &GcgTriggeredEffect,
            incoming_damage_element: Option<u32>,
            reaction_kind: Option<&str>,
        ) -> bool {
            if tr.requires_active_owner {
                let active_guid = self
                    .chars_of(controller)
                    .get(self.active_idx_of(controller))
                    .map(|c| c.guid);
                if let Some(ow) = char_guid
                    && active_guid != Some(ow)
                {
                    return false;
                }
            }
            if !tr.reaction_filter.is_empty() {
                let Some(rk) = reaction_kind else {
                    return false;
                };
                if !tr.reaction_filter.iter().any(|f| f == rk) {
                    return false;
                }
            }
            if tr.requires_min_stacks > 0 {
                let effective_stacks = if has_counter_token {
                    card_stacks
                } else if card_stacks > 0 {
                    card_stacks
                } else {
                    card_usages
                };
                if effective_stacks < tr.requires_min_stacks {
                    return false;
                }
            }
            if tr.requires_zero_dice && self.dice_of(controller).iter().any(|&d| d != SPENT_DIE) {
                return false;
            }
            if tr.requires_empty_hand && !self.hand_of(controller).is_empty() {
                return false;
            }
            if tr.requires_hand_le > 0 && self.hand_of(controller).len() > tr.requires_hand_le as usize {
                return false;
            }
            if tr.requires_status_id != 0 {
                let has_status = self.active_effects.iter().any(|ef| {
                    ef.controller_id == controller
                        && ef.card_id == tr.requires_status_id
                        && (ef.owner_char_guid.is_none() || char_guid.is_none() || ef.owner_char_guid == char_guid)
                });
                if !has_status {
                    return false;
                }
            }
            if tr.requires_hp_max > 0 || tr.requires_hp_min > 0 {
                let ch = char_guid
                    .and_then(|g| self.chars_of(controller).iter().find(|c| c.guid == g))
                    .or_else(|| self.chars_of(controller).get(self.active_idx_of(controller)));
                let Some(ch) = ch else { return false };
                if tr.requires_hp_max > 0 && ch.hp > tr.requires_hp_max {
                    return false;
                }
                if tr.requires_hp_min > 0 && ch.hp < tr.requires_hp_min {
                    return false;
                }
            }
            if tr.requires_enemy_shield {
                let enemy = Self::opponent_of(controller);
                let enemy_has_shield = self
                    .active_effects
                    .iter()
                    .any(|ef| ef.controller_id == enemy && ef.shield_points > 0)
                    || (enemy == PLAYER_CONTROLLER && !self.player_active_shields.is_empty());
                if !enemy_has_shield {
                    return false;
                }
            }
            if let Some(req_el) = tr.requires_damage_element
                && incoming_damage_element != Some(req_el)
            {
                return false;
            }
            if tr.requires_even_dice {
                let unspent = self.dice_of(controller).iter().filter(|&&d| d != SPENT_DIE).count();
                if unspent % 2 != 0 {
                    return false;
                }
            }
            if tr.requires_dice_le_hand {
                let unspent = self.dice_of(controller).iter().filter(|&&d| d != SPENT_DIE).count();
                if unspent > self.hand_of(controller).len() {
                    return false;
                }
            }
            if tr.timing == "on_play_card" {
                if tr.requires_non_initial_card && !self.last_played_was_non_initial {
                    return false;
                }
                if tr.requires_card_id != 0 && self.last_played_card_id != tr.requires_card_id {
                    return false;
                }
                if tr.requires_min_cost > 0 && self.last_played_card_base_cost < tr.requires_min_cost {
                    return false;
                }
                if !tr.requires_card_tags.is_empty()
                    && !tr
                        .requires_card_tags
                        .iter()
                        .any(|req| self.last_played_card_tags.contains(req))
                {
                    return false;
                }
            }
            if tr.requires_action_card_count > 0 {
                let played = if cards_played_while_active > 0 {
                    cards_played_while_active
                } else if tr.requires_non_initial_card {
                    if controller == PLAYER_CONTROLLER {
                        self.player_non_initial_played_this_round
                    } else {
                        self.ai_non_initial_played_this_round
                    }
                } else if tr.requires_opponent_play {
                    let opp = Self::opponent_of(controller);
                    if opp == PLAYER_CONTROLLER {
                        self.player_action_cards_played_this_round
                    } else {
                        self.ai_action_cards_played_this_round
                    }
                } else if controller == PLAYER_CONTROLLER {
                    self.player_action_cards_played_this_round
                } else {
                    self.ai_action_cards_played_this_round
                };
                if played == 0 || played % tr.requires_action_card_count != 0 {
                    return false;
                }
            }
            true
        }

        pub(super) fn is_card_on_cooldown(&self, controller: u32, card_id: u32) -> bool {
            self.active_effects.iter().any(|ef| {
                ef.controller_id == controller
                    && self
                        .card_catalog
                        .get(&ef.card_id)
                        .is_some_and(|m| m.cooldown_card_id == card_id)
            })
        }

        pub(super) fn try_invalidate_played_event(
            &mut self,
            controller: u32,
            messages: &mut Vec<ef::GCGMessage>,
        ) -> bool {
            let life_tok = self.life_token_id();
            let found = self
                .active_effects
                .iter()
                .position(|ef| ef.controller_id == controller && ef.triggers.iter().any(|t| t.cancel_next_event));
            let Some(idx) = found else { return false };
            let (guid, zone, owner, old_u) = {
                let ef = &mut self.active_effects[idx];
                let old = ef.usages;
                ef.usages = old.saturating_sub(1);
                (ef.guid, ef.zone, ef.owner_char_guid, old)
            };
            if old_u > 0 {
                messages.push(Self::token_change(
                    guid,
                    life_tok,
                    GCG_REASON_EFFECT,
                    old_u,
                    old_u.saturating_sub(1),
                ));
            }
            if self.active_effects[idx].usages == 0 {
                self.remove_active_effect_card(guid, controller, zone, owner, GCG_REASON_EFFECT, messages);
            }
            true
        }

        pub(super) fn active_char_infusion(&self, controller: u32, char_guid: u32) -> Option<u32> {
            for ef_card in &self.active_effects {
                if ef_card.controller_id != controller {
                    continue;
                }
                let applies = ef_card.owner_char_guid.is_none() || ef_card.owner_char_guid == Some(char_guid);
                if !applies {
                    continue;
                }
                for tr in ef_card.triggers.iter() {
                    if tr.timing == "passive_infusion"
                        && let Some(elem) = tr.infusion_element
                        && self.trigger_conditions_met(
                            controller,
                            Some(char_guid),
                            ef_card.has_counter_token,
                            ef_card.stacks,
                            ef_card.usages,
                            0,
                            tr,
                            None,
                            None,
                        )
                    {
                        return Some(elem);
                    }
                }
            }
            if let Some(ch) = self
                .chars_of(controller)
                .iter()
                .find(|c| c.guid == char_guid && c.hp > 0)
            {
                for &psid in ch.passives.iter() {
                    if let Some(p) = self.passive_skills.get(&psid) {
                        for tr in &p.triggers {
                            if tr.timing == "passive_infusion"
                                && let Some(elem) = tr.infusion_element
                                && self.trigger_conditions_met(
                                    controller,
                                    Some(char_guid),
                                    false,
                                    0,
                                    0,
                                    0,
                                    tr,
                                    None,
                                    None,
                                )
                            {
                                return Some(elem);
                            }
                        }
                    }
                }
            }
            None
        }

        pub(super) fn resolve_skill_element(
            &self,
            controller: u32,
            char_guid: u32,
            skill: &GcgCombatSkill,
        ) -> Option<u32> {
            let base = skill.damage_element;
            if (base == Some(0) || base.is_none()) && (skill.skill_tag == "A" || skill.skill_tag.is_empty()) {
                if let Some(infused) = self.active_char_infusion(controller, char_guid) {
                    return Some(infused);
                }
            }
            base
        }

        pub(super) fn skill_matches_filter(
            skill_tag: &str,
            filter: &str,
            is_charged: bool,
            is_plunging: bool,
        ) -> bool {
            match filter {
                "" | "any" => true,
                "normal" => skill_tag == "A",
                "charged" => skill_tag == "A" && is_charged,
                "plunging" => skill_tag == "A" && is_plunging,
                "skill" => skill_tag == "E",
                "burst" => skill_tag == "Q",
                "technique" => skill_tag == "V",
                "skill_any" => matches!(skill_tag, "A" | "E" | "Q" | "V"),
                _ => true,
            }
        }

        pub(super) fn card_cost_scopes(&self, card_id: u32) -> Vec<&'static str> {
            let mut scopes = vec!["card"];
            if let Some(meta) = self.card_catalog.get(&card_id) {
                match meta.card_type.as_str() {
                    "assist" => scopes.push("support"),
                    "event" => scopes.push("event"),
                    _ => {}
                }
                for tag in &meta.tags {
                    match tag.as_str() {
                        "GCG_TAG_WEAPON" => {
                            scopes.push("weapon");
                            scopes.push("weapon_or_artifact");
                        }
                        "GCG_TAG_ARTIFACT" => {
                            scopes.push("artifact");
                            scopes.push("weapon_or_artifact");
                        }
                        "GCG_TAG_TALENT" => {
                            scopes.push("talent");
                            scopes.push("skill_or_talent");
                        }
                        "GCG_TAG_PLACE" => scopes.push("location"),
                        "GCG_TAG_ALLY" => scopes.push("companion"),
                        "GCG_TAG_ITEM" => scopes.push("item"),
                        "GCG_TAG_FOOD" => scopes.push("food"),
                        "GCG_TAG_VEHICLE" => scopes.push("technique"),
                        _ => {}
                    }
                }
            } else if let Some(slot) = self.equipment_card_slots.get(&card_id) {
                match slot.as_str() {
                    "GCG_TAG_TALENT" => {
                        scopes.push("talent");
                        scopes.push("skill_or_talent");
                    }
                    "GCG_TAG_WEAPON" => {
                        scopes.push("weapon");
                        scopes.push("weapon_or_artifact");
                    }
                    "GCG_TAG_ARTIFACT" => {
                        scopes.push("artifact");
                        scopes.push("weapon_or_artifact");
                    }
                    _ => {}
                }
            }
            scopes
        }

        pub(super) fn cost_scope_matches(trigger_scope: &str, target_scopes: &[&str]) -> bool {
            match trigger_scope {
                "" | "any" => true,
                "skill_any" => target_scopes
                    .iter()
                    .any(|&s| matches!(s, "normal" | "skill" | "burst" | "skill_any")),
                "skill_or_talent" => target_scopes.iter().any(|&s| {
                    matches!(
                        s,
                        "normal" | "skill" | "burst" | "skill_any" | "talent" | "skill_or_talent"
                    )
                }),
                "weapon_or_artifact" => target_scopes
                    .iter()
                    .any(|&s| matches!(s, "weapon" | "artifact" | "weapon_or_artifact")),
                "charged" => target_scopes.contains(&"normal"),
                "skill_specific" => target_scopes
                    .iter()
                    .any(|&s| matches!(s, "normal" | "skill" | "burst" | "skill_any" | "technique")),
                "card_specific" | "non_initial" => target_scopes.contains(&"card"),
                s => target_scopes.contains(&s),
            }
        }

        fn cost_element_key(elem: u32) -> Option<&'static str> {
            match elem {
                1 => Some("GCG_COST_DICE_CRYO"),
                2 => Some("GCG_COST_DICE_HYDRO"),
                3 => Some("GCG_COST_DICE_PYRO"),
                4 => Some("GCG_COST_DICE_ELECTRO"),
                5 => Some("GCG_COST_DICE_GEO"),
                6 => Some("GCG_COST_DICE_DENDRO"),
                7 => Some("GCG_COST_DICE_ANEMO"),
                _ => None,
            }
        }

        #[allow(clippy::too_many_arguments)]
        fn cost_trigger_applies(
            &self,
            controller: u32,
            char_guid: Option<u32>,
            card_id: Option<u32>,
            skill_id: Option<u32>,
            base_dice_cost: u32,
            target_scopes: &[&str],
            ef_card: &GcgActiveEffectCard,
            tr_idx: usize,
            tr: &GcgTriggeredEffect,
        ) -> bool {
            if tr.timing != "on_cost_calc" {
                return false;
            }
            if Self::trigger_round_limit_reached(ef_card.trigger_uses(tr_idx), tr) {
                return false;
            }
            if !Self::cost_scope_matches(&tr.cost_scope, target_scopes) {
                return false;
            }
            if tr.requires_min_cost > 0 && base_dice_cost < tr.requires_min_cost {
                return false;
            }
            if tr.requires_skill_id != 0 && skill_id != Some(tr.requires_skill_id) {
                return false;
            }
            if tr.requires_card_id != 0 && card_id != Some(tr.requires_card_id) {
                return false;
            }
            if tr.requires_non_initial_card || tr.cost_scope == "non_initial" {
                let Some(cid) = card_id else { return false };
                let is_initial = if controller == PLAYER_CONTROLLER {
                    self.player_initial_deck.contains(&cid)
                } else {
                    self.ai_initial_deck.contains(&cid)
                };
                if is_initial {
                    return false;
                }
            }
            if tr.requires_skill_already_used {
                let Some(sid) = skill_id else { return false };
                let used = if controller == PLAYER_CONTROLLER {
                    self.player_skills_used_this_round.contains(&sid)
                } else {
                    self.ai_skills_used_this_round.contains(&sid)
                };
                if !used {
                    return false;
                }
            }
            self.trigger_conditions_met(
                controller,
                char_guid,
                ef_card.has_counter_token,
                ef_card.stacks,
                ef_card.usages,
                0,
                tr,
                None,
                None,
            )
        }

        #[allow(clippy::too_many_arguments)]
        pub(super) fn compute_discounted_costs_full<'a>(
            &self,
            controller: u32,
            char_guid: Option<u32>,
            card_guid: Option<u32>,
            card_id: Option<u32>,
            skill_id: Option<u32>,
            base_costs: &'a BTreeMap<String, u32>,
            target_scopes: &[&str],
        ) -> Cow<'a, BTreeMap<String, u32>> {
            let mut adjusted = Cow::Borrowed(base_costs);
            let increase = card_guid
                .and_then(|guid| self.hand_cost_increases.get(&guid))
                .copied()
                .unwrap_or(0);
            if increase > 0 {
                *adjusted.to_mut().entry("GCG_COST_DICE_VOID".to_string()).or_insert(0) += increase;
            }

            let mut unaligned_discount = 0u32;
            let mut any_discount = 0u32;
            let mut elem_discounts: BTreeMap<&'static str, u32> = BTreeMap::new();
            let mut free_by_stacks = false;

            if let Some(cguid) = card_guid
                && let Some(&extra) = self.hand_cost_discounts.get(&cguid)
            {
                any_discount = any_discount.saturating_add(extra);
            }

            let base_dice_cost: u32 = base_costs
                .iter()
                .filter(|(k, _)| k.starts_with("GCG_COST_DICE_"))
                .map(|(_, &v)| v)
                .sum();
            let total_dice_cost = base_dice_cost + increase;

            for ef_card in &self.active_effects {
                if ef_card.controller_id != controller {
                    continue;
                }
                if let Some(owner) = ef_card.owner_char_guid
                    && char_guid.is_some_and(|g| g != owner)
                {
                    continue;
                }
                for (tr_idx, tr) in ef_card.triggers.iter().enumerate() {
                    if !self.cost_trigger_applies(
                        controller,
                        char_guid,
                        card_id,
                        skill_id,
                        base_dice_cost,
                        target_scopes,
                        ef_card,
                        tr_idx,
                        tr,
                    ) {
                        continue;
                    }
                    if tr.stack_for_free_cost && total_dice_cost > 0 {
                        let avail_stacks = if ef_card.stacks > 0 {
                            ef_card.stacks
                        } else {
                            ef_card.usages
                        };
                        if avail_stacks >= total_dice_cost {
                            free_by_stacks = true;
                        }
                    } else if tr.cost_reduction > 0 {
                        if let Some(el_key) = tr.cost_element_filter.and_then(Self::cost_element_key) {
                            *elem_discounts.entry(el_key).or_insert(0) += tr.cost_reduction;
                        } else if tr.unaligned_only {
                            unaligned_discount = unaligned_discount.saturating_add(tr.cost_reduction);
                        } else {
                            any_discount = any_discount.saturating_add(tr.cost_reduction);
                        }
                    }
                }
            }
            if free_by_stacks {
                adjusted.to_mut().retain(|k, _| !k.starts_with("GCG_COST_DICE_"));
                return adjusted;
            }
            if unaligned_discount == 0 && any_discount == 0 && elem_discounts.is_empty() {
                return adjusted;
            }
            let costs = adjusted.to_mut();
            for (el_key, disc) in elem_discounts {
                if let Some(val) = costs.get_mut(el_key) {
                    let take = (*val).min(disc);
                    *val -= take;
                    if *val == 0 {
                        costs.remove(el_key);
                    }
                }
            }
            for key in ["GCG_COST_DICE_VOID", "GCG_COST_DICE_SAME"] {
                if unaligned_discount == 0 {
                    break;
                }
                if let Some(val) = costs.get_mut(key) {
                    let take = (*val).min(unaligned_discount);
                    *val -= take;
                    unaligned_discount -= take;
                    if *val == 0 {
                        costs.remove(key);
                    }
                }
            }
            for key in ["GCG_COST_DICE_VOID", "GCG_COST_DICE_SAME"] {
                if any_discount == 0 {
                    break;
                }
                if let Some(val) = costs.get_mut(key) {
                    let take = (*val).min(any_discount);
                    *val -= take;
                    any_discount -= take;
                    if *val == 0 {
                        costs.remove(key);
                    }
                }
            }
            if any_discount > 0 {
                let elem_keys: Vec<String> = costs
                    .keys()
                    .filter(|k| {
                        k.starts_with("GCG_COST_DICE_") && *k != "GCG_COST_DICE_VOID" && *k != "GCG_COST_DICE_SAME"
                    })
                    .cloned()
                    .collect();
                for key in elem_keys {
                    if any_discount == 0 {
                        break;
                    }
                    if let Some(val) = costs.get_mut(&key) {
                        let take = (*val).min(any_discount);
                        *val -= take;
                        any_discount -= take;
                        if *val == 0 {
                            costs.remove(&key);
                        }
                    }
                }
            }
            adjusted
        }

        pub(super) fn compute_discounted_costs(
            &self,
            controller: u32,
            char_guid: Option<u32>,
            base_costs: &BTreeMap<String, u32>,
            scope: &str,
        ) -> BTreeMap<String, u32> {
            self.compute_discounted_costs_full(controller, char_guid, None, None, None, base_costs, &[scope])
                .into_owned()
        }

        pub(super) fn consume_cost_discounts_full(
            &mut self,
            controller: u32,
            char_guid: Option<u32>,
            card_id: Option<u32>,
            skill_id: Option<u32>,
            base_costs: &BTreeMap<String, u32>,
            target_scopes: &[&str],
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            let base_dice_cost: u32 = base_costs
                .iter()
                .filter(|(k, _)| k.starts_with("GCG_COST_DICE_"))
                .map(|(_, &v)| v)
                .sum();
            if base_dice_cost == 0 {
                return;
            }
            let mut remaining_costs: BTreeMap<String, u32> = base_costs
                .iter()
                .filter(|(k, v)| k.starts_with("GCG_COST_DICE_") && **v > 0)
                .map(|(k, &v)| (k.clone(), v))
                .collect();
            let life_tok = self.life_token_id();
            let counter_tok = self.counter_token_id();
            let mut to_remove = Vec::new();
            let count = self.active_effects.len();
            for idx in 0..count {
                let rem_total: u32 = remaining_costs.values().sum();
                if rem_total == 0 {
                    break;
                }
                let ef_snap = self.active_effects[idx].clone();
                if ef_snap.controller_id != controller {
                    continue;
                }
                if let Some(ow) = ef_snap.owner_char_guid
                    && char_guid.is_some_and(|g| g != ow)
                {
                    continue;
                }
                let mut fired_indices = Vec::new();
                let mut consume_usage = false;
                let mut discard_self = false;
                let mut spend_stacks_amount = 0u32;
                for (tr_idx, tr) in ef_snap.triggers.iter().enumerate() {
                    if !self.cost_trigger_applies(
                        controller,
                        char_guid,
                        card_id,
                        skill_id,
                        base_dice_cost,
                        target_scopes,
                        &ef_snap,
                        tr_idx,
                        tr,
                    ) {
                        continue;
                    }
                    let rem_now: u32 = remaining_costs.values().sum();
                    if rem_now == 0 {
                        break;
                    }
                    if tr.stack_for_free_cost {
                        let avail = if ef_snap.stacks > 0 {
                            ef_snap.stacks
                        } else {
                            ef_snap.usages
                        };
                        if avail >= rem_now {
                            remaining_costs.clear();
                            fired_indices.push(tr_idx);
                            spend_stacks_amount = rem_now;
                            if tr.discard_self_on_trigger {
                                discard_self = true;
                            }
                        }
                    } else if tr.cost_reduction > 0 {
                        let mut reduced = 0u32;
                        let mut want = tr.cost_reduction;
                        if let Some(el_key) = tr.cost_element_filter.and_then(Self::cost_element_key) {
                            if let Some(v) = remaining_costs.get_mut(el_key) {
                                let take = (*v).min(want);
                                *v -= take;
                                reduced += take;
                                if *v == 0 {
                                    remaining_costs.remove(el_key);
                                }
                            }
                        } else if tr.unaligned_only {
                            for key in ["GCG_COST_DICE_VOID", "GCG_COST_DICE_SAME"] {
                                if want == 0 {
                                    break;
                                }
                                if let Some(v) = remaining_costs.get_mut(key) {
                                    let take = (*v).min(want);
                                    *v -= take;
                                    want -= take;
                                    reduced += take;
                                    if *v == 0 {
                                        remaining_costs.remove(key);
                                    }
                                }
                            }
                        } else {
                            for key in ["GCG_COST_DICE_VOID", "GCG_COST_DICE_SAME"] {
                                if want == 0 {
                                    break;
                                }
                                if let Some(v) = remaining_costs.get_mut(key) {
                                    let take = (*v).min(want);
                                    *v -= take;
                                    want -= take;
                                    reduced += take;
                                    if *v == 0 {
                                        remaining_costs.remove(key);
                                    }
                                }
                            }
                            if want > 0 {
                                let elem_keys: Vec<String> = remaining_costs.keys().cloned().collect();
                                for key in elem_keys {
                                    if want == 0 {
                                        break;
                                    }
                                    if let Some(v) = remaining_costs.get_mut(&key) {
                                        let take = (*v).min(want);
                                        *v -= take;
                                        want -= take;
                                        reduced += take;
                                        if *v == 0 {
                                            remaining_costs.remove(&key);
                                        }
                                    }
                                }
                            }
                        }
                        if reduced > 0 {
                            fired_indices.push(tr_idx);
                            if tr.consumes_usage {
                                consume_usage = true;
                            }
                            if tr.discard_self_on_trigger {
                                discard_self = true;
                            }
                        }
                    }
                }
                if !fired_indices.is_empty() {
                    let ef_card = &mut self.active_effects[idx];
                    for tr_idx in fired_indices {
                        ef_card.inc_trigger_uses(tr_idx);
                    }
                    if spend_stacks_amount > 0 {
                        if ef_card.stacks >= spend_stacks_amount {
                            let old = ef_card.stacks;
                            ef_card.stacks -= spend_stacks_amount;
                            messages.push(Self::token_change(
                                ef_snap.guid,
                                counter_tok,
                                GCG_REASON_EFFECT,
                                old,
                                ef_card.stacks,
                            ));
                        } else if ef_card.usages >= spend_stacks_amount {
                            let old = ef_card.usages;
                            ef_card.usages -= spend_stacks_amount;
                            messages.push(Self::token_change(
                                ef_snap.guid,
                                life_tok,
                                GCG_REASON_EFFECT,
                                old,
                                ef_card.usages,
                            ));
                        }
                    }
                    if discard_self {
                        to_remove.push((
                            ef_snap.guid,
                            ef_snap.controller_id,
                            ef_snap.zone,
                            ef_snap.owner_char_guid,
                        ));
                    } else if consume_usage {
                        if ef_card.usages > 0 {
                            let old = ef_card.usages;
                            ef_card.usages -= 1;
                            messages.push(Self::token_change(
                                ef_snap.guid,
                                life_tok,
                                GCG_REASON_EFFECT,
                                old,
                                ef_card.usages,
                            ));
                            if ef_card.usages == 0 {
                                to_remove.push((
                                    ef_snap.guid,
                                    ef_snap.controller_id,
                                    ef_snap.zone,
                                    ef_snap.owner_char_guid,
                                ));
                            }
                        } else if ef_snap.zone == GCG_ZONE_ON_STAGE || ef_snap.zone == 4 {
                            to_remove.push((
                                ef_snap.guid,
                                ef_snap.controller_id,
                                ef_snap.zone,
                                ef_snap.owner_char_guid,
                            ));
                        }
                    }
                }
            }
            for (guid, ctrl, zone, owner) in to_remove {
                self.remove_active_effect_card(guid, ctrl, zone, owner, GCG_REASON_EFFECT, messages);
            }
        }

        pub(super) fn consume_cost_discounts(
            &mut self,
            controller: u32,
            char_guid: Option<u32>,
            scope: &str,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            let mut base = BTreeMap::new();
            base.insert("GCG_COST_DICE_VOID".to_string(), 1);
            self.consume_cost_discounts_full(controller, char_guid, None, None, &base, &[scope], messages);
        }

        pub(super) fn check_and_consume_fast_switch(
            &mut self,
            controller: u32,
            messages: &mut Vec<ef::GCGMessage>,
        ) -> bool {
            let life_tok = self.life_token_id();
            let mut fast = false;
            let mut to_remove = Vec::new();
            for ef_card in &mut self.active_effects {
                if ef_card.controller_id != controller {
                    continue;
                }
                let mut fired_tr: Option<(usize, bool, bool)> = None;
                for (tr_idx, tr) in ef_card.triggers.iter().enumerate() {
                    if tr.timing == "on_before_switch"
                        && tr.fast_switch
                        && !Self::trigger_round_limit_reached(ef_card.trigger_uses(tr_idx), tr)
                    {
                        fired_tr = Some((tr_idx, tr.discard_self_on_trigger, tr.consumes_usage));
                        break;
                    }
                }
                if let Some((tr_idx, disc_self, cons_use)) = fired_tr {
                    fast = true;
                    ef_card.inc_trigger_uses(tr_idx);
                    if disc_self {
                        to_remove.push((
                            ef_card.guid,
                            ef_card.controller_id,
                            ef_card.zone,
                            ef_card.owner_char_guid,
                        ));
                    } else if cons_use {
                        if ef_card.usages > 0 {
                            let old = ef_card.usages;
                            ef_card.usages -= 1;
                            messages.push(Self::token_change(
                                ef_card.guid,
                                life_tok,
                                GCG_REASON_EFFECT,
                                old,
                                ef_card.usages,
                            ));
                            if ef_card.usages == 0 {
                                to_remove.push((
                                    ef_card.guid,
                                    ef_card.controller_id,
                                    ef_card.zone,
                                    ef_card.owner_char_guid,
                                ));
                            }
                        } else {
                            to_remove.push((
                                ef_card.guid,
                                ef_card.controller_id,
                                ef_card.zone,
                                ef_card.owner_char_guid,
                            ));
                        }
                    }
                }
                if fast {
                    break;
                }
            }
            for (guid, ctrl, zone, owner) in to_remove {
                self.remove_active_effect_card(guid, ctrl, zone, owner, GCG_REASON_EFFECT, messages);
            }
            fast
        }

        pub(super) fn remove_active_effect_card(
            &mut self,
            guid: u32,
            controller_id: u32,
            zone: i32,
            owner_char_guid: Option<u32>,
            reason: i32,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            let removed_card = self.active_effects.iter().find(|c| c.guid == guid).cloned();
            self.active_effects.retain(|c| c.guid != guid);
            self.prepared_skills.retain(|skill| skill.status_guid != Some(guid));
            if zone == GCG_ZONE_ASSIST {
                self.supports_of_mut(controller_id).retain(|&g| g != guid);
            }
            if let Some(owner_card_guid) = owner_char_guid {
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::ModifyRemove(ef::GcgMsgModifyRemove {
                        controller_id,
                        owner_card_guid,
                        card_guid_list: vec![guid],
                        reason,
                    })),
                });
            } else {
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                        controller_id,
                        card_guid_list: vec![guid],
                        zone,
                        reason,
                    })),
                });
            }
            if let Some(removed) = removed_card {
                let rm_actions: Vec<Vec<GcgSkillEffect>> = removed
                    .triggers
                    .iter()
                    .filter(|t| t.on_remove_or_refresh && !t.actions.is_empty())
                    .map(|t| t.actions.clone())
                    .collect();
                let tsk = removed.skills.first().copied().unwrap_or(0);
                for acts in rm_actions {
                    if !self.finished {
                        self.execute_skill_effects(controller_id, guid, tsk, &acts, &[], 2, messages);
                    }
                }
                if matches!(zone, GCG_ZONE_ASSIST | GCG_ZONE_SUMMON) && !self.finished {
                    self.fire_timed_triggers(controller_id, "on_discard_field", None, None, 2, messages);
                }
            }
        }

        pub(super) fn spawn_or_refresh_summon(
            &mut self,
            controller: u32,
            card_id: u32,
            override_usages: u32,
            override_max: u32,
            reason: i32,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            let life_tok = self.life_token_id();
            let shield_tok = self.shield_token_id();
            let counter_tok = self.counter_token_id();
            let meta = self.card_catalog.get(&card_id).cloned().unwrap_or_default();
            let base_usages = if override_usages > 0 {
                override_usages
            } else {
                meta.tokens.get(&life_tok).copied().unwrap_or(2).max(1)
            };
            let init_stacks = meta.tokens.get(&counter_tok).copied().unwrap_or(0);
            let has_counter_token = meta.tokens.contains_key(&counter_tok);
            let is_stackable = meta.stackable || card_id == self.token_ids.burning_flame_id;
            let cap_usages = if meta.max_stacks > 0 {
                meta.max_stacks
            } else if override_max > 0 {
                override_max
            } else if is_stackable {
                u32::MAX
            } else {
                base_usages.max(2)
            };
            let max_stacks = if cap_usages == u32::MAX {
                99
            } else {
                cap_usages.max(base_usages)
            };
            let disp_shield_tok = if meta.tokens.contains_key(&shield_tok) {
                shield_tok
            } else {
                life_tok
            };

            if let Some(existing) = self
                .active_effects
                .iter_mut()
                .find(|c| c.controller_id == controller && c.zone == GCG_ZONE_SUMMON && c.card_id == card_id)
            {
                let old = existing.usages;
                let new_val = if is_stackable {
                    old.saturating_add(base_usages).min(cap_usages)
                } else {
                    old.max(base_usages)
                };
                if new_val != old {
                    existing.usages = new_val;
                    messages.push(Self::token_change(existing.guid, life_tok, reason, old, new_val));
                }
                return;
            }

            let existing_count = self
                .active_effects
                .iter()
                .filter(|c| c.controller_id == controller && c.zone == GCG_ZONE_SUMMON)
                .count()
                + if controller == PLAYER_CONTROLLER {
                    self.player_summons.len()
                } else {
                    0
                };
            if existing_count >= MAX_SUMMONS {
                return;
            }

            let mut token_list = vec![ef::GcgToken {
                key: life_tok,
                value: base_usages,
            }];
            for (&tk, &tv) in &meta.tokens {
                if tk != life_tok && tv > 0 {
                    token_list.push(ef::GcgToken { key: tk, value: tv });
                }
            }
            let guid = self.create_effect_card(controller, card_id, token_list, meta.skills.clone(), messages);
            messages.push(ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::AddCards(ef::GCGMsgAddCards {
                    reason,
                    controller_id: controller,
                    card_guid_list: vec![guid],
                    zone: GCG_ZONE_SUMMON,
                    ..Default::default()
                })),
            });
            let shield_points = meta.triggers.iter().map(|t| t.shield_points).max().unwrap_or(0);
            self.active_effects.push(GcgActiveEffectCard {
                guid,
                card_id,
                controller_id: controller,
                zone: GCG_ZONE_SUMMON,
                owner_char_guid: None,
                usages: base_usages,
                rounds: 0,
                shield_points,
                shield_token_id: disp_shield_tok,
                has_counter_token,
                stacks: init_stacks,
                max_stacks,
                cards_played_while_active: 0,
                trigger_uses_this_round: Vec::new(),
                saved_dice: Vec::new(),
                recorded_card_id: 0,
                nightsoul: 0,
                triggers: meta.triggers.into(),
                skills: meta.skills,
            });
            for ((owner, _), (bguid, status)) in &mut self.element_damage_bonuses {
                if *owner == controller && status.gain_on_summon != 0 {
                    let old = status.usages;
                    status.usages = old.saturating_add(status.gain_on_summon);
                    messages.push(Self::token_change(
                        *bguid,
                        status.token_id,
                        GCG_REASON_EFFECT,
                        old,
                        status.usages,
                    ));
                }
            }
            self.fire_timed_triggers(controller, "on_summon_enter", None, None, 2, messages);
            self.fire_timed_triggers_either_side(
                Self::opponent_of(controller),
                "on_summon_enter",
                None,
                None,
                2,
                messages,
            );
        }

        pub(super) fn spawn_or_refresh_combat_status(
            &mut self,
            controller: u32,
            card_id: u32,
            override_usages: u32,
            override_max: u32,
            reason: i32,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            let life_tok = self.life_token_id();
            let round_tok = self.round_token_id();
            let shield_tok = self.shield_token_id();
            let counter_tok = self.counter_token_id();
            let meta = self.card_catalog.get(&card_id).cloned().unwrap_or_default();
            let base_usages = if override_usages > 0 {
                override_usages
            } else {
                meta.tokens.get(&life_tok).copied().unwrap_or(0)
            };
            let base_rounds = meta.tokens.get(&round_tok).copied().unwrap_or(0);
            let eff_rounds = if base_rounds == 0 && meta.expires_at_round_end {
                1
            } else {
                base_rounds
            };
            let init_stacks = meta.tokens.get(&counter_tok).copied().unwrap_or(0);
            let has_counter_token = meta.tokens.contains_key(&counter_tok);
            let shield_pts = meta
                .tokens
                .get(&shield_tok)
                .copied()
                .unwrap_or(0)
                .max(meta.triggers.iter().map(|t| t.shield_points).max().unwrap_or(0));
            let is_stackable = meta.stackable
                || card_id == self.token_ids.crystallize_shield_id
                || card_id == self.token_ids.dendro_core_id
                || card_id == self.token_ids.catalyzing_field_id;
            let stack_cap = if meta.max_stacks > 0 {
                meta.max_stacks
            } else if override_max > 0 {
                override_max
            } else if is_stackable {
                u32::MAX
            } else {
                base_usages.max(shield_pts).max(2)
            };
            let max_stacks = if stack_cap == u32::MAX {
                99
            } else {
                stack_cap.max(base_usages).max(shield_pts)
            };
            let disp_shield_tok = if meta.tokens.contains_key(&shield_tok) {
                shield_tok
            } else {
                life_tok
            };

            if let Some(existing_idx) = self
                .active_effects
                .iter()
                .position(|c| c.controller_id == controller && c.zone == GCG_ZONE_ON_STAGE && c.card_id == card_id)
            {
                let (eguid, refresh_actions, tsk) = {
                    let existing = &mut self.active_effects[existing_idx];
                    if shield_pts > 0 {
                        let old = existing.shield_points;
                        let new_val = if is_stackable || meta.stack_field == "shield" {
                            old.saturating_add(shield_pts).min(stack_cap)
                        } else {
                            old.max(shield_pts)
                        };
                        if new_val != old {
                            existing.shield_points = new_val;
                            if existing.shield_token_id == life_tok {
                                existing.usages = new_val;
                            }
                            messages.push(Self::token_change(
                                existing.guid,
                                existing.shield_token_id,
                                reason,
                                old,
                                new_val,
                            ));
                        }
                    } else if base_usages > 0 {
                        let old = existing.usages;
                        let new_val = if is_stackable && meta.stack_field != "rounds" {
                            old.saturating_add(base_usages).min(stack_cap)
                        } else {
                            old.max(base_usages)
                        };
                        if new_val != old {
                            existing.usages = new_val;
                            messages.push(Self::token_change(existing.guid, life_tok, reason, old, new_val));
                        }
                    }
                    if eff_rounds > 0 {
                        let old = existing.rounds;
                        let new_r = if is_stackable && meta.stack_field == "rounds" {
                            old.saturating_add(eff_rounds).min(stack_cap)
                        } else {
                            old.max(eff_rounds)
                        };
                        if new_r != old {
                            existing.rounds = new_r;
                            if base_rounds > 0 {
                                messages.push(Self::token_change(existing.guid, round_tok, reason, old, new_r));
                            }
                        }
                    }
                    let r_acts: Vec<Vec<GcgSkillEffect>> = existing
                        .triggers
                        .iter()
                        .filter(|t| t.on_remove_or_refresh && !t.actions.is_empty())
                        .map(|t| t.actions.clone())
                        .collect();
                    (existing.guid, r_acts, existing.skills.first().copied().unwrap_or(0))
                };
                for acts in refresh_actions {
                    if !self.finished {
                        self.execute_skill_effects(controller, eguid, tsk, &acts, &[], 2, messages);
                    }
                }
                return;
            }

            let mut token_list = Vec::new();
            if shield_pts > 0 {
                token_list.push(ef::GcgToken {
                    key: disp_shield_tok,
                    value: shield_pts,
                });
                if disp_shield_tok != life_tok && base_usages > 0 {
                    token_list.push(ef::GcgToken {
                        key: life_tok,
                        value: base_usages,
                    });
                }
            } else if base_usages > 0 {
                token_list.push(ef::GcgToken {
                    key: life_tok,
                    value: base_usages,
                });
            }
            if base_rounds > 0 {
                token_list.push(ef::GcgToken {
                    key: round_tok,
                    value: base_rounds,
                });
            }
            for (&tk, &tv) in &meta.tokens {
                if tk != life_tok && tk != round_tok && tk != shield_tok && tv > 0 {
                    token_list.push(ef::GcgToken { key: tk, value: tv });
                }
            }
            let guid = self.create_effect_card(controller, card_id, token_list, meta.skills.clone(), messages);
            messages.push(ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::AddCards(ef::GCGMsgAddCards {
                    reason,
                    controller_id: controller,
                    card_guid_list: vec![guid],
                    zone: GCG_ZONE_ON_STAGE,
                    ..Default::default()
                })),
            });
            self.active_effects.push(GcgActiveEffectCard {
                guid,
                card_id,
                controller_id: controller,
                zone: GCG_ZONE_ON_STAGE,
                owner_char_guid: None,
                usages: if shield_pts > 0 && disp_shield_tok == life_tok {
                    shield_pts
                } else {
                    base_usages
                },
                rounds: eff_rounds,
                shield_points: shield_pts,
                shield_token_id: disp_shield_tok,
                has_counter_token,
                stacks: init_stacks,
                max_stacks,
                cards_played_while_active: 0,
                trigger_uses_this_round: Vec::new(),
                saved_dice: Vec::new(),
                recorded_card_id: 0,
                nightsoul: 0,
                triggers: meta.triggers.into(),
                skills: meta.skills,
            });
        }

        pub(super) fn spawn_or_refresh_char_status(
            &mut self,
            controller: u32,
            owner_char_guid: u32,
            card_id: u32,
            override_usages: u32,
            reason: i32,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            let life_tok = self.life_token_id();
            let round_tok = self.round_token_id();
            let shield_tok = self.shield_token_id();
            let counter_tok = self.counter_token_id();
            let meta = self.card_catalog.get(&card_id).cloned().unwrap_or_default();
            let base_usages = if override_usages > 0 {
                override_usages
            } else {
                meta.tokens.get(&life_tok).copied().unwrap_or(0)
            };
            let base_rounds = meta.tokens.get(&round_tok).copied().unwrap_or(0);
            let eff_rounds = if base_rounds == 0 && meta.expires_at_round_end {
                1
            } else {
                base_rounds
            };
            let init_stacks = meta.tokens.get(&counter_tok).copied().unwrap_or(0);
            let has_counter_token = meta.tokens.contains_key(&counter_tok);
            let shield_pts = meta
                .tokens
                .get(&shield_tok)
                .copied()
                .unwrap_or(0)
                .max(meta.triggers.iter().map(|t| t.shield_points).max().unwrap_or(0));
            let disp_shield_tok = if meta.tokens.contains_key(&shield_tok) {
                shield_tok
            } else {
                life_tok
            };
            let is_stackable = meta.stackable
                || (self.token_ids.bond_of_life_id != 0 && card_id == self.token_ids.bond_of_life_id);
            let stack_cap = if meta.max_stacks > 0 {
                meta.max_stacks
            } else if is_stackable {
                u32::MAX
            } else {
                base_usages.max(shield_pts).max(3)
            };
            let init_life = if shield_pts > 0 { shield_pts } else { base_usages };
            let is_freeze_card = (self.token_ids.frozen_status_id != 0
                && card_id == self.token_ids.frozen_status_id)
                || meta.triggers.iter().any(|t| t.timing == "passive_frozen");
            if is_freeze_card {
                self.prepared_skills.retain(|p| p.char_guid != owner_char_guid);
            }

            if let Some(existing) = self.active_effects.iter_mut().find(|c| {
                c.controller_id == controller && c.owner_char_guid == Some(owner_char_guid) && c.card_id == card_id
            }) {
                if shield_pts > 0 {
                    let old = existing.shield_points;
                    let new_val = if is_stackable || meta.stack_field == "shield" {
                        old.saturating_add(shield_pts).min(stack_cap)
                    } else {
                        old.max(shield_pts)
                    };
                    if new_val != old {
                        existing.shield_points = new_val;
                        if existing.shield_token_id == life_tok {
                            existing.usages = new_val;
                        }
                        messages.push(Self::token_change(
                            existing.guid,
                            existing.shield_token_id,
                            reason,
                            old,
                            new_val,
                        ));
                    }
                } else if base_usages > 0 {
                    let old = existing.usages;
                    let new_val = if is_stackable && meta.stack_field != "rounds" && meta.stack_field != "stacks" {
                        old.saturating_add(base_usages).min(stack_cap)
                    } else {
                        old.max(base_usages)
                    };
                    if new_val != old {
                        existing.usages = new_val;
                        messages.push(Self::token_change(existing.guid, life_tok, reason, old, new_val));
                    }
                }
                if is_stackable && meta.stack_field == "stacks" {
                    let old = existing.stacks;
                    let add_s = init_stacks.max(1);
                    let new_s = old.saturating_add(add_s).min(stack_cap);
                    if new_s != old {
                        existing.stacks = new_s;
                        messages.push(Self::token_change(existing.guid, counter_tok, reason, old, new_s));
                    }
                }
                if eff_rounds > 0 {
                    let old = existing.rounds;
                    let new_r = if is_stackable && meta.stack_field == "rounds" {
                        old.saturating_add(eff_rounds).min(stack_cap)
                    } else {
                        old.max(eff_rounds)
                    };
                    if new_r != old {
                        existing.rounds = new_r;
                        if base_rounds > 0 {
                            messages.push(Self::token_change(existing.guid, round_tok, reason, old, new_r));
                        }
                    }
                }
                return;
            }

            let mut token_list = Vec::new();
            if shield_pts > 0 {
                token_list.push(ef::GcgToken {
                    key: disp_shield_tok,
                    value: shield_pts,
                });
                if disp_shield_tok != life_tok && base_usages > 0 {
                    token_list.push(ef::GcgToken {
                        key: life_tok,
                        value: base_usages,
                    });
                }
            } else if base_usages > 0 {
                token_list.push(ef::GcgToken {
                    key: life_tok,
                    value: base_usages,
                });
            }
            if base_rounds > 0 {
                token_list.push(ef::GcgToken {
                    key: round_tok,
                    value: base_rounds,
                });
            }
            if meta.tokens.contains_key(&counter_tok) {
                token_list.push(ef::GcgToken {
                    key: counter_tok,
                    value: init_stacks,
                });
            }
            for (&tk, &tv) in &meta.tokens {
                if tk != life_tok && tk != round_tok && tk != shield_tok && tk != counter_tok && tv > 0 {
                    token_list.push(ef::GcgToken { key: tk, value: tv });
                }
            }
            let guid = self.create_effect_card(controller, card_id, token_list, meta.skills.clone(), messages);
            messages.push(ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::ModifyAdd(ef::GcgMsgModifyAdd {
                    controller_id: controller,
                    owner_card_guid: owner_char_guid,
                    pos: 0,
                    card_guid_list: vec![guid],
                    reason,
                })),
            });
            let bs_actions: Vec<Vec<GcgSkillEffect>> = meta
                .triggers
                .iter()
                .filter(|t| t.timing == "on_battle_start" && !t.actions.is_empty())
                .map(|t| t.actions.clone())
                .collect();
            let prep_skill = if meta.prepared_normal_attack {
                let mut normals = self
                    .chars_of(controller)
                    .iter()
                    .find(|ch| ch.guid == owner_char_guid)
                    .into_iter()
                    .flat_map(|ch| ch.skills.iter().copied())
                    .filter(|&skill_id| {
                        self.operation_skill(skill_id)
                            .is_some_and(|skill| skill.skill_tag == "A")
                    });
                match (normals.next(), normals.next()) {
                    (Some(skill_id), None) => skill_id,
                    _ => 0,
                }
            } else {
                meta.prepared_skill_id
            };
            let init_nightsoul = if meta.is_nightsoul_blessing {
                init_stacks.max(init_life).max(2)
            } else {
                0
            };
            self.active_effects.push(GcgActiveEffectCard {
                guid,
                card_id,
                controller_id: controller,
                zone: 4,
                owner_char_guid: Some(owner_char_guid),
                usages: if shield_pts > 0 && disp_shield_tok == life_tok {
                    shield_pts
                } else {
                    base_usages
                },
                rounds: eff_rounds,
                shield_points: shield_pts,
                shield_token_id: disp_shield_tok,
                has_counter_token,
                stacks: init_stacks,
                max_stacks: if stack_cap == u32::MAX { 99 } else { stack_cap },
                cards_played_while_active: 0,
                trigger_uses_this_round: Vec::new(),
                saved_dice: Vec::new(),
                recorded_card_id: 0,
                nightsoul: init_nightsoul,
                triggers: meta.triggers.into(),
                skills: meta.skills,
            });
            if prep_skill != 0 {
                self.prepared_skills.retain(|p| p.char_guid != owner_char_guid);
                self.prepared_skills.push(GcgPreparedSkill {
                    char_guid: owner_char_guid,
                    skill_id: prep_skill,
                    turns_remaining: 1,
                    status_guid: Some(guid),
                });
            }
            for acts in bs_actions {
                self.execute_skill_effects(controller, owner_char_guid, 0, &acts, &[], 1, messages);
            }
        }

        #[allow(clippy::too_many_arguments)]
        pub(super) fn apply_outgoing_damage_modifiers(
            &mut self,
            attacker_ctrl: u32,
            attacker_guid: u32,
            target_is_active: bool,
            skill_tag: &str,
            is_charged: bool,
            is_plunging: bool,
            damage_element: Option<u32>,
            is_reaction: bool,
            reaction_kind: Option<&str>,
            messages: &mut Vec<ef::GCGMessage>,
        ) -> (u32, bool) {
            let life_tok = self.life_token_id();
            let counter_tok = self.counter_token_id();
            let dendro_core_id = self.token_ids.dendro_core_id;
            let catalyzing_id = self.token_ids.catalyzing_field_id;
            let mut bonus = 0u32;
            let mut doubled = false;
            let mut to_remove = Vec::new();
            let source_is_char = self.chars_of(attacker_ctrl).iter().any(|c| c.guid == attacker_guid);

            let passive_bonus: u32 = {
                let mut pb = 0u32;
                for ch in self.chars_of(attacker_ctrl) {
                    if ch.hp == 0 || ch.guid != attacker_guid {
                        continue;
                    }
                    for &psid in ch.passives.iter() {
                        if let Some(p) = self.passive_skills.get(&psid) {
                            for tr in &p.triggers {
                                if tr.timing != "on_outgoing_damage" || tr.damage_delta <= 0 {
                                    continue;
                                }
                                if tr.skill_filter == "reaction" && !is_reaction {
                                    continue;
                                }
                                if tr.skill_filter != "reaction"
                                    && !Self::skill_matches_filter(
                                        skill_tag,
                                        &tr.skill_filter,
                                        is_charged,
                                        is_plunging,
                                    )
                                {
                                    continue;
                                }
                                if let Some(el_f) = tr.element_filter
                                    && damage_element != Some(el_f)
                                {
                                    continue;
                                }
                                if self.trigger_conditions_met(
                                    attacker_ctrl,
                                    Some(ch.guid),
                                    false,
                                    0,
                                    0,
                                    0,
                                    tr,
                                    None,
                                    reaction_kind,
                                ) {
                                    pb = pb.saturating_add(tr.damage_delta as u32);
                                }
                            }
                        }
                    }
                }
                pb
            };
            bonus = bonus.saturating_add(passive_bonus);

            let count = self.active_effects.len();
            for idx in 0..count {
                let (ctrl, owner, card_id, guid, zone, usages, has_ctr, stacks, uses_vec, triggers) = {
                    let ef = &self.active_effects[idx];
                    (
                        ef.controller_id,
                        ef.owner_char_guid,
                        ef.card_id,
                        ef.guid,
                        ef.zone,
                        ef.usages,
                        ef.has_counter_token,
                        ef.stacks,
                        ef.trigger_uses_this_round.clone(),
                        ef.triggers.clone(),
                    )
                };
                if ctrl != attacker_ctrl {
                    continue;
                }
                if let Some(ow) = owner
                    && ow != attacker_guid
                {
                    continue;
                }
                if dendro_core_id != 0 && card_id == dendro_core_id && usages > 0 && target_is_active {
                    if matches!(damage_element, Some(3 | 4)) {
                        bonus = bonus.saturating_add(2);
                        let ef_card = &mut self.active_effects[idx];
                        let old = ef_card.usages;
                        ef_card.usages -= 1;
                        messages.push(Self::token_change(
                            guid,
                            life_tok,
                            GCG_REASON_EFFECT,
                            old,
                            ef_card.usages,
                        ));
                        if ef_card.usages == 0 {
                            to_remove.push((guid, ctrl, zone, owner));
                        }
                        continue;
                    }
                }
                if catalyzing_id != 0 && card_id == catalyzing_id && usages > 0 && target_is_active {
                    if matches!(damage_element, Some(4 | 6)) {
                        bonus = bonus.saturating_add(1);
                        let ef_card = &mut self.active_effects[idx];
                        let old = ef_card.usages;
                        ef_card.usages -= 1;
                        messages.push(Self::token_change(
                            guid,
                            life_tok,
                            GCG_REASON_EFFECT,
                            old,
                            ef_card.usages,
                        ));
                        if ef_card.usages == 0 {
                            to_remove.push((guid, ctrl, zone, owner));
                        }
                        continue;
                    }
                }

                let mut fired_indices = Vec::new();
                let mut consume_usage = false;
                let mut clear_stacks = false;
                let mut discard_self = false;
                for (tr_idx, tr) in triggers.iter().enumerate() {
                    if tr.timing != "on_outgoing_damage" || (tr.damage_delta <= 0 && !tr.double_damage) {
                        continue;
                    }
                    if Self::trigger_round_limit_reached(uses_vec.get(tr_idx).copied().unwrap_or(0), tr) {
                        continue;
                    }
                    if !source_is_char && owner.is_some() {
                        continue;
                    }
                    if tr.skill_filter == "reaction" && !is_reaction {
                        continue;
                    }
                    if tr.skill_filter != "reaction"
                        && !Self::skill_matches_filter(skill_tag, &tr.skill_filter, is_charged, is_plunging)
                    {
                        continue;
                    }
                    if let Some(el_filter) = tr.element_filter
                        && damage_element != Some(el_filter)
                    {
                        continue;
                    }
                    if !self.trigger_conditions_met(
                        attacker_ctrl,
                        Some(attacker_guid),
                        has_ctr,
                        stacks,
                        usages,
                        0,
                        tr,
                        None,
                        reaction_kind,
                    ) {
                        continue;
                    }
                    if tr.double_damage {
                        doubled = true;
                        fired_indices.push(tr_idx);
                        if tr.consumes_usage {
                            consume_usage = true;
                        }
                        if tr.discard_self_on_trigger {
                            discard_self = true;
                        }
                        continue;
                    }
                    let mult = if tr.per_stack_damage { stacks } else { 1 };
                    if mult == 0 {
                        continue;
                    }
                    bonus = bonus.saturating_add((tr.damage_delta as u32).saturating_mul(mult));
                    fired_indices.push(tr_idx);
                    if tr.consumes_usage {
                        consume_usage = true;
                    }
                    if tr.consume_all_stacks {
                        clear_stacks = true;
                    }
                    if tr.discard_self_on_trigger {
                        discard_self = true;
                    }
                }
                if !fired_indices.is_empty() {
                    let ef_card = &mut self.active_effects[idx];
                    for tr_idx in fired_indices {
                        ef_card.inc_trigger_uses(tr_idx);
                    }
                    if clear_stacks && ef_card.stacks > 0 {
                        let old = ef_card.stacks;
                        ef_card.stacks = 0;
                        messages.push(Self::token_change(guid, counter_tok, GCG_REASON_EFFECT, old, 0));
                    }
                    if discard_self {
                        to_remove.push((guid, ctrl, zone, owner));
                    } else if consume_usage {
                        if ef_card.usages > 0 {
                            let old = ef_card.usages;
                            ef_card.usages -= 1;
                            messages.push(Self::token_change(
                                guid,
                                life_tok,
                                GCG_REASON_EFFECT,
                                old,
                                ef_card.usages,
                            ));
                            if ef_card.usages == 0 {
                                to_remove.push((guid, ctrl, zone, owner));
                            }
                        } else if zone == GCG_ZONE_ON_STAGE || zone == 4 {
                            to_remove.push((guid, ctrl, zone, owner));
                        }
                    }
                }
            }
            for (guid, ctrl, zone, owner) in to_remove {
                self.remove_active_effect_card(guid, ctrl, zone, owner, GCG_REASON_EFFECT, messages);
            }
            (bonus, doubled)
        }

        pub(super) fn apply_incoming_damage_modifiers(
            &mut self,
            defender_ctrl: u32,
            defender_guid: u32,
            mut damage: u32,
            damage_element: Option<u32>,
            is_piercing: bool,
            had_reaction: bool,
            messages: &mut Vec<ef::GCGMessage>,
        ) -> u32 {
            if is_piercing || damage == 0 {
                return damage;
            }
            let life_tok = self.life_token_id();
            let mut to_remove = Vec::new();

            let count = self.active_effects.len();
            for idx in 0..count {
                let (ctrl, owner, guid, zone, usages, has_ctr, stacks, uses_vec, triggers) = {
                    let ef = &self.active_effects[idx];
                    (
                        ef.controller_id,
                        ef.owner_char_guid,
                        ef.guid,
                        ef.zone,
                        ef.usages,
                        ef.has_counter_token,
                        ef.stacks,
                        ef.trigger_uses_this_round.clone(),
                        ef.triggers.clone(),
                    )
                };
                if damage == 0 || ctrl != defender_ctrl {
                    continue;
                }
                if let Some(ow) = owner
                    && ow != defender_guid
                {
                    continue;
                }
                let mut fired_indices = Vec::new();
                let mut consume_usage = false;
                let mut discard_self = false;
                let mut immune = false;
                for (tr_idx, tr) in triggers.iter().enumerate() {
                    if tr.timing != "on_incoming_damage" {
                        continue;
                    }
                    if Self::trigger_round_limit_reached(uses_vec.get(tr_idx).copied().unwrap_or(0), tr) {
                        continue;
                    }
                    if !self.trigger_conditions_met(
                        defender_ctrl,
                        Some(defender_guid),
                        has_ctr,
                        stacks,
                        usages,
                        0,
                        tr,
                        damage_element,
                        None,
                    ) {
                        continue;
                    }
                    if tr.immune_all_damage {
                        if let Some(el_f) = tr.element_filter {
                            if damage_element == Some(el_f) {
                                immune = true;
                            }
                        } else {
                            immune = true;
                            if had_reaction && tr.ward_element.is_some() {
                                consume_usage = true;
                            }
                        }
                        continue;
                    }
                    if tr.damage_delta < 0 {
                        if tr.requires_min_damage > 0 && damage < tr.requires_min_damage {
                            continue;
                        }
                        damage = damage.saturating_sub(tr.damage_delta.unsigned_abs());
                        fired_indices.push(tr_idx);
                        if tr.consumes_usage {
                            consume_usage = true;
                        }
                        if tr.discard_self_on_trigger {
                            discard_self = true;
                        }
                    }
                }
                if immune {
                    damage = 0;
                }
                if !fired_indices.is_empty() || consume_usage || discard_self {
                    let ef_card = &mut self.active_effects[idx];
                    for tr_idx in fired_indices {
                        ef_card.inc_trigger_uses(tr_idx);
                    }
                    if discard_self {
                        to_remove.push((guid, ctrl, zone, owner));
                    } else if consume_usage {
                        if ef_card.usages > 0 {
                            let old = ef_card.usages;
                            ef_card.usages -= 1;
                            messages.push(Self::token_change(
                                guid,
                                life_tok,
                                GCG_REASON_EFFECT_DAMAGE,
                                old,
                                ef_card.usages,
                            ));
                            if ef_card.usages == 0 {
                                to_remove.push((guid, ctrl, zone, owner));
                            }
                        } else if zone == GCG_ZONE_ON_STAGE || zone == 4 {
                            to_remove.push((guid, ctrl, zone, owner));
                        }
                    }
                }
            }
            for ef_card in &mut self.active_effects {
                if damage == 0 || ef_card.controller_id != defender_ctrl || ef_card.shield_points == 0 {
                    continue;
                }
                if let Some(owner) = ef_card.owner_char_guid
                    && owner != defender_guid
                {
                    continue;
                }
                let absorbed = damage.min(ef_card.shield_points);
                damage -= absorbed;
                let old = ef_card.shield_points;
                ef_card.shield_points -= absorbed;
                let sh_tok = if ef_card.shield_token_id != 0 {
                    ef_card.shield_token_id
                } else {
                    life_tok
                };
                if sh_tok == life_tok {
                    ef_card.usages = ef_card.shield_points;
                }
                messages.push(Self::token_change(
                    ef_card.guid,
                    sh_tok,
                    GCG_REASON_EFFECT_DAMAGE,
                    old,
                    ef_card.shield_points,
                ));
                if ef_card.shield_points == 0
                    && ef_card.zone != GCG_ZONE_SUMMON
                    && !self
                        .prepared_skills
                        .iter()
                        .any(|skill| skill.status_guid == Some(ef_card.guid))
                {
                    to_remove.push((
                        ef_card.guid,
                        ef_card.controller_id,
                        ef_card.zone,
                        ef_card.owner_char_guid,
                    ));
                }
            }
            for (guid, ctrl, zone, owner) in to_remove {
                self.remove_active_effect_card(guid, ctrl, zone, owner, GCG_REASON_EFFECT_DAMAGE, messages);
            }
            if defender_ctrl == PLAYER_CONTROLLER {
                damage = self.reduce_damage_with_food(defender_guid, damage, messages);
                damage = self.absorb_damage_with_shields(damage, messages);
            }
            damage
        }

        pub(super) fn try_trigger_rebirth(
            &mut self,
            defender_ctrl: u32,
            target_idx: usize,
            messages: &mut Vec<ef::GCGMessage>,
        ) -> bool {
            let target_guid = self.chars_of(defender_ctrl)[target_idx].guid;
            let found = self.active_effects.iter().find_map(|ef| {
                if ef.controller_id != defender_ctrl || ef.owner_char_guid != Some(target_guid) {
                    return None;
                }
                ef.triggers
                    .iter()
                    .find(|t| t.timing == "on_would_be_defeated")
                    .map(|t| {
                        (
                            ef.guid,
                            ef.zone,
                            t.rebirth_heal_hp.max(1),
                            t.rebirth_infusion,
                            t.rebirth_dmg_bonus,
                        )
                    })
            });
            let Some((ef_guid, zone, heal_hp, post_infusion, post_dmg)) = found else {
                return false;
            };
            self.remove_active_effect_card(
                ef_guid,
                defender_ctrl,
                zone,
                Some(target_guid),
                GCG_REASON_REVIVE_WHEN_DEATH,
                messages,
            );
            let new_hp = {
                let ch = &mut self.chars_of_mut(defender_ctrl)[target_idx];
                ch.hp = heal_hp.min(ch.max_hp).max(1);
                ch.hp
            };
            messages.push(Self::token_change(
                target_guid,
                GCG_TOKEN_HP,
                GCG_REASON_REVIVE_WHEN_DEATH,
                0,
                new_hp,
            ));

            if post_infusion.is_some() || post_dmg > 0 {
                let mut post_triggers = Vec::new();
                if let Some(el) = post_infusion {
                    post_triggers.push(GcgTriggeredEffect {
                        timing: "passive_infusion".into(),
                        infusion_element: Some(el),
                        ..Default::default()
                    });
                }
                if post_dmg > 0 {
                    post_triggers.push(GcgTriggeredEffect {
                        timing: "on_outgoing_damage".into(),
                        damage_delta: post_dmg as i32,
                        element_filter: post_infusion,
                        skill_filter: "any".into(),
                        ..Default::default()
                    });
                }
                self.active_effects.push(GcgActiveEffectCard {
                    guid: self.next_card_guid,
                    card_id: 0,
                    controller_id: defender_ctrl,
                    zone: 4,
                    owner_char_guid: Some(target_guid),
                    usages: 0,
                    rounds: 0,
                    shield_points: 0,
                    shield_token_id: self.life_token_id(),
                    has_counter_token: false,
                    stacks: 0,
                    max_stacks: 0,
                    cards_played_while_active: 0,
                    trigger_uses_this_round: Vec::new(),
                    saved_dice: Vec::new(),
                    recorded_card_id: 0,
                    nightsoul: 0,
                    triggers: post_triggers.into(),
                    skills: Vec::new(),
                });
                self.next_card_guid += 1;
            }
            true
        }

        pub(super) fn check_shatter_freeze(
            &mut self,
            defender_ctrl: u32,
            defender_guid: u32,
            damage_element: Option<u32>,
            messages: &mut Vec<ef::GCGMessage>,
        ) -> u32 {
            if !matches!(damage_element, Some(0 | 3)) {
                return 0;
            }
            let frozen_id = self.token_ids.frozen_status_id;
            let found = self
                .active_effects
                .iter()
                .find(|c| {
                    c.controller_id == defender_ctrl
                        && c.owner_char_guid == Some(defender_guid)
                        && (c.card_id == frozen_id || c.triggers.iter().any(|t| t.timing == "passive_frozen"))
                })
                .map(|c| (c.guid, c.controller_id, c.zone, c.owner_char_guid));
            if let Some((guid, ctrl, zone, owner)) = found {
                self.remove_active_effect_card(guid, ctrl, zone, owner, GCG_REASON_EFFECT_DAMAGE, messages);
                return 2;
            }
            0
        }

        pub(super) fn apply_reaction_aftermath(
            &mut self,
            attacker_ctrl: u32,
            defender_ctrl: u32,
            target_idx: usize,
            source_guid: u32,
            rule: &GcgReactionRule,
            swirled_aura: Option<u32>,
            depth: u8,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            if self.finished {
                return;
            }
            if rule.freeze_status_id != 0 {
                if let Some(target_guid) = self
                    .chars_of(defender_ctrl)
                    .get(target_idx)
                    .filter(|c| c.hp > 0)
                    .map(|c| c.guid)
                {
                    self.spawn_or_refresh_char_status(
                        defender_ctrl,
                        target_guid,
                        rule.freeze_status_id,
                        0,
                        GCG_REASON_EFFECT,
                        messages,
                    );
                }
            }
            if rule.shield_status_id != 0 && rule.shield_points > 0 {
                self.spawn_or_refresh_combat_status(
                    attacker_ctrl,
                    rule.shield_status_id,
                    rule.shield_points,
                    rule.shield_max.max(2),
                    GCG_REASON_EFFECT,
                    messages,
                );
            }
            if rule.spawn_onstage_id != 0 {
                let bloom_override = if rule.spawn_onstage_id == self.token_ids.dendro_core_id {
                    self.active_effects.iter().find_map(|ef| {
                        (ef.controller_id == attacker_ctrl)
                            .then(|| {
                                ef.triggers.iter().find_map(|t| {
                                    (t.transform_bloom_to_summon_id != 0).then_some(t.transform_bloom_to_summon_id)
                                })
                            })
                            .flatten()
                    })
                } else {
                    None
                };
                if let Some(bountiful_summon_id) = bloom_override {
                    self.spawn_or_refresh_summon(
                        attacker_ctrl,
                        bountiful_summon_id,
                        2,
                        3,
                        GCG_REASON_EFFECT,
                        messages,
                    );
                } else {
                    self.spawn_or_refresh_combat_status(
                        attacker_ctrl,
                        rule.spawn_onstage_id,
                        rule.spawn_onstage_usages.max(1),
                        rule.spawn_onstage_max.max(2),
                        GCG_REASON_EFFECT,
                        messages,
                    );
                }
            }
            if rule.spawn_summon_id != 0 {
                self.spawn_or_refresh_summon(
                    attacker_ctrl,
                    rule.spawn_summon_id,
                    rule.spawn_summon_usages.max(1),
                    rule.spawn_summon_max.max(2),
                    GCG_REASON_EFFECT,
                    messages,
                );
            }
            if rule.piercing_standby > 0 {
                self.deal_piercing_to_team(
                    defender_ctrl,
                    Some(target_idx),
                    source_guid,
                    rule.skill_id,
                    rule.piercing_standby,
                    messages,
                );
            }
            if rule.swirl_standby_dmg > 0
                && let Some(swirl_elem) = swirled_aura
                && depth < MAX_TRIGGER_DEPTH
            {
                let standby_indices: Vec<usize> = (0..self.chars_of(defender_ctrl).len())
                    .filter(|&i| i != target_idx && self.chars_of(defender_ctrl)[i].hp > 0)
                    .collect();
                for idx in standby_indices {
                    if self.finished {
                        break;
                    }
                    self.deal_universal_damage(
                        attacker_ctrl,
                        defender_ctrl,
                        idx,
                        source_guid,
                        rule.skill_id,
                        rule.swirl_standby_dmg,
                        Some(swirl_elem),
                        "reaction",
                        false,
                        false,
                        false,
                        depth + 1,
                        messages,
                    );
                }
            }
            if depth < MAX_TRIGGER_DEPTH {
                let rk = (!rule.kind.is_empty()).then_some(rule.kind.as_str());
                self.fire_timed_triggers_full(
                    attacker_ctrl,
                    "on_after_reaction",
                    None,
                    None,
                    rk,
                    None,
                    false,
                    depth + 1,
                    messages,
                );
            }
        }

        pub(super) fn deal_piercing_to_single(
            &mut self,
            defender_ctrl: u32,
            target_idx: usize,
            source_guid: u32,
            skill_id: u32,
            amount: u32,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            if amount == 0 || self.finished {
                return;
            }
            if self.chars_of(defender_ctrl).get(target_idx).is_none_or(|c| c.hp == 0) {
                return;
            }
            let (guid, old_hp, new_hp) = {
                let ch = &mut self.chars_of_mut(defender_ctrl)[target_idx];
                let old = ch.hp;
                ch.hp = old.saturating_sub(amount);
                (ch.guid, old, ch.hp)
            };
            messages.push(ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::SkillResult(ef::GCGMsgSkillResult {
                    damage: amount,
                    damage_element: 0,
                    target_card_guid: guid,
                    detail_list: vec![ef::GcgDamageDetail {
                        card_guid: source_guid,
                        skill_id,
                    }],
                    skill_id,
                    ..Default::default()
                })),
            });
            if old_hp != new_hp {
                messages.push(Self::token_change(
                    guid,
                    GCG_TOKEN_HP,
                    GCG_REASON_EFFECT_DAMAGE,
                    old_hp,
                    new_hp,
                ));
            }
            self.handle_character_after_hit(defender_ctrl, target_idx, None, messages);
        }

        pub(super) fn deal_piercing_to_team(
            &mut self,
            defender_ctrl: u32,
            exclude_idx: Option<usize>,
            source_guid: u32,
            skill_id: u32,
            amount: u32,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            if amount == 0 || self.finished {
                return;
            }
            let targets: Vec<usize> = (0..self.chars_of(defender_ctrl).len())
                .filter(|&i| exclude_idx != Some(i) && self.chars_of(defender_ctrl)[i].hp > 0)
                .collect();
            for idx in targets {
                if self.finished {
                    break;
                }
                self.deal_piercing_to_single(defender_ctrl, idx, source_guid, skill_id, amount, messages);
            }
        }

        pub(super) fn permanent_aura_of(&self, controller: u32, char_guid: u32) -> Option<u32> {
            for ef in &self.active_effects {
                if ef.controller_id == controller && ef.owner_char_guid == Some(char_guid) {
                    for tr in ef.triggers.iter() {
                        if let Some(el) = tr.permanent_aura_element {
                            return Some(el);
                        }
                    }
                }
            }
            if let Some(ch) = self
                .chars_of(controller)
                .iter()
                .find(|c| c.guid == char_guid && c.hp > 0)
            {
                for &psid in ch.passives.iter() {
                    if let Some(p) = self.passive_skills.get(&psid) {
                        for tr in &p.triggers {
                            if let Some(el) = tr.permanent_aura_element {
                                return Some(el);
                            }
                        }
                    }
                }
            }
            None
        }

        pub(super) fn reaction_from_aura<'a>(
            rules: &'a GcgElementalRules,
            auras: &BTreeSet<u32>,
            element: u32,
        ) -> Option<(u32, &'a GcgReactionRule)> {
            auras
                .iter()
                .filter_map(|&aura| {
                    rules
                        .reactions
                        .iter()
                        .find(|rule| rule.elements == [aura, element] || rule.elements == [element, aura])
                        .map(|rule| (aura, rule))
                })
                .max_by_key(|(aura, _)| *aura == rules.priority_aura)
        }

        #[allow(clippy::too_many_arguments)]
        pub(super) fn deal_universal_damage(
            &mut self,
            attacker_ctrl: u32,
            defender_ctrl: u32,
            target_idx: usize,
            source_guid: u32,
            skill_id: u32,
            base_damage: u32,
            damage_element: Option<u32>,
            skill_tag: &str,
            is_charged: bool,
            is_plunging: bool,
            emit_use_skill: bool,
            depth: u8,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            if self.finished || base_damage == 0 {
                return;
            }
            let Some(target_guid) = self
                .chars_of(defender_ctrl)
                .get(target_idx)
                .filter(|c| c.hp > 0)
                .map(|c| c.guid)
            else {
                return;
            };
            let previous_hp = self.chars_of(defender_ctrl)[target_idx].hp;
            let target_is_active = target_idx == self.active_idx_of(defender_ctrl);

            if emit_use_skill {
                Self::start_skill(source_guid, skill_id, messages);
            }

            let ward_aura_elem: Option<u32> = self.active_effects.iter().find_map(|ef| {
                if ef.controller_id == defender_ctrl && ef.owner_char_guid == Some(target_guid) && ef.usages > 0 {
                    ef.triggers.iter().find_map(|t| t.ward_element)
                } else {
                    None
                }
            });
            let (mut total_dmg, aura_change, mut reaction_rule, swirled_aura) = {
                let rules = self.elemental_rules.clone();
                let target = &mut self.chars_of_mut(defender_ctrl)[target_idx];
                let mut dmg = base_damage;
                let mut aura_msg = None;
                let mut rx_rule: Option<GcgReactionRule> = None;
                let mut swirled: Option<u32> = None;
                if let (Some(rules), Some(elem)) = (rules.as_ref(), damage_element) {
                    let candidate = Self::reaction_from_aura(rules, &target.elemental_aura, elem)
                        .map(|(aura, rule)| (aura, rule.clone()));
                    if let Some((aura, rule)) = candidate {
                        if (rule.damage_bonus.is_some() || !rule.kind.is_empty())
                            && let Some(&token_type) = rules.aura_tokens.get(&aura)
                        {
                            target.elemental_aura.remove(&aura);
                            dmg = dmg.saturating_add(rule.damage_bonus.unwrap_or(0));
                            swirled = Some(aura);
                            rx_rule = Some(rule);
                            aura_msg = Some(ef::GCGMsgTokenChange {
                                card_guid: target.guid,
                                token_type,
                                reason: GCG_REASON_EFFECT,
                                old_value: 1,
                                new_value: 0,
                            });
                        }
                    } else if let Some(wa) = ward_aura_elem
                        && let Some(rule) = rules
                            .reactions
                            .iter()
                            .find(|r| r.elements == [wa, elem] || r.elements == [elem, wa])
                            .cloned()
                        && (rule.damage_bonus.is_some() || !rule.kind.is_empty())
                    {
                        swirled = Some(wa);
                        rx_rule = Some(rule);
                    } else if let Some(&token_type) = rules.aura_tokens.get(&elem)
                        && ward_aura_elem.is_none()
                        && target.elemental_aura.insert(elem)
                    {
                        aura_msg = Some(ef::GCGMsgTokenChange {
                            card_guid: target.guid,
                            token_type,
                            reason: GCG_REASON_EFFECT,
                            old_value: 0,
                            new_value: 1,
                        });
                    }
                }
                (dmg, aura_msg, rx_rule, swirled)
            };
            if let (Some(rule), Some(aura), Some(elem)) = (reaction_rule.as_mut(), swirled_aura, damage_element) {
                self.apply_moonsign_reaction_conversion(attacker_ctrl, rule, aura, elem);
            }
            let reaction_kind_owned = reaction_rule.as_ref().map(|r| r.kind.clone()).filter(|s| !s.is_empty());

            total_dmg = total_dmg.saturating_add(self.check_shatter_freeze(
                defender_ctrl,
                target_guid,
                damage_element,
                messages,
            ));

            total_dmg = total_dmg.saturating_add(self.consume_element_damage_bonus(
                attacker_ctrl,
                damage_element,
                messages,
            ));
            let (out_bonus, out_doubled) = self.apply_outgoing_damage_modifiers(
                attacker_ctrl,
                source_guid,
                target_is_active,
                skill_tag,
                is_charged,
                is_plunging,
                damage_element,
                reaction_rule.is_some(),
                reaction_kind_owned.as_deref(),
                messages,
            );
            total_dmg = total_dmg.saturating_add(out_bonus);
            if out_doubled {
                total_dmg = total_dmg.saturating_mul(2);
            }

            total_dmg = self.apply_incoming_damage_modifiers(
                defender_ctrl,
                target_guid,
                total_dmg,
                damage_element,
                false,
                reaction_rule.is_some(),
                messages,
            );

            if let Some(change) = aura_change {
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::TokenChange(change)),
                });
            }
            if let Some(rule) = &reaction_rule {
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::ReactionBegin(ef::GcgMsgReactionBegin {
                        skill_id: rule.skill_id,
                        card_guid: target_guid,
                    })),
                });
            }
            let new_hp = {
                let ch = &mut self.chars_of_mut(defender_ctrl)[target_idx];
                ch.hp = ch.hp.saturating_sub(total_dmg);
                ch.hp
            };
            messages.push(ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::SkillResult(ef::GCGMsgSkillResult {
                    damage: total_dmg,
                    damage_element: damage_element.unwrap_or_default(),
                    target_card_guid: target_guid,
                    detail_list: vec![ef::GcgDamageDetail {
                        card_guid: source_guid,
                        skill_id,
                    }],
                    skill_id,
                    ..Default::default()
                })),
            });
            if previous_hp != new_hp {
                messages.push(Self::token_change(
                    target_guid,
                    GCG_TOKEN_HP,
                    GCG_REASON_EFFECT_DAMAGE,
                    previous_hp,
                    new_hp,
                ));
            }
            if let Some(rule) = &reaction_rule {
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::ReactionEnd(ef::GcgMsgReactionEnd {
                        skill_id: rule.skill_id,
                    })),
                });
            }

            if new_hp > 0
                && let Some(perm_el) = self.permanent_aura_of(defender_ctrl, target_guid)
                && let Some(rules) = self.elemental_rules.clone()
                && let Some(&token_type) = rules.aura_tokens.get(&perm_el)
            {
                let target = &mut self.chars_of_mut(defender_ctrl)[target_idx];
                if target.elemental_aura.insert(perm_el) {
                    messages.push(Self::token_change(target.guid, token_type, GCG_REASON_EFFECT, 0, 1));
                }
            }

            let force_switch = reaction_rule
                .as_ref()
                .and_then(|r| r.force_switch.then_some(r.skill_id));
            if let Some(rule) = &reaction_rule {
                self.apply_reaction_aftermath(
                    attacker_ctrl,
                    defender_ctrl,
                    target_idx,
                    source_guid,
                    rule,
                    swirled_aura,
                    depth,
                    messages,
                );
            }

            if defender_ctrl == PLAYER_CONTROLLER {
                self.heal_after_damage(target_idx, previous_hp, messages);
            }
            if previous_hp > new_hp && new_hp > 0 && depth < MAX_TRIGGER_DEPTH {
                self.fire_timed_triggers(
                    defender_ctrl,
                    "on_after_damage_taken",
                    Some(target_guid),
                    damage_element,
                    depth + 1,
                    messages,
                );
            }

            let mut died = self.chars_of(defender_ctrl)[target_idx].hp == 0;
            if died && self.try_trigger_rebirth(defender_ctrl, target_idx, messages) {
                died = false;
            }
            self.handle_character_after_hit(defender_ctrl, target_idx, force_switch, messages);
            if died && !self.finished && depth < MAX_TRIGGER_DEPTH {
                self.fire_timed_triggers(
                    attacker_ctrl,
                    "on_defeat_enemy",
                    Some(source_guid),
                    None,
                    depth + 1,
                    messages,
                );
            }
        }

        pub(super) fn handle_character_after_hit(
            &mut self,
            defender_ctrl: u32,
            target_idx: usize,
            force_switch: Option<u32>,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            if self.finished {
                return;
            }
            let active_idx = self.active_idx_of(defender_ctrl);
            let was_active = target_idx == active_idx;
            let (target_guid, hp) = {
                let ch = &self.chars_of(defender_ctrl)[target_idx];
                (ch.guid, ch.hp)
            };
            if hp == 0 && self.try_trigger_rebirth(defender_ctrl, target_idx, messages) {
                return;
            }
            if hp > 0 {
                if was_active
                    && let Some(reaction_skill) = force_switch
                    && !self.is_immune_control_and_force_switch(defender_ctrl, target_guid)
                {
                    let team = self.chars_of(defender_ctrl);
                    if let Some(next_idx) = (1..team.len())
                        .map(|off| (active_idx + off) % team.len())
                        .find(|&i| team[i].hp > 0)
                    {
                        let next_guid = team[next_idx].guid;
                        self.prepared_skills.retain(|p| p.char_guid != target_guid);
                        self.set_active_idx(defender_ctrl, next_idx);
                        messages.push(ef::GCGMessage {
                            message: Some(ef::GCGMessagePayload::SelectOnStageByEffect(
                                ef::GcgMsgSelectOnStageByEffect {
                                    skill_id: reaction_skill,
                                    card_guid: next_guid,
                                    controller_id: defender_ctrl,
                                },
                            )),
                        });
                        self.fire_timed_triggers(
                            defender_ctrl,
                            "on_switch_in",
                            Some(next_guid),
                            None,
                            2,
                            messages,
                        );
                        self.fire_timed_triggers(
                            Self::opponent_of(defender_ctrl),
                            "on_opponent_switch",
                            None,
                            None,
                            2,
                            messages,
                        );
                    }
                }
                return;
            }

            if defender_ctrl == PLAYER_CONTROLLER {
                self.player_char_died_this_round = true;
            } else {
                self.ai_char_died_this_round = true;
            }
            self.fire_timed_triggers(defender_ctrl, "on_char_die", Some(target_guid), None, 2, messages);
            let dead_attachments: Vec<(u32, u32, i32, Option<u32>, bool)> = self
                .active_effects
                .iter()
                .filter(|c| c.controller_id == defender_ctrl && c.owner_char_guid == Some(target_guid))
                .map(|c| {
                    let is_eq = self.equipment_card_slots.contains_key(&c.card_id);
                    (c.guid, c.controller_id, c.zone, c.owner_char_guid, is_eq)
                })
                .collect();
            for (guid, ctrl, zone, owner, is_eq) in dead_attachments {
                self.remove_active_effect_card(guid, ctrl, zone, owner, 8, messages);
                if is_eq {
                    self.fire_timed_triggers(ctrl, "on_equipment_discard", owner, None, 2, messages);
                }
            }
            self.prepared_skills.retain(|p| p.char_guid != target_guid);

            messages.push(ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::CharDie(ef::GCGMsgCharDie {
                    controller_id: defender_ctrl,
                    card_guid: target_guid,
                })),
            });
            let attacker_ctrl = Self::opponent_of(defender_ctrl);
            let alive_indices: Vec<usize> = self
                .chars_of(defender_ctrl)
                .iter()
                .enumerate()
                .filter(|(_, c)| c.hp > 0)
                .map(|(i, _)| i)
                .collect();
            if alive_indices.is_empty() {
                self.finished = true;
                self.player_won = defender_ctrl == AI_CONTROLLER;
                self.phase = GCG_PHASE_FIN;
                return;
            }
            self.fire_timed_triggers(attacker_ctrl, "on_enemy_defeat", None, None, 2, messages);
            if !was_active {
                return;
            }
            if defender_ctrl == PLAYER_CONTROLLER && alive_indices.len() > 1 {
                self.pending_die_switch = true;
                self.phase = GCG_PHASE_DIE;
            } else {
                let next = if defender_ctrl == AI_CONTROLLER {
                    self.choose_ai_replacement(&alive_indices)
                } else {
                    alive_indices[0]
                };
                let next_guid = self.chars_of(defender_ctrl)[next].guid;
                self.set_active_idx(defender_ctrl, next);
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::SelectOnStage(ef::GCGMsgSelectOnStage {
                        reason: GCG_REASON_DIE_ONSTAGE,
                        controller_id: defender_ctrl,
                        card_guid: next_guid,
                    })),
                });
            }
        }

        #[allow(clippy::too_many_arguments)]
        pub(super) fn start_discover(
            &mut self,
            controller: u32,
            source_card_id: u32,
            source_skill_id: u32,
            source_guid: u32,
            target_char_guid: Option<u32>,
            pool: &[u32],
            count: u32,
            mode: &str,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            if pool.is_empty() || self.finished {
                return;
            }
            let mut shuffled = pool.to_vec();
            shuffled.shuffle(self.effect_rng());
            let pick_n = (count.max(1) as usize).min(shuffled.len());
            shuffled.truncate(pick_n);

            if controller == AI_CONTROLLER {
                let chosen_id = self.choose_best_ai_discover(&shuffled, mode);
                self.resolve_discover_choice(
                    AI_CONTROLLER,
                    0,
                    chosen_id,
                    source_guid,
                    target_char_guid,
                    mode,
                    messages,
                );
                return;
            }

            let mut candidates = Vec::with_capacity(shuffled.len());
            for &cid in &shuffled {
                let meta = self.card_catalog.get(&cid).cloned().unwrap_or_default();
                let mut token_list = Vec::new();
                for (&tk, &tv) in &meta.tokens {
                    if tv > 0 {
                        token_list.push(ef::GcgToken { key: tk, value: tv });
                    }
                }
                let guid = self.create_effect_card(PLAYER_CONTROLLER, cid, token_list, meta.skills, messages);
                candidates.push((guid, cid));
            }
            self.next_discover_id += 1;
            let discover_id = self.next_discover_id;
            self.pending_discover = Some(GcgPendingDiscover {
                discover_id,
                source_card_id,
                source_skill_id,
                source_guid,
                target_char_guid,
                pool: pool.to_vec(),
                count: count.max(1),
                mode: mode.to_string(),
                candidates,
                new_turn_after: false,
            });
            self.phase = GCG_PHASE_DISCOVER;
        }

        pub(super) fn queue_discover_phase_if_pending(
            &self,
            followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>,
        ) -> bool {
            let Some(ref disc) = self.pending_discover else {
                return false;
            };
            let guid_list: Vec<u32> = disc.candidates.iter().map(|&(g, _)| g).collect();
            followup.push((
                GCG_ACTION_NEXT_PHASE,
                vec![ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::PhaseChange(ef::GCGMsgPhaseChange {
                        discover_detail: Some(ef::GcgDiscoverDetail {
                            discover: Some(ef::GcgDiscover {
                                discover_id: disc.discover_id,
                                extra_info: 0,
                                config_id: if disc.source_card_id != 0 {
                                    disc.source_card_id
                                } else {
                                    disc.source_skill_id
                                },
                                discover_flag: false,
                                flag: false,
                                guid_list,
                            }),
                        }),
                        phase_group: GCG_PHASE_DISCOVER,
                        allow_controller_list: vec![bf::Uint32Pair {
                            key: PLAYER_CONTROLLER,
                            value: 1,
                        }],
                        phase_type: GCG_PHASE_DISCOVER,
                    })),
                }],
            ));
            true
        }

        #[allow(clippy::too_many_arguments)]
        pub(super) fn resolve_discover_choice(
            &mut self,
            controller: u32,
            chosen_guid: u32,
            chosen_card_id: u32,
            source_guid: u32,
            target_char_guid: Option<u32>,
            mode: &str,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            match mode {
                "summon" => {
                    self.spawn_or_refresh_summon(controller, chosen_card_id, 0, 0, GCG_REASON_DISCOVER, messages);
                }
                "create_support" => {
                    self.create_support_card(
                        controller,
                        chosen_card_id,
                        (chosen_guid != 0).then_some(chosen_guid),
                        GCG_REASON_DISCOVER,
                        messages,
                    );
                }
                "execute_effect" => {
                    if let Some(meta) = self.card_catalog.get(&chosen_card_id).cloned() {
                        let targets: Vec<u32> = target_char_guid.into_iter().collect();
                        let ev_skill = meta.skills.first().copied().unwrap_or(0);
                        if !meta.effects.is_empty() {
                            self.execute_skill_effects(
                                controller,
                                source_guid,
                                ev_skill,
                                &meta.effects,
                                &targets,
                                1,
                                messages,
                            );
                        } else if !meta.triggers.is_empty() {
                            let tguid = target_char_guid
                                .unwrap_or_else(|| self.chars_of(controller)[self.active_idx_of(controller)].guid);
                            self.spawn_or_refresh_char_status(
                                controller,
                                tguid,
                                chosen_card_id,
                                0,
                                GCG_REASON_DISCOVER,
                                messages,
                            );
                        }
                    }
                }
                _ => {
                    if self.hand_of(controller).len() < MAX_HAND_SIZE {
                        let guid = if chosen_guid != 0 {
                            chosen_guid
                        } else {
                            let skills = self
                                .card_catalog
                                .get(&chosen_card_id)
                                .map(|m| m.skills.clone())
                                .unwrap_or_default();
                            self.create_effect_card(controller, chosen_card_id, Vec::new(), skills, messages)
                        };
                        if !self.created_card_skills.contains_key(&chosen_card_id) {
                            let skills = self
                                .card_catalog
                                .get(&chosen_card_id)
                                .map(|m| m.skills.clone())
                                .unwrap_or_default();
                            Arc::make_mut(&mut self.created_card_skills).insert(chosen_card_id, skills);
                        }
                        self.hand_of_mut(controller).push(guid);
                        messages.push(ef::GCGMessage {
                            message: Some(ef::GCGMessagePayload::AddCards(ef::GCGMsgAddCards {
                                reason: GCG_REASON_DISCOVER,
                                controller_id: controller,
                                card_guid_list: vec![guid],
                                zone: GCG_ZONE_HAND,
                                ..Default::default()
                            })),
                        });
                        self.notify_non_initial_card_added_to_hand(controller, chosen_card_id, 1, messages);
                    }
                }
            }
            self.fire_timed_triggers(controller, "on_after_discover", None, None, 1, messages);
        }

        #[allow(clippy::too_many_arguments)]
        pub(super) fn execute_skill_effects(
            &mut self,
            controller: u32,
            source_guid: u32,
            skill_id: u32,
            effects: &[GcgSkillEffect],
            selected_targets: &[u32],
            depth: u8,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            let enemy = Self::opponent_of(controller);
            for effect in effects {
                if self.finished {
                    break;
                }
                match effect {
                    GcgSkillEffect::HealAllies { amount } => {
                        let guids: Vec<u32> = self
                            .chars_of(controller)
                            .iter()
                            .filter(|c| c.hp > 0)
                            .map(|c| c.guid)
                            .collect();
                        let mut healed = Vec::new();
                        for g in guids {
                            if self.heal_character_respecting_bond(controller, g, *amount, messages) {
                                healed.push(g);
                            }
                        }
                        if depth < MAX_TRIGGER_DEPTH {
                            for g in healed {
                                self.fire_timed_triggers(
                                    controller,
                                    "on_after_heal",
                                    Some(g),
                                    None,
                                    depth + 1,
                                    messages,
                                );
                            }
                        }
                    }
                    GcgSkillEffect::HealSelf { amount } => {
                        let target_guid = if self.chars_of(controller).iter().any(|c| c.guid == source_guid) {
                            source_guid
                        } else {
                            self.chars_of(controller)[self.active_idx_of(controller)].guid
                        };
                        if self.heal_character_respecting_bond(controller, target_guid, *amount, messages)
                            && depth < MAX_TRIGGER_DEPTH
                        {
                            self.fire_timed_triggers(
                                controller,
                                "on_after_heal",
                                Some(target_guid),
                                None,
                                depth + 1,
                                messages,
                            );
                        }
                    }
                    GcgSkillEffect::HealActive { amount } => {
                        let target_guid = self.chars_of(controller)[self.active_idx_of(controller)].guid;
                        if self.heal_character_respecting_bond(controller, target_guid, *amount, messages)
                            && depth < MAX_TRIGGER_DEPTH
                        {
                            self.fire_timed_triggers(
                                controller,
                                "on_after_heal",
                                Some(target_guid),
                                None,
                                depth + 1,
                                messages,
                            );
                        }
                    }
                    GcgSkillEffect::HealStandby { amount } => {
                        let active = self.active_idx_of(controller);
                        let guids: Vec<u32> = self
                            .chars_of(controller)
                            .iter()
                            .enumerate()
                            .filter(|&(i, c)| i != active && c.hp > 0)
                            .map(|(_, c)| c.guid)
                            .collect();
                        let mut healed = Vec::new();
                        for g in guids {
                            if self.heal_character_respecting_bond(controller, g, *amount, messages) {
                                healed.push(g);
                            }
                        }
                        if depth < MAX_TRIGGER_DEPTH {
                            for g in healed {
                                self.fire_timed_triggers(
                                    controller,
                                    "on_after_heal",
                                    Some(g),
                                    None,
                                    depth + 1,
                                    messages,
                                );
                            }
                        }
                    }
                    GcgSkillEffect::HealMostInjured { amount } => {
                        let target_guid = self
                            .chars_of(controller)
                            .iter()
                            .filter(|c| c.hp > 0 && c.hp < c.max_hp)
                            .max_by_key(|c| c.max_hp.saturating_sub(c.hp))
                            .map(|c| c.guid);
                        if let Some(g) = target_guid
                            && self.heal_character_respecting_bond(controller, g, *amount, messages)
                            && depth < MAX_TRIGGER_DEPTH
                        {
                            self.fire_timed_triggers(
                                controller,
                                "on_after_heal",
                                Some(g),
                                None,
                                depth + 1,
                                messages,
                            );
                        }
                    }
                    GcgSkillEffect::HealTarget { amount } => {
                        let target_guid = selected_targets
                            .first()
                            .copied()
                            .unwrap_or_else(|| self.chars_of(controller)[self.active_idx_of(controller)].guid);
                        if self.heal_character_respecting_bond(controller, target_guid, *amount, messages)
                            && depth < MAX_TRIGGER_DEPTH
                        {
                            self.fire_timed_triggers(
                                controller,
                                "on_after_heal",
                                Some(target_guid),
                                None,
                                depth + 1,
                                messages,
                            );
                        }
                    }
                    GcgSkillEffect::GainMaxHp { amount, scope } => {
                        let max_hp_tok = if self.token_ids.max_hp != 0 {
                            self.token_ids.max_hp
                        } else {
                            2
                        };
                        match scope.as_str() {
                            "all_allies" => {
                                for ch in self.chars_of_mut(controller) {
                                    if ch.hp == 0 {
                                        continue;
                                    }
                                    let old_max = ch.max_hp;
                                    let old_hp = ch.hp;
                                    ch.max_hp = ch.max_hp.saturating_add(*amount);
                                    ch.hp = ch.hp.saturating_add(*amount);
                                    messages.push(Self::token_change(
                                        ch.guid,
                                        max_hp_tok,
                                        GCG_REASON_EFFECT,
                                        old_max,
                                        ch.max_hp,
                                    ));
                                    messages.push(Self::token_change(
                                        ch.guid,
                                        GCG_TOKEN_HP,
                                        GCG_REASON_EFFECT,
                                        old_hp,
                                        ch.hp,
                                    ));
                                }
                            }
                            "self" => {
                                let active_guid = self.chars_of(controller)[self.active_idx_of(controller)].guid;
                                let tg = if self.chars_of(controller).iter().any(|c| c.guid == source_guid) {
                                    source_guid
                                } else {
                                    active_guid
                                };
                                if let Some(ch) = self
                                    .chars_of_mut(controller)
                                    .iter_mut()
                                    .find(|c| c.guid == tg && c.hp > 0)
                                {
                                    let old_max = ch.max_hp;
                                    let old_hp = ch.hp;
                                    ch.max_hp = ch.max_hp.saturating_add(*amount);
                                    ch.hp = ch.hp.saturating_add(*amount);
                                    messages.push(Self::token_change(
                                        ch.guid,
                                        max_hp_tok,
                                        GCG_REASON_EFFECT,
                                        old_max,
                                        ch.max_hp,
                                    ));
                                    messages.push(Self::token_change(
                                        ch.guid,
                                        GCG_TOKEN_HP,
                                        GCG_REASON_EFFECT,
                                        old_hp,
                                        ch.hp,
                                    ));
                                }
                            }
                            _ => {
                                let target_guid = selected_targets.first().copied().unwrap_or_else(|| {
                                    self.chars_of(controller)[self.active_idx_of(controller)].guid
                                });
                                if let Some(ch) = self
                                    .chars_of_mut(controller)
                                    .iter_mut()
                                    .find(|c| c.guid == target_guid && c.hp > 0)
                                {
                                    let old_max = ch.max_hp;
                                    let old_hp = ch.hp;
                                    ch.max_hp = ch.max_hp.saturating_add(*amount);
                                    ch.hp = ch.hp.saturating_add(*amount);
                                    messages.push(Self::token_change(
                                        ch.guid,
                                        max_hp_tok,
                                        GCG_REASON_EFFECT,
                                        old_max,
                                        ch.max_hp,
                                    ));
                                    messages.push(Self::token_change(
                                        ch.guid,
                                        GCG_TOKEN_HP,
                                        GCG_REASON_EFFECT,
                                        old_hp,
                                        ch.hp,
                                    ));
                                }
                            }
                        }
                    }
                    GcgSkillEffect::AddStacks { amount, max_stacks } => {
                        let counter_tok = self.counter_token_id();
                        let updated =
                            if let Some(ef) = self.active_effects.iter_mut().find(|c| c.guid == source_guid) {
                                let old = ef.stacks;
                                let cap = if *max_stacks > 0 {
                                    *max_stacks
                                } else {
                                    ef.max_stacks.max(12)
                                };
                                ef.stacks = old.saturating_add(*amount).min(cap);
                                if ef.stacks != old {
                                    messages.push(Self::token_change(
                                        ef.guid,
                                        counter_tok,
                                        GCG_REASON_EFFECT,
                                        old,
                                        ef.stacks,
                                    ));
                                }
                                Some(ef.guid)
                            } else {
                                None
                            };
                        if let Some(ef_guid) = updated
                            && depth < MAX_TRIGGER_DEPTH
                        {
                            self.check_stack_threshold_for(ef_guid, depth + 1, messages);
                        }
                    }
                    GcgSkillEffect::RemoveStatus { card_ids } => {
                        let to_rm: Vec<(u32, u32, i32, Option<u32>)> = self
                            .active_effects
                            .iter()
                            .filter(|c| {
                                c.controller_id == controller
                                    && card_ids.contains(&c.card_id)
                                    && (c.owner_char_guid.is_none() || c.owner_char_guid == Some(source_guid))
                            })
                            .map(|c| (c.guid, c.controller_id, c.zone, c.owner_char_guid))
                            .collect();
                        for (guid, ctrl, zone, owner) in to_rm {
                            self.remove_active_effect_card(guid, ctrl, zone, owner, GCG_REASON_EFFECT, messages);
                        }
                    }
                    GcgSkillEffect::DealDamage {
                        amount,
                        element,
                        target_selected,
                        target_self_side,
                    } => {
                        let def_ctrl = if *target_self_side { controller } else { enemy };
                        let atk_ctrl = if *target_self_side { enemy } else { controller };
                        let target_idx = if *target_selected {
                            selected_targets
                                .first()
                                .and_then(|g| {
                                    self.chars_of(def_ctrl).iter().position(|c| c.guid == *g && c.hp > 0)
                                })
                                .unwrap_or_else(|| self.active_idx_of(def_ctrl))
                        } else {
                            self.active_idx_of(def_ctrl)
                        };
                        let resolved_elem = if *element == 99 {
                            self.chars_of(atk_ctrl)
                                .get(self.active_idx_of(atk_ctrl))
                                .and_then(|c| c.element_face)
                                .map(|f| f as u32)
                                .unwrap_or(0)
                        } else {
                            *element
                        };
                        self.deal_universal_damage(
                            atk_ctrl,
                            def_ctrl,
                            target_idx,
                            source_guid,
                            skill_id,
                            *amount,
                            Some(resolved_elem),
                            "effect",
                            false,
                            false,
                            false,
                            depth + 1,
                            messages,
                        );
                    }
                    GcgSkillEffect::PiercingStandby { amount } => {
                        let enemy_active = self.active_idx_of(enemy);
                        self.deal_piercing_to_team(
                            enemy,
                            Some(enemy_active),
                            source_guid,
                            skill_id,
                            *amount,
                            messages,
                        );
                    }
                    GcgSkillEffect::PiercingAll { amount } => {
                        self.deal_piercing_to_team(enemy, None, source_guid, skill_id, *amount, messages);
                    }
                    GcgSkillEffect::CreateHandCard { card_id, upgrade } => {
                        if self.hand_of(controller).len() < MAX_HAND_SIZE || upgrade.is_some() {
                            if !self.created_card_skills.contains_key(card_id) {
                                let skills = self
                                    .card_catalog
                                    .get(card_id)
                                    .map(|m| m.skills.clone())
                                    .unwrap_or_default();
                                Arc::make_mut(&mut self.created_card_skills).insert(*card_id, skills);
                            }
                            if let Some(up) = upgrade
                                && !self.created_card_skills.contains_key(&up.card_id)
                            {
                                let skills = self
                                    .card_catalog
                                    .get(&up.card_id)
                                    .map(|m| m.skills.clone())
                                    .unwrap_or_default();
                                Arc::make_mut(&mut self.created_card_skills).insert(up.card_id, skills);
                            }
                            self.create_or_upgrade_hand_card(controller, skill_id, *card_id, *upgrade, messages);
                            self.notify_non_initial_card_added_to_hand(controller, *card_id, depth + 1, messages);
                        }
                    }
                    GcgSkillEffect::ApplyElementDamageBonus { status } => {
                        self.grant_element_damage_bonus(controller, status, messages);
                    }
                    GcgSkillEffect::Summon { card_id, max_usages } => {
                        self.spawn_or_refresh_summon(
                            controller,
                            *card_id,
                            0,
                            *max_usages,
                            GCG_REASON_EFFECT,
                            messages,
                        );
                    }
                    GcgSkillEffect::AddCombatStatus {
                        card_id,
                        usages,
                        max_usages,
                    } => {
                        self.spawn_or_refresh_combat_status(
                            controller,
                            *card_id,
                            *usages,
                            *max_usages,
                            GCG_REASON_EFFECT,
                            messages,
                        );
                    }
                    GcgSkillEffect::AddCharacterStatus {
                        card_id,
                        target_enemy,
                        target_selected,
                        usages,
                    } => {
                        let target_ctrl = if *target_enemy { enemy } else { controller };
                        let target_guid = if *target_selected {
                            selected_targets.first().copied().unwrap_or_else(|| {
                                self.chars_of(target_ctrl)[self.active_idx_of(target_ctrl)].guid
                            })
                        } else if !*target_enemy
                            && self
                                .chars_of(controller)
                                .iter()
                                .any(|c| c.guid == source_guid && c.hp > 0)
                        {
                            source_guid
                        } else {
                            self.chars_of(target_ctrl)[self.active_idx_of(target_ctrl)].guid
                        };
                        self.spawn_or_refresh_char_status(
                            target_ctrl,
                            target_guid,
                            *card_id,
                            *usages,
                            GCG_REASON_EFFECT,
                            messages,
                        );
                    }
                    GcgSkillEffect::GrantShield {
                        status_id,
                        points,
                        max_points,
                    } => {
                        let sid = if *status_id != 0 {
                            *status_id
                        } else {
                            self.token_ids.crystallize_shield_id
                        };
                        if sid != 0 {
                            self.spawn_or_refresh_combat_status(
                                controller,
                                sid,
                                *points,
                                (*max_points).max(*points),
                                GCG_REASON_EFFECT,
                                messages,
                            );
                        }
                    }
                    GcgSkillEffect::AddElementalAuraSelf { element } => {
                        let idx = self
                            .chars_of(controller)
                            .iter()
                            .position(|c| c.guid == source_guid && c.hp > 0)
                            .unwrap_or_else(|| self.active_idx_of(controller));
                        if let Some(rules) = self.elemental_rules.clone() {
                            let target = &mut self.chars_of_mut(controller)[idx];
                            if let Some(&token_type) = rules.aura_tokens.get(element)
                                && target.elemental_aura.insert(*element)
                            {
                                messages.push(Self::token_change(
                                    target.guid,
                                    token_type,
                                    GCG_REASON_EFFECT,
                                    0,
                                    1,
                                ));
                            }
                        }
                    }
                    GcgSkillEffect::SwitchNext { target_enemy } => {
                        let target_ctrl = if *target_enemy { enemy } else { controller };
                        let active = self.active_idx_of(target_ctrl);
                        let prev_guid = self.chars_of(target_ctrl)[active].guid;
                        if !(*target_enemy && self.is_immune_control_and_force_switch(target_ctrl, prev_guid)) {
                            let team = self.chars_of(target_ctrl);
                            if let Some(next_idx) = (1..team.len())
                                .map(|o| (active + o) % team.len())
                                .find(|&i| team[i].hp > 0)
                            {
                                let next_guid = team[next_idx].guid;
                                self.prepared_skills.retain(|p| p.char_guid != prev_guid);
                                self.set_active_idx(target_ctrl, next_idx);
                                messages.push(ef::GCGMessage {
                                    message: Some(ef::GCGMessagePayload::SelectOnStageByEffect(
                                        ef::GcgMsgSelectOnStageByEffect {
                                            skill_id,
                                            card_guid: next_guid,
                                            controller_id: target_ctrl,
                                        },
                                    )),
                                });
                                if depth < MAX_TRIGGER_DEPTH {
                                    self.fire_timed_triggers(
                                        target_ctrl,
                                        "on_switch_in",
                                        Some(next_guid),
                                        None,
                                        depth + 1,
                                        messages,
                                    );
                                    self.fire_timed_triggers(
                                        Self::opponent_of(target_ctrl),
                                        "on_opponent_switch",
                                        None,
                                        None,
                                        depth + 1,
                                        messages,
                                    );
                                }
                            }
                        }
                    }
                    GcgSkillEffect::SwitchPrev { target_enemy } => {
                        let target_ctrl = if *target_enemy { enemy } else { controller };
                        let active = self.active_idx_of(target_ctrl);
                        let prev_guid_before = self.chars_of(target_ctrl)[active].guid;
                        let len = self.chars_of(target_ctrl).len();
                        if len > 1
                            && !(*target_enemy
                                && self.is_immune_control_and_force_switch(target_ctrl, prev_guid_before))
                        {
                            let team = self.chars_of(target_ctrl);
                            if let Some(prev_idx) =
                                (1..len).map(|o| (active + len - o) % len).find(|&i| team[i].hp > 0)
                            {
                                let prev_guid = team[prev_idx].guid;
                                self.prepared_skills.retain(|p| p.char_guid != prev_guid_before);
                                self.set_active_idx(target_ctrl, prev_idx);
                                messages.push(ef::GCGMessage {
                                    message: Some(ef::GCGMessagePayload::SelectOnStageByEffect(
                                        ef::GcgMsgSelectOnStageByEffect {
                                            skill_id,
                                            card_guid: prev_guid,
                                            controller_id: target_ctrl,
                                        },
                                    )),
                                });
                                if depth < MAX_TRIGGER_DEPTH {
                                    self.fire_timed_triggers(
                                        target_ctrl,
                                        "on_switch_in",
                                        Some(prev_guid),
                                        None,
                                        depth + 1,
                                        messages,
                                    );
                                    self.fire_timed_triggers(
                                        Self::opponent_of(target_ctrl),
                                        "on_opponent_switch",
                                        None,
                                        None,
                                        depth + 1,
                                        messages,
                                    );
                                }
                            }
                        }
                    }
                    GcgSkillEffect::DrawCards { count } => {
                        let space = MAX_HAND_SIZE.saturating_sub(self.hand_of(controller).len());
                        let take = (*count as usize).min(space).min(self.draw_pile_mut(controller).len());
                        if take > 0 {
                            let drawn: Vec<u32> = self.draw_pile_mut(controller).drain(..take).collect();
                            self.hand_of_mut(controller).extend_from_slice(&drawn);
                            messages.push(Self::move_cards_msg(
                                controller,
                                GCG_ZONE_DECK,
                                GCG_ZONE_HAND,
                                GCG_REASON_EFFECT,
                                drawn,
                            ));
                            if depth < MAX_TRIGGER_DEPTH {
                                for _ in 0..take {
                                    self.fire_timed_triggers(
                                        controller,
                                        "on_draw_card",
                                        None,
                                        None,
                                        depth + 1,
                                        messages,
                                    );
                                    self.fire_timed_triggers(
                                        enemy,
                                        "on_opponent_draw",
                                        None,
                                        None,
                                        depth + 1,
                                        messages,
                                    );
                                }
                            }
                        }
                    }
                    GcgSkillEffect::DrawToCount { count } => {
                        for ctrl in [PLAYER_CONTROLLER, AI_CONTROLLER] {
                            let cur = self.hand_of(ctrl).len();
                            let need = (*count as usize)
                                .saturating_sub(cur)
                                .min(self.draw_pile_mut(ctrl).len());
                            if need > 0 {
                                let drawn: Vec<u32> = self.draw_pile_mut(ctrl).drain(..need).collect();
                                self.hand_of_mut(ctrl).extend_from_slice(&drawn);
                                messages.push(Self::move_cards_msg(
                                    ctrl,
                                    GCG_ZONE_DECK,
                                    GCG_ZONE_HAND,
                                    GCG_REASON_EFFECT,
                                    drawn,
                                ));
                                if depth < MAX_TRIGGER_DEPTH {
                                    let opp = Self::opponent_of(ctrl);
                                    for _ in 0..need {
                                        self.fire_timed_triggers(
                                            ctrl,
                                            "on_draw_card",
                                            None,
                                            None,
                                            depth + 1,
                                            messages,
                                        );
                                        self.fire_timed_triggers(
                                            opp,
                                            "on_opponent_draw",
                                            None,
                                            None,
                                            depth + 1,
                                            messages,
                                        );
                                    }
                                }
                            }
                        }
                    }
                    GcgSkillEffect::ReplaceHandWithDraw { extra } => {
                        let returned: Vec<u32> = self.hand_of_mut(controller).drain(..).collect();
                        let draw_count = returned.len().saturating_add(*extra as usize);
                        if !returned.is_empty() {
                            self.draw_pile_mut(controller).extend_from_slice(&returned);
                            messages.push(Self::move_cards_msg(
                                controller,
                                GCG_ZONE_HAND,
                                GCG_ZONE_DECK,
                                GCG_REASON_EFFECT,
                                returned,
                            ));
                        }
                        let take = draw_count.min(MAX_HAND_SIZE).min(self.draw_pile_mut(controller).len());
                        if take > 0 {
                            let drawn: Vec<u32> = self.draw_pile_mut(controller).drain(..take).collect();
                            self.hand_of_mut(controller).extend_from_slice(&drawn);
                            messages.push(Self::move_cards_msg(
                                controller,
                                GCG_ZONE_DECK,
                                GCG_ZONE_HAND,
                                GCG_REASON_EFFECT,
                                drawn,
                            ));
                            if depth < MAX_TRIGGER_DEPTH {
                                for _ in 0..take {
                                    self.fire_timed_triggers(
                                        controller,
                                        "on_draw_card",
                                        None,
                                        None,
                                        depth + 1,
                                        messages,
                                    );
                                    self.fire_timed_triggers(
                                        enemy,
                                        "on_opponent_draw",
                                        None,
                                        None,
                                        depth + 1,
                                        messages,
                                    );
                                }
                            }
                        }
                    }
                    GcgSkillEffect::DiscardHand {
                        count,
                        highest_cost,
                        target_enemy,
                    } => {
                        let target_ctrl = if *target_enemy { enemy } else { controller };
                        let mut discarded = Vec::new();
                        for _ in 0..(*count as usize) {
                            let hand = self.hand_of(target_ctrl).to_vec();
                            if hand.is_empty() {
                                break;
                            }
                            let pick_guid = if *highest_cost {
                                hand.iter()
                                    .copied()
                                    .max_by_key(|&g| {
                                        self.duel_data
                                            .card_list
                                            .iter()
                                            .find(|c| c.guid == g)
                                            .and_then(|c| self.action_card_costs.get(&c.gcg_config_id))
                                            .map(|costs| costs.values().sum::<u32>())
                                            .unwrap_or(0)
                                    })
                                    .unwrap_or(hand[0])
                            } else {
                                hand[0]
                            };
                            self.hand_of_mut(target_ctrl).retain(|&g| g != pick_guid);
                            self.hand_cost_discounts.remove(&pick_guid);
                            self.hand_cost_increases.remove(&pick_guid);
                            if let Some(cid) = self
                                .duel_data
                                .card_list
                                .iter()
                                .find(|c| c.guid == pick_guid)
                                .map(|c| c.gcg_config_id)
                            {
                                if target_ctrl == PLAYER_CONTROLLER {
                                    self.player_discarded_cards.push(cid);
                                } else {
                                    self.ai_discarded_cards.push(cid);
                                }
                            }
                            discarded.push(pick_guid);
                        }
                        if !discarded.is_empty() {
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                                    controller_id: target_ctrl,
                                    card_guid_list: discarded,
                                    zone: GCG_ZONE_HAND,
                                    reason: GCG_REASON_EFFECT,
                                })),
                            });
                            if depth < MAX_TRIGGER_DEPTH {
                                self.fire_timed_triggers(
                                    target_ctrl,
                                    "on_discard_or_tune",
                                    None,
                                    None,
                                    depth + 1,
                                    messages,
                                );
                            }
                        }
                    }
                    GcgSkillEffect::ReturnHandToDeckBottom {
                        count,
                        highest_cost,
                        target_enemy,
                    } => {
                        let target_ctrl = if *target_enemy { enemy } else { controller };
                        let mut returned = Vec::new();
                        for _ in 0..(*count as usize) {
                            let hand = self.hand_of(target_ctrl).to_vec();
                            if hand.is_empty() {
                                break;
                            }
                            let pick_guid = if *highest_cost {
                                hand.iter()
                                    .copied()
                                    .max_by_key(|&g| {
                                        self.duel_data
                                            .card_list
                                            .iter()
                                            .find(|c| c.guid == g)
                                            .and_then(|c| self.action_card_costs.get(&c.gcg_config_id))
                                            .map(|costs| costs.values().sum::<u32>())
                                            .unwrap_or(0)
                                    })
                                    .unwrap_or(hand[0])
                            } else {
                                hand[0]
                            };
                            self.hand_of_mut(target_ctrl).retain(|&g| g != pick_guid);
                            self.hand_cost_discounts.remove(&pick_guid);
                            self.hand_cost_increases.remove(&pick_guid);
                            self.draw_pile_mut(target_ctrl).push(pick_guid);
                            returned.push(pick_guid);
                        }
                        if !returned.is_empty() {
                            messages.push(Self::move_cards_msg(
                                target_ctrl,
                                GCG_ZONE_HAND,
                                GCG_ZONE_DECK,
                                GCG_REASON_EFFECT,
                                returned,
                            ));
                        }
                    }
                    GcgSkillEffect::ApplyHandCostReduction { amount, count } => {
                        let cost_dec_tok = if self.token_ids.cost_decrease != 0 {
                            self.token_ids.cost_decrease
                        } else {
                            33
                        };
                        let hand: Vec<u32> = self
                            .hand_of(controller)
                            .iter()
                            .copied()
                            .take((*count).max(1) as usize)
                            .collect();
                        for g in hand {
                            let entry = self.hand_cost_discounts.entry(g).or_insert(0);
                            let old = *entry;
                            *entry = old.saturating_add(*amount);
                            messages.push(Self::token_change(g, cost_dec_tok, GCG_REASON_EFFECT, old, *entry));
                        }
                    }
                    GcgSkillEffect::CreateDice { element, count } => {
                        let face = if *element == 0 {
                            self.chars_of(controller)[self.active_idx_of(controller)]
                                .element_face
                                .unwrap_or(OMNI_DIE)
                        } else {
                            (*element).clamp(1, OMNI_DIE)
                        };
                        let dice = self.dice_of_mut(controller);
                        let max_add = 16usize.saturating_sub(dice.iter().filter(|&&d| d != SPENT_DIE).count());
                        let add = (*count as usize).min(max_add);
                        if add > 0 {
                            let start = dice.len() as u32;
                            let mut updates = HashMap::new();
                            for i in 0..add {
                                dice.push(face);
                                updates.insert(start + i as u32, face);
                            }
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::AddDice(ef::GcgMsgAddDice {
                                    change_count: add as i32,
                                    reason: GCG_REASON_EFFECT,
                                    controller_id: controller,
                                    dice_updates: updates,
                                })),
                            });
                            if depth < MAX_TRIGGER_DEPTH {
                                self.fire_timed_triggers(
                                    enemy,
                                    "on_enemy_gain_dice",
                                    None,
                                    None,
                                    depth + 1,
                                    messages,
                                );
                            }
                        }
                    }
                    GcgSkillEffect::ConvertDice { count, to_element } => {
                        let target_face = if *to_element == 0 {
                            self.chars_of(controller)[self.active_idx_of(controller)]
                                .element_face
                                .unwrap_or(OMNI_DIE)
                        } else {
                            (*to_element).clamp(1, OMNI_DIE)
                        };
                        let dice = self.dice_of_mut(controller);
                        let mut updates = HashMap::new();
                        let mut changed = 0u32;
                        for (idx, side) in dice.iter_mut().enumerate() {
                            if changed >= *count {
                                break;
                            }
                            if *side != SPENT_DIE && *side != target_face {
                                *side = target_face;
                                updates.insert(idx as u32, target_face);
                                changed += 1;
                            }
                        }
                        if !updates.is_empty() {
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::AddDice(ef::GcgMsgAddDice {
                                    change_count: 0,
                                    reason: GCG_REASON_EFFECT,
                                    controller_id: controller,
                                    dice_updates: updates,
                                })),
                            });
                        }
                    }
                    GcgSkillEffect::GainEnergy { scope, amount } => match scope.as_str() {
                        "all_allies" => {
                            for ch in self.chars_of_mut(controller) {
                                if ch.hp == 0 || ch.is_special_energy {
                                    continue;
                                }
                                let old = ch.energy;
                                ch.energy = old.saturating_add(*amount).min(ch.max_energy);
                                if old != ch.energy {
                                    messages.push(Self::token_change(
                                        ch.guid,
                                        ch.energy_token_id,
                                        GCG_REASON_EFFECT,
                                        old,
                                        ch.energy,
                                    ));
                                }
                            }
                        }
                        "other_allies" => {
                            for ch in self.chars_of_mut(controller) {
                                if ch.hp == 0 || ch.guid == source_guid || ch.is_special_energy {
                                    continue;
                                }
                                let old = ch.energy;
                                ch.energy = old.saturating_add(*amount).min(ch.max_energy);
                                if old != ch.energy {
                                    messages.push(Self::token_change(
                                        ch.guid,
                                        ch.energy_token_id,
                                        GCG_REASON_EFFECT,
                                        old,
                                        ch.energy,
                                    ));
                                }
                            }
                        }
                        "active_and_next" => {
                            let active = self.active_idx_of(controller);
                            let team = self.chars_of_mut(controller);
                            let len = team.len();
                            if let Some(ch) = team.get_mut(active)
                                && ch.hp > 0
                                && !ch.is_special_energy
                            {
                                let old = ch.energy;
                                ch.energy = old.saturating_add(*amount).min(ch.max_energy);
                                if old != ch.energy {
                                    messages.push(Self::token_change(
                                        ch.guid,
                                        ch.energy_token_id,
                                        GCG_REASON_EFFECT,
                                        old,
                                        ch.energy,
                                    ));
                                }
                            }
                            for off in 1..len {
                                let idx = (active + off) % len;
                                let ch = &mut team[idx];
                                if ch.hp > 0 && !ch.is_special_energy && ch.energy < ch.max_energy {
                                    let old = ch.energy;
                                    ch.energy = old.saturating_add(*amount).min(ch.max_energy);
                                    if old != ch.energy {
                                        messages.push(Self::token_change(
                                            ch.guid,
                                            ch.energy_token_id,
                                            GCG_REASON_EFFECT,
                                            old,
                                            ch.energy,
                                        ));
                                    }
                                    break;
                                }
                            }
                        }
                        "standby_to_active" => {
                            let active = self.active_idx_of(controller);
                            let team = self.chars_of_mut(controller);
                            let mut gained = 0u32;
                            for (i, ch) in team.iter_mut().enumerate() {
                                if i != active && ch.hp > 0 && !ch.is_special_energy && ch.energy > 0 {
                                    let take = ch.energy.min(*amount);
                                    let old = ch.energy;
                                    ch.energy -= take;
                                    gained = gained.saturating_add(take);
                                    messages.push(Self::token_change(
                                        ch.guid,
                                        ch.energy_token_id,
                                        GCG_REASON_EFFECT,
                                        old,
                                        ch.energy,
                                    ));
                                }
                            }
                            if gained > 0
                                && let Some(act) = team.get_mut(active)
                                && !act.is_special_energy
                            {
                                let old = act.energy;
                                act.energy = old.saturating_add(gained).min(act.max_energy);
                                if old != act.energy {
                                    messages.push(Self::token_change(
                                        act.guid,
                                        act.energy_token_id,
                                        GCG_REASON_EFFECT,
                                        old,
                                        act.energy,
                                    ));
                                }
                            }
                        }
                        "target" => {
                            let target_guid = selected_targets
                                .first()
                                .copied()
                                .unwrap_or_else(|| self.chars_of(controller)[self.active_idx_of(controller)].guid);
                            if let Some(ch) = self
                                .chars_of_mut(controller)
                                .iter_mut()
                                .find(|c| c.guid == target_guid && c.hp > 0 && !c.is_special_energy)
                            {
                                let old = ch.energy;
                                ch.energy = old.saturating_add(*amount).min(ch.max_energy);
                                if old != ch.energy {
                                    messages.push(Self::token_change(
                                        ch.guid,
                                        ch.energy_token_id,
                                        GCG_REASON_EFFECT,
                                        old,
                                        ch.energy,
                                    ));
                                }
                            }
                        }
                        "self" => {
                            let idx = self
                                .chars_of(controller)
                                .iter()
                                .position(|c| c.guid == source_guid && c.hp > 0)
                                .unwrap_or_else(|| self.active_idx_of(controller));
                            if let Some(ch) = self.chars_of_mut(controller).get_mut(idx)
                                && ch.hp > 0
                                && !ch.is_special_energy
                            {
                                let old = ch.energy;
                                ch.energy = old.saturating_add(*amount).min(ch.max_energy);
                                if old != ch.energy {
                                    messages.push(Self::token_change(
                                        ch.guid,
                                        ch.energy_token_id,
                                        GCG_REASON_EFFECT,
                                        old,
                                        ch.energy,
                                    ));
                                }
                            }
                        }
                        _ => {
                            let active = self.active_idx_of(controller);
                            if let Some(ch) = self.chars_of_mut(controller).get_mut(active)
                                && ch.hp > 0
                                && !ch.is_special_energy
                            {
                                let old = ch.energy;
                                ch.energy = old.saturating_add(*amount).min(ch.max_energy);
                                if old != ch.energy {
                                    messages.push(Self::token_change(
                                        ch.guid,
                                        ch.energy_token_id,
                                        GCG_REASON_EFFECT,
                                        old,
                                        ch.energy,
                                    ));
                                }
                            }
                        }
                    },
                    GcgSkillEffect::ModifySummonUsage { target_enemy, delta } => {
                        let target_ctrl = if *target_enemy { enemy } else { controller };
                        let target_guid = selected_targets.first().copied();
                        let life_tok = self.life_token_id();
                        let mut removed = None;
                        if let Some(ef_card) = self.active_effects.iter_mut().find(|c| {
                            c.controller_id == target_ctrl
                                && c.zone == GCG_ZONE_SUMMON
                                && target_guid.is_none_or(|g| c.guid == g)
                        }) {
                            let old = ef_card.usages;
                            let new_val = if *delta >= 0 {
                                old.saturating_add(*delta as u32)
                            } else {
                                old.saturating_sub(delta.unsigned_abs())
                            };
                            ef_card.usages = new_val;
                            messages.push(Self::token_change(
                                ef_card.guid,
                                life_tok,
                                GCG_REASON_EFFECT,
                                old,
                                new_val,
                            ));
                            if new_val == 0 {
                                removed = Some((
                                    ef_card.guid,
                                    ef_card.controller_id,
                                    ef_card.zone,
                                    ef_card.owner_char_guid,
                                ));
                            }
                        }
                        if let Some((guid, ctrl, zone, owner)) = removed {
                            self.remove_active_effect_card(guid, ctrl, zone, owner, GCG_REASON_EFFECT, messages);
                        }
                    }
                    GcgSkillEffect::ReviveTarget { hp } => {
                        let target_guid = selected_targets.first().copied();
                        if let Some(ch) = self
                            .chars_of_mut(controller)
                            .iter_mut()
                            .find(|c| c.hp == 0 && target_guid.is_none_or(|g| c.guid == g))
                        {
                            let revived_hp = (*hp).max(1).min(ch.max_hp);
                            ch.hp = revived_hp;
                            messages.push(Self::token_change(
                                ch.guid,
                                GCG_TOKEN_HP,
                                GCG_REASON_EFFECT_REVIVE,
                                0,
                                revived_hp,
                            ));
                        }
                    }
                    GcgSkillEffect::BalanceHpAndHeal { heal } => {
                        let team = self.chars_of_mut(controller);
                        let alive: Vec<usize> = team
                            .iter()
                            .enumerate()
                            .filter(|(_, c)| c.hp > 0)
                            .map(|(i, _)| i)
                            .collect();
                        if !alive.is_empty() {
                            let total: u32 = alive.iter().map(|&i| team[i].hp).sum();
                            let avg = (total / alive.len() as u32).max(1);
                            for &i in &alive {
                                let old = team[i].hp;
                                let target_hp = avg.saturating_add(*heal).min(team[i].max_hp);
                                team[i].hp = target_hp;
                                if old != target_hp {
                                    messages.push(Self::token_change(
                                        team[i].guid,
                                        GCG_TOKEN_HP,
                                        GCG_REASON_EFFECT_HEAL,
                                        old,
                                        target_hp,
                                    ));
                                }
                            }
                        }
                    }
                    GcgSkillEffect::RerollDice { rolls: _ } => {
                        let elem = self.chars_of(controller)[self.active_idx_of(controller)].element_face;
                        let indices: Vec<u32> = self
                            .dice_of(controller)
                            .iter()
                            .enumerate()
                            .filter(|&(_, &side)| side != SPENT_DIE && side != OMNI_DIE && Some(side) != elem)
                            .map(|(i, _)| i as u32)
                            .collect();
                        if !indices.is_empty() {
                            let fresh = roll_dice(self.effect_rng(), indices.len(), elem);
                            let dice = self.dice_of_mut(controller);
                            for (&idx, &side) in indices.iter().zip(&fresh) {
                                dice[idx as usize] = side;
                            }
                            if controller == PLAYER_CONTROLLER {
                                messages.push(ef::GCGMessage {
                                    message: Some(ef::GCGMessagePayload::DiceReroll(ef::GCGMsgDiceReroll {
                                        controller_id: controller,
                                        dice_side_list: dice.clone(),
                                        select_dice_index_list: indices,
                                    })),
                                });
                            }
                        }
                    }
                    GcgSkillEffect::PrepareSkill {
                        skill_id: prepared_id,
                        turns,
                    } => {
                        let char_guid = self.chars_of(controller)[self.active_idx_of(controller)].guid;
                        let status_guid = self
                            .prepared_skills
                            .iter()
                            .find(|skill| skill.char_guid == char_guid && skill.skill_id == *prepared_id)
                            .and_then(|skill| skill.status_guid);
                        self.prepared_skills.retain(|p| p.char_guid != char_guid);
                        self.prepared_skills.push(GcgPreparedSkill {
                            char_guid,
                            skill_id: *prepared_id,
                            turns_remaining: (*turns).max(1),
                            status_guid,
                        });
                        self.fire_timed_triggers(
                            controller,
                            "on_prepare_skill",
                            Some(char_guid),
                            None,
                            depth + 1,
                            messages,
                        );
                    }
                    GcgSkillEffect::InsertDeckCard {
                        card_id,
                        to_opponent,
                        count,
                    } => {
                        let dest_ctrl = if *to_opponent { enemy } else { controller };
                        let skills = self
                            .card_catalog
                            .get(card_id)
                            .map(|m| m.skills.clone())
                            .unwrap_or_default();
                        let mut created = Vec::new();
                        for _ in 0..(*count).max(1) {
                            let guid = self.next_card_guid;
                            self.next_card_guid += 1;
                            let card = ef::GcgCard {
                                gcg_config_id: *card_id,
                                id: *card_id,
                                guid,
                                controller_id: dest_ctrl,
                                is_show: false,
                                skill_id_list: skills.clone(),
                                ..Default::default()
                            };
                            Arc::make_mut(&mut self.duel_data).card_list.push(card.clone());
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::NewCard(ef::GcgMsgNewCard {
                                    card: Some(card),
                                })),
                            });
                            created.push(guid);
                        }
                        self.draw_pile_mut(dest_ctrl).extend(created.iter().copied());
                        let mut pile = std::mem::take(self.draw_pile_mut(dest_ctrl));
                        pile.shuffle(self.effect_rng());
                        *self.draw_pile_mut(dest_ctrl) = pile;
                        messages.push(ef::GCGMessage {
                            message: Some(ef::GCGMessagePayload::AddCards(ef::GCGMsgAddCards {
                                controller_id: dest_ctrl,
                                card_guid_list: created,
                                zone: GCG_ZONE_DECK,
                                reason: GCG_REASON_EFFECT,
                                ..Default::default()
                            })),
                        });
                        messages.push(ef::GCGMessage {
                            message: Some(ef::GCGMessagePayload::ZoneShuffle(ef::GcgMsgZoneShuffle {
                                controller_id: dest_ctrl,
                                zone_type: GCG_ZONE_DECK,
                            })),
                        });
                    }
                    GcgSkillEffect::TransferEquipment { slot } => {
                        if let [from_guid, to_guid] = selected_targets {
                            let eq_guid = if controller == PLAYER_CONTROLLER {
                                self.player_equipment.remove(&(*from_guid, slot.clone()))
                            } else {
                                self.ai_equipment.remove(&(*from_guid, slot.clone()))
                            };
                            if let Some(eq_guid) = eq_guid {
                                messages.push(ef::GCGMessage {
                                    message: Some(ef::GCGMessagePayload::ModifyRemove(ef::GcgMsgModifyRemove {
                                        controller_id: controller,
                                        owner_card_guid: *from_guid,
                                        card_guid_list: vec![eq_guid],
                                        reason: GCG_REASON_EFFECT,
                                    })),
                                });
                                let prev = if controller == PLAYER_CONTROLLER {
                                    self.player_equipment.insert((*to_guid, slot.clone()), eq_guid)
                                } else {
                                    self.ai_equipment.insert((*to_guid, slot.clone()), eq_guid)
                                };
                                if let Some(prev) = prev {
                                    messages.push(ef::GCGMessage {
                                        message: Some(ef::GCGMessagePayload::ModifyRemove(
                                            ef::GcgMsgModifyRemove {
                                                controller_id: controller,
                                                owner_card_guid: *to_guid,
                                                card_guid_list: vec![prev],
                                                reason: GCG_REASON_EFFECT,
                                            },
                                        )),
                                    });
                                    self.active_effects.retain(|c| c.guid != prev);
                                }
                                if let Some(ef_card) = self.active_effects.iter_mut().find(|c| c.guid == eq_guid) {
                                    ef_card.owner_char_guid = Some(*to_guid);
                                }
                                messages.push(ef::GCGMessage {
                                    message: Some(ef::GCGMessagePayload::ModifyAdd(ef::GcgMsgModifyAdd {
                                        controller_id: controller,
                                        owner_card_guid: *to_guid,
                                        pos: 0,
                                        card_guid_list: vec![eq_guid],
                                        reason: GCG_REASON_EFFECT,
                                    })),
                                });
                            }
                        }
                    }
                    GcgSkillEffect::ReturnEquipment { slot } => {
                        let target_char = selected_targets
                            .first()
                            .copied()
                            .unwrap_or_else(|| self.chars_of(controller)[self.active_idx_of(controller)].guid);
                        let eq_guid = if controller == PLAYER_CONTROLLER {
                            self.player_equipment.remove(&(target_char, slot.clone()))
                        } else {
                            self.ai_equipment.remove(&(target_char, slot.clone()))
                        };
                        if let Some(eq_guid) = eq_guid {
                            self.active_effects.retain(|c| c.guid != eq_guid);
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::ModifyRemove(ef::GcgMsgModifyRemove {
                                    controller_id: controller,
                                    owner_card_guid: target_char,
                                    card_guid_list: vec![eq_guid],
                                    reason: GCG_REASON_EFFECT,
                                })),
                            });
                            if self.hand_of(controller).len() < MAX_HAND_SIZE {
                                self.hand_of_mut(controller).push(eq_guid);
                                messages.push(ef::GCGMessage {
                                    message: Some(ef::GCGMessagePayload::AddCards(ef::GCGMsgAddCards {
                                        controller_id: controller,
                                        card_guid_list: vec![eq_guid],
                                        zone: GCG_ZONE_HAND,
                                        reason: GCG_REASON_EFFECT,
                                        ..Default::default()
                                    })),
                                });
                            }
                        }
                    }
                    GcgSkillEffect::Discover { pool, count, mode } => {
                        let src_card_id = self
                            .duel_data
                            .card_list
                            .iter()
                            .find(|c| c.guid == source_guid)
                            .map(|c| c.gcg_config_id)
                            .unwrap_or(0);
                        let target_char = selected_targets.first().copied();
                        self.start_discover(
                            controller,
                            src_card_id,
                            skill_id,
                            source_guid,
                            target_char,
                            pool,
                            *count,
                            mode,
                            messages,
                        );
                    }
                    GcgSkillEffect::PiercingActive { amount } => {
                        let enemy_active = self.active_idx_of(enemy);
                        self.deal_piercing_to_single(
                            enemy,
                            enemy_active,
                            source_guid,
                            skill_id,
                            *amount,
                            messages,
                        );
                    }
                    GcgSkillEffect::DrainEnemyEnergy { amount } => {
                        let enemy_active = self.active_idx_of(enemy);
                        if let Some(ch) = self.chars_of_mut(enemy).get_mut(enemy_active)
                            && ch.hp > 0
                            && ch.energy > 0
                        {
                            let old = ch.energy;
                            ch.energy = old.saturating_sub(*amount);
                            messages.push(Self::token_change(
                                ch.guid,
                                ch.energy_token_id,
                                GCG_REASON_EFFECT,
                                old,
                                ch.energy,
                            ));
                        }
                    }
                    GcgSkillEffect::DestroyAllSummons => {
                        let to_rm: Vec<(u32, u32, i32, Option<u32>)> = self
                            .active_effects
                            .iter()
                            .filter(|c| c.zone == GCG_ZONE_SUMMON)
                            .map(|c| (c.guid, c.controller_id, c.zone, c.owner_char_guid))
                            .collect();
                        for (guid, ctrl, zone, owner) in to_rm {
                            self.remove_active_effect_card(guid, ctrl, zone, owner, GCG_REASON_EFFECT, messages);
                        }
                        if !self.player_summons.is_empty() {
                            let legacy_guids: Vec<u32> =
                                std::mem::take(&mut self.player_summons).into_keys().collect();
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                                    controller_id: PLAYER_CONTROLLER,
                                    card_guid_list: legacy_guids,
                                    zone: GCG_ZONE_SUMMON,
                                    reason: GCG_REASON_EFFECT,
                                })),
                            });
                        }
                    }
                    GcgSkillEffect::ModifyAllSummonsUsage { delta } => {
                        let life_tok = self.life_token_id();
                        let mut to_rm = Vec::new();
                        for ef_card in &mut self.active_effects {
                            if ef_card.zone != GCG_ZONE_SUMMON {
                                continue;
                            }
                            if *delta > 0 && ef_card.controller_id != controller {
                                continue;
                            }
                            let old = ef_card.usages;
                            let new_val = if *delta >= 0 {
                                old.saturating_add(*delta as u32)
                            } else {
                                old.saturating_sub(delta.unsigned_abs())
                            };
                            if new_val != old {
                                ef_card.usages = new_val;
                                messages.push(Self::token_change(
                                    ef_card.guid,
                                    life_tok,
                                    GCG_REASON_EFFECT,
                                    old,
                                    new_val,
                                ));
                            }
                            if new_val == 0 {
                                to_rm.push((
                                    ef_card.guid,
                                    ef_card.controller_id,
                                    ef_card.zone,
                                    ef_card.owner_char_guid,
                                ));
                            }
                        }
                        for (guid, ctrl, zone, owner) in to_rm {
                            self.remove_active_effect_card(guid, ctrl, zone, owner, GCG_REASON_EFFECT, messages);
                        }
                    }
                    GcgSkillEffect::SummonRandom { pool } => {
                        if !pool.is_empty() {
                            let existing: BTreeSet<u32> = self
                                .active_effects
                                .iter()
                                .filter(|c| c.controller_id == controller && c.zone == GCG_ZONE_SUMMON)
                                .map(|c| c.card_id)
                                .collect();
                            let mut candidates: Vec<u32> =
                                pool.iter().copied().filter(|id| !existing.contains(id)).collect();
                            if candidates.is_empty() {
                                candidates = pool.clone();
                            }
                            if let Some(&cid) = candidates.choose(self.effect_rng()) {
                                self.spawn_or_refresh_summon(controller, cid, 0, 0, GCG_REASON_EFFECT, messages);
                            }
                        }
                    }
                    GcgSkillEffect::AddEnemyCombatStatusRandom { pool } => {
                        if !pool.is_empty() {
                            let existing: BTreeSet<u32> = self
                                .active_effects
                                .iter()
                                .filter(|c| c.controller_id == enemy && c.zone == GCG_ZONE_ON_STAGE)
                                .map(|c| c.card_id)
                                .collect();
                            let mut candidates: Vec<u32> =
                                pool.iter().copied().filter(|id| !existing.contains(id)).collect();
                            if candidates.is_empty() {
                                candidates = pool.clone();
                            }
                            if let Some(&cid) = candidates.choose(self.effect_rng()) {
                                self.spawn_or_refresh_combat_status(enemy, cid, 0, 0, GCG_REASON_EFFECT, messages);
                            }
                        }
                    }
                    GcgSkillEffect::SwitchToTargetAndNormalAttack => {
                        let target_idx = selected_targets
                            .first()
                            .and_then(|g| self.chars_of(controller).iter().position(|c| c.guid == *g && c.hp > 0))
                            .unwrap_or_else(|| self.active_idx_of(controller));
                        let prev_active = self.active_idx_of(controller);
                        let target_guid = self.chars_of(controller)[target_idx].guid;
                        if target_idx != prev_active {
                            self.set_active_idx(controller, target_idx);
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::SelectOnStageByEffect(
                                    ef::GcgMsgSelectOnStageByEffect {
                                        skill_id,
                                        card_guid: target_guid,
                                        controller_id: controller,
                                    },
                                )),
                            });
                            if depth < MAX_TRIGGER_DEPTH {
                                self.fire_timed_triggers(
                                    controller,
                                    "on_switch_in",
                                    Some(target_guid),
                                    None,
                                    depth + 1,
                                    messages,
                                );
                            }
                        }
                        let normal_skill = self.chars_of(controller)[target_idx]
                            .skills
                            .iter()
                            .find_map(|&sid| {
                                let sk = self.combat_skills.get(&sid)?;
                                (sk.skill_tag == "A" || sk.skill_tag.is_empty()).then(|| (sid, sk.clone()))
                            })
                            .or_else(|| {
                                self.chars_of(controller)[target_idx]
                                    .skills
                                    .first()
                                    .and_then(|&sid| self.combat_skills.get(&sid).map(|sk| (sid, sk.clone())))
                            });
                        if let Some((nsid, nskill)) = normal_skill
                            && !self.finished
                        {
                            self.execute_full_combat_skill(
                                controller,
                                nsid,
                                &nskill,
                                &[],
                                false,
                                true,
                                true,
                                messages,
                            );
                        }
                    }
                    GcgSkillEffect::ApplyActiveElementToAffectedAllies => {
                        if let Some(elem_face) =
                            self.chars_of(controller)[self.active_idx_of(controller)].element_face
                            && (1..=7).contains(&elem_face)
                            && let Some(rules) = self.elemental_rules.clone()
                        {
                            let elem = elem_face as u32;
                            for ch in self.chars_of_mut(controller) {
                                if ch.hp == 0 || ch.elemental_aura.is_empty() {
                                    continue;
                                }
                                let reactive = ch.elemental_aura.iter().copied().find(|&aura| {
                                    rules
                                        .reactions
                                        .iter()
                                        .any(|r| r.elements == [aura, elem] || r.elements == [elem, aura])
                                });
                                if let Some(aura) = reactive {
                                    ch.elemental_aura.remove(&aura);
                                    if let Some(&tok) = rules.aura_tokens.get(&aura) {
                                        messages.push(Self::token_change(ch.guid, tok, GCG_REASON_EFFECT, 1, 0));
                                    }
                                } else if let Some(&tok) = rules.aura_tokens.get(&elem)
                                    && ch.elemental_aura.insert(elem)
                                {
                                    messages.push(Self::token_change(ch.guid, tok, GCG_REASON_EFFECT, 0, 1));
                                }
                            }
                        }
                    }
                    GcgSkillEffect::DrawByRound => {
                        let count = (self.round.saturating_sub(1)).min(4) as usize;
                        let space = MAX_HAND_SIZE.saturating_sub(self.hand_of(controller).len());
                        let take = count.min(space).min(self.draw_pile_mut(controller).len());
                        if take > 0 {
                            let drawn: Vec<u32> = self.draw_pile_mut(controller).drain(..take).collect();
                            self.hand_of_mut(controller).extend_from_slice(&drawn);
                            messages.push(Self::move_cards_msg(
                                controller,
                                GCG_ZONE_DECK,
                                GCG_ZONE_HAND,
                                GCG_REASON_EFFECT,
                                drawn,
                            ));
                            if depth < MAX_TRIGGER_DEPTH {
                                for _ in 0..take {
                                    self.fire_timed_triggers(
                                        controller,
                                        "on_draw_card",
                                        None,
                                        None,
                                        depth + 1,
                                        messages,
                                    );
                                    self.fire_timed_triggers(
                                        enemy,
                                        "on_opponent_draw",
                                        None,
                                        None,
                                        depth + 1,
                                        messages,
                                    );
                                }
                            }
                        }
                    }
                    GcgSkillEffect::DrawFilteredCard { tag, card_id, count } => {
                        let want = (*count).max(1) as usize;
                        let space = MAX_HAND_SIZE.saturating_sub(self.hand_of(controller).len());
                        let limit = want.min(space);
                        let mut drawn = Vec::new();
                        if limit > 0 {
                            let mut matching_guids = Vec::new();
                            let pile_snapshot: Vec<u32> = self.draw_pile_mut(controller).clone();
                            for g in pile_snapshot {
                                if let Some(card) = self.duel_data.card_list.iter().find(|c| c.guid == g) {
                                    let matches = if *card_id != 0 {
                                        card.gcg_config_id == *card_id
                                    } else {
                                        self.card_catalog
                                            .get(&card.gcg_config_id)
                                            .is_some_and(|meta| meta.tags.contains(tag) || meta.card_type == *tag)
                                    };
                                    if matches {
                                        matching_guids.push(g);
                                    }
                                }
                            }
                            matching_guids.shuffle(self.effect_rng());
                            matching_guids.truncate(limit);
                            if !matching_guids.is_empty() {
                                self.draw_pile_mut(controller).retain(|g| !matching_guids.contains(g));
                                self.hand_of_mut(controller).extend_from_slice(&matching_guids);
                                drawn = matching_guids;
                            }
                        }
                        if !drawn.is_empty() {
                            let take = drawn.len();
                            messages.push(Self::move_cards_msg(
                                controller,
                                GCG_ZONE_DECK,
                                GCG_ZONE_HAND,
                                GCG_REASON_EFFECT,
                                drawn,
                            ));
                            if depth < MAX_TRIGGER_DEPTH {
                                for _ in 0..take {
                                    self.fire_timed_triggers(
                                        controller,
                                        "on_draw_card",
                                        None,
                                        None,
                                        depth + 1,
                                        messages,
                                    );
                                    self.fire_timed_triggers(
                                        enemy,
                                        "on_opponent_draw",
                                        None,
                                        None,
                                        depth + 1,
                                        messages,
                                    );
                                }
                            }
                        }
                    }
                    GcgSkillEffect::CreateRandomHandCard { pool, count } => {
                        if !pool.is_empty() {
                            let want = (*count).max(1) as usize;
                            for _ in 0..want {
                                if self.hand_of(controller).len() >= MAX_HAND_SIZE {
                                    break;
                                }
                                let Some(&cid) = pool.choose(self.effect_rng()) else {
                                    break;
                                };
                                if !self.created_card_skills.contains_key(&cid) {
                                    let skills = self
                                        .card_catalog
                                        .get(&cid)
                                        .map(|m| m.skills.clone())
                                        .unwrap_or_default();
                                    Arc::make_mut(&mut self.created_card_skills).insert(cid, skills);
                                }
                                self.create_or_upgrade_hand_card(controller, skill_id, cid, None, messages);
                                self.notify_non_initial_card_added_to_hand(controller, cid, depth + 1, messages);
                            }
                        }
                    }
                    GcgSkillEffect::CopyFromOpponentDeck { count } => {
                        let want = (*count).max(1) as usize;
                        let opp_guids: Vec<u32> = self.draw_pile_mut(enemy).iter().copied().take(want).collect();
                        let opp_ids: Vec<u32> = opp_guids
                            .into_iter()
                            .filter_map(|g| {
                                self.duel_data
                                    .card_list
                                    .iter()
                                    .find(|c| c.guid == g)
                                    .map(|c| c.gcg_config_id)
                            })
                            .collect();
                        for cid in opp_ids {
                            if self.hand_of(controller).len() >= MAX_HAND_SIZE {
                                break;
                            }
                            if !self.created_card_skills.contains_key(&cid) {
                                let skills = self
                                    .card_catalog
                                    .get(&cid)
                                    .map(|m| m.skills.clone())
                                    .unwrap_or_default();
                                Arc::make_mut(&mut self.created_card_skills).insert(cid, skills);
                            }
                            self.create_or_upgrade_hand_card(controller, skill_id, cid, None, messages);
                            self.notify_non_initial_card_added_to_hand(controller, cid, depth + 1, messages);
                        }
                    }
                    GcgSkillEffect::StealHighestCostOpponentCard => {
                        let opp_hand = self.hand_of(enemy).to_vec();
                        if let Some((pick_guid, pick_cid)) = opp_hand
                            .iter()
                            .copied()
                            .filter_map(|g| {
                                let cid = self.duel_data.card_list.iter().find(|c| c.guid == g)?.gcg_config_id;
                                let cost: u32 =
                                    self.action_card_costs.get(&cid).map(|m| m.values().sum()).unwrap_or(0);
                                Some((cost, g, cid))
                            })
                            .max_by_key(|&(cost, _, _)| cost)
                            .map(|(_, g, cid)| (g, cid))
                        {
                            self.hand_of_mut(enemy).retain(|&g| g != pick_guid);
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                                    controller_id: enemy,
                                    card_guid_list: vec![pick_guid],
                                    zone: GCG_ZONE_HAND,
                                    reason: GCG_REASON_EFFECT,
                                })),
                            });
                            if self.hand_of(controller).len() < MAX_HAND_SIZE {
                                if !self.created_card_skills.contains_key(&pick_cid) {
                                    let skills = self
                                        .card_catalog
                                        .get(&pick_cid)
                                        .map(|m| m.skills.clone())
                                        .unwrap_or_default();
                                    Arc::make_mut(&mut self.created_card_skills).insert(pick_cid, skills);
                                }
                                self.create_or_upgrade_hand_card(controller, skill_id, pick_cid, None, messages);
                            }
                        }
                    }
                    GcgSkillEffect::SwapHandsAndEqualize => {
                        let my_old: Vec<u32> = self.hand_of_mut(controller).drain(..).collect();
                        let opp_old: Vec<u32> = self.hand_of_mut(enemy).drain(..).collect();
                        let my_cids: Vec<u32> = my_old
                            .iter()
                            .filter_map(|&g| {
                                self.duel_data
                                    .card_list
                                    .iter()
                                    .find(|c| c.guid == g)
                                    .map(|c| c.gcg_config_id)
                            })
                            .collect();
                        let opp_cids: Vec<u32> = opp_old
                            .iter()
                            .filter_map(|&g| {
                                self.duel_data
                                    .card_list
                                    .iter()
                                    .find(|c| c.guid == g)
                                    .map(|c| c.gcg_config_id)
                            })
                            .collect();
                        if !my_old.is_empty() {
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                                    controller_id: controller,
                                    card_guid_list: my_old,
                                    zone: GCG_ZONE_HAND,
                                    reason: GCG_REASON_EFFECT,
                                })),
                            });
                        }
                        if !opp_old.is_empty() {
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                                    controller_id: enemy,
                                    card_guid_list: opp_old,
                                    zone: GCG_ZONE_HAND,
                                    reason: GCG_REASON_EFFECT,
                                })),
                            });
                        }
                        for cid in opp_cids {
                            if self.hand_of(controller).len() >= MAX_HAND_SIZE {
                                break;
                            }
                            if !self.created_card_skills.contains_key(&cid) {
                                let skills = self
                                    .card_catalog
                                    .get(&cid)
                                    .map(|m| m.skills.clone())
                                    .unwrap_or_default();
                                Arc::make_mut(&mut self.created_card_skills).insert(cid, skills);
                            }
                            self.create_or_upgrade_hand_card(controller, skill_id, cid, None, messages);
                            self.notify_non_initial_card_added_to_hand(controller, cid, depth + 1, messages);
                        }
                        for cid in my_cids {
                            if self.hand_of(enemy).len() >= MAX_HAND_SIZE {
                                break;
                            }
                            if !self.created_card_skills.contains_key(&cid) {
                                let skills = self
                                    .card_catalog
                                    .get(&cid)
                                    .map(|m| m.skills.clone())
                                    .unwrap_or_default();
                                Arc::make_mut(&mut self.created_card_skills).insert(cid, skills);
                            }
                            self.create_or_upgrade_hand_card(enemy, skill_id, cid, None, messages);
                        }
                    }
                    GcgSkillEffect::TriggerRandomSummonEndPhase { include_enemy } => {
                        let candidates: Vec<(
                            u32,
                            u32,
                            i32,
                            Option<u32>,
                            Vec<u32>,
                            Vec<(bool, Vec<GcgSkillEffect>)>,
                        )> = self
                            .active_effects
                            .iter()
                            .filter(|c| {
                                c.zone == GCG_ZONE_SUMMON && (*include_enemy || c.controller_id == controller)
                            })
                            .filter_map(|c| {
                                let acts: Vec<_> = c
                                    .triggers
                                    .iter()
                                    .filter(|t| t.timing == "on_end_phase" && !t.actions.is_empty())
                                    .map(|t| (t.consumes_usage, t.actions.clone()))
                                    .collect();
                                (!acts.is_empty()).then(|| {
                                    (
                                        c.guid,
                                        c.controller_id,
                                        c.zone,
                                        c.owner_char_guid,
                                        c.skills.clone(),
                                        acts,
                                    )
                                })
                            })
                            .collect();
                        if let Some((sguid, sctrl, szone, sowner, sskills, sacts)) =
                            candidates.choose(self.effect_rng()).cloned()
                            && depth < MAX_TRIGGER_DEPTH
                        {
                            let life_tok = self.life_token_id();
                            let tsk = sskills.first().copied().unwrap_or(0);
                            let mut consume = false;
                            for (c_use, acts) in sacts {
                                if tsk != 0 {
                                    Self::start_skill(sguid, tsk, messages);
                                }
                                self.execute_skill_effects(sctrl, sguid, tsk, &acts, &[], depth + 1, messages);
                                if tsk != 0 {
                                    messages.push(ef::GCGMessage {
                                        message: Some(ef::GCGMessagePayload::UseSkillEnd(ef::GCGMsgUseSkillEnd {
                                            card_guid: sguid,
                                            skill_id: tsk,
                                        })),
                                    });
                                }
                                if c_use {
                                    consume = true;
                                }
                            }
                            let mut remove_it = false;
                            if consume
                                && let Some(card) = self.active_effects.iter_mut().find(|c| c.guid == sguid)
                                && card.usages > 0
                            {
                                let old = card.usages;
                                card.usages -= 1;
                                messages.push(Self::token_change(
                                    sguid,
                                    life_tok,
                                    GCG_REASON_EFFECT,
                                    old,
                                    card.usages,
                                ));
                                if card.usages == 0 {
                                    remove_it = true;
                                }
                            }
                            if remove_it {
                                self.remove_active_effect_card(
                                    sguid,
                                    sctrl,
                                    szone,
                                    sowner,
                                    GCG_REASON_EFFECT,
                                    messages,
                                );
                            }
                        }
                    }
                    GcgSkillEffect::SacrificeSummonForDice => {
                        let target_guid = selected_targets.first().copied();
                        let found = self
                            .active_effects
                            .iter()
                            .find(|c| {
                                c.controller_id == controller
                                    && c.zone == GCG_ZONE_SUMMON
                                    && target_guid.is_none_or(|g| c.guid == g)
                            })
                            .map(|c| (c.guid, c.controller_id, c.zone, c.owner_char_guid));
                        if let Some((guid, ctrl, zone, owner)) = found {
                            self.remove_active_effect_card(guid, ctrl, zone, owner, GCG_REASON_EFFECT, messages);
                            self.execute_skill_effects(
                                controller,
                                source_guid,
                                skill_id,
                                &[GcgSkillEffect::CreateDice {
                                    element: OMNI_DIE,
                                    count: 2,
                                }],
                                &[],
                                depth + 1,
                                messages,
                            );
                        }
                    }
                    GcgSkillEffect::MulliganLowestCost { count } => {
                        let mut scored: Vec<(u32, u32)> = self
                            .hand_of(controller)
                            .iter()
                            .copied()
                            .map(|g| {
                                let cost = self
                                    .duel_data
                                    .card_list
                                    .iter()
                                    .find(|c| c.guid == g)
                                    .and_then(|c| self.action_card_costs.get(&c.gcg_config_id))
                                    .map(|m| m.values().sum::<u32>())
                                    .unwrap_or(0);
                                (cost, g)
                            })
                            .collect();
                        scored.sort_by_key(|&(cost, _)| cost);
                        let to_return: Vec<u32> = scored
                            .into_iter()
                            .take((*count).max(1) as usize)
                            .map(|(_, g)| g)
                            .collect();
                        if !to_return.is_empty() {
                            let n = to_return.len();
                            self.hand_of_mut(controller).retain(|g| !to_return.contains(g));
                            self.draw_pile_mut(controller).extend_from_slice(&to_return);
                            messages.push(Self::move_cards_msg(
                                controller,
                                GCG_ZONE_HAND,
                                GCG_ZONE_DECK,
                                GCG_REASON_EFFECT,
                                to_return,
                            ));
                            let space = MAX_HAND_SIZE.saturating_sub(self.hand_of(controller).len());
                            let take = n.min(space).min(self.draw_pile_mut(controller).len());
                            if take > 0 {
                                let drawn: Vec<u32> = self.draw_pile_mut(controller).drain(..take).collect();
                                self.hand_of_mut(controller).extend_from_slice(&drawn);
                                messages.push(Self::move_cards_msg(
                                    controller,
                                    GCG_ZONE_DECK,
                                    GCG_ZONE_HAND,
                                    GCG_REASON_EFFECT,
                                    drawn,
                                ));
                                if depth < MAX_TRIGGER_DEPTH {
                                    for _ in 0..take {
                                        self.fire_timed_triggers(
                                            controller,
                                            "on_draw_card",
                                            None,
                                            None,
                                            depth + 1,
                                            messages,
                                        );
                                        self.fire_timed_triggers(
                                            enemy,
                                            "on_opponent_draw",
                                            None,
                                            None,
                                            depth + 1,
                                            messages,
                                        );
                                    }
                                }
                            }
                        }
                    }
                    GcgSkillEffect::ModifyEquipmentUsage { delta } => {
                        let life_tok = self.life_token_id();
                        let active_guid = self.chars_of(controller)[self.active_idx_of(controller)].guid;
                        let target_char = selected_targets.first().copied().unwrap_or(active_guid);
                        if let Some(ef) = self.active_effects.iter_mut().find(|c| {
                            c.controller_id == controller
                                && c.zone == 4
                                && c.owner_char_guid == Some(target_char)
                                && c.usages > 0
                        }) {
                            let old = ef.usages;
                            ef.usages = if *delta >= 0 {
                                old.saturating_add(*delta as u32)
                            } else {
                                old.saturating_sub(delta.unsigned_abs())
                            };
                            messages.push(Self::token_change(
                                ef.guid,
                                life_tok,
                                GCG_REASON_EFFECT,
                                old,
                                ef.usages,
                            ));
                        }
                    }
                    GcgSkillEffect::CreateSupportCard { card_id } => {
                        self.create_support_card(controller, *card_id, None, GCG_REASON_EFFECT, messages);
                    }
                    GcgSkillEffect::ApplyEnemyHandDebuff { count, cost_increase } => {
                        let opp_hand: Vec<u32> = self
                            .hand_of(enemy)
                            .iter()
                            .copied()
                            .take((*count).max(1) as usize)
                            .collect();
                        let inc = (*cost_increase).max(1);
                        let inc_tok = self.cost_increase_token_id();
                        for g in opp_hand {
                            let entry = self.hand_cost_increases.entry(g).or_insert(0);
                            let old = *entry;
                            *entry = old.saturating_add(inc);
                            messages.push(Self::token_change(g, inc_tok, GCG_REASON_EFFECT, old, *entry));
                        }
                    }
                    GcgSkillEffect::SelfPiercingDamage { amount, all_allies } => {
                        if *all_allies {
                            self.deal_piercing_to_team(controller, None, source_guid, skill_id, *amount, messages);
                        } else {
                            let idx = self
                                .chars_of(controller)
                                .iter()
                                .position(|c| c.guid == source_guid && c.hp > 0)
                                .unwrap_or_else(|| self.active_idx_of(controller));
                            self.deal_piercing_to_single(
                                controller,
                                idx,
                                source_guid,
                                skill_id,
                                *amount,
                                messages,
                            );
                        }
                    }
                    GcgSkillEffect::ApplyEnemyAura { element } => {
                        let enemy_active = self.active_idx_of(enemy);
                        if let Some(rules) = self.elemental_rules.clone()
                            && let Some(target) = self.chars_of_mut(enemy).get_mut(enemy_active)
                            && target.hp > 0
                        {
                            let reactive = target.elemental_aura.iter().copied().find(|&aura| {
                                rules
                                    .reactions
                                    .iter()
                                    .any(|r| r.elements == [aura, *element] || r.elements == [*element, aura])
                            });
                            if reactive.is_some() {
                                let rx_rule = reactive.and_then(|aura| {
                                    rules
                                        .reactions
                                        .iter()
                                        .find(|r| r.elements == [aura, *element] || r.elements == [*element, aura])
                                        .cloned()
                                        .map(|r| (aura, r))
                                });
                                if let Some((aura, rule)) = rx_rule {
                                    let tguid = target.guid;
                                    target.elemental_aura.remove(&aura);
                                    if let Some(&tok) = rules.aura_tokens.get(&aura) {
                                        messages.push(Self::token_change(tguid, tok, GCG_REASON_EFFECT, 1, 0));
                                    }
                                    self.apply_reaction_aftermath(
                                        controller,
                                        enemy,
                                        enemy_active,
                                        source_guid,
                                        &rule,
                                        Some(aura),
                                        depth + 1,
                                        messages,
                                    );
                                }
                            } else if let Some(&tok) = rules.aura_tokens.get(element)
                                && target.elemental_aura.insert(*element)
                            {
                                messages.push(Self::token_change(target.guid, tok, GCG_REASON_EFFECT, 0, 1));
                            }
                        }
                    }
                    GcgSkillEffect::ResetLegendUsage => {
                        self.player_used_legend = false;
                        self.ai_used_legend = false;
                        messages.push(ef::GCGMessage {
                            message: Some(ef::GCGMessagePayload::UseLegend(ef::GcgMsgUseLegend {
                                controller_id: PLAYER_CONTROLLER,
                                is_use: false,
                                card_guid: 0,
                            })),
                        });
                        messages.push(ef::GCGMessage {
                            message: Some(ef::GCGMessagePayload::UseLegend(ef::GcgMsgUseLegend {
                                controller_id: AI_CONTROLLER,
                                is_use: false,
                                card_guid: 0,
                            })),
                        });
                    }
                    GcgSkillEffect::RecordPlayedCard { transform_status_id } => {
                        let rec_id = self.last_played_card_id;
                        if rec_id != 0 {
                            let status_id = *transform_status_id;
                            if let Some(ef_card) = self.active_effects.iter_mut().find(|c| c.guid == source_guid) {
                                ef_card.recorded_card_id = rec_id;
                                ef_card.rounds = 0;
                                if status_id != 0
                                    && let Some(next_meta) = self.card_catalog.get(&status_id).cloned()
                                {
                                    ef_card.card_id = status_id;
                                    ef_card.triggers = next_meta.triggers.into();
                                    ef_card.skills = next_meta.skills;
                                }
                            }
                        }
                    }
                    GcgSkillEffect::CreateRecordedCard => {
                        let rec_id = self
                            .active_effects
                            .iter()
                            .find(|c| c.guid == source_guid)
                            .map(|c| c.recorded_card_id)
                            .unwrap_or(0);
                        if rec_id != 0 && self.hand_of(controller).len() < MAX_HAND_SIZE {
                            let skills = self
                                .card_catalog
                                .get(&rec_id)
                                .map(|m| m.skills.clone())
                                .unwrap_or_default();
                            if !self.created_card_skills.contains_key(&rec_id) {
                                Arc::make_mut(&mut self.created_card_skills).insert(rec_id, skills.clone());
                            }
                            let guid = self.create_effect_card(controller, rec_id, Vec::new(), skills, messages);
                            self.hand_of_mut(controller).push(guid);
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::AddCards(ef::GCGMsgAddCards {
                                    reason: GCG_REASON_EFFECT,
                                    controller_id: controller,
                                    card_guid_list: vec![guid],
                                    zone: GCG_ZONE_HAND,
                                    ..Default::default()
                                })),
                            });
                            self.notify_non_initial_card_added_to_hand(controller, rec_id, depth + 1, messages);
                        }
                    }
                    GcgSkillEffect::GrantExtraAction => {
                        if controller == PLAYER_CONTROLLER {
                            self.grant_extra_action = true;
                        } else {
                            self.ai_grant_extra_action = true;
                        }
                    }
                    GcgSkillEffect::ReturnDiscardedToHand { count, cost_reduction } => {
                        let pool = if controller == PLAYER_CONTROLLER {
                            let take_n = (*count as usize).min(self.player_discarded_cards.len());
                            let start = self.player_discarded_cards.len() - take_n;
                            self.player_discarded_cards.drain(start..).collect::<Vec<_>>()
                        } else {
                            let take_n = (*count as usize).min(self.ai_discarded_cards.len());
                            let start = self.ai_discarded_cards.len() - take_n;
                            self.ai_discarded_cards.drain(start..).collect::<Vec<_>>()
                        };
                        let cost_dec_tok = if self.token_ids.cost_decrease != 0 {
                            self.token_ids.cost_decrease
                        } else {
                            33
                        };
                        let mut added = Vec::new();
                        let mut discounted_guids = Vec::new();
                        for cid in pool {
                            if self.hand_of(controller).len() >= MAX_HAND_SIZE {
                                break;
                            }
                            let skills = self
                                .card_catalog
                                .get(&cid)
                                .map(|m| m.skills.clone())
                                .unwrap_or_default();
                            let guid = self.create_effect_card(controller, cid, Vec::new(), skills, messages);
                            self.hand_of_mut(controller).push(guid);
                            if *cost_reduction > 0 {
                                let entry = self.hand_cost_discounts.entry(guid).or_insert(0);
                                let old = *entry;
                                *entry = old.saturating_add(*cost_reduction);
                                discounted_guids.push((guid, old, *entry));
                            }
                            added.push(guid);
                        }
                        if !added.is_empty() {
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::AddCards(ef::GCGMsgAddCards {
                                    reason: GCG_REASON_EFFECT,
                                    controller_id: controller,
                                    card_guid_list: added,
                                    zone: GCG_ZONE_HAND,
                                    ..Default::default()
                                })),
                            });
                            for (g, old, new_v) in discounted_guids {
                                messages.push(Self::token_change(g, cost_dec_tok, GCG_REASON_EFFECT, old, new_v));
                            }
                        }
                    }
                    GcgSkillEffect::SetActiveHp { hp, both_sides } => {
                        let sides: &[u32] = if *both_sides {
                            &[PLAYER_CONTROLLER, AI_CONTROLLER]
                        } else {
                            &[controller]
                        };
                        for &side in sides {
                            let idx = self.active_idx_of(side);
                            let (guid, old_hp, new_hp) = {
                                let ch = &mut self.chars_of_mut(side)[idx];
                                if ch.hp == 0 {
                                    continue;
                                }
                                let old = ch.hp;
                                ch.hp = (*hp).min(ch.max_hp).max(1);
                                (ch.guid, old, ch.hp)
                            };
                            if old_hp != new_hp {
                                messages.push(Self::token_change(
                                    guid,
                                    GCG_TOKEN_HP,
                                    GCG_REASON_EFFECT,
                                    old_hp,
                                    new_hp,
                                ));
                            }
                        }
                    }
                    GcgSkillEffect::SwitchOwnerToActive => {
                        let owner_guid = self
                            .active_effects
                            .iter()
                            .find(|c| c.guid == source_guid)
                            .and_then(|c| c.owner_char_guid)
                            .unwrap_or(source_guid);
                        if let Some(idx) = self
                            .chars_of(controller)
                            .iter()
                            .position(|c| c.guid == owner_guid && c.hp > 0)
                            && idx != self.active_idx_of(controller)
                        {
                            let prev_guid = self.chars_of(controller)[self.active_idx_of(controller)].guid;
                            self.prepared_skills.retain(|p| p.char_guid != prev_guid);
                            self.set_active_idx(controller, idx);
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::SelectOnStageByEffect(
                                    ef::GcgMsgSelectOnStageByEffect {
                                        skill_id,
                                        card_guid: owner_guid,
                                        controller_id: controller,
                                    },
                                )),
                            });
                            if depth < MAX_TRIGGER_DEPTH {
                                self.fire_timed_triggers(
                                    controller,
                                    "on_switch_in",
                                    Some(owner_guid),
                                    None,
                                    depth + 1,
                                    messages,
                                );
                                self.fire_timed_triggers(
                                    enemy,
                                    "on_opponent_switch",
                                    None,
                                    None,
                                    depth + 1,
                                    messages,
                                );
                            }
                        }
                    }
                    GcgSkillEffect::ModifyNightsoul {
                        delta,
                        trigger_at,
                        on_reach_status_id,
                        on_reach_dmg,
                        on_reach_element,
                    } => {
                        let owner_guid = self
                            .active_effects
                            .iter()
                            .find(|c| c.guid == source_guid)
                            .and_then(|c| c.owner_char_guid);
                        let ns_idx = self.active_effects.iter().position(|c| {
                            c.controller_id == controller
                                && self
                                    .card_catalog
                                    .get(&c.card_id)
                                    .is_some_and(|m| m.is_nightsoul_blessing)
                                && (owner_guid.is_none() || c.owner_char_guid == owner_guid)
                        });
                        if let Some(i) = ns_idx {
                            let life_tok = self.life_token_id();
                            let nyx_tok = self.nyx_token_id();
                            let disp_tok = self
                                .card_catalog
                                .get(&self.active_effects[i].card_id)
                                .and_then(|m| m.tokens.contains_key(&nyx_tok).then_some(nyx_tok))
                                .unwrap_or(life_tok);
                            let (ns_guid, ns_zone, ns_owner, reached, depleted) = {
                                let ef = &mut self.active_effects[i];
                                let old = ef.nightsoul;
                                if *delta >= 0 {
                                    ef.nightsoul = old.saturating_add(*delta as u32).min(2);
                                } else {
                                    ef.nightsoul = old.saturating_sub(delta.unsigned_abs());
                                }
                                ef.usages = ef.nightsoul;
                                if old != ef.nightsoul {
                                    messages.push(Self::token_change(
                                        ef.guid,
                                        disp_tok,
                                        GCG_REASON_EFFECT,
                                        old,
                                        ef.nightsoul,
                                    ));
                                }
                                (
                                    ef.guid,
                                    ef.zone,
                                    ef.owner_char_guid,
                                    *trigger_at > 0 && ef.nightsoul >= *trigger_at,
                                    ef.nightsoul == 0,
                                )
                            };
                            if *delta < 0 && depth < MAX_TRIGGER_DEPTH {
                                self.fire_timed_triggers(
                                    controller,
                                    "on_consume_nightsoul",
                                    ns_owner,
                                    None,
                                    depth + 1,
                                    messages,
                                );
                            }
                            if reached {
                                if *on_reach_status_id != 0
                                    && let Some(ow) = ns_owner
                                {
                                    self.spawn_or_refresh_char_status(
                                        controller,
                                        ow,
                                        *on_reach_status_id,
                                        0,
                                        GCG_REASON_EFFECT,
                                        messages,
                                    );
                                    if let Some(ef) = self.active_effects.iter_mut().find(|c| c.guid == ns_guid) {
                                        let old = ef.nightsoul;
                                        ef.nightsoul = 0;
                                        ef.usages = 0;
                                        messages.push(Self::token_change(
                                            ns_guid,
                                            disp_tok,
                                            GCG_REASON_EFFECT,
                                            old,
                                            0,
                                        ));
                                    }
                                }
                                if *on_reach_dmg > 0 {
                                    let enemy_idx = self.active_idx_of(enemy);
                                    self.deal_universal_damage(
                                        controller,
                                        enemy,
                                        enemy_idx,
                                        source_guid,
                                        skill_id,
                                        *on_reach_dmg,
                                        Some(*on_reach_element),
                                        "effect",
                                        false,
                                        false,
                                        false,
                                        depth + 1,
                                        messages,
                                    );
                                }
                            } else if depleted {
                                self.remove_active_effect_card(
                                    ns_guid,
                                    controller,
                                    ns_zone,
                                    ns_owner,
                                    GCG_REASON_EFFECT,
                                    messages,
                                );
                            }
                        }
                    }
                    GcgSkillEffect::ConsumeCoreAndDiscardDeckDmg { core_ids, element } => {
                        let core_idx = self.active_effects.iter().position(|c| {
                            c.controller_id == controller && core_ids.contains(&c.card_id) && c.usages > 0
                        });
                        if let Some(ci) = core_idx {
                            let life_tok = self.life_token_id();
                            let (cguid, czone, cowner, zeroed) = {
                                let ef = &mut self.active_effects[ci];
                                let old = ef.usages;
                                ef.usages = old.saturating_sub(1);
                                messages.push(Self::token_change(
                                    ef.guid,
                                    life_tok,
                                    GCG_REASON_EFFECT,
                                    old,
                                    ef.usages,
                                ));
                                (ef.guid, ef.zone, ef.owner_char_guid, ef.usages == 0)
                            };
                            if zeroed {
                                self.remove_active_effect_card(
                                    cguid,
                                    controller,
                                    czone,
                                    cowner,
                                    GCG_REASON_EFFECT,
                                    messages,
                                );
                            }
                            let mut dmg = 1u32;
                            if let Some(top_guid) = self.draw_pile_mut(controller).pop() {
                                if let Some(cid) = self
                                    .duel_data
                                    .card_list
                                    .iter()
                                    .find(|c| c.guid == top_guid)
                                    .map(|c| c.gcg_config_id)
                                {
                                    dmg = self
                                        .action_card_costs
                                        .get(&cid)
                                        .map(|costs| {
                                            costs
                                                .iter()
                                                .filter(|(k, _)| k.starts_with("GCG_COST_DICE_"))
                                                .map(|(_, &v)| v)
                                                .sum::<u32>()
                                        })
                                        .unwrap_or(1)
                                        .max(1);
                                    if controller == PLAYER_CONTROLLER {
                                        self.player_discarded_cards.push(cid);
                                    } else {
                                        self.ai_discarded_cards.push(cid);
                                    }
                                }
                                messages.push(ef::GCGMessage {
                                    message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                                        card_guid_list: vec![top_guid],
                                        controller_id: controller,
                                        zone: GCG_ZONE_DECK,
                                        reason: GCG_REASON_EFFECT,
                                    })),
                                });
                            }
                            let enemy_idx = self.active_idx_of(enemy);
                            self.deal_universal_damage(
                                controller,
                                enemy,
                                enemy_idx,
                                source_guid,
                                skill_id,
                                dmg,
                                Some(*element),
                                "effect",
                                false,
                                false,
                                false,
                                depth + 1,
                                messages,
                            );
                        }
                    }
                    GcgSkillEffect::TransferStatusToActive { card_id } => {
                        if let Some(next_guid) =
                            self.chars_of(controller).iter().find(|c| c.hp > 0).map(|c| c.guid)
                        {
                            self.spawn_or_refresh_char_status(
                                controller,
                                next_guid,
                                *card_id,
                                0,
                                GCG_REASON_EFFECT,
                                messages,
                            );
                        }
                    }
                    GcgSkillEffect::RandomHealOrSelfPiercing { heal, piercing } => {
                        let idx = self.active_idx_of(controller);
                        let target_guid = self.chars_of(controller)[idx].guid;
                        if self.effect_rng().random::<bool>() {
                            if self.heal_character_respecting_bond(controller, target_guid, *heal, messages)
                                && depth < MAX_TRIGGER_DEPTH
                            {
                                self.fire_timed_triggers(
                                    controller,
                                    "on_after_heal",
                                    Some(target_guid),
                                    None,
                                    depth + 1,
                                    messages,
                                );
                            }
                        } else {
                            self.deal_piercing_to_single(
                                controller,
                                idx,
                                source_guid,
                                skill_id,
                                *piercing,
                                messages,
                            );
                        }
                    }
                    GcgSkillEffect::StackThresholdDamage {
                        threshold,
                        damage,
                        element,
                    } => {
                        let counter_tok = self.counter_token_id();
                        let fired =
                            if let Some(ef) = self.active_effects.iter_mut().find(|c| c.guid == source_guid) {
                                let old = ef.stacks;
                                ef.stacks = old.saturating_add(1);
                                let thresh = (*threshold).max(1);
                                let trigger_now = ef.stacks >= thresh;
                                if trigger_now {
                                    ef.stacks -= thresh;
                                }
                                messages.push(Self::token_change(
                                    ef.guid,
                                    counter_tok,
                                    GCG_REASON_EFFECT,
                                    old,
                                    ef.stacks,
                                ));
                                trigger_now
                            } else {
                                false
                            };
                        if fired {
                            let enemy_idx = self.active_idx_of(enemy);
                            self.deal_universal_damage(
                                controller,
                                enemy,
                                enemy_idx,
                                source_guid,
                                skill_id,
                                *damage,
                                Some(*element),
                                "effect",
                                false,
                                false,
                                false,
                                depth + 1,
                                messages,
                            );
                        }
                    }
                    GcgSkillEffect::StackChanceCreateStatus { per_stack_pct, card_id } => {
                        let counter_tok = self.counter_token_id();
                        let cur_stacks = self
                            .active_effects
                            .iter()
                            .find(|c| c.guid == source_guid)
                            .map(|c| c.stacks.max(c.usages))
                            .unwrap_or(1);
                        let pct = cur_stacks.saturating_mul(*per_stack_pct).min(100);
                        let roll = self.effect_rng().random_range(0..100);
                        if roll < pct {
                            if let Some(ef) = self.active_effects.iter_mut().find(|c| c.guid == source_guid) {
                                let old = ef.stacks;
                                ef.stacks /= 2;
                                if old != ef.stacks {
                                    messages.push(Self::token_change(
                                        ef.guid,
                                        counter_tok,
                                        GCG_REASON_EFFECT,
                                        old,
                                        ef.stacks,
                                    ));
                                }
                            }
                            self.spawn_or_refresh_combat_status(
                                controller,
                                *card_id,
                                0,
                                0,
                                GCG_REASON_EFFECT,
                                messages,
                            );
                        }
                    }
                    GcgSkillEffect::RemoveDice { count } => {
                        let to_spend: Vec<u32> = self
                            .dice_of(controller)
                            .iter()
                            .enumerate()
                            .filter(|&(_, &side)| side != SPENT_DIE)
                            .take(*count as usize)
                            .map(|(i, _)| i as u32)
                            .collect();
                        if !to_spend.is_empty() {
                            Self::spend_dice(self.dice_of_mut(controller), &to_spend);
                            messages.push(Self::cost_dice_msg(controller, GCG_REASON_EFFECT, to_spend));
                        }
                    }
                    GcgSkillEffect::DrawOtherSide { count } => {
                        let other = Self::opponent_of(controller);
                        let other_passed = if other == AI_CONTROLLER {
                            self.ai_passed
                        } else {
                            self.player_passed
                        };
                        if !other_passed && depth < MAX_TRIGGER_DEPTH {
                            self.execute_skill_effects(
                                other,
                                source_guid,
                                skill_id,
                                &[GcgSkillEffect::DrawCards { count: *count }],
                                &[],
                                depth + 1,
                                messages,
                            );
                        }
                    }
                    GcgSkillEffect::AddUsage {
                        amount,
                        max_usages,
                        card_id,
                    } => {
                        let life_tok = self.life_token_id();
                        let ef_opt = if *card_id != 0 {
                            self.active_effects
                                .iter_mut()
                                .find(|c| c.controller_id == controller && c.card_id == *card_id)
                        } else {
                            self.active_effects.iter_mut().find(|c| c.guid == source_guid)
                        };
                        if let Some(ef) = ef_opt {
                            let old = ef.usages;
                            let cap = if *max_usages > 0 { *max_usages } else { u32::MAX };
                            ef.usages = old.saturating_add(*amount).min(cap);
                            if ef.usages != old {
                                messages.push(Self::token_change(
                                    ef.guid,
                                    life_tok,
                                    GCG_REASON_EFFECT,
                                    old,
                                    ef.usages,
                                ));
                            }
                        }
                    }
                    GcgSkillEffect::EquipModifyCard { card_id } => {
                        let owner_guid = if self
                            .chars_of(controller)
                            .iter()
                            .any(|c| c.guid == source_guid && c.hp > 0)
                        {
                            source_guid
                        } else {
                            self.chars_of(controller)[self.active_idx_of(controller)].guid
                        };
                        if let Some(meta) = self.card_catalog.get(card_id).cloned() {
                            let slot = self
                                .equipment_card_slots
                                .get(card_id)
                                .cloned()
                                .unwrap_or_else(|| "GCG_TAG_VEHICLE".to_string());
                            let tokens = meta
                                .tokens
                                .iter()
                                .filter_map(|(&k, &v)| (v > 0).then_some(ef::GcgToken { key: k, value: v }))
                                .collect();
                            let guid = self.create_effect_card(
                                controller,
                                *card_id,
                                tokens,
                                meta.skills.clone(),
                                messages,
                            );
                            let prev = if controller == PLAYER_CONTROLLER {
                                self.player_equipment.insert((owner_guid, slot), guid)
                            } else {
                                self.ai_equipment.insert((owner_guid, slot), guid)
                            };
                            if let Some(prev) = prev {
                                self.active_effects.retain(|c| c.guid != prev);
                                messages.push(ef::GCGMessage {
                                    message: Some(ef::GCGMessagePayload::ModifyRemove(ef::GcgMsgModifyRemove {
                                        controller_id: controller,
                                        owner_card_guid: owner_guid,
                                        card_guid_list: vec![prev],
                                        reason: GCG_REASON_EFFECT,
                                    })),
                                });
                            }
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::ModifyAdd(ef::GcgMsgModifyAdd {
                                    controller_id: controller,
                                    owner_card_guid: owner_guid,
                                    pos: 0,
                                    card_guid_list: vec![guid],
                                    reason: GCG_REASON_EFFECT,
                                })),
                            });
                            let _ = self
                                .register_played_equipment_for(controller, guid, owner_guid, *card_id, messages);
                        }
                    }
                    GcgSkillEffect::TransformCard { new_card_id } => {
                        if let Some(new_meta) = self.card_catalog.get(new_card_id).cloned()
                            && let Some(ef) = self.active_effects.iter_mut().find(|c| c.guid == source_guid)
                        {
                            ef.card_id = *new_card_id;
                            ef.triggers = new_meta.triggers.into();
                            ef.skills = new_meta.skills.clone();
                            if let Some(card) = Arc::make_mut(&mut self.duel_data)
                                .card_list
                                .iter_mut()
                                .find(|c| c.guid == source_guid)
                            {
                                card.gcg_config_id = *new_card_id;
                                card.id = *new_card_id;
                                card.skill_id_list = new_meta.skills;
                                messages.push(ef::GCGMessage {
                                    message: Some(ef::GCGMessagePayload::CardUpdate(ef::GcgMsgCardUpdate {
                                        card: Some(card.clone()),
                                    })),
                                });
                            }
                        }
                    }
                    GcgSkillEffect::ConsumeBondOfLife {
                        target_enemy,
                        max_stacks,
                        dmg_per_stack,
                        dmg_element,
                        heal_per_stack,
                    } => {
                        let bond_id = self.token_ids.bond_of_life_id;
                        if bond_id != 0 {
                            let life_tok = self.life_token_id();
                            let (target_ctrl, target_guid) = if *target_enemy {
                                let idx = self.active_idx_of(enemy);
                                (enemy, self.chars_of(enemy)[idx].guid)
                            } else {
                                let g = if self.chars_of(controller).iter().any(|c| c.guid == source_guid) {
                                    source_guid
                                } else {
                                    self.chars_of(controller)[self.active_idx_of(controller)].guid
                                };
                                (controller, g)
                            };
                            let mut consumed = 0u32;
                            let mut to_rm = None;
                            if let Some(ef) = self.active_effects.iter_mut().find(|c| {
                                c.controller_id == target_ctrl
                                    && c.owner_char_guid == Some(target_guid)
                                    && c.card_id == bond_id
                                    && c.usages > 0
                            }) {
                                let cap = if *max_stacks > 0 { *max_stacks } else { ef.usages };
                                consumed = ef.usages.min(cap);
                                let old = ef.usages;
                                ef.usages -= consumed;
                                messages.push(Self::token_change(
                                    ef.guid,
                                    life_tok,
                                    GCG_REASON_EFFECT,
                                    old,
                                    ef.usages,
                                ));
                                if ef.usages == 0 {
                                    to_rm = Some((ef.guid, ef.controller_id, ef.zone, ef.owner_char_guid));
                                }
                            }
                            if let Some((g, ctrl, z, ow)) = to_rm {
                                self.remove_active_effect_card(g, ctrl, z, ow, GCG_REASON_EFFECT, messages);
                            }
                            if consumed > 0 {
                                if *dmg_per_stack > 0 && !self.finished {
                                    let enemy_idx = self.active_idx_of(enemy);
                                    self.deal_universal_damage(
                                        controller,
                                        enemy,
                                        enemy_idx,
                                        source_guid,
                                        skill_id,
                                        consumed.saturating_mul(*dmg_per_stack),
                                        Some(*dmg_element),
                                        "effect",
                                        false,
                                        false,
                                        false,
                                        depth + 1,
                                        messages,
                                    );
                                }
                                if *heal_per_stack > 0 && !self.finished {
                                    let self_guid =
                                        if self.chars_of(controller).iter().any(|c| c.guid == source_guid) {
                                            source_guid
                                        } else {
                                            self.chars_of(controller)[self.active_idx_of(controller)].guid
                                        };
                                    let heal_amt = consumed.saturating_mul(*heal_per_stack);
                                    if self
                                        .heal_character_respecting_bond(controller, self_guid, heal_amt, messages)
                                        && depth < MAX_TRIGGER_DEPTH
                                    {
                                        self.fire_timed_triggers(
                                            controller,
                                            "on_after_heal",
                                            Some(self_guid),
                                            None,
                                            depth + 1,
                                            messages,
                                        );
                                    }
                                }
                            }
                        }
                    }
                    GcgSkillEffect::ConsumeStatusForBonus {
                        card_id,
                        dmg_bonus,
                        dmg_element,
                        spawn_combat_status,
                    } => {
                        let found = self
                            .active_effects
                            .iter()
                            .find(|c| c.controller_id == controller && c.card_id == *card_id)
                            .map(|c| (c.guid, c.controller_id, c.zone, c.owner_char_guid));
                        if let Some((g, ctrl, z, ow)) = found {
                            self.remove_active_effect_card(g, ctrl, z, ow, GCG_REASON_EFFECT, messages);
                            if *spawn_combat_status != 0 {
                                self.spawn_or_refresh_combat_status(
                                    controller,
                                    *spawn_combat_status,
                                    0,
                                    0,
                                    GCG_REASON_EFFECT,
                                    messages,
                                );
                            }
                            if *dmg_bonus > 0 && !self.finished {
                                let enemy_idx = self.active_idx_of(enemy);
                                self.deal_universal_damage(
                                    controller,
                                    enemy,
                                    enemy_idx,
                                    source_guid,
                                    skill_id,
                                    *dmg_bonus,
                                    Some(*dmg_element),
                                    "effect",
                                    false,
                                    false,
                                    false,
                                    depth + 1,
                                    messages,
                                );
                            }
                        }
                    }
                    GcgSkillEffect::DiscardDeckTop { count, both_sides } => {
                        let sides: &[u32] = if *both_sides {
                            &[controller, enemy]
                        } else {
                            &[controller]
                        };
                        for &side in sides {
                            let take = (*count as usize).min(self.draw_pile_mut(side).len());
                            if take > 0 {
                                let mut removed = Vec::with_capacity(take);
                                for _ in 0..take {
                                    if let Some(g) = self.draw_pile_mut(side).first().copied() {
                                        self.draw_pile_mut(side).remove(0);
                                        if let Some(cid) = self
                                            .duel_data
                                            .card_list
                                            .iter()
                                            .find(|c| c.guid == g)
                                            .map(|c| c.gcg_config_id)
                                        {
                                            if side == PLAYER_CONTROLLER {
                                                self.player_discarded_cards.push(cid);
                                            } else {
                                                self.ai_discarded_cards.push(cid);
                                            }
                                        }
                                        removed.push(g);
                                    }
                                }
                                if !removed.is_empty() {
                                    messages.push(ef::GCGMessage {
                                        message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                                            card_guid_list: removed,
                                            controller_id: side,
                                            zone: GCG_ZONE_DECK,
                                            reason: GCG_REASON_EFFECT,
                                        })),
                                    });
                                }
                            }
                        }
                    }
                    GcgSkillEffect::DiscardSpecificHandCard {
                        card_id,
                        max_count,
                        heal_most_injured_per,
                        bonus_dmg_per,
                        dmg_element,
                        spawn_enemy_status,
                        prepare_skill_id,
                    } => {
                        let matching: Vec<u32> = self
                            .hand_of(controller)
                            .iter()
                            .copied()
                            .filter(|&g| {
                                self.duel_data
                                    .card_list
                                    .iter()
                                    .any(|c| c.guid == g && c.gcg_config_id == *card_id)
                            })
                            .take((*max_count).max(1) as usize)
                            .collect();
                        let count = matching.len() as u32;
                        if count > 0 {
                            self.hand_of_mut(controller).retain(|g| !matching.contains(g));
                            for &g in &matching {
                                self.hand_cost_discounts.remove(&g);
                                self.hand_cost_increases.remove(&g);
                            }
                            if controller == PLAYER_CONTROLLER {
                                for _ in 0..count {
                                    self.player_discarded_cards.push(*card_id);
                                }
                            } else {
                                for _ in 0..count {
                                    self.ai_discarded_cards.push(*card_id);
                                }
                            }
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                                    card_guid_list: matching,
                                    controller_id: controller,
                                    zone: GCG_ZONE_HAND,
                                    reason: GCG_REASON_EFFECT,
                                })),
                            });
                            if depth < MAX_TRIGGER_DEPTH {
                                self.fire_timed_triggers(
                                    controller,
                                    "on_discard_or_tune",
                                    None,
                                    None,
                                    depth + 1,
                                    messages,
                                );
                            }
                            if *heal_most_injured_per > 0 && !self.finished {
                                for _ in 0..count {
                                    let tgt = self
                                        .chars_of(controller)
                                        .iter()
                                        .filter(|c| c.hp > 0 && c.hp < c.max_hp)
                                        .max_by_key(|c| c.max_hp.saturating_sub(c.hp))
                                        .map(|c| c.guid);
                                    if let Some(g) = tgt {
                                        self.heal_character_respecting_bond(
                                            controller,
                                            g,
                                            *heal_most_injured_per,
                                            messages,
                                        );
                                    }
                                }
                            }
                            if *bonus_dmg_per > 0 && !self.finished {
                                let enemy_idx = self.active_idx_of(enemy);
                                self.deal_universal_damage(
                                    controller,
                                    enemy,
                                    enemy_idx,
                                    source_guid,
                                    skill_id,
                                    count.saturating_mul(*bonus_dmg_per),
                                    Some(*dmg_element),
                                    "effect",
                                    false,
                                    false,
                                    false,
                                    depth + 1,
                                    messages,
                                );
                            }
                            if *spawn_enemy_status != 0 && !self.finished {
                                self.spawn_or_refresh_combat_status(
                                    enemy,
                                    *spawn_enemy_status,
                                    0,
                                    0,
                                    GCG_REASON_EFFECT,
                                    messages,
                                );
                            }
                            if *prepare_skill_id != 0 && !self.finished {
                                self.execute_skill_effects(
                                    controller,
                                    source_guid,
                                    skill_id,
                                    &[GcgSkillEffect::PrepareSkill {
                                        skill_id: *prepare_skill_id,
                                        turns: 1,
                                    }],
                                    &[],
                                    depth + 1,
                                    messages,
                                );
                            }
                        }
                    }
                    GcgSkillEffect::GainSpecialEnergy { amount, target_char_id } => {
                        let idx = if *target_char_id != 0 {
                            self.chars_of(controller)
                                .iter()
                                .position(|c| c.card_id == *target_char_id && c.hp > 0)
                        } else {
                            self.chars_of(controller)
                                .iter()
                                .position(|c| c.guid == source_guid && c.hp > 0)
                                .or_else(|| {
                                    self.chars_of(controller)
                                        .iter()
                                        .position(|c| c.is_special_energy && c.hp > 0)
                                })
                                .or_else(|| Some(self.active_idx_of(controller)))
                        };
                        if let Some(i) = idx
                            && let Some(ch) = self.chars_of_mut(controller).get_mut(i)
                            && ch.hp > 0
                        {
                            let old = ch.energy;
                            ch.energy = old.saturating_add(*amount).min(ch.max_energy);
                            if old != ch.energy {
                                messages.push(Self::token_change(
                                    ch.guid,
                                    ch.energy_token_id,
                                    GCG_REASON_EFFECT,
                                    old,
                                    ch.energy,
                                ));
                            }
                        }
                    }
                    GcgSkillEffect::ConsumeAllEnergyForDamage {
                        element,
                        bonus_status_id,
                        bonus_threshold,
                        base_piercing_standby,
                        bonus_piercing_standby,
                        bonus_piercing_threshold,
                    } => {
                        let active_idx = self.active_idx_of(controller);
                        let (attacker_guid, consumed) = {
                            let ch = &mut self.chars_of_mut(controller)[active_idx];
                            let old = ch.energy;
                            ch.energy = 0;
                            if old != 0 {
                                messages.push(Self::token_change(
                                    ch.guid,
                                    ch.energy_token_id,
                                    GCG_REASON_ATTACK,
                                    old,
                                    0,
                                ));
                            }
                            (ch.guid, old)
                        };
                        if consumed > 0 && !self.finished {
                            let enemy_idx = self.active_idx_of(enemy);
                            self.deal_universal_damage(
                                controller,
                                enemy,
                                enemy_idx,
                                attacker_guid,
                                skill_id,
                                consumed,
                                Some(*element),
                                "Q",
                                false,
                                false,
                                false,
                                depth + 1,
                                messages,
                            );
                        }
                        let piercing = if *bonus_piercing_threshold > 0 && consumed >= *bonus_piercing_threshold {
                            *bonus_piercing_standby
                        } else {
                            *base_piercing_standby
                        };
                        if piercing > 0 && !self.finished {
                            let enemy_active = self.active_idx_of(enemy);
                            self.deal_piercing_to_team(
                                enemy,
                                Some(enemy_active),
                                attacker_guid,
                                skill_id,
                                piercing,
                                messages,
                            );
                        }
                        if *bonus_status_id != 0
                            && *bonus_threshold > 0
                            && consumed >= *bonus_threshold
                            && !self.finished
                        {
                            self.spawn_or_refresh_char_status(
                                controller,
                                attacker_guid,
                                *bonus_status_id,
                                0,
                                GCG_REASON_EFFECT,
                                messages,
                            );
                        }
                    }
                }
            }
        }

        pub(super) fn check_stack_threshold_for(
            &mut self,
            ef_guid: u32,
            depth: u8,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            if self.finished || depth >= MAX_TRIGGER_DEPTH {
                return;
            }
            let counter_tok = self.counter_token_id();
            let found = self.active_effects.iter().find(|c| c.guid == ef_guid).and_then(|c| {
                c.triggers
                    .iter()
                    .enumerate()
                    .find(|(tr_idx, t)| {
                        t.timing == "on_stack_threshold"
                            && !t.actions.is_empty()
                            && !Self::trigger_round_limit_reached(c.trigger_uses(*tr_idx), t)
                            && self.trigger_conditions_met(
                                c.controller_id,
                                c.owner_char_guid,
                                c.has_counter_token,
                                c.stacks,
                                c.usages,
                                0,
                                t,
                                None,
                                None,
                            )
                            && c.stacks >= t.requires_min_stacks.max(1)
                    })
                    .map(|(tr_idx, t)| {
                        (
                            tr_idx,
                            c.controller_id,
                            c.zone,
                            c.owner_char_guid,
                            c.skills.first().copied().unwrap_or(0),
                            t.requires_min_stacks.max(1),
                            t.consume_all_stacks,
                            t.discard_self_on_trigger,
                            t.actions.clone(),
                        )
                    })
            });
            let Some((tr_idx, ctrl, zone, owner, tsk, req_stacks, clear_all, discard_self, acts)) = found else {
                return;
            };
            if let Some(card) = self.active_effects.iter_mut().find(|c| c.guid == ef_guid) {
                card.inc_trigger_uses(tr_idx);
                let old = card.stacks;
                card.stacks = if clear_all { 0 } else { old.saturating_sub(req_stacks) };
                if old != card.stacks {
                    messages.push(Self::token_change(
                        ef_guid,
                        counter_tok,
                        GCG_REASON_EFFECT,
                        old,
                        card.stacks,
                    ));
                }
            }
            if tsk != 0 {
                Self::start_skill(ef_guid, tsk, messages);
            }
            self.execute_skill_effects(ctrl, ef_guid, tsk, &acts, &[], depth + 1, messages);
            if tsk != 0 {
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::UseSkillEnd(ef::GCGMsgUseSkillEnd {
                        card_guid: ef_guid,
                        skill_id: tsk,
                    })),
                });
            }
            if discard_self {
                self.remove_active_effect_card(ef_guid, ctrl, zone, owner, GCG_REASON_EFFECT, messages);
            }
        }

        pub(super) fn apply_roll_phase_guarantees(&mut self, controller: u32) {
            let active_elem = self.chars_of(controller)[self.active_idx_of(controller)]
                .element_face
                .unwrap_or(OMNI_DIE);
            let mut guaranteed: Vec<i32> = Vec::new();
            for ef in &mut self.active_effects {
                if ef.controller_id != controller {
                    continue;
                }
                for tr in ef.triggers.iter() {
                    if tr.timing == "on_roll_phase" && !tr.roll_guarantee_elements.is_empty() {
                        for &f in &tr.roll_guarantee_elements {
                            guaranteed.push(if f == 0 { active_elem } else { f.clamp(1, OMNI_DIE) });
                        }
                    }
                }
            }
            let dice = self.dice_of_mut(controller);
            for (i, &face) in guaranteed.iter().enumerate() {
                if i < dice.len() {
                    dice[i] = face;
                }
            }
        }

        pub(super) fn notify_non_initial_card_added_to_hand(
            &mut self,
            controller: u32,
            card_id: u32,
            depth: u8,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            if self.finished || depth >= MAX_TRIGGER_DEPTH || card_id == 0 {
                return;
            }
            let is_initial = if controller == PLAYER_CONTROLLER {
                self.player_initial_deck.contains(&card_id)
            } else {
                self.ai_initial_deck.contains(&card_id)
            };
            if !is_initial {
                self.fire_timed_triggers(controller, "on_non_initial_added_to_hand", None, None, depth, messages);
            }
        }

        pub(super) fn fire_timed_triggers(
            &mut self,
            controller: u32,
            timing: &str,
            actor_char_guid: Option<u32>,
            incoming_damage_element: Option<u32>,
            depth: u8,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            self.fire_timed_triggers_full(
                controller,
                timing,
                actor_char_guid,
                incoming_damage_element,
                None,
                None,
                false,
                depth,
                messages,
            );
        }

        pub(super) fn fire_timed_triggers_either_side(
            &mut self,
            controller: u32,
            timing: &str,
            actor_char_guid: Option<u32>,
            incoming_damage_element: Option<u32>,
            depth: u8,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            self.fire_timed_triggers_full(
                controller,
                timing,
                actor_char_guid,
                incoming_damage_element,
                None,
                None,
                true,
                depth,
                messages,
            );
        }

        pub(super) fn fire_before_action_triggers(
            &mut self,
            acting_controller: u32,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            if self.finished {
                return;
            }
            let active_guid = self
                .chars_of(acting_controller)
                .get(self.active_idx_of(acting_controller))
                .map(|c| c.guid);
            self.fire_timed_triggers(acting_controller, "on_before_action", active_guid, None, 0, messages);
            if !self.finished {
                let opp = Self::opponent_of(acting_controller);
                self.fire_timed_triggers_either_side(opp, "on_before_action", None, None, 0, messages);
            }
        }

        #[allow(clippy::too_many_arguments)]
        pub(super) fn fire_timed_triggers_filtered(
            &mut self,
            controller: u32,
            timing: &str,
            actor_char_guid: Option<u32>,
            incoming_damage_element: Option<u32>,
            allowed_guids: Option<&std::collections::HashSet<u32>>,
            depth: u8,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            self.fire_timed_triggers_full(
                controller,
                timing,
                actor_char_guid,
                incoming_damage_element,
                None,
                allowed_guids,
                false,
                depth,
                messages,
            );
        }

        #[allow(clippy::too_many_arguments)]
        pub(super) fn fire_timed_triggers_full(
            &mut self,
            controller: u32,
            timing: &str,
            actor_char_guid: Option<u32>,
            incoming_damage_element: Option<u32>,
            reaction_kind: Option<&str>,
            allowed_guids: Option<&std::collections::HashSet<u32>>,
            either_side_only: bool,
            depth: u8,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            if self.finished || depth >= MAX_TRIGGER_DEPTH {
                return;
            }
            let life_tok = self.life_token_id();

            if timing == "on_play_card" || timing == "on_opponent_play_card" {
                let is_opp = timing == "on_opponent_play_card";
                for ef in &mut self.active_effects {
                    if ef.controller_id == controller
                        && allowed_guids.is_none_or(|set| set.contains(&ef.guid))
                        && ef.triggers.iter().any(|t| {
                            t.timing == "on_play_card"
                                && t.requires_opponent_play == is_opp
                                && t.requires_action_card_count > 0
                        })
                    {
                        let non_init_only = ef
                            .triggers
                            .iter()
                            .any(|t| t.timing == "on_play_card" && t.requires_non_initial_card);
                        if !non_init_only || self.last_played_was_non_initial {
                            ef.cards_played_while_active = ef.cards_played_while_active.saturating_add(1);
                        }
                    }
                }
            }

            let passive_actions: Vec<(u32, u32, Vec<u32>, Vec<GcgSkillEffect>)> = {
                let mut out = Vec::new();
                for ch in self.chars_of(controller) {
                    if ch.hp == 0 {
                        continue;
                    }
                    if let Some(actor) = actor_char_guid
                        && actor != ch.guid
                        && timing != "on_end_phase"
                        && timing != "on_action_phase_start"
                        && timing != "on_battle_start"
                        && timing != "on_after_other_burst"
                    {
                        continue;
                    }
                    if timing == "on_after_other_burst" && actor_char_guid == Some(ch.guid) {
                        continue;
                    }
                    for &psid in ch.passives.iter() {
                        if let Some(p) = self.passive_skills.get(&psid) {
                            for tr in &p.triggers {
                                if tr.timing == timing
                                    && (!either_side_only || tr.trigger_on_either_side)
                                    && !tr.actions.is_empty()
                                    && self.trigger_conditions_met(
                                        controller,
                                        Some(ch.guid),
                                        false,
                                        0,
                                        0,
                                        0,
                                        tr,
                                        incoming_damage_element,
                                        reaction_kind,
                                    )
                                {
                                    out.push((ch.guid, psid, tr.replaces_card_ids.clone(), tr.actions.clone()));
                                }
                            }
                        }
                    }
                }
                out
            };
            for (cguid, psid, replaces, acts) in passive_actions {
                if self.finished {
                    break;
                }
                if !replaces.is_empty() {
                    let to_rm: Vec<(u32, u32, i32, Option<u32>)> = self
                        .active_effects
                        .iter()
                        .filter(|c| {
                            c.controller_id == controller
                                && c.owner_char_guid == Some(cguid)
                                && replaces.contains(&c.card_id)
                        })
                        .map(|c| (c.guid, c.controller_id, c.zone, c.owner_char_guid))
                        .collect();
                    for (g, ctrl, z, ow) in to_rm {
                        self.remove_active_effect_card(g, ctrl, z, ow, GCG_REASON_EFFECT, messages);
                    }
                }
                self.execute_skill_effects(controller, cguid, psid, &acts, &[], depth + 1, messages);
            }

            let is_opp_play = timing == "on_opponent_play_card";
            let match_timing = if is_opp_play { "on_play_card" } else { timing };
            let snapshot: Vec<(
                u32,
                u32,
                i32,
                Option<u32>,
                Vec<u32>,
                Vec<(usize, bool, bool, Vec<u32>, Vec<GcgSkillEffect>)>,
            )> = self
                .active_effects
                .iter()
                .filter(|c| {
                    c.controller_id == controller
                        && allowed_guids.is_none_or(|set| set.contains(&c.guid))
                        && (if timing == "on_after_other_burst" {
                            c.owner_char_guid.is_none() || c.owner_char_guid != actor_char_guid
                        } else {
                            c.owner_char_guid.is_none()
                                || actor_char_guid.is_none()
                                || c.owner_char_guid == actor_char_guid
                                || matches!(
                                    timing,
                                    "on_end_phase"
                                        | "on_action_phase_start"
                                        | "on_battle_start"
                                        | "on_before_action"
                                        | "on_pass"
                                )
                        })
                })
                .filter_map(|c| {
                    let matching: Vec<_> = c
                        .triggers
                        .iter()
                        .enumerate()
                        .filter(|(_, t)| {
                            t.timing == match_timing
                                && (!either_side_only || t.trigger_on_either_side)
                                && (if match_timing == "on_play_card" {
                                    t.requires_opponent_play == is_opp_play
                                } else {
                                    true
                                })
                                && (!t.actions.is_empty() || t.consumes_usage || t.discard_self_on_trigger)
                        })
                        .map(|(tr_idx, t)| {
                            (
                                tr_idx,
                                t.consumes_usage,
                                t.discard_self_on_trigger,
                                t.replaces_card_ids.clone(),
                                t.actions.clone(),
                            )
                        })
                        .collect();
                    if matching.is_empty() {
                        None
                    } else {
                        Some((c.guid, c.card_id, c.zone, c.owner_char_guid, c.skills.clone(), matching))
                    }
                })
                .collect();

            for (guid, card_id, zone, owner_char, skills, trigger_list) in snapshot {
                if self.finished {
                    break;
                }
                if !self.active_effects.iter().any(|c| c.guid == guid) {
                    continue;
                }
                let trigger_skill_id = skills.first().copied().unwrap_or(0);
                let mut consume_usage = false;
                let mut discard_self = false;
                for (tr_idx, consumes, disc_self, replaces, acts) in trigger_list {
                    if self.finished {
                        break;
                    }
                    let Some(index) = self
                        .active_effects
                        .iter()
                        .position(|card| card.guid == guid && card.card_id == card_id)
                    else {
                        break;
                    };
                    let card = &self.active_effects[index];
                    let Some(trigger) = card.triggers.get(tr_idx) else {
                        break;
                    };
                    if Self::trigger_round_limit_reached(card.trigger_uses(tr_idx), trigger)
                        || !self.trigger_conditions_met(
                            controller,
                            owner_char.or(actor_char_guid),
                            card.has_counter_token,
                            card.stacks,
                            card.usages,
                            card.cards_played_while_active,
                            trigger,
                            incoming_damage_element,
                            reaction_kind,
                        )
                    {
                        continue;
                    }
                    self.active_effects[index].inc_trigger_uses(tr_idx);
                    if !replaces.is_empty() {
                        let to_rm: Vec<(u32, u32, i32, Option<u32>)> = self
                            .active_effects
                            .iter()
                            .filter(|c| {
                                c.controller_id == controller
                                    && c.owner_char_guid == owner_char
                                    && replaces.contains(&c.card_id)
                            })
                            .map(|c| (c.guid, c.controller_id, c.zone, c.owner_char_guid))
                            .collect();
                        for (g, ctrl, z, ow) in to_rm {
                            self.remove_active_effect_card(g, ctrl, z, ow, GCG_REASON_EFFECT, messages);
                        }
                    }
                    if trigger_skill_id != 0 {
                        Self::start_skill(guid, trigger_skill_id, messages);
                    }
                    self.execute_skill_effects(
                        controller,
                        guid,
                        trigger_skill_id,
                        &acts,
                        &[],
                        depth + 1,
                        messages,
                    );
                    if trigger_skill_id != 0 {
                        messages.push(ef::GCGMessage {
                            message: Some(ef::GCGMessagePayload::UseSkillEnd(ef::GCGMsgUseSkillEnd {
                                card_guid: guid,
                                skill_id: trigger_skill_id,
                            })),
                        });
                    }
                    if consumes {
                        consume_usage = true;
                    }
                    if disc_self {
                        discard_self = true;
                    }
                }
                let mut remove_it = discard_self;
                if let Some(card) = self.active_effects.iter_mut().find(|c| c.guid == guid) {
                    if !remove_it && consume_usage {
                        if card.usages > 0 {
                            let old = card.usages;
                            card.usages -= 1;
                            messages.push(Self::token_change(guid, life_tok, GCG_REASON_EFFECT, old, card.usages));
                            if card.usages == 0 {
                                remove_it = true;
                            }
                        } else if zone == GCG_ZONE_ON_STAGE && card.rounds == 0 {
                            remove_it = true;
                        }
                    }
                }
                if remove_it && self.active_effects.iter().any(|card| card.guid == guid) {
                    self.remove_active_effect_card(
                        guid,
                        controller,
                        zone,
                        owner_char,
                        GCG_REASON_EFFECT,
                        messages,
                    );
                }
            }
        }

        pub(super) fn run_battle_start_passives(&mut self, messages: &mut Vec<ef::GCGMessage>) {
            self.fire_timed_triggers(PLAYER_CONTROLLER, "on_battle_start", None, None, 0, messages);
            self.fire_timed_triggers(AI_CONTROLLER, "on_battle_start", None, None, 0, messages);
        }

        pub(super) fn run_action_phase_start_hooks(&mut self, messages: &mut Vec<ef::GCGMessage>) {
            self.player_char_died_this_round = false;
            self.ai_char_died_this_round = false;
            self.player_just_switched = false;
            self.ai_just_switched = false;
            let counter_tok = self.counter_token_id();
            let mut reclaimed: Vec<(u32, u32, Vec<i32>)> = Vec::new();
            for ef_card in &mut self.active_effects {
                ef_card.trigger_uses_this_round.clear();
                ef_card.cards_played_while_active = 0;
                if !ef_card.saved_dice.is_empty() {
                    let saved = std::mem::take(&mut ef_card.saved_dice);
                    let old = ef_card.stacks;
                    ef_card.stacks = 0;
                    if old != 0 {
                        messages.push(Self::token_change(ef_card.guid, counter_tok, GCG_REASON_EFFECT, old, 0));
                    }
                    reclaimed.push((ef_card.controller_id, ef_card.guid, saved));
                }
            }
            for (ctrl, _guid, saved) in reclaimed {
                let dice = self.dice_of_mut(ctrl);
                let max_add = 16usize.saturating_sub(dice.iter().filter(|&&d| d != SPENT_DIE).count());
                let take = saved.len().min(max_add);
                if take > 0 {
                    let start = dice.len() as u32;
                    let mut updates = HashMap::new();
                    for (i, &face) in saved.iter().take(take).enumerate() {
                        dice.push(face);
                        updates.insert(start + i as u32, face);
                    }
                    messages.push(ef::GCGMessage {
                        message: Some(ef::GCGMessagePayload::AddDice(ef::GcgMsgAddDice {
                            change_count: take as i32,
                            reason: GCG_REASON_EFFECT,
                            controller_id: ctrl,
                            dice_updates: updates,
                        })),
                    });
                }
            }
            let first = self.round_first_controller;
            let second = Self::opponent_of(first);
            self.fire_timed_triggers(first, "on_action_phase_start", None, None, 0, messages);
            self.fire_timed_triggers(second, "on_action_phase_start", None, None, 0, messages);
        }

        pub(super) fn run_end_phase_universal_hooks(&mut self, messages: &mut Vec<ef::GCGMessage>) {
            let counter_tok = self.counter_token_id();
            let collectors: Vec<(u32, u32, u32, bool)> = self
                .active_effects
                .iter()
                .filter_map(|ef| {
                    let max_c = ef.triggers.iter().map(|t| t.collect_unused_dice_max).max().unwrap_or(0);
                    if max_c == 0 {
                        return None;
                    }
                    let has_threshold = ef.triggers.iter().any(|t| t.timing == "on_stack_threshold");
                    Some((ef.guid, ef.controller_id, max_c, has_threshold))
                })
                .collect();
            for (guid, ctrl, max_c, is_threshold_collector) in collectors {
                let unspent: Vec<(usize, i32)> = self
                    .dice_of(ctrl)
                    .iter()
                    .copied()
                    .enumerate()
                    .filter(|&(_, side)| side != SPENT_DIE)
                    .collect();
                if unspent.is_empty() {
                    continue;
                }
                if is_threshold_collector {
                    let mut seen_faces = BTreeSet::new();
                    let mut taken_indices = Vec::new();
                    for (idx, face) in unspent {
                        if taken_indices.len() >= max_c as usize {
                            break;
                        }
                        if seen_faces.insert(face) {
                            taken_indices.push(idx as u32);
                        }
                    }
                    if !taken_indices.is_empty() {
                        Self::spend_dice(self.dice_of_mut(ctrl), &taken_indices);
                        let gained = taken_indices.len() as u32;
                        messages.push(Self::cost_dice_msg(ctrl, GCG_REASON_EFFECT, taken_indices));
                        if let Some(ef) = self.active_effects.iter_mut().find(|c| c.guid == guid) {
                            let old = ef.stacks;
                            ef.stacks = old.saturating_add(gained).min(ef.max_stacks.max(3));
                            if ef.stacks != old {
                                messages.push(Self::token_change(
                                    guid,
                                    counter_tok,
                                    GCG_REASON_EFFECT,
                                    old,
                                    ef.stacks,
                                ));
                            }
                        }
                        self.check_stack_threshold_for(guid, 1, messages);
                    }
                } else {
                    let mut taken_indices = Vec::new();
                    let mut taken_faces = Vec::new();
                    for (idx, face) in unspent.into_iter().take(max_c as usize) {
                        taken_indices.push(idx as u32);
                        taken_faces.push(face);
                    }
                    if !taken_indices.is_empty() {
                        Self::spend_dice(self.dice_of_mut(ctrl), &taken_indices);
                        messages.push(Self::cost_dice_msg(ctrl, GCG_REASON_EFFECT, taken_indices));
                        if let Some(ef) = self.active_effects.iter_mut().find(|c| c.guid == guid) {
                            let old = ef.stacks;
                            ef.saved_dice = taken_faces;
                            ef.stacks = ef.saved_dice.len() as u32;
                            if ef.stacks != old {
                                messages.push(Self::token_change(
                                    guid,
                                    counter_tok,
                                    GCG_REASON_EFFECT,
                                    old,
                                    ef.stacks,
                                ));
                            }
                        }
                    }
                }
            }

            let first = self.round_first_controller;
            let second = Self::opponent_of(first);
            self.fire_timed_triggers(first, "on_end_phase", None, None, 0, messages);
            self.fire_timed_triggers(second, "on_end_phase", None, None, 0, messages);

            let round_tok = self.round_token_id();
            let frozen_id = self.token_ids.frozen_status_id;
            let mut to_remove = Vec::new();
            for ef_card in &mut self.active_effects {
                let is_frozen =
                    ef_card.card_id == frozen_id || ef_card.triggers.iter().any(|t| t.timing == "passive_frozen");
                if is_frozen {
                    to_remove.push((
                        ef_card.guid,
                        ef_card.controller_id,
                        ef_card.zone,
                        ef_card.owner_char_guid,
                    ));
                    continue;
                }
                if ef_card.rounds > 0 {
                    let old = ef_card.rounds;
                    ef_card.rounds -= 1;
                    if ef_card.rounds == 0 {
                        to_remove.push((
                            ef_card.guid,
                            ef_card.controller_id,
                            ef_card.zone,
                            ef_card.owner_char_guid,
                        ));
                    } else {
                        messages.push(Self::token_change(
                            ef_card.guid,
                            round_tok,
                            GCG_REASON_DEFAULT,
                            old,
                            ef_card.rounds,
                        ));
                    }
                }
            }
            for (guid, ctrl, zone, owner) in to_remove {
                self.remove_active_effect_card(guid, ctrl, zone, owner, GCG_REASON_DEFAULT, messages);
            }
            self.player_just_switched = false;
            self.ai_just_switched = false;
        }

        pub(super) fn validate_choose_targets(
            &self,
            controller: u32,
            card_id: u32,
            meta: &GcgCardMeta,
            targets: &[u32],
        ) -> bool {
            self.validate_target_rules(controller, card_id, &meta.choose_targets, targets)
        }

        pub(super) fn validate_target_rules(
            &self,
            controller: u32,
            card_id: u32,
            rules: &[GcgChooseRule],
            targets: &[u32],
        ) -> bool {
            if targets.is_empty()
                && let [rule] = rules
                && rule.onstage
            {
                let target_ctrl = if rule.camp == "ENEMY" {
                    Self::opponent_of(controller)
                } else {
                    controller
                };
                let active_guid = self.chars_of(target_ctrl)[self.active_idx_of(target_ctrl)].guid;
                return self.matches_choose_rule(controller, card_id, rule, active_guid);
            }
            targets.len() == rules.len()
                && rules
                    .iter()
                    .zip(targets)
                    .all(|(rule, &guid)| self.matches_choose_rule(controller, card_id, rule, guid))
        }

        pub(super) fn resolve_skill_targets(&self, controller: u32, rules: &[GcgChooseRule]) -> Option<Vec<u32>> {
            rules
                .iter()
                .map(|rule| {
                    let target_ctrl = if rule.camp == "ENEMY" {
                        Self::opponent_of(controller)
                    } else {
                        controller
                    };
                    let active = &self.chars_of(target_ctrl)[self.active_idx_of(target_ctrl)];
                    std::iter::once(active.guid)
                        .chain(self.chars_of(target_ctrl).iter().map(|card| card.guid))
                        .chain(
                            self.active_effects
                                .iter()
                                .filter(|card| card.controller_id == target_ctrl)
                                .map(|card| card.guid),
                        )
                        .chain(self.player_summons.keys().copied())
                        .find(|&guid| self.matches_choose_rule(controller, 0, rule, guid))
                })
                .collect()
        }

        pub(super) fn matches_choose_rule(
            &self,
            controller: u32,
            card_id: u32,
            rule: &GcgChooseRule,
            guid: u32,
        ) -> bool {
            let target_ctrl = if rule.camp == "ENEMY" {
                Self::opponent_of(controller)
            } else {
                controller
            };
            match rule.card_type.as_str() {
                "GCG_CARD_SUMMON" => {
                    self.active_effects
                        .iter()
                        .any(|c| c.controller_id == target_ctrl && c.zone == GCG_ZONE_SUMMON && c.guid == guid)
                        || (target_ctrl == PLAYER_CONTROLLER && self.player_summons.contains_key(&guid))
                }
                "GCG_CARD_ASSIST" => {
                    self.active_effects
                        .iter()
                        .any(|c| c.controller_id == target_ctrl && c.zone == GCG_ZONE_ASSIST && c.guid == guid)
                        || (target_ctrl == PLAYER_CONTROLLER && self.player_supports.contains(&guid))
                }
                _ => {
                    let team = self.chars_of(target_ctrl);
                    let active_idx = self.active_idx_of(target_ctrl);
                    let Some((idx, ch)) = team.iter().enumerate().find(|(_, c)| c.guid == guid) else {
                        return false;
                    };
                    if rule.dead {
                        if ch.hp != 0 {
                            return false;
                        }
                    } else if ch.hp == 0 {
                        return false;
                    }
                    if rule.onstage && idx != active_idx {
                        return false;
                    }
                    if rule.standby && idx == active_idx {
                        return false;
                    }
                    if rule.injured && ch.hp >= ch.max_hp {
                        return false;
                    }
                    if rule.specific_card_id != 0 && ch.card_id != rule.specific_card_id {
                        return false;
                    }
                    if rule.not_has_state != 0 {
                        if self.satiety_status_id == rule.not_has_state
                            && (if target_ctrl == PLAYER_CONTROLLER {
                                &self.player_satiety
                            } else {
                                &self.ai_satiety
                            })
                            .contains_key(&guid)
                        {
                            return false;
                        }
                        if self.active_effects.iter().any(|ef| {
                            ef.controller_id == target_ctrl
                                && ef.owner_char_guid == Some(guid)
                                && ef.card_id == rule.not_has_state
                        }) {
                            return false;
                        }
                    }
                    let char_has_modify_tag = |tag_num: u32| -> bool {
                        let tag_name = match tag_num {
                            3 => Some("GCG_TAG_WEAPON"),
                            4 => Some("GCG_TAG_ARTIFACT"),
                            5 => Some("GCG_TAG_TALENT"),
                            11 => Some("GCG_TAG_VEHICLE"),
                            _ => None,
                        };
                        if let Some(tn) = tag_name {
                            let eq_map = if target_ctrl == PLAYER_CONTROLLER {
                                &self.player_equipment
                            } else {
                                &self.ai_equipment
                            };
                            if eq_map.contains_key(&(guid, tn.to_string())) {
                                return true;
                            }
                            return self.active_effects.iter().any(|ef| {
                                ef.controller_id == target_ctrl
                                    && ef.owner_char_guid == Some(guid)
                                    && self
                                        .card_catalog
                                        .get(&ef.card_id)
                                        .is_some_and(|m| m.tags.iter().any(|t| t == tn))
                            });
                        }
                        self.active_effects
                            .iter()
                            .any(|ef| ef.controller_id == target_ctrl && ef.owner_char_guid == Some(guid))
                    };
                    if rule.has_modify_tag != 0 && !char_has_modify_tag(rule.has_modify_tag) {
                        return false;
                    }
                    if rule.not_has_modify_tag != 0 && char_has_modify_tag(rule.not_has_modify_tag) {
                        return false;
                    }
                    if rule.alive_char_count > 0 {
                        let other_alive = team.iter().filter(|c| c.hp > 0 && c.guid != guid).count();
                        if other_alive < rule.alive_char_count as usize {
                            return false;
                        }
                    }
                    if rule.same_weapon_type_char_count > 0 {
                        let my_weapon = ch.tags.iter().find(|t| t.starts_with("GCG_TAG_WEAPON_"));
                        let same_cnt = my_weapon.map_or(0, |wt| {
                            team.iter()
                                .filter(|c| c.hp > 0 && c.guid != guid && c.tags.contains(wt))
                                .count()
                        });
                        if same_cnt < rule.same_weapon_type_char_count as usize {
                            return false;
                        }
                    }
                    for req_tag in &rule.required_tags {
                        if !ch.tags.contains(req_tag) {
                            return false;
                        }
                    }
                    if let Some(meta) = self.card_catalog.get(&card_id)
                        && meta.related_char_id != 0
                        && ch.card_id != meta.related_char_id
                    {
                        return false;
                    }
                    true
                }
            }
        }

        pub(super) fn can_play_catalog_card(&self, card_id: u32) -> bool {
            self.can_play_catalog_card_for(PLAYER_CONTROLLER, card_id)
        }

        pub(super) fn can_play_catalog_card_for(&self, controller: u32, card_id: u32) -> bool {
            let Some(meta) = self.card_catalog.get(&card_id) else {
                return false;
            };
            let player = controller == PLAYER_CONTROLLER;
            let team = self.chars_of(controller);
            let opponent = Self::opponent_of(controller);
            let used_legend = if player {
                self.player_used_legend
            } else {
                self.ai_used_legend
            };
            if (meta.is_legend && used_legend) || self.is_card_on_cooldown(controller, card_id) {
                return false;
            }
            let condition_met = match meta.play_condition.as_str() {
                "zero_dice" => self.dice_of(controller).iter().all(|&d| d == SPENT_DIE),
                "has_equipment" => {
                    if player {
                        !self.player_equipment.is_empty()
                    } else {
                        !self.ai_equipment.is_empty()
                    }
                }
                "ally_died_this_round" => {
                    if player {
                        self.player_char_died_this_round
                    } else {
                        self.ai_char_died_this_round
                    }
                }
                "three_elements" => {
                    team.iter()
                        .filter(|c| c.hp > 0)
                        .filter_map(|c| c.element_face)
                        .collect::<BTreeSet<_>>()
                        .len()
                        >= 3
                }
                "opp_hand_gt_5" => self.hand_of(opponent).len() > 5,
                "total_summons_ge_2" => {
                    self.active_effects.iter().filter(|c| c.zone == GCG_ZONE_SUMMON).count()
                        + self.player_summons.len()
                        >= 2
                }
                "min_8_dice" => {
                    self.dice_of(controller).iter().filter(|&&d| d != SPENT_DIE).count() >= ROUND_DICE_COUNT
                        && !(if player { self.ai_passed } else { self.player_passed })
                }
                "opp_board_ge_4" => {
                    (if player {
                        self.ai_supports.len()
                    } else {
                        self.player_supports.len()
                    }) >= MAX_SUPPORTS
                }
                _ => true,
            };
            if !condition_met {
                return false;
            }
            if meta.is_food {
                let is_revive = meta
                    .effects
                    .iter()
                    .any(|e| matches!(e, GcgSkillEffect::ReviveTarget { .. }));
                if is_revive {
                    return team.iter().any(|c| c.hp == 0);
                }
                let satiety = if player { &self.player_satiety } else { &self.ai_satiety };
                if !team.iter().any(|c| c.hp > 0 && !satiety.contains_key(&c.guid)) {
                    return false;
                }
            }
            if meta.related_char_id != 0 {
                let active_guid = team[self.active_idx_of(controller)].guid;
                let ok = team.iter().any(|c| {
                    c.card_id == meta.related_char_id && c.hp > 0 && (!meta.combat_action || c.guid == active_guid)
                });
                if !ok {
                    return false;
                }
                if meta.combat_action && self.is_character_frozen(controller, active_guid) {
                    return false;
                }
            }
            if meta.card_type == "modify" {
                for tag in &meta.tags {
                    if tag.starts_with("GCG_TAG_WEAPON_") && !team.iter().any(|c| c.hp > 0 && c.tags.contains(tag))
                    {
                        return false;
                    }
                }
            }
            for rule in &meta.choose_targets {
                let target_ctrl = if rule.camp == "ENEMY" { opponent } else { controller };
                let any_valid = match rule.card_type.as_str() {
                    "GCG_CARD_SUMMON" => {
                        self.active_effects
                            .iter()
                            .any(|c| c.controller_id == target_ctrl && c.zone == GCG_ZONE_SUMMON)
                            || (target_ctrl == PLAYER_CONTROLLER && !self.player_summons.is_empty())
                    }
                    "GCG_CARD_ASSIST" => {
                        self.active_effects
                            .iter()
                            .any(|c| c.controller_id == target_ctrl && c.zone == GCG_ZONE_ASSIST)
                            || (target_ctrl == PLAYER_CONTROLLER && !self.player_supports.is_empty())
                    }
                    _ => self
                        .chars_of(target_ctrl)
                        .iter()
                        .any(|c| self.matches_choose_rule(controller, card_id, rule, c.guid)),
                };
                if !any_valid {
                    return false;
                }
            }
            true
        }

        fn supports_of_mut(&mut self, controller: u32) -> &mut Vec<u32> {
            if controller == PLAYER_CONTROLLER {
                &mut self.player_supports
            } else {
                &mut self.ai_supports
            }
        }

        fn create_support_card(
            &mut self,
            controller: u32,
            card_id: u32,
            existing_guid: Option<u32>,
            reason: i32,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            if self.supports_of_mut(controller).len() >= MAX_SUPPORTS {
                return;
            }
            let Some(meta) = self.card_catalog.get(&card_id) else {
                return;
            };
            let guid = if let Some(guid) = existing_guid {
                guid
            } else {
                let tokens = meta
                    .tokens
                    .iter()
                    .filter_map(|(&key, &value)| (value > 0).then_some(ef::GcgToken { key, value }))
                    .collect();
                let skills = meta.skills.clone();
                self.create_effect_card(controller, card_id, tokens, skills, messages)
            };
            messages.push(ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::AddCards(ef::GCGMsgAddCards {
                    reason,
                    controller_id: controller,
                    card_guid_list: vec![guid],
                    zone: GCG_ZONE_ASSIST,
                    ..Default::default()
                })),
            });
            self.register_played_support_for(controller, guid, card_id, reason, messages);
        }

        pub(super) fn register_played_support_for(
            &mut self,
            controller: u32,
            guid: u32,
            card_id: u32,
            reason: i32,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            self.supports_of_mut(controller).push(guid);
            let Some(meta) = self.card_catalog.get(&card_id).cloned() else {
                return;
            };
            let life_tok = self.life_token_id();
            let round_tok = self.round_token_id();
            let shield_tok = self.shield_token_id();
            let counter_tok = self.counter_token_id();
            let usages = meta.tokens.get(&life_tok).copied().unwrap_or(0);
            let rounds = meta.tokens.get(&round_tok).copied().unwrap_or(0);
            let stacks = meta.tokens.get(&counter_tok).copied().unwrap_or(0);
            let has_counter_token = meta.tokens.contains_key(&counter_tok);
            let shield_points = meta.triggers.iter().map(|t| t.shield_points).max().unwrap_or(0);
            let disp_shield_tok = if meta.tokens.contains_key(&shield_tok) {
                shield_tok
            } else {
                life_tok
            };
            if let Some(card) = Arc::make_mut(&mut self.duel_data)
                .card_list
                .iter_mut()
                .find(|card| card.guid == guid)
            {
                for (&key, &value) in &meta.tokens {
                    if value > 0 && !card.token_list.iter().any(|token| token.key == key) {
                        card.token_list.push(ef::GcgToken { key, value });
                        messages.push(Self::token_change(guid, key, reason, 0, value));
                    }
                }
            }
            let enter_actions: Vec<Vec<GcgSkillEffect>> = meta
                .triggers
                .iter()
                .filter(|t| t.timing == "on_enter_field" && !t.actions.is_empty())
                .map(|t| t.actions.clone())
                .collect();
            let skill_id = meta.skills.first().copied().unwrap_or(0);
            self.active_effects.push(GcgActiveEffectCard {
                guid,
                card_id,
                controller_id: controller,
                zone: GCG_ZONE_ASSIST,
                owner_char_guid: None,
                usages,
                rounds,
                shield_points,
                shield_token_id: disp_shield_tok,
                has_counter_token,
                stacks,
                max_stacks: usages.max(4),
                cards_played_while_active: 0,
                trigger_uses_this_round: Vec::new(),
                saved_dice: Vec::new(),
                recorded_card_id: 0,
                nightsoul: 0,
                triggers: meta.triggers.into(),
                skills: meta.skills,
            });
            for acts in enter_actions {
                self.execute_skill_effects(controller, guid, skill_id, &acts, &[], 0, messages);
            }
        }

        pub(super) fn register_played_equipment(
            &mut self,
            guid: u32,
            owner_char_guid: u32,
            card_id: u32,
            messages: &mut Vec<ef::GCGMessage>,
        ) -> Option<u32> {
            self.register_played_equipment_for(PLAYER_CONTROLLER, guid, owner_char_guid, card_id, messages)
        }

        pub(super) fn register_played_equipment_for(
            &mut self,
            controller: u32,
            guid: u32,
            owner_char_guid: u32,
            card_id: u32,
            messages: &mut Vec<ef::GCGMessage>,
        ) -> Option<u32> {
            let Some(meta) = self.card_catalog.get(&card_id).cloned() else {
                return None;
            };
            let life_tok = self.life_token_id();
            let round_tok = self.round_token_id();
            let shield_tok = self.shield_token_id();
            let counter_tok = self.counter_token_id();
            let usages = meta.tokens.get(&life_tok).copied().unwrap_or(0);
            let rounds = meta.tokens.get(&round_tok).copied().unwrap_or(0);
            let stacks = meta.tokens.get(&counter_tok).copied().unwrap_or(0);
            let has_counter_token = meta.tokens.contains_key(&counter_tok);
            let shield_points = meta.triggers.iter().map(|t| t.shield_points).max().unwrap_or(0);
            let disp_shield_tok = if meta.tokens.contains_key(&shield_tok) {
                shield_tok
            } else {
                life_tok
            };
            for (&tk, &tv) in &meta.tokens {
                if tv > 0 {
                    messages.push(Self::token_change(guid, tk, GCG_REASON_PLAY_CARD, 0, tv));
                }
            }
            let enter_actions: Vec<Vec<GcgSkillEffect>> = meta
                .triggers
                .iter()
                .filter(|t| t.timing == "on_enter_field" && !t.actions.is_empty())
                .map(|t| t.actions.clone())
                .collect();
            let skill_id = meta.skills.first().copied().unwrap_or(0);
            self.active_effects.push(GcgActiveEffectCard {
                guid,
                card_id,
                controller_id: controller,
                zone: 4,
                owner_char_guid: Some(owner_char_guid),
                usages,
                rounds,
                shield_points,
                shield_token_id: disp_shield_tok,
                has_counter_token,
                stacks,
                max_stacks: usages.max(4),
                cards_played_while_active: 0,
                trigger_uses_this_round: Vec::new(),
                saved_dice: Vec::new(),
                recorded_card_id: 0,
                nightsoul: 0,
                triggers: meta.triggers.into(),
                skills: meta.skills,
            });
            for acts in enter_actions {
                self.execute_skill_effects(controller, guid, skill_id, &acts, &[owner_char_guid], 0, messages);
            }
            (meta.trigger_skill_id != 0).then_some(meta.trigger_skill_id)
        }

        #[allow(clippy::too_many_arguments)]
        pub(super) fn execute_full_combat_skill(
            &mut self,
            controller: u32,
            skill_id: u32,
            skill: &GcgCombatSkill,
            selected_targets: &[u32],
            is_charged: bool,
            is_plunging: bool,
            is_free_trigger: bool,
            messages: &mut Vec<ef::GCGMessage>,
        ) {
            let active_idx = self.active_idx_of(controller);
            let attacker_guid = self.chars_of(controller)[active_idx].guid;
            let enemy = Self::opponent_of(controller);
            let pre_skill_guids: std::collections::HashSet<u32> =
                self.active_effects.iter().map(|c| c.guid).collect();
            let resolved_elem = self.resolve_skill_element(controller, attacker_guid, skill);
            let skill_tag = if skill.skill_tag.is_empty() {
                "A"
            } else {
                skill.skill_tag.as_str()
            };

            if skill.damage == 0 {
                Self::start_non_damage_skill(attacker_guid, skill_id, messages);
            } else {
                let target_idx = selected_targets
                    .first()
                    .and_then(|g| self.chars_of(enemy).iter().position(|c| c.guid == *g && c.hp > 0))
                    .unwrap_or_else(|| self.active_idx_of(enemy));
                self.deal_universal_damage(
                    controller,
                    enemy,
                    target_idx,
                    attacker_guid,
                    skill_id,
                    skill.damage,
                    resolved_elem,
                    skill_tag,
                    is_charged,
                    is_plunging,
                    true,
                    0,
                    messages,
                );
            }

            let followup_fx: Vec<GcgSkillEffect> = skill.followup_effects().into_owned();
            if !followup_fx.is_empty() {
                self.execute_skill_effects(
                    controller,
                    attacker_guid,
                    skill_id,
                    &followup_fx,
                    selected_targets,
                    0,
                    messages,
                );
            }

            {
                let attacker = &mut self.chars_of_mut(controller)[active_idx];
                if is_free_trigger {
                    let old_energy = attacker.energy;
                    let spent = skill
                        .costs
                        .get("GCG_COST_ENERGY")
                        .copied()
                        .or_else(|| skill.costs.get("GCG_COST_SPECIAL_ENERGY").copied())
                        .or_else(|| skill.costs.get("GCG_COST_SKIRK_SPECIAL_ENERGY").copied())
                        .unwrap_or(0);
                    let gain = if attacker.is_special_energy {
                        0
                    } else {
                        skill.energy_gain
                    };
                    attacker.energy = old_energy
                        .saturating_sub(spent)
                        .saturating_add(gain)
                        .min(attacker.max_energy);
                    if old_energy != attacker.energy {
                        messages.push(Self::token_change(
                            attacker.guid,
                            attacker.energy_token_id,
                            GCG_REASON_ATTACK,
                            old_energy,
                            attacker.energy,
                        ));
                    }
                    messages.push(ef::GCGMessage {
                        message: Some(ef::GCGMessagePayload::UseSkillEnd(ef::GCGMsgUseSkillEnd {
                            card_guid: attacker.guid,
                            skill_id,
                        })),
                    });
                } else {
                    Self::finish_skill(attacker, skill_id, skill, messages);
                }
            }

            if !self.finished {
                match skill_tag {
                    "A" => {
                        if is_charged {
                            self.fire_timed_triggers_filtered(
                                controller,
                                "on_after_charged",
                                Some(attacker_guid),
                                None,
                                Some(&pre_skill_guids),
                                0,
                                messages,
                            );
                        }
                        if is_plunging {
                            self.fire_timed_triggers_filtered(
                                controller,
                                "on_after_plunging",
                                Some(attacker_guid),
                                None,
                                Some(&pre_skill_guids),
                                0,
                                messages,
                            );
                        }
                        self.fire_timed_triggers_filtered(
                            controller,
                            "on_after_normal",
                            Some(attacker_guid),
                            None,
                            Some(&pre_skill_guids),
                            0,
                            messages,
                        );
                    }
                    "E" => self.fire_timed_triggers_filtered(
                        controller,
                        "on_after_elemental_skill",
                        Some(attacker_guid),
                        None,
                        Some(&pre_skill_guids),
                        0,
                        messages,
                    ),
                    "Q" => {
                        self.fire_timed_triggers_filtered(
                            controller,
                            "on_after_burst",
                            Some(attacker_guid),
                            None,
                            Some(&pre_skill_guids),
                            0,
                            messages,
                        );
                        self.fire_timed_triggers_filtered(
                            controller,
                            "on_after_other_burst",
                            Some(attacker_guid),
                            None,
                            Some(&pre_skill_guids),
                            0,
                            messages,
                        );
                    }
                    "V" => self.fire_timed_triggers_filtered(
                        controller,
                        "on_after_technique",
                        Some(attacker_guid),
                        None,
                        Some(&pre_skill_guids),
                        0,
                        messages,
                    ),
                    _ => {}
                }
                self.fire_timed_triggers_filtered(
                    controller,
                    "on_after_skill",
                    Some(attacker_guid),
                    None,
                    Some(&pre_skill_guids),
                    0,
                    messages,
                );
                if !self.finished {
                    self.fire_timed_triggers(enemy, "on_opponent_after_skill", None, None, 0, messages);
                    self.fire_timed_triggers_either_side(enemy, "on_after_skill", None, None, 0, messages);
                }
            }
        }

        pub(super) fn try_fire_prepared_skill(
            &mut self,
            controller: u32,
            followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>,
        ) -> bool {
            let active_guid = self.chars_of(controller)[self.active_idx_of(controller)].guid;
            if self.is_character_frozen(controller, active_guid) {
                self.prepared_skills.retain(|p| p.char_guid != active_guid);
                return false;
            }
            let ready_idx = self.prepared_skills.iter().position(|p| p.char_guid == active_guid);
            let Some(idx) = ready_idx else {
                return false;
            };
            if self.prepared_skills[idx].turns_remaining > 1 {
                self.prepared_skills[idx].turns_remaining -= 1;
                return true;
            }
            let prep = self.prepared_skills.remove(idx);
            let Some(skill) = self.combat_skills.get(&prep.skill_id).cloned() else {
                return false;
            };
            let Some(targets) = self.resolve_skill_targets(controller, &skill.choose_targets) else {
                return false;
            };
            let mut msgs = Vec::new();
            self.execute_full_combat_skill(
                controller,
                prep.skill_id,
                &skill,
                &targets,
                false,
                false,
                true,
                &mut msgs,
            );
            if let Some(card) = prep
                .status_guid
                .and_then(|guid| self.active_effects.iter().find(|card| card.guid == guid))
            {
                self.remove_active_effect_card(
                    card.guid,
                    controller,
                    card.zone,
                    card.owner_char_guid,
                    GCG_REASON_EFFECT,
                    &mut msgs,
                );
            }
            followup.push((GCG_ACTION_ATTACK, msgs));
            true
        }
    }
}

pub(crate) static BRAIN_DIRECTORY: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

mod ai {
    use super::*;
    use astralia_protocol::canonical::profile_resources::{GcgChooseRule, GcgSkillEffect};
    use serde::{Deserialize, Serialize};
    use std::collections::{HashSet, VecDeque};
    use std::path::PathBuf;
    use std::sync::mpsc;
    use std::sync::{LazyLock, Mutex};

    mod search {
        use super::*;
        use rand::{SeedableRng, prelude::IndexedRandom, rngs::StdRng};
        use std::borrow::Borrow;
        use std::time::{Duration, Instant};

        #[derive(Debug, Clone, Copy)]
        struct Limits {
            simulations: usize,
            transitions: usize,
            horizon: usize,
            time: Duration,
        }

        static LIMITS: LazyLock<Limits> = LazyLock::new(|| {
            let difficulty = std::env::var("ASTRALIA_GCG_AI_DIFFICULTY").unwrap_or_default();
            let (simulations, horizon, millis) = match difficulty.to_ascii_lowercase().as_str() {
                "easy" => (32, 6, 20),
                "normal" => (96, 10, 45),
                "hard" => (192, 14, 75),
                "expert" => (320, 18, 110),
                "" | "master" => (512, 22, 140),
                "grandmaster" => (850, 30, 220),
                "superhuman" => (1400, 40, 350),
                "analysis" | "unrestricted analysis" => (4800, 64, 1000),
                _ => (512, 22, 140),
            };
            Limits {
                simulations: search_limit("ASTRALIA_GCG_AI_SIMULATIONS", simulations),
                transitions: search_limit("ASTRALIA_GCG_AI_TRANSITIONS", simulations * horizon),
                horizon,
                time: Duration::from_millis(search_limit("ASTRALIA_GCG_AI_MILLIS", millis) as u64),
            }
        });

        fn search_limit(name: &str, default: usize) -> usize {
            let Ok(value) = std::env::var(name) else {
                return default;
            };
            match value.parse::<usize>() {
                Ok(limit @ 1..=1_000_000) => limit,
                _ => default,
            }
        }

        #[derive(Debug, Clone)]
        pub(in crate::gcg) struct Budget {
            limits: Limits,
            deadline: Option<Instant>,
            remaining: usize,
            continuation: Option<Arc<HybridContinuation>>,
        }

        impl Budget {
            pub(in crate::gcg) fn for_turn() -> Self {
                let limits = *LIMITS;

                let timed = true;
                Self {
                    limits,
                    deadline: timed.then(|| Instant::now() + limits.time),
                    remaining: limits.transitions,
                    continuation: None,
                }
            }

            pub(super) fn exhausted(&self) -> bool {
                self.remaining == 0 || self.deadline.is_some_and(|limit| Instant::now() >= limit)
            }

            pub(super) fn consume(&mut self) -> bool {
                if self.exhausted() {
                    return false;
                }
                self.remaining -= 1;
                true
            }

            pub(in crate::gcg) fn clear_continuation(&mut self) {
                self.continuation = None;
            }
        }

        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        enum Decision {
            Act(DuelAction),
            Prepared,
            Replace(usize),
            Discover(u32, u32),
        }

        #[derive(Debug, Default)]
        struct Stats {
            visits: u32,
            value: f64,
            squared: f64,
        }

        impl Stats {
            fn mean(&self) -> f64 {
                self.value / f64::from(self.visits.max(1))
            }

            fn record(&mut self, value: f64) {
                self.visits += 1;
                self.value += value;
                self.squared += value * value;
            }

            fn standard_error(&self) -> Option<f64> {
                let count = f64::from(self.visits);
                (self.visits > 1).then(|| {
                    ((self.squared - self.value * self.value / count).max(0.0) / (count * (count - 1.0))).sqrt()
                })
            }
        }

        #[derive(Debug)]
        struct Edge {
            decision: Decision,
            stats: Stats,
            prior: f64,
            tactical_value: Option<f64>,
        }

        #[derive(Debug)]
        struct Node {
            edges: Vec<Edge>,
            visits: u32,
        }

        type InformationSet = (Vec<u32>, Vec<Decision>);
        type FinishPolicy = HashMap<InformationSet, DuelAction>;

        struct HybridPlan {
            action: DuelAction,
            continuation: Option<HybridContinuation>,
        }

        #[derive(Debug)]
        enum HybridContinuation {
            Sampled(HybridTree),
            Certified(FinishPolicy),
        }

        #[derive(Debug)]
        struct HybridTree {
            nodes: Vec<Node>,
            by_observation: HashMap<InformationSet, usize>,
        }

        impl HybridContinuation {
            fn planned_followup(
                &self,
                duel: &GcgDuelSession,
                key: &InformationSet,
                begins_turn: bool,
            ) -> Option<DuelAction> {
                match self {
                    Self::Sampled(tree) => tree.nodes[*tree.by_observation.get(key)?]
                        .sampled_followup(duel, begins_turn)
                        .map(root_action),
                    Self::Certified(policy) => policy.get(key).cloned(),
                }
            }
        }

        impl Node {
            fn sampled_followup(&self, duel: &GcgDuelSession, begins_turn: bool) -> Option<&Edge> {
                let best = self.best_sampled_edge()?;
                if !begins_turn {
                    return Some(best);
                }
                let baseline = duel.hybrid_fallback_edge(self);
                if std::ptr::eq(best, baseline) {
                    return Some(best);
                }
                let best_error = best.stats.standard_error()?;
                let baseline_error = baseline.stats.standard_error()?;
                (best.stats.mean() - best_error > baseline.stats.mean() + baseline_error).then_some(best)
            }

            fn best_sampled_edge(&self) -> Option<&Edge> {
                self.edges
                    .iter()
                    .enumerate()
                    .filter(|(_, edge)| edge.stats.visits != 0 || edge.tactical_value.is_some())
                    .max_by(|(ia, a), (ib, b)| {
                        selection_value(a)
                            .total_cmp(&selection_value(b))
                            .then_with(|| a.stats.visits.cmp(&b.stats.visits))
                            .then_with(|| ib.cmp(ia))
                    })
                    .map(|(_, edge)| edge)
            }

            fn choose(&self, player: u32) -> usize {
                self.edges
                    .iter()
                    .enumerate()
                    .max_by(|(ia, a), (ib, b)| {
                        self.uct(a, player)
                            .total_cmp(&self.uct(b, player))
                            .then_with(|| ib.cmp(ia))
                    })
                    .map_or(0, |(index, _)| index)
            }

            fn uct(&self, edge: &Edge, player: u32) -> f64 {
                if edge.stats.visits == 0 {
                    return 2.0 + edge.prior;
                }
                let value = if player == AI_CONTROLLER {
                    edge.stats.mean()
                } else {
                    1.0 - edge.stats.mean()
                };
                let visits = f64::from(edge.stats.visits);
                let explore = (f64::from(self.visits + 1).ln() / visits).sqrt();
                value + 0.65 * explore + edge.prior / (1.0 + visits)
            }
        }

        #[derive(Clone, Copy)]
        struct Cursor {
            controller: u32,
            fast_left: usize,
            new_turn: bool,
        }

        impl GcgDuelSession {
            fn hybrid_followup(
                &self,
                cached: &HybridContinuation,
                cursor: Cursor,
                legal: Vec<Decision>,
            ) -> (Option<DuelAction>, Vec<Decision>) {
                let mut key = (self.search_observation(cursor), legal);
                let begins_turn = cursor.fast_left == FAST_ACTION_LIMIT;
                if let Some(action) = cached.planned_followup(self, &key, begins_turn) {
                    return (Some(action), key.1);
                }
                if begins_turn && !self.has_prepared_action(cursor.controller) {
                    key.0 = self.search_observation(Cursor {
                        new_turn: true,
                        ..cursor
                    });
                    return (cached.planned_followup(self, &key, begins_turn), key.1);
                }
                (None, key.1)
            }

            pub(super) fn hybrid_live_action(
                &self,
                brain: &GcgAiBrain,
                fast_left: usize,
                budget: &mut Budget,
            ) -> DuelAction {
                if budget.exhausted() {
                    return self.hybrid_action_after_deadline(brain, fast_left, budget);
                }
                if let Some(certified @ HybridContinuation::Certified(_)) = budget.continuation.as_deref() {
                    let cursor = Cursor {
                        controller: AI_CONTROLLER,
                        fast_left,
                        new_turn: false,
                    };
                    if let (Some(action), _) =
                        self.hybrid_followup(certified, cursor, self.search_decisions(cursor))
                    {
                        return action;
                    }
                }
                let plan = self.search_ai_action(brain, fast_left, budget);
                if let Some(continuation) = plan.continuation {
                    budget.continuation = Some(Arc::new(continuation));
                }
                plan.action
            }

            fn hybrid_action_after_deadline(
                &self,
                brain: &GcgAiBrain,
                fast_left: usize,
                budget: &mut Budget,
            ) -> DuelAction {
                let cursor = Cursor {
                    controller: AI_CONTROLLER,
                    fast_left,
                    new_turn: false,
                };
                let legal = self.search_decisions(cursor);
                let legal = if let Some(continuation) = &budget.continuation {
                    let (choice, legal) = self.hybrid_followup(continuation, cursor, legal);
                    if let Some(action) = choice {
                        return action;
                    }
                    legal
                } else {
                    legal
                };

                root_action(self.hybrid_fallback_edge(&self.node_from_decisions(legal, cursor, brain)))
            }

            fn search_ai_action(&self, brain: &GcgAiBrain, fast_left: usize, budget: &mut Budget) -> HybridPlan {
                let mut cursor = Cursor {
                    controller: AI_CONTROLLER,
                    fast_left,
                    new_turn: false,
                };
                let root = self.decision_node(cursor, brain);
                if root.edges.len() == 1 || budget.exhausted() {
                    return HybridPlan {
                        action: root_action(self.hybrid_fallback_edge(&root)),
                        continuation: None,
                    };
                }
                if self.closed_endgame() || self.passed_damage_endgame() {
                    let round = self.round;
                    for edge in &root.edges {
                        if budget.exhausted() {
                            break;
                        }
                        if !self.is_proof_choice(&edge.decision) {
                            continue;
                        }
                        budget.remaining -= 1;
                        let mut copy = self.clone();
                        let mut next = cursor;
                        copy.advance_search(&edge.decision, &mut next);
                        if copy.round == round
                            && copy.random_effect_calls == self.random_effect_calls
                            && let Some(policy) = copy.prove_endgame(next, budget, 5)
                        {
                            return HybridPlan {
                                action: root_action(edge),
                                continuation: (!policy.is_empty())
                                    .then_some(HybridContinuation::Certified(policy)),
                            };
                        }
                    }
                }
                let pool = self.player_belief_pool();

                let mut tree = HashMap::<InformationSet, usize>::new();
                let mut nodes = vec![root];

                let mut depth_reached = 0;
                let seed = u64::from(self.game_uid)
                    ^ (u64::from(self.round) << 32)
                    ^ u64::from(self.action_trans_id).rotate_left(17);
                let mut stress = self.sample_search_world(&pool, seed.rotate_left(37));
                stress.player_dice.fill(OMNI_DIE);

                for edge in &mut nodes[0].edges {
                    if budget.exhausted() {
                        break;
                    }
                    edge.tactical_value = stress.tactical_reply(&edge.decision, cursor, brain, budget);
                }

                let mut root_priors: Vec<_> = nodes[0]
                    .edges
                    .iter()
                    .map(|edge| (4.0 * (edge.tactical_value.unwrap_or(0.5) - 0.5) + edge.prior).exp())
                    .collect();
                let prior_sum = root_priors.iter().sum::<f64>();
                for prior in &mut root_priors {
                    *prior /= prior_sum;
                }
                let horizon = budget.limits.horizon;
                let mut path = Vec::with_capacity(horizon);
                let mut sampled_worlds = [const { None }; 16];
                for _ in 0..budget.limits.simulations {
                    if budget.exhausted() {
                        break;
                    }
                    let edge = choose_root(&nodes[0], &root_priors);
                    let visit = nodes[0].edges[edge].stats.visits;
                    let sample = seed.wrapping_add(u64::from(visit));
                    let slot = visit as usize % sampled_worlds.len();
                    let mut state = match &sampled_worlds[slot] {
                        Some((cached_visit, state)) if *cached_visit == visit => GcgDuelSession::clone(state),
                        _ => {
                            let state = self.sample_search_world(&pool, sample);
                            sampled_worlds[slot] = Some((visit, state.clone()));
                            state
                        }
                    };
                    cursor = Cursor {
                        controller: AI_CONTROLLER,
                        fast_left,
                        new_turn: false,
                    };
                    let mut node = 0;
                    path.clear();
                    let mut rollout_value = None;
                    for depth in 0..horizon {
                        if budget.exhausted() {
                            break;
                        }
                        let choice = if node == 0 {
                            edge
                        } else {
                            nodes[node].choose(state.decision_actor(cursor))
                        };
                        let decision = &nodes[node].edges[choice].decision;
                        path.push((node, choice));
                        budget.remaining -= 1;
                        state.advance_search(decision, &mut cursor);
                        depth_reached = depth_reached.max(depth + 1);
                        if state.finished || budget.exhausted() {
                            break;
                        }
                        let legal = state.search_decisions(cursor);
                        if legal.is_empty() {
                            break;
                        }
                        let key = (state.search_observation(cursor), legal);
                        node = match tree.entry(key) {
                            std::collections::hash_map::Entry::Occupied(entry) => *entry.get(),
                            std::collections::hash_map::Entry::Vacant(entry) => {
                                let next = state.node_from_decisions(entry.key().1.iter().cloned(), cursor, brain);
                                entry.insert(nodes.len());
                                let mut rng = StdRng::seed_from_u64(sample.rotate_left(29));
                                rollout_value = Some(state.rollout(
                                    cursor,
                                    &next,
                                    brain,
                                    budget,
                                    horizon - depth - 1,
                                    depth + 1,
                                    &mut depth_reached,
                                    &mut rng,
                                ));
                                nodes.push(next);
                                break;
                            }
                        };
                    }
                    let value = rollout_value.unwrap_or_else(|| state.search_probability(brain));
                    for &(node, edge) in &path {
                        nodes[node].visits += 1;
                        nodes[node].edges[edge].stats.record(value);
                    }
                }
                let root = &nodes[0];

                let choice = root
                    .best_sampled_edge()
                    .unwrap_or_else(|| self.hybrid_fallback_edge(root));
                let action = root_action(choice);
                let continuation = (!matches!(action, DuelAction::Pass) && !tree.is_empty()).then_some(
                    HybridContinuation::Sampled(HybridTree {
                        nodes,
                        by_observation: tree,
                    }),
                );
                HybridPlan { action, continuation }
            }

            fn hybrid_fallback_edge<'a>(&self, root: &'a Node) -> &'a Edge {
                root.edges
                    .iter()
                    .enumerate()
                    .map(|(index, edge)| {
                        let priority = self.rollout_priority(AI_CONTROLLER, &edge.decision) + edge.prior;
                        (index, edge, priority)
                    })
                    .max_by(|(a, _, score_a), (b, _, score_b)| score_a.total_cmp(score_b).then_with(|| b.cmp(a)))
                    .map(|(_, edge, _)| edge)
                    .unwrap_or_else(|| unreachable!())
            }

            fn player_belief_pool(&self) -> Vec<u32> {
                self.collectible_cards
                    .iter()
                    .copied()
                    .filter(|id| {
                        self.action_card_costs.contains_key(id)
                            && self.card_catalog.get(id).is_some_and(|meta| {
                                meta.related_char_id == 0
                                    || self.player_chars.iter().any(|ch| ch.card_id == meta.related_char_id)
                            })
                    })
                    .flat_map(|id| {
                        let count = if self.ai_learning.observed_player_cards.contains(&id) {
                            2
                        } else {
                            1
                        };
                        std::iter::repeat_n(id, count)
                    })
                    .collect()
            }

            fn closed_endgame(&self) -> bool {
                self.player_hand.is_empty()
                    && self.player_draw_pile.is_empty()
                    && self.opponent_draw_pile.is_empty()
                    && self.player_discarded_cards.is_empty()
                    && self.player_dice.iter().all(|&face| face == SPENT_DIE)
                    && self.pending_discover.is_none()
                    && !self
                        .active_effects
                        .iter()
                        .any(|effect| effect.controller_id == PLAYER_CONTROLLER && !effect.saved_dice.is_empty())
            }

            fn passed_damage_endgame(&self) -> bool {
                self.player_passed
                    && self.active_effects.is_empty()
                    && self.pending_discover.is_none()
                    && self
                        .player_chars
                        .iter()
                        .chain(&self.ai_chars)
                        .all(|card| card.passives.is_empty())
            }

            fn is_proof_choice(&self, choice: &Decision) -> bool {
                if self.closed_endgame() {
                    return true;
                }
                if !self.passed_damage_endgame() {
                    return false;
                }
                match choice {
                    Decision::Replace(_) => true,
                    Decision::Act(DuelAction::Attack {
                        skill_id,
                        is_vehicle: false,
                        ..
                    }) => self
                        .operation_skill(*skill_id)
                        .is_some_and(|skill| skill.damage > 0 && skill.followup_effects().is_empty()),
                    _ => false,
                }
            }

            fn prove_endgame(&self, cursor: Cursor, budget: &mut Budget, depth: usize) -> Option<FinishPolicy> {
                if self.finished {
                    return (!self.player_won).then(FinishPolicy::new);
                }
                if depth == 0 || budget.exhausted() || !(self.closed_endgame() || self.passed_damage_endgame()) {
                    return None;
                }
                let actor = self.decision_actor(cursor);
                if actor == PLAYER_CONTROLLER && !self.player_passed && !self.pending_die_switch {
                    return None;
                }
                let choices = self.search_decisions(cursor);
                if choices.is_empty() {
                    return None;
                }
                let mut policy = FinishPolicy::new();
                for choice in &choices {
                    let projected = if self.is_proof_choice(choice) && budget.consume() {
                        let mut child = self.clone();
                        let mut next = cursor;
                        child.advance_search(choice, &mut next);
                        if child.round == self.round && child.random_effect_calls == self.random_effect_calls {
                            child.prove_endgame(next, budget, depth - 1)
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    if actor == AI_CONTROLLER {
                        let Some(mut projected) = projected else {
                            continue;
                        };
                        if let Decision::Act(action) = choice {
                            let key = (self.search_observation(cursor), choices.clone());
                            if projected.get(&key).is_some_and(|existing| existing != action) {
                                continue;
                            }
                            projected.insert(key, action.clone());
                        }
                        return Some(projected);
                    } else {
                        for (key, action) in projected? {
                            if policy.get(&key).is_some_and(|existing| existing != &action) {
                                return None;
                            }
                            policy.insert(key, action);
                        }
                    }
                }
                (actor == PLAYER_CONTROLLER).then_some(policy)
            }

            fn sample_search_world(&self, pool: &[u32], seed: u64) -> Self {
                let mut world = self.clone();
                world.effect_rng = StdRng::seed_from_u64(seed);
                world.ai_learning.discard_training_history();

                let hidden: BTreeSet<_> = self.player_hand.iter().chain(&self.player_draw_pile).copied().collect();
                world.player_initial_deck.clear();
                let mut used = BTreeMap::<u32, usize>::new();
                let mut legend_seen = world.player_used_legend;
                for card in &mut Arc::make_mut(&mut world.duel_data).card_list {
                    if !hidden.contains(&card.guid) {
                        continue;
                    }
                    let sampled = (!pool.is_empty())
                        .then(|| world.effect_rng.random_range(0..pool.len()))
                        .and_then(|start| {
                            pool[start..].iter().chain(&pool[..start]).copied().find(|id| {
                                let legend = world.card_catalog.get(id).is_some_and(|meta| meta.is_legend);
                                (!legend || !legend_seen) && used.get(id).copied().unwrap_or_default() < 2
                            })
                        });
                    world.hand_cost_discounts.remove(&card.guid);
                    world.hand_cost_increases.remove(&card.guid);
                    *card = ef::GcgCard {
                        guid: card.guid,
                        controller_id: PLAYER_CONTROLLER,
                        ..Default::default()
                    };
                    if let Some(id) = sampled {
                        *used.entry(id).or_default() += 1;
                        let meta = &world.card_catalog[&id];
                        legend_seen |= meta.is_legend;
                        world.player_initial_deck.insert(id);
                        card.id = id;
                        card.gcg_config_id = id;
                        card.skill_id_list.clone_from(&meta.skills);
                    }
                }
                world.player_hand.sort_unstable();
                world.player_draw_pile.sort_unstable();
                world.player_draw_pile.shuffle(&mut world.effect_rng);
                world.opponent_draw_pile.sort_unstable();
                world.opponent_draw_pile.shuffle(&mut world.effect_rng);
                for id in &mut world.player_discarded_cards {
                    *id = pool.choose(&mut world.effect_rng).copied().unwrap_or_default();
                }
                world.player_discarded_cards.retain(|id| *id != 0);
                for effect in &mut world.active_effects {
                    if effect.controller_id == PLAYER_CONTROLLER {
                        for die in &mut effect.saved_dice {
                            *die = world.effect_rng.random_range(1..=OMNI_DIE);
                        }
                    }
                }

                let count = self.player_dice.iter().filter(|&&die| die != SPENT_DIE).count();
                world.player_dice = roll_dice(&mut world.effect_rng, count, None);
                world.reroll_search_player();
                world
            }

            fn reroll_search_player(&mut self) {
                let element = self.player_chars[self.player_active_idx].element_face;
                let other_elements: BTreeSet<_> = self
                    .player_chars
                    .iter()
                    .filter(|ch| ch.hp > 0)
                    .filter_map(|ch| ch.element_face)
                    .collect();
                for die in &mut self.player_dice {
                    if *die == OMNI_DIE || Some(*die) == element {
                        continue;
                    }
                    if !other_elements.contains(die) || self.effect_rng.random::<bool>() {
                        *die = self.effect_rng.random_range(1..=OMNI_DIE);
                    }
                }
            }

            fn decision_actor(&self, cursor: Cursor) -> u32 {
                if self.pending_die_switch || self.pending_discover.is_some() {
                    PLAYER_CONTROLLER
                } else {
                    cursor.controller
                }
            }

            fn search_decisions(&self, cursor: Cursor) -> Vec<Decision> {
                let controller = self.decision_actor(cursor);
                if let Some(discover) = &self.pending_discover {
                    discover
                        .candidates
                        .iter()
                        .map(|&(guid, id)| Decision::Discover(guid, id))
                        .collect()
                } else if self.pending_die_switch {
                    if self.player_passed {
                        self.first_living_player_character()
                            .into_iter()
                            .map(Decision::Replace)
                            .collect()
                    } else {
                        self.player_chars
                            .iter()
                            .enumerate()
                            .filter(|(_, ch)| ch.hp > 0)
                            .map(|(index, _)| Decision::Replace(index))
                            .collect()
                    }
                } else if cursor.new_turn && self.has_prepared_action(controller) {
                    vec![Decision::Prepared]
                } else {
                    let actions = if cursor.fast_left > 0 {
                        self.enumerate_all_search_actions(controller)
                    } else {
                        self.enumerate_combat_actions(controller)
                    };
                    actions.into_iter().map(Decision::Act).collect()
                }
            }

            pub(super) fn has_prepared_action(&self, controller: u32) -> bool {
                let active = self.chars_of(controller)[self.active_idx_of(controller)].guid;
                self.prepared_skills.iter().any(|skill| skill.char_guid == active)
            }

            fn decision_node(&self, cursor: Cursor, brain: &GcgAiBrain) -> Node {
                self.node_from_decisions(self.search_decisions(cursor), cursor, brain)
            }

            fn node_from_decisions(
                &self,
                decisions: impl IntoIterator<Item = Decision>,
                cursor: Cursor,
                brain: &GcgAiBrain,
            ) -> Node {
                let controller = self.decision_actor(cursor);
                let edges = decisions
                    .into_iter()
                    .map(|decision| {
                        let prior = match &decision {
                            Decision::Act(DuelAction::Pass) => -0.15,
                            Decision::Act(action @ DuelAction::Attack { .. }) => {
                                0.10 + f64::from(self.learned_ordering_bonus(brain, controller, action)) / 1_000.0
                            }
                            Decision::Act(action) => {
                                f64::from(self.learned_ordering_bonus(brain, controller, action)) / 1_000.0
                            }
                            _ => 0.0,
                        };
                        Edge {
                            decision,
                            stats: Stats::default(),
                            prior,
                            tactical_value: None,
                        }
                    })
                    .collect();
                Node { edges, visits: 0 }
            }

            #[allow(clippy::too_many_arguments)]
            fn rollout(
                &mut self,
                mut cursor: Cursor,
                first_node: &Node,
                brain: &GcgAiBrain,
                budget: &mut Budget,
                remaining: usize,
                depth: usize,
                depth_reached: &mut usize,
                rng: &mut StdRng,
            ) -> f64 {
                for step in 0..remaining {
                    if budget.exhausted() || self.finished {
                        break;
                    }
                    let choice = if step == 0 {
                        self.choose_rollout_decision(
                            cursor,
                            first_node.edges.iter().map(|edge| &edge.decision),
                            rng,
                        )
                        .cloned()
                    } else {
                        self.rollout_choice(cursor, rng)
                    };
                    let Some(choice) = choice else {
                        break;
                    };
                    budget.remaining -= 1;
                    self.advance_search(&choice, &mut cursor);
                    *depth_reached = (*depth_reached).max(depth + step + 1);
                }
                self.search_probability(brain)
            }

            fn rollout_choice(&self, cursor: Cursor, rng: &mut StdRng) -> Option<Decision> {
                self.choose_rollout_decision(cursor, self.search_decisions(cursor), rng)
            }

            fn choose_rollout_decision<T: Borrow<Decision>>(
                &self,
                cursor: Cursor,
                legal: impl IntoIterator<Item = T>,
                rng: &mut StdRng,
            ) -> Option<T> {
                let controller = self.decision_actor(cursor);
                legal
                    .into_iter()
                    .map(|decision| {
                        let score =
                            self.rollout_priority(controller, decision.borrow()) + rng.random_range(0.0..1.0);
                        (decision, score)
                    })
                    .max_by(|(_, a), (_, b)| a.total_cmp(b))
                    .map(|(decision, _)| decision)
            }

            fn rollout_priority(&self, controller: u32, decision: &Decision) -> f64 {
                match decision {
                    Decision::Act(DuelAction::Attack {
                        skill_id,
                        target_guids,
                        payment,
                        ..
                    }) => self.rollout_attack_priority(controller, *skill_id, target_guids, payment.len()),
                    Decision::Act(DuelAction::PlayCard { card_id, .. }) => {
                        1.0 + f64::from(self.score_ai_card_static(*card_id, false)).clamp(-100.0, 300.0) / 200.0
                    }
                    Decision::Act(DuelAction::Tune { .. }) => 0.15,
                    Decision::Act(DuelAction::Switch { .. }) => -0.1,
                    Decision::Act(DuelAction::Pass) | Decision::Prepared => 0.0,
                    Decision::Replace(index) => f64::from(self.chars_of(controller)[*index].hp) * 0.3,
                    Decision::Discover(_, id) => f64::from(self.score_ai_card_static(*id, false)) / 200.0,
                }
            }

            fn rollout_attack_priority(
                &self,
                controller: u32,
                skill_id: u32,
                targets: &[u32],
                dice_spent: usize,
            ) -> f64 {
                let Some(skill) = self.operation_skill(skill_id) else {
                    return 0.0;
                };
                let actor = &self.chars_of(controller)[self.active_idx_of(controller)];
                let enemy = Self::opponent_of(controller);
                let team = self.chars_of(enemy);
                let target = targets
                    .first()
                    .and_then(|guid| team.iter().find(|ch| ch.guid == *guid && ch.hp > 0))
                    .unwrap_or(&team[self.active_idx_of(enemy)]);
                let mut damage = skill.damage;
                let mut effects = 0;
                for effect in skill.followup_effects().iter() {
                    match effect {
                        GcgSkillEffect::ConsumeAllEnergyForDamage { .. } => {
                            damage = damage.saturating_add(actor.energy)
                        }
                        _ => effects += Self::score_effect_magnitude(effect),
                    }
                }
                if damage > 0
                    && let Some(element) = self.resolve_skill_element(controller, actor.guid, skill)
                    && let Some(rules) = &self.elemental_rules
                    && let Some((aura, rule)) = Self::reaction_from_aura(rules, &target.elemental_aura, element)
                    && rules.aura_tokens.contains_key(&aura)
                {
                    damage = damage.saturating_add(rule.damage_bonus.unwrap_or(0));
                    effects += i32::from(rule.force_switch || rule.freeze_status_id != 0) * 35;
                }
                let kill = if target.hp > 0 && damage >= target.hp {
                    if team.iter().filter(|ch| ch.hp > 0).count() == 1 {
                        4.0
                    } else {
                        1.0
                    }
                } else {
                    0.0
                };
                2.0 + 0.2 * f64::from(damage.min(target.hp)) + kill + f64::from(effects.clamp(-100, 200)) / 240.0
                    - dice_spent as f64 * 0.08
            }

            fn advance_search(&mut self, decision: &Decision, cursor: &mut Cursor) {
                let mut output = Vec::new();
                match decision {
                    Decision::Act(action) => {
                        let controller = cursor.controller;
                        let fast = self.is_fast_action(controller, action);
                        cursor.new_turn = false;
                        self.apply_search_action(controller, action, &mut output);
                        if fast {
                            cursor.fast_left -= 1;
                            if controller == PLAYER_CONTROLLER && matches!(action, DuelAction::PlayCard { .. }) {
                                self.grant_extra_action = false;
                            }
                        } else {
                            self.follow_search_combat_action(
                                cursor,
                                matches!(action, DuelAction::Attack { .. } | DuelAction::PlayCard { .. }),
                            );
                        }
                    }
                    Decision::Prepared => {
                        cursor.new_turn = false;
                        if self.try_fire_prepared_skill(cursor.controller, &mut output) {
                            self.follow_search_combat_action(cursor, true);
                        }
                    }
                    Decision::Replace(index) => self.resolve_player_defeat_switch(*index, &mut Vec::new()),
                    Decision::Discover(guid, id) => {
                        let Some(pending) = self.pending_discover.take() else {
                            return;
                        };
                        match self.complete_player_discover(&pending, *guid, *id, &mut Vec::new()) {
                            PlayerDiscoverBoundary::Finished | PlayerDiscoverBoundary::Discover => {}
                            PlayerDiscoverBoundary::AfterPass => {
                                cursor.controller = AI_CONTROLLER;
                                cursor.new_turn = true;
                                cursor.fast_left = FAST_ACTION_LIMIT;
                            }
                            PlayerDiscoverBoundary::Action { new_turn, handover } => {
                                cursor.controller = if handover { AI_CONTROLLER } else { PLAYER_CONTROLLER };
                                cursor.new_turn = new_turn;
                                if new_turn {
                                    cursor.fast_left = FAST_ACTION_LIMIT;
                                }
                            }
                        }
                    }
                }
                if self.finished || self.pending_discover.is_some() || self.pending_die_switch {
                    return;
                }
                if self.player_passed && self.ai_passed {
                    self.advance_completed_round(&mut output);
                    if self.phase != GCG_PHASE_REROLL || self.finished {
                        return;
                    }
                    self.reroll_search_player();
                    self.phase = GCG_PHASE_MAIN;
                    self.run_action_phase_start_hooks(&mut Vec::new());
                    cursor.controller = self.round_first_controller;
                    cursor.fast_left = FAST_ACTION_LIMIT;
                    cursor.new_turn = true;
                }
                if !self.finished
                    && !self.pending_die_switch
                    && self.pending_discover.is_none()
                    && !(cursor.new_turn && self.has_prepared_action(cursor.controller))
                {
                    self.fire_before_action_triggers(cursor.controller, &mut Vec::new());
                    if cursor.new_turn && self.has_prepared_action(cursor.controller) {
                        cursor.new_turn = false;
                    }
                }
            }

            fn follow_search_combat_action(&mut self, cursor: &mut Cursor, uses_player_extra_action: bool) {
                if cursor.controller == PLAYER_CONTROLLER && uses_player_extra_action {
                    let extra_action = std::mem::take(&mut self.grant_extra_action);
                    if let Some(pending) = &mut self.pending_discover {
                        pending.new_turn_after = !extra_action;
                        return;
                    }
                    if extra_action {
                        return;
                    }
                }
                cursor.controller = self.search_next_controller(cursor.controller);
                cursor.fast_left = FAST_ACTION_LIMIT;
                cursor.new_turn = true;
            }

            fn tactical_reply(
                &self,
                decision: &Decision,
                mut cursor: Cursor,
                brain: &GcgAiBrain,
                budget: &mut Budget,
            ) -> Option<f64> {
                if budget.exhausted() {
                    return None;
                }
                budget.remaining -= 1;
                let mut after = self.clone();
                let initial_round = after.round;
                after.advance_search(decision, &mut cursor);
                if after.finished {
                    return Some(after.search_probability(brain));
                }
                if after.round != initial_round {
                    return Some(after.search_probability_at_round_boundary(brain));
                }
                let actor = after.decision_actor(cursor);
                let mut value = after.search_probability(brain);
                if after.pending_die_switch || after.pending_discover.is_some() {
                    return Some(value);
                }
                if cursor.new_turn && after.has_prepared_action(actor) {
                    if !budget.consume() {
                        return None;
                    }
                    after.advance_search(&Decision::Prepared, &mut cursor);
                    return Some(after.search_probability(brain));
                }
                for attack in after.attack_actions(actor) {
                    if !budget.consume() {
                        return None;
                    }
                    let mut reply = after.clone();
                    let mut reply_cursor = cursor;
                    reply.advance_search(&Decision::Act(attack), &mut reply_cursor);
                    let probability = reply.search_probability(brain);
                    value = if actor == AI_CONTROLLER {
                        value.max(probability)
                    } else {
                        value.min(probability)
                    };
                }
                Some(value)
            }

            fn search_probability(&self, brain: &GcgAiBrain) -> f64 {
                if self.finished {
                    return if self.player_won { 0.0 } else { 1.0 };
                }
                f64::from(brain.predict_win_value(&self.extract_board_features(false))) * 0.5 + 0.5
            }

            fn search_probability_at_round_boundary(&self, brain: &GcgAiBrain) -> f64 {
                f64::from(brain.predict_win_value(&self.extract_board_features(true))) * 0.5 + 0.5
            }

            fn search_observation(&self, cursor: Cursor) -> Vec<u32> {
                let actor = self.decision_actor(cursor);
                let mut key = vec![
                    actor,
                    cursor.controller,
                    cursor.fast_left as u32,
                    u32::from(cursor.new_turn),
                    self.round,
                    self.phase as u32,
                    self.round_first_controller,
                    self.last_played_card_id,
                    u32::from(self.pending_die_switch),
                    u32::from(self.player_passed),
                    u32::from(self.ai_passed),
                    u32::from(self.player_used_legend),
                    u32::from(self.ai_used_legend),
                    u32::from(self.player_char_died_this_round),
                    u32::from(self.ai_char_died_this_round),
                    u32::from(self.player_just_switched),
                    u32::from(self.ai_just_switched),
                    u32::from(self.round_end_effects_resolved),
                ];
                for controller in [PLAYER_CONTROLLER, AI_CONTROLLER] {
                    key.push(self.active_idx_of(controller) as u32);
                    let team = self.chars_of(controller);
                    key.push(team.len() as u32);
                    for ch in team {
                        key.extend([
                            ch.guid,
                            ch.card_id,
                            ch.hp,
                            ch.max_hp,
                            ch.energy,
                            ch.max_energy,
                            ch.fast_switch_used,
                        ]);
                        key.push(ch.elemental_aura.len() as u32);
                        key.extend(&ch.elemental_aura);
                    }
                    let dice = self.dice_of(controller);
                    key.push(dice.iter().filter(|&&die| die != SPENT_DIE).count() as u32);
                    let hand = self.hand_of(controller);
                    key.push(hand.len() as u32);
                    if controller == actor {
                        key.push(dice.len() as u32);
                        key.extend(dice.iter().map(|&die| die as u32));
                        for guid in hand {
                            key.extend([
                                *guid,
                                self.card_id_of_guid(*guid).unwrap_or_default(),
                                self.hand_cost_discounts.get(guid).copied().unwrap_or_default(),
                                self.hand_cost_increases.get(guid).copied().unwrap_or_default(),
                            ]);
                        }
                    }
                }
                key.extend([self.player_draw_pile.len() as u32, self.opponent_draw_pile.len() as u32]);
                key.push(self.active_effects.len() as u32);
                for effect in &self.active_effects {
                    key.extend([
                        effect.guid,
                        effect.card_id,
                        effect.controller_id,
                        effect.zone as u32,
                        effect.owner_char_guid.unwrap_or_default(),
                        effect.usages,
                        effect.rounds,
                        effect.shield_points,
                        effect.stacks,
                        effect.nightsoul,
                        effect.cards_played_while_active,
                        effect.trigger_uses_this_round.len() as u32,
                    ]);
                    key.extend(&effect.trigger_uses_this_round);
                    if effect.controller_id == actor {
                        key.extend([effect.recorded_card_id, effect.saved_dice.len() as u32]);
                        key.extend(effect.saved_dice.iter().map(|&face| face as u32));
                    }
                }
                key.push(self.prepared_skills.len() as u32);
                for prepared in &self.prepared_skills {
                    key.extend([prepared.char_guid, prepared.skill_id, prepared.turns_remaining]);
                }
                if let Some(discover) = &self.pending_discover {
                    key.extend([
                        discover.source_card_id,
                        discover.source_guid,
                        u32::from(discover.new_turn_after),
                        discover.candidates.len() as u32,
                    ]);
                    for &(guid, id) in &discover.candidates {
                        key.extend([guid, id]);
                    }
                }
                key
            }
        }

        fn root_action(edge: &Edge) -> DuelAction {
            let Decision::Act(action) = &edge.decision else {
                unreachable!();
            };
            action.clone()
        }

        fn selection_value(edge: &Edge) -> f64 {
            let tactical = edge.tactical_value.unwrap_or(0.5);
            (edge.stats.value + 4.0 * tactical) / (f64::from(edge.stats.visits) + 4.0)
        }

        fn choose_root(node: &Node, priors: &[f64]) -> usize {
            let exploration = (f64::from(node.visits) + 1.0).sqrt();
            let score = |index: usize| {
                let edge = &node.edges[index];
                selection_value(edge) + 1.5 * priors[index] * exploration / (f64::from(edge.stats.visits) + 1.0)
            };
            (0..node.edges.len())
                .max_by(|&a, &b| score(a).total_cmp(&score(b)).then_with(|| b.cmp(&a)))
                .unwrap_or(0)
        }
    }

    pub(super) use search::Budget as GcgAiBudget;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(super) enum GcgAiSearchMode {
        Beam,
        Hybrid,
    }

    impl GcgAiSearchMode {
        pub(super) fn configured() -> Self {
            match std::env::var("ASTRALIA_GCG_AI_SEARCH").as_deref() {
                Ok("hybrid") => Self::Hybrid,
                Ok(other) if other != "beam" => Self::Beam,
                _ => Self::Beam,
            }
        }
    }

    pub(super) const AI_FEATURE_DIM: usize = 14;
    const BRAIN_VERSION: u32 = 2;
    const REPLAY_MATCH_LIMIT: usize = 32;
    const REPLAY_STEP_LIMIT: usize = 512;

    const DEFAULT_EVAL_WEIGHTS: [f32; AI_FEATURE_DIM] = [
        1350.0, 1020.0, 460.0, 320.0, 560.0, 440.0, 420.0, 480.0, 290.0, 260.0, 210.0, 340.0, 280.0, 190.0,
    ];

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    pub(super) struct LearnedCardStat {
        pub plays: u32,
        pub wins: u32,
        pub td_sum: f32,
    }

    impl LearnedCardStat {
        fn bonus_score(&self) -> i32 {
            if self.plays == 0 {
                return 0;
            }
            let win_rate = (self.wins as f32 + 2.0) / (self.plays as f32 + 4.0);
            let avg_td = (self.td_sum / (self.plays as f32 + 2.0)).clamp(-1.0, 1.0);
            let raw = (win_rate - 0.5) * 140.0 + avg_td * 40.0;
            raw.clamp(-60.0, 90.0) as i32
        }
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub(super) struct GcgAiBrain {
        pub version: u32,
        #[serde(default)]
        resource_fingerprint: Option<u64>,
        pub matches_learned: u64,
        pub ai_wins: u64,
        pub eval_weights: [f32; AI_FEATURE_DIM],
        #[serde(default)]
        pub card_stats: BTreeMap<u32, LearnedCardStat>,
        #[serde(default)]
        pub skill_stats: BTreeMap<u32, LearnedCardStat>,
        #[serde(default)]
        pub opening_stats: BTreeMap<u32, LearnedCardStat>,
    }

    impl Default for GcgAiBrain {
        fn default() -> Self {
            Self {
                version: BRAIN_VERSION,
                resource_fingerprint: None,
                matches_learned: 0,
                ai_wins: 0,
                eval_weights: DEFAULT_EVAL_WEIGHTS,
                card_stats: BTreeMap::new(),
                skill_stats: BTreeMap::new(),
                opening_stats: BTreeMap::new(),
            }
        }
    }

    impl GcgAiBrain {
        fn storage_path(fingerprint: u64) -> PathBuf {
            if let Ok(custom) = std::env::var("ASTRALIA_GCG_AI_BRAIN_PATH")
                && !custom.trim().is_empty()
            {
                return PathBuf::from(custom);
            }
            let name = format!("gcg-ai-brain-v{BRAIN_VERSION}-{fingerprint:016x}.json");
            BRAIN_DIRECTORY.get().cloned().unwrap_or_else(|| PathBuf::from("unique")).join(name)
        }

        fn candidate_path(fingerprint: u64) -> PathBuf {
            Self::storage_path(fingerprint).with_extension("candidate.json")
        }

        fn load_from_path(fingerprint: u64, path: &std::path::Path) -> Option<Self> {
            match std::fs::read_to_string(path) {
                Ok(raw) => match serde_json::from_str::<Self>(&raw) {
                    Ok(mut brain) if brain.compatible_with(fingerprint) => {
                        brain.clamp_weights();
                        return Some(brain);
                    }
                    Ok(_brain) => (),
                    Err(_) => (),
                },
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => (),
            }
            None
        }

        fn load_from_disk(fingerprint: u64) -> Self {
            Self::load_from_path(fingerprint, &Self::storage_path(fingerprint)).unwrap_or_else(|| Self {
                resource_fingerprint: Some(fingerprint),
                ..Self::default()
            })
        }

        fn compatible_with(&self, fingerprint: u64) -> bool {
            self.version == BRAIN_VERSION && self.resource_fingerprint == Some(fingerprint)
        }

        fn write_checkpoint(data: &impl Serialize, path: &std::path::Path) -> std::io::Result<()> {
            use std::io::Write;
            use std::sync::atomic::{AtomicU64, Ordering};
            static NEXT_WRITE: AtomicU64 = AtomicU64::new(0);

            if let Some(parent) = path.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)?;
            }
            let tmp = path.with_extension(format!(
                "json.{}.{}.tmp",
                std::process::id(),
                NEXT_WRITE.fetch_add(1, Ordering::Relaxed)
            ));
            let data = serde_json::to_vec(data).map_err(std::io::Error::other)?;
            let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
            let result = file
                .write_all(&data)
                .and_then(|()| file.sync_all())
                .and_then(|()| std::fs::rename(&tmp, path));
            if result.is_err() {
                let _ = std::fs::remove_file(&tmp);
            }
            result
        }

        fn clamp_weights(&mut self) {
            for (i, w) in self.eval_weights.iter_mut().enumerate() {
                let base = DEFAULT_EVAL_WEIGHTS[i];
                let lo = (base * 0.45).max(40.0);
                let hi = base * 2.25;
                if !w.is_finite() {
                    *w = base;
                } else {
                    *w = w.clamp(lo, hi);
                }
            }
        }

        fn predict_win_value(&self, features: &[f32; AI_FEATURE_DIM]) -> f32 {
            let raw: f32 = features.iter().zip(self.eval_weights.iter()).map(|(f, w)| f * w).sum();
            (raw / 1800.0).tanh()
        }

        pub(super) fn learn_from_trajectory(&mut self, tracker: &GcgAiMatchTracker, ai_won: bool) {
            let trajectory = &tracker.trajectory;
            self.matches_learned = self.matches_learned.saturating_add(1);
            if ai_won {
                self.ai_wins = self.ai_wins.saturating_add(1);
            }
            let final_reward: f32 = if ai_won { 1.0 } else { -1.0 };
            let alpha: f32 = (0.045 / (1.0 + (self.matches_learned as f32) * 0.012)).max(0.008);
            let lambda: f32 = 0.72;

            let mut total_td_delta = 0.0f32;
            if !trajectory.step_features.is_empty() {
                let mut eligibility = [0.0f32; AI_FEATURE_DIM];
                let n = trajectory.step_features.len();
                for t in 0..n {
                    let phi = &trajectory.step_features[t];
                    let v_t = self.predict_win_value(phi);
                    let v_next = if t + 1 < n {
                        self.predict_win_value(&trajectory.step_features[t + 1])
                    } else {
                        final_reward
                    };
                    let delta = (v_next - v_t).clamp(-1.5, 1.5);
                    total_td_delta += delta;
                    let deriv = (1.0 - v_t * v_t).max(0.08);
                    for i in 0..AI_FEATURE_DIM {
                        eligibility[i] = lambda * eligibility[i] + phi[i] * deriv;
                        let reg = 0.0004 * (DEFAULT_EVAL_WEIGHTS[i] - self.eval_weights[i]);
                        self.eval_weights[i] += alpha * delta * eligibility[i] * 140.0 + reg;
                    }
                }
                self.clamp_weights();
            }

            let avg_match_td = if trajectory.step_features.is_empty() {
                final_reward * 0.25
            } else {
                (total_td_delta / trajectory.step_features.len() as f32).clamp(-1.0, 1.0)
            };

            for &cid in &trajectory.cards_played {
                let st = self.card_stats.entry(cid).or_default();
                st.plays = st.plays.saturating_add(1);
                if ai_won {
                    st.wins = st.wins.saturating_add(1);
                }
                st.td_sum += avg_match_td;
            }
            for &sid in &trajectory.skills_used {
                let st = self.skill_stats.entry(sid).or_default();
                st.plays = st.plays.saturating_add(1);
                if ai_won {
                    st.wins = st.wins.saturating_add(1);
                }
                st.td_sum += avg_match_td;
            }
            if tracker.opening_char_id != 0 {
                let st = self.opening_stats.entry(tracker.opening_char_id).or_default();
                st.plays = st.plays.saturating_add(1);
                if ai_won {
                    st.wins = st.wins.saturating_add(1);
                }
                st.td_sum += avg_match_td;
            }
        }
    }

    static GLOBAL_AI_BRAINS: LazyLock<Mutex<HashMap<u64, Arc<GcgAiBrain>>>> = LazyLock::new(Default::default);
    static DEFAULT_AI_BRAIN: LazyLock<Arc<GcgAiBrain>> = LazyLock::new(Default::default);

    struct TrainingMatch {
        fingerprint: u64,
        game_uid: u32,
        ai_won: bool,
        trajectory: GcgAiMatchTracker,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    struct TrainingDecision {
        round: u32,
        action: DuelAction,
    }

    #[derive(Debug, Serialize, Deserialize)]
    struct TrainingReplay {
        game_uid: u32,
        ai_won: bool,
        features: Vec<[f32; AI_FEATURE_DIM]>,
        decisions: Vec<TrainingDecision>,
    }

    #[derive(Debug, Serialize)]
    struct CandidateCheckpoint {
        #[serde(flatten)]
        brain: GcgAiBrain,
        replay: VecDeque<TrainingReplay>,
    }

    #[derive(Deserialize)]
    struct ReplayWindow {
        #[serde(default)]
        replay: VecDeque<TrainingReplay>,
    }

    impl CandidateCheckpoint {
        fn update(path: &std::path::Path, result: TrainingMatch) -> std::io::Result<Self> {
            if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
                std::fs::create_dir_all(parent)?;
            }
            let lock = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(path.with_extension("lock"))?;
            lock.lock()?;
            let mut checkpoint = Self::load(result.fingerprint, path)?;
            checkpoint.train(result);
            GcgAiBrain::write_checkpoint(&checkpoint, path)?;
            Ok(checkpoint)
        }

        fn load(fingerprint: u64, path: &std::path::Path) -> std::io::Result<Self> {
            let mut checkpoint = match std::fs::read(path) {
                Ok(data) => {
                    let brain = serde_json::from_slice(&data).map_err(std::io::Error::other)?;
                    let ReplayWindow { replay } = serde_json::from_slice(&data).map_err(std::io::Error::other)?;
                    Self { brain, replay }
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Self {
                    brain: active_brain(fingerprint).as_ref().clone(),
                    replay: VecDeque::new(),
                },
                Err(error) => return Err(error),
            };
            if !checkpoint.brain.compatible_with(fingerprint) {
                return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, ""));
            }
            checkpoint.brain.clamp_weights();
            Ok(checkpoint)
        }

        fn train(&mut self, result: TrainingMatch) {
            let TrainingMatch {
                game_uid,
                ai_won,
                trajectory,
                ..
            } = result;
            self.brain.learn_from_trajectory(&trajectory, ai_won);
            let trajectory = Arc::unwrap_or_clone(trajectory.trajectory);
            let start = trajectory.step_features.len().saturating_sub(REPLAY_STEP_LIMIT);
            self.replay.push_back(TrainingReplay {
                game_uid,
                ai_won,
                features: trajectory.step_features.into_iter().skip(start).collect(),
                decisions: trajectory.decisions.into_iter().skip(start).collect(),
            });
            self.replay
                .drain(..self.replay.len().saturating_sub(REPLAY_MATCH_LIMIT));
        }
    }

    static GCG_TRAINING_QUEUE: LazyLock<Option<mpsc::SyncSender<TrainingMatch>>> = LazyLock::new(|| {
        let (sender, receiver) = mpsc::sync_channel::<TrainingMatch>(32);
        match std::thread::Builder::new().name("gcg-training".into()).spawn(move || {
            train_candidates(receiver, GcgAiBrain::candidate_path);
        }) {
            Ok(_) => Some(sender),
            Err(_) => None,
        }
    });

    fn train_candidates(receiver: mpsc::Receiver<TrainingMatch>, candidate_path: impl Fn(u64) -> PathBuf) {
        for match_result in receiver {
            let fingerprint = match_result.fingerprint;
            let path = candidate_path(fingerprint);
            match CandidateCheckpoint::update(&path, match_result) {
                Ok(_candidate) => (),
                Err(_) => (),
            }
        }
    }

    fn active_brain(fingerprint: u64) -> Arc<GcgAiBrain> {
        if let Some(brain) = GLOBAL_AI_BRAINS
            .lock()
            .ok()
            .and_then(|brains| brains.get(&fingerprint).cloned())
        {
            return brain;
        }
        let loaded = Arc::new(GcgAiBrain::load_from_disk(fingerprint));
        GLOBAL_AI_BRAINS.lock().map_or_else(
            |_| loaded.clone(),
            |mut brains| brains.entry(fingerprint).or_insert_with(|| loaded.clone()).clone(),
        )
    }

    #[derive(Debug, Clone, Default)]
    pub(super) struct GcgAiMatchTracker {
        pub(super) trajectory: Arc<GcgAiTrajectory>,
        pub opening_char_id: u32,
        pub player_attacks: u32,
        pub player_bursts: u32,
        pub player_switches: u32,
        pub player_supports: u32,
        pub player_equipment: u32,
        pub player_high_dmg_hits: u32,
        pub observed_player_cards: BTreeSet<u32>,
        pub recorded_result: bool,
    }

    #[derive(Debug, Clone, Default)]
    pub(super) struct GcgAiTrajectory {
        pub(super) step_features: Vec<[f32; AI_FEATURE_DIM]>,
        decisions: Vec<TrainingDecision>,
        cards_played: Vec<u32>,
        skills_used: Vec<u32>,
    }

    impl GcgAiMatchTracker {
        fn discard_training_history(&mut self) {
            static EMPTY_TRAJECTORY: LazyLock<Arc<GcgAiTrajectory>> = LazyLock::new(Arc::default);
            self.trajectory = Arc::clone(&EMPTY_TRAJECTORY);
        }

        pub(super) fn observe_player_attack(&mut self, is_burst: bool, base_damage: u32) {
            self.player_attacks = self.player_attacks.saturating_add(1);
            if is_burst {
                self.player_bursts = self.player_bursts.saturating_add(1);
            }
            if base_damage >= 4 {
                self.player_high_dmg_hits = self.player_high_dmg_hits.saturating_add(1);
            }
        }

        pub(super) fn observe_player_switch(&mut self) {
            self.player_switches = self.player_switches.saturating_add(1);
        }

        pub(super) fn observe_player_card(&mut self, card_id: u32, is_support: bool, is_equipment: bool) {
            self.observed_player_cards.insert(card_id);
            if is_support {
                self.player_supports = self.player_supports.saturating_add(1);
            }
            if is_equipment {
                self.player_equipment = self.player_equipment.saturating_add(1);
            }
        }

        fn opponent_aggression(&self) -> f32 {
            let agg = self.player_attacks as f32 * 1.2
                + self.player_bursts as f32 * 2.5
                + self.player_high_dmg_hits as f32 * 1.5;
            let setup = self.player_supports as f32 * 1.4
                + self.player_equipment as f32 * 1.1
                + self.player_switches as f32 * 0.6;
            if agg + setup < 1.0 {
                return 0.5;
            }
            (agg / (agg + setup + 1.0)).clamp(0.15, 0.95)
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    enum DuelAction {
        PlayCard {
            hand_guid: u32,
            card_id: u32,
            target_guids: Vec<u32>,
            replace_guid: u32,
            payment: Vec<u32>,
            is_combat: bool,
        },
        Tune {
            hand_guid: u32,
            dice_idx: u32,
        },
        Switch {
            target_idx: usize,
            payment: Vec<u32>,
        },
        Attack {
            skill_id: u32,
            target_guids: Vec<u32>,
            payment: Vec<u32>,
            is_vehicle: bool,
        },
        Pass,
    }

    impl DuelAction {
        fn same_finisher(&self, other: &Self) -> bool {
            match (self, other) {
                (
                    Self::Attack {
                        skill_id: a,
                        target_guids: x,
                        ..
                    },
                    Self::Attack {
                        skill_id: b,
                        target_guids: y,
                        ..
                    },
                ) => a == b && x == y,
                (Self::Switch { target_idx: a, .. }, Self::Switch { target_idx: b, .. }) => a == b,
                (
                    Self::PlayCard {
                        card_id: a,
                        target_guids: x,
                        ..
                    },
                    Self::PlayCard {
                        card_id: b,
                        target_guids: y,
                        ..
                    },
                ) => a == b && x == y,
                _ => self == other,
            }
        }

        fn ends_turn(&self) -> bool {
            match self {
                Self::PlayCard { is_combat, .. } => *is_combat,
                Self::Tune { .. } => false,
                _ => true,
            }
        }
    }

    const FAST_ACTION_LIMIT: usize = 3;
    const FAST_BEAM_WIDTH: usize = 3;
    const TURN_WIDTH: [usize; 4] = [3, 3, 4, 8];
    const WON_SCORE: i32 = 50_000;

    struct TurnCandidate {
        state: GcgDuelSession,
        plan: Vec<DuelAction>,
        next: u32,
        priority: i32,
    }

    struct BeamReplay {
        state: GcgDuelSession,
        next: u32,
        interrupted: bool,
    }

    struct SearchDice {
        order: Vec<usize>,
        faces: Vec<i32>,
    }

    impl SearchDice {
        fn pay(&self, costs: &BTreeMap<String, u32>, energy: u32) -> Option<Vec<u32>> {
            let mut payment = dice_payment(costs, &self.faces, energy)?;
            for index in &mut payment {
                *index = self.order[*index as usize] as u32;
            }
            payment.sort_unstable();
            Some(payment)
        }
    }

    impl GcgDuelSession {
        fn ai_brain_snapshot(&self) -> Arc<GcgAiBrain> {
            self.resource_fingerprint
                .map_or_else(|| Arc::clone(&DEFAULT_AI_BRAIN), active_brain)
        }

        pub(super) fn finalize_ai_learning(&mut self) {
            if self.ai_learning.recorded_result {
                return;
            }
            let Some(fingerprint) = self.resource_fingerprint else {
                return;
            };
            let Some(sender) = GCG_TRAINING_QUEUE.as_ref() else {
                return;
            };
            let trajectory = std::mem::take(&mut self.ai_learning);
            self.ai_learning.recorded_result = true;
            let match_result = TrainingMatch {
                fingerprint,
                game_uid: self.game_uid,
                ai_won: !self.player_won,
                trajectory,
            };
            let _ = sender.try_send(match_result);
        }

        pub(super) fn choose_best_ai_discover(&self, candidates: &[u32], mode: &str) -> u32 {
            if candidates.is_empty() {
                return 0;
            }
            let brain = self.ai_brain_snapshot();
            *candidates
                .iter()
                .max_by_key(|&&cid| {
                    let base = self.score_ai_card_static(cid, mode == "summon");
                    let learned = brain.card_stats.get(&cid).map_or(0, LearnedCardStat::bonus_score);
                    base + learned
                })
                .unwrap_or(&candidates[0])
        }

        pub(super) fn smart_reroll_ai_dice(&mut self) {
            let active = &self.ai_chars[self.ai_active_idx];
            let mut wanted_weights: HashMap<i32, u32> = HashMap::new();
            if let Some(el) = active.element_face {
                *wanted_weights.entry(el).or_insert(0) += 5;
            }
            for &sid in active.skills.iter() {
                if let Some(skill) = self.combat_skills.get(&sid) {
                    let ecost = skill.costs.get("GCG_COST_ENERGY").copied().unwrap_or(0);
                    let weight = if ecost > 0 && ecost <= active.energy { 7 } else { 4 };
                    for (ck, &cnt) in &skill.costs {
                        if let Some(face) = elemental_dice_face(ck) {
                            *wanted_weights.entry(face).or_insert(0) += cnt * weight;
                        }
                    }
                }
            }
            let opp_auras = &self.player_chars[self.player_active_idx].elemental_aura;
            for (i, ch) in self.ai_chars.iter().enumerate() {
                if i != self.ai_active_idx
                    && ch.hp > 0
                    && let Some(el) = ch.element_face
                {
                    let mut bonus = if ch.energy >= ch.max_energy && ch.max_energy > 0 {
                        4
                    } else {
                        1
                    };
                    if self.can_element_react_with_auras(el as u32, opp_auras.iter().copied()) {
                        bonus += 4;
                    }
                    *wanted_weights.entry(el).or_insert(0) += bonus;
                }
            }
            for &hguid in &self.opponent_hand {
                if let Some(cid) = self.card_id_of_guid(hguid)
                    && let Some(costs) = self.action_card_costs.get(&cid)
                {
                    for (ck, &cnt) in costs {
                        if let Some(face) = elemental_dice_face(ck) {
                            *wanted_weights.entry(face).or_insert(0) += cnt;
                        }
                    }
                }
            }
            if wanted_weights.is_empty() {
                return;
            }
            let primary_el = active.element_face;
            let rng = &mut self.effect_rng;
            let mut kept_counts: HashMap<i32, u32> = HashMap::new();
            for side in &mut self.ai_dice {
                if *side == OMNI_DIE || *side == SPENT_DIE {
                    continue;
                }
                let w = wanted_weights.get(side).copied().unwrap_or(0);
                let cap = if Some(*side) == primary_el {
                    ROUND_DICE_COUNT as u32
                } else if w >= 4 {
                    3
                } else if w >= 1 {
                    2
                } else {
                    0
                };
                let cur = kept_counts.get(side).copied().unwrap_or(0);
                if cur < cap {
                    kept_counts.insert(*side, cur + 1);
                } else {
                    *side = rng.random_range(1..=OMNI_DIE);
                }
            }
        }

        pub(super) fn card_id_of_guid(&self, guid: u32) -> Option<u32> {
            self.duel_data
                .card_list
                .iter()
                .find(|c| c.guid == guid)
                .map(|c| c.gcg_config_id)
        }

        pub(super) fn choose_ai_replacement(&self, alive: &[usize]) -> usize {
            let enemy = &self.player_chars[self.player_active_idx];
            *alive
                .iter()
                .max_by_key(|&&index| {
                    let character = &self.ai_chars[index];
                    let uses_dice = self
                        .ai_dice
                        .iter()
                        .filter(|&&die| die == OMNI_DIE || character.element_face == Some(die))
                        .count();
                    let can_attack = !self.ai_passed && !self.is_character_frozen(AI_CONTROLLER, character.guid);
                    let immediate = character
                        .skills
                        .iter()
                        .filter_map(|&id| {
                            let skill = self.operation_skill(id)?;
                            let costs = self.compute_discounted_costs_full(
                                AI_CONTROLLER,
                                Some(character.guid),
                                None,
                                None,
                                Some(id),
                                &skill.costs,
                                Self::skill_cost_scopes(skill, false),
                            );
                            (can_attack
                                && !skill.costs.is_empty()
                                && dice_payment(&costs, &self.ai_dice, character.energy).is_some())
                            .then(|| {
                                let reaction = self
                                    .resolve_skill_element(AI_CONTROLLER, character.guid, skill)
                                    .is_some_and(|el| {
                                        self.can_element_react_with_auras(el, enemy.elemental_aura.iter().copied())
                                    });
                                (skill.damage.min(enemy.hp) + u32::from(reaction)) as i32
                            })
                        })
                        .max()
                        .unwrap_or(0);
                    let enemy_can_react = enemy.element_face.is_some_and(|el| {
                        self.can_element_react_with_auras(el as u32, character.elemental_aura.iter().copied())
                    });
                    3 * character.hp as i32 + 2 * character.energy as i32 + 3 * immediate + uses_dice as i32
                        - 3 * i32::from(enemy_can_react)
                })
                .unwrap()
        }

        fn can_element_react_with_auras(&self, elem: u32, auras: impl IntoIterator<Item = u32>) -> bool {
            let Some(rules) = self.elemental_rules.as_ref() else {
                return false;
            };
            auras.into_iter().any(|aura| {
                rules
                    .reactions
                    .iter()
                    .any(|r| r.elements == [aura, elem] || r.elements == [elem, aura])
            })
        }

        pub(super) fn perform_ai_turn_smart(&mut self, followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>) {
            if self.finished || self.ai_passed || self.pending_die_switch {
                return;
            }
            if self.ai_learning.opening_char_id == 0 {
                self.ai_learning.opening_char_id = self.ai_chars[self.ai_active_idx].card_id;
            }
            let brain = self.ai_brain_snapshot();
            let operation_budget = self.ai_search_budget.take();
            let has_operation_budget = operation_budget.is_some();
            let mut budget = operation_budget.unwrap_or_else(search::Budget::for_turn);
            let mut extra_actions = 0;
            while !self.finished && !self.pending_die_switch && self.pending_discover.is_none() && !self.ai_passed
            {
                self.ai_grant_extra_action = false;
                if !self.try_fire_prepared_skill(AI_CONTROLLER, followup) {
                    self.execute_ai_plan(&brain, followup, &mut budget);
                }
                if !std::mem::take(&mut self.ai_grant_extra_action) {
                    break;
                }
                if self.pending_die_switch && !self.player_passed {
                    self.ai_resume_after_defeat_switch = true;
                    break;
                }
                extra_actions += 1;
                if extra_actions >= TURN_WIDTH.len() {
                    self.execute_ai_pass(followup);
                    break;
                }
            }
            self.ai_search_budget = has_operation_budget.then_some(budget);
        }

        fn execute_ai_plan(
            &mut self,
            brain: &GcgAiBrain,
            followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>,
            budget: &mut search::Budget,
        ) {
            let mut fast_left = FAST_ACTION_LIMIT;
            let mut beam_plan = Vec::new().into_iter();
            loop {
                let mut before_msgs = Vec::new();
                self.fire_before_action_triggers(AI_CONTROLLER, &mut before_msgs);
                if !before_msgs.is_empty() {
                    followup.push((GCG_ACTION_SEND_MESSAGE, before_msgs));
                }
                if self.finished || self.pending_die_switch || self.pending_discover.is_some() {
                    return;
                }
                let action = match self.ai_search_mode {
                    GcgAiSearchMode::Hybrid => self.hybrid_live_action(brain, fast_left, budget),
                    GcgAiSearchMode::Beam => {
                        let available = beam_plan.next().filter(|action| {
                            (fast_left > 0 && self.enumerate_fast_actions(AI_CONTROLLER).contains(action))
                                || self.enumerate_combat_actions(AI_CONTROLLER).contains(action)
                        });
                        if let Some(action) = available {
                            action
                        } else {
                            beam_plan = self.plan_best_ai_turn(brain, fast_left, budget).into_iter();
                            beam_plan.next().unwrap_or(DuelAction::Pass)
                        }
                    }
                };
                let features = self.extract_board_features(false);
                let fast = self.is_fast_action(AI_CONTROLLER, &action);
                let trajectory = Arc::make_mut(&mut self.ai_learning.trajectory);
                trajectory.step_features.push(features);
                trajectory.decisions.push(TrainingDecision {
                    round: self.round,
                    action: action.clone(),
                });
                match &action {
                    DuelAction::PlayCard { card_id, .. } => trajectory.cards_played.push(*card_id),
                    DuelAction::Attack { skill_id, .. } => trajectory.skills_used.push(*skill_id),
                    _ => {}
                }
                let hand_before = self.opponent_hand.len();
                let random_before = self.random_effect_calls;
                self.apply_search_action(AI_CONTROLLER, &action, followup);
                if !fast || self.finished || self.pending_die_switch || self.pending_discover.is_some() {
                    return;
                }
                fast_left -= 1;
                let expected_hand = hand_before.saturating_sub(usize::from(matches!(
                    action,
                    DuelAction::PlayCard { .. } | DuelAction::Tune { .. }
                )));
                if self.random_effect_calls != random_before || self.opponent_hand.len() != expected_hand {
                    beam_plan = Vec::new().into_iter();
                }
            }
        }

        fn is_fast_action(&self, controller: u32, action: &DuelAction) -> bool {
            !action.ends_turn() || matches!(action, DuelAction::Switch { .. }) && self.has_fast_switch(controller)
        }

        fn plan_best_ai_turn(
            &self,
            brain: &GcgAiBrain,
            fast_limit: usize,
            budget: &mut search::Budget,
        ) -> Vec<DuelAction> {
            self.plan_best_beam_turn(AI_CONTROLLER, brain, fast_limit, budget)
        }

        fn plan_best_beam_turn(
            &self,
            controller: u32,
            brain: &GcgAiBrain,
            fast_limit: usize,
            budget: &mut search::Budget,
        ) -> Vec<DuelAction> {
            if budget.exhausted() {
                return vec![
                    self.enumerate_combat_actions(controller)
                        .into_iter()
                        .next()
                        .unwrap_or(DuelAction::Pass),
                ];
            }
            let mut root = self.clone();
            root.prepare_beam_observation(controller);
            let depth = TURN_WIDTH.len();
            let opponent = Self::opponent_of(controller);
            let opponent_passed = if opponent == PLAYER_CONTROLLER {
                root.player_passed
            } else {
                root.ai_passed
            };
            let alternate =
                (!opponent_passed && root.dice_of(opponent).iter().any(|&die| die != SPENT_DIE)).then(|| {
                    let mut alternate = root.clone();
                    alternate.sample_reply_dice(opponent, false);
                    alternate
                });
            let candidates = root.search_turn_candidates(controller, brain, depth, fast_limit, Some(budget));
            let Some(first) = candidates.first() else {
                return vec![
                    self.enumerate_combat_actions(controller)
                        .into_iter()
                        .next()
                        .unwrap_or(DuelAction::Pass),
                ];
            };
            let mut best = &first.plan;
            let mut order: Vec<_> = (0..candidates.len()).collect();
            let mut alternate_replays: Vec<Option<BeamReplay>> =
                std::iter::repeat_with(|| None).take(candidates.len()).collect();
            for search_depth in 2..=depth {
                let mut results = Vec::with_capacity(order.len());
                let mut alpha = i32::MIN;
                for &index in &order {
                    if budget.exhausted() {
                        break;
                    }
                    let candidate = &candidates[index];
                    if let Some(alternate) = &alternate
                        && alternate_replays[index].is_none()
                    {
                        let Some(replay) = alternate.replay_beam_candidate(controller, &candidate.plan, budget)
                        else {
                            break;
                        };
                        alternate_replays[index] = Some(replay);
                    }
                    let score = Self::score_beam_candidate(
                        controller,
                        candidate,
                        alternate_replays[index].as_ref(),
                        brain,
                        search_depth,
                        alpha,
                        budget,
                    );
                    if budget.exhausted() {
                        break;
                    }
                    results.push((index, score));
                    alpha = alpha.max(score);
                }
                if results.len() != order.len() {
                    break;
                }
                results.sort_by_key(|&(_, score)| std::cmp::Reverse(score));
                order = results.into_iter().map(|(index, _)| index).collect();
                best = &candidates[order[0]].plan;
            }
            best.clone()
        }

        fn score_beam_candidate(
            controller: u32,
            candidate: &TurnCandidate,
            alternate: Option<&BeamReplay>,
            brain: &GcgAiBrain,
            depth: usize,
            alpha: i32,
            budget: &mut search::Budget,
        ) -> i32 {
            let orient = if controller == AI_CONTROLLER { 1 } else { -1 };
            let search_primary = |cutoff: i32, budget: &mut search::Budget| {
                let (lower, upper) = if orient == 1 {
                    (cutoff, i32::MAX)
                } else {
                    (i32::MIN, cutoff.saturating_neg())
                };
                orient
                    * candidate
                        .state
                        .search_position(candidate.next, brain, depth - 1, lower, upper, budget)
            };
            let Some(alternate) = alternate else {
                return search_primary(alpha, budget);
            };
            let secondary = orient
                * if alternate.interrupted {
                    alternate.state.evaluate_ai_board(brain, false)
                } else {
                    alternate
                        .state
                        .search_position(alternate.next, brain, depth - 2, i32::MIN, i32::MAX, budget)
                };
            let primary_alpha = if alpha == i32::MIN {
                i32::MIN
            } else {
                (alpha - secondary).div_euclid(3)
            };
            let primary = search_primary(primary_alpha, budget);
            3 * primary + secondary
        }

        fn replay_beam_candidate(
            &self,
            controller: u32,
            plan: &[DuelAction],
            budget: &mut search::Budget,
        ) -> Option<BeamReplay> {
            let mut state = self.clone();
            let mut next = controller;
            let mut interrupted = false;
            for (index, action) in plan.iter().enumerate() {
                if !budget.consume() {
                    return None;
                }
                let fast = state.is_fast_action(controller, action);
                if index > 0 {
                    let actions = if fast {
                        state.enumerate_fast_actions(controller)
                    } else {
                        state.enumerate_combat_actions(controller)
                    };
                    if !actions.contains(action) {
                        interrupted = true;
                        break;
                    }
                }
                state.apply_search_action(controller, action, &mut Vec::new());
                if state.finished || state.pending_die_switch || state.pending_discover.is_some() {
                    break;
                }
                if !fast {
                    next = state.search_next_controller(controller);
                    break;
                }
                state.fire_before_action_triggers(controller, &mut Vec::new());
                if state.finished || state.pending_die_switch || state.pending_discover.is_some() {
                    break;
                }
            }
            Some(BeamReplay {
                state,
                next,
                interrupted,
            })
        }

        fn prepare_beam_observation(&mut self, observer: u32) {
            self.ai_learning.discard_training_history();
            let opponent = Self::opponent_of(observer);
            let (hidden_hand, hidden_pile, known_pile) = if observer == AI_CONTROLLER {
                (
                    &mut self.player_hand,
                    &mut self.player_draw_pile,
                    &mut self.opponent_draw_pile,
                )
            } else {
                (
                    &mut self.opponent_hand,
                    &mut self.opponent_draw_pile,
                    &mut self.player_draw_pile,
                )
            };
            hidden_hand.sort_unstable();
            hidden_pile.sort_unstable();
            let hidden: BTreeSet<_> = hidden_hand.iter().chain(hidden_pile.iter()).copied().collect();
            for card in &mut Arc::make_mut(&mut self.duel_data).card_list {
                if hidden.contains(&card.guid) {
                    self.hand_cost_discounts.remove(&card.guid);
                    self.hand_cost_increases.remove(&card.guid);
                    *card = ef::GcgCard {
                        guid: card.guid,
                        controller_id: opponent,
                        ..Default::default()
                    };
                }
            }
            if observer == AI_CONTROLLER {
                self.player_initial_deck.clear();
                self.player_discarded_cards.clear();
            } else {
                self.ai_initial_deck.clear();
                self.ai_discarded_cards.clear();
            }
            for effect in &mut self.active_effects {
                if effect.controller_id == opponent {
                    effect.saved_dice.clear();
                }
            }
            self.effect_rng =
                rand::SeedableRng::seed_from_u64(u64::from(self.game_uid) ^ (u64::from(self.round) << 32));
            known_pile.sort_unstable();
            known_pile.shuffle(&mut self.effect_rng);

            self.sample_reply_dice(opponent, true);
        }

        fn sample_reply_dice(&mut self, controller: u32, strong: bool) {
            let mut rng = self.effect_rng.clone();
            let face = self.chars_of(controller)[self.active_idx_of(controller)].element_face;
            let count = self.dice_of(controller).iter().filter(|&&d| d != SPENT_DIE).count();
            let matching = if strong { count.div_ceil(2) } else { count.div_ceil(3) };
            let dice = if controller == PLAYER_CONTROLLER {
                &mut self.player_dice
            } else {
                &mut self.ai_dice
            };
            *dice = (0..count)
                .map(|index| match (index, face) {
                    (0, _) if count >= 3 => OMNI_DIE,
                    (i, Some(element)) if i < matching => element,
                    _ => rng.random_range(1..=OMNI_DIE),
                })
                .collect();
        }

        fn search_position(
            &self,
            controller: u32,
            brain: &GcgAiBrain,
            depth: usize,
            mut alpha: i32,
            mut beta: i32,
            budget: &mut search::Budget,
        ) -> i32 {
            if self.finished {
                return if self.player_won {
                    -WON_SCORE - depth as i32
                } else {
                    WON_SCORE + depth as i32
                };
            }
            if budget.exhausted() {
                return self.evaluate_ai_board(brain, false);
            }
            if self.pending_discover.is_some() {
                return self.evaluate_ai_board(brain, false);
            }
            if self.pending_die_switch {
                let mut worst = i32::MAX;
                for (index, _) in self.player_chars.iter().enumerate().filter(|(_, c)| c.hp > 0) {
                    if !budget.consume() {
                        break;
                    }
                    let mut state = self.clone();
                    state.resolve_player_defeat_switch(index, &mut Vec::new());
                    worst = worst.min(state.search_position(controller, brain, depth, alpha, beta, budget));
                    beta = beta.min(worst);
                    if beta <= alpha || self.player_passed {
                        break;
                    }
                }
                return if worst == i32::MAX {
                    self.evaluate_ai_board(brain, false)
                } else {
                    worst
                };
            }
            if self.player_passed && self.ai_passed {
                budget.consume();
                let mut state = self.clone();
                state.resolve_gcg_end_phase(&mut Vec::new());
                return if state.finished {
                    if state.player_won { -WON_SCORE } else { WON_SCORE }
                } else {
                    state.evaluate_ai_board(brain, true)
                };
            }

            let mut turn = self.clone();
            if depth == 0 && turn.has_prepared_action(controller) {
                return turn.evaluate_ai_board(brain, false);
            }
            turn.grant_extra_action = false;
            turn.ai_grant_extra_action = false;
            let mut messages = Vec::new();
            if turn.try_fire_prepared_skill(controller, &mut messages) {
                budget.consume();
                let next = turn.search_next_controller(controller);
                return turn.search_position(next, brain, depth - 1, alpha, beta, budget);
            }
            turn.fire_before_action_triggers(controller, &mut Vec::new());
            if depth == 0 || turn.finished || turn.pending_discover.is_some() {
                return turn.evaluate_ai_board(brain, false);
            }
            if turn.pending_die_switch {
                return turn.search_position(controller, brain, depth - 1, alpha, beta, budget);
            }

            let maximize = controller == AI_CONTROLLER;
            let mut best = if maximize { i32::MIN } else { i32::MAX };
            for candidate in turn.search_turn_candidates(controller, brain, depth, FAST_ACTION_LIMIT, Some(budget))
            {
                let value = candidate
                    .state
                    .search_position(candidate.next, brain, depth - 1, alpha, beta, budget);
                if maximize {
                    best = best.max(value);
                    alpha = alpha.max(best);
                } else {
                    best = best.min(value);
                    beta = beta.min(best);
                }
                if beta <= alpha {
                    break;
                }
            }
            if best == i32::MIN || best == i32::MAX {
                self.evaluate_ai_board(brain, false)
            } else {
                best
            }
        }

        fn search_next_controller(&mut self, controller: u32) -> u32 {
            let other = Self::opponent_of(controller);
            let (passed, other_passed) = if controller == AI_CONTROLLER {
                (self.ai_passed, self.player_passed)
            } else {
                (self.player_passed, self.ai_passed)
            };
            let extra_action = if controller == PLAYER_CONTROLLER {
                std::mem::take(&mut self.grant_extra_action)
            } else {
                std::mem::take(&mut self.ai_grant_extra_action)
            };
            if !passed && (extra_action || other_passed) {
                return controller;
            }
            other
        }

        fn search_turn_candidates(
            &self,
            controller: u32,
            brain: &GcgAiBrain,
            depth: usize,
            fast_limit: usize,
            mut budget: Option<&mut search::Budget>,
        ) -> Vec<TurnCandidate> {
            let orient = if controller == AI_CONTROLLER { 1 } else { -1 };
            let mut beam = vec![(self.clone(), Vec::<DuelAction>::new())];
            let mut terminal = Vec::new();
            'search: for fast_depth in 0..=fast_limit {
                let mut extensions = Vec::new();
                for (state, prefix) in beam {
                    if state.finished || state.pending_die_switch || state.pending_discover.is_some() {
                        let priority = orient * state.evaluate_ai_board(brain, false);
                        let next = Self::opponent_of(controller);
                        terminal.push(TurnCandidate {
                            state,
                            plan: prefix,
                            next,
                            priority,
                        });
                        continue;
                    }
                    for action in state.enumerate_combat_actions(controller) {
                        if budget.as_deref_mut().is_some_and(|budget| !budget.consume()) {
                            break 'search;
                        }
                        let mut after = state.clone();
                        after.apply_search_action(controller, &action, &mut Vec::new());
                        let next = after.search_next_controller(controller);
                        let priority = orient * after.evaluate_ai_board(brain, false)
                            + after.learned_ordering_bonus(brain, controller, &action)
                            - prefix.len() as i32;
                        let mut plan = prefix.clone();
                        plan.push(action);
                        terminal.push(TurnCandidate {
                            state: after,
                            plan,
                            next,
                            priority,
                        });
                    }
                    if fast_depth == fast_limit {
                        continue;
                    }
                    for action in state.enumerate_fast_actions(controller) {
                        if budget.as_deref_mut().is_some_and(|budget| !budget.consume()) {
                            break 'search;
                        }
                        let mut after = state.clone();
                        after.apply_search_action(controller, &action, &mut Vec::new());
                        if !after.finished && !after.pending_die_switch && after.pending_discover.is_none() {
                            after.fire_before_action_triggers(controller, &mut Vec::new());
                        }
                        let priority = orient * after.evaluate_ai_board(brain, false)
                            + after.learned_ordering_bonus(brain, controller, &action);
                        let mut plan = prefix.clone();
                        plan.push(action);
                        extensions.push((priority, after, plan));
                    }
                }
                if extensions.is_empty() {
                    break;
                }
                extensions.sort_by_key(|(score, _, _)| std::cmp::Reverse(*score));
                beam = extensions
                    .into_iter()
                    .take(FAST_BEAM_WIDTH)
                    .map(|(_, state, plan)| (state, plan))
                    .collect();
            }

            terminal.sort_by_key(|candidate| std::cmp::Reverse(candidate.priority));
            let width = TURN_WIDTH[depth - 1];
            let mut selected = Vec::<TurnCandidate>::new();
            if let Some(index) = terminal
                .iter()
                .position(|candidate| matches!(candidate.plan.last(), Some(DuelAction::Pass)))
            {
                selected.push(terminal.remove(index));
            }
            if depth == TURN_WIDTH.len()
                && let Some(index) = terminal
                    .iter()
                    .position(|candidate| matches!(candidate.plan.last(), Some(DuelAction::Switch { .. })))
            {
                selected.push(terminal.remove(index));
            }
            let mut alternatives = Vec::new();
            for candidate in terminal {
                if selected.len() == width {
                    break;
                }
                if selected.iter().any(|seen| {
                    seen.plan
                        .last()
                        .zip(candidate.plan.last())
                        .is_some_and(|(a, b)| a.same_finisher(b))
                }) {
                    alternatives.push(candidate);
                } else {
                    selected.push(candidate);
                }
            }
            selected.extend(alternatives.into_iter().take(width - selected.len()));
            selected.sort_by_key(|candidate| std::cmp::Reverse(candidate.priority));
            selected
        }

        fn learned_ordering_bonus(&self, brain: &GcgAiBrain, controller: u32, action: &DuelAction) -> i32 {
            if controller != AI_CONTROLLER {
                return 0;
            }
            match action {
                DuelAction::PlayCard { card_id, .. } => {
                    brain.card_stats.get(card_id).map_or(0, LearnedCardStat::bonus_score)
                }
                DuelAction::Attack { skill_id, .. } => {
                    brain.skill_stats.get(skill_id).map_or(0, LearnedCardStat::bonus_score) / 2
                }
                _ => 0,
            }
        }

        fn apply_search_action(
            &mut self,
            controller: u32,
            action: &DuelAction,
            output: &mut Vec<(i32, Vec<ef::GCGMessage>)>,
        ) {
            match action {
                DuelAction::Pass if controller == AI_CONTROLLER => self.execute_ai_pass(output),
                DuelAction::Pass => self.mark_gcg_pass(controller, &mut Vec::new()),
                DuelAction::Tune { hand_guid, dice_idx } => {
                    let mut messages = Vec::new();
                    self.execute_gcg_tune(controller, *hand_guid, *dice_idx, &mut messages);
                    output.push((GCG_ACTION_REBOOT, messages));
                }
                DuelAction::PlayCard {
                    hand_guid,
                    card_id,
                    target_guids,
                    replace_guid,
                    payment,
                    ..
                } => {
                    self.execute_search_card(
                        controller,
                        *hand_guid,
                        *card_id,
                        target_guids,
                        *replace_guid,
                        payment.clone(),
                        output,
                    );
                }
                DuelAction::Switch { target_idx, payment } => {
                    let mut messages = Vec::new();
                    self.execute_gcg_switch(controller, *target_idx, payment.clone(), &mut messages);
                    output.push((GCG_ACTION_SELECT_ON_STAGE, messages));
                }
                DuelAction::Attack {
                    skill_id,
                    target_guids,
                    payment,
                    is_vehicle,
                } => {
                    self.execute_search_attack(
                        controller,
                        *skill_id,
                        target_guids,
                        payment.clone(),
                        *is_vehicle,
                        output,
                    );
                }
            }
        }

        fn enumerate_fast_actions(&self, controller: u32) -> Vec<DuelAction> {
            let mut actions = self.search_card_actions(controller, false);
            if self.has_fast_switch(controller) {
                actions.extend(self.switch_actions(controller));
            }
            self.append_tuning_actions(controller, &mut actions);
            actions
        }

        fn append_tuning_actions(&self, controller: u32, actions: &mut Vec<DuelAction>) {
            let active = &self.chars_of(controller)[self.active_idx_of(controller)];
            if let Some(element) = active.element_face
                && let Some(hand_guid) = self.hand_of(controller).iter().copied().min_by_key(|&guid| {
                    if controller == AI_CONTROLLER {
                        self.card_id_of_guid(guid)
                            .map_or(0, |id| self.score_ai_hand_card_retention(id))
                    } else {
                        0
                    }
                })
            {
                let mut faces = BTreeSet::new();
                for (index, &face) in self.dice_of(controller).iter().enumerate() {
                    if face != SPENT_DIE && face != OMNI_DIE && face != element && faces.insert(face) {
                        actions.push(DuelAction::Tune {
                            hand_guid,
                            dice_idx: index as u32,
                        });
                    }
                }
            }
        }

        fn enumerate_combat_actions(&self, controller: u32) -> Vec<DuelAction> {
            let mut actions = self.attack_actions(controller);
            actions.extend(self.search_card_actions(controller, true));
            if !self.has_fast_switch(controller) {
                actions.extend(self.switch_actions(controller));
            }
            actions.push(DuelAction::Pass);
            actions
        }

        fn enumerate_all_search_actions(&self, controller: u32) -> Vec<DuelAction> {
            let mut actions = self.attack_actions(controller);
            let mut fast_actions = Vec::new();
            self.visit_search_card_actions(controller, None, |action, combat| {
                if combat {
                    actions.push(action);
                } else {
                    fast_actions.push(action);
                }
            });
            if self.has_fast_switch(controller) {
                fast_actions.extend(self.switch_actions(controller));
            } else {
                actions.extend(self.switch_actions(controller));
            }
            actions.push(DuelAction::Pass);
            self.append_tuning_actions(controller, &mut fast_actions);
            actions.extend(fast_actions);
            actions
        }

        fn switch_actions(&self, controller: u32) -> Vec<DuelAction> {
            let cost = if controller == AI_CONTROLLER {
                self.ai_switch_cost()
            } else {
                self.switch_cost()
            };
            self.chars_of(controller)
                .iter()
                .enumerate()
                .filter(|&(index, c)| index != self.active_idx_of(controller) && c.hp > 0)
                .filter_map(|(target_idx, _)| {
                    let payment = self.order_search_dice(controller, target_idx).pay(&cost, 0)?;
                    Some(DuelAction::Switch { target_idx, payment })
                })
                .collect()
        }

        fn attack_actions(&self, controller: u32) -> Vec<DuelAction> {
            let mut actions = Vec::new();
            let active = &self.chars_of(controller)[self.active_idx_of(controller)];
            if active.hp == 0 {
                return actions;
            }
            let frozen = self.is_character_frozen(controller, active.guid);
            let techniques: BTreeSet<_> = self
                .active_effects
                .iter()
                .filter(|effect| effect.controller_id == controller && effect.owner_char_guid == Some(active.guid))
                .flat_map(|effect| effect.skills.iter().copied())
                .filter(|&id| self.operation_skill(id).is_some_and(|skill| skill.skill_tag == "V"))
                .collect();
            let skills = active
                .skills
                .iter()
                .copied()
                .filter(|_| !frozen)
                .map(|id| (id, false))
                .chain(techniques.into_iter().map(|id| (id, true)));
            let mut dice = None;
            for (skill_id, is_vehicle) in skills {
                let Some(skill) = self.operation_skill(skill_id).filter(|skill| !skill.costs.is_empty()) else {
                    continue;
                };
                let cost = self.compute_discounted_costs_full(
                    controller,
                    Some(active.guid),
                    None,
                    None,
                    Some(skill_id),
                    &skill.costs,
                    Self::skill_cost_scopes(skill, is_vehicle),
                );
                let dice =
                    dice.get_or_insert_with(|| self.order_search_dice(controller, self.active_idx_of(controller)));
                let Some(payment) = dice.pay(&cost, active.energy) else {
                    continue;
                };
                for target_guids in self.search_target_sets(controller, 0, &skill.choose_targets) {
                    actions.push(DuelAction::Attack {
                        skill_id,
                        target_guids,
                        payment: payment.clone(),
                        is_vehicle,
                    });
                }
            }
            actions
        }

        fn order_search_dice(&self, controller: u32, active_index: usize) -> SearchDice {
            let dice = self.dice_of(controller);
            let team = self.chars_of(controller);
            let mut order: Vec<_> = (0..dice.len()).collect();
            order.sort_by_key(|&i| {
                let face = Some(dice[i]);
                (
                    dice[i] == OMNI_DIE,
                    team[active_index].element_face == face,
                    team.iter().any(|c| c.hp > 0 && c.element_face == face),
                )
            });
            let faces = order.iter().map(|&i| dice[i]).collect();
            SearchDice { order, faces }
        }

        fn search_target_sets(&self, controller: u32, card_id: u32, rules: &[GcgChooseRule]) -> Vec<Vec<u32>> {
            let mut sets = vec![Vec::new()];
            for rule in rules {
                let camp = if rule.camp == "ENEMY" {
                    Self::opponent_of(controller)
                } else {
                    controller
                };
                let eligible = match rule.card_type.as_str() {
                    "GCG_CARD_SUMMON" | "GCG_CARD_ASSIST" => self
                        .active_effects
                        .iter()
                        .filter(|c| c.controller_id == camp)
                        .map(|c| c.guid)
                        .chain(self.player_summons.keys().copied())
                        .chain(self.player_supports.iter().copied())
                        .collect::<BTreeSet<_>>(),
                    _ => self.chars_of(camp).iter().map(|c| c.guid).collect(),
                };
                let eligible: Vec<_> = eligible
                    .into_iter()
                    .filter(|&guid| self.matches_choose_rule(controller, card_id, rule, guid))
                    .collect();
                sets = sets
                    .into_iter()
                    .flat_map(|prefix| {
                        eligible.iter().map(move |&guid| {
                            let mut targets = prefix.clone();
                            targets.push(guid);
                            targets
                        })
                    })
                    .collect();
            }
            sets
        }

        fn search_card_actions(&self, controller: u32, combat: bool) -> Vec<DuelAction> {
            let mut actions = Vec::new();
            self.visit_search_card_actions(controller, Some(combat), |action, _| actions.push(action));
            actions
        }

        fn visit_search_card_actions(
            &self,
            controller: u32,
            combat: Option<bool>,
            mut visit: impl FnMut(DuelAction, bool),
        ) {
            let mut seen = BTreeSet::new();
            let active_index = self.active_idx_of(controller);
            let mut dice = None;
            let team = self.chars_of(controller);
            let active = &team[active_index];
            let (supports, satiety) = if controller == AI_CONTROLLER {
                (&self.ai_supports, &self.ai_satiety)
            } else {
                (&self.player_supports, &self.player_satiety)
            };
            let empty_meta = GcgCardMeta::default();
            for &hand_guid in self.hand_of(controller) {
                let Some(id) = self.card_id_of_guid(hand_guid) else {
                    continue;
                };
                if !seen.insert((
                    id,
                    self.hand_cost_discounts.get(&hand_guid),
                    self.hand_cost_increases.get(&hand_guid),
                )) {
                    continue;
                }
                let Some(base) = self.action_card_costs.get(&id) else {
                    continue;
                };
                let meta = self.card_catalog.get(&id).unwrap_or(&empty_meta);
                let is_combat =
                    meta.combat_action || self.targeted_damage_events.get(&id).is_some_and(|e| e.combat_action);
                if combat.is_some_and(|combat| is_combat != combat) {
                    continue;
                }
                let playable = if controller == PLAYER_CONTROLLER {
                    self.has_card_play_handler(id)
                        && self.hand_card_conditions_met(id)
                        && !self.is_card_on_cooldown(controller, id)
                        && !(self.player_used_legend && meta.is_legend)
                } else {
                    self.can_play_catalog_card_for(controller, id)
                };
                if !playable {
                    continue;
                }
                let mut targets = self.search_target_sets(controller, id, &meta.choose_targets);
                let equipment = self.equipment_card_slots.get(&id);
                let healing_food = self.healing_food_target_kind(id);
                let revive = meta
                    .effects
                    .iter()
                    .any(|effect| matches!(effect, GcgSkillEffect::ReviveTarget { .. }));
                if meta.choose_targets.is_empty() {
                    if equipment.is_some()
                        || healing_food.is_some()
                        || (meta.is_food && controller == AI_CONTROLLER)
                    {
                        targets = team
                            .iter()
                            .filter(|c| {
                                (c.hp == 0) == revive
                                    && (meta.related_char_id == 0 || c.card_id == meta.related_char_id)
                                    && (!is_combat || meta.related_char_id == 0 || c.guid == active.guid)
                                    && (!meta.is_food || revive || !satiety.contains_key(&c.guid))
                                    && meta
                                        .tags
                                        .iter()
                                        .filter(|tag| tag.starts_with("GCG_TAG_WEAPON_"))
                                        .all(|tag| c.tags.contains(tag))
                            })
                            .map(|c| vec![c.guid])
                            .collect();
                    } else if self.targeted_damage_events.contains_key(&id) {
                        targets = self
                            .chars_of(Self::opponent_of(controller))
                            .iter()
                            .filter(|c| c.hp > 0)
                            .map(|c| vec![c.guid])
                            .collect();
                    }
                }
                let replacements = if self.support_card_ids.contains(&id) && supports.len() >= MAX_SUPPORTS {
                    supports.as_slice()
                } else {
                    &[0]
                };
                let scopes = self.card_cost_scopes(id);
                for target_guids in targets {
                    if let Some(has_status) = healing_food
                        && controller == PLAYER_CONTROLLER
                        && !target_guids.first().is_some_and(|&guid| {
                            team.iter()
                                .any(|c| c.guid == guid && self.can_eat_healing_food(c, has_status))
                        })
                    {
                        continue;
                    }
                    if controller == PLAYER_CONTROLLER
                        && !target_guids.is_empty()
                        && (self.summon_events.contains_key(&id)
                            || self.active_shield_cards.contains_key(&id)
                            || self.next_switch_effects.contains_key(&id))
                    {
                        continue;
                    }
                    let actor = self.card_cost_actor(controller, id, &target_guids);
                    let cost = self.compute_discounted_costs_full(
                        controller,
                        Some(actor.guid),
                        Some(hand_guid),
                        Some(id),
                        None,
                        base,
                        &scopes,
                    );
                    let dice = dice.get_or_insert_with(|| self.order_search_dice(controller, active_index));
                    let Some(payment) = dice.pay(&cost, actor.energy) else {
                        continue;
                    };
                    for &replace_guid in replacements {
                        visit(
                            DuelAction::PlayCard {
                                hand_guid,
                                card_id: id,
                                target_guids: target_guids.clone(),
                                replace_guid,
                                payment: payment.clone(),
                                is_combat,
                            },
                            is_combat,
                        );
                    }
                }
            }
        }

        fn card_cost_actor(&self, controller: u32, card_id: u32, targets: &[u32]) -> &GcgCharState {
            let team = self.chars_of(controller);
            let target = if self.equipment_card_slots.contains_key(&card_id) {
                targets.first().and_then(|guid| team.iter().find(|c| c.guid == *guid))
            } else {
                self.card_catalog
                    .get(&card_id)
                    .filter(|meta| meta.related_char_id != 0)
                    .and_then(|meta| team.iter().find(|c| c.card_id == meta.related_char_id && c.hp > 0))
            };
            target.unwrap_or(&team[self.active_idx_of(controller)])
        }

        fn ai_switch_cost(&self) -> BTreeMap<String, u32> {
            self.switch_cost_for(AI_CONTROLLER)
        }

        fn has_fast_switch(&self, controller: u32) -> bool {
            if controller == PLAYER_CONTROLLER
                && self.active_switch_effects.values().any(|(_, effect)| effect.fast)
            {
                return true;
            }
            let ch = &self.chars_of(controller)[self.active_idx_of(controller)];
            if ch.fast_switch_used < ch.fast_switch_limit {
                return true;
            }
            self.active_effects.iter().any(|ef| {
                ef.controller_id == controller
                    && ef.triggers.iter().enumerate().any(|(tr_idx, t)| {
                        t.timing == "on_before_switch"
                            && t.fast_switch
                            && !Self::trigger_round_limit_reached(ef.trigger_uses(tr_idx), t)
                    })
            })
        }

        fn execute_ai_pass(&mut self, followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>) {
            let mut msgs = vec![ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::Pass(ef::GCGMsgPass {
                    controller_id: AI_CONTROLLER,
                })),
            }];
            self.mark_gcg_pass(AI_CONTROLLER, &mut msgs);
            followup.push((GCG_ACTION_SEND_MESSAGE, msgs));
        }

        fn execute_search_attack(
            &mut self,
            controller: u32,
            skill_id: u32,
            targets: &[u32],
            payment: Vec<u32>,
            technique: bool,
            followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>,
        ) {
            let Some(skill) = self.operation_skill(skill_id).cloned() else {
                return;
            };
            let mut messages = Vec::new();
            self.execute_gcg_attack(controller, skill_id, &skill, targets, payment, technique, &mut messages);
            followup.push((
                if technique {
                    GCG_ACTION_USE_VEHICLE_SKILL
                } else {
                    GCG_ACTION_ATTACK
                },
                messages,
            ));
        }

        #[allow(clippy::too_many_arguments)]
        fn execute_search_card(
            &mut self,
            controller: u32,
            hand_guid: u32,
            card_id: u32,
            target_guids: &[u32],
            replace_guid: u32,
            payment: Vec<u32>,
            followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>,
        ) {
            if !self.hand_of(controller).contains(&hand_guid) {
                return;
            }
            let Some(meta) = self.card_catalog.get(&card_id).cloned().or_else(|| {
                (controller == PLAYER_CONTROLLER && self.has_card_play_handler(card_id)).then(GcgCardMeta::default)
            }) else {
                return;
            };
            let legacy_event = if controller == PLAYER_CONTROLLER {
                let Some(event) = self.player_legacy_event(card_id, target_guids) else {
                    return;
                };
                Some(event)
            } else {
                None
            };
            let base_costs = self.action_card_costs.get(&card_id).cloned().unwrap_or_default();
            let card_scopes = self.card_cost_scopes(card_id);
            let is_support = self.support_card_ids.contains(&card_id);
            let equip_slot = self.equipment_card_slots.get(&card_id).cloned();

            let mut msgs = Vec::new();
            if let Some(card_proto) = Arc::make_mut(&mut self.duel_data)
                .card_list
                .iter_mut()
                .find(|c| c.guid == hand_guid)
            {
                card_proto.is_show = true;
                if card_proto.skill_id_list.is_empty() {
                    card_proto.skill_id_list = meta.skills.clone();
                }
                msgs.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::CardUpdate(ef::GcgMsgCardUpdate {
                        card: Some(card_proto.clone()),
                    })),
                });
            }

            Self::spend_dice(self.dice_of_mut(controller), &payment);
            if !payment.is_empty() {
                msgs.push(Self::cost_dice_msg(controller, GCG_REASON_PLAY_CARD, payment));
            }
            self.hand_cost_discounts.remove(&hand_guid);
            self.hand_cost_increases.remove(&hand_guid);
            let active_guid = self.card_cost_actor(controller, card_id, target_guids).guid;
            self.consume_cost_discounts_full(
                controller,
                Some(active_guid),
                Some(card_id),
                None,
                &base_costs,
                &card_scopes,
                &mut msgs,
            );
            self.hand_of_mut(controller).retain(|&g| g != hand_guid);
            self.last_played_card_id = card_id;
            let initial = if controller == PLAYER_CONTROLLER {
                &self.player_initial_deck
            } else {
                &self.ai_initial_deck
            };
            let was_non_initial = !initial.contains(&card_id);
            self.last_played_was_non_initial = was_non_initial;
            self.last_played_card_base_cost = base_costs
                .iter()
                .filter(|(k, _)| k.starts_with("GCG_COST_DICE_"))
                .map(|(_, &v)| v)
                .sum();
            self.last_played_card_tags = meta.tags.clone();
            let (played, non_initial, legend) = if controller == PLAYER_CONTROLLER {
                (
                    &mut self.player_action_cards_played_this_round,
                    &mut self.player_non_initial_played_this_round,
                    &mut self.player_used_legend,
                )
            } else {
                (
                    &mut self.ai_action_cards_played_this_round,
                    &mut self.ai_non_initial_played_this_round,
                    &mut self.ai_used_legend,
                )
            };
            *played = played.saturating_add(1);
            if was_non_initial {
                *non_initial = non_initial.saturating_add(1);
            }

            if meta.is_legend {
                *legend = true;
                msgs.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::UseLegend(ef::GcgMsgUseLegend {
                        controller_id: controller,
                        is_use: true,
                        card_guid: hand_guid,
                    })),
                });
            }

            let pre_play_guids: HashSet<u32> = self.active_effects.iter().map(|c| c.guid).collect();
            let is_event_card = !is_support && equip_slot.is_none();
            let invalidated = is_event_card && self.try_invalidate_played_event(controller, &mut msgs);
            if invalidated || !is_support {
                msgs.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                        card_guid_list: vec![hand_guid],
                        controller_id: controller,
                        zone: GCG_ZONE_HAND,
                        reason: GCG_REASON_PLAY_CARD,
                    })),
                });
            }
            let has_legacy_event = legacy_event.as_ref().is_some_and(|event| !event.is_empty());
            if !invalidated
                && !is_support
                && let Some(event) = legacy_event
            {
                event.apply(self, card_id, hand_guid, &mut msgs);
            }
            if !invalidated && is_support {
                if replace_guid != 0 {
                    self.remove_active_effect_card(
                        replace_guid,
                        controller,
                        GCG_ZONE_ASSIST,
                        None,
                        GCG_REASON_PLAY_CARD,
                        &mut msgs,
                    );
                }
                msgs.push(Self::move_cards_msg(
                    controller,
                    GCG_ZONE_HAND,
                    GCG_ZONE_ASSIST,
                    GCG_REASON_PLAY_CARD,
                    vec![hand_guid],
                ));
                self.register_played_support_for(controller, hand_guid, card_id, GCG_REASON_PLAY_CARD, &mut msgs);
            } else if !invalidated && let Some(slot) = equip_slot {
                let owner_guid = target_guids
                    .first()
                    .copied()
                    .unwrap_or_else(|| self.chars_of(controller)[self.active_idx_of(controller)].guid);
                let equipment = if controller == PLAYER_CONTROLLER {
                    &mut self.player_equipment
                } else {
                    &mut self.ai_equipment
                };
                if let Some(prev) = equipment.insert((owner_guid, slot), hand_guid) {
                    self.active_effects.retain(|c| c.guid != prev);
                    msgs.push(ef::GCGMessage {
                        message: Some(ef::GCGMessagePayload::ModifyRemove(ef::GcgMsgModifyRemove {
                            controller_id: controller,
                            owner_card_guid: owner_guid,
                            card_guid_list: vec![prev],
                            reason: GCG_REASON_PLAY_CARD,
                        })),
                    });
                    self.fire_timed_triggers(
                        controller,
                        "on_equipment_discard",
                        Some(owner_guid),
                        None,
                        0,
                        &mut msgs,
                    );
                }
                msgs.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::ModifyAdd(ef::GcgMsgModifyAdd {
                        controller_id: controller,
                        owner_card_guid: owner_guid,
                        pos: 0,
                        card_guid_list: vec![hand_guid],
                        reason: GCG_REASON_PLAY_CARD,
                    })),
                });
                if let Some(trigger_skill_id) =
                    self.register_played_equipment_for(controller, hand_guid, owner_guid, card_id, &mut msgs)
                    && let Some(skill) = self.combat_skills.get(&trigger_skill_id).cloned()
                {
                    self.execute_full_combat_skill(
                        controller,
                        trigger_skill_id,
                        &skill,
                        &[],
                        false,
                        false,
                        true,
                        &mut msgs,
                    );
                }
            } else if !invalidated && !has_legacy_event {
                let event_skill = meta.skills.first().copied().unwrap_or(0);
                let target_guid = target_guids
                    .first()
                    .copied()
                    .unwrap_or_else(|| self.chars_of(controller)[self.active_idx_of(controller)].guid);
                if meta.is_food
                    && !meta
                        .effects
                        .iter()
                        .any(|e| matches!(e, GcgSkillEffect::ReviveTarget { .. }))
                {
                    let has_effect_heal = meta.effects.iter().any(|e| {
                        matches!(
                            e,
                            GcgSkillEffect::HealTarget { .. }
                                | GcgSkillEffect::HealActive { .. }
                                | GcgSkillEffect::HealSelf { .. }
                                | GcgSkillEffect::HealAllies { .. }
                                | GcgSkillEffect::HealMostInjured { .. }
                        )
                    });
                    if !has_effect_heal
                        && let Some(&heal) = self.direct_food_heals.get(&card_id)
                        && self.heal_character_respecting_bond(controller, target_guid, heal, &mut msgs)
                    {
                        self.fire_timed_triggers(
                            controller,
                            "on_after_heal",
                            Some(target_guid),
                            None,
                            0,
                            &mut msgs,
                        );
                    }
                    let satiety = if controller == PLAYER_CONTROLLER {
                        &self.player_satiety
                    } else {
                        &self.ai_satiety
                    };
                    if self.satiety_status_id != 0 && !satiety.contains_key(&target_guid) {
                        let sguid = self.create_effect_card(
                            controller,
                            self.satiety_status_id,
                            self.satiety_tokens.clone(),
                            Vec::new(),
                            &mut msgs,
                        );
                        msgs.push(ef::GCGMessage {
                            message: Some(ef::GCGMessagePayload::ModifyAdd(ef::GcgMsgModifyAdd {
                                controller_id: controller,
                                owner_card_guid: target_guid,
                                pos: 0,
                                card_guid_list: vec![sguid],
                                reason: GCG_REASON_PLAY_CARD,
                            })),
                        });
                        let satiety = if controller == PLAYER_CONTROLLER {
                            &mut self.player_satiety
                        } else {
                            &mut self.ai_satiety
                        };
                        satiety.insert(target_guid, sguid);
                    }
                }
                if !meta.effects.is_empty() {
                    self.execute_skill_effects(
                        controller,
                        hand_guid,
                        event_skill,
                        &meta.effects,
                        target_guids,
                        0,
                        &mut msgs,
                    );
                }
                let spawned_field_status = meta.effects.iter().any(|e| {
                    matches!(
                        e,
                        GcgSkillEffect::AddCombatStatus { .. }
                            | GcgSkillEffect::AddCharacterStatus { .. }
                            | GcgSkillEffect::Summon { .. }
                            | GcgSkillEffect::Discover { .. }
                    )
                });
                if !spawned_field_status && !meta.triggers.is_empty() {
                    if meta.is_food || !meta.choose_targets.is_empty() {
                        self.spawn_or_refresh_char_status(
                            controller,
                            target_guid,
                            card_id,
                            0,
                            GCG_REASON_PLAY_CARD,
                            &mut msgs,
                        );
                    } else {
                        self.spawn_or_refresh_combat_status(
                            controller,
                            card_id,
                            0,
                            0,
                            GCG_REASON_PLAY_CARD,
                            &mut msgs,
                        );
                    }
                }
            }
            if !self.finished {
                self.fire_timed_triggers_filtered(
                    controller,
                    "on_play_card",
                    None,
                    None,
                    Some(&pre_play_guids),
                    0,
                    &mut msgs,
                );
                self.fire_timed_triggers_filtered(
                    Self::opponent_of(controller),
                    "on_opponent_play_card",
                    None,
                    None,
                    Some(&pre_play_guids),
                    0,
                    &mut msgs,
                );
            }
            followup.push((GCG_ACTION_PLAY_CARD, msgs));
        }

        pub(super) fn extract_board_features(&self, just_passed: bool) -> [f32; AI_FEATURE_DIM] {
            self.board_features(just_passed, false)
        }

        fn board_features(&self, just_passed: bool, forecast: bool) -> [f32; AI_FEATURE_DIM] {
            let mut f = [0.0f32; AI_FEATURE_DIM];
            let player_unspent_dice = if self.player_passed {
                0
            } else {
                self.player_dice.iter().filter(|&&d| d != SPENT_DIE).count()
            } as f32;
            let ai_unspent_dice = if self.ai_passed {
                0
            } else {
                self.ai_dice.iter().filter(|&&d| d != SPENT_DIE).count()
            } as f32;
            let ai_alive_elements = self
                .ai_chars
                .iter()
                .filter(|c| c.hp > 0)
                .filter_map(|c| c.element_face.map(|face| face as u32));
            let player_alive_elements = self
                .player_chars
                .iter()
                .filter(|c| c.hp > 0)
                .filter_map(|c| c.element_face.map(|face| face as u32));

            let mut ai_alive = 0.0f32;
            let mut player_alive = 0.0f32;
            let mut ai_hp = 0.0f32;
            let mut player_hp = 0.0f32;
            let mut ai_energy_val = 0.0f32;
            let mut player_energy_val = 0.0f32;
            let mut aura_score = 0.0f32;
            let mut survival_score = 0.0f32;
            let mut control_score = 0.0f32;
            let mut enemy_burst_danger = 0.0f32;
            let mut combo_synergy = 0.0f32;

            let opp_agg = self.ai_learning.opponent_aggression();
            let defense_scale = 0.85 + opp_agg * 0.45;

            for (i, ch) in self.ai_chars.iter().enumerate() {
                if ch.hp == 0 {
                    continue;
                }
                ai_alive += 1.0;
                ai_hp += ch.hp as f32;
                ai_energy_val += ch.energy as f32;
                if ch.energy >= ch.max_energy && ch.max_energy > 0 {
                    ai_energy_val += 0.9;
                    if i == self.ai_active_idx && ai_unspent_dice >= 3.0 {
                        combo_synergy += 0.45;
                    }
                }
                if i == self.ai_active_idx {
                    if self.is_character_frozen(AI_CONTROLLER, ch.guid) {
                        control_score -= 0.45;
                    }
                    if ch.hp <= 3 && player_unspent_dice >= 3.0 {
                        survival_score -= 0.70 * defense_scale;
                    } else if ch.hp <= 5 && player_unspent_dice >= 4.0 {
                        survival_score -= 0.25 * defense_scale;
                    }
                    for &aura in &ch.elemental_aura {
                        let opp_can_react = self.can_element_react_with_auras(aura, player_alive_elements.clone());
                        aura_score -= if opp_can_react { 0.35 * defense_scale } else { 0.14 };
                    }
                }
            }

            for (i, ch) in self.player_chars.iter().enumerate() {
                if ch.hp == 0 {
                    continue;
                }
                player_alive += 1.0;
                player_hp += ch.hp as f32;
                player_energy_val += ch.energy as f32;
                if ch.energy >= ch.max_energy && ch.max_energy > 0 {
                    player_energy_val += 0.85;
                    if player_unspent_dice >= 3.0 {
                        enemy_burst_danger -= if i == self.player_active_idx {
                            0.70 * defense_scale
                        } else {
                            0.30 * defense_scale
                        };
                    }
                }
                if i == self.player_active_idx {
                    if self.is_character_frozen(PLAYER_CONTROLLER, ch.guid) {
                        control_score += 0.85;
                    }
                    if ch.hp <= 3 {
                        survival_score += 0.38;
                    }
                }
                for &aura in &ch.elemental_aura {
                    let ai_can_react = self.can_element_react_with_auras(aura, ai_alive_elements.clone());
                    aura_score += if ai_can_react { 0.42 } else { 0.15 };
                    if ai_can_react && i == self.player_active_idx {
                        if let Some(active_el) = self.ai_chars[self.ai_active_idx].element_face
                            && self
                                .can_element_react_with_auras(active_el as u32, ch.elemental_aura.iter().copied())
                        {
                            combo_synergy += 0.55;
                        } else if ai_unspent_dice >= 4.0 {
                            combo_synergy += 0.30;
                        }
                    }
                }
            }

            let round_ramp_mult = if self.round <= 1 {
                2.4f32
            } else if self.round == 2 {
                1.6
            } else {
                0.9
            };
            let mut summon_val = 0.0f32;
            let mut support_val = 0.0f32;
            let mut status_val = 0.0f32;

            for ef in &self.active_effects {
                let sign = if ef.controller_id == AI_CONTROLLER {
                    1.0f32
                } else {
                    -1.0f32
                };
                let uses = ef.usages.max(1).min(4) as f32;
                let extra_tokens =
                    (ef.shield_points as f32) * 0.22 + (ef.stacks as f32) * 0.08 + (ef.nightsoul as f32) * 0.12;
                match ef.zone {
                    GCG_ZONE_SUMMON => {
                        let mut per_use = 0.20f32;
                        for tr in ef.triggers.iter() {
                            for act in &tr.actions {
                                per_use += Self::score_effect_magnitude(act) as f32 / 180.0;
                            }
                        }
                        summon_val += sign * (uses * per_use + extra_tokens);
                    }
                    GCG_ZONE_ASSIST => {
                        let mut sv = 0.16f32 * round_ramp_mult;
                        for tr in ef.triggers.iter() {
                            if tr.cost_reduction > 0 {
                                sv += (tr.cost_reduction as f32) * 0.16 * round_ramp_mult;
                            }
                            if tr.fast_switch {
                                sv += 0.25 * round_ramp_mult;
                            }
                            if !tr.roll_guarantee_elements.is_empty() {
                                sv += 0.18 * round_ramp_mult;
                            }
                            for act in &tr.actions {
                                sv += (Self::score_effect_magnitude(act) as f32 / 240.0) * round_ramp_mult;
                            }
                        }
                        support_val += sign * (sv + extra_tokens);
                    }
                    _ => {
                        let mut st = extra_tokens;
                        for tr in ef.triggers.iter() {
                            if tr.damage_delta > 0 {
                                st += (tr.damage_delta as f32) * 0.20 * uses.min(2.0);
                            } else if tr.damage_delta < 0 {
                                st += (-tr.damage_delta as f32) * 0.18 * uses.min(2.0);
                            }
                            if tr.double_damage {
                                st += 0.55;
                            }
                            if tr.cost_reduction > 0 {
                                st += (tr.cost_reduction as f32) * 0.20;
                            }
                            if tr.infusion_element.is_some() {
                                st += 0.24;
                            }
                            if tr.fast_switch {
                                st += 0.22;
                            }
                            if tr.immune_all_damage {
                                st += 0.50;
                            }
                            if tr.immune_control_and_force_switch {
                                st += 0.28;
                            }
                            if tr.cancel_next_event {
                                st += 0.30;
                            }
                            for act in &tr.actions {
                                st += Self::score_effect_magnitude(act) as f32 / 200.0;
                            }
                        }
                        status_val += sign * st;
                    }
                }
            }
            for (_, (_, sh)) in &self.player_active_shields {
                status_val -= (sh.points as f32) * 0.22;
            }
            for (_, sum) in &self.player_summons {
                summon_val -= (sum.usages as f32) * (sum.end_damage as f32 * 0.13 + 0.12);
            }

            for ps in &self.prepared_skills {
                let is_ai = self.ai_chars.iter().any(|c| c.guid == ps.char_guid && c.hp > 0);
                control_score += if is_ai { 0.45 } else { -0.45 };
            }

            let dice_value = |controller, passed| {
                if passed {
                    return 0.0;
                }
                let active = &self.chars_of(controller)[self.active_idx_of(controller)];
                self.dice_of(controller)
                    .iter()
                    .map(|&die| {
                        if die == SPENT_DIE {
                            0.0
                        } else if die == OMNI_DIE {
                            1.65
                        } else if active.element_face == Some(die) {
                            1.40
                        } else {
                            1.0
                        }
                    })
                    .sum::<f32>()
            };
            let opponent_dice = if forecast {
                dice_value(PLAYER_CONTROLLER, self.player_passed)
            } else {
                player_unspent_dice
            };
            let dice_score = (dice_value(AI_CONTROLLER, self.ai_passed) - opponent_dice) / ROUND_DICE_COUNT as f32;
            let hand_score = (self.opponent_hand.len() as f32 - self.player_hand.len() as f32) / 6.0;
            let initiative_score: f32 = if self.ai_passed || self.player_passed || just_passed {
                if self.round_first_controller == AI_CONTROLLER {
                    0.35
                } else {
                    -0.35
                }
            } else {
                0.0
            };

            f[0] = (ai_alive - player_alive) / 3.0;
            f[1] = (ai_hp - player_hp) / 30.0;
            f[2] = (ai_energy_val - player_energy_val) / 8.0;
            f[3] = aura_score.clamp(-2.5, 2.5);
            f[4] = summon_val.clamp(-3.0, 3.0);
            f[5] = support_val.clamp(-3.0, 3.0);
            f[6] = status_val.clamp(-3.0, 3.0);
            f[7] = survival_score.clamp(-2.5, 2.5);
            f[8] = control_score.clamp(-2.5, 2.5);
            f[9] = dice_score.clamp(-2.0, 2.0);
            f[10] = hand_score.clamp(-2.0, 2.0);
            f[11] = enemy_burst_danger.clamp(-2.0, 1.0);
            f[12] = combo_synergy.clamp(-2.0, 2.5);
            f[13] = initiative_score.clamp(-2.0, 2.0);
            f
        }

        fn evaluate_ai_board(&self, brain: &GcgAiBrain, just_passed: bool) -> i32 {
            if self.finished {
                return if self.player_won { -50_000 } else { 50_000 };
            }
            let features = self.board_features(just_passed, true);
            let raw: f32 = features
                .iter()
                .zip(brain.eval_weights.iter())
                .map(|(feat, w)| feat * w)
                .sum();
            raw as i32
        }

        fn score_effect_magnitude(act: &GcgSkillEffect) -> i32 {
            match act {
                GcgSkillEffect::DealDamage { amount, .. } => (*amount as i32) * 28,
                GcgSkillEffect::PiercingAll { amount } => (*amount as i32) * 45,
                GcgSkillEffect::PiercingStandby { amount } => (*amount as i32) * 32,
                GcgSkillEffect::PiercingActive { amount } => (*amount as i32) * 26,
                GcgSkillEffect::HealAllies { amount } => (*amount as i32) * 36,
                GcgSkillEffect::HealActive { amount }
                | GcgSkillEffect::HealSelf { amount }
                | GcgSkillEffect::HealMostInjured { amount }
                | GcgSkillEffect::HealTarget { amount } => (*amount as i32) * 24,
                GcgSkillEffect::DrawCards { count } | GcgSkillEffect::DrawFilteredCard { count, .. } => {
                    (*count as i32) * 24
                }
                GcgSkillEffect::CreateDice { count, element } => {
                    (*count as i32) * if *element == OMNI_DIE { 30 } else { 22 }
                }
                GcgSkillEffect::ConvertDice { count, .. } => (*count as i32) * 16,
                GcgSkillEffect::GainEnergy { amount, .. } => (*amount as i32) * 45,
                GcgSkillEffect::GrantShield { points, .. } => (*points as i32) * 30,
                GcgSkillEffect::Summon { .. } | GcgSkillEffect::SummonRandom { .. } => 65,
                GcgSkillEffect::AddCombatStatus { .. } | GcgSkillEffect::AddCharacterStatus { .. } => 35,
                GcgSkillEffect::CreateHandCard { .. }
                | GcgSkillEffect::CreateRandomHandCard { .. }
                | GcgSkillEffect::CopyFromOpponentDeck { .. } => 28,
                GcgSkillEffect::Discover { .. } => 45,
                GcgSkillEffect::GrantExtraAction => 110,
                GcgSkillEffect::PrepareSkill { .. } => 75,
                GcgSkillEffect::DrainEnemyEnergy { amount } => (*amount as i32) * 48,
                GcgSkillEffect::DestroyAllSummons => 55,
                GcgSkillEffect::AddUsage { amount, .. } => (*amount as i32) * 32,
                GcgSkillEffect::EquipModifyCard { .. } => 45,
                GcgSkillEffect::TransformCard { .. } => 55,
                GcgSkillEffect::ConsumeBondOfLife { .. } => 45,
                GcgSkillEffect::ConsumeStatusForBonus { .. } => 40,
                GcgSkillEffect::DiscardDeckTop { count, .. } => (*count as i32) * 18,
                GcgSkillEffect::DiscardSpecificHandCard { .. } => 20,
                GcgSkillEffect::ReturnHandToDeckBottom { count, .. } => (*count as i32) * 16,
                GcgSkillEffect::GainSpecialEnergy { amount, .. } => (*amount as i32) * 45,
                GcgSkillEffect::ConsumeAllEnergyForDamage { .. } => 140,
                _ => 15,
            }
        }

        fn score_ai_card_static(&self, card_id: u32, prefer_summon: bool) -> i32 {
            let Some(meta) = self.card_catalog.get(&card_id) else {
                return 0;
            };
            let mut s = if prefer_summon && meta.card_type == "summon" {
                40
            } else {
                0
            };
            for ef in &meta.effects {
                s += Self::score_effect_magnitude(ef);
            }
            for tr in &meta.triggers {
                s += tr.damage_delta.abs() * 25 + (tr.cost_reduction as i32) * 30 + (tr.shield_points as i32) * 25;
                if tr.fast_switch {
                    s += 35;
                }
                for act in &tr.actions {
                    s += Self::score_effect_magnitude(act);
                }
            }
            s
        }

        fn score_ai_hand_card_retention(&self, card_id: u32) -> i32 {
            let mut s = self.score_ai_card_static(card_id, false);
            if !self.can_play_catalog_card_for(AI_CONTROLLER, card_id) {
                s -= 120;
            }
            if let Some(costs) = self.action_card_costs.get(&card_id) {
                let total_c: u32 = costs
                    .iter()
                    .filter(|(k, _)| k.starts_with("GCG_COST_DICE_"))
                    .map(|(_, &v)| v)
                    .sum();
                s -= (total_c as i32) * 12;
            }
            s
        }
    }
}

use engine::*;

use crate::basic_features::OutboundPacket;
use astralia_protocol::canonical::{
    basic_features as bf, extended_features as ef,
    profile_resources::{
        GcgActiveShield, GcgCardMeta, GcgCombatSkill, GcgDamageFoodEffect, GcgDamageFoodKind, GcgDeckResources,
        GcgElementDamageBonus, GcgElementalRules, GcgEndPhaseFoodHeal, GcgHandCardUpgrade, GcgInitiative,
        GcgNextSwitchEffect, GcgPassiveSkill, GcgSkillEffect, GcgSummonEvent, GcgTargetedDamageEvent, GcgTokenIds,
    },
};
use rand::{
    Rng,
    seq::{IteratorRandom, SliceRandom},
};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

const GCG_PHASE_START: i32 = 1;
const GCG_PHASE_DRAW: i32 = 2;
const GCG_PHASE_ON_STAGE: i32 = 3;
const GCG_PHASE_DICE: i32 = 4;
const GCG_PHASE_MAIN: i32 = 5;
const GCG_PHASE_END: i32 = 6;
const GCG_PHASE_FIN: i32 = 8;
const GCG_PHASE_PRE_MAIN: i32 = 9;
const GCG_PHASE_REROLL: i32 = 10;
const GCG_PHASE_REDRAW: i32 = 11;
const GCG_ZONE_DECK: i32 = 1;
const GCG_ZONE_HAND: i32 = 2;
const GCG_ZONE_SUMMON: i32 = 5;
const GCG_ZONE_ASSIST: i32 = 7;
const GCG_ZONE_ON_STAGE: i32 = 8;
const INITIAL_HAND_SIZE: usize = 5;
const ROUND_DICE_COUNT: usize = 8;
const DICE_FACES: [&str; 8] = ["CRYO", "HYDRO", "PYRO", "ELECTRO", "GEO", "DENDRO", "ANEMO", "PAIMON"];
const OMNI_DIE: i32 = DICE_FACES.len() as i32;
const SPENT_DIE: i32 = 0;

const GCG_ACTION_NEXT_PHASE: i32 = 2;
const GCG_ACTION_DRAW: i32 = 3;
const GCG_ACTION_REDRAW: i32 = 4;
const GCG_ACTION_SELECT_ON_STAGE: i32 = 5;
const GCG_ACTION_ROLL: i32 = 6;
const GCG_ACTION_REROLL: i32 = 7;
const GCG_ACTION_ATTACK: i32 = 8;
const GCG_ACTION_PLAY_CARD: i32 = 9;
const GCG_ACTION_PASS: i32 = 10;
const GCG_ACTION_REBOOT: i32 = 11;
const GCG_ACTION_SURRENDER: i32 = 12;
const GCG_ACTION_GAME_OVER: i32 = 12;
const GCG_ACTION_NOTIFY_COST: i32 = 16;
const GCG_ACTION_SEND_MESSAGE: i32 = 22;

const GCG_REASON_DEFAULT: i32 = 0;
const GCG_REASON_EFFECT: i32 = 1;
const GCG_REASON_ATTACK: i32 = 4;
const GCG_REASON_REBOOT: i32 = 5;
const GCG_REASON_PLAY_CARD: i32 = 6;
const GCG_REASON_EFFECT_DAMAGE: i32 = 10;
const GCG_REASON_EFFECT_HEAL: i32 = 11;
const GCG_TOKEN_HP: u32 = 1;
const GCG_TOKEN_ENERGY: u32 = 4;
const GCG_REASON_INIT: i32 = 9;
const GCG_REASON_INIT_ONSTAGE: i32 = 13;
const GCG_REASON_DIE_ONSTAGE: i32 = 14;
const GCG_REASON_SWITCH: i32 = 15;
const GCG_REASON_FAST_SWITCH: i32 = 7;
const GCG_END_REASON_DEFAULT: i32 = 1;
pub(crate) const GCG_END_REASON_SURRENDER: i32 = 3;

const PLAYER_CONTROLLER: u32 = 1;
const AI_CONTROLLER: u32 = 2;
pub(crate) const WORLD_CHALLENGE: i32 = 3;

struct PlayerLegacyEvent {
    food: Option<usize>,
    shield: Option<GcgActiveShield>,
    summon: Option<GcgSummonEvent>,
    damage: Option<(usize, GcgTargetedDamageEvent)>,
    switch: Option<GcgNextSwitchEffect>,
}

enum PlayerDiscoverBoundary {
    Finished,
    Discover,
    AfterPass,
    Action { new_turn: bool, handover: bool },
}

impl PlayerLegacyEvent {
    fn is_empty(&self) -> bool {
        self.food.is_none()
            && self.shield.is_none()
            && self.summon.is_none()
            && self.damage.is_none()
            && self.switch.is_none()
    }

    fn apply(self, duel: &mut GcgDuelSession, card_id: u32, card_guid: u32, messages: &mut Vec<ef::GCGMessage>) {
        if let Some(index) = self.food {
            duel.apply_healing_food(index, card_id, messages);
        }
        if let Some(shield) = self.shield {
            duel.apply_active_shield(shield, messages);
        }
        if let Some(effect) = self.switch {
            duel.apply_next_switch_effect(effect, messages);
        }
        if let Some(summon) = self.summon {
            duel.play_summon(card_guid, summon, messages);
        }
        if let Some((target, effect)) = self.damage {
            duel.resolve_damage_effect(target, card_guid, effect, messages);
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub(crate) struct GcgCharState {
    fast_switch_limit: u32,
    fast_switch_used: u32,
    element_face: Option<i32>,
    elemental_aura: BTreeSet<u32>,
    pub guid: u32,
    pub card_id: u32,
    pub hp: u32,
    pub max_hp: u32,
    pub energy: u32,
    pub max_energy: u32,
    pub energy_token_id: u32,
    pub max_energy_token_id: u32,
    pub is_special_energy: bool,
    pub skills: Arc<[u32]>,
    pub tags: Arc<[String]>,
    pub passives: Arc<[u32]>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub(crate) struct GcgDuelSession {
    pub game_uid: u32,
    pub game_id: u32,
    pub level_type: i32,
    pub config_id: u32,
    pub business_type: i32,
    pub round: u32,
    pub server_seq: u32,
    action_trans_id: u32,
    pub phase: i32,
    pub player_chars: Vec<GcgCharState>,
    pub ai_chars: Vec<GcgCharState>,
    pub player_active_idx: usize,
    pub ai_active_idx: usize,
    pub player_hand: Vec<u32>,
    player_draw_pile: Vec<u32>,
    opponent_hand: Vec<u32>,
    opponent_draw_pile: Vec<u32>,
    round_draw_count: Option<usize>,
    separate_reroll_phase: bool,
    pub player_dice: Vec<i32>,
    ai_dice: Vec<i32>,
    round_first_controller: u32,
    player_passed: bool,
    round_end_effects_resolved: bool,
    effect_rng: rand::rngs::StdRng,
    random_effect_calls: u64,
    ai_passed: bool,
    combat_skills: Arc<HashMap<u32, GcgCombatSkill>>,
    elemental_rules: Option<Arc<GcgElementalRules>>,
    cost_type_ids: Arc<BTreeMap<String, u32>>,
    action_card_costs: Arc<BTreeMap<u32, BTreeMap<String, u32>>>,
    created_card_skills: Arc<BTreeMap<u32, Vec<u32>>>,
    support_card_ids: Arc<BTreeSet<u32>>,
    player_supports: Vec<u32>,
    equipment_card_slots: Arc<BTreeMap<u32, String>>,
    player_equipment: BTreeMap<(u32, String), u32>,
    direct_food_heals: Arc<BTreeMap<u32, u32>>,
    end_phase_food_heals: Arc<BTreeMap<u32, GcgEndPhaseFoodHeal>>,
    player_end_phase_heals: BTreeMap<(u32, u32), (u32, GcgEndPhaseFoodHeal)>,
    damage_food_effects: Arc<BTreeMap<u32, GcgDamageFoodEffect>>,
    player_damage_foods: BTreeMap<(u32, u32), (u32, GcgDamageFoodEffect)>,
    active_shield_cards: Arc<BTreeMap<u32, GcgActiveShield>>,
    player_active_shields: BTreeMap<u32, (u32, GcgActiveShield)>,
    summon_events: Arc<BTreeMap<u32, GcgSummonEvent>>,
    targeted_damage_events: Arc<BTreeMap<u32, GcgTargetedDamageEvent>>,
    next_switch_effects: Arc<BTreeMap<u32, GcgNextSwitchEffect>>,
    active_switch_effects: BTreeMap<u32, (u32, GcgNextSwitchEffect)>,
    element_damage_bonuses: BTreeMap<(u32, u32), (u32, GcgElementDamageBonus)>,
    player_summons: BTreeMap<u32, GcgSummonEvent>,
    satiety_status_id: u32,
    satiety_tokens: Vec<ef::GcgToken>,
    player_satiety: BTreeMap<u32, u32>,
    token_ids: GcgTokenIds,
    card_catalog: Arc<BTreeMap<u32, GcgCardMeta>>,
    collectible_cards: Arc<BTreeSet<u32>>,
    resource_fingerprint: Option<u64>,
    passive_skills: Arc<BTreeMap<u32, GcgPassiveSkill>>,
    active_effects: Vec<GcgActiveEffectCard>,
    prepared_skills: Vec<GcgPreparedSkill>,
    player_used_legend: bool,
    ai_used_legend: bool,
    grant_extra_action: bool,
    ai_grant_extra_action: bool,
    player_char_died_this_round: bool,
    ai_char_died_this_round: bool,
    pending_die_switch: bool,
    ai_resume_after_defeat_switch: bool,
    next_discover_id: u32,
    pending_discover: Option<GcgPendingDiscover>,
    hand_cost_discounts: HashMap<u32, u32>,
    hand_cost_increases: HashMap<u32, u32>,
    player_just_switched: bool,
    ai_just_switched: bool,
    player_discarded_cards: Vec<u32>,
    ai_discarded_cards: Vec<u32>,
    player_initial_deck: BTreeSet<u32>,
    ai_initial_deck: BTreeSet<u32>,
    player_action_cards_played_this_round: u32,
    ai_action_cards_played_this_round: u32,
    player_non_initial_played_this_round: u32,
    ai_non_initial_played_this_round: u32,
    last_played_card_id: u32,
    last_played_was_non_initial: bool,
    last_played_card_base_cost: u32,
    last_played_card_tags: Vec<String>,
    player_skills_used_this_round: BTreeSet<u32>,
    ai_skills_used_this_round: BTreeSet<u32>,
    ai_supports: Vec<u32>,
    ai_equipment: BTreeMap<(u32, String), u32>,
    ai_satiety: BTreeMap<u32, u32>,
    ai_learning: ai::GcgAiMatchTracker,
    ai_search_budget: Option<ai::GcgAiBudget>,
    ai_search_mode: ai::GcgAiSearchMode,

    next_card_guid: u32,
    pub finished: bool,
    loading: bool,
    pub player_won: bool,
    pub brief_data: ef::GCGGameBriefData,
    pub duel_data: Arc<ef::GcgDuel>,
    init_pack: Arc<ef::GCGMessagePackNotify>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GcgStartError {
    MissingDuelDefinition,
    MissingInitiative,
    EmptyCharacterLineup,
    UnknownWorldChallenge,
    WorldChallengeLevelMismatch,
    DuelSceneUnavailable,
}

pub(crate) fn challenge_level(
    resources: &GcgDeckResources,
    level_type: i32,
    level_id: u32,
    config_id: u32,
) -> Result<u32, GcgStartError> {
    if level_type != WORLD_CHALLENGE {
        return Ok(level_id);
    }
    let level = resources
        .world_challenge_levels
        .get(&config_id)
        .copied()
        .ok_or(GcgStartError::UnknownWorldChallenge)?;
    if level_id != 0 && level_id != level {
        return Err(GcgStartError::WorldChallengeLevelMismatch);
    }
    if !resources.invitation_duels.contains_key(&level) {
        return Err(GcgStartError::MissingDuelDefinition);
    }
    Ok(level)
}

fn business_type_for_level_type(level_type: i32) -> i32 {
    match level_type {
        1 => 5,
        2 => 8,
        WORLD_CHALLENGE => 6,
        4 => 7,
        5 => 4,
        6 => 9,
        7 => 10,
        8 => 11,
        9 => 12,
        10 => 13,
        11 => 14,
        12 => 16,
        13 => 17,
        _ => 4,
    }
}

fn roll_dice(rng: &mut impl Rng, count: usize, favored_element: Option<i32>) -> Vec<i32> {
    const BASE_WEIGHT: usize = 8;
    let base = DICE_FACES.len() * BASE_WEIGHT;
    let bonus = favored_element.filter(|face| (1..OMNI_DIE).contains(face));
    let slots = base + bonus.map_or(0, |_| 2);
    (0..count)
        .map(|_| match rng.random_range(0..slots) {
            index if index < base => (index / BASE_WEIGHT) as i32 + 1,
            index if index == base => bonus.unwrap_or(OMNI_DIE),
            _ => OMNI_DIE,
        })
        .collect()
}

fn elemental_dice_face(cost: &str) -> Option<i32> {
    dice_face(cost.strip_prefix("GCG_COST_DICE_")?)
}

fn dice_face(kind: &str) -> Option<i32> {
    DICE_FACES
        .iter()
        .position(|&face| face == kind)
        .map(|index| index as i32 + 1)
}

fn dice_payment(costs: &BTreeMap<String, u32>, dice: &[i32], energy: u32) -> Option<Vec<u32>> {
    let mut indices = Vec::new();
    let mut generic = 0;
    let mut same = 0;
    for (cost, &count) in costs {
        if cost == "GCG_COST_ENERGY"
            || cost == "GCG_COST_SPECIAL_ENERGY"
            || cost == "GCG_COST_SKIRK_SPECIAL_ENERGY"
        {
            if energy < count {
                return None;
            }
            continue;
        }
        if cost == "GCG_COST_LEGEND" {
            continue;
        }
        if cost == "GCG_COST_DICE_VOID" {
            generic = count;
            continue;
        }
        if cost == "GCG_COST_DICE_SAME" {
            same = count as usize;
            continue;
        }
        let face = elemental_dice_face(cost)?;
        for _ in 0..count {
            let next = dice
                .iter()
                .enumerate()
                .filter(|&(index, &side)| (side == face || side == OMNI_DIE) && !indices.contains(&(index as u32)))
                .min_by_key(|&(_, &side)| side != face)?
                .0;
            indices.push(next as u32);
        }
    }
    if same != 0 {
        let mut face_counts = [0usize; DICE_FACES.len() + 1];
        for (index, &face) in dice.iter().enumerate() {
            if (1..=OMNI_DIE).contains(&face) && !indices.contains(&(index as u32)) {
                face_counts[face as usize] += 1;
            }
        }
        let omni_count = face_counts[OMNI_DIE as usize];
        let matching_count = |face: i32| {
            if face == OMNI_DIE {
                omni_count
            } else {
                omni_count + face_counts[face as usize]
            }
        };
        let face = (1..=OMNI_DIE).max_by_key(|&face| matching_count(face))?;
        if matching_count(face) < same {
            return None;
        }
        let natural_available = if face == OMNI_DIE {
            0
        } else {
            face_counts[face as usize]
        };
        let natural = same.min(natural_available);
        let paid_before_same = indices.len();
        for (side, count) in [(face, natural), (OMNI_DIE, same - natural)] {
            let end = indices.len() + count;
            for (index, &die) in dice.iter().enumerate() {
                if indices.len() == end {
                    break;
                }
                if die == side && !indices[..paid_before_same].contains(&(index as u32)) {
                    indices.push(index as u32);
                }
            }
        }
    }
    for _ in 0..generic {
        let next = dice
            .iter()
            .enumerate()
            .filter(|&(index, &side)| side != SPENT_DIE && !indices.contains(&(index as u32)))
            .min_by_key(|&(_, &side)| side == OMNI_DIE)?
            .0;
        indices.push(next as u32);
    }
    indices.sort_unstable();
    Some(indices)
}

fn build_char_states(resources: &GcgDeckResources, card_ids: &[u32], base_guid: u32) -> Vec<GcgCharState> {
    card_ids
        .iter()
        .enumerate()
        .map(|(idx, &card_id)| {
            let stats = resources.character_stats.get(&card_id);
            let max_hp = stats.map_or(10, |s| if s.hp > 0 { s.hp } else { 10 });
            let max_energy = stats.map_or(2, |s| if s.max_energy > 0 { s.max_energy } else { 2 });
            let energy_token_id = stats.map_or(GCG_TOKEN_ENERGY, |s| {
                if s.energy_token_id != 0 {
                    s.energy_token_id
                } else {
                    GCG_TOKEN_ENERGY
                }
            });
            let max_energy_token_id = stats.map_or(5, |s| {
                if s.max_energy_token_id != 0 {
                    s.max_energy_token_id
                } else {
                    5
                }
            });
            let is_special_energy = stats.is_some_and(|s| s.is_special_energy);
            let skills = stats.map(|s| Arc::from(s.skills.as_slice())).unwrap_or_default();
            let tags = stats.map(|s| Arc::from(s.tags.as_slice())).unwrap_or_default();
            let passives = stats.map(|s| Arc::from(s.passives.as_slice())).unwrap_or_default();
            GcgCharState {
                fast_switch_limit: stats.map_or(0, |stats| stats.fast_switch_uses),
                fast_switch_used: 0,
                element_face: stats.and_then(|stats| dice_face(stats.element.as_deref()?)),
                elemental_aura: BTreeSet::new(),
                guid: base_guid + idx as u32,
                card_id,
                hp: max_hp,
                max_hp,
                energy: 0,
                max_energy,
                energy_token_id,
                max_energy_token_id,
                is_special_energy,
                skills,
                tags,
                passives,
            }
        })
        .collect()
}

impl GcgDuelSession {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn start(
        resources: &GcgDeckResources,
        game_uid: u32,
        level_type: i32,
        level_id: u32,
        config_id: u32,
        uid: u32,
        nick_name: &str,
        player_characters: &[u32],
        player_cards: &[u32],
    ) -> Result<(Self, Vec<OutboundPacket>), GcgStartError> {
        let duel = resources
            .invitation_duels
            .get(&level_id)
            .ok_or(GcgStartError::MissingDuelDefinition)?;
        let first_controller_id = match duel.initiative.ok_or(GcgStartError::MissingInitiative)? {
            GcgInitiative::SelfPlayer => PLAYER_CONTROLLER,
            GcgInitiative::Random => {
                if rand::rng().random() {
                    PLAYER_CONTROLLER
                } else {
                    AI_CONTROLLER
                }
            }
        };
        let p_chars = if player_characters.is_empty() {
            &resources.starter_characters
        } else {
            player_characters
        };
        if p_chars.is_empty() || duel.opponent_characters.is_empty() {
            return Err(GcgStartError::EmptyCharacterLineup);
        }
        let business_type = business_type_for_level_type(level_type);
        let player_chars = build_char_states(resources, p_chars, 100);
        let ai_chars = build_char_states(resources, &duel.opponent_characters, 200);
        let deck_source = if player_cards.is_empty() {
            &resources.starter_cards
        } else {
            player_cards
        };
        let elemental_rules = resources.elemental_rule_sets.get(&duel.rule_id).cloned().map(Arc::new);

        let player_dice = Vec::new();
        let combat_skills: HashMap<_, _> = resources
            .combat_skills
            .iter()
            .filter_map(|(&id, skill)| {
                if skill.effects.is_none()
                    && skill.upgrade_existing_hand_card.is_some()
                    && skill.hand_transform_token_id.is_none()
                {
                    return None;
                }
                let effects = skill.followup_effects();
                if let Some(_card_id) = effects
                    .iter()
                    .flat_map(GcgSkillEffect::referenced_hand_cards)
                    .find(|id| !resources.action_card_skills.contains_key(id))
                {
                    return None;
                }
                let mut skill = skill.clone();
                skill.effects = Some(effects.into_owned());
                Some((id, skill))
            })
            .collect();
        let created_card_skills = resources.action_card_skills.clone();
        let action_card_costs: BTreeMap<_, _> = if resources.card_catalog.is_empty() {
            deck_source
                .iter()
                .copied()
                .chain(created_card_skills.keys().copied())
                .filter_map(|id| resources.action_card_costs.get(&id).map(|costs| (id, costs.clone())))
                .collect()
        } else {
            resources.action_card_costs.clone()
        };

        let brief_data = ef::GCGGameBriefData {
            game_id: level_id,
            business_type,
            verify_code: 1,
            platform_type: 1,
            game_uid: game_uid.max(1),
            player_brief_list: vec![
                ef::GCGPlayerBriefData {
                    online_id: String::new(),
                    profile_picture: None,
                    psn_id: String::new(),
                    controller_id: PLAYER_CONTROLLER,
                    nick_name: nick_name.to_string(),
                    uid,
                    xbox_gamertag: String::new(),
                    card_id_list: p_chars.to_vec(),
                    card_face_map: HashMap::new(),
                },
                ef::GCGPlayerBriefData {
                    online_id: String::new(),
                    profile_picture: None,
                    psn_id: String::new(),
                    controller_id: AI_CONTROLLER,
                    nick_name: String::new(),
                    uid: 0,
                    xbox_gamertag: String::new(),
                    card_id_list: duel.opponent_characters.clone(),
                    card_face_map: HashMap::new(),
                },
            ],
        };

        let snapshot_sequence = 0;
        let initial_sequence = snapshot_sequence + 1;
        let redraw_transaction = initial_sequence;
        let draw_transaction = redraw_transaction + 1;

        let mut rng = rand::rng();
        let mut build_card_protos = |chars: &[GcgCharState],
                                     deck_cards: &[u32],
                                     controller: u32,
                                     deck_base_guid: u32|
         -> (Vec<ef::GcgCard>, Vec<u32>, Vec<u32>) {
            let mut cards = Vec::new();
            for ch in chars {
                cards.push(ef::GcgCard {
                    gcg_config_id: ch.card_id,
                    tag_list: resources
                        .character_stats
                        .get(&ch.card_id)
                        .and_then(|stats| stats.wire_element_tag)
                        .into_iter()
                        .collect(),
                    token_list: vec![
                        ef::GcgToken {
                            key: GCG_TOKEN_HP,
                            value: ch.hp,
                        },
                        ef::GcgToken {
                            key: 2,
                            value: ch.max_hp,
                        },
                        ef::GcgToken {
                            key: ch.energy_token_id,
                            value: ch.energy,
                        },
                        ef::GcgToken {
                            key: ch.max_energy_token_id,
                            value: ch.max_energy,
                        },
                    ],
                    face_type: 0,
                    skill_id_list: ch.skills.to_vec(),
                    controller_id: controller,
                    guid: ch.guid,
                    is_show: true,
                    id: ch.card_id,
                });
            }
            let mut deck_guids = Vec::with_capacity(deck_cards.len());
            for (idx, &card_id) in deck_cards.iter().enumerate() {
                let guid = deck_base_guid + idx as u32;
                deck_guids.push(guid);
                cards.push(ef::GcgCard {
                    gcg_config_id: card_id,
                    tag_list: Vec::new(),
                    token_list: Vec::new(),
                    face_type: 0,
                    skill_id_list: if controller == PLAYER_CONTROLLER {
                        resources.action_card_skills.get(&card_id).cloned().unwrap_or_default()
                    } else {
                        Vec::new()
                    },
                    controller_id: controller,
                    guid,
                    is_show: controller == PLAYER_CONTROLLER,
                    id: card_id,
                });
            }
            deck_guids.shuffle(&mut rng);
            let mut legend_guids = Vec::new();
            let mut normal_guids = Vec::new();
            for g in deck_guids {
                let is_leg = cards
                    .iter()
                    .find(|c| c.guid == g)
                    .and_then(|c| resources.card_catalog.get(&c.gcg_config_id))
                    .is_some_and(|m| m.is_legend);
                if is_leg {
                    legend_guids.push(g);
                } else {
                    normal_guids.push(g);
                }
            }
            legend_guids.extend(normal_guids);
            let mut deck_guids = legend_guids;
            let draw_pile = deck_guids.split_off(INITIAL_HAND_SIZE.min(deck_guids.len()));
            (cards, deck_guids, draw_pile)
        };

        let (p_card_protos, p_hand_guids, p_deck_guids) =
            build_card_protos(&player_chars, deck_source, PLAYER_CONTROLLER, 1000);
        let (ai_card_protos, ai_hand_guids, ai_deck_guids) =
            build_card_protos(&ai_chars, &duel.opponent_cards, AI_CONTROLLER, 2000);
        let mut all_cards = p_card_protos;
        all_cards.extend(ai_card_protos);
        let next_card_guid = all_cards.iter().map(|card| card.guid).max().unwrap_or_default() + 1;
        let mut draw_messages = vec![Self::move_cards_msg(
            PLAYER_CONTROLLER,
            GCG_ZONE_DECK,
            GCG_ZONE_HAND,
            GCG_REASON_INIT,
            p_hand_guids.clone(),
        )];
        if !ai_hand_guids.is_empty() {
            draw_messages.push(Self::move_cards_msg(
                AI_CONTROLLER,
                GCG_ZONE_DECK,
                GCG_ZONE_HAND,
                GCG_REASON_INIT,
                ai_hand_guids.clone(),
            ));
        }
        let init_pack = ef::GCGMessagePackNotify {
            server_seq: initial_sequence,
            msg_pack_list: vec![
                ef::GCGMessagePack {
                    action_type: GCG_ACTION_NEXT_PHASE,
                    action_trans_id: redraw_transaction,
                    controller_id: PLAYER_CONTROLLER,
                    msg_list: vec![Self::phase_change_msg(
                        GCG_PHASE_REDRAW,
                        GCG_PHASE_DRAW,
                        Some(PLAYER_CONTROLLER),
                    )],
                },
                ef::GCGMessagePack {
                    action_type: GCG_ACTION_DRAW,
                    action_trans_id: draw_transaction,
                    controller_id: first_controller_id,
                    msg_list: draw_messages,
                },
            ],
        };
        let build_field = |controller: u32, deck_card_num: usize| ef::GcgPlayerField {
            sub_gcg_zone: Some(ef::GcgZone { card_list: Vec::new() }),
            controller_id: controller,
            modify_zone_map: HashMap::new(),
            hand_zone: Some(ef::GcgZone { card_list: Vec::new() }),
            is_passed: false,
            dice_side_list: Vec::new(),
            main_gcg_zone: Some(ef::GcgZone { card_list: Vec::new() }),
            gcg_stage_id: 0,
            summon_zone: Some(ef::GcgZone { card_list: Vec::new() }),
            gcg_level: 0,
            gcg_data: Some(ef::GcgZone { card_list: Vec::new() }),
            gcg_config_id: 0,
            config_id: 0,
            deck_card_num: deck_card_num as u32,
            is_legend_used: false,
        };

        let duel_data = ef::GcgDuel {
            game_id: level_id,
            card_id_list: p_chars.iter().chain(duel.opponent_characters.iter()).copied().collect(),
            server_seq: snapshot_sequence,
            card_list: all_cards,
            controller_id: PLAYER_CONTROLLER,
            first_controller_id,
            cost_revise: Some(ef::GcgCostReviseInfo::default()),
            show_info_list: vec![
                ef::GcgControllerShowInfo {
                    xbox_gamertag: String::new(),
                    psn_id: String::new(),
                    controller_id: PLAYER_CONTROLLER,
                    nick_name: nick_name.to_string(),
                    online_id: String::new(),
                    profile_picture: None,
                },
                ef::GcgControllerShowInfo {
                    xbox_gamertag: String::new(),
                    psn_id: String::new(),
                    controller_id: AI_CONTROLLER,
                    nick_name: String::new(),
                    online_id: String::new(),
                    profile_picture: None,
                },
            ],
            round: 1,
            phase: Some(ef::GcgPhase {
                discover_detail: None,
                phase_type: GCG_PHASE_START,
                allow_controller_map: HashMap::new(),
            }),
            business_type,
            field_list: vec![
                build_field(PLAYER_CONTROLLER, deck_source.len()),
                build_field(AI_CONTROLLER, duel.opponent_cards.len()),
            ],
        };

        let session = Self {
            game_uid: game_uid.max(1),
            game_id: level_id,
            level_type,
            config_id,
            business_type,
            round: 1,
            server_seq: initial_sequence,
            phase: GCG_PHASE_REDRAW,
            action_trans_id: draw_transaction,
            player_active_idx: 0,
            ai_active_idx: 0,
            player_hand: p_hand_guids,
            player_draw_pile: p_deck_guids,
            opponent_hand: ai_hand_guids,
            opponent_draw_pile: ai_deck_guids,
            round_draw_count: duel.round_draw_count,
            separate_reroll_phase: duel.separate_reroll_phase,
            player_dice,
            ai_dice: Vec::new(),
            round_first_controller: first_controller_id,
            player_passed: false,
            round_end_effects_resolved: false,
            effect_rng: rand::SeedableRng::from_os_rng(),
            random_effect_calls: 0,
            ai_passed: false,
            combat_skills: Arc::new(combat_skills),
            created_card_skills: Arc::new(created_card_skills),
            elemental_rules,
            cost_type_ids: Arc::new(resources.cost_type_ids.clone()),
            support_card_ids: Arc::new(resources.support_card_ids.clone()),
            player_supports: Vec::new(),
            equipment_card_slots: Arc::new(resources.equipment_card_slots.clone()),
            player_equipment: BTreeMap::new(),
            direct_food_heals: Arc::new(resources.direct_food_heals.clone()),
            end_phase_food_heals: Arc::new(resources.end_phase_food_heals.clone()),
            player_end_phase_heals: BTreeMap::new(),
            damage_food_effects: Arc::new(resources.damage_food_effects.clone()),
            player_damage_foods: BTreeMap::new(),
            active_shield_cards: Arc::new(resources.active_shield_cards.clone()),
            player_active_shields: BTreeMap::new(),
            summon_events: Arc::new(resources.summon_events.clone()),
            targeted_damage_events: Arc::new(resources.targeted_damage_events.clone()),
            next_switch_effects: Arc::new(resources.next_switch_effects.clone()),
            active_switch_effects: BTreeMap::new(),
            element_damage_bonuses: BTreeMap::new(),
            player_summons: BTreeMap::new(),
            satiety_status_id: resources.satiety_status_id,
            satiety_tokens: resources
                .satiety_tokens
                .iter()
                .map(|(&key, &value)| ef::GcgToken { key, value })
                .collect(),
            player_satiety: BTreeMap::new(),
            token_ids: resources.token_ids.clone(),
            card_catalog: Arc::new(resources.card_catalog.clone()),
            collectible_cards: Arc::new(resources.collectible_ids.clone()),
            resource_fingerprint: resources.source_fingerprint,
            passive_skills: Arc::new(resources.passive_skills.clone()),
            active_effects: Vec::new(),
            prepared_skills: Vec::new(),
            player_used_legend: false,
            ai_used_legend: false,
            grant_extra_action: false,
            ai_grant_extra_action: false,
            player_char_died_this_round: false,
            ai_char_died_this_round: false,
            pending_die_switch: false,
            ai_resume_after_defeat_switch: false,
            next_discover_id: 0,
            pending_discover: None,
            hand_cost_discounts: HashMap::new(),
            hand_cost_increases: HashMap::new(),
            player_just_switched: false,
            ai_just_switched: false,
            player_discarded_cards: Vec::new(),
            ai_discarded_cards: Vec::new(),
            player_initial_deck: deck_source.iter().copied().collect(),
            ai_initial_deck: duel.opponent_cards.iter().copied().collect(),
            player_action_cards_played_this_round: 0,
            ai_action_cards_played_this_round: 0,
            player_non_initial_played_this_round: 0,
            ai_non_initial_played_this_round: 0,
            last_played_card_id: 0,
            last_played_was_non_initial: false,
            last_played_card_base_cost: 0,
            last_played_card_tags: Vec::new(),
            player_skills_used_this_round: BTreeSet::new(),
            ai_skills_used_this_round: BTreeSet::new(),
            ai_supports: Vec::new(),
            ai_equipment: BTreeMap::new(),
            ai_satiety: BTreeMap::new(),
            ai_learning: ai::GcgAiMatchTracker::default(),
            ai_search_budget: None,
            ai_search_mode: ai::GcgAiSearchMode::configured(),

            next_card_guid,
            action_card_costs: Arc::new(action_card_costs),
            player_chars,
            ai_chars,
            finished: false,
            loading: true,
            player_won: false,
            brief_data: brief_data.clone(),
            duel_data: Arc::new(duel_data),
            init_pack: Arc::new(init_pack),
        };

        let brief = ef::GCGGameBriefSyncNotify {
            gcg_game_flag: false,
            gcg_game_brief_data: Some(brief_data),
        };

        let packets = vec![OutboundPacket::encode(ef::GCG_GAME_BRIEF_SYNC_NOTIFY, &brief)];
        Ok((session, packets))
    }

    pub(crate) fn ask_duel_rsp(&self) -> OutboundPacket {
        OutboundPacket::encode(
            ef::GCG_REJECT_RSP,
            &ef::GcgRejectRsp {
                retcode: 0,
                duel: Some(ef::DuelInfo {
                    gcg_cost_revise_info: self.duel_data.cost_revise.clone(),
                    gcg_flag: false,
                    duel_flag: false,
                    duel: Some(self.duel_data.as_ref().clone()),
                }),
            },
        )
    }

    pub(crate) fn apply_player_faces(&mut self, faces: &BTreeMap<u32, u32>, resources: &GcgDeckResources) {
        let selected: HashMap<_, _> = faces
            .iter()
            .filter_map(|(&card_id, &face)| {
                resources
                    .card_faces
                    .get(&card_id)?
                    .contains(&face)
                    .then_some((card_id, face))
            })
            .collect();
        for card in &mut Arc::make_mut(&mut self.duel_data).card_list {
            if card.controller_id == PLAYER_CONTROLLER {
                card.face_type = selected.get(&card.gcg_config_id).copied().unwrap_or_default();
            }
        }
        if let Some(player) = self
            .brief_data
            .player_brief_list
            .iter_mut()
            .find(|player| player.controller_id == PLAYER_CONTROLLER)
        {
            player.card_face_map = player
                .card_id_list
                .iter()
                .filter_map(|id| selected.get(id).map(|&face| (*id, face)))
                .collect();
        }
    }

    pub(crate) fn is_loading(&self) -> bool {
        self.loading
    }

    fn operation_skill(&self, skill_id: u32) -> Option<&GcgCombatSkill> {
        self.combat_skills.get(&skill_id).filter(|skill| !skill.not_active)
    }

    pub(crate) fn init_finish_packets(&mut self) -> Vec<OutboundPacket> {
        let response = OutboundPacket::encode(ef::GCG_INIT_FINISH_RSP, &ef::GcgInitFinishRsp { retcode: 0 });
        if !std::mem::replace(&mut self.loading, false) {
            return vec![response];
        }
        vec![
            response,
            OutboundPacket::encode(ef::GCG_MESSAGE_PACK_NOTIFY, self.init_pack.as_ref()),
        ]
    }

    pub(crate) fn handle_operation(&mut self, req: &ef::GCGOperationReq) -> Vec<OutboundPacket> {
        self.ai_search_budget = Some(ai::GcgAiBudget::for_turn());
        if self.finished {
            return vec![OutboundPacket::encode(
                ef::GCG_OPERATION_RSP,
                &ef::GCGOperationRsp {
                    gcg_id: req.gcg_id,
                    retcode: 0,
                },
            )];
        }
        let mut out = vec![OutboundPacket::encode(
            ef::GCG_OPERATION_RSP,
            &ef::GCGOperationRsp {
                gcg_id: req.gcg_id,
                retcode: 0,
            },
        )];
        let op = req.op.as_ref().and_then(|o| o.op.as_ref());
        let mut messages = Vec::new();
        let mut followup = Vec::new();
        let action_type;

        match op {
            Some(ef::GCGOperationKind::OpRedraw(redraw)) if !self.loading && self.phase == GCG_PHASE_REDRAW => {
                action_type = GCG_ACTION_REDRAW;
                let returned: Vec<u32> = self
                    .player_hand
                    .iter()
                    .copied()
                    .filter(|card| redraw.card_list.contains(card))
                    .take(self.player_draw_pile.len())
                    .collect();
                if !returned.is_empty() {
                    let replacement: Vec<u32> = self.player_draw_pile.drain(..returned.len()).collect();
                    self.player_hand.retain(|card| !returned.contains(card));
                    self.player_hand.extend(replacement.iter().copied());
                    self.player_draw_pile.extend(returned.iter().copied());
                    self.player_draw_pile.shuffle(&mut self.effect_rng);
                    messages.push(Self::move_cards_msg(
                        PLAYER_CONTROLLER,
                        GCG_ZONE_HAND,
                        GCG_ZONE_DECK,
                        GCG_REASON_DEFAULT,
                        returned,
                    ));
                    messages.push(Self::move_cards_msg(
                        PLAYER_CONTROLLER,
                        GCG_ZONE_DECK,
                        GCG_ZONE_HAND,
                        GCG_REASON_DEFAULT,
                        replacement,
                    ));
                }
                messages.push(Self::update_player_input_msg(false));
                self.phase = GCG_PHASE_ON_STAGE;
                followup.push((
                    GCG_ACTION_SEND_MESSAGE,
                    vec![
                        Self::opening_field_update(
                            &self.duel_data.card_list,
                            PLAYER_CONTROLLER,
                            &self.player_chars,
                            &self.player_hand,
                            self.player_draw_pile.len(),
                        ),
                        Self::opening_field_update(
                            &self.duel_data.card_list,
                            AI_CONTROLLER,
                            &self.ai_chars,
                            &self.opponent_hand,
                            self.opponent_draw_pile.len(),
                        ),
                    ],
                ));
                followup.push((
                    GCG_ACTION_NEXT_PHASE,
                    vec![Self::phase_change_msg(
                        GCG_PHASE_ON_STAGE,
                        GCG_PHASE_ON_STAGE,
                        Some(PLAYER_CONTROLLER),
                    )],
                ));
            }
            Some(ef::GCGOperationKind::OpSelectOnStage(select)) if self.phase == GCG_PHASE_ON_STAGE => {
                action_type = GCG_ACTION_SELECT_ON_STAGE;
                let Some(idx) = self
                    .player_chars
                    .iter()
                    .position(|c| c.guid == select.card_guid && c.hp > 0)
                else {
                    return vec![OutboundPacket::encode(
                        ef::GCG_OPERATION_RSP,
                        &ef::GCGOperationRsp {
                            gcg_id: req.gcg_id,
                            retcode: -1,
                        },
                    )];
                };
                self.player_active_idx = idx;
                let chosen = self.player_chars[idx].guid;
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::SelectOnStage(ef::GCGMsgSelectOnStage {
                        reason: GCG_REASON_INIT_ONSTAGE,
                        controller_id: PLAYER_CONTROLLER,
                        card_guid: chosen,
                    })),
                });
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::SelectOnStage(ef::GCGMsgSelectOnStage {
                        reason: GCG_REASON_INIT_ONSTAGE,
                        controller_id: AI_CONTROLLER,
                        card_guid: self.ai_chars[self.ai_active_idx].guid,
                    })),
                });
                messages.push(Self::update_player_input_msg(false));
                self.run_battle_start_passives(&mut messages);
                self.begin_roll(&mut followup);
            }
            Some(ef::GCGOperationKind::OpSelectOnStage(select)) if self.phase == GCG_PHASE_DIE => {
                action_type = GCG_ACTION_SELECT_ON_STAGE;
                let Some(idx) = self
                    .player_chars
                    .iter()
                    .position(|c| c.guid == select.card_guid && c.hp > 0)
                else {
                    return vec![OutboundPacket::encode(
                        ef::GCG_OPERATION_RSP,
                        &ef::GCGOperationRsp {
                            gcg_id: req.gcg_id,
                            retcode: -1,
                        },
                    )];
                };
                self.resolve_player_defeat_switch(idx, &mut messages);
                messages.push(Self::update_player_input_msg(false));
                if std::mem::take(&mut self.ai_resume_after_defeat_switch) && !self.finished {
                    Self::queue_action_turn(AI_CONTROLLER, &mut followup);
                    self.perform_ai_turn(&mut followup);
                }
                if !self.finished {
                    if self.pending_die_switch {
                        followup.push((
                            GCG_ACTION_NEXT_PHASE,
                            vec![Self::phase_change_msg(
                                GCG_PHASE_DIE,
                                GCG_PHASE_DIE,
                                Some(PLAYER_CONTROLLER),
                            )],
                        ));
                    } else if !self.queue_discover_phase_if_pending(&mut followup) {
                        self.enable_player_turn(&mut followup, true, true);
                    }
                }
            }
            Some(ef::GCGOperationKind::OpReroll(reroll)) if self.phase == GCG_PHASE_REROLL => {
                action_type = GCG_ACTION_REROLL;
                let indices: Vec<u32> = (0..self.player_dice.len() as u32)
                    .filter(|index| reroll.dice_index_list.contains(index))
                    .collect();
                let element = self.player_chars[self.player_active_idx].element_face;
                let fresh = roll_dice(&mut self.effect_rng, indices.len(), element);
                for (&index, &side) in indices.iter().zip(&fresh) {
                    self.player_dice[index as usize] = side;
                }
                self.phase = GCG_PHASE_MAIN;
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::DiceReroll(ef::GCGMsgDiceReroll {
                        controller_id: PLAYER_CONTROLLER,
                        dice_side_list: self.player_dice.clone(),
                        select_dice_index_list: indices,
                    })),
                });
                messages.push(Self::update_player_input_msg(false));
                messages.push(Self::phase_change_msg(GCG_PHASE_PRE_MAIN, GCG_PHASE_PRE_MAIN, None));
                self.run_action_phase_start_hooks(&mut messages);
                if self.round_first_controller == AI_CONTROLLER {
                    Self::queue_action_turn(AI_CONTROLLER, &mut followup);
                    self.perform_ai_turn(&mut followup);
                }
                if !self.finished {
                    if self.pending_die_switch {
                        followup.push((
                            GCG_ACTION_NEXT_PHASE,
                            vec![Self::phase_change_msg(
                                GCG_PHASE_DIE,
                                GCG_PHASE_DIE,
                                Some(PLAYER_CONTROLLER),
                            )],
                        ));
                    } else {
                        self.enable_player_turn(&mut followup, true, true);
                    }
                }
            }
            Some(ef::GCGOperationKind::OpAttack(atk)) if self.phase == GCG_PHASE_MAIN => {
                action_type = GCG_ACTION_ATTACK;
                let Some(skill) = self.operation_skill(atk.skill_id).cloned() else {
                    return vec![OutboundPacket::encode(
                        ef::GCG_OPERATION_RSP,
                        &ef::GCGOperationRsp {
                            gcg_id: req.gcg_id,
                            retcode: -1,
                        },
                    )];
                };
                let attacker_guid = self.player_chars[self.player_active_idx].guid;
                if self.is_character_frozen(PLAYER_CONTROLLER, attacker_guid) {
                    return vec![OutboundPacket::encode(
                        ef::GCG_OPERATION_RSP,
                        &ef::GCGOperationRsp {
                            gcg_id: req.gcg_id,
                            retcode: -1,
                        },
                    )];
                }
                let skill_scopes = Self::skill_cost_scopes(&skill, false);
                let discounted = self.compute_discounted_costs_full(
                    PLAYER_CONTROLLER,
                    Some(attacker_guid),
                    None,
                    None,
                    Some(atk.skill_id),
                    &skill.costs,
                    skill_scopes,
                );
                let payment = {
                    let attacker = &self.player_chars[self.player_active_idx];
                    let targets = atk.target_card_guid_list.as_slice();
                    let valid_target = if skill.choose_targets.is_empty() {
                        !skill.targets_own_active || targets.is_empty() || targets == [attacker.guid]
                    } else {
                        self.validate_target_rules(PLAYER_CONTROLLER, 0, &skill.choose_targets, targets)
                    };
                    let ok = attacker.skills.contains(&atk.skill_id) && valid_target;
                    if !ok {
                        None
                    } else {
                        Self::validate_payment(
                            &discounted,
                            &self.player_dice,
                            attacker.energy,
                            &atk.cost_dice_index_list,
                        )
                        .or_else(|| {
                            Self::validate_payment(
                                &skill.costs,
                                &self.player_dice,
                                attacker.energy,
                                &atk.cost_dice_index_list,
                            )
                        })
                    }
                };
                let Some(payment) = payment else {
                    return vec![OutboundPacket::encode(
                        ef::GCG_OPERATION_RSP,
                        &ef::GCGOperationRsp {
                            gcg_id: req.gcg_id,
                            retcode: -1,
                        },
                    )];
                };
                self.ai_learning
                    .observe_player_attack(skill.skill_tag == "Q", skill.damage);
                self.execute_gcg_attack(
                    PLAYER_CONTROLLER,
                    atk.skill_id,
                    &skill,
                    &atk.target_card_guid_list,
                    payment,
                    false,
                    &mut messages,
                );
                if !self.finished {
                    let extra_act = std::mem::take(&mut self.grant_extra_action);
                    let handover = !self.ai_passed && !extra_act;
                    if let Some(ref mut disc) = self.pending_discover {
                        disc.new_turn_after = !extra_act;
                        messages.push(Self::update_player_input_msg(false));
                        self.queue_discover_phase_if_pending(&mut followup);
                    } else {
                        if handover {
                            messages.push(Self::update_player_input_msg(false));
                            Self::queue_action_turn(AI_CONTROLLER, &mut followup);
                            self.perform_ai_turn(&mut followup);
                        }
                        if !self.finished {
                            if self.pending_die_switch {
                                followup.push((
                                    GCG_ACTION_NEXT_PHASE,
                                    vec![Self::phase_change_msg(
                                        GCG_PHASE_DIE,
                                        GCG_PHASE_DIE,
                                        Some(PLAYER_CONTROLLER),
                                    )],
                                ));
                            } else {
                                self.enable_player_turn(&mut followup, handover, !extra_act);
                            }
                        }
                    }
                }
            }
            Some(ef::GCGOperationKind::OpVehicle(veh)) if self.phase == GCG_PHASE_MAIN => {
                action_type = GCG_ACTION_USE_VEHICLE_SKILL;
                let Some(skill) = self.operation_skill(veh.skill_id).cloned() else {
                    return vec![OutboundPacket::encode(
                        ef::GCG_OPERATION_RSP,
                        &ef::GCGOperationRsp {
                            gcg_id: req.gcg_id,
                            retcode: -1,
                        },
                    )];
                };
                let attacker_guid = self.player_chars[self.player_active_idx].guid;
                let has_veh = self.active_effects.iter().any(|c| {
                    c.controller_id == PLAYER_CONTROLLER
                        && c.owner_char_guid == Some(attacker_guid)
                        && c.skills.contains(&veh.skill_id)
                });
                let veh_discounted = self.compute_discounted_costs_full(
                    PLAYER_CONTROLLER,
                    Some(attacker_guid),
                    None,
                    None,
                    Some(veh.skill_id),
                    &skill.costs,
                    &["technique", "skill_any"],
                );
                let valid_target = skill.choose_targets.is_empty()
                    || self.validate_target_rules(
                        PLAYER_CONTROLLER,
                        0,
                        &skill.choose_targets,
                        &veh.target_card_guid_list,
                    );
                let payment = (has_veh && valid_target)
                    .then(|| {
                        Self::validate_payment(
                            &veh_discounted,
                            &self.player_dice,
                            self.player_chars[self.player_active_idx].energy,
                            &veh.cost_dice_index_list,
                        )
                        .or_else(|| {
                            Self::validate_payment(
                                &skill.costs,
                                &self.player_dice,
                                self.player_chars[self.player_active_idx].energy,
                                &veh.cost_dice_index_list,
                            )
                        })
                    })
                    .flatten();
                let Some(payment) = payment else {
                    return vec![OutboundPacket::encode(
                        ef::GCG_OPERATION_RSP,
                        &ef::GCGOperationRsp {
                            gcg_id: req.gcg_id,
                            retcode: -1,
                        },
                    )];
                };
                self.execute_gcg_attack(
                    PLAYER_CONTROLLER,
                    veh.skill_id,
                    &skill,
                    &veh.target_card_guid_list,
                    payment,
                    true,
                    &mut messages,
                );
                if !self.finished {
                    let extra_act = std::mem::take(&mut self.grant_extra_action);
                    let handover = !self.ai_passed && !extra_act;
                    if let Some(ref mut disc) = self.pending_discover {
                        disc.new_turn_after = !extra_act;
                        messages.push(Self::update_player_input_msg(false));
                        self.queue_discover_phase_if_pending(&mut followup);
                    } else {
                        if handover {
                            messages.push(Self::update_player_input_msg(false));
                            Self::queue_action_turn(AI_CONTROLLER, &mut followup);
                            self.perform_ai_turn(&mut followup);
                        }
                        if !self.finished {
                            if self.pending_die_switch {
                                followup.push((
                                    GCG_ACTION_NEXT_PHASE,
                                    vec![Self::phase_change_msg(
                                        GCG_PHASE_DIE,
                                        GCG_PHASE_DIE,
                                        Some(PLAYER_CONTROLLER),
                                    )],
                                ));
                            } else {
                                self.enable_player_turn(&mut followup, handover, !extra_act);
                            }
                        }
                    }
                }
            }
            Some(ef::GCGOperationKind::OpSelectOnStage(select)) if self.phase == GCG_PHASE_MAIN => {
                action_type = GCG_ACTION_SELECT_ON_STAGE;
                let target = self.player_chars.iter().enumerate().find(|&(index, character)| {
                    index != self.player_active_idx && character.hp > 0 && character.guid == select.card_guid
                });
                let sw_cost = self.switch_cost();
                let payment = Self::validate_payment(&sw_cost, &self.player_dice, 0, &select.cost_dice_index_list);
                let (Some((index, _)), Some(payment)) = (target, payment) else {
                    return vec![OutboundPacket::encode(
                        ef::GCG_OPERATION_RSP,
                        &ef::GCGOperationRsp {
                            gcg_id: req.gcg_id,
                            retcode: -1,
                        },
                    )];
                };
                let fast = self.execute_gcg_switch(PLAYER_CONTROLLER, index, payment, &mut messages);
                self.ai_learning.observe_player_switch();
                let handover = !fast && !self.ai_passed;
                if handover && !self.finished {
                    messages.push(Self::update_player_input_msg(false));
                    Self::queue_action_turn(AI_CONTROLLER, &mut followup);
                    self.perform_ai_turn(&mut followup);
                }
                if !self.finished {
                    if self.pending_die_switch {
                        followup.push((
                            GCG_ACTION_NEXT_PHASE,
                            vec![Self::phase_change_msg(
                                GCG_PHASE_DIE,
                                GCG_PHASE_DIE,
                                Some(PLAYER_CONTROLLER),
                            )],
                        ));
                    } else {
                        self.enable_player_turn(&mut followup, handover, !fast);
                    }
                }
            }
            Some(ef::GCGOperationKind::OpPlayCard(play)) if self.phase == GCG_PHASE_MAIN => {
                action_type = GCG_ACTION_PLAY_CARD;
                let payment = self.hand_card_cost(play.card_guid).and_then(|(card, base_costs)| {
                    let card_id = card.gcg_config_id;
                    if !self.has_card_play_handler(card_id) {
                        return None;
                    }
                    let meta = self.card_catalog.get(&card_id).cloned();
                    if !self.hand_card_conditions_met(card_id) {
                        return None;
                    }
                    let legacy_event = self.player_legacy_event(card_id, &play.target_card_guid_list)?;
                    let support = self.support_card_ids.contains(&card_id);
                    let equipment = if let Some(slot) = self.equipment_card_slots.get(&card_id) {
                        let target = if let [t] = play.target_card_guid_list.as_slice() {
                            *t
                        } else if let Some(ref m) = meta
                            && m.related_char_id != 0
                        {
                            self.player_chars
                                .iter()
                                .find(|c| c.card_id == m.related_char_id && c.hp > 0)?
                                .guid
                        } else {
                            return None;
                        };
                        if !self
                            .player_chars
                            .iter()
                            .any(|character| character.guid == target && character.hp > 0)
                        {
                            return None;
                        }
                        if let Some(ref m) = meta
                            && !m.choose_targets.is_empty()
                            && !play.target_card_guid_list.is_empty()
                            && !self.validate_choose_targets(
                                PLAYER_CONTROLLER,
                                card_id,
                                m,
                                &play.target_card_guid_list,
                            )
                        {
                            return None;
                        }
                        Some((target, slot.clone()))
                    } else {
                        None
                    };
                    let is_legacy = support || equipment.is_some() || !legacy_event.is_empty();
                    if !is_legacy {
                        let Some(ref m) = meta else { return None };
                        if !self.validate_choose_targets(
                            PLAYER_CONTROLLER,
                            card_id,
                            m,
                            &play.target_card_guid_list,
                        ) {
                            return None;
                        }
                    }
                    if meta.as_ref().is_some_and(|m| m.is_legend) && self.player_used_legend {
                        return None;
                    }
                    if self.is_card_on_cooldown(PLAYER_CONTROLLER, card_id) {
                        return None;
                    }
                    let replace = play.replace_card_guid;
                    if replace != 0
                        && !(support && self.player_supports.contains(&replace))
                        && !equipment
                            .as_ref()
                            .is_some_and(|key| self.player_equipment.get(key) == Some(&replace))
                    {
                        return None;
                    }
                    if support && replace == 0 && self.player_supports.len() >= MAX_SUPPORTS {
                        return None;
                    }
                    let card_scopes = self.card_cost_scopes(card_id);
                    let target_char_guid = equipment.as_ref().map(|(g, _)| *g).or_else(|| {
                        meta.as_ref().filter(|m| m.related_char_id != 0).and_then(|m| {
                            self.player_chars
                                .iter()
                                .find(|c| c.card_id == m.related_char_id && c.hp > 0)
                                .map(|c| c.guid)
                        })
                    });
                    let discounted = self.compute_discounted_costs_full(
                        PLAYER_CONTROLLER,
                        target_char_guid.or(Some(self.player_chars[self.player_active_idx].guid)),
                        Some(play.card_guid),
                        Some(card_id),
                        None,
                        base_costs,
                        &card_scopes,
                    );
                    let energy_avail = target_char_guid
                        .and_then(|g| self.player_chars.iter().find(|c| c.guid == g).map(|c| c.energy))
                        .unwrap_or(self.player_chars[self.player_active_idx].energy);
                    Self::validate_payment(
                        &discounted,
                        &self.player_dice,
                        energy_avail,
                        &play.cost_dice_index_list,
                    )
                    .or_else(|| {
                        Self::validate_payment(
                            base_costs,
                            &self.player_dice,
                            energy_avail,
                            &play.cost_dice_index_list,
                        )
                    })
                    .map(|payment| {
                        (
                            card_id,
                            base_costs.clone(),
                            card_scopes,
                            target_char_guid,
                            meta,
                            support,
                            equipment,
                            legacy_event,
                            payment,
                        )
                    })
                });
                let Some((
                    card_id,
                    base_costs_paid,
                    card_scopes,
                    target_char_guid,
                    meta,
                    support,
                    equipment,
                    legacy_event,
                    payment,
                )) = payment
                else {
                    return vec![OutboundPacket::encode(
                        ef::GCG_OPERATION_RSP,
                        &ef::GCGOperationRsp {
                            gcg_id: req.gcg_id,
                            retcode: -1,
                        },
                    )];
                };
                let combat_action = legacy_event.damage.is_some_and(|(_, effect)| effect.combat_action)
                    || meta.as_ref().is_some_and(|m| m.combat_action);
                Self::spend_dice(&mut self.player_dice, &payment);
                if !payment.is_empty() {
                    messages.push(Self::cost_dice_msg(PLAYER_CONTROLLER, GCG_REASON_PLAY_CARD, payment));
                }
                self.hand_cost_discounts.remove(&play.card_guid);
                self.hand_cost_increases.remove(&play.card_guid);
                let active_guid_for_cost =
                    target_char_guid.unwrap_or_else(|| self.player_chars[self.player_active_idx].guid);
                self.consume_cost_discounts_full(
                    PLAYER_CONTROLLER,
                    Some(active_guid_for_cost),
                    Some(card_id),
                    None,
                    &base_costs_paid,
                    &card_scopes,
                    &mut messages,
                );
                self.player_hand.retain(|&guid| guid != play.card_guid);
                self.last_played_card_id = card_id;
                let was_non_initial = !self.player_initial_deck.contains(&card_id);
                self.last_played_was_non_initial = was_non_initial;
                self.last_played_card_base_cost = base_costs_paid
                    .iter()
                    .filter(|(k, _)| k.starts_with("GCG_COST_DICE_"))
                    .map(|(_, &v)| v)
                    .sum();
                self.last_played_card_tags = meta.as_ref().map(|m| m.tags.clone()).unwrap_or_default();
                self.player_action_cards_played_this_round =
                    self.player_action_cards_played_this_round.saturating_add(1);
                if was_non_initial {
                    self.player_non_initial_played_this_round =
                        self.player_non_initial_played_this_round.saturating_add(1);
                }
                if meta.as_ref().is_some_and(|m| m.is_legend) {
                    self.player_used_legend = true;
                    messages.push(ef::GCGMessage {
                        message: Some(ef::GCGMessagePayload::UseLegend(ef::GcgMsgUseLegend {
                            controller_id: PLAYER_CONTROLLER,
                            is_use: true,
                            card_guid: play.card_guid,
                        })),
                    });
                }
                let pre_play_guids: std::collections::HashSet<u32> =
                    self.active_effects.iter().map(|c| c.guid).collect();
                self.ai_learning
                    .observe_player_card(card_id, support, equipment.is_some());
                let is_event_card = !support && equipment.is_none();
                let event_invalidated =
                    is_event_card && self.try_invalidate_played_event(PLAYER_CONTROLLER, &mut messages);
                if event_invalidated {
                    messages.push(Self::remove_played_card(play.card_guid, GCG_ZONE_HAND));
                } else if support {
                    if play.replace_card_guid != 0 {
                        self.remove_active_effect_card(
                            play.replace_card_guid,
                            PLAYER_CONTROLLER,
                            GCG_ZONE_ASSIST,
                            None,
                            GCG_REASON_PLAY_CARD,
                            &mut messages,
                        );
                    }
                    messages.push(Self::move_cards_msg(
                        PLAYER_CONTROLLER,
                        GCG_ZONE_HAND,
                        GCG_ZONE_ASSIST,
                        GCG_REASON_PLAY_CARD,
                        vec![play.card_guid],
                    ));
                    self.register_played_support_for(
                        PLAYER_CONTROLLER,
                        play.card_guid,
                        card_id,
                        GCG_REASON_PLAY_CARD,
                        &mut messages,
                    );
                } else {
                    messages.push(Self::remove_played_card(play.card_guid, GCG_ZONE_HAND));
                    let mut handled_legacy_event = !legacy_event.is_empty();
                    legacy_event.apply(self, card_id, play.card_guid, &mut messages);
                    if let Some((owner_card_guid, slot)) = equipment {
                        let previous = self.player_equipment.insert((owner_card_guid, slot), play.card_guid);
                        if let Some(previous) = previous {
                            self.active_effects.retain(|c| c.guid != previous);
                            messages.push(ef::GCGMessage {
                                message: Some(ef::GCGMessagePayload::ModifyRemove(ef::GcgMsgModifyRemove {
                                    controller_id: PLAYER_CONTROLLER,
                                    owner_card_guid,
                                    card_guid_list: vec![previous],
                                    reason: GCG_REASON_PLAY_CARD,
                                })),
                            });
                            self.fire_timed_triggers(
                                PLAYER_CONTROLLER,
                                "on_equipment_discard",
                                Some(owner_card_guid),
                                None,
                                0,
                                &mut messages,
                            );
                        }
                        messages.push(ef::GCGMessage {
                            message: Some(ef::GCGMessagePayload::ModifyAdd(ef::GcgMsgModifyAdd {
                                controller_id: PLAYER_CONTROLLER,
                                owner_card_guid,
                                pos: 0,
                                card_guid_list: vec![play.card_guid],
                                reason: GCG_REASON_PLAY_CARD,
                            })),
                        });
                        if let Some(trigger_skill_id) =
                            self.register_played_equipment(play.card_guid, owner_card_guid, card_id, &mut messages)
                            && let Some(skill) = self.combat_skills.get(&trigger_skill_id).cloned()
                        {
                            self.execute_full_combat_skill(
                                PLAYER_CONTROLLER,
                                trigger_skill_id,
                                &skill,
                                &[],
                                false,
                                false,
                                true,
                                &mut messages,
                            );
                        }
                        handled_legacy_event = true;
                    }
                    if !handled_legacy_event && let Some(ref m) = meta {
                        let event_skill = m.skills.first().copied().unwrap_or(0);
                        let target_guid = play
                            .target_card_guid_list
                            .first()
                            .copied()
                            .unwrap_or_else(|| self.player_chars[self.player_active_idx].guid);
                        if m.is_food
                            && !m
                                .effects
                                .iter()
                                .any(|e| matches!(e, GcgSkillEffect::ReviveTarget { .. }))
                        {
                            if self.satiety_status_id != 0 && !self.player_satiety.contains_key(&target_guid) {
                                let status = self.attach_food_status(
                                    target_guid,
                                    self.satiety_status_id,
                                    self.satiety_tokens.clone(),
                                    &mut messages,
                                );
                                self.player_satiety.insert(target_guid, status);
                            }
                        }
                        if !m.effects.is_empty() {
                            self.execute_skill_effects(
                                PLAYER_CONTROLLER,
                                play.card_guid,
                                event_skill,
                                &m.effects,
                                &play.target_card_guid_list,
                                0,
                                &mut messages,
                            );
                        }
                        let spawned_field_status = m.effects.iter().any(|e| {
                            matches!(
                                e,
                                GcgSkillEffect::AddCombatStatus { .. }
                                    | GcgSkillEffect::AddCharacterStatus { .. }
                                    | GcgSkillEffect::Summon { .. }
                                    | GcgSkillEffect::Discover { .. }
                            )
                        });
                        if !spawned_field_status && !m.triggers.is_empty() {
                            if m.is_food || !m.choose_targets.is_empty() {
                                self.spawn_or_refresh_char_status(
                                    PLAYER_CONTROLLER,
                                    target_guid,
                                    card_id,
                                    0,
                                    GCG_REASON_PLAY_CARD,
                                    &mut messages,
                                );
                            } else {
                                self.spawn_or_refresh_combat_status(
                                    PLAYER_CONTROLLER,
                                    card_id,
                                    0,
                                    0,
                                    GCG_REASON_PLAY_CARD,
                                    &mut messages,
                                );
                            }
                        }
                    }
                }
                if !self.finished {
                    self.fire_timed_triggers_filtered(
                        PLAYER_CONTROLLER,
                        "on_play_card",
                        None,
                        None,
                        Some(&pre_play_guids),
                        0,
                        &mut messages,
                    );
                    self.fire_timed_triggers_filtered(
                        AI_CONTROLLER,
                        "on_opponent_play_card",
                        None,
                        None,
                        Some(&pre_play_guids),
                        0,
                        &mut messages,
                    );
                }
                let extra_act = std::mem::take(&mut self.grant_extra_action);
                let handover = combat_action && !self.ai_passed && !extra_act;
                if let Some(ref mut disc) = self.pending_discover {
                    disc.new_turn_after = combat_action && !extra_act;
                    messages.push(Self::update_player_input_msg(false));
                    self.queue_discover_phase_if_pending(&mut followup);
                } else {
                    if handover && !self.finished {
                        messages.push(Self::update_player_input_msg(false));
                        Self::queue_action_turn(AI_CONTROLLER, &mut followup);
                        self.perform_ai_turn(&mut followup);
                    }
                    if !self.finished {
                        if self.pending_die_switch {
                            followup.push((
                                GCG_ACTION_NEXT_PHASE,
                                vec![Self::phase_change_msg(
                                    GCG_PHASE_DIE,
                                    GCG_PHASE_DIE,
                                    Some(PLAYER_CONTROLLER),
                                )],
                            ));
                        } else {
                            self.enable_player_turn(&mut followup, handover, combat_action && !extra_act);
                        }
                    }
                }
            }
            Some(ef::GCGOperationKind::OpReboot(reboot)) if self.phase == GCG_PHASE_MAIN => {
                action_type = GCG_ACTION_REBOOT;
                let converted = match (reboot.cost_card_guid_list.as_slice(), reboot.dice_index_list.as_slice()) {
                    ([card], [index]) => self.player_chars[self.player_active_idx]
                        .element_face
                        .zip(self.player_dice.get(*index as usize).copied())
                        .filter(|&(element, face)| face != SPENT_DIE && face != OMNI_DIE && face != element)
                        .filter(|_| self.player_hand.contains(card))
                        .map(|_| (*card, *index)),
                    _ => None,
                };
                let Some((card, index)) = converted else {
                    return vec![OutboundPacket::encode(
                        ef::GCG_OPERATION_RSP,
                        &ef::GCGOperationRsp {
                            gcg_id: req.gcg_id,
                            retcode: -1,
                        },
                    )];
                };
                self.execute_gcg_tune(PLAYER_CONTROLLER, card, index, &mut messages);
                self.enable_player_turn(&mut followup, false, false);
            }
            Some(ef::GCGOperationKind::OpDiscover(disc)) if self.phase == GCG_PHASE_DISCOVER => {
                action_type = GCG_ACTION_DISCOVER;
                let Some((chosen_guid, chosen_card_id)) = self.pending_discover.as_ref().and_then(|pending| {
                    pending
                        .candidates
                        .iter()
                        .copied()
                        .find(|&(guid, _)| guid == disc.card_guid)
                }) else {
                    return vec![OutboundPacket::encode(
                        ef::GCG_OPERATION_RSP,
                        &ef::GCGOperationRsp {
                            gcg_id: req.gcg_id,
                            retcode: -1,
                        },
                    )];
                };
                let Some(pending) = self.pending_discover.take() else {
                    return vec![OutboundPacket::encode(
                        ef::GCG_OPERATION_RSP,
                        &ef::GCGOperationRsp {
                            gcg_id: req.gcg_id,
                            retcode: -1,
                        },
                    )];
                };
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::DiscoverEnd(ef::GcgMsgDiscoverEnd {
                        discover_id: pending.discover_id,
                        controller_id: PLAYER_CONTROLLER,
                        card_guid: chosen_guid,
                    })),
                });
                messages.push(Self::update_player_input_msg(false));
                match self.complete_player_discover(&pending, chosen_guid, chosen_card_id, &mut messages) {
                    PlayerDiscoverBoundary::Finished => {}
                    PlayerDiscoverBoundary::Discover => {
                        self.queue_discover_phase_if_pending(&mut followup);
                    }
                    PlayerDiscoverBoundary::AfterPass => {
                        self.advance_after_player_pass(&mut followup);
                    }
                    PlayerDiscoverBoundary::Action { new_turn, handover } => {
                        if handover {
                            Self::queue_action_turn(AI_CONTROLLER, &mut followup);
                            self.perform_ai_turn(&mut followup);
                        }
                        if !self.finished {
                            if self.pending_die_switch {
                                followup.push((
                                    GCG_ACTION_NEXT_PHASE,
                                    vec![Self::phase_change_msg(
                                        GCG_PHASE_DIE,
                                        GCG_PHASE_DIE,
                                        Some(PLAYER_CONTROLLER),
                                    )],
                                ));
                            } else {
                                self.enable_player_turn(&mut followup, true, new_turn);
                            }
                        }
                    }
                }
            }
            Some(ef::GCGOperationKind::OpDiscoverRefresh(_)) if self.phase == GCG_PHASE_DISCOVER => {
                action_type = GCG_ACTION_DISCOVER_REFRESH;
                let Some(mut pending) = self.pending_discover.take() else {
                    return vec![OutboundPacket::encode(
                        ef::GCG_OPERATION_RSP,
                        &ef::GCGOperationRsp {
                            gcg_id: req.gcg_id,
                            retcode: -1,
                        },
                    )];
                };
                let mut shuffled = pending.pool.clone();
                shuffled.shuffle(self.effect_rng());
                shuffled.truncate((pending.count.max(1) as usize).min(shuffled.len()));
                let mut new_candidates = Vec::with_capacity(shuffled.len());
                let mut guid_list = Vec::with_capacity(shuffled.len());
                for &cid in &shuffled {
                    let meta = self.card_catalog.get(&cid).cloned().unwrap_or_default();
                    let guid =
                        self.create_effect_card(PLAYER_CONTROLLER, cid, Vec::new(), meta.skills, &mut messages);
                    new_candidates.push((guid, cid));
                    guid_list.push(guid);
                }
                pending.candidates = new_candidates;
                let did = pending.discover_id;
                self.pending_discover = Some(pending);
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::DiscoverRefresh(ef::GcgMsgDiscoverRefresh {
                        controller_id: PLAYER_CONTROLLER,
                        gcg_id: did,
                        guid_list,
                    })),
                });
            }
            Some(ef::GCGOperationKind::OpSurrender(_)) => {
                action_type = GCG_ACTION_SURRENDER;
                self.finished = true;
                self.player_won = false;
                self.phase = GCG_PHASE_FIN;
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::GameOver(ef::GCGMsgGameOver {
                        win_controller_id: AI_CONTROLLER,
                        end_reason: GCG_END_REASON_SURRENDER,
                    })),
                });
            }
            Some(ef::GCGOperationKind::OpPass(_)) if self.phase == GCG_PHASE_MAIN => {
                action_type = GCG_ACTION_PASS;
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::Pass(ef::GCGMsgPass {
                        controller_id: PLAYER_CONTROLLER,
                    })),
                });
                self.mark_gcg_pass(PLAYER_CONTROLLER, &mut messages);
                messages.push(Self::update_player_input_msg(false));
                self.advance_after_player_pass(&mut followup);
            }
            Some(
                ef::GCGOperationKind::OpAttack(_)
                | ef::GCGOperationKind::OpPlayCard(_)
                | ef::GCGOperationKind::OpSelectOnStage(_)
                | ef::GCGOperationKind::OpReboot(_)
                | ef::GCGOperationKind::OpRedraw(_)
                | ef::GCGOperationKind::OpReroll(_)
                | ef::GCGOperationKind::OpPass(_),
            ) => {
                return vec![OutboundPacket::encode(
                    ef::GCG_OPERATION_RSP,
                    &ef::GCGOperationRsp {
                        gcg_id: req.gcg_id,
                        retcode: -1,
                    },
                )];
            }
            _ => return out,
        }

        if self.finished {
            let already_has_game_over = messages
                .iter()
                .chain(followup.iter().flat_map(|(_, ms)| ms.iter()))
                .any(|m| matches!(m.message.as_ref(), Some(ef::GCGMessagePayload::GameOver(_))));
            if !already_has_game_over {
                let win_controller_id = if self.player_won {
                    PLAYER_CONTROLLER
                } else {
                    AI_CONTROLLER
                };
                let end_reason = if matches!(op, Some(ef::GCGOperationKind::OpSurrender(_))) {
                    GCG_END_REASON_SURRENDER
                } else {
                    GCG_END_REASON_DEFAULT
                };
                followup.push((GCG_ACTION_SEND_MESSAGE, vec![Self::update_player_input_msg(false)]));
                followup.push((
                    GCG_ACTION_NEXT_PHASE,
                    vec![Self::phase_change_msg(GCG_PHASE_FIN, GCG_PHASE_FIN, None)],
                ));
                followup.push((
                    GCG_ACTION_GAME_OVER,
                    vec![ef::GCGMessage {
                        message: Some(ef::GCGMessagePayload::GameOver(ef::GCGMsgGameOver {
                            win_controller_id,
                            end_reason,
                        })),
                    }],
                ));
            }
        }

        let msg_pack_list: Vec<_> = std::iter::once((action_type, messages))
            .chain(followup)
            .filter(|(_, messages)| !messages.is_empty())
            .map(|(action_type, msg_list)| {
                self.action_trans_id = self.action_trans_id.saturating_add(1);
                let controller_id = match msg_list.first().and_then(|msg| msg.message.as_ref()) {
                    Some(ef::GCGMessagePayload::CostDice(cost)) => cost.controller_id,
                    Some(ef::GCGMessagePayload::AddCards(add)) => add.controller_id,
                    Some(ef::GCGMessagePayload::NewCard(new)) => {
                        new.card.as_ref().map_or(PLAYER_CONTROLLER, |card| card.controller_id)
                    }
                    Some(ef::GCGMessagePayload::Pass(pass)) => pass.controller_id,
                    Some(ef::GCGMessagePayload::RemoveCards(rem)) => rem.controller_id,
                    Some(ef::GCGMessagePayload::MoveCard(mv)) => mv.controller_id,
                    Some(ef::GCGMessagePayload::SelectOnStage(sel)) => sel.controller_id,
                    Some(ef::GCGMessagePayload::UseLegend(leg)) => leg.controller_id,
                    Some(ef::GCGMessagePayload::AddDice(add)) => add.controller_id,
                    Some(ef::GCGMessagePayload::CardUpdate(upd)) => {
                        upd.card.as_ref().map_or(PLAYER_CONTROLLER, |c| c.controller_id)
                    }
                    Some(ef::GCGMessagePayload::PhaseChange(change)) if change.phase_type == GCG_PHASE_MAIN => {
                        change
                            .allow_controller_list
                            .first()
                            .map_or(PLAYER_CONTROLLER, |owner| owner.key)
                    }
                    _ => PLAYER_CONTROLLER,
                };
                ef::GCGMessagePack {
                    action_type,
                    action_trans_id: self.action_trans_id,
                    controller_id,
                    msg_list,
                }
            })
            .collect();
        if !msg_pack_list.is_empty() {
            self.server_seq = self.server_seq.saturating_add(1);
            for pack in &msg_pack_list {
                for message in &pack.msg_list {
                    match &message.message {
                        Some(ef::GCGMessagePayload::AddCards(add))
                            if matches!(add.zone, GCG_ZONE_ASSIST | GCG_ZONE_SUMMON | GCG_ZONE_ON_STAGE) => {}
                        Some(ef::GCGMessagePayload::MoveCard(moved))
                            if moved.destination_zone == GCG_ZONE_ASSIST => {}
                        Some(ef::GCGMessagePayload::PhaseChange(_change)) => {}
                        Some(ef::GCGMessagePayload::Pass(_pass)) => {}
                        Some(ef::GCGMessagePayload::DuelDataChange(_change)) => {}
                        Some(ef::GCGMessagePayload::UpdateController(_update)) => {}
                        _ => {}
                    }
                }
            }
            out.push(OutboundPacket::encode(
                ef::GCG_MESSAGE_PACK_NOTIFY,
                &ef::GCGMessagePackNotify {
                    server_seq: self.server_seq,
                    msg_pack_list,
                },
            ));
        }

        if self.finished {
            if !matches!(op, Some(ef::GCGOperationKind::OpSurrender(_))) {
                self.finalize_ai_learning();
            }
            let reason = if matches!(op, Some(ef::GCGOperationKind::OpSurrender(_))) {
                GCG_END_REASON_SURRENDER
            } else {
                GCG_END_REASON_DEFAULT
            };
            out.push(OutboundPacket::encode(
                ef::GCG_SETTLE_NOTIFY,
                &ef::GCGSettleNotify {
                    reward_item_list: Vec::new(),
                    forbid_finish_challenge_list: Vec::new(),
                    business_type: self.business_type,
                    finished_challenge_id_list: Vec::new(),
                    win_controller_id: if self.player_won {
                        PLAYER_CONTROLLER
                    } else {
                        AI_CONTROLLER
                    },
                    is_win: self.player_won,
                    game_id: self.game_id,
                    reason,
                },
            ));
        }

        if let Some(budget) = &mut self.ai_search_budget {
            budget.clear_continuation();
        }
        out
    }

    fn validate_payment(
        costs: &BTreeMap<String, u32>,
        dice: &[i32],
        energy: u32,
        submitted: &[u32],
    ) -> Option<Vec<u32>> {
        let mut payment = submitted.to_vec();
        payment.sort_unstable();
        if payment.windows(2).any(|pair| pair[0] == pair[1]) {
            return None;
        }
        let selected: Vec<_> = payment
            .iter()
            .map(|&index| dice.get(index as usize).copied().filter(|&side| side != SPENT_DIE))
            .collect::<Option<_>>()?;
        (dice_payment(costs, &selected, energy)?.len() == selected.len()).then_some(payment)
    }

    fn hand_card_cost(&self, guid: u32) -> Option<(&ef::GcgCard, &BTreeMap<String, u32>)> {
        if !self.player_hand.contains(&guid) {
            return None;
        }
        let card = self.duel_data.card_list.iter().find(|card| card.guid == guid)?;
        Some((card, self.action_card_costs.get(&card.gcg_config_id)?))
    }

    fn has_card_play_handler(&self, card_id: u32) -> bool {
        self.support_card_ids.contains(&card_id)
            || self.equipment_card_slots.contains_key(&card_id)
            || self.active_shield_cards.contains_key(&card_id)
            || self.summon_events.contains_key(&card_id)
            || self.targeted_damage_events.contains_key(&card_id)
            || self.next_switch_effects.contains_key(&card_id)
            || self.healing_food_target_kind(card_id).is_some()
            || self.card_catalog.contains_key(&card_id)
    }

    fn hand_card_conditions_met(&self, card_id: u32) -> bool {
        if let Some(effect) = self.summon_events.get(&card_id) {
            return self.can_play_summon(effect);
        }
        if let Some(has_status) = self.healing_food_target_kind(card_id) {
            return self
                .player_chars
                .iter()
                .any(|character| self.can_eat_healing_food(character, has_status));
        }
        if self.card_catalog.contains_key(&card_id) {
            return self.can_play_catalog_card(card_id);
        }
        true
    }

    fn wire_costs(&self, costs: &BTreeMap<String, u32>) -> Option<Vec<bf::Uint32Pair>> {
        costs
            .iter()
            .map(|(kind, &value)| {
                let Some(&key) = self.cost_type_ids.get(kind) else {
                    return None;
                };
                Some(bf::Uint32Pair { key, value })
            })
            .collect()
    }

    fn healing_food_target_kind(&self, card_id: u32) -> Option<bool> {
        if self.end_phase_food_heals.contains_key(&card_id) || self.damage_food_effects.contains_key(&card_id) {
            return Some(true);
        }
        self.direct_food_heals.contains_key(&card_id).then_some(false)
    }

    fn can_eat_healing_food(&self, character: &GcgCharState, has_status: bool) -> bool {
        self.satiety_status_id != 0
            && character.hp > 0
            && (character.hp < character.max_hp || has_status)
            && !self.player_satiety.contains_key(&character.guid)
    }

    fn heal_character(character: &mut GcgCharState, heal: u32, messages: &mut Vec<ef::GCGMessage>) {
        let old_hp = character.hp;
        if old_hp == 0 {
            return;
        }
        character.hp = old_hp.saturating_add(heal).min(character.max_hp);
        if old_hp != character.hp {
            messages.push(Self::token_change(
                character.guid,
                GCG_TOKEN_HP,
                GCG_REASON_EFFECT_HEAL,
                old_hp,
                character.hp,
            ));
        }
    }

    fn player_legacy_event(&self, card_id: u32, targets: &[u32]) -> Option<PlayerLegacyEvent> {
        let shield = self.active_shield_cards.get(&card_id).cloned();
        let summon = self.summon_events.get(&card_id).cloned();
        let switch = self.next_switch_effects.get(&card_id).copied();
        if !targets.is_empty() && (shield.is_some() || summon.is_some() || switch.is_some()) {
            return None;
        }
        let food = if let Some(has_status) = self.healing_food_target_kind(card_id) {
            let [target] = targets else { return None };
            Some(self.player_chars.iter().position(|character| {
                character.guid == *target && self.can_eat_healing_food(character, has_status)
            })?)
        } else {
            None
        };
        let damage = if let Some(&effect) = self.targeted_damage_events.get(&card_id) {
            let [target] = targets else { return None };
            let index = self
                .ai_chars
                .iter()
                .position(|card| card.guid == *target && card.hp > 0)?;
            Some((index, effect))
        } else {
            None
        };
        Some(PlayerLegacyEvent {
            food,
            shield,
            summon,
            damage,
            switch,
        })
    }

    fn apply_healing_food(&mut self, index: usize, card_id: u32, messages: &mut Vec<ef::GCGMessage>) {
        let owner_card_guid = self.player_chars[index].guid;
        if let Some(&heal) = self.direct_food_heals.get(&card_id)
            && self.heal_character_respecting_bond(PLAYER_CONTROLLER, owner_card_guid, heal, messages)
        {
            self.fire_timed_triggers(
                PLAYER_CONTROLLER,
                "on_after_heal",
                Some(owner_card_guid),
                None,
                0,
                messages,
            );
        }
        let status = self.attach_food_status(
            owner_card_guid,
            self.satiety_status_id,
            self.satiety_tokens.clone(),
            messages,
        );
        self.player_satiety.insert(owner_card_guid, status);
        if let Some(effect) = self.end_phase_food_heals.get(&card_id).cloned() {
            let key = (owner_card_guid, effect.status_id);
            if let Some((status, current)) = self.player_end_phase_heals.get_mut(&key) {
                if current.rounds != effect.rounds {
                    messages.push(Self::token_change(
                        *status,
                        effect.token_id,
                        GCG_REASON_PLAY_CARD,
                        current.rounds,
                        effect.rounds,
                    ));
                }
                *current = effect;
            } else {
                let token = ef::GcgToken {
                    key: effect.token_id,
                    value: effect.rounds,
                };
                let status = self.attach_food_status(owner_card_guid, effect.status_id, vec![token], messages);
                self.player_end_phase_heals.insert(key, (status, effect));
            }
        }
        if let Some(effect) = self.damage_food_effects.get(&card_id).cloned() {
            let key = (owner_card_guid, effect.status_id);
            if let Some((guid, current)) = self.player_damage_foods.get_mut(&key) {
                if current.uses != effect.uses {
                    messages.push(Self::token_change(
                        *guid,
                        effect.usage_token_id,
                        GCG_REASON_PLAY_CARD,
                        current.uses,
                        effect.uses,
                    ));
                }
                *current = effect;
            } else {
                let mut tokens = vec![ef::GcgToken {
                    key: effect.usage_token_id,
                    value: effect.uses,
                }];
                tokens.extend(effect.round_token_id.map(|key| ef::GcgToken { key, value: 1 }));
                let guid = self.attach_food_status(owner_card_guid, effect.status_id, tokens, messages);
                self.player_damage_foods.insert(key, (guid, effect));
            }
        }
    }

    fn remove_food_status(owner_card_guid: u32, guid: u32, reason: i32) -> ef::GCGMessage {
        ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::ModifyRemove(ef::GcgMsgModifyRemove {
                controller_id: PLAYER_CONTROLLER,
                owner_card_guid,
                card_guid_list: vec![guid],
                reason,
            })),
        }
    }

    fn consume_damage_food(
        owner: u32,
        guid: u32,
        effect: &mut GcgDamageFoodEffect,
        reason: i32,
        messages: &mut Vec<ef::GCGMessage>,
    ) -> bool {
        effect.uses -= 1;
        if effect.uses == 0 {
            messages.push(Self::remove_food_status(owner, guid, reason));
            return false;
        }
        messages.push(Self::token_change(
            guid,
            effect.usage_token_id,
            reason,
            effect.uses + 1,
            effect.uses,
        ));
        true
    }

    fn reduce_damage_with_food(&mut self, owner: u32, mut damage: u32, messages: &mut Vec<ef::GCGMessage>) -> u32 {
        self.player_damage_foods.retain(|&(target, _), (guid, effect)| {
            if target != owner || damage == 0 || effect.kind != GcgDamageFoodKind::ReduceDamage {
                return true;
            }
            damage = damage.saturating_sub(effect.amount);
            Self::consume_damage_food(owner, *guid, effect, GCG_REASON_EFFECT_DAMAGE, messages)
        });
        damage
    }

    fn heal_after_damage(&mut self, index: usize, previous_hp: u32, messages: &mut Vec<ef::GCGMessage>) {
        let (char_guid, cur_hp) = (self.player_chars[index].guid, self.player_chars[index].hp);
        if cur_hp == previous_hp {
            return;
        }
        let foods = std::mem::take(&mut self.player_damage_foods);
        let mut keep = BTreeMap::new();
        for (key, (guid, mut effect)) in foods {
            let target = key.0;
            if target != char_guid {
                keep.insert(key, (guid, effect));
                continue;
            }
            if self.player_chars[index].hp == 0 {
                messages.push(Self::remove_food_status(target, guid, GCG_REASON_EFFECT_DAMAGE));
                continue;
            }
            if effect.kind != GcgDamageFoodKind::HealAfterDamage {
                keep.insert(key, (guid, effect));
                continue;
            }
            if self.heal_character_respecting_bond(PLAYER_CONTROLLER, target, effect.amount, messages) {
                self.fire_timed_triggers(PLAYER_CONTROLLER, "on_after_heal", Some(target), None, 0, messages);
            }
            if Self::consume_damage_food(target, guid, &mut effect, GCG_REASON_EFFECT_HEAL, messages) {
                keep.insert(key, (guid, effect));
            }
        }
        self.player_damage_foods = keep;
    }

    fn attach_food_status(
        &mut self,
        owner_card_guid: u32,
        status_id: u32,
        token_list: Vec<ef::GcgToken>,
        messages: &mut Vec<ef::GCGMessage>,
    ) -> u32 {
        let status = self.create_player_effect_card(status_id, token_list, Vec::new(), messages);
        messages.push(ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::ModifyAdd(ef::GcgMsgModifyAdd {
                controller_id: PLAYER_CONTROLLER,
                owner_card_guid,
                pos: 0,
                card_guid_list: vec![status],
                reason: GCG_REASON_PLAY_CARD,
            })),
        });
        status
    }

    fn create_player_effect_card(
        &mut self,
        status_id: u32,
        token_list: Vec<ef::GcgToken>,
        skill_id_list: Vec<u32>,
        messages: &mut Vec<ef::GCGMessage>,
    ) -> u32 {
        self.create_effect_card(PLAYER_CONTROLLER, status_id, token_list, skill_id_list, messages)
    }

    fn create_effect_card(
        &mut self,
        controller_id: u32,
        status_id: u32,
        token_list: Vec<ef::GcgToken>,
        skill_id_list: Vec<u32>,
        messages: &mut Vec<ef::GCGMessage>,
    ) -> u32 {
        let status = self.next_card_guid;
        self.next_card_guid += 1;
        let card = ef::GcgCard {
            gcg_config_id: status_id,
            id: status_id,
            token_list,
            guid: status,
            controller_id,
            is_show: true,
            skill_id_list,
            ..Default::default()
        };
        Arc::make_mut(&mut self.duel_data).card_list.push(card.clone());
        messages.push(ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::NewCard(ef::GcgMsgNewCard { card: Some(card) })),
        });
        status
    }

    fn apply_active_shield(&mut self, shield: GcgActiveShield, messages: &mut Vec<ef::GCGMessage>) {
        if let Some((guid, current)) = self.player_active_shields.get_mut(&shield.status_id) {
            if current.points < shield.points {
                messages.push(Self::token_change(
                    *guid,
                    shield.token_id,
                    GCG_REASON_PLAY_CARD,
                    current.points,
                    shield.points,
                ));
                current.points = shield.points;
            }
            return;
        }
        let token = ef::GcgToken {
            key: shield.token_id,
            value: shield.points,
        };
        let guid = self.create_player_effect_card(shield.status_id, vec![token], Vec::new(), messages);
        messages.push(ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::AddCards(ef::GCGMsgAddCards {
                reason: GCG_REASON_PLAY_CARD,
                controller_id: PLAYER_CONTROLLER,
                card_guid_list: vec![guid],
                zone: GCG_ZONE_ON_STAGE,
                ..Default::default()
            })),
        });
        self.player_active_shields.insert(shield.status_id, (guid, shield));
    }

    fn absorb_damage_with_shields(&mut self, damage: u32, messages: &mut Vec<ef::GCGMessage>) -> u32 {
        let mut remaining = damage;
        self.player_active_shields.retain(|_, (guid, shield)| {
            let absorbed = remaining.min(shield.points);
            if absorbed == 0 {
                return true;
            }
            remaining -= absorbed;
            messages.push(Self::token_change(
                *guid,
                shield.token_id,
                GCG_REASON_EFFECT_DAMAGE,
                shield.points,
                shield.points - absorbed,
            ));
            shield.points -= absorbed;
            if shield.points == 0 {
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                        controller_id: PLAYER_CONTROLLER,
                        card_guid_list: vec![*guid],
                        zone: GCG_ZONE_ON_STAGE,
                        reason: GCG_REASON_EFFECT_DAMAGE,
                    })),
                });
            }
            shield.points > 0
        });
        remaining
    }

    fn can_play_summon(&self, effect: &GcgSummonEvent) -> bool {
        self.player_summons
            .values()
            .all(|summon| !effect.excluded_summons.contains(&summon.summon_id))
    }

    fn play_summon(&mut self, event_guid: u32, effect: GcgSummonEvent, messages: &mut Vec<ef::GCGMessage>) {
        if effect.initial_damage != 0 {
            self.resolve_damage_effect(
                self.ai_active_idx,
                event_guid,
                GcgTargetedDamageEvent {
                    skill_id: effect.event_skill_id,
                    damage: effect.initial_damage,
                    element: effect.damage_element,
                    combat_action: false,
                },
                messages,
            );
        }
        if self.finished {
            return;
        }
        let token = ef::GcgToken {
            key: effect.usage_token_id,
            value: effect.usages,
        };
        let guid =
            self.create_player_effect_card(effect.summon_id, vec![token], vec![effect.summon_skill_id], messages);
        messages.push(ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::AddCards(ef::GCGMsgAddCards {
                reason: GCG_REASON_PLAY_CARD,
                controller_id: PLAYER_CONTROLLER,
                card_guid_list: vec![guid],
                zone: GCG_ZONE_SUMMON,
                ..Default::default()
            })),
        });
        self.player_summons.insert(guid, effect);
        for ((controller, _), (guid, status)) in &mut self.element_damage_bonuses {
            if *controller == PLAYER_CONTROLLER && status.gain_on_summon != 0 {
                let old = status.usages;
                status.usages = old.saturating_add(status.gain_on_summon);
                messages.push(Self::token_change(
                    *guid,
                    status.token_id,
                    GCG_REASON_EFFECT,
                    old,
                    status.usages,
                ));
            }
        }
        self.fire_timed_triggers(PLAYER_CONTROLLER, "on_summon_enter", None, None, 0, messages);
        self.fire_timed_triggers_either_side(AI_CONTROLLER, "on_summon_enter", None, None, 0, messages);
    }

    fn apply_end_phase_summons(&mut self, messages: &mut Vec<ef::GCGMessage>) {
        let mut summons = std::mem::take(&mut self.player_summons);
        for (guid, effect) in &mut summons {
            if self.finished {
                break;
            }
            self.resolve_damage_effect(
                self.ai_active_idx,
                *guid,
                GcgTargetedDamageEvent {
                    skill_id: effect.summon_skill_id,
                    damage: effect.end_damage,
                    element: effect.damage_element,
                    combat_action: false,
                },
                messages,
            );
            let remaining = effect.usages.saturating_sub(1);
            messages.push(Self::token_change(
                *guid,
                effect.usage_token_id,
                GCG_REASON_EFFECT,
                effect.usages,
                remaining,
            ));
            effect.usages = remaining;
            if remaining == 0 {
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                        reason: GCG_REASON_EFFECT,
                        controller_id: PLAYER_CONTROLLER,
                        card_guid_list: vec![*guid],
                        zone: GCG_ZONE_SUMMON,
                    })),
                });
            }
        }
        summons.retain(|_, effect| effect.usages != 0);
        self.player_summons = summons;
    }

    fn resolve_damage_effect(
        &mut self,
        target_index: usize,
        source_guid: u32,
        effect: GcgTargetedDamageEvent,
        messages: &mut Vec<ef::GCGMessage>,
    ) {
        let GcgTargetedDamageEvent {
            skill_id,
            damage,
            element,
            ..
        } = effect;
        self.deal_universal_damage(
            PLAYER_CONTROLLER,
            AI_CONTROLLER,
            target_index,
            source_guid,
            skill_id,
            damage,
            Some(element),
            "E",
            false,
            false,
            false,
            0,
            messages,
        );
        messages.push(ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::UseSkillEnd(ef::GCGMsgUseSkillEnd {
                card_guid: source_guid,
                skill_id,
            })),
        });
    }

    fn apply_end_phase_food_heals(&mut self, messages: &mut Vec<ef::GCGMessage>) {
        let heals = std::mem::take(&mut self.player_end_phase_heals);
        let mut keep = BTreeMap::new();
        for (key, (status, mut effect)) in heals {
            let owner_card_guid = key.0;
            if !self.player_chars.iter().any(|c| c.guid == owner_card_guid) {
                continue;
            }
            if self.heal_character_respecting_bond(PLAYER_CONTROLLER, owner_card_guid, effect.heal, messages) {
                self.fire_timed_triggers(
                    PLAYER_CONTROLLER,
                    "on_after_heal",
                    Some(owner_card_guid),
                    None,
                    0,
                    messages,
                );
            }
            let alive = self.player_chars.iter().any(|c| c.guid == owner_card_guid && c.hp > 0);
            let remaining = effect.rounds.saturating_sub(1);
            if remaining == 0 || !alive {
                messages.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::ModifyRemove(ef::GcgMsgModifyRemove {
                        controller_id: PLAYER_CONTROLLER,
                        owner_card_guid,
                        card_guid_list: vec![status],
                        reason: GCG_REASON_DEFAULT,
                    })),
                });
                continue;
            }
            messages.push(Self::token_change(
                status,
                effect.token_id,
                GCG_REASON_DEFAULT,
                effect.rounds,
                remaining,
            ));
            effect.rounds = remaining;
            keep.insert(key, (status, effect));
        }
        self.player_end_phase_heals = keep;
    }

    fn apply_next_switch_effect(&mut self, effect: GcgNextSwitchEffect, messages: &mut Vec<ef::GCGMessage>) {
        if self.active_switch_effects.contains_key(&effect.status_id) {
            return;
        }
        let guid = self.create_player_effect_card(effect.status_id, Vec::new(), vec![effect.skill_id], messages);
        messages.push(ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::AddCards(ef::GCGMsgAddCards {
                reason: GCG_REASON_PLAY_CARD,
                controller_id: PLAYER_CONTROLLER,
                card_guid_list: vec![guid],
                zone: GCG_ZONE_ON_STAGE,
                ..Default::default()
            })),
        });
        self.active_switch_effects.insert(effect.status_id, (guid, effect));
    }

    fn execute_gcg_tune(
        &mut self,
        controller: u32,
        hand_guid: u32,
        dice_idx: u32,
        messages: &mut Vec<ef::GCGMessage>,
    ) {
        let active = &self.chars_of(controller)[self.active_idx_of(controller)];
        let Some(element) = active.element_face else {
            return;
        };
        if !self.hand_of(controller).contains(&hand_guid)
            || self
                .dice_of(controller)
                .get(dice_idx as usize)
                .is_none_or(|&s| s == SPENT_DIE || s == OMNI_DIE || s == element)
        {
            return;
        }
        self.hand_of_mut(controller).retain(|&g| g != hand_guid);
        self.hand_cost_discounts.remove(&hand_guid);
        self.hand_cost_increases.remove(&hand_guid);
        self.dice_of_mut(controller)[dice_idx as usize] = element;
        messages.push(ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                card_guid_list: vec![hand_guid],
                controller_id: controller,
                zone: GCG_ZONE_HAND,
                reason: GCG_REASON_REBOOT,
            })),
        });
        messages.push(ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::AddDice(ef::GcgMsgAddDice {
                change_count: 0,
                reason: GCG_REASON_REBOOT,
                controller_id: controller,
                dice_updates: [(dice_idx, element)].into(),
            })),
        });
        self.fire_timed_triggers(controller, "on_discard_or_tune", None, None, 0, messages);
    }

    fn effect_rng(&mut self) -> &mut rand::rngs::StdRng {
        self.random_effect_calls = self.random_effect_calls.wrapping_add(1);
        &mut self.effect_rng
    }

    fn skill_cost_scopes(skill: &GcgCombatSkill, technique: bool) -> &'static [&'static str] {
        if technique {
            return &["technique", "skill_any"];
        }
        match skill.skill_tag.as_str() {
            "A" => &["normal", "skill_any", "skill_or_talent"],
            "E" => &["skill", "skill_any", "skill_or_talent"],
            "Q" => &["burst", "skill_any", "skill_or_talent"],
            _ => &["skill_any", "skill_or_talent"],
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn execute_gcg_attack(
        &mut self,
        controller: u32,
        id: u32,
        skill: &GcgCombatSkill,
        targets: &[u32],
        payment: Vec<u32>,
        technique: bool,
        messages: &mut Vec<ef::GCGMessage>,
    ) {
        let attacker = self.chars_of(controller)[self.active_idx_of(controller)].guid;
        let switched = if controller == PLAYER_CONTROLLER {
            std::mem::take(&mut self.player_just_switched)
        } else {
            std::mem::take(&mut self.ai_just_switched)
        };
        let normal = !technique && (skill.skill_tag == "A" || skill.skill_tag.is_empty());
        let charged = normal && self.dice_of(controller).iter().filter(|&&d| d != SPENT_DIE).count() % 2 == 0;
        Self::spend_dice(self.dice_of_mut(controller), &payment);
        if !payment.is_empty() || (!technique && controller == PLAYER_CONTROLLER) {
            let reason = if technique {
                GCG_REASON_USE_VEHICLE_SKILL
            } else {
                GCG_REASON_ATTACK
            };
            messages.push(Self::cost_dice_msg(controller, reason, payment));
        }
        self.consume_cost_discounts_full(
            controller,
            Some(attacker),
            None,
            Some(id),
            &skill.costs,
            Self::skill_cost_scopes(skill, technique),
            messages,
        );
        let used = if controller == PLAYER_CONTROLLER {
            &mut self.player_skills_used_this_round
        } else {
            &mut self.ai_skills_used_this_round
        };
        used.insert(id);
        self.execute_full_combat_skill(
            controller,
            id,
            skill,
            targets,
            charged,
            normal && switched,
            false,
            messages,
        );
        if technique && !self.finished {
            self.fire_timed_triggers(controller, "on_use_technique", Some(attacker), None, 0, messages);
        }
    }

    fn execute_gcg_switch(
        &mut self,
        controller: u32,
        index: usize,
        payment: Vec<u32>,
        messages: &mut Vec<ef::GCGMessage>,
    ) -> bool {
        let previous_index = self.active_idx_of(controller);
        let prev_guid = self.chars_of(controller)[previous_index].guid;
        self.prepared_skills.retain(|p| p.char_guid != prev_guid);
        Self::spend_dice(self.dice_of_mut(controller), &payment);
        let trigger_fast = self.check_and_consume_fast_switch(controller, messages);
        let previous = &mut self.chars_of_mut(controller)[previous_index];
        let passive_fast = previous.fast_switch_used < previous.fast_switch_limit;
        if passive_fast {
            previous.fast_switch_used += 1;
        }
        let player = controller == PLAYER_CONTROLLER;
        let event_fast = player && self.active_switch_effects.values().any(|(_, effect)| effect.fast);
        let fast = event_fast || passive_fast || trigger_fast;
        let reason = if fast {
            GCG_REASON_FAST_SWITCH
        } else {
            GCG_REASON_SWITCH
        };
        self.set_active_idx(controller, index);
        if player {
            self.player_just_switched = true;
        } else {
            self.ai_just_switched = true;
        }
        if !payment.is_empty() {
            messages.push(Self::cost_dice_msg(controller, reason, payment));
        }
        self.consume_cost_discounts(controller, Some(prev_guid), "switch", messages);
        let guid = self.chars_of(controller)[index].guid;
        messages.push(ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::SelectOnStage(ef::GCGMsgSelectOnStage {
                reason,
                controller_id: controller,
                card_guid: guid,
            })),
        });
        if player && !self.active_switch_effects.is_empty() {
            let used = std::mem::take(&mut self.active_switch_effects);
            messages.push(ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                    controller_id: controller,
                    card_guid_list: used.into_values().map(|(guid, _)| guid).collect(),
                    zone: GCG_ZONE_ON_STAGE,
                    reason: GCG_REASON_EFFECT,
                })),
            });
        }
        self.fire_timed_triggers(controller, "on_switch_in", Some(guid), None, 0, messages);
        self.fire_timed_triggers(
            Self::opponent_of(controller),
            "on_opponent_switch",
            Some(guid),
            None,
            0,
            messages,
        );
        fast
    }

    fn advance_after_player_pass(&mut self, followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>) {
        if self.queue_discover_phase_if_pending(followup) {
            return;
        }
        if !self.ai_passed {
            Self::queue_action_turn(AI_CONTROLLER, followup);
        }
        loop {
            if !self.finished
                && self.pending_die_switch
                && let Some(next) = self.first_living_player_character()
            {
                let mut replacement = Vec::new();
                self.resolve_player_defeat_switch(next, &mut replacement);
                followup.push((GCG_ACTION_SELECT_ON_STAGE, replacement));
            }
            if self.queue_discover_phase_if_pending(followup) {
                return;
            }
            if self.finished || self.ai_passed {
                break;
            }
            self.perform_ai_turn(followup);
            if self.queue_discover_phase_if_pending(followup) {
                return;
            }
        }
        self.advance_completed_round(followup);
    }

    fn advance_completed_round(&mut self, followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>) {
        if !self.finished && !self.round_end_effects_resolved {
            self.round_end_effects_resolved = true;
            let mut end = vec![Self::phase_change_msg(GCG_PHASE_END, GCG_PHASE_END, None)];
            self.resolve_gcg_end_phase(&mut end);
            if self.pending_die_switch
                && !self.finished
                && self.pending_discover.is_none()
                && let Some(next) = self.first_living_player_character()
            {
                self.resolve_player_defeat_switch(next, &mut end);
            }
            self.player_damage_foods.retain(|&(owner, _), (guid, effect)| {
                if effect.round_token_id.is_none() {
                    return true;
                }
                end.push(Self::remove_food_status(owner, *guid, GCG_REASON_DEFAULT));
                false
            });
            for (owner_card_guid, status) in std::mem::take(&mut self.player_satiety) {
                end.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::ModifyRemove(ef::GcgMsgModifyRemove {
                        controller_id: PLAYER_CONTROLLER,
                        owner_card_guid,
                        card_guid_list: vec![status],
                        reason: GCG_REASON_DEFAULT,
                    })),
                });
            }
            for (owner_card_guid, status) in std::mem::take(&mut self.ai_satiety) {
                end.push(ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::ModifyRemove(ef::GcgMsgModifyRemove {
                        controller_id: AI_CONTROLLER,
                        owner_card_guid,
                        card_guid_list: vec![status],
                        reason: GCG_REASON_DEFAULT,
                    })),
                });
            }
            self.player_action_cards_played_this_round = 0;
            self.ai_action_cards_played_this_round = 0;
            self.player_non_initial_played_this_round = 0;
            self.ai_non_initial_played_this_round = 0;
            self.player_skills_used_this_round.clear();
            self.ai_skills_used_this_round.clear();
            self.grant_extra_action = false;
            self.ai_grant_extra_action = false;
            followup.push((GCG_ACTION_NEXT_PHASE, end));
        }
        if self.queue_discover_phase_if_pending(followup) {
            return;
        }
        if !self.finished {
            self.draw_round_cards(followup);
            self.round = self.round.saturating_add(1);
            followup.push((
                GCG_ACTION_SEND_MESSAGE,
                vec![ef::GCGMessage {
                    message: Some(ef::GCGMessagePayload::DuelDataChange(ef::GCGMsgDuelDataChange {
                        round: self.round,
                    })),
                }],
            ));
            self.begin_roll(followup);
        }
    }

    fn mark_gcg_pass(&mut self, controller: u32, messages: &mut Vec<ef::GCGMessage>) {
        if !self.player_passed && !self.ai_passed {
            self.round_first_controller = controller;
        }
        if controller == PLAYER_CONTROLLER {
            self.player_passed = true;
        } else {
            self.ai_passed = true;
        }
        self.fire_timed_triggers(controller, "on_pass", None, None, 0, messages);
        self.fire_timed_triggers_either_side(Self::opponent_of(controller), "on_pass", None, None, 0, messages);
    }

    fn resolve_gcg_end_phase(&mut self, messages: &mut Vec<ef::GCGMessage>) {
        self.apply_end_phase_food_heals(messages);
        if !self.finished {
            self.apply_end_phase_summons(messages);
        }
        if !self.finished {
            self.run_end_phase_universal_hooks(messages);
        }
    }

    fn first_living_player_character(&self) -> Option<usize> {
        self.player_chars.iter().position(|character| character.hp > 0)
    }

    fn resolve_player_defeat_switch(&mut self, index: usize, messages: &mut Vec<ef::GCGMessage>) {
        self.player_active_idx = index;
        self.pending_die_switch = false;
        self.phase = GCG_PHASE_MAIN;
        let guid = self.player_chars[index].guid;
        messages.push(ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::SelectOnStage(ef::GCGMsgSelectOnStage {
                reason: GCG_REASON_DIE_ONSTAGE,
                controller_id: PLAYER_CONTROLLER,
                card_guid: guid,
            })),
        });
        self.fire_timed_triggers(PLAYER_CONTROLLER, "on_switch_in", Some(guid), None, 0, messages);
        self.fire_timed_triggers(AI_CONTROLLER, "on_opponent_switch", Some(guid), None, 0, messages);
    }

    fn complete_player_discover(
        &mut self,
        pending: &GcgPendingDiscover,
        chosen_guid: u32,
        chosen_card_id: u32,
        messages: &mut Vec<ef::GCGMessage>,
    ) -> PlayerDiscoverBoundary {
        self.phase = GCG_PHASE_MAIN;
        self.resolve_discover_choice(
            PLAYER_CONTROLLER,
            chosen_guid,
            chosen_card_id,
            pending.source_guid,
            pending.target_char_guid,
            &pending.mode,
            messages,
        );
        if self.finished {
            PlayerDiscoverBoundary::Finished
        } else if let Some(next) = &mut self.pending_discover {
            next.new_turn_after |= pending.new_turn_after;
            PlayerDiscoverBoundary::Discover
        } else if self.player_passed {
            PlayerDiscoverBoundary::AfterPass
        } else {
            let extra_act = std::mem::take(&mut self.grant_extra_action);
            let new_turn = pending.new_turn_after && !extra_act;
            PlayerDiscoverBoundary::Action {
                new_turn,
                handover: new_turn && !self.ai_passed,
            }
        }
    }

    fn switch_cost(&self) -> BTreeMap<String, u32> {
        self.switch_cost_for(PLAYER_CONTROLLER)
    }

    fn queue_player_costs(&self, followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>) {
        let active = &self.player_chars[self.player_active_idx];
        let frozen = self.is_character_frozen(PLAYER_CONTROLLER, active.guid);
        let mut skill_cost_list: Vec<_> = active
            .skills
            .iter()
            .filter_map(|&skill_id| {
                let skill = self.operation_skill(skill_id)?;
                self.resolve_skill_targets(PLAYER_CONTROLLER, &skill.choose_targets)?;
                let scopes: &[&str] = match skill.skill_tag.as_str() {
                    "A" => &["normal", "skill_any", "skill_or_talent"],
                    "E" => &["skill", "skill_any", "skill_or_talent"],
                    "Q" => &["burst", "skill_any", "skill_or_talent"],
                    _ => &["skill_any", "skill_or_talent"],
                };
                let discounted = self.compute_discounted_costs_full(
                    PLAYER_CONTROLLER,
                    Some(active.guid),
                    None,
                    None,
                    Some(skill_id),
                    &skill.costs,
                    scopes,
                );
                Some(ef::GcgSkillCostInfo {
                    skill_id,
                    cost_list: self.wire_costs(&discounted)?,
                })
            })
            .collect();
        for ef_card in &self.active_effects {
            if ef_card.controller_id == PLAYER_CONTROLLER && ef_card.owner_char_guid == Some(active.guid) {
                for &vsid in &ef_card.skills {
                    if !skill_cost_list.iter().any(|s| s.skill_id == vsid)
                        && let Some(skill) = self.operation_skill(vsid)
                        && self
                            .resolve_skill_targets(PLAYER_CONTROLLER, &skill.choose_targets)
                            .is_some()
                        && let Some(cost_list) = self.wire_costs(&self.compute_discounted_costs_full(
                            PLAYER_CONTROLLER,
                            Some(active.guid),
                            None,
                            None,
                            Some(vsid),
                            &skill.costs,
                            &["technique", "skill_any"],
                        ))
                    {
                        skill_cost_list.push(ef::GcgSkillCostInfo {
                            skill_id: vsid,
                            cost_list,
                        });
                    }
                }
            }
        }
        let play_card_cost_list: Vec<_> = self
            .player_hand
            .iter()
            .filter_map(|&card_guid| {
                let (card, costs) = self.hand_card_cost(card_guid)?;
                let scopes = self.card_cost_scopes(card.gcg_config_id);
                let char_for_card = self
                    .card_catalog
                    .get(&card.gcg_config_id)
                    .filter(|m| m.related_char_id != 0)
                    .and_then(|m| {
                        self.player_chars
                            .iter()
                            .find(|c| c.card_id == m.related_char_id && c.hp > 0)
                            .map(|c| c.guid)
                    })
                    .or(Some(active.guid));
                let discounted = self.compute_discounted_costs_full(
                    PLAYER_CONTROLLER,
                    char_for_card,
                    Some(card_guid),
                    Some(card.gcg_config_id),
                    None,
                    costs,
                    &scopes,
                );
                Some(ef::GcgPlayCardCostInfo {
                    card_id: card.gcg_config_id,
                    card_guid,
                    cost_list: self.wire_costs(&discounted)?,
                })
            })
            .collect();
        let enabled_skill_ids: Vec<_> = if frozen {
            Vec::new()
        } else {
            skill_cost_list.iter().map(|entry| entry.skill_id).collect()
        };
        let enabled_hand_card_ids: BTreeSet<_> = play_card_cost_list
            .iter()
            .filter_map(|entry| {
                if !self.has_card_play_handler(entry.card_id) {
                    return None;
                }
                self.hand_card_conditions_met(entry.card_id).then_some(entry.card_id)
            })
            .collect();
        let switch_cost_list = self.wire_costs(&self.switch_cost()).map_or_else(Vec::new, |cost_list| {
            self.player_chars
                .iter()
                .enumerate()
                .filter(|&(index, character)| index != self.player_active_idx && character.hp > 0)
                .map(|(_, character)| ef::GcgSwitchCostInfo {
                    card_guid: character.guid,
                    cost_list: cost_list.clone(),
                })
                .collect()
        });
        followup.push((
            GCG_ACTION_NOTIFY_COST,
            vec![ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::CostRevise(ef::GCGMsgCostRevise {
                    controller_id: PLAYER_CONTROLLER,
                    cost_revise: Some(ef::GcgCostReviseInfo {
                        is_can_attack: active.hp > 0 && !frozen,
                        skill_cost_list,
                        play_card_cost_list,
                        enabled_hand_card_ids: enabled_hand_card_ids.into_iter().collect(),
                        enabled_skill_ids,
                        switch_cost_list,
                    }),
                })),
            }],
        ));
    }

    fn enable_player_turn(
        &mut self,
        followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>,
        mut handover: bool,
        new_turn: bool,
    ) {
        if new_turn {
            let mut seen_preparations = BTreeSet::new();
            loop {
                let active_guid = self.player_chars[self.player_active_idx].guid;
                let Some(prepared) = self.prepared_skills.iter().find(|skill| skill.char_guid == active_guid)
                else {
                    break;
                };
                if !seen_preparations.insert((active_guid, prepared.skill_id, prepared.turns_remaining)) {
                    break;
                }
                let mut automatic = Vec::new();
                if !self.try_fire_prepared_skill(PLAYER_CONTROLLER, &mut automatic) {
                    break;
                }
                followup.push((
                    GCG_ACTION_NEXT_PHASE,
                    vec![Self::phase_change_msg(GCG_PHASE_MAIN, GCG_PHASE_MAIN, None)],
                ));
                followup.extend(automatic);
                if self.finished {
                    return;
                }
                let new_turn_after = !std::mem::take(&mut self.grant_extra_action);
                if let Some(discover) = self.pending_discover.as_mut() {
                    discover.new_turn_after = new_turn_after;
                    self.queue_discover_phase_if_pending(followup);
                    return;
                }
                if new_turn_after && !self.ai_passed {
                    Self::queue_action_turn(AI_CONTROLLER, followup);
                    self.perform_ai_turn(followup);
                }
                if self.finished {
                    return;
                }
                if self.pending_die_switch {
                    followup.push((
                        GCG_ACTION_NEXT_PHASE,
                        vec![Self::phase_change_msg(
                            GCG_PHASE_DIE,
                            GCG_PHASE_DIE,
                            Some(PLAYER_CONTROLLER),
                        )],
                    ));
                    return;
                }
                handover = true;
                if !new_turn_after {
                    break;
                }
            }
        }
        if !self.finished && !self.pending_die_switch && self.pending_discover.is_none() {
            let mut before_msgs = Vec::new();
            self.fire_before_action_triggers(PLAYER_CONTROLLER, &mut before_msgs);
            if !before_msgs.is_empty() {
                followup.push((GCG_ACTION_SEND_MESSAGE, before_msgs));
            }
            if self.finished {
                return;
            }
            if let Some(discover) = self.pending_discover.as_mut() {
                discover.new_turn_after = false;
                self.queue_discover_phase_if_pending(followup);
                return;
            }
            if self.pending_die_switch {
                followup.push((
                    GCG_ACTION_NEXT_PHASE,
                    vec![Self::phase_change_msg(
                        GCG_PHASE_DIE,
                        GCG_PHASE_DIE,
                        Some(PLAYER_CONTROLLER),
                    )],
                ));
                return;
            }
        }
        self.queue_player_costs(followup);
        if handover {
            Self::queue_action_turn(PLAYER_CONTROLLER, followup);
        } else {
            followup.push((GCG_ACTION_SEND_MESSAGE, vec![Self::update_player_input_msg(true)]));
        }
    }

    fn queue_action_turn(controller: u32, followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>) {
        followup.push((
            GCG_ACTION_NEXT_PHASE,
            vec![Self::phase_change_msg(GCG_PHASE_MAIN, GCG_PHASE_MAIN, Some(controller))],
        ));
    }

    fn perform_ai_turn(&mut self, followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>) {
        self.perform_ai_turn_smart(followup);
    }

    fn reroll_ai_dice(&mut self) {
        self.smart_reroll_ai_dice();
    }

    fn spend_dice(dice: &mut [i32], indices: &[u32]) {
        for &index in indices {
            dice[index as usize] = SPENT_DIE;
        }
    }

    fn cost_dice_msg(controller_id: u32, reason: i32, select_dice_index_list: Vec<u32>) -> ef::GCGMessage {
        ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::CostDice(ef::GCGMsgCostDice {
                controller_id,
                reason,
                select_dice_index_list,
            })),
        }
    }

    fn start_non_damage_skill(source: u32, skill_id: u32, messages: &mut Vec<ef::GCGMessage>) {
        Self::start_skill(source, skill_id, messages);
        messages.push(ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::NoDamageSkillResult(
                ef::GcgMsgNoDamageSkillResult {
                    skill_id,
                    detail_list: vec![ef::GcgDamageDetail {
                        card_guid: source,
                        skill_id,
                    }],
                },
            )),
        });
    }

    fn create_or_upgrade_hand_card(
        &mut self,
        controller: u32,
        _skill_id: u32,
        card_id: u32,
        upgrade: Option<GcgHandCardUpgrade>,
        messages: &mut Vec<ef::GCGMessage>,
    ) {
        let upgrade = upgrade.and_then(
            |GcgHandCardUpgrade {
                 card_id: upgraded_id,
                 token_id: token_type,
             }| {
                let candidates: Vec<_> = self
                    .duel_data
                    .card_list
                    .iter()
                    .enumerate()
                    .filter(|(_, card)| {
                        card.gcg_config_id == card_id && self.hand_of(controller).contains(&card.guid)
                    })
                    .map(|(index, _)| index)
                    .collect();
                let index = candidates.into_iter().choose(self.effect_rng())?;
                Some((index, upgraded_id, token_type))
            },
        );
        if let Some((index, upgraded_id, token_type)) = upgrade {
            let card = &mut Arc::make_mut(&mut self.duel_data).card_list[index];
            card.gcg_config_id = upgraded_id;
            card.id = upgraded_id;
            card.skill_id_list.clone_from(&self.created_card_skills[&upgraded_id]);
            let old_value = if let Some(token) = card.token_list.iter_mut().find(|token| token.key == token_type) {
                std::mem::replace(&mut token.value, upgraded_id)
            } else {
                card.token_list.push(ef::GcgToken {
                    key: token_type,
                    value: upgraded_id,
                });
                0
            };
            messages.push(Self::token_change(
                card.guid,
                token_type,
                GCG_REASON_EFFECT,
                old_value,
                upgraded_id,
            ));
            messages.push(ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::CardHenshin(ef::GcgMsgCardHenshin {
                    card: Some(card.clone()),
                })),
            });
        } else {
            let guid = self.next_card_guid;
            self.next_card_guid += 1;
            let card = ef::GcgCard {
                gcg_config_id: card_id,
                id: card_id,
                guid,
                controller_id: controller,
                is_show: controller == PLAYER_CONTROLLER,
                skill_id_list: self.created_card_skills[&card_id].clone(),
                ..Default::default()
            };
            Arc::make_mut(&mut self.duel_data).card_list.push(card.clone());
            self.hand_of_mut(controller).push(guid);
            messages.push(ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::NewCard(ef::GcgMsgNewCard { card: Some(card) })),
            });
            messages.push(ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::AddCards(ef::GCGMsgAddCards {
                    controller_id: controller,
                    card_guid_list: vec![guid],
                    zone: GCG_ZONE_HAND,
                    reason: GCG_REASON_EFFECT,
                    ..Default::default()
                })),
            });
        }
    }

    fn grant_element_damage_bonus(
        &mut self,
        controller: u32,
        bonus: &GcgElementDamageBonus,
        messages: &mut Vec<ef::GCGMessage>,
    ) {
        let key = (controller, bonus.card_id);
        if let Some((guid, existing)) = self.element_damage_bonuses.get_mut(&key) {
            let old = existing.usages;
            existing.usages = old.saturating_add(bonus.usages);
            messages.push(Self::token_change(
                *guid,
                bonus.token_id,
                GCG_REASON_EFFECT,
                old,
                existing.usages,
            ));
        } else {
            let token = ef::GcgToken {
                key: bonus.token_id,
                value: bonus.usages,
            };
            let guid = self.create_effect_card(
                controller,
                bonus.card_id,
                vec![token],
                bonus.skill_ids.clone(),
                messages,
            );
            self.element_damage_bonuses.insert(key, (guid, bonus.clone()));
            messages.push(ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::AddCards(ef::GCGMsgAddCards {
                    controller_id: controller,
                    card_guid_list: vec![guid],
                    zone: GCG_ZONE_ON_STAGE,
                    reason: GCG_REASON_EFFECT,
                    ..Default::default()
                })),
            });
        }
    }

    fn consume_element_damage_bonus(
        &mut self,
        controller: u32,
        element: Option<u32>,
        messages: &mut Vec<ef::GCGMessage>,
    ) -> u32 {
        let mut bonus = 0u32;
        self.element_damage_bonuses.retain(|&(owner, _), (guid, status)| {
            if owner != controller || element != Some(status.element) || status.usages == 0 {
                return true;
            }
            bonus = bonus.saturating_add(status.damage_bonus);
            let old = status.usages;
            status.usages -= 1;
            messages.push(Self::token_change(
                *guid,
                status.token_id,
                GCG_REASON_EFFECT,
                old,
                status.usages,
            ));
            if status.usages != 0 {
                return true;
            }
            messages.push(ef::GCGMessage {
                message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                    controller_id: owner,
                    card_guid_list: vec![*guid],
                    zone: GCG_ZONE_ON_STAGE,
                    reason: GCG_REASON_EFFECT,
                })),
            });
            false
        });
        bonus
    }

    fn start_skill(card_guid: u32, skill_id: u32, messages: &mut Vec<ef::GCGMessage>) {
        messages.push(ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::UseSkill(ef::GCGMsgUseSkill {
                card_guid,
                skill_id,
            })),
        });
    }

    fn finish_skill(
        attacker: &mut GcgCharState,
        skill_id: u32,
        skill: &GcgCombatSkill,
        messages: &mut Vec<ef::GCGMessage>,
    ) {
        let old_energy = attacker.energy;
        let energy_cost = skill
            .costs
            .get("GCG_COST_ENERGY")
            .copied()
            .or_else(|| skill.costs.get("GCG_COST_SPECIAL_ENERGY").copied())
            .or_else(|| skill.costs.get("GCG_COST_SKIRK_SPECIAL_ENERGY").copied())
            .unwrap_or(0);
        let gain = if attacker.is_special_energy {
            0
        } else {
            skill.energy_gain
        };
        attacker.energy = old_energy
            .saturating_sub(energy_cost)
            .saturating_add(gain)
            .min(attacker.max_energy);
        if old_energy != attacker.energy {
            messages.push(Self::token_change(
                attacker.guid,
                attacker.energy_token_id,
                GCG_REASON_ATTACK,
                old_energy,
                attacker.energy,
            ));
        }
        messages.push(ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::UseSkillEnd(ef::GCGMsgUseSkillEnd {
                card_guid: attacker.guid,
                skill_id,
            })),
        });
    }

    fn token_change(
        card_guid: u32,
        token_type: u32,
        reason: i32,
        old_value: u32,
        new_value: u32,
    ) -> ef::GCGMessage {
        ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::TokenChange(ef::GCGMsgTokenChange {
                card_guid,
                token_type,
                reason,
                old_value,
                new_value,
            })),
        }
    }

    fn begin_roll(&mut self, followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>) {
        self.phase = GCG_PHASE_REROLL;
        self.player_passed = false;
        self.ai_passed = false;
        self.round_end_effects_resolved = false;
        for character in self.player_chars.iter_mut().chain(&mut self.ai_chars) {
            character.fast_switch_used = 0;
        }
        let element = self.player_chars[self.player_active_idx].element_face;

        self.player_dice = roll_dice(&mut self.effect_rng, ROUND_DICE_COUNT, element);
        self.apply_roll_phase_guarantees(PLAYER_CONTROLLER);
        self.ai_dice = roll_dice(&mut self.effect_rng, ROUND_DICE_COUNT, None);
        self.reroll_ai_dice();
        self.apply_roll_phase_guarantees(AI_CONTROLLER);
        followup.push((
            GCG_ACTION_NEXT_PHASE,
            vec![Self::phase_change_msg(
                GCG_PHASE_DICE,
                GCG_PHASE_DICE,
                (!self.separate_reroll_phase).then_some(PLAYER_CONTROLLER),
            )],
        ));
        let mut roll = self.round_dice_messages();
        if self.separate_reroll_phase {
            roll.push(Self::phase_change_msg(
                GCG_PHASE_REROLL,
                GCG_PHASE_DICE,
                Some(PLAYER_CONTROLLER),
            ));
        }
        followup.push((GCG_ACTION_ROLL, roll));
    }

    fn draw_round_cards(&mut self, followup: &mut Vec<(i32, Vec<ef::GCGMessage>)>) {
        let Some(round_draw_count) = self.round_draw_count else {
            return;
        };
        let mut messages = Vec::new();
        for controller in [PLAYER_CONTROLLER, AI_CONTROLLER] {
            let drawn = {
                let (hand, pile) = if controller == PLAYER_CONTROLLER {
                    (&mut self.player_hand, &mut self.player_draw_pile)
                } else {
                    (&mut self.opponent_hand, &mut self.opponent_draw_pile)
                };
                let space = MAX_HAND_SIZE.saturating_sub(hand.len());
                let count = round_draw_count.min(space).min(pile.len());
                if count != 0 {
                    let d: Vec<_> = pile.drain(..count).collect();
                    hand.extend_from_slice(&d);
                    d
                } else {
                    Vec::new()
                }
            };
            if !drawn.is_empty() {
                let drawn_count = drawn.len();
                messages.push(Self::move_cards_msg(
                    controller,
                    GCG_ZONE_DECK,
                    GCG_ZONE_HAND,
                    GCG_REASON_DEFAULT,
                    drawn,
                ));
                let opp = Self::opponent_of(controller);
                for _ in 0..drawn_count {
                    if self.finished {
                        break;
                    }
                    self.fire_timed_triggers(controller, "on_draw_card", None, None, 0, &mut messages);
                    self.fire_timed_triggers(opp, "on_opponent_draw", None, None, 0, &mut messages);
                }
            }
        }
        if !messages.is_empty() {
            followup.push((GCG_ACTION_DRAW, messages));
        }
    }

    fn round_dice_messages(&self) -> Vec<ef::GCGMessage> {
        [
            (PLAYER_CONTROLLER, self.player_dice.clone()),
            (AI_CONTROLLER, Vec::new()),
        ]
        .into_iter()
        .map(|(controller_id, dice_side_list)| ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::DiceRoll(ef::GCGMsgDiceRoll {
                controller_id,
                dice_num: ROUND_DICE_COUNT as u32,
                dice_side_list,
            })),
        })
        .collect()
    }

    fn opening_field_update(
        cards: &[ef::GcgCard],
        controller_id: u32,
        characters: &[GcgCharState],
        hand: &[u32],
        deck_card_num: usize,
    ) -> ef::GCGMessage {
        ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::FieldUpdate(ef::GCGMsgFieldUpdate {
                controller_id,
                deck_card_num: deck_card_num as u32,
                character_zone: Some(ef::GcgZone {
                    card_list: characters.iter().map(|card| card.guid).collect(),
                }),
                hand_zone: Some(ef::GcgZone {
                    card_list: hand.to_vec(),
                }),
                assist_zone: Some(ef::GcgZone::default()),
                summon_zone: Some(ef::GcgZone::default()),
                on_stage_zone: Some(ef::GcgZone::default()),
                card_list: cards
                    .iter()
                    .filter(|card| card.controller_id == controller_id)
                    .cloned()
                    .collect(),
                ..Default::default()
            })),
        }
    }

    fn phase_change_msg(phase: i32, main_phase: i32, controller: Option<u32>) -> ef::GCGMessage {
        let allow_controller_list = controller
            .into_iter()
            .map(|key| bf::Uint32Pair { key, value: 1 })
            .collect();
        ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::PhaseChange(ef::GCGMsgPhaseChange {
                discover_detail: None,
                phase_group: main_phase,
                allow_controller_list,
                phase_type: phase,
            })),
        }
    }

    fn remove_played_card(guid: u32, zone: i32) -> ef::GCGMessage {
        ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::RemoveCards(ef::GCGMsgRemoveCards {
                card_guid_list: vec![guid],
                controller_id: PLAYER_CONTROLLER,
                zone,
                reason: GCG_REASON_PLAY_CARD,
            })),
        }
    }

    fn move_cards_msg(
        controller_id: u32,
        source_zone: i32,
        destination_zone: i32,
        reason: i32,
        card_guid_list: Vec<u32>,
    ) -> ef::GCGMessage {
        ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::MoveCard(ef::GCGMsgMoveCard {
                controller_id,
                source_zone,
                destination_zone,
                reason,
                card_guid_list,
            })),
        }
    }

    fn update_player_input_msg(allowed: bool) -> ef::GCGMessage {
        ef::GCGMessage {
            message: Some(ef::GCGMessagePayload::UpdateController(ef::GCGMsgUpdateController {
                allow_controller_list: vec![bf::Uint32Pair {
                    key: PLAYER_CONTROLLER,
                    value: u32::from(allowed),
                }],
            })),
        }
    }
}
