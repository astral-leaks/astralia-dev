#![allow(unused_variables, dead_code)]
use astralia_protocol::canonical::{self as cn, extended_features as ef};
use prost::Message;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub(crate) fn home_arrangement(state: &ExtendedFeatureState, scene: u32) -> Option<ef::HomeSceneArrangementInfo> {
    let defaults = cn::maps::home_arrangement(scene);
    let mut info = state
        .home_arrangements
        .get(&scene)
        .cloned()
        .or_else(|| defaults.clone())?;
    if let Some(defaults) = defaults {
        let house = info
            .main_house
            .as_ref()
            .filter(|house| house.id != 0)
            .or(defaults.main_house.as_ref())
            .cloned();
        let house_already_placed = house.as_ref().is_some_and(|house| {
            info.blocks
                .iter()
                .flat_map(|block| &block.furniture)
                .any(|item| item.id == house.id && item.position == house.position)
        });
        for mut block in defaults.blocks {
            if !block.furniture.is_empty() {
                if house_already_placed {
                    block.furniture.clear();
                } else if let Some(house) = &house {
                    for placement in &mut block.furniture {
                        if placement.id != house.id || placement.position != house.position {
                            placement.id = house.id;
                            placement.position = house.position.clone();
                            placement.rotation = house.rotation.clone();
                        }
                    }
                }
            }
            if let Some(existing) = info.blocks.iter_mut().find(|existing| existing.id == block.id) {
                existing.unlocked = true;
                existing.furniture.extend(block.furniture);
            } else {
                info.blocks.push(block);
            }
        }
        info.main_house = house;
        info.born_pos = info.born_pos.or(defaults.born_pos);
        info.born_rot = info.born_rot.or(defaults.born_rot);
    }
    info.bgm_id = state.home_bgm_id;
    Some(info)
}

#[derive(Debug, Clone, Default)]
pub struct ExtendedFeatureState {
    pub gacha_wish_target: BTreeMap<u32, u32>,
    pub gacha_wish_by_banner: BTreeMap<(u32, u32), (u32, u32)>,
    pub watcher_progress: BTreeMap<u32, u32>,
    pub completed_cutscenes: BTreeSet<u32>,
    pub wood_harvest_count: u32,
    pub active_blossom_refresh: u32,
    pub active_death_zone: u32,
    pub player_born_avatar: u32,
    pub player_born_nickname: String,
    pub seen_local_legends: BTreeSet<u32>,
    pub claimed_activity_watchers: BTreeSet<u32>,
    pub claimed_beyond_watchers: BTreeSet<u32>,
    pub cleared_activity_banners: BTreeSet<u32>,
    pub home_hall_bgm: u32,
    pub home_hall_tags: Vec<u32>,
    pub liked_ice_creatures: BTreeMap<u64, u32>,
    pub renamed_avatars: BTreeMap<u32, String>,
    pub unlocked_coop_chapters: BTreeSet<u32>,
    pub favorite_lan_v6_cards: BTreeSet<u64>,
    pub stored_ugc_guids: BTreeSet<u64>,
    pub beyond_hall_auth_mode: i32,
    pub beyond_hall_passcode: u64,
    pub monster_chess_artifacts: BTreeMap<u32, u32>,
    pub monster_chess_cards: BTreeSet<u32>,
    pub monster_chess_flag_id: u32,
    pub odette_schedule_id: u32,
    pub unlocked_tps_accessories: BTreeSet<u32>,
    pub nav_link_create_count: u32,
    pub muted_uids: BTreeSet<u32>,
    pub chat_targets: BTreeMap<u32, (u64, u32)>,
    pub private_chat_log: BTreeMap<u32, Vec<ef::ChatInfo>>,
    pub tracked_investigation_monsters: BTreeMap<u32, String>,
    pub tarot_bgm_id: u32,
    pub worker_notebook_values: BTreeMap<u32, u32>,
    pub reunion_brief_ids: BTreeSet<u32>,
    pub claimed_reunion_days: BTreeSet<u32>,
    pub bird_pinball_best_scores: BTreeMap<u32, u32>,
    pub shooting_records: BTreeMap<u32, u32>,
    pub training_guide_flags: BTreeMap<(u32, u32), bool>,
    pub tps_reward_config_id: u32,
    pub tps_last_restart_level: u32,
    pub pvp_defense_regions: BTreeMap<u32, u32>,
    pub equipped_tps_weapons: BTreeMap<u64, Vec<u64>>,
    pub gacha_daily_times: u32,
    pub gacha_random: u32,
    pub deleted_mail_ids: BTreeSet<u32>,
    pub claimed_mail_ids: BTreeSet<u32>,
    pub client_game_time: u32,
    pub beyond_gacha_daily_times: u32,
    pub beyond_notice_flag: bool,
    pub beyond_info_flag: bool,
    pub beyond_window_delta: i32,
    pub beyond_recommend_levels: Vec<u64>,
    pub beyond_preferred_rankings: BTreeMap<u64, u32>,
    pub beyond_purchased_dlcs: BTreeSet<u32>,
    pub puzzle_fighter_skills: BTreeMap<u32, u32>,
    pub module_flag: bool,
    pub reliquary_set_schemes: BTreeMap<u32, Vec<ef::ReliquaryLockScheme>>,
    pub reliquary_default_schemes_open: BTreeMap<u32, bool>,
    pub reliquary_lock_general_options: BTreeMap<u32, bool>,
    pub glasses_chat_progress: BTreeMap<u32, (u32, Vec<u32>)>,
    pub home_arrangements: BTreeMap<u32, ef::HomeSceneArrangementInfo>,
    pub week_active_selections: BTreeMap<u32, u32>,
    pub home_bgm_id: u32,
    pub home_fish_farming: BTreeMap<(u32, u32), Vec<u32>>,
    pub furniture_make_history: Vec<(u32, u32)>,
    pub channel_chat_log: BTreeMap<u32, Vec<ef::PlayerChatInfo>>,
    pub stranger_chat_log: BTreeMap<u32, Vec<ef::PlayerChatInfo>>,
    pub active_candidate_dungeon: u32,
    pub candidate_ready: bool,
    pub active_music_beatmap: u32,
    pub active_fireworks_scheme: Option<ef::FireworksLaunchSchemeData>,
    pub fireworks_reforms: BTreeMap<u32, ef::FireworksReformData>,
    pub weather_area_values: BTreeMap<u32, String>,
    pub gadget_level_tags: BTreeMap<u32, u32>,
    pub scene_dynamic_tags: BTreeSet<u32>,
    pub weather_wizard_shield: u32,
    pub completed_trial_avatars: BTreeSet<u32>,
    pub completed_mist_trials: BTreeSet<u32>,
    pub ugc_dungeons: BTreeMap<u64, u32>,
    pub published_ugc_dungeons: BTreeSet<u64>,
    pub next_entity_id: u32,
    pub claimed_world_watchers: BTreeSet<u32>,
    pub dispatched_reset_levels: BTreeSet<u32>,
    pub beyond_flag: bool,
    pub beyond_free_dlcs: BTreeSet<(u64, u32)>,
    pub saved_ugc_games: BTreeMap<u64, i32>,
    pub tier_scores: BTreeMap<u64, i64>,
    pub subscribed_levels: BTreeMap<u32, bool>,
    pub draft_agreements: BTreeMap<u32, bool>,
    pub completed_levels: BTreeSet<u32>,
    pub score_history: Vec<u32>,
    pub puzzle_restarts: BTreeMap<u32, u32>,
    pub cart_op_count: u32,
    pub active_activity_speed: u32,
    pub tower_skip_reward_taken: bool,
    pub seen_tutorials: BTreeSet<u32>,
    pub selected_ice_creatures: Vec<u32>,
    pub ice_creature_npcs: BTreeMap<u64, Vec<u32>>,
    pub ice_creature_batch_likes: BTreeMap<u64, u32>,
    pub cancelled_coop_chapters: BTreeSet<u32>,
    pub active_hunting_offers: BTreeMap<u32, (u32, u32)>,
    pub cleared_home_group_records: BTreeSet<u32>,
    pub destroyed_quest_entities: BTreeSet<u32>,
    pub destroyed_quest_npcs: BTreeSet<(u32, u32)>,
    pub quest_content_progress: BTreeMap<(u32, u32), u32>,
    pub claimed_fashion_welfare: BTreeSet<u32>,
    pub committed_ley_challenges: Vec<u32>,
    pub selected_tower_level: u32,
    pub selected_role_combat_id: u32,
    pub selected_char_master_level: u32,
    pub selected_tps_trial_id: u32,
    pub shared_photo_galleries: BTreeSet<u32>,
    pub photographed_positions: BTreeSet<u32>,
    pub completed_activity_tutorials: BTreeSet<(u32, u32)>,
    pub last_resin_cost: (u32, i32),
    pub last_revive_props_avatar: u64,
    pub seeker_detector_loads: BTreeMap<u32, bool>,
    pub clue_shop_exchanges: BTreeSet<u32>,
    pub selected_gcg_match_level: u32,
    pub selected_gcg_arena_schedule: u32,
    pub batch_weapon_locks: BTreeMap<u64, bool>,
    pub homeworld_bgm_id: u32,
    pub prepared_fish_pool_id: u32,
    pub selected_music_basic_id: u32,
    pub previewed_char_master_level: u32,
    pub accepted_hunting_v2_offers: BTreeMap<(u32, u32), u32>,
    pub coop_challenge_v2_buff_bar_visible: bool,
    pub unlocked_quest_events_items: BTreeSet<u32>,
    pub last_mp_join_target_uid: u32,
    pub dungeon_change_config_id: u32,
    pub last_dungeon_entity_req: (u32, u32),
    pub starred_ugc_dungeons: BTreeMap<u64, u32>,
    pub zoo_gacha_pulls: Vec<u32>,
    pub beyond_gacha_wishes: BTreeMap<u32, (u32, u32, bool)>,
    pub subscribed_beyond_creator_levels: BTreeSet<u32>,
    pub beyond_social_likes: BTreeMap<u32, u32>,
    pub deleted_beyond_gift_txs: BTreeSet<String>,
    pub beyond_ready_configs: BTreeMap<u32, bool>,
    pub friend_rank_public_flags: BTreeMap<u32, bool>,
    pub furniture_make_slots: Vec<ef::FurnitureMakeDataEntry>,
    pub editmode_config_id: u32,
    pub custom_gadget_trees: BTreeMap<u32, ef::CustomGadgetTreeInfo>,
    pub seeker_marks: BTreeMap<u32, (u32, bool)>,
    pub stage_result_cases: BTreeMap<u32, (u32, bool)>,
    pub drift_bottle_throws: u32,
    pub drift_bottle_replies: BTreeMap<u64, u32>,
    pub weapon_staff_picks: BTreeMap<u64, BTreeSet<u32>>,
    pub selected_team_avatar_guids: Vec<u64>,
    pub created_costumes: BTreeMap<u32, (u32, String, u32)>,
    pub costume_wall_flags: (bool, bool, bool, bool),
    pub unlocked_config_ids: BTreeSet<u32>,
    pub lan_v5_liked_cards: BTreeMap<u64, (u32, bool)>,
    pub lan_v6_liked_cards: BTreeSet<u64>,
    pub lan_v6_created_cards: u32,
    pub gcg_server_setting: bool,
    pub gcg_active_challenge: Option<(u32, u32, i32)>,
    pub gcg_current_deck_id: u32,
    pub gcg_checked_share_codes: Vec<String>,
    pub instrumental_ensemble_type: u32,
    pub focused_parent_quests: BTreeSet<u32>,
    pub effigy_v6_buff_flag: bool,
    pub aquarium_unlocked_techs: BTreeSet<u32>,
    pub aquarium_finished_tasks: BTreeSet<u32>,
    pub deployed_themepark_employees: BTreeSet<u32>,
    pub auto_chess_equips: BTreeMap<u64, u64>,
    pub saved_ugc_deployments: BTreeSet<u64>,
    pub tps_defense_deck: Vec<u32>,
    pub tps_defense_level_id: u32,
    pub tps_defense_grid: BTreeMap<u32, u32>,
    pub tps_mercenaries_level_id: u32,
    pub tps_mercenaries_team_guids: Vec<u64>,
    pub tps_mercenaries_rank_id: u32,
    pub tps_cover_teleports: u32,
    pub shooting_active_level: (u32, u32),
    pub role_combat_team: Vec<u32>,
    pub role_combat_cards: Vec<(u32, u32)>,
    pub role_combat_tarot_id: u32,
    pub role_combat_tarot_exchanges: BTreeSet<u32>,
    pub tower_active_level: u32,
    pub tower_settled_levels: Vec<u32>,
    pub gcg_share_code: String,
    pub gcg_arena_started: bool,
    pub gcg_watch_permit: (bool, bool),
    pub home_scene_loaded: bool,
    pub camera_scene_active: bool,
    pub photo_success_count: u32,
    pub unlocked_vehicle_points: BTreeSet<(u32, u32)>,
    pub opened_chests: BTreeSet<u64>,
    pub tothemoon_obstacles: BTreeSet<i32>,
    pub beyond_created_traders: BTreeSet<u32>,
    pub beyond_avatar_costumes: BTreeMap<u64, (u32, u32)>,
    pub beyond_hall_deployed: bool,
    pub beyond_profile_selection: (u32, u32, String, String),
    pub ugc_active_buffs: Vec<u32>,
    pub ugc_exhibition_guids: Vec<u64>,
    pub char_master_unlocked_keys: BTreeSet<u32>,
    pub wearing_headphones: bool,
    pub shielded_chat_channels: BTreeSet<u32>,
    pub aquarium_decos: BTreeMap<u32, u32>,
    pub auto_chess_bought_items: Vec<u32>,
    pub auto_chess_sold_guids: BTreeSet<u32>,
    pub diversity_battle_choice: (u32, u32, u32),
    pub prefs_applied: bool,
}

fn build_gameplay_recommendation_rsp(req: &ef::GetGameplayRecommendationReq) -> ef::GetGameplayRecommendationRsp {
    let loaded = astralia_protocol::canonical::profile_resources::loaded();
    let requested_elem = req
        .element_reliquary_request
        .as_ref()
        .map(|r| r.element_type)
        .or_else(|| req.element_reliquary_set_request.as_ref().map(|r| r.element_type))
        .or_else(|| req.element_weapon_request.as_ref().map(|r| r.element_type))
        .unwrap_or(0);
    let requested_depot = req
        .skill_request
        .as_ref()
        .map(|r| r.skill_depot_id)
        .filter(|&d| d != 0)
        .or_else(|| crate::basic_features::artifact_recommendation_depot(req.avatar_id, requested_elem))
        .unwrap_or(0);
    let rec = loaded.as_deref().and_then(|r| {
        if requested_depot != 0 {
            r.artifact_recommends_by_depot
                .get(&(req.avatar_id, requested_depot))
                .or_else(|| r.artifact_recommends.get(&req.avatar_id))
        } else {
            r.artifact_recommends.get(&req.avatar_id)
        }
    });

    let catalog = astralia_protocol::resource::catalogs::artifacts_catalog();
    let mains = loaded
        .as_ref()
        .map(|res| crate::basic_features::artifact_recommendation_mains(rec, &res.artifact_set_relics, catalog));
    let build_main_props = |equip_type: u32| -> Vec<ef::GameplayRecommendationReliquaryMainPropData> {
        let props = mains
            .as_ref()
            .and_then(|mains| {
                mains
                    .iter()
                    .find(|(slot, _)| *slot == equip_type)
                    .map(|(_, props)| *props)
            })
            .unwrap_or_default();
        props
            .iter()
            .enumerate()
            .map(|(idx, &main_prop_id)| ef::GameplayRecommendationReliquaryMainPropData {
                main_prop_id,
                permillage: crate::basic_features::artifact_main_stat_weight(idx),
            })
            .collect()
    };

    let build_relic_entries = |equip_type: u32| -> Vec<ef::ReliquaryRelicEntry> {
        let (Some(r), Some(res)) = (rec, loaded.as_deref()) else {
            return Vec::new();
        };
        let Some(slot_idx) = equip_type.checked_sub(1).map(|i| i as usize) else {
            return Vec::new();
        };
        if slot_idx >= 5 {
            return Vec::new();
        }
        let weights: [u32; 3] = [550, 300, 150];
        r.sets
            .iter()
            .take(3)
            .enumerate()
            .filter_map(|(idx, set_id)| {
                let piece_id = res
                    .artifact_set_relics
                    .get(set_id)
                    .and_then(|pieces| pieces.get(slot_idx).copied())
                    .filter(|&id| id != 0)?;
                Some(ef::ReliquaryRelicEntry {
                    reliquary_config_id: piece_id,
                    rate: *weights.get(idx).unwrap_or(&150),
                })
            })
            .collect()
    };

    let build_rel_sets = || -> Vec<ef::ReliquaryData> {
        let Some(r) = rec else {
            return Vec::new();
        };
        let entries: HashMap<_, _> = mains
            .as_ref()
            .map_or_else(HashMap::new, |mains| {
                crate::basic_features::artifact_quick_equip_weights(req.avatar_id, mains, catalog.options)
            })
            .into_iter()
            .map(|(slot, reliquary_value_map)| (slot, ef::ReliquaryEntry { reliquary_value_map }))
            .collect();
        let (primary, secondary) = crate::basic_features::artifact_substat_priorities(r);
        crate::basic_features::artifact_recommendation_sets(r, None)
            .into_iter()
            .zip([550, 300, 150])
            .map(|(reliquary_value_map, permillage)| ef::ReliquaryData {
                reliquary_entry_map: entries.clone(),
                reliquary_set_id_list: primary.to_vec(),
                reliquary_value_map,
                append_prop_type_list: secondary.to_vec(),
                permillage,
            })
            .collect()
    };

    let build_weapons = || -> Vec<ef::GameplayRecommendationWeaponUseData> {
        let Some(r) = rec else {
            return Vec::new();
        };
        r.weapons
            .iter()
            .take(6)
            .enumerate()
            .map(|(idx, &wid)| ef::GameplayRecommendationWeaponUseData {
                source: 1,
                tps_weapon_id: wid,
                data_value: match idx {
                    0 | 1 => 3,
                    2 | 3 => 2,
                    _ => 1,
                },
            })
            .collect()
    };

    let skill_ids = rec.map(|r| r.talents.clone()).unwrap_or_default();
    let default_depot = rec.map(|r| r.skill_depot_id).unwrap_or(0);

    let mut rsp = ef::GetGameplayRecommendationRsp {
        retcode: 0,
        r#type: req.r#type,
        avatar_id: req.avatar_id,
        ..Default::default()
    };
    if let Some(sr) = &req.skill_request {
        rsp.skill_response = Some(ef::GameplayRecommendationSkillResponse {
            skill_id_list: skill_ids,
            skill_depot_id: if sr.skill_depot_id != 0 {
                sr.skill_depot_id
            } else {
                default_depot
            },
        });
    } else if let Some(rr) = &req.reliquary_request {
        rsp.reliquary_response = Some(ef::GameplayRecommendationReliquaryResponse {
            reliquary_relic_entry_list: build_relic_entries(rr.equip_type),
            equip_type: rr.equip_type,
            main_prop_data_list: build_main_props(rr.equip_type),
        });
    } else if let Some(err) = &req.element_reliquary_request {
        rsp.element_reliquary_response = Some(ef::GameplayRecommendationElementReliquaryResponse {
            main_prop_data_list: build_main_props(err.equip_type),
            equip_type: err.equip_type,
            element_type: err.element_type,
            reliquary_relic_entry_list: build_relic_entries(err.equip_type),
        });
    } else if req.reliquary_set_request.is_some() {
        rsp.reliquary_set_response = Some(ef::GameplayRecommendationReliquarySetResponse {
            reliquary_data_list: build_rel_sets(),
        });
    } else if let Some(ers) = &req.element_reliquary_set_request {
        rsp.element_reliquary_set_response = Some(ef::GameplayRecommendationElementReliquarySetResponse {
            element_type: ers.element_type,
            reliquary_data_list: build_rel_sets(),
        });
    } else if req.weapon_request.is_some() {
        rsp.weapon_response = Some(ef::GameplayRecommendationWeaponResponse {
            weapon_list: build_weapons(),
        });
    } else if let Some(ewr) = &req.element_weapon_request {
        rsp.element_weapon_response = Some(ef::GameplayRecommendationElementWeaponResponse {
            element_type: ewr.element_type,
            weapon_list: build_weapons(),
        });
    } else {
        match req.r#type {
            1 => {
                rsp.skill_response = Some(ef::GameplayRecommendationSkillResponse {
                    skill_id_list: skill_ids,
                    skill_depot_id: default_depot,
                });
            }
            2 => {
                rsp.reliquary_response = Some(ef::GameplayRecommendationReliquaryResponse {
                    reliquary_relic_entry_list: build_relic_entries(3),
                    equip_type: 3,
                    main_prop_data_list: build_main_props(3),
                });
            }
            3 => {
                rsp.element_reliquary_response = Some(ef::GameplayRecommendationElementReliquaryResponse {
                    main_prop_data_list: build_main_props(3),
                    equip_type: 3,
                    element_type: 0,
                    reliquary_relic_entry_list: build_relic_entries(3),
                });
            }
            4 => {
                rsp.reliquary_set_response = Some(ef::GameplayRecommendationReliquarySetResponse {
                    reliquary_data_list: build_rel_sets(),
                });
            }
            5 => {
                rsp.element_reliquary_set_response = Some(ef::GameplayRecommendationElementReliquarySetResponse {
                    element_type: 0,
                    reliquary_data_list: build_rel_sets(),
                });
            }
            6 => {
                rsp.weapon_response = Some(ef::GameplayRecommendationWeaponResponse {
                    weapon_list: build_weapons(),
                });
            }
            7 => {
                rsp.element_weapon_response = Some(ef::GameplayRecommendationElementWeaponResponse {
                    element_type: 0,
                    weapon_list: build_weapons(),
                });
            }
            _ => {}
        }
    }
    rsp
}

impl ExtendedFeatureState {
    fn alloc_entity(&mut self) -> u32 {
        self.next_entity_id = self.next_entity_id.wrapping_add(1).max(1);
        0x4200_0000 | (self.next_entity_id & 0x00ff_ffff)
    }
}

fn home_bgm_available(id: u32) -> bool {
    cn::profile_resources::loaded().is_some_and(|profile| {
        profile
            .extended_gameplay
            .as_ref()
            .is_some_and(|data| data.home_bgm_ids.contains(&id))
    })
}

pub(crate) fn fireworks_launch_data(state: &ExtendedFeatureState) -> ef::FireworksLaunchDataNotify {
    ef::FireworksLaunchDataNotify {
        last_use_scheme_id: state
            .active_fireworks_scheme
            .as_ref()
            .map_or(0, |scheme| scheme.scheme_id),
        scheme_data_list: state.active_fireworks_scheme.iter().cloned().collect(),
    }
}

pub fn handle_extended_packet(
    state: &mut ExtendedFeatureState,
    cmd: u16,
    body: &[u8],
) -> Option<Vec<(u16, Vec<u8>)>> {
    match cmd {
        ef::CHECK_GROUP_REPLACED_REQ => {
            let req = ef::CheckGroupReplacedReq::decode(body).unwrap_or_default();
            let rsp = ef::CheckGroupReplacedRsp {
                replaced_group_id_list: Default::default(),
                retcode: 0,
            };
            Some(vec![(ef::CHECK_GROUP_REPLACED_RSP, rsp.encode_to_vec())])
        }
        ef::CREATE_VEHICLE_REQ => {
            let req = ef::CreateVehicleReq::decode(body).unwrap_or_default();
            let rsp = ef::CreateVehicleRsp {
                entity_id: state.alloc_entity(),
                vehicle_id: req.vehicle_id,
                retcode: 0,
            };
            Some(vec![(ef::CREATE_VEHICLE_RSP, rsp.encode_to_vec())])
        }
        ef::EXECUTE_GROUP_TRIGGER_REQ => {
            let req = ef::ExecuteGroupTriggerReq::decode(body).unwrap_or_default();
            let rsp = ef::ExecuteGroupTriggerRsp {
                retcode: 0,
                param_list: Default::default(),
                source_name: req.source_name,
            };
            Some(vec![(ef::EXECUTE_GROUP_TRIGGER_RSP, rsp.encode_to_vec())])
        }
        ef::ASYNC_GADGET_DESTROY_REQ => {
            let req = ef::AsyncGadgetDestroyReq::decode(body).unwrap_or_default();
            let rsp = ef::AsyncGadgetDestroyRsp {
                retcode: 0,
                gadget_guid_list: req.gadget_guid_list,
            };
            Some(vec![(ef::ASYNC_GADGET_DESTROY_RSP, rsp.encode_to_vec())])
        }
        ef::SCENE_CREATE_ENTITY_REQ => {
            let req = ef::SceneCreateEntityReq::decode(body).unwrap_or_default();
            let rsp = ef::SceneCreateEntityRsp {
                entity_id: state.alloc_entity(),
                retcode: 0,
            };
            Some(vec![(ef::SCENE_CREATE_ENTITY_RSP, rsp.encode_to_vec())])
        }
        ef::USE_TREASURE_KEY_REQ => {
            let req = ef::UseTreasureKeyReq::decode(body).unwrap_or_default();
            let rsp = ef::UseTreasureKeyRsp { retcode: 0 };
            Some(vec![(ef::USE_TREASURE_KEY_RSP, rsp.encode_to_vec())])
        }
        ef::USE_MIRACLE_RING_REQ => {
            let req = ef::UseMiracleRingReq::decode(body).unwrap_or_default();
            let rsp = ef::UseMiracleRingRsp {
                retcode: 0,
                miracle_ring_op_type: req.miracle_ring_op_type,
            };
            Some(vec![(ef::USE_MIRACLE_RING_RSP, rsp.encode_to_vec())])
        }
        ef::MIRACLE_RING_DELIVER_ITEM_REQ => {
            let req = ef::MiracleRingDeliverItemReq::decode(body).unwrap_or_default();
            let rsp = ef::MiracleRingDeliverItemRsp {
                gadget_id: req.gadget_id,
                retcode: 0,
                gadget_entity_id: req.gadget_entity_id,
            };
            Some(vec![(ef::MIRACLE_RING_DELIVER_ITEM_RSP, rsp.encode_to_vec())])
        }
        ef::MIRACLE_RING_TAKE_REWARD_REQ => {
            let req = ef::MiracleRingTakeRewardReq::decode(body).unwrap_or_default();
            let rsp = ef::MiracleRingTakeRewardRsp { retcode: 0 };
            Some(vec![(ef::MIRACLE_RING_TAKE_REWARD_RSP, rsp.encode_to_vec())])
        }
        ef::PROJECTOR_OPTION_REQ => {
            let req = ef::ProjectorOptionReq::decode(body).unwrap_or_default();
            let rsp = ef::ProjectorOptionRsp {
                op_type: req.op_type,
                entity_id: req.entity_id,
                retcode: 0,
            };
            Some(vec![(ef::PROJECTOR_OPTION_RSP, rsp.encode_to_vec())])
        }
        ef::SEE_LOCAL_LEGEND_REQ => {
            let req = ef::SeeLocalLegendReq::decode(body).unwrap_or_default();
            state.seen_local_legends.insert(req.local_legend_id);
            let rsp = ef::SeeLocalLegendRsp {
                local_legend_id: req.local_legend_id,
                retcode: 0,
            };
            Some(vec![(ef::SEE_LOCAL_LEGEND_RSP, rsp.encode_to_vec())])
        }
        ef::PROUD_SKILL_UPGRADE_REQ => {
            let req = ef::ProudSkillUpgradeReq::decode(body).unwrap_or_default();
            let rsp = ef::ProudSkillUpgradeRsp {
                avatar_guid: req.avatar_guid,
                proud_skill_id: req.proud_skill_id,
                retcode: 0,
            };
            Some(vec![(ef::PROUD_SKILL_UPGRADE_RSP, rsp.encode_to_vec())])
        }
        ef::CALC_WEAPON_UPGRADE_RETURN_ITEMS_REQ => {
            let req = ef::CalcWeaponUpgradeReturnItemsReq::decode(body).unwrap_or_default();
            let rsp = ef::CalcWeaponUpgradeReturnItemsRsp {
                target_weapon_guid: req.target_weapon_guid,
                retcode: 0,
            };
            Some(vec![(ef::CALC_WEAPON_UPGRADE_RETURN_ITEMS_RSP, rsp.encode_to_vec())])
        }
        ef::GET_GAMEPLAY_RECOMMENDATION_REQ => {
            let req = ef::GetGameplayRecommendationReq::decode(body).unwrap_or_default();
            let rsp = build_gameplay_recommendation_rsp(&req);
            Some(vec![(ef::GET_GAMEPLAY_RECOMMENDATION_RSP, rsp.encode_to_vec())])
        }
        ef::SAVE_RELIQUARY_SET_SCHEME_REQ => {
            let req = ef::SaveReliquarySetSchemeReq::decode(body).unwrap_or_default();
            if let Some(scheme) = req.scheme {
                let entry = state.reliquary_set_schemes.entry(req.reliquary_set_id).or_default();
                if let Some(existing) = entry.iter_mut().find(|s| s.scheme_id == scheme.scheme_id) {
                    *existing = scheme;
                } else if entry.len() < 16 {
                    entry.push(scheme);
                }
            }
            let rsp = ef::SaveReliquarySetSchemeRsp { retcode: 0 };
            Some(vec![(ef::SAVE_RELIQUARY_SET_SCHEME_RSP, rsp.encode_to_vec())])
        }
        ef::ITEM_RENAME_AVATAR_REQ => {
            let req = ef::ItemRenameAvatarReq::decode(body).unwrap_or_default();
            let rsp = ef::ItemRenameAvatarRsp {
                retcode: 0,
                rename_id: req.rename_id,
                cd_time: Default::default(),
            };
            Some(vec![(ef::ITEM_RENAME_AVATAR_RSP, rsp.encode_to_vec())])
        }
        ef::GET_ACTIVITY_PREVIEW_AVATAR_INFO_REQ => {
            let req = ef::GetActivityPreviewAvatarInfoReq::decode(body).unwrap_or_default();
            let rsp = ef::GetActivityPreviewAvatarInfoRsp {
                retcode: 0,
                avatar_trial_id: req.avatar_trial_id,
            };
            Some(vec![(ef::GET_ACTIVITY_PREVIEW_AVATAR_INFO_RSP, rsp.encode_to_vec())])
        }
        ef::QUEST_CREATE_ENTITY_REQ => {
            let req = ef::QuestCreateEntityReq::decode(body).unwrap_or_default();
            let rsp = ef::QuestCreateEntityRsp {
                entity_id: state.alloc_entity(),
                quest_id: req.quest_id,
                parent_quest_id: req.parent_quest_id,
                is_rewind: req.is_rewind,
                retcode: 0,
            };
            Some(vec![(ef::QUEST_CREATE_ENTITY_RSP, rsp.encode_to_vec())])
        }
        ef::QUEST_UPDATE_QUEST_VAR_REQ => {
            let req = ef::QuestUpdateQuestVarReq::decode(body).unwrap_or_default();
            let rsp = ef::QuestUpdateQuestVarRsp {
                retcode: 0,
                quest_id: req.quest_id,
                parent_quest_id: req.parent_quest_id,
                parent_quest_var_seq: req.parent_quest_var_seq,
            };
            Some(vec![(ef::QUEST_UPDATE_QUEST_VAR_RSP, rsp.encode_to_vec())])
        }
        ef::QUEST_QUICK_LAUNCH_REQ => {
            let req = ef::QuestQuickLaunchReq::decode(body).unwrap_or_default();
            let rsp = ef::QuestQuickLaunchRsp {
                quest_id: req.quest_id,
                quick_launch_num: Default::default(),
                is_enter_focus_mode: req.is_enter_focus_mode,
                retcode: 0,
            };
            Some(vec![(ef::QUEST_QUICK_LAUNCH_RSP, rsp.encode_to_vec())])
        }
        ef::QUEST_MUTUAL_CONTINUE_REQ => {
            let req = ef::QuestMutualContinueReq::decode(body).unwrap_or_default();
            let rsp = ef::QuestMutualContinueRsp {
                continue_quest_id_list: req.continue_quest_id_list,
                retcode: 0,
                mutual_continue_flag: Default::default(),
            };
            Some(vec![(ef::QUEST_MUTUAL_CONTINUE_RSP, rsp.encode_to_vec())])
        }
        ef::QUEST_CHECK_ROLL_REQ => {
            let req = ef::QuestCheckRollReq::decode(body).unwrap_or_default();
            let rsp = ef::QuestCheckRollRsp {
                config_id: Default::default(),
                quest_roll_id_list: Default::default(),
                retcode: 0,
                parent_quest_id: req.parent_quest_id,
                is_success: true,
                check_id: Default::default(),
            };
            Some(vec![(ef::QUEST_CHECK_ROLL_RSP, rsp.encode_to_vec())])
        }
        ef::ITEM_GIVING_REQ => {
            let req = ef::ItemGivingReq::decode(body).unwrap_or_default();
            let rsp = ef::ItemGivingRsp {
                retcode: 0,
                giving_id: req.giving_id,
                giving_group_id: Default::default(),
            };
            Some(vec![(ef::ITEM_GIVING_RSP, rsp.encode_to_vec())])
        }
        ef::TAKE_BACK_GIVING_ITEM_REQ => {
            let req = ef::TakeBackGivingItemReq::decode(body).unwrap_or_default();
            let rsp = ef::TakeBackGivingItemRsp {
                giving_id: req.giving_id,
                retcode: 0,
            };
            Some(vec![(ef::TAKE_BACK_GIVING_ITEM_RSP, rsp.encode_to_vec())])
        }
        ef::SUBMIT_QUEST_EVENTS_GIVING_REQ => {
            let req = ef::SubmitQuestEventsGivingReq::decode(body).unwrap_or_default();
            let rsp = ef::SubmitQuestEventsGivingRsp {
                quest_events_id: req.quest_events_id,
                retcode: 0,
                events_giving_id: req.events_giving_id,
            };
            Some(vec![(ef::SUBMIT_QUEST_EVENTS_GIVING_RSP, rsp.encode_to_vec())])
        }
        ef::ASSOCIATE_INFERENCE_WORD_REQ => {
            let req = ef::AssociateInferenceWordReq::decode(body).unwrap_or_default();
            let rsp = ef::AssociateInferenceWordRsp {
                page_id: req.page_id,
                base_word_id: req.base_word_id,
                associate_word_id: req.associate_word_id,
                retcode: 0,
            };
            Some(vec![(ef::ASSOCIATE_INFERENCE_WORD_RSP, rsp.encode_to_vec())])
        }
        ef::INTERPRET_INFERENCE_WORD_REQ => {
            let req = ef::InterpretInferenceWordReq::decode(body).unwrap_or_default();
            let rsp = ef::InterpretInferenceWordRsp {
                retcode: 0,
                page_id: req.page_id,
                word_id: req.word_id,
            };
            Some(vec![(ef::INTERPRET_INFERENCE_WORD_RSP, rsp.encode_to_vec())])
        }
        ef::SUBMIT_INFERENCE_WORD_REQ => {
            let req = ef::SubmitInferenceWordReq::decode(body).unwrap_or_default();
            let rsp = ef::SubmitInferenceWordRsp {
                word_id: req.word_id,
                retcode: 0,
                conclusion_id: Default::default(),
                page_id: req.page_id,
            };
            Some(vec![(ef::SUBMIT_INFERENCE_WORD_RSP, rsp.encode_to_vec())])
        }
        ef::BARGAIN_OFFER_PRICE_REQ => {
            let req = ef::BargainOfferPriceReq::decode(body).unwrap_or_default();
            let rsp = ef::BargainOfferPriceRsp {
                result_param: Default::default(),
                cur_mood: Default::default(),
                retcode: 0,
            };
            Some(vec![(ef::BARGAIN_OFFER_PRICE_RSP, rsp.encode_to_vec())])
        }
        ef::GACHA_WISH_REQ => {
            let req = ef::GachaWishReq::decode(body).unwrap_or_default();
            if !cn::gacha::valid_wish(req.gacha_type, req.gacha_schedule_id, req.item_id) {
                let rsp = ef::GachaWishRsp {
                    retcode: -1,
                    gacha_type: req.gacha_type,
                    gacha_schedule_id: req.gacha_schedule_id,
                    ..Default::default()
                };
                return Some(vec![(ef::GACHA_WISH_RSP, rsp.encode_to_vec())]);
            }
            state.gacha_wish_target.insert(req.gacha_schedule_id, req.item_id);
            let wish_max_progress = if req.item_id > 0 { 1 } else { 0 };
            if req.item_id > 0 {
                state
                    .gacha_wish_by_banner
                    .insert((req.gacha_type, req.gacha_schedule_id), (req.item_id, 0));
            } else {
                state
                    .gacha_wish_by_banner
                    .remove(&(req.gacha_type, req.gacha_schedule_id));
            }
            let rsp = ef::GachaWishRsp {
                wish_progress: 0,
                gacha_type: req.gacha_type,
                gacha_schedule_id: req.gacha_schedule_id,
                wish_max_progress,
                retcode: 0,
                wish_item_id: req.item_id,
            };
            Some(vec![(ef::GACHA_WISH_RSP, rsp.encode_to_vec())])
        }
        ef::RECHARGE_REQ => {
            let rsp = ef::RechargeRsp {
                retcode: -1,
                ..Default::default()
            };
            Some(vec![(ef::RECHARGE_RSP, rsp.encode_to_vec())])
        }
        ef::INTELLIGENCE_BUY_GOODS_REQ => {
            let req = ef::IntelligenceBuyGoodsReq::decode(body).unwrap_or_default();
            let rsp = ef::IntelligenceBuyGoodsRsp { retcode: 0 };
            Some(vec![(ef::INTELLIGENCE_BUY_GOODS_RSP, rsp.encode_to_vec())])
        }
        ef::DAILY_ATTENDANCE_TAKE_REWARD_REQ => {
            let rsp = ef::DailyAttendanceTakeRewardRsp {
                item_list: Vec::new(),
                retcode: 0,
                attendance_reward_id: Default::default(),
            };
            Some(vec![(ef::DAILY_ATTENDANCE_TAKE_REWARD_RSP, rsp.encode_to_vec())])
        }
        ef::WEEK_ACTIVE_GET_REWARD_REQ => {
            let req = ef::WeekActiveGetRewardReq::decode(body).unwrap_or_default();
            let rsp = ef::WeekActiveGetRewardRsp {
                retcode: 1,
                progress: req.progress,
                schedule_id: req.schedule_id,
            };
            Some(vec![(ef::WEEK_ACTIVE_GET_REWARD_RSP, rsp.encode_to_vec())])
        }
        ef::WEEK_ACTIVE_SELECT_AVATAR_REQ => {
            let req = ef::WeekActiveSelectAvatarReq::decode(body).unwrap_or_default();
            let accepted = cn::profile_resources::loaded()
                .and_then(|resources| {
                    resources.events.as_ref().map(|events| {
                        events.events.iter().any(|event| {
                            event.schedule_id == req.schedule_id
                                && event
                                    .week_active
                                    .as_ref()
                                    .is_some_and(|week| week.avatars.contains(&req.avatar_id))
                        })
                    })
                })
                .unwrap_or(false);
            if accepted {
                state.week_active_selections.insert(req.schedule_id, req.avatar_id);
            } else {
            }
            let rsp = ef::WeekActiveSelectAvatarRsp {
                schedule_id: req.schedule_id,
                retcode: i32::from(!accepted),
                avatar_id: state
                    .week_active_selections
                    .get(&req.schedule_id)
                    .copied()
                    .unwrap_or_default(),
            };
            Some(vec![(ef::WEEK_ACTIVE_SELECT_AVATAR_RSP, rsp.encode_to_vec())])
        }
        ef::SALESMAN_TAKE_REWARD_REQ => {
            let req = ef::SalesmanTakeRewardReq::decode(body).unwrap_or_default();
            let rsp = ef::SalesmanTakeRewardRsp {
                schedule_id: req.schedule_id,
                retcode: 0,
                reward_id: Default::default(),
                position: req.position,
            };
            Some(vec![(ef::SALESMAN_TAKE_REWARD_RSP, rsp.encode_to_vec())])
        }
        ef::FURNITURE_MAKE_CANCEL_REQ => {
            let req = ef::FurnitureMakeCancelReq::decode(body).unwrap_or_default();
            let rsp = ef::FurnitureMakeCancelRsp {
                retcode: 0,
                make_id: req.make_id,
            };
            Some(vec![(ef::FURNITURE_MAKE_CANCEL_RSP, rsp.encode_to_vec())])
        }
        ef::HOME_EXCHANGE_WOOD_REQ => {
            let req = ef::HomeExchangeWoodReq::decode(body).unwrap_or_default();
            let rsp = ef::HomeExchangeWoodRsp {
                exchanged_count: Default::default(),
                retcode: 0,
                wood_id: req.wood_id,
                wood_count: Default::default(),
            };
            Some(vec![(ef::HOME_EXCHANGE_WOOD_RSP, rsp.encode_to_vec())])
        }
        ef::HOME_CREATE_BLUEPRINT_REQ => {
            let req = ef::HomeCreateBlueprintReq::decode(body).unwrap_or_default();
            let rsp = ef::HomeCreateBlueprintRsp { retcode: 0 };
            Some(vec![(ef::HOME_CREATE_BLUEPRINT_RSP, rsp.encode_to_vec())])
        }
        ef::HOME_PREVIEW_BLUEPRINT_REQ => {
            let req = ef::HomePreviewBlueprintReq::decode(body).unwrap_or_default();
            let rsp = ef::HomePreviewBlueprintRsp {
                share_code: req.share_code,
                retcode: 0,
            };
            Some(vec![(ef::HOME_PREVIEW_BLUEPRINT_RSP, rsp.encode_to_vec())])
        }
        ef::HOME_SEARCH_BLUEPRINT_REQ => {
            let req = ef::HomeSearchBlueprintReq::decode(body).unwrap_or_default();
            let rsp = ef::HomeSearchBlueprintRsp { retcode: 0 };
            Some(vec![(ef::HOME_SEARCH_BLUEPRINT_RSP, rsp.encode_to_vec())])
        }
        ef::HOME_EDIT_CUSTOM_FURNITURE_REQ => {
            let req = ef::HomeEditCustomFurnitureReq::decode(body).unwrap_or_default();
            let rsp = ef::HomeEditCustomFurnitureRsp { retcode: 0 };
            Some(vec![(ef::HOME_EDIT_CUSTOM_FURNITURE_RSP, rsp.encode_to_vec())])
        }
        ef::HOME_UPDATE_FISH_FARMING_INFO_REQ => {
            let req = ef::HomeUpdateFishFarmingInfoReq::decode(body).unwrap_or_default();
            let rsp = ef::HomeUpdateFishFarmingInfoRsp { retcode: 0 };
            Some(vec![(ef::HOME_UPDATE_FISH_FARMING_INFO_RSP, rsp.encode_to_vec())])
        }
        ef::HOME_UPDATE_PICTURE_FRAME_INFO_REQ => {
            let req = ef::HomeUpdatePictureFrameInfoReq::decode(body).unwrap_or_default();
            let rsp = ef::HomeUpdatePictureFrameInfoRsp { retcode: 0 };
            Some(vec![(ef::HOME_UPDATE_PICTURE_FRAME_INFO_RSP, rsp.encode_to_vec())])
        }
        ef::HOME_GET_GROUP_RECORD_REQ => {
            let req = ef::HomeGetGroupRecordReq::decode(body).unwrap_or_default();
            let rsp = ef::HomeGetGroupRecordRsp {
                retcode: 0,
                record_type: Default::default(),
            };
            Some(vec![(ef::HOME_GET_GROUP_RECORD_RSP, rsp.encode_to_vec())])
        }
        ef::HOME_SHOP_CART_INFO_UPDATE_REQ => {
            let req = ef::HomeShopCartInfoUpdateReq::decode(body).unwrap_or_default();
            let rsp = ef::HomeShopCartInfoUpdateRsp { retcode: 0 };
            Some(vec![(ef::HOME_SHOP_CART_INFO_UPDATE_RSP, rsp.encode_to_vec())])
        }
        ef::HOMEWORLD_CONSTRUCT_MAPPING_CHANGE_REQ => {
            let req = ef::HomeworldConstructMappingChangeReq::decode(body).unwrap_or_default();
            let rsp = ef::HomeworldConstructMappingChangeRsp {
                avatar_id: req.avatar_id,
                retcode: 0,
                furniture_type: req.furniture_type,
            };
            Some(vec![(ef::HOMEWORLD_CONSTRUCT_MAPPING_CHANGE_RSP, rsp.encode_to_vec())])
        }
        ef::GCG_OPERATION_REQ => {
            let req = ef::GCGOperationReq::decode(body).unwrap_or_default();
            let rsp = ef::GCGOperationRsp {
                gcg_id: req.gcg_id,
                retcode: 0,
            };
            Some(vec![(ef::GCG_OPERATION_RSP, rsp.encode_to_vec())])
        }
        ef::GCG_PICK_DETAIL_REQ => {
            let req = ef::GCGPickDetailReq::decode(body).unwrap_or_default();
            let rsp = ef::GCGPickDetailRsp {
                retcode: 0,
                gcg_id_list: req.gcg_id_list,
            };
            Some(vec![(ef::GCG_PICK_DETAIL_RSP, rsp.encode_to_vec())])
        }
        ef::GCG_SETTLE_OPTION_REQ => {
            let req = ef::GCGSettleOptionReq::decode(body).unwrap_or_default();
            let rsp = ef::GCGSettleOptionRsp { retcode: 0 };
            Some(vec![(ef::GCG_SETTLE_OPTION_RSP, rsp.encode_to_vec())])
        }
        ef::GET_RECOMMENDED_MUSIC_GAME_BOOK_REQ => {
            let req = ef::GetRecommendedMusicGameBookReq::decode(body).unwrap_or_default();
            let rsp = ef::GetRecommendedMusicGameBookRsp { retcode: 0 };
            Some(vec![(ef::GET_RECOMMENDED_MUSIC_GAME_BOOK_RSP, rsp.encode_to_vec())])
        }
        ef::MUSIC_GAME_BOOK_SETTLE_REQ => {
            let req = ef::MusicGameBookSettleReq::decode(body).unwrap_or_default();
            let rsp = ef::MusicGameBookSettleRsp {
                music_basic_id: req.music_basic_id,
                book_settle_id_list: req.book_settle_id_list,
                ugc_guid: req.ugc_guid,
                is_liked: Default::default(),
                is_new_record: Default::default(),
                is_stored: Default::default(),
                star: Default::default(),
                retcode: 0,
            };
            Some(vec![(ef::MUSIC_GAME_BOOK_SETTLE_RSP, rsp.encode_to_vec())])
        }
        ef::MUSIC_GAME_UGC_REPORT_REQ => {
            let req = ef::MusicGameUgcReportReq::decode(body).unwrap_or_default();
            let rsp = ef::MusicGameUgcReportRsp {
                target_guid: req.target_guid,
                cd_time: Default::default(),
                retcode: 0,
            };
            Some(vec![(ef::MUSIC_GAME_UGC_REPORT_RSP, rsp.encode_to_vec())])
        }
        ef::CHECK_UGC_UPDATE_REQ => {
            let req = ef::CheckUgcUpdateReq::decode(body).unwrap_or_default();
            let rsp = ef::CheckUgcUpdateRsp {
                update_ugc_guid_list: Default::default(),
                retcode: 0,
            };
            Some(vec![(ef::CHECK_UGC_UPDATE_RSP, rsp.encode_to_vec())])
        }
        ef::GET_STORE_UGC_INFO_REQ => {
            let req = ef::GetStoreUgcInfoReq::decode(body).unwrap_or_default();
            let rsp = ef::GetStoreUgcInfoRsp { retcode: 0 };
            Some(vec![(ef::GET_STORE_UGC_INFO_RSP, rsp.encode_to_vec())])
        }
        ef::GET_UGC_BRIEF_INFO_REQ => {
            let req = ef::GetUgcBriefInfoReq::decode(body).unwrap_or_default();
            let rsp = ef::GetUgcBriefInfoRsp {
                retcode: 0,
                ugc_guid: req.ugc_guid,
            };
            Some(vec![(ef::GET_UGC_BRIEF_INFO_RSP, rsp.encode_to_vec())])
        }
        ef::GET_UGC_REQ => {
            let req = ef::GetUgcReq::decode(body).unwrap_or_default();
            let rsp = ef::GetUgcRsp {
                retcode: 0,
                ugc_guid: req.ugc_guid,
            };
            Some(vec![(ef::GET_UGC_RSP, rsp.encode_to_vec())])
        }
        ef::SAVE_UGC_REQ => {
            let req = ef::SaveUgcReq::decode(body).unwrap_or_default();
            let rsp = ef::SaveUgcRsp {
                save_ugc_flag: Default::default(),
                ugc_guid: Default::default(),
                retcode: 0,
            };
            Some(vec![(ef::SAVE_UGC_RSP, rsp.encode_to_vec())])
        }
        ef::UGC_DEL_REQ => {
            let req = ef::UgcDelReq::decode(body).unwrap_or_default();
            let rsp = ef::UgcDelRsp {
                ugc_guid: req.ugc_guid,
                retcode: 0,
            };
            Some(vec![(ef::UGC_DEL_RSP, rsp.encode_to_vec())])
        }
        ef::UGC_VOTE_REQ => {
            let req = ef::UgcVoteReq::decode(body).unwrap_or_default();
            let rsp = ef::UgcVoteRsp {
                ugc_guid: req.ugc_guid,
                retcode: 0,
            };
            Some(vec![(ef::UGC_VOTE_RSP, rsp.encode_to_vec())])
        }
        ef::UGC_DUNGEON_CANDIDATE_TEAM_CREATE_REQ => {
            let req = ef::UgcDungeonCandidateTeamCreateReq::decode(body).unwrap_or_default();
            let rsp = ef::UgcDungeonCandidateTeamCreateRsp { retcode: 0 };
            Some(vec![(ef::UGC_DUNGEON_CANDIDATE_TEAM_CREATE_RSP, rsp.encode_to_vec())])
        }
        ef::UGC_DUNGEON_CHANGE_EDIT_ROOM_REQ => {
            let req = ef::UgcDungeonChangeEditRoomReq::decode(body).unwrap_or_default();
            let rsp = ef::UgcDungeonChangeEditRoomRsp {
                guid: req.guid,
                room_id: req.room_id,
                retcode: 0,
            };
            Some(vec![(ef::UGC_DUNGEON_CHANGE_EDIT_ROOM_RSP, rsp.encode_to_vec())])
        }
        ef::UGC_DUNGEON_CHANGE_PUBLISHED_SETTING_REQ => {
            let req = ef::UgcDungeonChangePublishedSettingReq::decode(body).unwrap_or_default();
            let rsp = ef::UgcDungeonChangePublishedSettingRsp {
                guid: req.guid,
                is_allow_import: req.is_allow_import,
                retcode: 0,
            };
            Some(vec![(
                ef::UGC_DUNGEON_CHANGE_PUBLISHED_SETTING_RSP,
                rsp.encode_to_vec(),
            )])
        }
        ef::UGC_ENTER_DUNGEON_REQ => {
            let req = ef::UgcEnterDungeonReq::decode(body).unwrap_or_default();
            let rsp = ef::UgcEnterDungeonRsp { retcode: 0 };
            Some(vec![(ef::UGC_ENTER_DUNGEON_RSP, rsp.encode_to_vec())])
        }
        ef::SHORT_VIDEO_UPDATE_BRIEF_REQ => {
            let req = ef::ShortVideoUpdateBriefReq::decode(body).unwrap_or_default();
            let rsp = ef::ShortVideoUpdateBriefRsp {
                target_guid: req.target_guid,
                retcode: 0,
            };
            Some(vec![(ef::SHORT_VIDEO_UPDATE_BRIEF_RSP, rsp.encode_to_vec())])
        }
        ef::GET_STREAMING_VIDEO_URL_REQ => {
            let req = ef::GetStreamingVideoUrlReq::decode(body).unwrap_or_default();
            let rsp = ef::GetStreamingVideoUrlRsp {
                url: Default::default(),
                retcode: 0,
                streaming_video_id: req.streaming_video_id,
            };
            Some(vec![(ef::GET_STREAMING_VIDEO_URL_RSP, rsp.encode_to_vec())])
        }
        ef::REQUEST_LIVE_INFO_REQ => {
            let req = ef::RequestLiveInfoReq::decode(body).unwrap_or_default();
            let rsp = ef::RequestLiveInfoRsp {
                live_id: req.live_id,
                retcode: 0,
                live_name: Default::default(),
                live_title: Default::default(),
            };
            Some(vec![(ef::REQUEST_LIVE_INFO_RSP, rsp.encode_to_vec())])
        }
        ef::ROLE_COMBAT_BACK_TRACK_PREVIEW_REQ => {
            let req = ef::RoleCombatBackTrackPreviewReq::decode(body).unwrap_or_default();
            let rsp = ef::RoleCombatBackTrackPreviewRsp { retcode: 0 };
            Some(vec![(ef::ROLE_COMBAT_BACK_TRACK_PREVIEW_RSP, rsp.encode_to_vec())])
        }
        ef::ROLE_COMBAT_GET_FRIEND_RENT_INFO_REQ => {
            let req = ef::RoleCombatGetFriendRentInfoReq::decode(body).unwrap_or_default();
            let rsp = ef::RoleCombatGetFriendRentInfoRsp {
                combat_friend_flag: req.combat_friend_flag,
                config_id_list: Default::default(),
                retcode: 0,
            };
            Some(vec![(ef::ROLE_COMBAT_GET_FRIEND_RENT_INFO_RSP, rsp.encode_to_vec())])
        }
        ef::ROLE_COMBAT_GET_RENT_COUNT_REQ => {
            let req = ef::RoleCombatGetRentCountReq::decode(body).unwrap_or_default();
            let rsp = ef::RoleCombatGetRentCountRsp {
                retcode: 0,
                role_combat_id: Default::default(),
            };
            Some(vec![(ef::ROLE_COMBAT_GET_RENT_COUNT_RSP, rsp.encode_to_vec())])
        }
        ef::ROLE_COMBAT_PERSONAL_SETTING_UPDATE_REQ => {
            let req = ef::RoleCombatPersonalSettingUpdateReq::decode(body).unwrap_or_default();
            let rsp = ef::RoleCombatPersonalSettingUpdateRsp { retcode: 0 };
            Some(vec![(ef::ROLE_COMBAT_PERSONAL_SETTING_UPDATE_RSP, rsp.encode_to_vec())])
        }
        ef::DEAL_ADD_FRIEND_REQ => {
            let req = ef::DealAddFriendReq::decode(body).unwrap_or_default();
            let rsp = ef::DealAddFriendRsp {
                retcode: 0,
                target_uid: req.target_uid,
            };
            Some(vec![(ef::DEAL_ADD_FRIEND_RSP, rsp.encode_to_vec())])
        }
        ef::DRAFT_OWNER_START_INVITE_REQ => {
            let req = ef::DraftOwnerStartInviteReq::decode(body).unwrap_or_default();
            let rsp = ef::DraftOwnerStartInviteRsp {
                wrong_uid: Default::default(),
                draft_id: req.draft_id,
                retcode: 0,
            };
            Some(vec![(ef::DRAFT_OWNER_START_INVITE_RSP, rsp.encode_to_vec())])
        }
        ef::PLAYER_REPORT_REQ => {
            let req = ef::PlayerReportReq::decode(body).unwrap_or_default();
            let rsp = ef::PlayerReportRsp {
                target_uid: req.target_uid,
                retcode: 0,
                cd_time: Default::default(),
            };
            Some(vec![(ef::PLAYER_REPORT_RSP, rsp.encode_to_vec())])
        }
        ef::REFUSE_RECV_GIFT_SET_REQ => {
            let req = ef::RefuseRecvGiftSetReq::decode(body).unwrap_or_default();
            let rsp = ef::RefuseRecvGiftSetRsp { retcode: 0 };
            Some(vec![(ef::REFUSE_RECV_GIFT_SET_RSP, rsp.encode_to_vec())])
        }
        ef::GLOBAL_RANK_RECORD_UPDATE_REQ => {
            let req = ef::GlobalRankRecordUpdateReq::decode(body).unwrap_or_default();
            let rsp = ef::GlobalRankRecordUpdateRsp {
                retcode: 0,
                rank_id: req.rank_id,
                rank_flag: req.rank_flag,
            };
            Some(vec![(ef::GLOBAL_RANK_RECORD_UPDATE_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_BANNER_CLEAR_REQ => {
            let req = ef::ActivityBannerClearReq::decode(body).unwrap_or_default();
            state.cleared_activity_banners.insert(req.activity_id);
            let rsp = ef::ActivityBannerClearRsp {
                retcode: 0,
                schedule_id: req.schedule_id,
                activity_id: req.activity_id,
            };
            Some(vec![(ef::ACTIVITY_BANNER_CLEAR_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_CLIENT_PLAY_START_REQ => {
            let req = ef::ActivityClientPlayStartReq::decode(body).unwrap_or_default();
            let rsp = ef::ActivityClientPlayStartRsp {
                activity_play_str: Default::default(),
                retcode: 0,
                activity_id: req.activity_id,
                level_id: req.level_id,
            };
            Some(vec![(ef::ACTIVITY_CLIENT_PLAY_START_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_CLIENT_PLAY_FINISH_REQ => {
            let req = ef::ActivityClientPlayFinishReq::decode(body).unwrap_or_default();
            let rsp = ef::ActivityClientPlayFinishRsp {
                retcode: 0,
                level_id: req.level_id,
                activity_id: req.activity_id,
                is_interrupt: req.is_interrupt,
                cost_time: req.cost_time,
            };
            Some(vec![(ef::ACTIVITY_CLIENT_PLAY_FINISH_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_CLIENT_PLAY_ENTER_DUNGEON_REQ => {
            let req = ef::ActivityClientPlayEnterDungeonReq::decode(body).unwrap_or_default();
            let rsp = ef::ActivityClientPlayEnterDungeonRsp {
                level_id: req.level_id,
                retcode: 0,
                play_type: req.play_type,
            };
            Some(vec![(ef::ACTIVITY_CLIENT_PLAY_ENTER_DUNGEON_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_CLIENT_PLAY_GET_FRIEND_RECORD_LIST_REQ => {
            let req = ef::ActivityClientPlayGetFriendRecordListReq::decode(body).unwrap_or_default();
            let rsp = ef::ActivityClientPlayGetFriendRecordListRsp {
                play_type: req.play_type,
                level_id: req.level_id,
                schedule_id: req.schedule_id,
                retcode: 0,
            };
            Some(vec![(
                ef::ACTIVITY_CLIENT_PLAY_GET_FRIEND_RECORD_LIST_RSP,
                rsp.encode_to_vec(),
            )])
        }
        ef::ACTIVITY_GET_FRIEND_GIFT_WISH_LIST_REQ => {
            let req = ef::ActivityGetFriendGiftWishListReq::decode(body).unwrap_or_default();
            let rsp = ef::ActivityGetFriendGiftWishListRsp {
                schedule_id: req.schedule_id,
                retcode: 0,
            };
            Some(vec![(ef::ACTIVITY_GET_FRIEND_GIFT_WISH_LIST_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_GIVE_FRIEND_GIFT_REQ => {
            let req = ef::ActivityGiveFriendGiftReq::decode(body).unwrap_or_default();
            let rsp = ef::ActivityGiveFriendGiftRsp {
                friend_gift_id_list: Default::default(),
                schedule_id: req.schedule_id,
                uid: req.uid,
                retcode: 0,
            };
            Some(vec![(ef::ACTIVITY_GIVE_FRIEND_GIFT_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_SELECT_AVATAR_CARD_REQ => {
            let req = ef::ActivitySelectAvatarCardReq::decode(body).unwrap_or_default();
            let rsp = ef::ActivitySelectAvatarCardRsp {
                retcode: 0,
                activity_id: req.activity_id,
                reward_id: req.reward_id,
            };
            Some(vec![(ef::ACTIVITY_SELECT_AVATAR_CARD_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_TAKE_WATCHER_REWARD_REQ => {
            let req = ef::ActivityTakeWatcherRewardReq::decode(body).unwrap_or_default();
            state.claimed_activity_watchers.insert(req.watcher_id);
            let rsp = ef::ActivityTakeWatcherRewardRsp {
                watcher_id: req.watcher_id,
                activity_id: req.activity_id,
                retcode: 0,
            };
            Some(vec![(ef::ACTIVITY_TAKE_WATCHER_REWARD_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_TAKE_BATCH_WATCHER_REWARD_REQ => {
            let req = ef::ActivityTakeBatchWatcherRewardReq::decode(body).unwrap_or_default();
            for &id in &req.watcher_id_list {
                state.claimed_activity_watchers.insert(id);
            }
            let rsp = ef::ActivityTakeBatchWatcherRewardRsp {
                activity_id: req.activity_id,
                watcher_id_list: req.watcher_id_list,
                retcode: 0,
            };
            Some(vec![(ef::ACTIVITY_TAKE_BATCH_WATCHER_REWARD_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_TAKE_SCORE_REWARD_REQ => {
            let req = ef::ActivityTakeScoreRewardReq::decode(body).unwrap_or_default();
            let rsp = ef::ActivityTakeScoreRewardRsp {
                retcode: 0,
                reward_config_id: req.reward_config_id,
                activity_id: req.activity_id,
            };
            Some(vec![(ef::ACTIVITY_TAKE_SCORE_REWARD_RSP, rsp.encode_to_vec())])
        }
        ef::FOUNDATION_REQ => {
            let req = ef::FoundationReq::decode(body).unwrap_or_default();
            let rsp = ef::FoundationRsp {
                gadget_entity_id: req.gadget_entity_id,
                building_id: req.building_id,
                retcode: 0,
                point_config_id: req.point_config_id,
            };
            Some(vec![(ef::FOUNDATION_RSP, rsp.encode_to_vec())])
        }
        ef::MULTISTAGE_PLAY_FINISH_STAGE_REQ => {
            let req = ef::MultistagePlayFinishStageReq::decode(body).unwrap_or_default();
            let rsp = ef::MultistagePlayFinishStageRsp {
                group_id: req.group_id,
                play_index: req.play_index,
                retcode: 0,
            };
            Some(vec![(ef::MULTISTAGE_PLAY_FINISH_STAGE_RSP, rsp.encode_to_vec())])
        }
        ef::START_ARENA_CHALLENGE_LEVEL_REQ => {
            let req = ef::StartArenaChallengeLevelReq::decode(body).unwrap_or_default();
            let rsp = ef::StartArenaChallengeLevelRsp {
                stage_id: Default::default(),
                challenge_type: Default::default(),
                retcode: 0,
            };
            Some(vec![(ef::START_ARENA_CHALLENGE_LEVEL_RSP, rsp.encode_to_vec())])
        }
        ef::GET_EFFIGY_CHALLENGE_REQ => {
            let req = ef::GetEffigyChallengeReq::decode(body).unwrap_or_default();
            let rsp = ef::GetEffigyChallengeRsp {
                effigy_challenge_flag: req.effigy_challenge_flag,
                retcode: 0,
            };
            Some(vec![(ef::GET_EFFIGY_CHALLENGE_RSP, rsp.encode_to_vec())])
        }
        ef::SEA_LAMP_FLY_LAMP_REQ => {
            let req = ef::SeaLampFlyLampReq::decode(body).unwrap_or_default();
            let rsp = ef::SeaLampFlyLampRsp {
                retcode: 0,
                item_num: req.item_num,
                item_id: req.item_id,
            };
            Some(vec![(ef::SEA_LAMP_FLY_LAMP_RSP, rsp.encode_to_vec())])
        }
        ef::ADVENTURER_STATUE_GET_DRIFT_BOTTLE_RECORD_REQ => {
            let req = ef::AdventurerStatueGetDriftBottleRecordReq::decode(body).unwrap_or_default();
            let rsp = ef::AdventurerStatueGetDriftBottleRecordRsp {
                config_id: req.config_id,
                retcode: 0,
            };
            Some(vec![(
                ef::ADVENTURER_STATUE_GET_DRIFT_BOTTLE_RECORD_RSP,
                rsp.encode_to_vec(),
            )])
        }
        ef::ADVENTURER_STATUE_PICK_DRIFT_BOTTLE_REQ => {
            let req = ef::AdventurerStatuePickDriftBottleReq::decode(body).unwrap_or_default();
            let rsp = ef::AdventurerStatuePickDriftBottleRsp { retcode: 0 };
            Some(vec![(ef::ADVENTURER_STATUE_PICK_DRIFT_BOTTLE_RSP, rsp.encode_to_vec())])
        }
        ef::GET_BEYOND_ACTIVITY_INFO_REQ => {
            let req = ef::GetBeyondActivityInfoReq::decode(body).unwrap_or_default();
            let rsp = ef::GetBeyondActivityInfoRsp { retcode: 0 };
            Some(vec![(ef::GET_BEYOND_ACTIVITY_INFO_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_ACTIVITY_TAKE_WATCHER_REWARD_REQ => {
            let req = ef::BeyondActivityTakeWatcherRewardReq::decode(body).unwrap_or_default();
            state.claimed_beyond_watchers.insert(req.watcher_id);
            let rsp = ef::BeyondActivityTakeWatcherRewardRsp {
                watcher_id: req.watcher_id,
                activity_id: req.activity_id,
                retcode: 0,
            };
            Some(vec![(ef::BEYOND_ACTIVITY_TAKE_WATCHER_REWARD_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_ACTIVITY_TAKE_WATCHER_REWARD_BATCH_REQ => {
            let req = ef::BeyondActivityTakeWatcherRewardBatchReq::decode(body).unwrap_or_default();
            for &id in &req.watcher_id_list {
                state.claimed_beyond_watchers.insert(id);
            }
            let rsp = ef::BeyondActivityTakeWatcherRewardBatchRsp {
                retcode: 0,
                activity_id: req.activity_id,
                watcher_id_list: req.watcher_id_list,
            };
            Some(vec![(
                ef::BEYOND_ACTIVITY_TAKE_WATCHER_REWARD_BATCH_RSP,
                rsp.encode_to_vec(),
            )])
        }
        ef::BEYOND_HANDBOOK_REWARD_REQ => {
            let req = ef::BeyondHandbookRewardReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondHandbookRewardRsp {
                retcode: 0,
                beyond_handbook_id: req.beyond_handbook_id,
            };
            Some(vec![(ef::BEYOND_HANDBOOK_REWARD_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_CLASSIC_MODE_TEAM_CHANGE_REQ => {
            let req = ef::BeyondClassicModeTeamChangeReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondClassicModeTeamChangeRsp {
                avatar_guid_list: req.avatar_guid_list,
                retcode: 0,
            };
            Some(vec![(ef::BEYOND_CLASSIC_MODE_TEAM_CHANGE_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_HALL_CHANGE_BGM_REQ => {
            let req = ef::BeyondHallChangeBgmReq::decode(body).unwrap_or_default();
            state.home_hall_bgm = req.bgm_id;
            let rsp = ef::BeyondHallChangeBgmRsp {
                retcode: 0,
                bgm_id: req.bgm_id,
            };
            Some(vec![(ef::BEYOND_HALL_CHANGE_BGM_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_HALL_CHANGE_TAGS_REQ => {
            let req = ef::BeyondHallChangeTagsReq::decode(body).unwrap_or_default();
            state.home_hall_tags = req.tag_list.clone();
            let rsp = ef::BeyondHallChangeTagsRsp {
                tag_list: req.tag_list,
                retcode: 0,
            };
            Some(vec![(ef::BEYOND_HALL_CHANGE_TAGS_RSP, rsp.encode_to_vec())])
        }
        ef::ICE_CREATURE_BUILD_REQ => {
            let req = ef::IceCreatureBuildReq::decode(body).unwrap_or_default();
            let rsp = ef::IceCreatureBuildRsp::default();
            Some(vec![(ef::ICE_CREATURE_BUILD_RSP, rsp.encode_to_vec())])
        }
        ef::ICE_CREATURE_GADGET_REMOVE_REQ | ef::ICE_CREATURE_CLEAR_REQ => None,
        ef::ICE_CREATURE_LIKE_REQ => {
            let req = ef::IceCreatureLikeReq::decode(body).unwrap_or_default();
            let likes = state.liked_ice_creatures.entry(req.guid).or_insert(0);
            *likes = likes.saturating_add(1);
            let rsp = ef::IceCreatureLikeRsp {
                like_num: *state.liked_ice_creatures.get(&req.guid).unwrap_or(&1),
                guid: req.guid,
                retcode: 0,
            };
            Some(vec![(ef::ICE_CREATURE_LIKE_RSP, rsp.encode_to_vec())])
        }
        ef::NEFER_SCAN_REQ => {
            let req = ef::NeferScanReq::decode(body).unwrap_or_default();
            let rsp = ef::NeferScanRsp { retcode: 0 };
            Some(vec![(ef::NEFER_SCAN_RSP, rsp.encode_to_vec())])
        }
        ef::MOON_REQ => Some(Vec::new()),
        ef::PLAYER_SET_LANGUAGE_REQ => Some(Vec::new()),
        ef::REGION_FLAG_REQ => Some(Vec::new()),
        ef::GADGET_REQ => {
            let req = ef::GadgetReq::decode(body).unwrap_or_default();
            let rsp = ef::GadgetRsp {
                entity_id: req.entity_id,
                retcode: 0,
            };
            Some(vec![(ef::GADGET_RSP, rsp.encode_to_vec())])
        }
        ef::SCENE_ENTITIES_MOVES_REQ => {
            let rsp = ef::SceneEntitiesMovesRsp {};
            Some(vec![(ef::SCENE_ENTITIES_MOVES_RSP, rsp.encode_to_vec())])
        }
        ef::HOME_REQ => {
            let rsp = ef::HomeRsp { retcode: 0 };
            Some(vec![(ef::HOME_RSP, rsp.encode_to_vec())])
        }
        ef::HOME_RESOURCE_TAKE_HOME_COIN_REQ if body.is_empty() => Some(vec![(
            ef::HOME_RESOURCE_TAKE_HOME_COIN_RSP,
            ef::HomeResourceTakeHomeCoinRsp {
                retcode: 0,
                home_coin: None,
            }
            .encode_to_vec(),
        )]),
        ef::AVATAR_BRIEF_REQ => {
            let rsp = ef::AvatarBriefRsp {
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::AVATAR_BRIEF_RSP, rsp.encode_to_vec())])
        }
        ef::AVATAR_ID_REQ => {
            let req = ef::AvatarIdReq::decode(body).unwrap_or_default();
            let rsp = ef::AvatarIdRsp {
                avatar_id: req.avatar_id,
                retcode: 0,
            };
            Some(vec![(ef::AVATAR_ID_RSP, rsp.encode_to_vec())])
        }
        ef::AVATAR_INFO_REQ => {
            let rsp = ef::AvatarInfoRsp {
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::AVATAR_INFO_RSP, rsp.encode_to_vec())])
        }
        ef::AVATAR_REQ => {
            let rsp = ef::AvatarRsp {
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::AVATAR_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_CHANGE_HALL_AVATAR_REQ => {
            let req = ef::BeyondChangeHallAvatarReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondChangeHallAvatarRsp {
                retcode: 0,
                beyond_hall_guid: req.beyond_hall_guid,
            };
            Some(vec![(ef::BEYOND_CHANGE_HALL_AVATAR_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_COSTUME_SHARE_CODE_GEN_REQ => {
            let req = ef::BeyondCostumeShareCodeGenReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondCostumeShareCodeGenRsp {
                retcode: 0,
                beyond_costume_str: req.beyond_costume_str,
                beyond_costume_flag: req.beyond_costume_flag,
            };
            Some(vec![(ef::BEYOND_COSTUME_SHARE_CODE_GEN_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_COSTUME_SYNTHESIS_REQ => {
            let req = ef::BeyondCostumeSynthesisReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondCostumeSynthesisRsp {
                beyond_config_id: req.beyond_config_id,
                retcode: 0,
                costume_synthesis_id: req.costume_synthesis_id,
            };
            Some(vec![(ef::BEYOND_COSTUME_SYNTHESIS_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_FASHION_LIKE_TOTAL_CNT_UPDATE_REQ => {
            let req = ef::BeyondFashionLikeTotalCntUpdateReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondFashionLikeTotalCntUpdateRsp {
                target_uid: req.target_uid,
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(
                ef::BEYOND_FASHION_LIKE_TOTAL_CNT_UPDATE_RSP,
                rsp.encode_to_vec(),
            )])
        }
        ef::BYD_COSTUME_MARK_INFO_UPDATE_REQ => {
            let req = ef::BydCostumeMarkInfoUpdateReq::decode(body).unwrap_or_default();
            let rsp = ef::BydCostumeMarkInfoUpdateRsp {
                byd_config_id: req.byd_config_id,
                costume_id: req.costume_id,
                retcode: 0,
                costume_mark_flag: req.costume_mark_flag,
                byd_entry_id: req.byd_entry_id,
            };
            Some(vec![(ef::BYD_COSTUME_MARK_INFO_UPDATE_RSP, rsp.encode_to_vec())])
        }
        ef::BYD_COSTUME_UES_TRIAL_CARD_REQ => {
            let req = ef::BydCostumeUesTrialCardReq::decode(body).unwrap_or_default();
            let rsp = ef::BydCostumeUesTrialCardRsp {
                retcode: 0,
                byd_costume_id: req.byd_costume_id,
                group_id: req.group_id,
            };
            Some(vec![(ef::BYD_COSTUME_UES_TRIAL_CARD_RSP, rsp.encode_to_vec())])
        }
        ef::BYD_CREATE_AVATAR_ON_SERVER_CREATE_AVATAR_REQ => {
            let req = ef::BydCreateAvatarOnServerCreateAvatarReq::decode(body).unwrap_or_default();
            let rsp = ef::BydCreateAvatarOnServerCreateAvatarRsp {
                retcode: 0,
                avatar_id: req.avatar_id,
                ..Default::default()
            };
            Some(vec![(
                ef::BYD_CREATE_AVATAR_ON_SERVER_CREATE_AVATAR_RSP,
                rsp.encode_to_vec(),
            )])
        }
        ef::COSTUME_AVATAR_GUID_REQ => {
            let req = ef::CostumeAvatarGuidReq::decode(body).unwrap_or_default();
            let rsp = ef::CostumeAvatarGuidRsp {
                avatar_guid: req.avatar_guid,
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::COSTUME_AVATAR_GUID_RSP, rsp.encode_to_vec())])
        }
        ef::COSTUME_REQ => {
            let rsp = ef::CostumeRsp {
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::COSTUME_RSP, rsp.encode_to_vec())])
        }
        ef::FASHION_WELFARE_SELECT_TARGET_REWARD_REQ => {
            let req = ef::FashionWelfareSelectTargetRewardReq::decode(body).unwrap_or_default();
            let rsp = ef::FashionWelfareSelectTargetRewardRsp {
                retcode: 0,
                target_reward: req.target_reward,
                activity_id: req.activity_id,
            };
            Some(vec![(
                ef::FASHION_WELFARE_SELECT_TARGET_REWARD_RSP,
                rsp.encode_to_vec(),
            )])
        }
        ef::FASHION_WELFARE_TAKE_DAILY_REWARD_REQ => {
            let req = ef::FashionWelfareTakeDailyRewardReq::decode(body).unwrap_or_default();
            let rsp = ef::FashionWelfareTakeDailyRewardRsp {
                activity_id: req.activity_id,
                retcode: 0,
            };
            Some(vec![(ef::FASHION_WELFARE_TAKE_DAILY_REWARD_RSP, rsp.encode_to_vec())])
        }
        ef::GET_RELIQUARY_SET_SCHEME_REQ => {
            let req = ef::GetReliquarySetSchemeReq::decode(body).unwrap_or_default();
            let set_ids: Vec<u32> = if req.reliquary_set_id_list.is_empty() {
                state.reliquary_set_schemes.keys().copied().collect()
            } else {
                req.reliquary_set_id_list
            };
            let set_scheme_list: Vec<ef::ReliquarySetSchemeData> = set_ids
                .into_iter()
                .map(|set_id| {
                    let schemes = state.reliquary_set_schemes.get(&set_id).cloned().unwrap_or_default();
                    let (default_scheme_list, custom_scheme_list): (Vec<_>, Vec<_>) =
                        schemes.into_iter().partition(|s| s.is_default);
                    ef::ReliquarySetSchemeData {
                        custom_scheme_list,
                        reliquary_set_id: set_id,
                        default_scheme_list,
                    }
                })
                .collect();
            let rsp = ef::GetReliquarySetSchemeRsp {
                set_scheme_list,
                retcode: 0,
            };
            Some(vec![(ef::GET_RELIQUARY_SET_SCHEME_RSP, rsp.encode_to_vec())])
        }
        ef::THEME_PARK_SIM_AVATAR_QUEST_ACCEPT_REQ => {
            let req = ef::ThemeParkSimAvatarQuestAcceptReq::decode(body).unwrap_or_default();
            let rsp = ef::ThemeParkSimAvatarQuestAcceptRsp {
                quest_id: req.quest_id,
                retcode: 0,
            };
            Some(vec![(ef::THEME_PARK_SIM_AVATAR_QUEST_ACCEPT_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_ARCHIVE_PUBLISH_REQ => {
            let req = ef::BeyondArchivePublishReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondArchivePublishRsp {
                retcode: -1,
                timestamp: req.timestamp,
                guid: req.guid,
                archive_flag: req.archive_flag,
            };
            Some(vec![(ef::BEYOND_ARCHIVE_PUBLISH_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_ARCHIVE_UPLOAD_FINISH_REQ => {
            let req = ef::BeyondArchiveUploadFinishReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondArchiveUploadFinishRsp {
                beyond_config_id: req.beyond_config_id,
                guid: req.guid,
                retcode: -1,
            };
            Some(vec![(ef::BEYOND_ARCHIVE_UPLOAD_FINISH_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_ARCHIVE_UPLOAD_REQ => {
            let req = ef::BeyondArchiveUploadReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondArchiveUploadRsp {
                guid: req.guid,
                beyond_config_id: req.beyond_config_id,
                retcode: -1,
                ..Default::default()
            };
            Some(vec![(ef::BEYOND_ARCHIVE_UPLOAD_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_SHOP_GIFT_SEND_REQ => {
            let req = ef::BeyondShopGiftSendReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondShopGiftSendRsp {
                buy_count: req.buy_count,
                retcode: 0,
                shop_type: req.shop_type,
                ..Default::default()
            };
            Some(vec![(ef::BEYOND_SHOP_GIFT_SEND_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_SHOP_SELL_FINISHED_REQ => {
            let req = ef::BeyondShopSellFinishedReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondShopSellFinishedRsp {
                beyond_config_id: req.beyond_config_id,
                shop_num: req.shop_num,
                beyond_shop_id: req.beyond_shop_id,
                retcode: 0,
            };
            Some(vec![(ef::BEYOND_SHOP_SELL_FINISHED_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_SHOP_SELL_REQ => {
            let req = ef::BeyondShopSellReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondShopSellRsp {
                shop_num: req.shop_num,
                beyond_shop_id: req.beyond_shop_id,
                retcode: 0,
            };
            Some(vec![(ef::BEYOND_SHOP_SELL_RSP, rsp.encode_to_vec())])
        }
        ef::COOP_REQ => {
            let req = ef::CoopReq::decode(body).unwrap_or_default();
            let rsp = ef::CoopRsp {
                retcode: 0,
                chapter_id: req.chapter_id,
                ..Default::default()
            };
            Some(vec![(ef::COOP_RSP, rsp.encode_to_vec())])
        }
        ef::PARENT_QUEST_ID_REQ => {
            let req = ef::ParentQuestIdReq::decode(body).unwrap_or_default();
            let rsp = ef::ParentQuestIdRsp {
                parent_quest_id: req.parent_quest_id,
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::PARENT_QUEST_ID_RSP, rsp.encode_to_vec())])
        }
        ef::POST_SET_BEYOND_WISH_ITEM_REQ => {
            let req = ef::PostSetBeyondWishItemReq::decode(body).unwrap_or_default();
            let rsp = ef::PostSetBeyondWishItemRsp {
                change_type: req.change_type,
                retcode: 0,
            };
            Some(vec![(ef::POST_SET_BEYOND_WISH_ITEM_RSP, rsp.encode_to_vec())])
        }
        ef::QUEST_BRIEF_REQ => {
            let rsp = ef::QuestBriefRsp { retcode: 0 };
            Some(vec![(ef::QUEST_BRIEF_RSP, rsp.encode_to_vec())])
        }
        ef::QUEST_REQ => {
            let rsp = ef::QuestRsp { retcode: 0 };
            Some(vec![(ef::QUEST_RSP, rsp.encode_to_vec())])
        }
        ef::REPUTATION_ACTIVITY_ID_REQ => {
            let req = ef::ReputationActivityIdReq::decode(body).unwrap_or_default();
            let rsp = ef::ReputationActivityIdRsp {
                activity_id: req.activity_id,
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::REPUTATION_ACTIVITY_ID_RSP, rsp.encode_to_vec())])
        }
        ef::VINTAGE_MARKET_DELIVER_ITEM_REQ => {
            let req = ef::VintageMarketDeliverItemReq::decode(body).unwrap_or_default();
            let rsp = ef::VintageMarketDeliverItemRsp {
                trader_id: req.trader_id,
                retcode: 0,
            };
            Some(vec![(ef::VINTAGE_MARKET_DELIVER_ITEM_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_CHAT_REQ => {
            let rsp = ef::BeyondChatRsp {
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::BEYOND_CHAT_RSP, rsp.encode_to_vec())])
        }
        ef::CHALLENGE_FRIEND_REQ => {
            let rsp = ef::ChallengeFriendRsp {
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::CHALLENGE_FRIEND_RSP, rsp.encode_to_vec())])
        }
        ef::CHAT_CHANNEL_INVITE_REQ => {
            let req = ef::ChatChannelInviteReq::decode(body).unwrap_or_default();
            let rsp = ef::ChatChannelInviteRsp {
                dungeon_guid: req.dungeon_guid,
                retcode: 0,
                chat_channel: req.chat_channel,
                name: req.name,
                entry_id: req.entry_id,
            };
            Some(vec![(ef::CHAT_CHANNEL_INVITE_RSP, rsp.encode_to_vec())])
        }
        ef::CHAT_PLAYER_REQ => {
            let req = ef::ChatPlayerReq::decode(body).unwrap_or_default();
            let rsp = ef::ChatPlayerRsp {
                target_uid: req.target_uid,
                retcode: 0,
            };
            Some(vec![(ef::CHAT_PLAYER_RSP, rsp.encode_to_vec())])
        }
        ef::CHAT_REQ => {
            let rsp = ef::ChatRsp {
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::CHAT_RSP, rsp.encode_to_vec())])
        }
        ef::JOIN_PLAYER_SCENE_REQ => {
            let _req = ef::JoinPlayerSceneReq::decode(body).ok()?;
            let rsp = ef::JoinPlayerSceneRsp { retcode: 0 };
            Some(vec![(ef::JOIN_PLAYER_SCENE_RSP, rsp.encode_to_vec())])
        }
        ef::FRIEND_RANK_UPDATE_REQ => {
            let req = ef::FriendRankUpdateReq::decode(body).unwrap_or_default();
            let rsp = ef::FriendRankUpdateRsp {
                friend_rank_id_list: req.friend_rank_id_list,
                retcode: 0,
            };
            Some(vec![(ef::FRIEND_RANK_UPDATE_RSP, rsp.encode_to_vec())])
        }
        ef::FRIEND_REQ => {
            let rsp = ef::FriendRsp { retcode: 0 };
            Some(vec![(ef::FRIEND_RSP, rsp.encode_to_vec())])
        }
        ef::GAMBLING_CHESS_GET_SOCIAL_BRIEF_REQ => {
            let req = ef::GamblingChessGetSocialBriefReq::decode(body).unwrap_or_default();
            let rsp = ef::GamblingChessGetSocialBriefRsp {
                play_type: req.play_type,
                retcode: 0,
                config_id_list: req.config_id_list,
                schedule_id: req.schedule_id,
            };
            Some(vec![(ef::GAMBLING_CHESS_GET_SOCIAL_BRIEF_RSP, rsp.encode_to_vec())])
        }
        ef::REFRESH_BEYOND_RECOMMEND_FRIEND_REQ => {
            let req = ef::RefreshBeyondRecommendFriendReq::decode(body).unwrap_or_default();
            let rsp = ef::RefreshBeyondRecommendFriendRsp {
                tag_list: req.tag_list,
                retcode: 0,
            };
            Some(vec![(ef::REFRESH_BEYOND_RECOMMEND_FRIEND_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_DUNGEON_DOWNLOAD_EDIT_REQ => {
            let req = ef::BeyondDungeonDownloadEditReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondDungeonDownloadEditRsp {
                retcode: -1,
                guid: req.guid,
                ..Default::default()
            };
            Some(vec![(ef::BEYOND_DUNGEON_DOWNLOAD_EDIT_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_DUNGEON_DOWNLOAD_REQ => {
            let req = ef::BeyondDungeonDownloadReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondDungeonDownloadRsp {
                guid: req.guid,
                retcode: -1,
                ..Default::default()
            };
            Some(vec![(ef::BEYOND_DUNGEON_DOWNLOAD_RSP, rsp.encode_to_vec())])
        }
        ef::CHALLENGE_BRIEF_REQ => {
            let rsp = ef::ChallengeBriefRsp { retcode: 0 };
            Some(vec![(ef::CHALLENGE_BRIEF_RSP, rsp.encode_to_vec())])
        }
        ef::CHALLENGE_REQ => {
            let rsp = ef::ChallengeRsp { retcode: 0 };
            Some(vec![(ef::CHALLENGE_RSP, rsp.encode_to_vec())])
        }
        ef::COOPERATE_CHALLENGE_V2_CHANGE_DIFFICULTY_REQ => {
            let req = ef::CooperateChallengeV2ChangeDifficultyReq::decode(body).unwrap_or_default();
            let rsp = ef::CooperateChallengeV2ChangeDifficultyRsp {
                retcode: 0,
                difficulty_id: req.difficulty_id,
            };
            Some(vec![(
                ef::COOPERATE_CHALLENGE_V2_CHANGE_DIFFICULTY_RSP,
                rsp.encode_to_vec(),
            )])
        }
        ef::COOPERATE_CHALLENGE_V2_IS_READY_REQ => {
            let req = ef::CooperateChallengeV2IsReadyReq::decode(body).unwrap_or_default();
            let rsp = ef::CooperateChallengeV2IsReadyRsp {
                config_id: req.config_id,
                retcode: 0,
                is_ready: req.is_ready,
            };
            Some(vec![(ef::COOPERATE_CHALLENGE_V2_IS_READY_RSP, rsp.encode_to_vec())])
        }
        ef::COOPERATE_CHALLENGE_V2_REQ => {
            let req = ef::CooperateChallengeV2Req::decode(body).unwrap_or_default();
            let rsp = ef::CooperateChallengeV2Rsp {
                is_ready: req.is_ready,
                retcode: 0,
                avatar_id: req.avatar_id,
            };
            Some(vec![(ef::COOPERATE_CHALLENGE_V2_RSP, rsp.encode_to_vec())])
        }
        ef::DUNGEON_BRIEF_REQ => {
            let rsp = ef::DungeonBriefRsp { retcode: 0 };
            Some(vec![(ef::DUNGEON_BRIEF_RSP, rsp.encode_to_vec())])
        }
        ef::DUNGEON_GROUP_ID_REQ => {
            let req = ef::DungeonGroupIdReq::decode(body).unwrap_or_default();
            let rsp = ef::DungeonGroupIdRsp {
                retcode: 0,
                group_id: req.group_id,
                config_id: req.config_id,
                ..Default::default()
            };
            Some(vec![(ef::DUNGEON_GROUP_ID_RSP, rsp.encode_to_vec())])
        }
        ef::DUNGEON_GUID_REQ => {
            let req = ef::DungeonGuidReq::decode(body).unwrap_or_default();
            let rsp = ef::DungeonGuidRsp {
                dungeon_guid: req.dungeon_guid,
                is_add: req.is_add,
                retcode: 0,
            };
            Some(vec![(ef::DUNGEON_GUID_RSP, rsp.encode_to_vec())])
        }
        ef::DUNGEON_ID_REQ => {
            let req = ef::DungeonIdReq::decode(body).unwrap_or_default();
            let rsp = ef::DungeonIdRsp {
                dungeon_id: req.dungeon_id,
                retcode: 0,
            };
            Some(vec![(ef::DUNGEON_ID_RSP, rsp.encode_to_vec())])
        }
        ef::DUNGEON_REQ => {
            let rsp = ef::DungeonRsp { retcode: 0 };
            Some(vec![(ef::DUNGEON_RSP, rsp.encode_to_vec())])
        }
        ef::EFFIGY_CHALLENGE_V5_REQ => {
            let req = ef::EffigyChallengeV5Req::decode(body).unwrap_or_default();
            let rsp = ef::EffigyChallengeV5Rsp {
                challenge_v5_flag: req.challenge_v5_flag,
                retcode: 0,
            };
            Some(vec![(ef::EFFIGY_CHALLENGE_V5_RSP, rsp.encode_to_vec())])
        }
        ef::GALLERY_BRIEF_REQ => {
            let rsp = ef::GalleryBriefRsp { retcode: 0 };
            Some(vec![(ef::GALLERY_BRIEF_RSP, rsp.encode_to_vec())])
        }
        ef::GALLERY_ID_REQ => {
            let req = ef::GalleryIdReq::decode(body).unwrap_or_default();
            let rsp = ef::GalleryIdRsp {
                retcode: 0,
                gallery_id: req.gallery_id,
            };
            Some(vec![(ef::GALLERY_ID_RSP, rsp.encode_to_vec())])
        }
        ef::GALLERY_REQ => {
            let rsp = ef::GalleryRsp { retcode: 0 };
            Some(vec![(ef::GALLERY_RSP, rsp.encode_to_vec())])
        }
        ef::MICHIAE_MATSURI_START_BOSS_CHALLENGE_REQ => {
            let req = ef::MichiaeMatsuriStartBossChallengeReq::decode(body).unwrap_or_default();
            let rsp = ef::MichiaeMatsuriStartBossChallengeRsp {
                retcode: 0,
                schedule_id: req.schedule_id,
                michiae_matsuri_id: req.michiae_matsuri_id,
            };
            Some(vec![(
                ef::MICHIAE_MATSURI_START_BOSS_CHALLENGE_RSP,
                rsp.encode_to_vec(),
            )])
        }
        ef::ROLE_COMBAT_BRIEF_REQ => {
            let rsp = ef::RoleCombatBriefRsp { retcode: 0 };
            Some(vec![(ef::ROLE_COMBAT_BRIEF_RSP, rsp.encode_to_vec())])
        }
        ef::ROLE_COMBAT_CHANGE_REQ => {
            let rsp = ef::RoleCombatChangeRsp { retcode: 0 };
            Some(vec![(ef::ROLE_COMBAT_CHANGE_RSP, rsp.encode_to_vec())])
        }
        ef::ROLE_COMBAT_DATA_REQ => {
            let rsp = ef::RoleCombatDataRsp { retcode: 0 };
            Some(vec![(ef::ROLE_COMBAT_DATA_RSP, rsp.encode_to_vec())])
        }
        ef::ROLE_COMBAT_INFO_REQ => {
            let rsp = ef::RoleCombatInfoRsp { retcode: 0 };
            Some(vec![(ef::ROLE_COMBAT_INFO_RSP, rsp.encode_to_vec())])
        }
        ef::ROLE_COMBAT_RECORD_REQ => {
            let rsp = ef::RoleCombatRecordRsp { retcode: 0 };
            Some(vec![(ef::ROLE_COMBAT_RECORD_RSP, rsp.encode_to_vec())])
        }
        ef::ROLE_COMBAT_REQ => {
            let rsp = ef::RoleCombatRsp { retcode: 0 };
            Some(vec![(ef::ROLE_COMBAT_RSP, rsp.encode_to_vec())])
        }
        ef::ROLE_COMBAT_TEAM_SELECT_REQ => {
            let rsp = ef::RoleCombatTeamSelectRsp { retcode: 0 };
            Some(vec![(ef::ROLE_COMBAT_TEAM_SELECT_RSP, rsp.encode_to_vec())])
        }
        ef::TOWER_DEFENSE_ENTER_DUNGEON_REQ => {
            let req = ef::TowerDefenseEnterDungeonReq::decode(body).unwrap_or_default();
            let rsp = ef::TowerDefenseEnterDungeonRsp {
                level_id: req.level_id,
                is_restart: req.is_restart,
                retcode: 0,
                skill_id_list: req.skill_id_list,
            };
            Some(vec![(ef::TOWER_DEFENSE_ENTER_DUNGEON_RSP, rsp.encode_to_vec())])
        }
        ef::TOWER_DEFENSE_OPERATION_REQ => {
            let rsp = ef::TowerDefenseOperationRsp { retcode: 0 };
            Some(vec![(ef::TOWER_DEFENSE_OPERATION_RSP, rsp.encode_to_vec())])
        }
        ef::GCG_BRIEF_REQ => {
            let rsp = ef::GCGBriefRsp { retcode: 0 };
            Some(vec![(ef::GCG_BRIEF_RSP, rsp.encode_to_vec())])
        }
        ef::GCG_REQ => {
            let rsp = ef::GCGRsp {
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::GCG_RSP, rsp.encode_to_vec())])
        }
        ef::GCG_TARGET_UID_REQ => {
            let req = ef::GCGTargetUidReq::decode(body).unwrap_or_default();
            let rsp = ef::GCGTargetUidRsp {
                retcode: 0,
                target_uid: req.target_uid,
            };
            Some(vec![(ef::GCG_TARGET_UID_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_GET_RECV_GIFT_LIST_REQ => {
            let req = ef::ActivityGetRecvGiftListReq::decode(body).unwrap_or_default();
            let rsp = ef::ActivityGetRecvGiftListRsp {
                schedule_id: req.schedule_id,
                retcode: 0,
            };
            Some(vec![(ef::ACTIVITY_GET_RECV_GIFT_LIST_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_REQ => {
            let req = ef::ActivityReq::decode(body).unwrap_or_default();
            let rsp = ef::ActivityRsp {
                activity_id: req.activity_id,
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::ACTIVITY_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_SET_GIFT_WISH_REQ => {
            let req = ef::ActivitySetGiftWishReq::decode(body).unwrap_or_default();
            let rsp = ef::ActivitySetGiftWishRsp {
                retcode: 0,
                schedule_id: req.schedule_id,
            };
            Some(vec![(ef::ACTIVITY_SET_GIFT_WISH_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_STORY_REQ => {
            let req = ef::ActivityStoryReq::decode(body).unwrap_or_default();
            let rsp = ef::ActivityStoryRsp {
                play_type: req.play_type,
                activity_story_id: req.activity_story_id,
                retcode: 0,
            };
            Some(vec![(ef::ACTIVITY_STORY_RSP, rsp.encode_to_vec())])
        }
        ef::ACTIVITY_TAKE_WATCHER_REWARD_BATCH_REQ => {
            let rsp = ef::ActivityTakeWatcherRewardBatchRsp {
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::ACTIVITY_TAKE_WATCHER_REWARD_BATCH_RSP, rsp.encode_to_vec())])
        }
        ef::ACTOR_CHANGE_REQ => {
            let rsp = ef::ActorChangeRsp {
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::ACTOR_CHANGE_RSP, rsp.encode_to_vec())])
        }
        ef::AGREE_REQ => {
            let req = ef::AgreeReq::decode(body).unwrap_or_default();
            let rsp = ef::AgreeRsp {
                retcode: 0,
                is_agree: req.is_agree,
                ..Default::default()
            };
            Some(vec![(ef::AGREE_RSP, rsp.encode_to_vec())])
        }
        ef::AQUARIUM_DETECT_FISH_REQ => {
            let req = ef::AquariumDetectFishReq::decode(body).unwrap_or_default();
            let rsp = ef::AquariumDetectFishRsp {
                item_id: req.item_id,
                retcode: 0,
            };
            Some(vec![(ef::AQUARIUM_DETECT_FISH_RSP, rsp.encode_to_vec())])
        }
        ef::AQUARIUM_SELL_REQ => {
            let req = ef::AquariumSellReq::decode(body).unwrap_or_default();
            let rsp = ef::AquariumSellRsp {
                pos_id: req.pos_id,
                retcode: 0,
            };
            Some(vec![(ef::AQUARIUM_SELL_RSP, rsp.encode_to_vec())])
        }
        ef::CAGE_REQ => {
            let rsp = ef::CageRsp { retcode: 0 };
            Some(vec![(ef::CAGE_RSP, rsp.encode_to_vec())])
        }
        ef::CHANGING_READY_REQ => {
            let req = ef::ChangingReadyReq::decode(body).unwrap_or_default();
            let rsp = ef::ChangingReadyRsp {
                retcode: 0,
                changing_ready_type: req.changing_ready_type,
            };
            Some(vec![(ef::CHANGING_READY_RSP, rsp.encode_to_vec())])
        }
        ef::CHAR_MASTER_REQ => {
            let rsp = ef::CharMasterRsp { retcode: 0 };
            Some(vec![(ef::CHAR_MASTER_RSP, rsp.encode_to_vec())])
        }
        ef::CHESS_DRAW_REQ => {
            let rsp = ef::ChessDrawRsp { retcode: 0 };
            Some(vec![(ef::CHESS_DRAW_RSP, rsp.encode_to_vec())])
        }
        ef::CLIENT_SCRIPT_EVENT_REQ => {
            let req = ef::ClientScriptEventReq::decode(body).unwrap_or_default();
            let rsp = ef::ClientScriptEventRsp {
                retcode: 0,
                token: req.token,
            };
            Some(vec![(ef::CLIENT_SCRIPT_EVENT_RSP, rsp.encode_to_vec())])
        }
        ef::EDITOR_ROOM_REQ => {
            let rsp = ef::EditorRoomRsp { retcode: 0 };
            Some(vec![(ef::EDITOR_ROOM_RSP, rsp.encode_to_vec())])
        }
        ef::ENTITY_ID_REQ => {
            let req = ef::EntityIdReq::decode(body).unwrap_or_default();
            let rsp = ef::EntityIdRsp {
                entity_id: req.entity_id,
                retcode: 0,
            };
            Some(vec![(ef::ENTITY_ID_RSP, rsp.encode_to_vec())])
        }
        ef::ENTITY_REQ => {
            let req = ef::EntityReq::decode(body).unwrap_or_default();
            let rsp = ef::EntityRsp {
                entity_id: req.entity_id,
                retcode: 0,
                ..Default::default()
            };
            Some(vec![(ef::ENTITY_RSP, rsp.encode_to_vec())])
        }
        ef::EXTERNAL_RESOURCE_REQ => {
            let req = ef::ExternalResourceReq::decode(body).unwrap_or_default();
            let rsp = ef::ExternalResourceRsp {
                external_resource_id: req.external_resource_id,
                retcode: 0,
            };
            Some(vec![(ef::EXTERNAL_RESOURCE_RSP, rsp.encode_to_vec())])
        }
        ef::GAMBLING_CHESS_SETTLE_SCORE_REQ => {
            let req = ef::GamblingChessSettleScoreReq::decode(body).unwrap_or_default();
            let rsp = ef::GamblingChessSettleScoreRsp {
                retcode: 0,
                stage_id: req.stage_id,
                ..Default::default()
            };
            Some(vec![(ef::GAMBLING_CHESS_SETTLE_SCORE_RSP, rsp.encode_to_vec())])
        }
        ef::GAMBLING_CHESS_SUPPORT_RATE_UPDATE_REQ => {
            let req = ef::GamblingChessSupportRateUpdateReq::decode(body).unwrap_or_default();
            let rsp = ef::GamblingChessSupportRateUpdateRsp {
                stage_id: req.stage_id,
                retcode: 0,
            };
            Some(vec![(ef::GAMBLING_CHESS_SUPPORT_RATE_UPDATE_RSP, rsp.encode_to_vec())])
        }
        ef::GAME_REQ => {
            let rsp = ef::GameRsp { retcode: 0 };
            Some(vec![(ef::GAME_RSP, rsp.encode_to_vec())])
        }
        ef::GCG_ABC_PICK_REQ => {
            let rsp = ef::GcgAbcPickRsp { retcode: 0 };
            Some(vec![(ef::GCG_ABC_PICK_RSP, rsp.encode_to_vec())])
        }
        ef::GCG_ARENA_START_REQ => {
            let rsp = ef::GcgArenaStartRsp { retcode: 0 };
            Some(vec![(ef::GCG_ARENA_START_RSP, rsp.encode_to_vec())])
        }
        ef::HALL_REQ => {
            let rsp = ef::HallRsp { retcode: 0 };
            Some(vec![(ef::HALL_RSP, rsp.encode_to_vec())])
        }
        ef::HIDE_AND_SEEK_V4_PLAYER_CHOSEN_MAP_UPDATE_REQ => {
            let req = ef::HideAndSeekV4PlayerChosenMapUpdateReq::decode(body).unwrap_or_default();
            let rsp = ef::HideAndSeekV4PlayerChosenMapUpdateRsp {
                uid_list: req.uid_list,
                retcode: 0,
            };
            Some(vec![(
                ef::HIDE_AND_SEEK_V4_PLAYER_CHOSEN_MAP_UPDATE_RSP,
                rsp.encode_to_vec(),
            )])
        }
        ef::HIDE_AND_SEEK_V4_SELECT_SKILL_REQ => {
            let req = ef::HideAndSeekV4SelectSkillReq::decode(body).unwrap_or_default();
            let rsp = ef::HideAndSeekV4SelectSkillRsp {
                retcode: 0,
                skill_list: req.skill_list,
            };
            Some(vec![(ef::HIDE_AND_SEEK_V4_SELECT_SKILL_RSP, rsp.encode_to_vec())])
        }
        ef::ICE_CREATURE_REQ => {
            let rsp = ef::IceCreatureRsp { retcode: 0 };
            Some(vec![(ef::ICE_CREATURE_RSP, rsp.encode_to_vec())])
        }
        ef::IDX_REQ => {
            let req = ef::IdxReq::decode(body).unwrap_or_default();
            let rsp = ef::IdxRsp {
                retcode: 0,
                option_idx: req.option_idx,
            };
            Some(vec![(ef::IDX_RSP, rsp.encode_to_vec())])
        }
        ef::INSIDE_PREPARE_READY_MENTION_REQ => {
            let req = ef::InsidePrepareReadyMentionReq::decode(body).unwrap_or_default();
            let rsp = ef::InsidePrepareReadyMentionRsp {
                retcode: 0,
                inside_prepare_id: req.inside_prepare_id,
            };
            Some(vec![(ef::INSIDE_PREPARE_READY_MENTION_RSP, rsp.encode_to_vec())])
        }
        ef::INSIDE_PREPARE_REQ => {
            let req = ef::InsidePrepareReq::decode(body).unwrap_or_default();
            let rsp = ef::InsidePrepareRsp {
                inside_prepare_id: req.inside_prepare_id,
                retcode: 0,
            };
            Some(vec![(ef::INSIDE_PREPARE_RSP, rsp.encode_to_vec())])
        }
        ef::UNLOCK_COOP_CHAPTER_REQ => {
            let req = ef::UnlockCoopChapterReq::decode(body).unwrap_or_default();
            if req.chapter_id != 0 {
                state.unlocked_coop_chapters.insert(req.chapter_id);
            }
            let rsp = ef::UnlockCoopChapterRsp {
                retcode: 0,
                chapter_id: req.chapter_id,
            };
            Some(vec![(ef::UNLOCK_COOP_CHAPTER_RSP, rsp.encode_to_vec())])
        }
        ef::PLAYER_GUEST_CONFIRM_MATCH_REQ => {
            let req = ef::PlayerGuestConfirmMatchReq::decode(body).unwrap_or_default();
            let rsp = ef::PlayerGuestConfirmMatchRsp {
                match_id: req.match_type.as_ref().map_or(1, |m| m.rename_id.max(1)),
                retcode: 0,
                is_agreed: req.is_open,
                match_type: 0,
            };
            Some(vec![(ef::PLAYER_GUEST_CONFIRM_MATCH_RSP, rsp.encode_to_vec())])
        }
        ef::HIT_CLIENT_TRIVIAL_NOTIFY => {
            let _ = ef::HitClientTrivialNotify::decode(body);
            Some(Vec::new())
        }
        ef::LINK_EXPLANATION_AVATAR_ID_LIST_REQ => {
            let _ = ef::LinkExplanationAvatarIdListReq::decode(body);
            Some(Vec::new())
        }
        ef::MONSTER_CHESS_V2_ARTIFACT_SELECT_REQ => {
            let req = ef::MonsterChessV2ArtifactSelectReq::decode(body).unwrap_or_default();
            if req.card_id != 0 {
                state.monster_chess_artifacts.insert(req.card_id, req.artifact_id);
            }
            let rsp = ef::MonsterChessV2ArtifactSelectRsp {
                artifact_id: req.artifact_id,
                card_id: req.card_id,
                retcode: 0,
            };
            Some(vec![(ef::MONSTER_CHESS_V2_ARTIFACT_SELECT_RSP, rsp.encode_to_vec())])
        }
        ef::MONSTER_CHESS_V2_CARD_SELECT_REQ => {
            let req = ef::MonsterChessV2CardSelectReq::decode(body).unwrap_or_default();
            if req.card_id != 0 {
                state.monster_chess_cards.insert(req.card_id);
            }
            let rsp = ef::MonsterChessV2CardSelectRsp {
                card_id: req.card_id,
                retcode: 0,
            };
            Some(vec![(ef::MONSTER_CHESS_V2_CARD_SELECT_RSP, rsp.encode_to_vec())])
        }
        ef::MONSTER_CHESS_V2_FLAG_SELECT_REQ => {
            let req = ef::MonsterChessV2FlagSelectReq::decode(body).unwrap_or_default();
            state.monster_chess_flag_id = req.flag_id;
            let rsp = ef::MonsterChessV2FlagSelectRsp {
                flag_id: req.flag_id,
                retcode: 0,
            };
            Some(vec![(ef::MONSTER_CHESS_V2_FLAG_SELECT_RSP, rsp.encode_to_vec())])
        }
        ef::MONSTER_CHESS_V2_FLAG_UPGRADE_REQ => {
            let req = ef::MonsterChessV2FlagUpgradeReq::decode(body).unwrap_or_default();
            let rsp = ef::MonsterChessV2FlagUpgradeRsp {
                flag_guid: req.flag_guid,
                retcode: 0,
            };
            Some(vec![(ef::MONSTER_CHESS_V2_FLAG_UPGRADE_RSP, rsp.encode_to_vec())])
        }
        ef::MONSTER_SNAP_SETTLE_REQ => Some(Vec::new()),
        ef::ODETTE_CHOOSE_SCHEDULE_RESULT_REQ => {
            let req = ef::OdetteChooseScheduleResultReq::decode(body).unwrap_or_default();
            state.odette_schedule_id = req.schedule_id;
            let rsp = ef::OdetteChooseScheduleResultRsp {
                schedule_id: req.schedule_id,
                odette_id: 1,
                event_id: 0,
                retcode: 0,
            };
            Some(vec![(ef::ODETTE_CHOOSE_SCHEDULE_RESULT_RSP, rsp.encode_to_vec())])
        }
        ef::ODETTE_RESET_PLAYTHROUGH_RESULT_REQ => {
            state.odette_schedule_id = 0;
            let rsp = ef::OdetteResetPlaythroughResultRsp { retcode: 0 };
            Some(vec![(ef::ODETTE_RESET_PLAYTHROUGH_RESULT_RSP, rsp.encode_to_vec())])
        }
        ef::ODETTE_SUBMIT_EVENT_RESULT_REQ => {
            let req = ef::OdetteSubmitEventResultReq::decode(body).unwrap_or_default();
            let rsp = ef::OdetteSubmitEventResultRsp {
                odette_event_id: req.event_id,
                odette_id: req.odette_id,
                retcode: 0,
            };
            Some(vec![(ef::ODETTE_SUBMIT_EVENT_RESULT_RSP, rsp.encode_to_vec())])
        }
        ef::LAN_V6_CARD_SET_FAVORITE_REQ => {
            let req = ef::LanV6CardSetFavoriteReq::decode(body).unwrap_or_default();
            if req.is_favorite {
                state.favorite_lan_v6_cards.insert(req.card_guid);
            } else {
                state.favorite_lan_v6_cards.remove(&req.card_guid);
            }
            let rsp = ef::LanV6CardSetFavoriteRsp {
                retcode: 0,
                is_favorite: req.is_favorite,
                card_guid: req.card_guid,
            };
            Some(vec![(ef::LAN_V6_CARD_SET_FAVORITE_RSP, rsp.encode_to_vec())])
        }
        ef::LAN_V6_CARD_DELETE_REQ => {
            let req = ef::LanV6CardDeleteReq::decode(body).unwrap_or_default();
            for guid in &req.card_guid_list {
                state.favorite_lan_v6_cards.remove(guid);
            }
            let rsp = ef::LanV6CardDeleteRsp {
                retcode: 0,
                card_guid_list: req.card_guid_list,
            };
            Some(vec![(ef::LAN_V6_CARD_DELETE_RSP, rsp.encode_to_vec())])
        }
        ef::LAN_V6_DANMAKU_TECH_UPGRADE_REQ => {
            let req = ef::LanV6DanmakuTechUpgradeReq::decode(body).unwrap_or_default();
            let rsp = ef::LanV6DanmakuTechUpgradeRsp { id: req.id, retcode: 0 };
            Some(vec![(ef::LAN_V6_DANMAKU_TECH_UPGRADE_RSP, rsp.encode_to_vec())])
        }
        ef::LAN_V6_DANMAKU_TECH_GROUP_UPGRADE_REQ => {
            let req = ef::LanV6DanmakuTechGroupUpgradeReq::decode(body).unwrap_or_default();
            let rsp = ef::LanV6DanmakuTechGroupUpgradeRsp {
                v6_danmaku_id: req.v6_danmaku_id,
                retcode: 0,
            };
            Some(vec![(ef::LAN_V6_DANMAKU_TECH_GROUP_UPGRADE_RSP, rsp.encode_to_vec())])
        }
        ef::LAN_V6_TAKE_LANTERN_GIFT_REQ => {
            let req = ef::LanV6TakeLanternGiftReq::decode(body).unwrap_or_default();
            let rsp = ef::LanV6TakeLanternGiftRsp {
                guid: req.guid,
                retcode: 0,
            };
            Some(vec![(ef::LAN_V6_TAKE_LANTERN_GIFT_RSP, rsp.encode_to_vec())])
        }
        ef::TEYVAT_DISPATCH_FINISH_TASK_REQ => {
            let req = ef::TeyvatDispatchFinishTaskReq::decode(body).unwrap_or_default();
            let rsp = ef::TeyvatDispatchFinishTaskRsp {
                level_id: req.level_id,
                retcode: 0,
                dispatch_task_id_list: vec![req.aquarium_diving_task_id],
                aquarium_diving_task_id: req.aquarium_diving_task_id,
            };
            Some(vec![(ef::TEYVAT_DISPATCH_FINISH_TASK_RSP, rsp.encode_to_vec())])
        }
        ef::THEME_PARK_SIM_FIRE_EMPLOYEE_REQ => {
            let req = ef::ThemeParkSimFireEmployeeReq::decode(body).unwrap_or_default();
            let rsp = ef::ThemeParkSimFireEmployeeRsp {
                unlocked_theme_park_sim_employee_id_list: req.unlocked_theme_park_sim_employee_id_list,
                retcode: 0,
            };
            Some(vec![(ef::THEME_PARK_SIM_FIRE_EMPLOYEE_RSP, rsp.encode_to_vec())])
        }
        ef::ROGUE_BALL_RESET_LEVEL_REQ => {
            let _ = ef::RogueBallResetLevelReq::decode(body);
            let rsp = ef::RogueBallResetLevelRsp { retcode: 0 };
            Some(vec![(ef::ROGUE_BALL_RESET_LEVEL_RSP, rsp.encode_to_vec())])
        }
        ef::TAKE_REUNION_VIDEO_REWARD_REQ => {
            let _ = ef::TakeReunionVideoRewardReq::decode(body);
            let rsp = ef::TakeReunionVideoRewardRsp { retcode: 0 };
            Some(vec![(ef::TAKE_REUNION_VIDEO_REWARD_RSP, rsp.encode_to_vec())])
        }
        ef::TPS_ACCESSORY_UNLOCKED_REQ => {
            let req = ef::TpsAccessoryUnlockedReq::decode(body).unwrap_or_default();
            if req.accessory_id != 0 {
                state.unlocked_tps_accessories.insert(req.accessory_id);
            }
            let rsp = ef::TpsAccessoryUnlockedRsp {
                accessory_id: req.accessory_id,
                avatar_guid: 0,
                accessory_guid: req.accessory_guid,
                retcode: 0,
            };
            Some(vec![(ef::TPS_ACCESSORY_UNLOCKED_RSP, rsp.encode_to_vec())])
        }
        ef::STORE_UGC_REQ => {
            let req = ef::StoreUgcReq::decode(body).unwrap_or_default();
            if req.is_open {
                state.stored_ugc_guids.insert(req.ugc_guid);
            } else {
                state.stored_ugc_guids.remove(&req.ugc_guid);
            }
            let rsp = ef::StoreUgcRsp {
                is_open: req.is_open,
                ugc_guid: req.ugc_guid,
                ugc_type: req.ugc_type,
                retcode: 0,
            };
            Some(vec![(ef::STORE_UGC_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_CREATE_HALL_REQ => {
            let req = ef::BeyondCreateHallReq::decode(body).unwrap_or_default();
            state.home_hall_tags = req.hall_tag_id_list;
            state.beyond_hall_auth_mode = req.auth_mode;
            let guid = if req.beyond_hall_guid != 0 {
                req.beyond_hall_guid
            } else {
                u64::from(state.alloc_entity())
            };
            let rsp = ef::BeyondCreateHallRsp {
                retcode: 0,
                created_hall_guid: guid,
                beyond_hall_flag: true,
            };
            Some(vec![(ef::BEYOND_CREATE_HALL_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_HALL_CHANGE_AUTH_MODE_REQ => {
            let req = ef::BeyondHallChangeAuthModeReq::decode(body).unwrap_or_default();
            state.beyond_hall_auth_mode = req.auth_mode;
            state.beyond_hall_passcode = req.hall_passcode;
            let rsp = ef::BeyondHallChangeAuthModeRsp {
                hall_passcode: req.hall_passcode,
                retcode: 0,
                auth_mode: req.auth_mode,
            };
            Some(vec![(ef::BEYOND_HALL_CHANGE_AUTH_MODE_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_MCOIN_EXCHANGE_FREE_MCOIN_REQ => {
            let req = ef::BeyondMcoinExchangeFreeMcoinReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondMcoinExchangeFreeMcoinRsp { retcode: 0, id: req.id };
            Some(vec![(ef::BEYOND_MCOIN_EXCHANGE_FREE_MCOIN_RSP, rsp.encode_to_vec())])
        }
        ef::BEYOND_GACHA_GIFT_BLESS_TEXT_CHECK_RESULT_REQ => {
            let req = ef::BeyondGachaGiftBlessTextCheckResultReq::decode(body).unwrap_or_default();
            let rsp = ef::BeyondGachaGiftBlessTextCheckResultRsp {
                retcode: 0,
                name: req.name,
            };
            Some(vec![(
                ef::BEYOND_GACHA_GIFT_BLESS_TEXT_CHECK_RESULT_RSP,
                rsp.encode_to_vec(),
            )])
        }
        ef::NAV_LINK_CREATE_REQ => {
            state.nav_link_create_count = state.nav_link_create_count.saturating_add(1);
            Some(Vec::new())
        }
        ef::MARK_BATCH_DELETE_REQ => {
            let req = ef::MarkBatchDeleteReq::decode(body).unwrap_or_default();
            let rsp = ef::MarkBatchDeleteRsp {
                mark_list: req.mark_list,
                retcode: 0,
            };
            Some(vec![(ef::MARK_BATCH_DELETE_RSP, rsp.encode_to_vec())])
        }
        ef::INVESTIGATION_MONSTER_REQ => {
            let req = ef::InvestigationMonsterReq::decode(body).unwrap_or_default();
            if req.investigation_monster_id != 0 {
                state
                    .tracked_investigation_monsters
                    .insert(req.investigation_monster_id, req.client_params.clone());
            }
            let rsp = ef::InvestigationMonsterRsp {
                monster_flag: true,
                investigation_monster_id: req.investigation_monster_id,
                client_params: req.client_params,
                retcode: 0,
            };
            Some(vec![(ef::INVESTIGATION_MONSTER_RSP, rsp.encode_to_vec())])
        }
        ef::LEGEND_REQ => {
            let req = ef::LegendReq::decode(body).unwrap_or_default();
            for id in req.legend_id_list.into_iter().chain(req.local_legend_id_list) {
                if id != 0 {
                    state.seen_local_legends.insert(id);
                }
            }
            Some(vec![(ef::LEGEND_RSP, ef::LegendRsp { retcode: 0 }.encode_to_vec())])
        }
        ef::ADD_MUTELIST_REQ => {
            let req = ef::AddMutelistReq::decode(body).unwrap_or_default();
            if req.target_uid != 0 {
                state.muted_uids.insert(req.target_uid);
            }
            Some(vec![(
                ef::ADD_MUTELIST_RSP,
                ef::AddMutelistRsp { retcode: 0 }.encode_to_vec(),
            )])
        }
        ef::CHAT_TARGET_UID_REQ => {
            let req = ef::ChatTargetUidReq::decode(body).unwrap_or_default();
            if req.target_uid != 0 {
                state
                    .chat_targets
                    .insert(req.target_uid, (req.entity_guid, req.chat_id));
            }
            let rsp = ef::ChatTargetUidRsp {
                chat_id: req.chat_id,
                entity_guid: req.entity_guid,
                target_uid: req.target_uid,
                retcode: 0,
            };
            Some(vec![(ef::CHAT_TARGET_UID_RSP, rsp.encode_to_vec())])
        }
        ef::PULL_PRIVATE_CHAT_REQ => {
            let req = ef::PullPrivateChatReq::decode(body).unwrap_or_default();
            let limit = (req.pull_num as usize).clamp(1, 50);
            let history = state
                .private_chat_log
                .get(&req.target_uid)
                .map(|entries| {
                    let start = entries.len().saturating_sub(limit);
                    entries[start..].to_vec()
                })
                .unwrap_or_default();
            let rsp = ef::PullPrivateChatRsp {
                chat_info: history,
                retcode: 0,
            };
            Some(vec![(ef::PULL_PRIVATE_CHAT_RSP, rsp.encode_to_vec())])
        }
        ef::STRANGER_CHAT_REQ => {
            let req = ef::StrangerChatReq::decode(body).unwrap_or_default();
            let msg = ef::ChatInfo {
                is_read: true,
                platform_type: 3,
                time: 0,
                to_uid: req.target_uid,
                uid: 67,
                entity_guid: 0,
                chat_id: state
                    .private_chat_log
                    .get(&req.target_uid)
                    .map_or(1, |v| (v.len() as u32).saturating_add(1)),
                text: req.text,
                icon: req.icon,
            };
            if req.target_uid != 0 {
                let entry = state.private_chat_log.entry(req.target_uid).or_default();
                if entry.len() >= 100 {
                    entry.remove(0);
                }
                entry.push(msg.clone());
            }
            let rsp = ef::StrangerChatRsp {
                retcode: 0,
                chat_forbidden_endtime: 0,
                chat_info: Some(msg),
                target_uid: req.target_uid,
            };
            Some(vec![(ef::STRANGER_CHAT_RSP, rsp.encode_to_vec())])
        }
        ef::TAROT_EXCHANGE_REQ => {
            let req = ef::TarotExchangeReq::decode(body).unwrap_or_default();
            state.tarot_bgm_id = req.bgm_id;
            Some(vec![(
                ef::TAROT_EXCHANGE_RSP,
                ef::TarotExchangeRsp { retcode: 0 }.encode_to_vec(),
            )])
        }
        ef::WORKER_NOTEBOOK_REQ => {
            let req = ef::WorkerNotebookReq::decode(body).unwrap_or_default();
            if req.worker_notebook_id != 0 {
                state.worker_notebook_values.insert(req.worker_notebook_id, req.value);
            }
            let rsp = ef::WorkerNotebookRsp {
                value: req.value,
                retcode: 0,
                worker_notebook_id: req.worker_notebook_id,
            };
            Some(vec![(ef::WORKER_NOTEBOOK_RSP, rsp.encode_to_vec())])
        }
        ef::NATLAN_DRILL_REQ => {
            let req = ef::NatlanDrillReq::decode(body).unwrap_or_default();
            let rsp = ef::NatlanDrillRsp {
                retcode: 0,
                difficulty: 1,
                level_id: req.point_id,
            };
            Some(vec![(ef::NATLAN_DRILL_RSP, rsp.encode_to_vec())])
        }
        ef::REUNION_BRIEF_REQ => {
            let req = ef::ReunionBriefReq::decode(body).unwrap_or_default();
            for id in req.reunion_id_list {
                state.reunion_brief_ids.insert(id);
            }
            Some(vec![(
                ef::REUNION_BRIEF_RSP,
                ef::ReunionBriefRsp { retcode: 0 }.encode_to_vec(),
            )])
        }
        ef::REUNION_REQ => {
            let req = ef::ReunionReq::decode(body).unwrap_or_default();
            for day in &req.reward_day_list {
                state.claimed_reunion_days.insert(*day);
            }
            let rsp = ef::ReunionRsp {
                reunion_id_list: state.claimed_reunion_days.iter().copied().collect(),
                retcode: 0,
            };
            Some(vec![(ef::REUNION_RSP, rsp.encode_to_vec())])
        }
        ef::BIRD_PINBALL_REQ => {
            let req = ef::BirdPinballReq::decode(body).unwrap_or_default();
            let prev = state
                .bird_pinball_best_scores
                .get(&req.bird_entry_id)
                .copied()
                .unwrap_or(0);
            let is_new_record = req.score > prev;
            if is_new_record {
                state.bird_pinball_best_scores.insert(req.bird_entry_id, req.score);
            }
            let rsp = ef::BirdPinballRsp {
                score: req.score,
                is_succ: req.is_succ,
                retcode: 0,
                is_new_record,
            };
            Some(vec![(ef::BIRD_PINBALL_RSP, rsp.encode_to_vec())])
        }
        ef::SHOOTING_REQ => {
            let req = ef::ShootingReq::decode(body).unwrap_or_default();
            for pair in req.uint32_pair_list {
                state.shooting_records.insert(pair.key, pair.value);
            }
            Some(vec![(ef::SHOOTING_RSP, ef::ShootingRsp { retcode: 0 }.encode_to_vec())])
        }
        ef::TREASURE_REQ => Some(vec![(ef::TREASURE_RSP, ef::TreasureRsp { retcode: 0 }.encode_to_vec())]),
        ef::LEY_EQUIP_REQ => Some(vec![(
            ef::LEY_EQUIP_RSP,
            ef::LeyEquipRsp { retcode: 0 }.encode_to_vec(),
        )]),
        ef::TRAINING_GUIDE_CUSTOM_NETWORK_ACTION_REQ => {
            let req = ef::TrainingGuideCustomNetworkActionReq::decode(body).unwrap_or_default();
            state
                .training_guide_flags
                .insert((req.avatar_id, req.training_id), req.training_flag);
            let recs: Vec<ef::GetGameplayRecommendationRsp> = req
                .get_gameplay_recommendation_req_list
                .iter()
                .map(build_gameplay_recommendation_rsp)
                .collect();
            let rsp = ef::TrainingGuideCustomNetworkActionRsp {
                get_gameplay_recommendation_rsp_list: recs,
                training_id: req.training_id,
                retcode: 0,
                reason: req.reason,
                avatar_id: req.avatar_id,
                training_flag: req.training_flag,
            };
            Some(vec![(
                ef::TRAINING_GUIDE_CUSTOM_NETWORK_ACTION_RSP,
                rsp.encode_to_vec(),
            )])
        }
        ef::CREATOR_SUBSCRIBE_REQ => Some(vec![(
            ef::CREATOR_SUBSCRIBE_RSP,
            ef::CreatorSubscribeRsp { retcode: 0 }.encode_to_vec(),
        )]),
        ef::DETAILS_TEAM_CREATE_REQ => {
            let req = ef::DetailsTeamCreateReq::decode(body).unwrap_or_default();
            let rsp = ef::DetailsTeamCreateRsp {
                group_id: 1,
                retcode: 0,
                title: String::new(),
                config_id: req.config_id,
                key: String::new(),
                url: String::new(),
                entry_id: req.config_id,
            };
            Some(vec![(ef::DETAILS_TEAM_CREATE_RSP, rsp.encode_to_vec())])
        }
        ef::TPS_REWARD_CONFIG_ID_REQ => {
            let req = ef::TpsRewardConfigIdReq::decode(body).unwrap_or_default();
            state.tps_reward_config_id = req.reward_config_id;
            let rsp = ef::TpsRewardConfigIdRsp {
                retcode: 0,
                reward_config_id: req.reward_config_id,
            };
            Some(vec![(ef::TPS_REWARD_CONFIG_ID_RSP, rsp.encode_to_vec())])
        }
        ef::MV_MV2_PVP_DEFENSE_SET_REQ => {
            let req = ef::MvMv2PvpDefenseSetReq::decode(body).unwrap_or_default();
            state.pvp_defense_regions.insert(req.region_id, req.use_time);
            Some(vec![(
                ef::MV_MV2_PVP_DEFENSE_SET_RSP,
                ef::MvMv2PvpDefenseSetRsp { retcode: 0 }.encode_to_vec(),
            )])
        }
        ef::GET_GACHA_INFO_REQ => {
            if state.gacha_random == 0 {
                state.gacha_random = 12345;
            }
            Some(vec![(
                ef::GET_GACHA_INFO_RSP,
                ef::GetGachaInfoRsp {
                    gacha_random: state.gacha_random,
                    gacha_state_flag: false,
                    daily_gacha_times: state.gacha_daily_times,
                    retcode: 0,
                    gacha_flag: false,
                }
                .encode_to_vec(),
            )])
        }
        ef::DO_GACHA_REQ => {
            let req = ef::DoGachaReq::decode(body).unwrap_or_default();
            state.gacha_daily_times = state.gacha_daily_times.saturating_add(req.gacha_times.max(1));
            state.gacha_random = state.gacha_random.wrapping_add(1).max(1);
            Some(vec![(
                ef::DO_GACHA_RSP,
                ef::DoGachaRsp {
                    gacha_schedule_id: req.gacha_schedule_id,
                    new_gacha_random: state.gacha_random,
                    gacha_type: req.gacha_type,
                    gacha_times: req.gacha_times,
                    retcode: 0,
                    daily_gacha_times: state.gacha_daily_times,
                }
                .encode_to_vec(),
            )])
        }
        ef::GET_MAIL_ITEM_REQ => {
            let req = ef::GetMailItemReq::decode(body).unwrap_or_default();
            for &id in &req.mail_id_list {
                state.claimed_mail_ids.insert(id);
            }
            Some(vec![(
                ef::GET_MAIL_ITEM_RSP,
                ef::GetMailItemRsp {
                    retcode: 0,
                    mail_id_list: req.mail_id_list,
                }
                .encode_to_vec(),
            )])
        }
        ef::DEL_MAIL_REQ => {
            let req = ef::DelMailReq::decode(body).unwrap_or_default();
            for &id in &req.mail_id_list {
                state.deleted_mail_ids.insert(id);
            }
            Some(vec![(
                ef::DEL_MAIL_RSP,
                ef::DelMailRsp {
                    mail_id_list: req.mail_id_list,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }
        ef::CLIENT_SET_GAME_TIME_REQ => {
            let req = ef::ClientSetGameTimeReq::decode(body).unwrap_or_default();
            state.client_game_time = req.game_time;
            Some(vec![(
                ef::CLIENT_SET_GAME_TIME_RSP,
                ef::ClientSetGameTimeRsp {
                    game_time_locked_quest_list: Vec::new(),
                    game_time: req.game_time,
                    retcode: 0,
                    client_game_time: req.client_game_time,
                }
                .encode_to_vec(),
            )])
        }
        ef::TPS_REQ => {
            let req = ef::TpsReq::decode(body).unwrap_or_default();
            state.tps_reward_config_id = req.reward_config_id;
            let guids: Vec<u64> = state
                .equipped_tps_weapons
                .values()
                .flat_map(|v| v.iter().copied())
                .collect();
            Some(vec![(
                ef::TPS_RSP,
                ef::TpsRsp {
                    retcode: 0,
                    tps_guid_list: guids,
                    level_id: state.tps_last_restart_level,
                }
                .encode_to_vec(),
            )])
        }
        ef::ARCHIVE_PUBLISH_REQ => {
            let req = ef::ArchivePublishReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::ARCHIVE_PUBLISH_RSP,
                ef::ArchivePublishRsp {
                    retcode: 0,
                    dungeon_guid: req.dungeon_guid,
                    send_beyond_archive_publish_req: req.send_beyond_archive_publish_req,
                    is_interrupt: false,
                }
                .encode_to_vec(),
            )])
        }
        ef::ROOM_MINIMIZE_INVITE_REQ => {
            let _ = ef::RoomMinimizeInviteReq::decode(body);
            Some(vec![(
                ef::ROOM_MINIMIZE_INVITE_RSP,
                ef::RoomMinimizeInviteRsp { retcode: 0 }.encode_to_vec(),
            )])
        }
        ef::GET_BEYOND_GACHA_INFO_REQ => Some(vec![(
            ef::GET_BEYOND_GACHA_INFO_RSP,
            ef::GetBeyondGachaInfoRsp {
                gacha_flag: false,
                verify_code: 1,
                beyond_gacha_flag: false,
                retcode: 0,
            }
            .encode_to_vec(),
        )]),
        ef::BEYOND_DO_GACHA_REQ => {
            let req = ef::BeyondDoGachaReq::decode(body).unwrap_or_default();
            state.beyond_gacha_daily_times = state.beyond_gacha_daily_times.saturating_add(req.gacha_times.max(1));
            Some(vec![(
                ef::BEYOND_DO_GACHA_RSP,
                ef::BeyondDoGachaRsp {
                    beyond_flag: false,
                    beyond_config_id: req.beyond_config_id,
                    gacha_times: req.gacha_times,
                    schedule_id: req.schedule_id,
                    gacha_flag: false,
                    beyond_entry_id: req.beyond_entry_id,
                    retcode: 0,
                    daily_gacha_times: state.beyond_gacha_daily_times,
                }
                .encode_to_vec(),
            )])
        }
        ef::GET_BEYOND_PLAYER_DETAIL_REQ => {
            let req = ef::GetBeyondPlayerDetailReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::GET_BEYOND_PLAYER_DETAIL_RSP,
                ef::GetBeyondPlayerDetailRsp {
                    param: req.param,
                    retcode: 0,
                    invalid_player_uid_list: Vec::new(),
                }
                .encode_to_vec(),
            )])
        }
        ef::GET_BEYOND_PLAYER_INFO_REQ => {
            let req = ef::GetBeyondPlayerInfoReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::GET_BEYOND_PLAYER_INFO_RSP,
                ef::GetBeyondPlayerInfoRsp {
                    retcode: 0,
                    reason: req.reason,
                }
                .encode_to_vec(),
            )])
        }
        ef::TAKE_BEYOND_BATTLE_PASS_REWARD_REQ => Some(vec![(
            ef::TAKE_BEYOND_BATTLE_PASS_REWARD_RSP,
            ef::TakeBeyondBattlePassRewardRsp { retcode: 0 }.encode_to_vec(),
        )]),
        ef::BEYOND_HALL_DATA_BATCH_UPDATE_REQ => {
            let req = ef::BeyondHallDataBatchUpdateReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::BEYOND_HALL_DATA_BATCH_UPDATE_RSP,
                ef::BeyondHallDataBatchUpdateRsp {
                    retcode: 0,
                    beyond_hall_guid_list: req.beyond_hall_guid_list,
                }
                .encode_to_vec(),
            )])
        }
        ef::BEYOND_BRIEF_REQ => {
            ef::BeyondBriefReq::decode(body).ok()?;
            Some(vec![(
                ef::BEYOND_BRIEF_RSP,
                ef::BeyondBriefRsp { retcode: 0 }.encode_to_vec(),
            )])
        }
        ef::BEYOND_INFO_REQ => {
            let req = ef::BeyondInfoReq::decode(body).unwrap_or_default();
            state.beyond_info_flag = req.beyond_flag;
            Some(vec![(
                ef::BEYOND_INFO_RSP,
                ef::BeyondInfoRsp {
                    retcode: 0,
                    entry_id: 0,
                }
                .encode_to_vec(),
            )])
        }
        ef::BEYOND_NOTICE_REQ => {
            let req = ef::BeyondNoticeReq::decode(body).unwrap_or_default();
            state.beyond_notice_flag = req.beyond_flag;
            Some(vec![(
                ef::BEYOND_NOTICE_RSP,
                ef::BeyondNoticeRsp {
                    retcode: 0,
                    beyond_flag: req.beyond_flag,
                }
                .encode_to_vec(),
            )])
        }
        ef::BEYOND_WINDOW_REQ => {
            let req = ef::BeyondWindowReq::decode(body).unwrap_or_default();
            state.beyond_window_delta = req.beyond_delta;
            Some(vec![(
                ef::BEYOND_WINDOW_RSP,
                ef::BeyondWindowRsp {
                    beyond_delta: req.beyond_delta,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }
        ef::BEYOND_LEVEL_CHIP_CHANGE_REQ => Some(vec![(
            ef::BEYOND_LEVEL_CHIP_CHANGE_RSP,
            ef::BeyondLevelChipChangeRsp { retcode: 0 }.encode_to_vec(),
        )]),
        ef::BEYOND_LEVEL_OBJECTIVE_REWARD_FETCHED_REQ => {
            let req = ef::BeyondLevelObjectiveRewardFetchedReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::BEYOND_LEVEL_OBJECTIVE_REWARD_FETCHED_RSP,
                ef::BeyondLevelObjectiveRewardFetchedRsp {
                    retcode: 0,
                    dungeon_guid: req.dungeon_guid,
                    beyond_config_id: req.beyond_config_id,
                }
                .encode_to_vec(),
            )])
        }
        ef::BEYOND_PROFILE_TAG_LIST_UPDATE_REQ => Some(vec![(
            ef::BEYOND_PROFILE_TAG_LIST_UPDATE_RSP,
            ef::BeyondProfileTagListUpdateRsp { retcode: 0 }.encode_to_vec(),
        )]),
        ef::BEYOND_RECOMMEND_SHOW_LEVEL_CHANGE_REQ => {
            let req = ef::BeyondRecommendShowLevelChangeReq::decode(body).unwrap_or_default();
            state.beyond_recommend_levels = req.guid_list.clone();
            Some(vec![(
                ef::BEYOND_RECOMMEND_SHOW_LEVEL_CHANGE_RSP,
                ef::BeyondRecommendShowLevelChangeRsp {
                    retcode: 0,
                    guid_list: req.guid_list,
                }
                .encode_to_vec(),
            )])
        }
        ef::BEYOND_RECOMMEND_SHOW_LEVEL_PREFERRED_RANKING_ID_CHANGE_REQ => {
            let req = ef::BeyondRecommendShowLevelPreferredRankingIdChangeReq::decode(body).unwrap_or_default();
            state
                .beyond_preferred_rankings
                .insert(req.dungeon_guid, req.beyond_config_id);
            Some(vec![(
                ef::BEYOND_RECOMMEND_SHOW_LEVEL_PREFERRED_RANKING_ID_CHANGE_RSP,
                ef::BeyondRecommendShowLevelPreferredRankingIdChangeRsp {
                    dungeon_guid: req.dungeon_guid,
                    retcode: 0,
                    beyond_config_id: req.beyond_config_id,
                }
                .encode_to_vec(),
            )])
        }
        ef::BEYOND_REFRESH_SETTLE_LIKE_CNT_REQ => {
            let req = ef::BeyondRefreshSettleLikeCntReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::BEYOND_REFRESH_SETTLE_LIKE_CNT_RSP,
                ef::BeyondRefreshSettleLikeCntRsp {
                    beyond_level_settle_quick_like_type: req.beyond_level_settle_quick_like_type,
                    retcode: 0,
                    like_cnt_id_list: vec![1; req.beyond_settle_id_list.len()],
                    beyond_settle_id_list: req.beyond_settle_id_list,
                }
                .encode_to_vec(),
            )])
        }
        ef::BEYOND_INITIAL_ACTIVE_INFO_CHANGE_REQ => {
            let req = ef::BeyondInitialActiveInfoChangeReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::BEYOND_INITIAL_ACTIVE_INFO_CHANGE_RSP,
                ef::BeyondInitialActiveInfoChangeRsp {
                    beyond_initial_id: req.beyond_initial_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }
        ef::BEYOND_MATERIAL_DELETE_TRANSFER_REQ => {
            let _ = ef::BeyondMaterialDeleteTransferReq::decode(body);
            Some(vec![(
                ef::BEYOND_MATERIAL_DELETE_TRANSFER_RSP,
                ef::BeyondMaterialDeleteTransferRsp { retcode: 0 }.encode_to_vec(),
            )])
        }
        ef::BEYOND_GIFT_HISTORY_REQ => {
            let req = ef::BeyondGiftHistoryReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::BEYOND_GIFT_HISTORY_RSP,
                ef::BeyondGiftHistoryRsp {
                    param: req.param,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }
        ef::BEYOND_GACHA_GIFT_REQ => {
            let req = ef::BeyondGachaGiftReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::BEYOND_GACHA_GIFT_RSP,
                ef::BeyondGachaGiftRsp {
                    beyond_config_id: req.beyond_config_id,
                    uid: req.uid,
                    gacha_gift_flag: true,
                    beyond_gift_type: req.beyond_gift_type,
                    goods_id: req.goods_id,
                    config_id: req.config_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }
        ef::BEYOND_BUY_PAID_DLC_REQ => {
            let req = ef::BeyondBuyPaidDlcReq::decode(body).unwrap_or_default();
            state.beyond_purchased_dlcs.insert(req.beyond_config_id);
            Some(vec![(
                ef::BEYOND_BUY_PAID_DLC_RSP,
                ef::BeyondBuyPaidDlcRsp {
                    beyond_config_id: req.beyond_config_id,
                    retcode: 0,
                    beyond_icon_id: req.beyond_icon_id,
                    paid_dlc_flag: true,
                    dungeon_guid: req.dungeon_guid,
                }
                .encode_to_vec(),
            )])
        }
        ef::PUZZLE_FIGHTER_BRIEF_REQ => {
            let _ = ef::PuzzleFighterBriefReq::decode(body);
            Some(vec![(
                ef::PUZZLE_FIGHTER_BRIEF_RSP,
                ef::PuzzleFighterBriefRsp { retcode: 0 }.encode_to_vec(),
            )])
        }
        ef::PUZZLE_FIGHTER_DATA_REQ => {
            let _ = ef::PuzzleFighterDataReq::decode(body);
            Some(vec![(
                ef::PUZZLE_FIGHTER_DATA_RSP,
                ef::PuzzleFighterDataRsp { retcode: 0 }.encode_to_vec(),
            )])
        }
        ef::PUZZLE_FIGHTER_INFO_REQ => {
            let _ = ef::PuzzleFighterInfoReq::decode(body);
            Some(vec![(
                ef::PUZZLE_FIGHTER_INFO_RSP,
                ef::PuzzleFighterInfoRsp { retcode: 0 }.encode_to_vec(),
            )])
        }
        ef::PUZZLE_FIGHTER_SKILL_ID_REQ => {
            let req = ef::PuzzleFighterSkillIdReq::decode(body).unwrap_or_default();
            state.puzzle_fighter_skills.insert(req.puzzle_config_id, req.skill_id);
            Some(vec![(
                ef::PUZZLE_FIGHTER_SKILL_ID_RSP,
                ef::PuzzleFighterSkillIdRsp {
                    retcode: 0,
                    puzzle_config_id: req.puzzle_config_id,
                    skill_id: req.skill_id,
                }
                .encode_to_vec(),
            )])
        }
        ef::VECTOR_QUERY_REQ => {
            let req = ef::VectorQueryReq::decode(body).unwrap_or_default();
            let mut corners = Vec::new();
            if let Some(src) = req.source_pos {
                corners.push(src);
            }
            if let Some(dst) = req.destination_pos {
                corners.push(dst);
            }
            Some(vec![(
                ef::VECTOR_QUERY_RSP,
                ef::VectorQueryRsp {
                    retcode: 0,
                    query_id: req.query_id,
                    query_status: 1,
                    corners,
                }
                .encode_to_vec(),
            )])
        }
        ef::ROLE_COMBAT_REVIEW_REQ if body.is_empty() => Some(Vec::new()),
        ef::MODULE_FLAG_REQ => {
            let req = ef::ModuleFlagReq::decode(body).unwrap_or_default();
            state.module_flag = req.flag;
            Some(vec![(
                ef::MODULE_FLAG_RSP,
                ef::ModuleFlagRsp {
                    flag: req.flag,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::GLASSES_CHAT_CRAFT_REQ => {
            let req = ef::GlassesChatCraftReq::decode(body).unwrap_or_default();
            let topic_id = if req.chat_craft_id != 0 {
                req.chat_craft_id
            } else {
                req.glasses_id
            };
            let cursor = req.progress.max(req.glasses_id).max(1);
            state
                .glasses_chat_progress
                .insert(topic_id, (cursor, req.glasses_id_list.clone()));
            let notify = ef::TpsGlassesNotify {
                tps_glasses_entry: Some(ef::TpsGlassesEntry {
                    tps_glasses_info_list: vec![ef::TpsGlassesInfo {
                        glasses_id: cursor,
                        progress: cursor,
                        timestamp: 1_760_000_000,
                        glasses_id_list: req.glasses_id_list,
                        tps_glasses_id: topic_id,
                    }],
                }),
            };
            Some(vec![(ef::TPS_GLASSES_NOTIFY, notify.encode_to_vec())])
        }

        ef::SET_RELIQUARY_DEFAULT_SCHEME_REQ => {
            let req = ef::SetReliquaryDefaultSchemeReq::decode(body).unwrap_or_default();
            state
                .reliquary_default_schemes_open
                .insert(req.reliquary_set_id, req.is_open);
            Some(Vec::new())
        }
        ef::SET_RELIQUARY_LOCK_GENERAL_OPTION_REQ => {
            let req = ef::SetReliquaryLockGeneralOptionReq::decode(body).unwrap_or_default();
            state.reliquary_lock_general_options.insert(req.option_id, req.is_open);
            Some(Vec::new())
        }
        ef::RELIC_LOCK_UNLOCK_REQ => {
            let req = ef::RelicLockUnlockReq::decode(body).unwrap_or_default();
            for entry in &req.relic_lock_entry_list {
                if let Some(schemes) = state.reliquary_set_schemes.get_mut(&entry.reliquary_set_id) {
                    schemes.retain(|s| s.scheme_id != entry.scheme_id);
                }
            }
            Some(Vec::new())
        }

        ef::HOME_GET_ARRANGEMENT_INFO_REQ => {
            let req = ef::HomeGetArrangementInfoReq::decode(body).unwrap_or_default();
            let scene_arrangement_info_list: Vec<ef::HomeSceneArrangementInfo> = req
                .scene_id_list
                .into_iter()
                .filter_map(|scene_id| home_arrangement(state, scene_id))
                .collect();
            Some(vec![(
                ef::HOME_GET_ARRANGEMENT_INFO_RSP,
                ef::HomeGetArrangementInfoRsp {
                    scene_arrangement_info_list,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::HOME_UPDATE_ARRANGEMENT_INFO_REQ => {
            let req = ef::HomeUpdateArrangementInfoReq::decode(body).unwrap_or_default();
            let info = req
                .scene_arrangement_info
                .filter(|info| cn::maps::home_arrangement(info.scene_id).is_some());
            let accepted = info.is_some();
            if let Some(info) = info {
                state.home_arrangements.insert(info.scene_id, info);
            }
            Some(vec![(
                ef::HOME_UPDATE_ARRANGEMENT_INFO_RSP,
                ef::HomeUpdateArrangementInfoRsp {
                    retcode: i32::from(!accepted),
                }
                .encode_to_vec(),
            )])
        }

        ef::HOME_CHANGE_BGM_REQ => {
            let Ok(req) = ef::HomeChangeBgmReq::decode(body) else {
                return Some(Vec::new());
            };
            if !home_bgm_available(req.bgm_id) {
                return Some(Vec::new());
            }
            state.home_bgm_id = req.bgm_id;
            state.homeworld_bgm_id = req.bgm_id;
            Some(vec![(
                ef::HOME_CHANGE_BGM_NOTIFY,
                ef::HomeChangeBgmNotify { bgm_id: req.bgm_id }.encode_to_vec(),
            )])
        }

        ef::HOME_PLANT_WEED_REQ => Some(vec![(
            ef::HOME_PLANT_INFO_NOTIFY,
            ef::HomePlantInfoNotify {}.encode_to_vec(),
        )]),

        ef::HOME_UPDATE_SCENE_POINT_FISH_FARMING_INFO_REQ => {
            let req = ef::HomeUpdateScenePointFishFarmingInfoReq::decode(body).unwrap_or_default();
            if let Some(info) = req.fish_farming_info {
                state
                    .home_fish_farming
                    .insert((info.scene_id, info.local_entity_id), info.fish_id_list);
            }
            Some(Vec::new())
        }

        ef::FURNITURE_MAKE_START_REQ => {
            let req = ef::FurnitureMakeStartReq::decode(body).unwrap_or_default();
            if state.furniture_make_history.len() < 128 {
                state.furniture_make_history.push((req.make_id, req.avatar_id));
            }
            Some(Vec::new())
        }

        ef::EXIT_FISHING_REQ => Some(vec![(
            ef::EXIT_FISHING_RSP,
            ef::ExitFishingRsp { retcode: 0 }.encode_to_vec(),
        )]),

        ef::FISH_BITE_REQ => Some(vec![(
            ef::FISH_BITE_RSP,
            ef::FishBiteRsp { retcode: 0 }.encode_to_vec(),
        )]),

        ef::PLAYER_RANDOM_COOK_REQ => Some(vec![(
            ef::COOK_GRADE_DATA_NOTIFY,
            ef::CookGradeDataNotify { grade: 10 }.encode_to_vec(),
        )]),

        ef::BIG_TALENT_POINT_CONVERT_REQ => Some(Vec::new()),

        ef::PLAYER_CHAT_REQ => {
            let req = ef::PlayerChatReq::decode(body).unwrap_or_default();
            if let Some(chat) = req.chat_info.clone() {
                let log = state.channel_chat_log.entry(req.channel_id).or_default();
                if log.len() >= 64 {
                    log.remove(0);
                }
                log.push(chat);
            }
            Some(vec![(
                ef::PLAYER_CHAT_NOTIFY,
                ef::PlayerChatNotify {
                    chat_info: req.chat_info,
                    channel_id: req.channel_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::PULL_STRANGER_CHAT_REQ => {
            let req = ef::PullStrangerChatReq::decode(body).unwrap_or_default();
            let list = state
                .stranger_chat_log
                .get(&req.target_uid)
                .cloned()
                .unwrap_or_default();
            Some(vec![(
                ef::PULL_STRANGER_CHAT_RSP,
                ef::PullStrangerChatRsp {
                    chat_info_list: list,
                    retcode: 0,
                    target_uid: req.target_uid,
                }
                .encode_to_vec(),
            )])
        }

        ef::READ_STRANGER_CHAT_REQ => {
            let req = ef::ReadStrangerChatReq::decode(body).unwrap_or_default();
            if let Some(list) = state.stranger_chat_log.get_mut(&req.target_uid) {
                for msg in list {
                    msg.is_read = true;
                }
            }
            Some(vec![(
                ef::RECENT_STRANGER_CHAT_NOTIFY,
                ef::RecentStrangerChatNotify {}.encode_to_vec(),
            )])
        }

        ef::DUNGEON_CANDIDATE_TEAM_CREATE_REQ => {
            let req = ef::DungeonCandidateTeamCreateReq::decode(body).unwrap_or_default();
            state.active_candidate_dungeon = req.dungeon_id;
            state.candidate_ready = false;
            Some(vec![(
                ef::DUNGEON_CANDIDATE_TEAM_INFO_NOTIFY,
                ef::DungeonCandidateTeamInfoNotify {
                    dungeon_id: req.dungeon_id,
                    match_type: 1,
                    ready_player_uid: Vec::new(),
                }
                .encode_to_vec(),
            )])
        }

        ef::DUNGEON_CANDIDATE_TEAM_SET_READY_REQ => {
            let req = ef::DungeonCandidateTeamSetReadyReq::decode(body).unwrap_or_default();
            state.candidate_ready = req.is_ready;
            Some(vec![(
                ef::DUNGEON_CANDIDATE_TEAM_SET_READY_RSP,
                ef::DungeonCandidateTeamSetReadyRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::READ_MAIL_NOTIFY => {
            let req = ef::ReadMailNotify::decode(body).unwrap_or_default();
            for id in req.mail_id_list {
                state.claimed_mail_ids.insert(id);
            }
            Some(vec![(
                ef::MAIL_CHANGE_NOTIFY,
                ef::MailChangeNotify {
                    del_mail_id_list: Vec::new(),
                }
                .encode_to_vec(),
            )])
        }

        ef::MUSIC_GAME_START_REQ => {
            let req = ef::MusicGameStartReq::decode(body).unwrap_or_default();
            state.active_music_beatmap = req.music_basic_id;
            Some(vec![(
                ef::MUSIC_GAME_BOOK_START_RSP,
                ef::MusicGameBookStartRsp {
                    retcode: 0,
                    beatmap_id: req.music_basic_id,
                    ugc_guid: req.ugc_guid,
                }
                .encode_to_vec(),
            )])
        }

        ef::LAUNCH_FIREWORKS_REQ => {
            let scheme = ef::LaunchFireworksReq::decode(body)
                .ok()
                .and_then(|req| req.scheme_data);
            let profile = cn::profile_resources::loaded();
            let Some(scheme) = scheme.filter(|scheme| {
                scheme.scheme_id != 0
                    && scheme.fireworks_id_list.len() <= 64
                    && scheme.launch_param_list.len() <= 64
                    && profile
                        .as_deref()
                        .and_then(|p| p.extended_gameplay.as_ref())
                        .is_some_and(|data| {
                            scheme
                                .fireworks_id_list
                                .iter()
                                .all(|id| data.fireworks_ids.contains(id))
                        })
            }) else {
                return Some(Vec::new());
            };
            state.active_fireworks_scheme = Some(scheme);
            Some(vec![(
                ef::FIREWORKS_LAUNCH_DATA_NOTIFY,
                fireworks_launch_data(state).encode_to_vec(),
            )])
        }

        ef::REFORM_FIREWORKS_REQ => {
            let req = ef::ReformFireworksReq::decode(body).unwrap_or_default();
            let profile = cn::profile_resources::loaded();
            let Some(reform) = req.fireworks_reform_data.filter(|reform| {
                reform.reform_param_list.len() <= 32
                    && profile
                        .as_deref()
                        .and_then(|p| p.extended_gameplay.as_ref())
                        .is_some_and(|data| data.fireworks_ids.contains(&reform.id))
            }) else {
                return Some(Vec::new());
            };
            state.fireworks_reforms.insert(reform.id, reform.clone());
            Some(vec![(
                ef::FIREWORKS_REFORM_DATA_NOTIFY,
                ef::FireworksReformDataNotify {
                    fireworks_reform_data_list: vec![reform],
                }
                .encode_to_vec(),
            )])
        }

        ef::SET_SCENE_WEATHER_AREA_REQ => {
            let req = ef::SetSceneWeatherAreaReq::decode(body).unwrap_or_default();
            for (k, v) in req.weather_value_map {
                state.weather_area_values.insert(k, v);
            }
            Some(vec![(
                ef::WIDGET_WEATHER_WIZARD_DATA_NOTIFY,
                ef::WidgetWeatherWizardDataNotify {
                    shield_value: state.weather_wizard_shield,
                }
                .encode_to_vec(),
            )])
        }

        ef::GADGET_CHANGE_LEVEL_TAG_REQ => {
            let req = ef::GadgetChangeLevelTagReq::decode(body).unwrap_or_default();
            state.gadget_level_tags.insert(req.gadget_entity_id, req.level_tag_id);
            Some(Vec::new())
        }

        ef::SCENE_CHANGE_TAG_REQ => {
            let req = ef::SceneChangeTagReq::decode(body).unwrap_or_default();
            if req.is_add {
                state.scene_dynamic_tags.insert(req.scene_config_id);
            } else {
                state.scene_dynamic_tags.remove(&req.scene_config_id);
            }
            Some(Vec::new())
        }

        ef::WIDGET_REPORT_REQ => {
            let req = ef::WidgetReportReq::decode(body).unwrap_or_default();
            if req.weather_wizard_shield_value > 0 {
                state.weather_wizard_shield = req.weather_wizard_shield_value;
                return Some(vec![(
                    ef::WIDGET_WEATHER_WIZARD_DATA_NOTIFY,
                    ef::WidgetWeatherWizardDataNotify {
                        shield_value: state.weather_wizard_shield,
                    }
                    .encode_to_vec(),
                )]);
            }
            Some(Vec::new())
        }

        ef::ENTER_TRIAL_AVATAR_ACTIVITY_DUNGEON_REQ => {
            let req = ef::EnterTrialAvatarActivityDungeonReq::decode(body).unwrap_or_default();
            state.completed_trial_avatars.insert(req.trial_avatar_index_id);
            Some(vec![(
                ef::TRIAL_AVATAR_FIRST_PASS_DUNGEON_NOTIFY,
                ef::TrialAvatarFirstPassDungeonNotify {
                    trial_avatar_index_id: req.trial_avatar_index_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::RECEIVED_TRIAL_AVATAR_ACTIVITY_REWARD_REQ => {
            let req = ef::ReceivedTrialAvatarActivityRewardReq::decode(body).unwrap_or_default();
            state.completed_trial_avatars.insert(req.trial_avatar_index_id);
            Some(vec![(
                ef::TRIAL_AVATAR_FIRST_PASS_DUNGEON_NOTIFY,
                ef::TrialAvatarFirstPassDungeonNotify {
                    trial_avatar_index_id: req.trial_avatar_index_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::MIST_TRIAL_SELECT_AVATAR_AND_ENTER_DUNGEON_REQ => {
            let req = ef::MistTrialSelectAvatarAndEnterDungeonReq::decode(body).unwrap_or_default();
            state.completed_mist_trials.insert(req.trial_id);
            Some(vec![(
                ef::MIST_TRIAL_SETTLE_NOTIFY,
                ef::MistTrialSettleNotify {
                    first_pass_time: 1_760_000_000,
                    dungeon_scene_id: req.enter_point_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::UGC_DUNGEON_ADD_REQ => {
            let req = ef::UgcDungeonAddReq::decode(body).unwrap_or_default();
            let guid = u64::from(state.alloc_entity());
            state.ugc_dungeons.insert(guid, req.dungeon_id);
            Some(vec![(
                ef::EDIT_UGC_DUNGEON_NOTIFY,
                ef::EditUgcDungeonNotify {
                    config_id: req.room_config_id,
                    ugc_dungeon_id_list: state.ugc_dungeons.values().copied().collect(),
                }
                .encode_to_vec(),
            )])
        }

        ef::UGC_DUNGEON_SAVE_DATA_REQ => {
            let req = ef::UgcDungeonSaveDataReq::decode(body).unwrap_or_default();
            state.ugc_dungeons.entry(req.guid).or_insert(1);
            Some(vec![(
                ef::EDIT_UGC_DUNGEON_NOTIFY,
                ef::EditUgcDungeonNotify {
                    config_id: 1,
                    ugc_dungeon_id_list: state.ugc_dungeons.values().copied().collect(),
                }
                .encode_to_vec(),
            )])
        }

        ef::UGC_DUNGEON_PUBLISH_DUNGEON_REQ => {
            let req = ef::UgcDungeonPublishDungeonReq::decode(body).unwrap_or_default();
            state.published_ugc_dungeons.insert(req.guid);
            Some(vec![(
                ef::UGC_DUNGEON_PUBLISH_RESULT_NOTIFY,
                ef::UgcDungeonPublishResultNotify {
                    result: 0,
                    is_pass_audit: true,
                    guid: req.guid,
                }
                .encode_to_vec(),
            )])
        }

        ef::BEYOND_PLAY_ACTIVITY_ON_GET_RANKING_LIST_RANK_REQ => {
            let req = ef::BeyondPlayActivityOnGetRankingListRankReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::BEYOND_PLAY_ACTIVITY_ON_GET_RANKING_LIST_RANK_RSP,
                ef::BeyondPlayActivityOnGetRankingListRankRsp {
                    retcode: 0,
                    ranking_rank_guid: 1,
                    config_id: req.config_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::BEYOND_PLAYER_REPORT_REQ => {
            let req = ef::BeyondPlayerReportReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::BEYOND_PLAYER_REPORT_RSP,
                ef::BeyondPlayerReportRsp {
                    beyond_player_id: 0,
                    report_subtype: req.report_subtype,
                    report_type: req.report_type,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::SET_PLAYER_BORN_DATA_REQ => {
            let req = ef::SetPlayerBornDataReq::decode(body).unwrap_or_default();
            state.player_born_avatar = req.avatar_id;
            if !req.nick_name.is_empty() {
                state.player_born_nickname = req.nick_name.clone();
            }
            Some(vec![(
                ef::PLAYER_NICKNAME_NOTIFY,
                ef::PlayerNicknameNotify {
                    nickname: state.player_born_nickname.clone(),
                }
                .encode_to_vec(),
            )])
        }

        ef::OPEN_BLOSSOM_CIRCLE_CAMP_GUIDE_NOTIFY => {
            let req = ef::OpenBlossomCircleCampGuideNotify::decode(body).unwrap_or_default();
            let loaded = astralia_protocol::canonical::profile_resources::loaded();
            let refresh_id = if req.refresh_id > 0 {
                req.refresh_id
            } else {
                loaded
                    .as_deref()
                    .and_then(|r| r.extended_gameplay.as_ref())
                    .and_then(|eg| eg.blossom_refreshes.first().copied())
                    .unwrap_or(1)
            };
            state.active_blossom_refresh = refresh_id;
            let camp_id = req.circle_camp_id_list.first().copied().unwrap_or(1);
            Some(vec![
                (
                    ef::WORLD_OWNER_BLOSSOM_SCHEDULE_INFO_NOTIFY,
                    ef::WorldOwnerBlossomScheduleInfoNotify {
                        schedule_info: Some(ef::BlossomScheduleInfo {
                            round: 1,
                            finish_progress: 1,
                            circle_camp_id: camp_id,
                            progress: 0,
                            state: 1,
                            refresh_id,
                        }),
                    }
                    .encode_to_vec(),
                ),
                (
                    ef::BLOSSOM_CHEST_CREATE_NOTIFY,
                    ef::BlossomChestCreateNotify {
                        circle_camp_id: camp_id,
                        refresh_id,
                    }
                    .encode_to_vec(),
                ),
            ])
        }

        ef::WATCHER_EVENT_NOTIFY => {
            let req = ef::WatcherEventNotify::decode(body).unwrap_or_default();
            let entry = state.watcher_progress.entry(req.watcher_id).or_insert(0);
            *entry = entry.saturating_add(req.add_progress.max(1));
            Some(Vec::new())
        }
        ef::WATCHER_EVENT_TYPE_NOTIFY => {
            let req = ef::WatcherEventTypeNotify::decode(body).unwrap_or_default();
            let key = 0x8000_0000 | req.watcher_trigger_type;
            let entry = state.watcher_progress.entry(key).or_insert(0);
            *entry = entry.saturating_add(req.add_progress.max(1));
            Some(Vec::new())
        }
        ef::WATCHER_EVENT_STAGE_NOTIFY => {
            let req = ef::WatcherEventStageNotify::decode(body).unwrap_or_default();
            let entry = state.watcher_progress.entry(req.watcher_id).or_insert(0);
            *entry = entry.saturating_add(req.add_progress.max(1));
            Some(Vec::new())
        }

        ef::CUT_SCENE_FINISH_NOTIFY => {
            let req = ef::CutSceneFinishNotify::decode(body).unwrap_or_default();
            let first = state.completed_cutscenes.insert(req.cutscene_id);
            Some(vec![(
                ef::CUT_SCENE_END_NOTIFY,
                ef::CutSceneEndNotify {
                    cutscene_id: req.cutscene_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::CLIENT_TRIGGER_EVENT_NOTIFY => {
            let req = ef::ClientTriggerEventNotify::decode(body).unwrap_or_default();
            Some(vec![(
                ef::QUEST_UPDATE_QUEST_VAR_NOTIFY,
                ef::QuestUpdateQuestVarNotify {
                    quest_var: vec![req.event_type],
                    parent_quest_var_seq: 1,
                    parent_quest_id: req.force_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::CLIENT_SCRIPT_EVENT_NOTIFY => {
            let req = ef::ClientScriptEventNotify::decode(body).ok()?;
            Some(Vec::new())
        }

        ef::REGION_SEARCH_CHANGE_REGION_NOTIFY => Some(vec![(
            ef::ONEOFF_GATHER_POINT_DETECTOR_DATA_NOTIFY,
            ef::OneoffGatherPointDetectorDataNotify {
                raw_entries: Vec::new(),
            }
            .encode_to_vec(),
        )]),

        ef::GACHA_OPEN_WISH_NOTIFY => Some(vec![(
            ef::GACHA_SIMPLE_INFO_NOTIFY,
            ef::GachaSimpleInfoNotify { is_new: false }.encode_to_vec(),
        )]),

        ef::AVATAR_ENTER_ELEMENT_VIEW_NOTIFY => Some(Vec::new()),

        ef::DEATH_ZONE_OBSERVE_NOTIFY => {
            let req = ef::DeathZoneObserveNotify::decode(body).unwrap_or_default();
            state.active_death_zone = req.target_entity_id;
            Some(vec![(
                ef::PLAYER_DEATH_ZONE_NOTIFY,
                ef::PlayerDeathZoneNotify { cur_death_zone_id: 0 }.encode_to_vec(),
            )])
        }

        ef::SCENE_PLAY_OUTOF_REGION_NOTIFY => Some(Vec::new()),

        ef::NIGHT_CROW_GADGET_OBSERVATION_MATCH_REQ => {
            let req = ef::NightCrowGadgetObservationMatchReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::GADGET_PLAY_DATA_NOTIFY,
                ef::GadgetPlayDataNotify {
                    progress: 100,
                    entity_id: req.config_id,
                    play_type: req.entry_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::WISP_CAGE_DELIVER_ITEM_REQ => Some(vec![(
            ef::WIDGET_WISP_CAGE_DISCARD_RSP,
            ef::WidgetWispCageDiscardRsp { retcode: 0 }.encode_to_vec(),
        )]),

        ef::SCENE_AUDIO_NOTIFY => {
            let req = ef::SceneAudioNotify::decode(body).unwrap_or_default();
            let sound_name = req.param3.first().cloned().unwrap_or_default();
            if sound_name.is_empty() {
                Some(Vec::new())
            } else {
                Some(vec![(
                    ef::SCENE_PLAYER_SOUND_NOTIFY,
                    ef::ScenePlayerSoundNotify {
                        sound_name,
                        play_pos: None,
                        play_type: req.r#type,
                    }
                    .encode_to_vec(),
                )])
            }
        }

        ef::TAKE_WORLD_WATCHER_REWARD_REQ => {
            let req = ef::TakeWorldWatcherRewardReq::decode(body).unwrap_or_default();
            let valid_watcher = astralia_protocol::canonical::profile_resources::loaded()
                .and_then(|r| {
                    r.local_legends
                        .as_ref()
                        .map(|ll| ll.watcher_ids.contains(&req.watcher_id))
                })
                .unwrap_or(true);
            if req.watcher_id != 0 {
                state.claimed_world_watchers.insert(req.watcher_id);
            }
            let _ = valid_watcher;
            Some(vec![(
                ef::TAKE_WORLD_WATCHER_REWARD_RSP,
                ef::TakeWorldWatcherRewardRsp {
                    watcher_id: req.watcher_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::TEYVAT_DISPATCH_RESET_EVENT_REQ => {
            let req = ef::TeyvatDispatchResetEventReq::decode(body).unwrap_or_default();
            if req.level_id != 0 {
                state.dispatched_reset_levels.insert(req.level_id);
            }
            Some(vec![(
                ef::TEYVAT_DISPATCH_RESET_EVENT_RSP,
                ef::TeyvatDispatchResetEventRsp {
                    level_id: req.level_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::BEYOND_GET_FREE_DLC_REQ => {
            let req = ef::BeyondGetFreeDlcReq::decode(body).unwrap_or_default();
            state.beyond_free_dlcs.insert((req.dungeon_guid, req.beyond_icon_id));
            Some(vec![(
                ef::BEYOND_GET_FREE_DLC_RSP,
                ef::BeyondGetFreeDlcRsp {
                    retcode: 0,
                    dungeon_guid: req.dungeon_guid,
                    beyond_icon_id: req.beyond_icon_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::BEYOND_LEVEL_MATCH_GET_BRIEF_INFO_REQ => {
            let req = ef::BeyondLevelMatchGetBriefInfoReq::decode(body).unwrap_or_default();
            let hall_id = astralia_protocol::canonical::profile_resources::loaded()
                .and_then(|r| {
                    r.extended_gameplay
                        .as_ref()
                        .and_then(|eg| eg.beyond_halls.first().copied())
                })
                .unwrap_or(1);
            Some(vec![(
                ef::BEYOND_LEVEL_MATCH_GET_BRIEF_INFO_RSP,
                ef::BeyondLevelMatchGetBriefInfoRsp {
                    retcode: 0,
                    beyond_config_id: hall_id,
                    guid: req.guid,
                    reason: req.reason,
                    archive_upload_level_details_info: None,
                    publish_time: 1_700_000_000,
                }
                .encode_to_vec(),
            )])
        }

        ef::BEYOND_FLAG_REQ => {
            let req = ef::BeyondFlagReq::decode(body).unwrap_or_default();
            state.beyond_flag = req.beyond_flag;
            Some(vec![(
                ef::BEYOND_FLAG_RSP,
                ef::BeyondFlagRsp {
                    retcode: 0,
                    beyond_flag: state.beyond_flag,
                }
                .encode_to_vec(),
            )])
        }

        ef::BEYOND_FREQUENT_REQ => {
            let hall_id = astralia_protocol::canonical::profile_resources::loaded()
                .and_then(|r| {
                    r.extended_gameplay
                        .as_ref()
                        .and_then(|eg| eg.beyond_halls.first().copied())
                })
                .unwrap_or(1);
            Some(vec![(
                ef::BEYOND_FREQUENT_RSP,
                ef::BeyondFrequentRsp {
                    beyond_id: hall_id,
                    entry_id: hall_id,
                    group_id: 1,
                    flag: true,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::ACTIVITY_SPEED_REQ => {
            let req = ef::ActivitySpeedReq::decode(body).unwrap_or_default();
            state.active_activity_speed = req.speed;
            let activity_id = astralia_protocol::canonical::profile_resources::loaded()
                .and_then(|r| {
                    r.events
                        .as_ref()
                        .and_then(|ev| ev.events.first().map(|e| e.activity_id))
                })
                .unwrap_or(5269);
            Some(vec![(
                ef::ACTIVITY_RSP,
                ef::ActivityRsp {
                    activity_id,
                    activity_flag: true,
                    level_guid: 0,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::GCG_DIRECT_REQ => {
            let req = ef::GcgDirectReq::decode(body).unwrap_or_default();
            let _known = astralia_protocol::canonical::profile_resources::loaded()
                .and_then(|r| r.gcg_decks.as_ref().map(|d| d.collectible_ids.contains(&req.id)))
                .unwrap_or(false);
            Some(vec![(
                ef::GCG_RSP,
                ef::GCGRsp {
                    target_uid: req.id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::GAMBLING_CHESS_GET_SETTLE_PREVIEW_REQ => {
            let req = ef::GamblingChessGetSettlePreviewReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::GAMBLING_CHESS_GET_SETTLE_PREVIEW_RSP,
                ef::GamblingChessGetSettlePreviewRsp {
                    retcode: 0,
                    stage_id: req.stage_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::EDITOR_ROOM_CREATE_REQ => Some(vec![(
            ef::EDITOR_ROOM_RSP,
            ef::EditorRoomRsp { retcode: 0 }.encode_to_vec(),
        )]),

        ef::GAME_SAVE_REQ => {
            let req = ef::GameSaveReq::decode(body).unwrap_or_default();
            let guid = if req.ugc_guid != 0 {
                req.ugc_guid
            } else {
                u64::from(state.alloc_entity())
            };
            state.saved_ugc_games.insert(guid, req.ugc_type);
            Some(vec![(
                ef::GAME_SAVE_RSP,
                ef::GameSaveRsp {
                    ugc_guid: guid,
                    retcode: 0,
                    ugc_type: req.ugc_type,
                }
                .encode_to_vec(),
            )])
        }

        ef::STORE_UGC_DIRECT_REQ => {
            let req = ef::StoreUgcDirectReq::decode(body).unwrap_or_default();
            let guid = u64::from(state.alloc_entity());
            state.saved_ugc_games.insert(guid, req.ugc_type);
            Some(vec![(
                ef::STORE_UGC_RSP,
                ef::StoreUgcRsp {
                    is_open: true,
                    ugc_guid: guid,
                    ugc_type: req.ugc_type,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::GET_GLOBAL_RANK_RECORD_REQ => {
            let req = ef::GetGlobalRankRecordReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::GET_GLOBAL_RANK_RECORD_RSP,
                ef::GetGlobalRankRecordRsp {
                    config_id: req.config_id,
                    retcode: 0,
                    uid_list: req.uid_list,
                }
                .encode_to_vec(),
            )])
        }

        ef::PUZZLE_FIGHTER_REQ => {
            let req = ef::PuzzleFighterReq::decode(body).unwrap_or_default();
            state.completed_levels.insert(req.puzzle_config_id);
            Some(vec![(
                ef::PUZZLE_FIGHTER_RSP,
                ef::PuzzleFighterRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::PUZZLE_FIGHTER_RESTART_REQ => {
            let req = ef::PuzzleFighterRestartReq::decode(body).unwrap_or_default();
            let entry = state.puzzle_restarts.entry(req.level_id).or_insert(0);
            *entry = entry.saturating_add(1);
            Some(vec![(
                ef::PUZZLE_FIGHTER_RESTART_RSP,
                ef::PuzzleFighterRestartRsp {
                    is_restart: req.is_restart,
                    level_id: req.level_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::TIER_SWITCH_REQ => {
            let req = ef::TierSwitchReq::decode(body).unwrap_or_default();
            state.tier_scores.insert(req.dungeon_guid, req.score);
            Some(vec![(
                ef::TIER_SWITCH_RSP,
                ef::TierSwitchRsp {
                    retcode: 0,
                    guid: req.dungeon_guid,
                    flag: true,
                    dungeon_guid: req.dungeon_guid,
                }
                .encode_to_vec(),
            )])
        }

        ef::CART_REQ => {
            state.cart_op_count = state.cart_op_count.saturating_add(1);
            let _track_count = astralia_protocol::canonical::profile_resources::loaded()
                .and_then(|r| r.snezhnaya_content.as_ref().map(|s| s.train_tracks.len()))
                .unwrap_or(0);
            Some(vec![(ef::CART_RSP, ef::CartRsp { retcode: 0 }.encode_to_vec())])
        }

        ef::SHOOTING_DIRECT_REQ => {
            let req = ef::ShootingDirectReq::decode(body).unwrap_or_default();
            state.shooting_records.insert(req.shooting_id, 1);
            Some(vec![(ef::SHOOTING_RSP, ef::ShootingRsp { retcode: 0 }.encode_to_vec())])
        }

        ef::SCORE_REQ => {
            let req = ef::ScoreReq::decode(body).unwrap_or_default();
            if state.score_history.len() < 128 {
                state.score_history.push(req.score);
            }
            Some(vec![(ef::SCORE_RSP, ef::ScoreRsp { retcode: 0 }.encode_to_vec())])
        }

        ef::SUBSCRIBE_REQ => {
            let req = ef::SubscribeReq::decode(body).unwrap_or_default();
            state.subscribed_levels.insert(req.level, req.subscribe_flag);
            Some(vec![(
                ef::SUBSCRIBE_RSP,
                ef::SubscribeRsp {
                    subscribe_flag: req.subscribe_flag,
                    retcode: 0,
                    level: req.level,
                }
                .encode_to_vec(),
            )])
        }

        ef::IS_AGREE_REQ => {
            let req = ef::IsAgreeReq::decode(body).unwrap_or_default();
            state.draft_agreements.insert(req.draft_id, req.is_agree);
            Some(vec![(
                ef::IS_AGREE_RSP,
                ef::IsAgreeRsp {
                    retcode: 0,
                    is_agree: req.is_agree,
                }
                .encode_to_vec(),
            )])
        }

        ef::LEVEL_DIRECT_REQ => {
            let req = ef::LevelDirectReq::decode(body).unwrap_or_default();
            if req.level_id != 0 {
                state.completed_levels.insert(req.level_id);
            }
            let mut out = vec![(
                ef::LEVEL_DIRECT_RSP,
                ef::LevelDirectRsp {
                    level_id: req.level_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )];
            if let Some(tut_id) = astralia_protocol::canonical::profile_resources::loaded().and_then(|r| {
                r.extended_gameplay.as_ref().and_then(|eg| {
                    let _ = eg.trial_dungeons.len();
                    eg.tutorial_ids.first().copied()
                })
            }) && state.seen_tutorials.insert(tut_id)
            {
                out.push((
                    ef::SHOW_CLIENT_TUTORIAL_NOTIFY,
                    ef::ShowClientTutorialNotify { tutorial_id: tut_id }.encode_to_vec(),
                ));
            }
            Some(out)
        }

        ef::PERSONAL_DIRECT_REQ => {
            let req = ef::PersonalDirectReq::decode(body).unwrap_or_default();
            let mut out = Vec::new();
            if let Some(res) = astralia_protocol::canonical::profile_resources::loaded()
                && let Some(ext) = res.extended_gameplay.as_ref()
                && !ext.personal_lines.is_empty()
            {
                out.push((
                    ef::PERSONAL_LINE_ALL_DATA_RSP,
                    crate::basic_features::build_personal_line_all_data(ext).encode_to_vec(),
                ));
            }
            out.push((
                ef::PERSONAL_DIRECT_RSP,
                ef::PersonalDirectRsp {
                    retcode: 0,
                    personal_line_id: req.personal_line_id,
                }
                .encode_to_vec(),
            ));
            Some(out)
        }

        ef::PLAYER_DIRECT_REQ => Some(vec![(
            ef::PLAYER_DIRECT_RSP,
            ef::PlayerDirectRsp { retcode: 0 }.encode_to_vec(),
        )]),

        ef::TO_THE_MOON_QUERY_REQ => {
            let req = ef::ToTheMoonQueryReq::decode(body).unwrap_or_default();
            let mut corners = Vec::new();
            if let Some(src) = req.source_pos {
                corners.push(src);
            }
            if let Some(dst) = req.destination_pos {
                corners.push(dst);
            }
            Some(vec![(
                ef::VECTOR_QUERY_RSP,
                ef::ToTheMoonQueryRsp {
                    retcode: 0,
                    query_id: req.query_id,
                    query_status: 1,
                    corners,
                }
                .encode_to_vec(),
            )])
        }

        ef::ICE_CREATURE_CHANGE_REQ => {
            let req = ef::IceCreatureChangeReq::decode(body).unwrap_or_default();
            if req.guid != 0 {
                state.ice_creature_npcs.insert(req.guid, req.npc_id_list);
            }
            Some(vec![(
                ef::ICE_CREATURE_SYNC_RSP,
                ef::IceCreatureSyncRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::ICE_CREATURE_SELECT_REQ => {
            let req = ef::IceCreatureSelectReq::decode(body).unwrap_or_default();
            state.selected_ice_creatures = req.ice_creature_id_list;
            Some(vec![(
                ef::ICE_CREATURE_INFO_RSP,
                ef::IceCreatureInfoRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::ICE_CREATURE_LIKE_BATCH_REQ => {
            let req = ef::IceCreatureLikeBatchReq::decode(body).unwrap_or_default();
            let cnt = state.ice_creature_batch_likes.entry(req.guid).or_insert(0);
            *cnt = cnt.saturating_add(1);
            Some(vec![(
                ef::ICE_CREATURE_ENTRY_RSP,
                ef::IceCreatureEntryRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::ICE_CREATURE_LIKE_STORAGE_REQ => {
            let req = ef::IceCreatureLikeStorageReq::decode(body).unwrap_or_default();
            let cnt = state.ice_creature_batch_likes.entry(req.guid).or_insert(0);
            *cnt = cnt.saturating_add(1);
            Some(vec![(
                ef::ICE_CREATURE_PUT_STORAGE_RSP,
                ef::IceCreaturePutStorageRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::ICE_CREATURE_FUNCTIONFAST_REQ => Some(vec![(
            ef::ICE_CREATURE_RECORD_RSP,
            ef::IceCreatureRecordRsp { retcode: 0 }.encode_to_vec(),
        )]),

        ef::CANCEL_COOP_TASK_REQ => {
            let req = ef::CancelCoopTaskReq::decode(body).unwrap_or_default();
            if req.chapter_id != 0 {
                state.cancelled_coop_chapters.insert(req.chapter_id);
            }
            Some(vec![(
                ef::CANCEL_COOP_TASK_RSP,
                ef::CancelCoopTaskRsp {
                    retcode: 0,
                    chapter_id: req.chapter_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::TAKE_HUNTING_OFFER_REQ => {
            let req = ef::TakeHuntingOfferReq::decode(body).unwrap_or_default();
            if let Some(pair) = req.hunting_pair.as_ref() {
                state
                    .active_hunting_offers
                    .insert(req.city_id, (pair.refresh_id, pair.monster_config_id));
            }
            Some(vec![(
                ef::TAKE_HUNTING_OFFER_RSP,
                ef::TakeHuntingOfferRsp {
                    city_id: req.city_id,
                    retcode: 0,
                    hunting_pair: req.hunting_pair,
                }
                .encode_to_vec(),
            )])
        }

        ef::HOME_CLEAR_GROUP_RECORD_REQ => {
            let req = ef::HomeClearGroupRecordReq::decode(body).unwrap_or_default();
            if req.group_id != 0 {
                state.cleared_home_group_records.insert(req.group_id);
            }
            Some(vec![(
                ef::HOME_CLEAR_GROUP_RECORD_RSP,
                ef::HomeClearGroupRecordRsp {
                    retcode: 0,
                    group_id: req.group_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::QUEST_DESTROY_ENTITY_REQ => {
            let req = ef::QuestDestroyEntityReq::decode(body).unwrap_or_default();
            let mut out = Vec::new();
            if req.entity_id != 0 {
                state.destroyed_quest_entities.insert(req.entity_id);
                out.push((
                    astralia_protocol::canonical::ENTITY_DISAPPEAR_NOTIFY,
                    astralia_protocol::canonical::EntityDisappear {
                        vision: 2,
                        param: 0,
                        entities: vec![req.entity_id],
                    }
                    .encode_to_vec(),
                ));
            }
            out.push((
                ef::QUEST_DESTROY_ENTITY_RSP,
                ef::QuestDestroyEntityRsp {
                    retcode: 0,
                    quest_id: req.quest_id,
                    scene_id: req.scene_id,
                    entity_id: req.entity_id,
                }
                .encode_to_vec(),
            ));
            Some(out)
        }

        ef::QUEST_DESTROY_NPC_REQ => {
            let req = ef::QuestDestroyNpcReq::decode(body).unwrap_or_default();
            state.destroyed_quest_npcs.insert((req.parent_quest_id, req.npc_id));
            Some(vec![(
                ef::QUEST_DESTROY_NPC_RSP,
                ef::QuestDestroyNpcRsp {
                    parent_quest_id: req.parent_quest_id,
                    retcode: 0,
                    npc_id: req.npc_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::ADD_QUEST_CONTENT_PROGRESS_REQ => {
            let req = ef::AddQuestContentProgressReq::decode(body).unwrap_or_default();
            let entry = state
                .quest_content_progress
                .entry((req.content_type, req.param))
                .or_insert(0);
            *entry = entry.saturating_add(req.add_progress.max(1));
            Some(vec![(
                ef::ADD_QUEST_CONTENT_PROGRESS_RSP,
                ef::AddQuestContentProgressRsp {
                    content_type: req.content_type,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::ADD_QUEST_CONTENT_PROGRESS_BATCH_REQ => Some(vec![(
            ef::ADD_QUEST_CONTENT_PROGRESS_BATCH_RSP,
            ef::AddQuestContentProgressBatchRsp { retcode: 0 }.encode_to_vec(),
        )]),

        ef::GET_REUNION_SIGN_IN_INFO_REQ => {
            let req = ef::GetReunionSignInInfoReq::decode(body).unwrap_or_default();
            let config_id = if req.sign_in_config_id != 0 {
                req.sign_in_config_id
            } else {
                astralia_protocol::canonical::profile_resources::loaded()
                    .and_then(|r| {
                        r.extended_gameplay
                            .as_ref()
                            .and_then(|eg| eg.reunion_signins.first().copied())
                    })
                    .unwrap_or(1)
            };
            Some(vec![(
                ef::GET_REUNION_SIGN_IN_INFO_RSP,
                ef::GetReunionSignInInfoRsp {
                    sign_in_info: Some(ef::ReunionSignInInfo {
                        sign_id: 7,
                        config_id,
                        sign_in_id: 7,
                        reward_day_list: (1..=7).collect(),
                    }),
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::FASHION_WELFARE_TAKE_REWARDS_REQ => {
            let req = ef::FashionWelfareTakeRewardsReq::decode(body).unwrap_or_default();
            if req.activity_id != 0 {
                state.claimed_fashion_welfare.insert(req.activity_id);
            }
            Some(vec![(
                ef::FASHION_WELFARE_TAKE_REWARDS_RSP,
                ef::FashionWelfareTakeRewardsRsp {
                    retcode: 0,
                    activity_id: req.activity_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::ACTIVITY_GET_CAN_GIVE_FRIEND_GIFT_REQ => {
            let req = ef::ActivityGetCanGiveFriendGiftReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::ACTIVITY_GET_CAN_GIVE_FRIEND_GIFT_RSP,
                ef::ActivityGetCanGiveFriendGiftRsp {
                    gift_num_map: std::collections::HashMap::new(),
                    schedule_id: req.schedule_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::CITY_REPUTATION_DETAIL_REQ => {
            let req = ef::CityReputationDetailReq::decode(body).unwrap_or_default();
            let req_id = astralia_protocol::canonical::profile_resources::loaded()
                .and_then(|r| {
                    r.reputation.as_ref().and_then(|rep| {
                        rep.cities
                            .iter()
                            .find(|c| c.city_id == req.city_id)
                            .and_then(|c| c.requests.first().map(|req_entry| req_entry.request_id))
                    })
                })
                .unwrap_or(0);
            Some(vec![(
                ef::CITY_REPUTATION_DETAIL_RSP,
                ef::CityReputationDetailRsp {
                    retcode: 0,
                    city_id: req.city_id,
                    request_id: req_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::LEY_CHALLENGE_REQ => Some(vec![(
            ef::LEY_CHALLENGE_RSP,
            ef::LeyChallengeRsp { retcode: 0 }.encode_to_vec(),
        )]),

        ef::LEY_LINE_CHALLENGE_RECORD_COMMITED_REQ => {
            let req = ef::LeyLineChallengeRecordCommitedReq::decode(body).unwrap_or_default();
            state.committed_ley_challenges = req.challenge_id_list.clone();
            Some(vec![(
                ef::LEY_LINE_CHALLENGE_RECORD_COMMITED_RSP,
                ef::LeyLineChallengeRecordCommitedRsp {
                    is_new_record: true,
                    challenge_id_list: req.challenge_id_list,
                    retcode: 0,
                    cur_round_num: 1,
                }
                .encode_to_vec(),
            )])
        }

        ef::MP_PLAY_HOST_CHECK_REQ => {
            let req = ef::MpPlayHostCheckReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::MP_PLAY_HOST_CHECK_RSP,
                ef::MpPlayHostCheckRsp {
                    is_skip_match: req.is_skip_match,
                    wrong_uid: 0,
                    mp_play_id: req.play_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::TOWER_CHALLENGE_LEVEL_ID_REQ => {
            let req = ef::TowerChallengeLevelIdReq::decode(body).unwrap_or_default();
            state.selected_tower_level = req.level_id;
            Some(Vec::new())
        }

        ef::TOWER_RESET_REQ => {
            state.selected_tower_level = 0;
            Some(Vec::new())
        }

        ef::TOWER_CHALLENGE_SELECT_REQ => {
            let req = ef::TowerChallengeSelectReq::decode(body).unwrap_or_default();
            state.selected_tower_level = req.level_id;
            Some(Vec::new())
        }

        ef::ROLE_COMBAT_SELECT_REQ => {
            let req = ef::RoleCombatSelectReq::decode(body).unwrap_or_default();
            state.selected_role_combat_id = req.role_combat_id;
            Some(Vec::new())
        }

        ef::CHAR_MASTER_LEVEL_ID_REQ => {
            let req = ef::CharMasterLevelIdReq::decode(body).unwrap_or_default();
            state.selected_char_master_level = req.level_id;
            Some(Vec::new())
        }

        ef::CHAR_MASTER_LEVEL_REQ => Some(Vec::new()),

        ef::TPS_TRIAL_ID_REQ => {
            let req = ef::TpsTrialIdReq::decode(body).unwrap_or_default();
            state.selected_tps_trial_id = req.trial_id;
            Some(Vec::new())
        }

        ef::ACTIVITY_PHOTO_SHARE_REQ => {
            let req = ef::ActivityPhotoShareReq::decode(body).unwrap_or_default();
            if req.gallery_id != 0 {
                state.shared_photo_galleries.insert(req.gallery_id);
            }
            Some(Vec::new())
        }

        ef::PHOTOGRAPH_REQ => {
            let req = ef::PhotographReq::decode(body).unwrap_or_default();
            if req.pos_id != 0 {
                state.photographed_positions.insert(req.pos_id);
            }
            Some(Vec::new())
        }

        ef::ACTIVITY_TUTORIAL_REQ => {
            let req = ef::ActivityTutorialReq::decode(body).unwrap_or_default();
            for tid in req.activity_tutorial_id_list {
                state.completed_activity_tutorials.insert((req.activity_id, tid));
            }
            Some(Vec::new())
        }

        ef::RESIN_COST_REQ => {
            let req = ef::ResinCostReq::decode(body).unwrap_or_default();
            state.last_resin_cost = (req.config_id, req.resin_cost_type);
            Some(Vec::new())
        }

        ef::REVIVE_PROPS_REQ => {
            let req = ef::RevivePropsReq::decode(body).unwrap_or_default();
            state.last_revive_props_avatar = req.cur_avatar_guid;
            Some(Vec::new())
        }

        ef::HOMEWORLD_QUICK_EDIT_REQ => Some(Vec::new()),

        ef::HOMEWORLD_CONSTRUCT_BUILD_REQ => Some(Vec::new()),

        ef::SEEKER_DETECTOR_LOAD_REQ => {
            let req = ef::SeekerDetectorLoadReq::decode(body).unwrap_or_default();
            state.seeker_detector_loads.insert(req.material_id, req.flag);
            Some(Vec::new())
        }

        ef::CLUE_SHOP_EXCHANGE_REQ => {
            let req = ef::ClueShopExchangeReq::decode(body).unwrap_or_default();
            if req.id != 0 {
                state.clue_shop_exchanges.insert(req.id);
            }
            Some(Vec::new())
        }

        ef::GCG_MATCH_LEVEL_ID_REQ => {
            let req = ef::GcgMatchLevelIdReq::decode(body).unwrap_or_default();
            state.selected_gcg_match_level = req.level_id;
            Some(Vec::new())
        }

        ef::GCG_ARENA_SCHEDULE_ID_REQ => {
            let req = ef::GcgArenaScheduleIdReq::decode(body).unwrap_or_default();
            state.selected_gcg_arena_schedule = req.schedule_id;
            Some(Vec::new())
        }

        ef::REFRESH_BACKGROUND_AVATAR_REQ => Some(vec![(
            ef::REFRESH_BACKGROUND_AVATAR_RSP,
            ef::RefreshBackgroundAvatarRsp {
                hp_full_time_map: std::collections::HashMap::new(),
                retcode: 0,
            }
            .encode_to_vec(),
        )]),

        ef::GET_SET_WEAPON_LOCK_STATE_BATCH_REQ => {
            let req = ef::GetSetWeaponLockStateBatchReq::decode(body).unwrap_or_default();
            for guid in req.equip_guid_list {
                if guid != 0 {
                    state.batch_weapon_locks.insert(guid, req.is_locked);
                }
            }
            Some(vec![(
                ef::GET_SET_WEAPON_LOCK_STATE_BATCH_RSP,
                ef::GetSetWeaponLockStateBatchRsp {
                    retcode: 0,
                    is_locked: req.is_locked,
                }
                .encode_to_vec(),
            )])
        }

        ef::FURNITURE_MAKE_QUERY_REQ => {
            let slot_num = astralia_protocol::canonical::profile_resources::loaded()
                .and_then(|r| {
                    r.extended_gameplay
                        .as_ref()
                        .map(|e| if e.furniture_formulas.is_empty() { 5u32 } else { 5u32 })
                })
                .unwrap_or(5);
            Some(vec![(
                ef::FURNITURE_MAKE_QUERY_RSP,
                ef::FurnitureMakeQueryRsp {
                    retcode: 0,
                    furniture_make_slot_num: slot_num,
                }
                .encode_to_vec(),
            )])
        }

        ef::HOMEWORLD_CHANGE_REQ => {
            let req = ef::HomeworldChangeReq::decode(body).unwrap_or_default();
            let accepted = home_bgm_available(req.bgm_id);
            let mut out = Vec::new();
            if accepted {
                state.home_bgm_id = req.bgm_id;
                state.homeworld_bgm_id = req.bgm_id;
                out.push((
                    ef::HOME_CHANGE_BGM_NOTIFY,
                    ef::HomeChangeBgmNotify { bgm_id: req.bgm_id }.encode_to_vec(),
                ));
            }
            out.push((
                ef::HOMEWORLD_CHANGE_RSP,
                ef::HomeworldChangeRsp {
                    retcode: i32::from(!accepted),
                }
                .encode_to_vec(),
            ));
            Some(out)
        }

        ef::HOME_RESOURCE_TAKE_FETTER_EXP_REQ if body.is_empty() => Some(vec![(
            ef::HOME_RESOURCE_TAKE_FETTER_EXP_RSP,
            ef::HomeResourceTakeFetterExpRsp {
                retcode: 0,
                fetter_exp: None,
            }
            .encode_to_vec(),
        )]),

        ef::ROLE_COMBAT_GET_RENT_INFO_REQ => Some(vec![(
            ef::ROLE_COMBAT_GET_RENT_INFO_RSP,
            ef::RoleCombatGetRentInfoRsp { retcode: 0 }.encode_to_vec(),
        )]),

        ef::ROLE_COMBAT_GET_FRIEND_BRIEF_RENT_INFO_REQ => Some(vec![(
            ef::ROLE_COMBAT_GET_FRIEND_BRIEF_RENT_INFO_RSP,
            ef::RoleCombatGetFriendBriefRentInfoRsp { retcode: 0 }.encode_to_vec(),
        )]),

        ef::FISHES_PREPARE_REQ => {
            let req = ef::FishesPrepareReq::decode(body).unwrap_or_default();
            state.prepared_fish_pool_id = req.fish_pool_id;
            Some(vec![(
                ef::FISHES_PREPARE_RSP,
                ef::FishesPrepareRsp {
                    retcode: 0,
                    fish_pool_id: req.fish_pool_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::GAME_MUSIC_BASIC_ID_REQ => {
            let req = ef::GameMusicBasicIdReq::decode(body).unwrap_or_default();
            state.selected_music_basic_id = req.music_basic_id;
            let game_id_list = astralia_protocol::canonical::profile_resources::loaded()
                .and_then(|r| r.extended_gameplay.as_ref().map(|e| e.music_albums.clone()))
                .unwrap_or_default();
            Some(vec![(
                ef::GAME_MUSIC_BASIC_ID_RSP,
                ef::GameMusicBasicIdRsp {
                    music_basic_id: req.music_basic_id,
                    game_id_list,
                    retcode: 0,
                    ugc_guid: req.ugc_guid,
                }
                .encode_to_vec(),
            )])
        }

        ef::CHAR_MASTER_PREVIEW_TRIAL_AVATAR_REQ => {
            let req = ef::CharMasterPreviewTrialAvatarReq::decode(body).unwrap_or_default();
            state.previewed_char_master_level = req.level_id;
            Some(vec![(
                ef::CHAR_MASTER_PREVIEW_TRIAL_AVATAR_RSP,
                ef::CharMasterPreviewTrialAvatarRsp {
                    level_id: req.level_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::HUNTING_V2_OFFER_REQ => {
            let req = ef::HuntingV2OfferReq::decode(body).unwrap_or_default();
            let config_id = if req.config_id != 0 {
                req.config_id
            } else {
                astralia_protocol::canonical::profile_resources::loaded()
                    .and_then(|r| {
                        r.extended_gameplay.as_ref().and_then(|e| {
                            e.hunting_offers
                                .iter()
                                .find(|h| h.city_id == req.city_id)
                                .or_else(|| e.hunting_offers.first())
                                .map(|h| h.refresh_id)
                        })
                    })
                    .unwrap_or(1)
            };
            state
                .accepted_hunting_v2_offers
                .insert((req.city_id, req.tribal_id), config_id);
            Some(vec![(
                ef::HUNTING_V2_OFFER_RSP,
                ef::HuntingV2OfferRsp {
                    config_id,
                    city_id: req.city_id,
                    tribal_id: req.tribal_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::GET_OP_ACTIVITY_INFO_REQ => {
            let req = ef::GetOpActivityInfoReq::decode(body).unwrap_or_default();
            let op_activity_info_list: Vec<ef::OpActivityInfo> =
                astralia_protocol::canonical::profile_resources::loaded()
                    .and_then(|r| r.events.as_ref().map(|e| e.events.clone()))
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|ev| req.schedule_id == 0 || ev.schedule_id == req.schedule_id)
                    .take(8)
                    .map(|ev| ef::OpActivityInfo {
                        begin_time: 1_700_000_000,
                        end_time: 1_924_992_000,
                        is_has_change: false,
                        schedule_id: ev.schedule_id,
                        activity_id: ev.activity_id,
                        op_activity_id_list: ev.conditions,
                    })
                    .collect();
            Some(vec![(
                ef::GET_OP_ACTIVITY_INFO_RSP,
                ef::GetOpActivityInfoRsp {
                    retcode: 0,
                    op_activity_info_list,
                }
                .encode_to_vec(),
            )])
        }

        ef::ACTIVITY_GET_MONSTER_ID_LIST_REQ => {
            let req = ef::ActivityGetMonsterIdListReq::decode(body).unwrap_or_default();
            let monster_id_list: Vec<u32> = astralia_protocol::canonical::profile_resources::loaded()
                .and_then(|r| {
                    r.investigations
                        .as_ref()
                        .map(|inv| inv.monsters.iter().take(16).map(|m| m.id).collect())
                })
                .unwrap_or_default();
            Some(vec![(
                ef::ACTIVITY_GET_MONSTER_ID_LIST_RSP,
                ef::ActivityGetMonsterIdListRsp {
                    monster_id_list,
                    group_id: req.group_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::COOPERATE_CHALLENGE_V2_SHOW_BUFF_BAR_REQ => {
            state.coop_challenge_v2_buff_bar_visible = !state.coop_challenge_v2_buff_bar_visible;
            Some(vec![(
                ef::COOPERATE_CHALLENGE_V2_SHOW_BUFF_BAR_RSP,
                ef::CooperateChallengeV2ShowBuffBarRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::REQUEST_UNLOCK_QUEST_EVENTS_ITEM_REQ => {
            let req = ef::RequestUnlockQuestEventsItemReq::decode(body).unwrap_or_default();
            if req.events_id != 0 {
                state.unlocked_quest_events_items.insert(req.events_id);
            }
            for id in req.events_id_list {
                if id != 0 {
                    state.unlocked_quest_events_items.insert(id);
                }
            }
            Some(vec![(
                ef::REQUEST_UNLOCK_QUEST_EVENTS_ITEM_RSP,
                ef::RequestUnlockQuestEventsItemRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::PLAYER_APPLY_MP_JOIN_REQ => {
            let req = ef::PlayerApplyMpJoinReq::decode(body).unwrap_or_default();
            state.last_mp_join_target_uid = req.target_uid;
            Some(vec![(
                ef::PLAYER_APPLY_MP_JOIN_RSP,
                ef::PlayerApplyMpJoinRsp {
                    target_uid: req.target_uid,
                    param: 0,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::GET_RECENT_MP_PLAYER_LIST_REQ => Some(vec![(
            ef::GET_RECENT_MP_PLAYER_LIST_RSP,
            ef::GetRecentMpPlayerListRsp {
                retcode: 0,
                recent_beyond_player_uid_list: Vec::new(),
            }
            .encode_to_vec(),
        )]),

        ef::COOP_SYNC_REQ => {
            let chapter_id = astralia_protocol::canonical::profile_resources::loaded()
                .and_then(|r| {
                    r.extended_gameplay
                        .as_ref()
                        .and_then(|e| e.coop_chapters.first().copied())
                })
                .unwrap_or(0);
            Some(vec![(
                ef::COOP_SYNC_RSP,
                ef::CoopSyncRsp {
                    retcode: 0,
                    chapter_id,
                    schedule_id: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::DUNGEON_CHANGE_REQ => {
            let req = ef::DungeonChangeReq::decode(body).unwrap_or_default();
            state.dungeon_change_config_id = req.config_id;
            Some(vec![(
                ef::DUNGEON_CHANGE_RSP,
                ef::DungeonChangeRsp {
                    retcode: 0,
                    config_id: req.config_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::DUNGEON_ENTITY_REQ => {
            let req = ef::DungeonEntityReq::decode(body).unwrap_or_default();
            state.last_dungeon_entity_req = (req.entity_id, req.config_id);
            Some(vec![(
                ef::DUNGEON_ENTITY_RSP,
                ef::DungeonEntityRsp {
                    config_id: req.config_id,
                    retcode: 0,
                    entity_id: req.entity_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::DUNGEON_UGC_REQ => {
            let req = ef::DungeonUgcReq::decode(body).unwrap_or_default();
            if req.is_add {
                state.starred_ugc_dungeons.insert(req.dungeon_guid, req.room_id);
            } else {
                state.starred_ugc_dungeons.remove(&req.dungeon_guid);
            }
            Some(vec![(
                ef::DUNGEON_UGC_RSP,
                ef::DungeonUgcRsp {
                    room_id: req.room_id,
                    is_add: req.is_add,
                    retcode: 0,
                    dungeon_guid: req.dungeon_guid,
                }
                .encode_to_vec(),
            )])
        }

        ef::UGC_DUNGEON_SEARCH_REQ => {
            let req = ef::UgcDungeonSearchReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::UGC_DUNGEON_SEARCH_RSP,
                ef::UgcDungeonSearchRsp {
                    starred_dungeon_room_type: req.starred_dungeon_room_type,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::THEME_PARK_ZOO_DO_GACHA_REQ => {
            let req = ef::ThemeParkZooDoGachaReq::decode(body).unwrap_or_default();
            let count = req.gacha_times.clamp(1, 10);
            let mut pulled = Vec::with_capacity(count as usize);
            for i in 0..count {
                let id = ((state.zoo_gacha_pulls.len() as u32 + i) % 12) + 1;
                pulled.push(id);
            }
            state.zoo_gacha_pulls.extend_from_slice(&pulled);
            Some(vec![(
                ef::THEME_PARK_ZOO_DO_GACHA_RSP,
                ef::ThemeParkZooDoGachaRsp {
                    retcode: 0,
                    do_gacha_id_list: pulled,
                }
                .encode_to_vec(),
            )])
        }

        ef::BEYOND_GACHA_WISH_REQ => {
            let req = ef::BeyondGachaWishReq::decode(body).unwrap_or_default();
            state
                .beyond_gacha_wishes
                .insert(req.schedule_id, (req.wish_id, req.wish_item_id, req.wish_flag));
            Some(vec![(
                ef::BEYOND_GACHA_WISH_RSP,
                ef::BeyondGachaWishRsp {
                    retcode: 0,
                    gacha_wish_id: req.wish_id,
                    wish_flag: req.wish_flag,
                    wish_item_id: req.wish_item_id,
                    gacha_wish_info: Some(ef::IsBeyondGachaWishInfo {
                        gacha_wish_id: req.wish_id,
                        is_beyond_gacha_wish: req.wish_flag,
                        wish_item_id: req.wish_item_id,
                    }),
                    schedule_id: req.schedule_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::BEYOND_CREATOR_SUBSCRIBE_REQ => {
            let req = ef::BeyondCreatorSubscribeReq::decode(body).unwrap_or_default();
            let now_subscribed = if state.subscribed_beyond_creator_levels.contains(&req.level) {
                state.subscribed_beyond_creator_levels.remove(&req.level);
                false
            } else {
                state.subscribed_beyond_creator_levels.insert(req.level);
                true
            };
            Some(vec![(
                ef::BEYOND_CREATOR_SUBSCRIBE_RSP,
                ef::BeyondCreatorSubscribeRsp {
                    creator_subscribe_flag: now_subscribed,
                    retcode: 0,
                    level: req.level,
                }
                .encode_to_vec(),
            )])
        }

        ef::BEYOND_GET_FRIEND_CHIP_BRIEF_REQ => {
            let req = ef::BeyondGetFriendChipBriefReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::BEYOND_GET_FRIEND_CHIP_BRIEF_RSP,
                ef::BeyondGetFriendChipBriefRsp {
                    retcode: 0,
                    level_guid: req.level_guid,
                    param: req.param,
                }
                .encode_to_vec(),
            )])
        }

        ef::BEYOND_PLAYER_SOCIAL_LIKE_REQ => {
            let req = ef::BeyondPlayerSocialLikeReq::decode(body).unwrap_or_default();
            if req.target_uid != 0 {
                state.beyond_social_likes.insert(req.target_uid, req.like_id);
            }
            Some(vec![(
                ef::BEYOND_PLAYER_SOCIAL_LIKE_RSP,
                ef::BeyondPlayerSocialLikeRsp {
                    target_uid: req.target_uid,
                    social_like_timestamp: 1_750_000_000,
                    retcode: 0,
                    social_like_id: req.like_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::BEYOND_SOCIAL_LIKE_READED_REQ => Some(vec![(
            ef::BEYOND_SOCIAL_LIKE_READED_RSP,
            ef::BeyondSocialLikeReadedRsp { retcode: 0 }.encode_to_vec(),
        )]),

        ef::BEYOND_GIFT_DELETE_HISTORY_REQ => {
            let req = ef::BeyondGiftDeleteHistoryReq::decode(body).unwrap_or_default();
            if !req.transaction.is_empty() {
                state.deleted_beyond_gift_txs.insert(req.transaction.clone());
            }
            Some(vec![(
                ef::BEYOND_GIFT_DELETE_HISTORY_RSP,
                ef::BeyondGiftDeleteHistoryRsp {
                    transaction: req.transaction,
                    gift_history_flag: req.gift_history_flag,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::BEYOND_IS_READY_REQ => {
            let req = ef::BeyondIsReadyReq::decode(body).unwrap_or_default();
            state.beyond_ready_configs.insert(req.config_id, req.is_ready);
            Some(vec![(
                ef::BEYOND_IS_READY_RSP,
                ef::BeyondIsReadyRsp {
                    config_id: req.config_id,
                    retcode: 0,
                    is_ready: req.is_ready,
                }
                .encode_to_vec(),
            )])
        }

        ef::FRIEND_RANK_PUBLIC_UPDATE_REQ => {
            let req = ef::FriendRankPublicUpdateReq::decode(body).unwrap_or_default();
            state.friend_rank_public_flags.insert(req.rank_id, req.is_on);
            Some(vec![(
                ef::FRIEND_RANK_PUBLIC_UPDATE_RSP,
                ef::FriendRankPublicUpdateRsp {
                    retcode: 0,
                    is_on: req.is_on,
                    rank_id: req.rank_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::GET_COMPOUND_DATA_REQ => {
            let unlock_compound_list = astralia_protocol::canonical::profile_resources::loaded()
                .map(|r| r.compound_ids.clone())
                .unwrap_or_default();
            Some(vec![(
                ef::GET_COMPOUND_DATA_RSP,
                ef::GetCompoundDataRsp {
                    unlock_compound_list,
                    retcode: 0,
                    compound_que_data_list: Vec::new(),
                }
                .encode_to_vec(),
            )])
        }

        ef::FURNITURE_MAKE_START_BATCH_REQ => {
            let req = ef::FurnitureMakeStartBatchReq::decode(body).unwrap_or_default();
            let now_sec = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(1_700_000_000, |d| d.as_secs() as u32);
            for info in req.info_list.into_iter().take(10) {
                let idx = state.furniture_make_slots.len() as u32;
                state.furniture_make_slots.push(ef::FurnitureMakeDataEntry {
                    begin_time: now_sec,
                    accelerate_time: 0,
                    index: idx,
                    dur_time: 0,
                    make_id: info.make_id,
                    avatar_id: info.avatar_id,
                });
            }
            if state.furniture_make_slots.len() > 20 {
                let excess = state.furniture_make_slots.len() - 20;
                state.furniture_make_slots.drain(0..excess);
            }
            Some(vec![(
                ef::FURNITURE_MAKE_REFRESH_SLOT_RSP,
                ef::FurnitureMakeRefreshSlotRsp {
                    retcode: 0,
                    furniture_make_slot: Some(ef::FurnitureMakeSlotInfo {
                        furniture_make_data_list: state.furniture_make_slots.clone(),
                    }),
                }
                .encode_to_vec(),
            )])
        }

        ef::EDITMODE_SETUP_REQ => {
            let req = ef::EditmodeSetupReq::decode(body).unwrap_or_default();
            state.editmode_config_id = req.config_id;
            Some(vec![(
                ef::EDITMODE_SETUP_RSP,
                ef::EditmodeSetupRsp {
                    retcode: 0,
                    config_id: req.config_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::GADGET_TREE_REQ => {
            let req = ef::GadgetTreeReq::decode(body).unwrap_or_default();
            if let Some(tree) = req.custom_gadget_tree_info.clone() {
                state.custom_gadget_trees.insert(req.entity_id, tree);
            }
            Some(vec![
                (
                    ef::GADGET_CUSTOM_TREE_INFO_NOTIFY,
                    ef::GadgetCustomTreeInfoNotify {
                        gadget_entity_id: req.entity_id,
                        custom_gadget_tree_info: req.custom_gadget_tree_info,
                    }
                    .encode_to_vec(),
                ),
                (
                    ef::CUSTOM_GADGET_SUBMIT_RSP,
                    ef::CustomGadgetSubmitRsp { retcode: 0 }.encode_to_vec(),
                ),
            ])
        }

        ef::SEEKER_MARK_REQ => {
            let req = ef::SeekerMarkReq::decode(body).unwrap_or_default();
            state.seeker_marks.insert(req.material_id, (req.entity_id, req.flag));
            Some(vec![
                (
                    ef::SEEKER_MARK_NOTIFY,
                    ef::SeekerMarkNotify {
                        material_id: req.material_id,
                    }
                    .encode_to_vec(),
                ),
                (
                    ef::SEEKER_MARK_RSP,
                    ef::SeekerMarkRsp {
                        material_id: req.material_id,
                        flag: req.flag,
                        retcode: 0,
                    }
                    .encode_to_vec(),
                ),
            ])
        }

        ef::STAGE_RESULT_CASE_REQ => {
            let req = ef::StageResultCaseReq::decode(body).unwrap_or_default();
            state
                .stage_result_cases
                .insert(req.detector_mark_id, (req.material_id, req.is_succ));
            Some(vec![(
                ef::STAGE_RESULT_CASE_RSP,
                ef::StageResultCaseRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::ADVENTURER_STATUE_THROW_DRIFT_BOTTLE_REQ => {
            state.drift_bottle_throws = state.drift_bottle_throws.saturating_add(1);
            Some(vec![(
                ef::GET_ADVENTURER_STATUE_THROW_DRIFT_BOTTLE_RSP,
                ef::GetAdventurerStatueThrowDriftBottleRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::ADVENTURER_STATUE_DRIFT_BOTTLE_REPLY_REQ => {
            let req = ef::AdventurerStatueDriftBottleReplyReq::decode(body).unwrap_or_default();
            if req.guid != 0 {
                state.drift_bottle_replies.insert(req.guid, req.sticker_id);
            }
            Some(vec![(
                ef::ADVSTATUE_REPLYSUC_RSP,
                ef::AdvstatueReplysucRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::CURATORIUM_STAFF_PICK_REQ => {
            let req = ef::CuratoriumStaffPickReq::decode(body).unwrap_or_default();
            let entry = state.weapon_staff_picks.entry(req.target_weapon_guid).or_default();
            if req.staff_pick_id != 0 {
                entry.insert(req.staff_pick_id);
            }
            let awaken_point_id_list: Vec<u32> = entry.iter().copied().collect();
            let awaken_point_equip_value_map: HashMap<u32, u32> =
                awaken_point_id_list.iter().copied().map(|id| (id, 1)).collect();
            Some(vec![(
                ef::CURATORIUM_STAFF_PICK_RSP,
                ef::CuratoriumStaffPickRsp {
                    awaken_point_id_list,
                    retcode: 0,
                    target_weapon_guid: req.target_weapon_guid,
                    awaken_point_equip_value_map,
                }
                .encode_to_vec(),
            )])
        }

        ef::TEAM_SELECT_AVATAR_GUID_REQ => {
            let req = ef::TeamSelectAvatarGuidReq::decode(body).unwrap_or_default();
            let cur_avatar_guid = req.avatar_guid_list.first().copied().unwrap_or(0);
            state.selected_team_avatar_guids = req.avatar_guid_list.clone();
            Some(vec![(
                ef::TEAM_REFRESH_AVATAR_GUID_RSP,
                ef::TeamRefreshAvatarGuidRsp {
                    avatar_team_guid_list: req.avatar_guid_list,
                    cur_avatar_guid,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::COSTUME_CREATE_REQ => {
            let req = ef::CostumeCreateReq::decode(body).unwrap_or_default();
            let costume_id = if req.costume_id != 0 {
                req.costume_id
            } else {
                req.costume_config_id.max(1)
            };
            state
                .created_costumes
                .insert(costume_id, (req.avatar_id, req.avatar_name, req.config_id));
            Some(vec![(
                ef::BEYOND_COSTUME_POST_INFO_UPDATE_RSP,
                ef::BeyondCostumePostInfoUpdateRsp { costume_id, retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::COSTUME_WALL_REQ => {
            let req = ef::CostumeWallReq::decode(body).unwrap_or_default();
            state.costume_wall_flags = (req.costume_flag, req.opt_flag, req.flag, req.state_flag);
            Some(vec![(
                ef::BEYOND_COSTUME_SET_DISPLAY_RSP,
                ef::BeyondCostumeSetDisplayRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::LOCKED_UNLOCK_REQ => {
            let req = ef::LockedUnlockReq::decode(body).unwrap_or_default();
            if req.config_id != 0 {
                state.unlocked_config_ids.insert(req.config_id);
            }
            Some(vec![(
                ef::LOCKED_UNLOCK_RSP,
                ef::LockedUnlockRsp {
                    config_id: req.config_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::REMOVE_MUTELIST_REQ => {
            let req = ef::RemoveMutelistReq::decode(body).unwrap_or_default();
            state.muted_uids.remove(&req.target_uid);
            Some(vec![(
                ef::REMOVE_MUTELIST_RSP,
                ef::RemoveMutelistRsp {
                    retcode: 0,
                    target_uid: req.target_uid,
                }
                .encode_to_vec(),
            )])
        }

        ef::LAN_V5_GREETING_CARD_SET_COMMUNITY_CARD_LIKED_REQ => {
            let req = ef::LanV5GreetingCardSetCommunityCardLikedReq::decode(body).unwrap_or_default();
            state
                .lan_v5_liked_cards
                .insert(req.ugc_guid, (req.ugc_type, req.greeting_community_flag));
            Some(vec![(
                ef::LAN_V5_GREETING_CARD_SET_COMMUNITY_CARD_LIKED_RSP,
                ef::LanV5GreetingCardSetCommunityCardLikedRsp {
                    ugc_type: req.ugc_type,
                    retcode: 0,
                    greeting_community_flag: req.greeting_community_flag,
                    ugc_guid: req.ugc_guid,
                }
                .encode_to_vec(),
            )])
        }

        ef::LAN_V5_GREETING_CARD_GET_RECEIVED_BRIEF_REQ => {
            let req = ef::LanV5GreetingCardGetReceivedBriefReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::LAN_V5_GREETING_CARD_GET_RECEIVED_CARD_BRIEF_RSP,
                ef::LanV5GreetingCardGetReceivedCardBriefRsp {
                    greeting_id_list: req.greeting_id_list,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::LAN_V5_GREETING_CARD_GET_STAMP_VALUE_REQ => Some(vec![(
            ef::LAN_V5_GREETING_CARD_GET_STAMP_VALUE_RSP,
            ef::LanV5GreetingCardGetStampValueRsp { retcode: 0 }.encode_to_vec(),
        )]),

        ef::LAN_V6_CARD_LIKE_REQ => {
            let req = ef::LanV6CardLikeReq::decode(body).unwrap_or_default();
            if req.lan_v6_card_guid != 0 {
                state.lan_v6_liked_cards.insert(req.lan_v6_card_guid);
            }
            Some(vec![(
                ef::LAN_V6_SELECT_RSP,
                ef::LanV6SelectRsp {
                    lan_v6_card_guid: req.lan_v6_card_guid,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::LAN_V6_CARD_CREATE_REQ => {
            state.lan_v6_created_cards = state.lan_v6_created_cards.saturating_add(1);
            Some(vec![(ef::LAN_V6_RSP, ef::LanV6Rsp { retcode: 0 }.encode_to_vec())])
        }

        ef::IS_GCG_SERVER_SETTING_REQ => {
            let req = ef::IsGcgServerSettingReq::decode(body).unwrap_or_default();
            state.gcg_server_setting = req.is_gcg_server_setting;
            Some(vec![
                (
                    ef::GCG_SERVER_SETTING_UPDATE_NOTIFY,
                    ef::GcgServerSettingUpdateNotify {
                        is_gcg_server_setting: req.is_gcg_server_setting,
                    }
                    .encode_to_vec(),
                ),
                (
                    ef::GCG_SERVER_SETTING_UPDATE_RSP,
                    ef::GcgServerSettingUpdateRsp {
                        is_gcg_server_setting: req.is_gcg_server_setting,
                        retcode: 0,
                    }
                    .encode_to_vec(),
                ),
            ])
        }

        ef::GCG_CLEAR_REQ => {
            let req = ef::GcgClearReq::decode(body).unwrap_or_default();
            state.gcg_active_challenge = Some((req.level_id, req.config_id, req.level_type));
            Some(vec![(
                ef::GCG_START_CHALLENGE_RSP,
                ef::GcgStartChallengeRsp {
                    config_id: req.config_id,
                    level_id: req.level_id,
                    level_type: req.level_type,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::GCG_SCHEDULE_ID_REQ => {
            let req = ef::GcgScheduleIdReq::decode(body).unwrap_or_default();
            let (chars, cards) = astralia_protocol::canonical::profile_resources::loaded()
                .and_then(|r| r.gcg_decks.clone())
                .map(|g| (g.starter_characters, g.starter_cards))
                .unwrap_or_default();
            Some(vec![(
                ef::GCG_SCHEDULE_ID_RSP,
                ef::GcgScheduleIdRsp {
                    arena_character_card_info: (!chars.is_empty()).then(|| ef::ArenaCharacterCardInfo {
                        character_card_flag: true,
                        character_card_list: chars,
                        card_list: cards,
                        name: "Starter Deck".to_string(),
                    }),
                    schedule_id: req.schedule_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::GCG_EDIT_DECK_ID_REQ => {
            let req = ef::GcgEditDeckIdReq::decode(body).unwrap_or_default();
            state.gcg_current_deck_id = req.deck_id;
            Some(vec![
                (
                    ef::GCG_CURRENT_DECK_CHANGE_NOTIFY,
                    ef::GcgCurrentDeckChangeNotify { deck_id: req.deck_id }.encode_to_vec(),
                ),
                (
                    ef::DECK_REFRESH_GCG_ID_RSP,
                    ef::DeckRefreshGcgIdRsp {
                        deck_id: req.deck_id,
                        retcode: 0,
                    }
                    .encode_to_vec(),
                ),
            ])
        }

        ef::GCG_SHARE_CODE_PRE_CHECK_REQ => {
            let req = ef::GcgShareCodePreCheckReq::decode(body).unwrap_or_default();
            if !req.code.is_empty() && state.gcg_checked_share_codes.len() < 32 {
                state.gcg_checked_share_codes.push(req.code.clone());
            }
            Some(vec![(
                ef::GCG_SHARE_CODE_PRE_CHECK_RSP,
                ef::GcgShareCodePreCheckRsp {
                    retcode: 0,
                    code: req.code,
                }
                .encode_to_vec(),
            )])
        }

        ef::INSTRUMENTAL_ENSEMBLE_REQ => {
            let req = ef::InstrumentalEnsembleReq::decode(body).unwrap_or_default();
            state.instrumental_ensemble_type = req.instrumental_ensemble_type;
            Some(vec![
                (
                    ef::INSTRUMENTAL_ENSEMBLE_NOTIFY,
                    ef::InstrumentalEnsembleNotify {
                        bgm_id: 0,
                        instrumental_ensemble_type: req.instrumental_ensemble_type,
                    }
                    .encode_to_vec(),
                ),
                (
                    ef::INSTRUMENTAL_ENSEMBLE_RSP,
                    ef::InstrumentalEnsembleRsp {
                        retcode: 0,
                        instrumental_ensemble_type: req.instrumental_ensemble_type,
                    }
                    .encode_to_vec(),
                ),
            ])
        }

        ef::CODEX_QUEST_REQ => {
            let req = ef::CodexQuestReq::decode(body).unwrap_or_default();
            if req.parent_quest_id != 0 {
                if !state.focused_parent_quests.insert(req.parent_quest_id) {
                    state.focused_parent_quests.remove(&req.parent_quest_id);
                }
            }
            let focused_list: Vec<u32> = state.focused_parent_quests.iter().copied().collect();
            let is_focus_mode = !focused_list.is_empty();
            Some(vec![
                (
                    ef::QUEST_FOCUS_MODE_NOTIFY,
                    ef::QuestFocusModeNotify {
                        is_focus_mode,
                        focus_mode_id_list: focused_list.clone(),
                        focus_mode_id: req.parent_quest_id,
                        focused_parent_quest_id_list: focused_list,
                    }
                    .encode_to_vec(),
                ),
                (
                    ef::QUESTFOCUS_RSP,
                    ef::QuestfocusRsp {
                        retcode: 0,
                        parent_quest_id: req.parent_quest_id,
                        quest_id_list: Vec::new(),
                    }
                    .encode_to_vec(),
                ),
            ])
        }

        ef::TRIAL_REQ => {
            let req = ef::TrialReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::MIST_TRIAL_GET_CHALLENGE_MISSION_RSP,
                ef::MistTrialGetChallengeMissionRsp {
                    trial_id: req.trial_id,
                    retcode: 0,
                    mission_info_list: Vec::new(),
                }
                .encode_to_vec(),
            )])
        }

        ef::ACTIVITY_LEYLINE_QUIT_LLC_REQ => {
            let req = ef::ActivityLeylinecQuitLlcReq::decode(body).unwrap_or_default();
            let first = req.config_id_list.first().copied().unwrap_or(0);
            Some(vec![(
                ef::ACTIVITY_LEYLINE_QUIT_RSP,
                ef::ActivityLeylinecQuitRsp {
                    leylinec_entry_id: first,
                    leylinec_config_id: first,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::EFFIGY_V6_CHALLENGE_REQ => {
            let req = ef::EffigyV6ChallengeReq::decode(body).unwrap_or_default();
            state.effigy_v6_buff_flag = req.v6_challenge_flag;
            Some(vec![(
                ef::EFFIGY_V6_CHALLENGE_BUFF_SELECT_RSP,
                ef::EffigyV6ChallengeBuffSelectRsp {
                    retcode: 0,
                    v6_challenge_flag: req.v6_challenge_flag,
                }
                .encode_to_vec(),
            )])
        }

        ef::ACTIVITY_AQUARIUM_UPGRADE_REQ => {
            let req = ef::ActivityAquariumUpgradeReq::decode(body).unwrap_or_default();
            if req.aquarium_id != 0 {
                state.aquarium_unlocked_techs.insert(req.aquarium_id);
            }
            Some(vec![(
                ef::AQUARIUM_TECH_UNLOCKED_RSP,
                ef::AquariumTechUnlockedRsp {
                    aquarium_id: req.aquarium_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::AQUARIUM_REQ => {
            let req = ef::AquariumReq::decode(body).unwrap_or_default();
            if req.aquarium_diving_task_id != 0 {
                state.aquarium_finished_tasks.insert(req.aquarium_diving_task_id);
            }
            Some(vec![(
                ef::AQUARIUM_TASK_FINISHED_RSP,
                ef::AquariumTaskFinishedRsp {
                    retcode: 0,
                    aquarium_diving_task_id: req.aquarium_diving_task_id,
                }
                .encode_to_vec(),
            )])
        }

        ef::ACTIVITY_THEMEPARK_DEPLOY_REQ => {
            let req = ef::ActivityThemeparkDeployReq::decode(body).unwrap_or_default();
            if req.theme_id != 0 {
                state.deployed_themepark_employees.insert(req.theme_id);
            }
            Some(vec![(
                ef::THEME_PARK_SIM_DEPLOY_EMPLOYEE_RSP,
                ef::ThemeParkSimDeployEmployeeRsp {
                    theme_id: req.theme_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::AUTO_CHESS_EQUIP_REQ => {
            let req = ef::AutoChessEquipReq::decode(body).unwrap_or_default();
            if req.guid != 0 {
                state.auto_chess_equips.insert(req.guid, req.equip_guid);
            }
            Some(vec![(
                ef::AUTO_CHESS_IN_LEVEL_WEAR_EQUIP_RSP,
                ef::AutoChessInLevelWearEquipRsp {
                    retcode: 0,
                    equip_guid: req.equip_guid,
                    auto_chess_chess_id: (req.guid & 0xFFFF_FFFF) as u32,
                }
                .encode_to_vec(),
            )])
        }

        ef::UGC_DUNGEON_DEPLOY_REQ => {
            let req = ef::UgcDungeonDeployReq::decode(body).unwrap_or_default();
            if req.guid != 0 {
                state.saved_ugc_deployments.insert(req.guid);
            }
            Some(vec![(
                ef::SAVE_UGC_DUNGEON_DEPLOYMENT_RSP,
                ef::SaveUgcDungeonDeploymentRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::TPS_DEFENSE_SELECT_REQ => {
            let req = ef::TpsDefenseSelectReq::decode(body).unwrap_or_default();
            let profile = astralia_protocol::canonical::profile_resources::loaded();
            let content = profile.as_ref().and_then(|profile| profile.snezhnaya_content.as_ref());
            let retcode = match content {
                Some(content) if content.tps_defense_levels.contains(&req.level_id) => {
                    let unique: BTreeSet<_> = req.tps_defense_id_list.iter().copied().collect();
                    if unique.len() != req.tps_defense_id_list.len()
                        || unique.is_empty()
                        || !unique.iter().all(|id| content.tps_defense_traps.contains(id))
                    {
                        ef::RET_TPS_DEFENSE_TRAP_NOT_ALLOWED
                    } else {
                        if state.tps_defense_level_id != req.level_id {
                            state.tps_defense_grid.clear();
                        }
                        state.tps_defense_deck = req.tps_defense_id_list;
                        state.tps_defense_level_id = req.level_id;
                        0
                    }
                }
                _ => ef::RET_TPS_DEFENSE_LEVEL_NOT_FOUND,
            };
            Some(vec![
                (
                    ef::TPS_DEFENSE_DUNGEON_INFO_UPDATE_NOTIFY,
                    ef::TpsDefenseDungeonInfoUpdateNotify {
                        tps_defense_id_list: state.tps_defense_deck.clone(),
                    }
                    .encode_to_vec(),
                ),
                (
                    ef::TOWER_DEFENSE_ENTER_DUNGEON_RSP,
                    ef::TowerDefenseEnterDungeonRsp {
                        level_id: req.level_id,
                        is_restart: false,
                        retcode,
                        skill_id_list: state.tps_defense_deck.clone(),
                    }
                    .encode_to_vec(),
                ),
            ])
        }

        ef::TPS_DEFENSE_PLACE_REQ => {
            let req = ef::TpsDefensePlaceReq::decode(body).unwrap_or_default();
            let retcode = if state.tps_defense_level_id == 0 {
                ef::RET_TPS_DEFENSE_NOT_IN_DUNGEON
            } else if !state.tps_defense_deck.contains(&req.defense_id) {
                ef::RET_TPS_DEFENSE_TRAP_NOT_ALLOWED
            } else {
                match state.tps_defense_grid.entry(req.grid_index) {
                    std::collections::btree_map::Entry::Vacant(grid) => {
                        grid.insert(req.defense_id);
                        0
                    }
                    std::collections::btree_map::Entry::Occupied(_) => ef::RET_TPS_DEFENSE_GRID_OCCUPIED,
                }
            };
            Some(vec![
                (
                    ef::TPS_DEFENSE_DUNGEON_INFO_UPDATE_NOTIFY,
                    ef::TpsDefenseDungeonInfoUpdateNotify {
                        tps_defense_id_list: state.tps_defense_deck.clone(),
                    }
                    .encode_to_vec(),
                ),
                (
                    ef::TOWER_DEFENSE_OPERATION_RSP,
                    ef::TowerDefenseOperationRsp {
                        retcode,
                        ..Default::default()
                    }
                    .encode_to_vec(),
                ),
            ])
        }

        ef::TPS_DEFENSE_BUILD_REQ => {
            let retcode = match ef::TpsDefenseBuildReq::decode(body) {
                Err(_) => ef::RET_TPS_DEFENSE_PARAM_INVALID,
                Ok(_) if state.tps_defense_level_id == 0 => ef::RET_TPS_DEFENSE_NOT_IN_DUNGEON,
                Ok(req) if state.tps_defense_grid.remove(&req.grid_index).is_some() => 0,
                Ok(_) => ef::RET_TPS_DEFENSE_GRID_EMPTY,
            };
            Some(vec![
                (
                    ef::TPS_DEFENSE_DUNGEON_INFO_UPDATE_NOTIFY,
                    ef::TpsDefenseDungeonInfoUpdateNotify {
                        tps_defense_id_list: state.tps_defense_deck.clone(),
                    }
                    .encode_to_vec(),
                ),
                (
                    ef::TOWER_DEFENSE_OPERATION_RSP,
                    ef::TowerDefenseOperationRsp {
                        retcode,
                        ..Default::default()
                    }
                    .encode_to_vec(),
                ),
            ])
        }

        ef::TPS_LEVEL_ID_REQ => {
            let req = ef::TpsLevelIdReq::decode(body).unwrap_or_default();
            let valid = astralia_protocol::resource::snezhnaya_content::challenge(req.level_id).is_some();
            if valid {
                state.tps_mercenaries_level_id = req.level_id;
                state.tps_mercenaries_team_guids.clone_from(&req.tps_guid_list);
            }
            Some(vec![(
                ef::TPS_RSP,
                ef::TpsRsp {
                    level_id: req.level_id,
                    tps_guid_list: req.tps_guid_list,
                    retcode: i32::from(!valid),
                }
                .encode_to_vec(),
            )])
        }

        ef::MERCENARIES_RANK_REQ => {
            let req = ef::MercenariesRankReq::decode(body).unwrap_or_default();
            state.tps_mercenaries_rank_id = req.rank_id;
            let levels = astralia_protocol::canonical::profile_resources::loaded()
                .and_then(|r| r.snezhnaya_content.as_ref().map(|s| s.mercenaries.clone()))
                .unwrap_or_default();
            Some(vec![(
                ef::TPS_MERCENARIES_INFO_UPDATE_NOTIFY,
                ef::TpsMercenariesInfoUpdateNotify {
                    tps_mercenaries_info: Some(ef::TpsMercenariesInfo::open_levels(levels)),
                }
                .encode_to_vec(),
            )])
        }

        ef::ACTOR_TPS_MOVE_REQ | ef::ACTOR_TPS_MOVE_AIMING_STANCE_REQ => Some(Vec::new()),

        ef::COVER_POINT_TELEPORT_REQ => {
            state.tps_cover_teleports = state.tps_cover_teleports.saturating_add(1);
            Some(Vec::new())
        }

        ef::SHOOTING_LEVEL_ID_REQ => {
            let req = ef::ShootingLevelIdReq::decode(body).unwrap_or_default();
            state.shooting_active_level = (req.level_id, req.shooting_config_id);
            Some(vec![(
                ef::SHOOTING_RSP,
                ef::ShootingRsp {
                    retcode: 0,
                    ..Default::default()
                }
                .encode_to_vec(),
            )])
        }
        ef::SHOOTING_SETTLE_REQ => {
            let req = ef::ShootingSettleReq::decode(body).unwrap_or_default();
            state.shooting_records.insert(req.level_id, req.shooting_config_id);
            Some(vec![(
                ef::SHOOTING_BRIEF_RSP,
                ef::ShootingBriefRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::ROLE_COMBAT_SELECT_TEAM_REQ => {
            let req = ef::RoleCombatSelectTeamReq::decode(body).unwrap_or_default();
            state.role_combat_team = req.combat_team_id_list;
            Some(vec![(
                ef::ROLE_COMBAT_TEAM_SELECT_RSP,
                ef::RoleCombatTeamSelectRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::ROLE_COMBAT_INDEX_REQ => {
            let req = ef::RoleCombatIndexReq::decode(body).unwrap_or_default();
            state.role_combat_cards.push((req.combat_index_id, req.index));
            Some(vec![(
                ef::ROLE_COMBAT_OPTION_RSP,
                ef::RoleCombatOptionRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::ROLE_COMBAT_SELECT_TAROT_REQ => {
            let req = ef::RoleCombatSelectTarotReq::decode(body).unwrap_or_default();
            state.role_combat_tarot_id = req.combat_tarot_id;
            Some(vec![(
                ef::ROLE_COMBAT_SET_TAROT_WISH_RSP,
                ef::RoleCombatSetTarotWishRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::ROLE_COMBAT_EXCHANGE_TAROT_REQ => {
            let req = ef::RoleCombatExchangeTarotReq::decode(body).unwrap_or_default();
            state.role_combat_tarot_exchanges.insert(req.exchange_id);
            Some(vec![(
                ef::ROLE_COMBAT_TAROT_EXCHANGE_INVITE_REPLY_RSP,
                ef::RoleCombatTarotExchangeInviteReplyRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::ROLE_COMBAT_TAROT_CODEX_REQ => Some(vec![(
            ef::ROLE_COMBAT_GET_TAROT_EXCHANGE_RECORD_RSP,
            ef::RoleCombatGetTarotExchangeRecordRsp { retcode: 0 }.encode_to_vec(),
        )]),
        ef::ROLE_COMBAT_RESTART_STAGE_REQ => Some(vec![(
            ef::ROLE_COMBAT_RESET_RSP,
            ef::RoleCombatResetRsp {
                retcode: 0,
                role_combat_id_list: state.role_combat_team.clone(),
                difficulty_id: 1,
                role_combat_id: 1,
            }
            .encode_to_vec(),
        )]),

        ef::TOWER_CHALLENGE_REQ => {
            state.tower_active_level = state.tower_active_level.max(1);
            Some(vec![(
                ef::TOWER_CHALLENGE_START_FLOOR_UPDATE_RSP,
                ef::TowerChallengeStartFloorUpdateRsp {
                    level_id: state.tower_active_level,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::TOWER_CHALLENGE_REMAKE_REQ => Some(vec![(
            ef::TOWER_FINISH_LEVEL_SETTLE_RSP,
            ef::TowerFinishLevelSettleRsp {
                retcode: 0,
                level_settle_id_list: state.tower_settled_levels.clone(),
            }
            .encode_to_vec(),
        )]),
        ef::TOWER_EXIT_REQ => {
            let req = ef::TowerExitReq::decode(body).unwrap_or_default();
            if !req.is_restart_floor {
                state.tower_active_level = 0;
            }
            Some(vec![(
                ef::TOWER_RESET_RSP,
                ef::TowerResetRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::LEY_LINE_CHALLENGE_QUIT_REQ => Some(vec![(
            ef::LEY_LINE_CHALLENGE_RSP,
            ef::LeyLineChallengeRsp { retcode: 0 }.encode_to_vec(),
        )]),

        ef::GCG_SHARE_CODE_REQ => {
            let req = ef::GcgShareCodeReq::decode(body).unwrap_or_default();
            state.gcg_share_code = req.code.clone();
            Some(vec![(
                ef::GCG_SHARE_CODE_RSP,
                ef::GcgShareCodeRsp {
                    retcode: 0,
                    code: req.code,
                }
                .encode_to_vec(),
            )])
        }

        ef::GCG_START_REQ => {
            let req = ef::GcgStartReq::decode(body).unwrap_or_default();
            state.gcg_current_deck_id = req.deck_id;
            state.gcg_active_challenge = Some((req.schedule_id, req.deck_id, 1));
            Some(vec![(
                ef::GCG_START_CHALLENGE_RSP,
                ef::GcgStartChallengeRsp {
                    config_id: req.schedule_id,
                    level_id: req.deck_id,
                    level_type: 1,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::GCG_ARENA_REQ => {
            state.gcg_arena_started = true;
            Some(vec![(
                ef::GCG_ARENA_CHALLENGE_START_RSP,
                ef::GcgArenaChallengeStartRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::GCG_SETTLE_REQ => {
            state.gcg_active_challenge = None;
            Some(vec![(
                ef::GCG_SETTLE_RSP,
                ef::GcgSettleRsp {
                    close_time: 0,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::WATCH_PERMIT_REQ => {
            let req = ef::WatchPermitReq::decode(body).unwrap_or_default();
            state.gcg_watch_permit = (req.gcg_flag, req.gcg_state_flag);
            Some(vec![(
                ef::WATCH_PERMIT_RSP,
                ef::WatchPermitRsp {
                    retcode: 0,
                    gcg_state_flag: req.gcg_state_flag,
                    gcg_flag: req.gcg_flag,
                }
                .encode_to_vec(),
            )])
        }

        ef::HOME_SCENE_LOADED_REQ | ef::HOMEWORLD_DIRTY_REQ => {
            state.home_scene_loaded = true;
            Some(vec![(
                ef::HOMEWORLD_CHANGE_RSP,
                ef::HomeworldChangeRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::CAMERA_SCENE_REQ => {
            let req = ef::CameraSceneReq::decode(body).unwrap_or_default();
            state.camera_scene_active = req.camera_scene_flag;
            Some(Vec::new())
        }
        ef::PHOTO_SETTLE_REQ => {
            let req = ef::PhotoSettleReq::decode(body).unwrap_or_default();
            if req.is_success {
                state.photo_success_count = state.photo_success_count.saturating_add(1);
            }
            Some(vec![(
                ef::EXPLOREPHOTO_RSP,
                ef::ExplorephotoRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::INTEE_VEHICLESUMMON_UNLOCK_REQ => {
            let req = ef::InteeVehiclesummonUnlockReq::decode(body).unwrap_or_default();
            if req.point_id > 0 {
                state.unlocked_vehicle_points.insert((req.scene_id, req.point_id));
            }
            Some(Vec::new())
        }

        ef::CHEST_INTERACT_REQ => {
            let req = ef::ChestInteractReq::decode(body).unwrap_or_default();
            if req.guid != 0 {
                state.opened_chests.insert(req.guid);
            }
            Some(vec![(
                ef::APPLY_OPEN_CHEST_REWARD_FROM_SUCCESSFUL_RSP,
                ef::ApplyOpenChestRewardFromSuccessfulRsp { retcode: 0 }.encode_to_vec(),
            )])
        }
        ef::GADGET_CREATE_REQ => Some(Vec::new()),

        ef::TO_THE_MOON_ADD_OBSTACLE_REQ => {
            let req = ef::ToTheMoonAddObstacleReq::decode(body).unwrap_or_default();
            state.tothemoon_obstacles.insert(req.query_id);
            Some(Vec::new())
        }
        ef::TO_THE_MOON_REMOVE_OBSTACLE_REQ => {
            let req = ef::ToTheMoonRemoveObstacleReq::decode(body).unwrap_or_default();
            state.tothemoon_obstacles.remove(&req.handle);
            Some(Vec::new())
        }

        ef::BEYOND_AVATAR_CREATE_REQ => {
            let req = ef::BeyondAvatarCreateReq::decode(body).unwrap_or_default();
            state.beyond_created_traders.insert(req.trader_id);
            Some(vec![(
                ef::BEYOND_CREATE_AVATAR_COMMON_CHECK_RSP,
                ef::BeyondCreateAvatarCommonCheckRsp {
                    trader_id: req.trader_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::COSTUME_SELECT_REQ => {
            let req = ef::CostumeSelectReq::decode(body).unwrap_or_default();
            state
                .beyond_avatar_costumes
                .insert(req.avatar_guid, (req.costume_id, req.costume_config_id));
            Some(vec![(
                ef::BEYOND_CHANGE_RSP,
                ef::BeyondChangeRsp {
                    guid: req.avatar_guid,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }

        ef::BEYOND_HALL_DEPLOY_REQ => {
            state.beyond_hall_deployed = true;
            Some(vec![(
                ef::BEYOND_HALL_DEPLOY_NOTIFY,
                ef::BeyondHallDeployNotify {
                    scene_id: astralia_world::settings::current().spawn.scene,
                    is_open: true,
                }
                .encode_to_vec(),
            )])
        }
        ef::BEYOND_BGM_ID_REQ => {
            let req = ef::BeyondBgmIdReq::decode(body).unwrap_or_default();
            state.home_hall_bgm = req.bgm_id;
            Some(vec![(
                ef::BEYOND_HALL_CHANGE_BGM_ALT_RSP,
                ef::BeyondHallChangeBgmAltRsp {
                    retcode: 0,
                    bgm_id: req.bgm_id,
                }
                .encode_to_vec(),
            )])
        }
        ef::BEYOND_PROFILE_SELECT_REQ => {
            let req = ef::BeyondProfileSelectReq::decode(body).unwrap_or_default();
            state.beyond_profile_selection = (
                req.beyond_entry_id,
                req.beyond_config_id,
                req.beyond_title,
                req.beyond_name,
            );
            Some(vec![(
                ef::BEYOND_SYNC_RSP,
                ef::BeyondSyncRsp { retcode: 0 }.encode_to_vec(),
            )])
        }

        ef::BEYOND_SHOP_SELL_UGC_INVENTORY_REQ => {
            let req = ef::BeyondShopSellUgcInventoryReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::BEYOND_SHOP_SELL_UGC_INVENTORY_RSP,
                ef::BeyondShopSellUgcInventoryRsp {
                    shop_num: req.shop_num,
                    shop_id: req.shop_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }
        ef::UGC_BUFF_REQ => {
            let req = ef::UgcBuffReq::decode(body).unwrap_or_default();
            state.ugc_active_buffs = req.buff_id_list.clone();
            Some(vec![(
                ef::UGC_BUFF_RSP,
                ef::UgcBuffRsp {
                    retcode: 0,
                    buff_id_list: req.buff_id_list,
                }
                .encode_to_vec(),
            )])
        }
        ef::DOWNLOAD_BEYOND_CHECK_REQ => {
            let req = ef::DownloadBeyondCheckReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::DOWNLOAD_BEYOND_CHECK_RSP,
                ef::DownloadBeyondCheckRsp {
                    retcode: 0,
                    dungeon_guid: req.dungeon_guid,
                    timestamp: req.timestamp,
                    is_interrupt: req.is_interrupt,
                }
                .encode_to_vec(),
            )])
        }

        ef::LEADERBOARD_UPGRADE_REQ => {
            let req = ef::LeaderboardUpgradeReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::LEADERBOARD_UPGRADE_RSP,
                ef::LeaderboardUpgradeRsp {
                    retcode: 0,
                    dungeon_guid: req.dungeon_guid,
                }
                .encode_to_vec(),
            )])
        }
        ef::LEVEL_EXHIBITION_REQ => {
            let req = ef::LevelExhibitionReq::decode(body).unwrap_or_default();
            state.ugc_exhibition_guids = req.guid_list.clone();
            Some(vec![(
                ef::LEVEL_EXHIBITION_RSP,
                ef::LevelExhibitionRsp {
                    player_uid: 0,
                    retcode: 0,
                    guid_list: req.guid_list,
                }
                .encode_to_vec(),
            )])
        }
        ef::LIBRARY_PLAYUPDATES_COLLECT_REQ => {
            let req = ef::LibraryPlayupdatesCollectReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::LIBRARY_PLAYUPDATES_COLLECT_RSP,
                ef::LibraryPlayupdatesCollectRsp {
                    player_uid: req.player_uid,
                    retcode: 0,
                    dungeon_guid: req.dungeon_guid,
                    config_id: req.config_id,
                    ..Default::default()
                }
                .encode_to_vec(),
            )])
        }

        ef::CHAR_MASTER_KEY_ID_REQ => {
            let req = ef::CharMasterKeyIdReq::decode(body).unwrap_or_default();
            if req.key_id != 0 {
                state.char_master_unlocked_keys.insert(req.key_id);
            }
            Some(vec![(
                ef::CHAR_MASTER_SYNC_RSP,
                ef::CharMasterSyncRsp { retcode: 0 }.encode_to_vec(),
            )])
        }
        ef::CHAR_MASTER_SHOW_BANNER_NOTIFY => Some(Vec::new()),

        ef::MUSIC_V3_SHARE_REQ => Some(vec![(
            ef::MUSIC_GAME_UGC_UPDATE_CLIENT_SETTING_RSP,
            ef::MusicGameUgcUpdateClientSettingRsp {
                retcode: 0,
                ugc_type: 1,
            }
            .encode_to_vec(),
        )]),
        ef::WEAR_HEADPHONES_NOTIFY => {
            state.wearing_headphones = !state.wearing_headphones;
            Some(vec![(
                ef::WEAR_HEADPHONES_NOTIFY,
                ef::WearHeadphonesNotify {}.encode_to_vec(),
            )])
        }

        ef::MATCH_CONFIRM_REQ => Some(vec![(
            ef::MATCH_CONFIRM_RSP,
            ef::MatchConfirmRsp { retcode: 0 }.encode_to_vec(),
        )]),
        ef::INVITATION_SEARCH_REQ => {
            let req = ef::InvitationSearchReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::INVITATION_SEARCH_RSP,
                ef::InvitationSearchRsp {
                    retcode: 0,
                    guid: req.guid,
                }
                .encode_to_vec(),
            )])
        }
        ef::ROOM_TEAM_ENTER_IS_AGREE_REQ => {
            let req = ef::RoomTeamEnterIsAgreeReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::ROOM_TEAM_ENTER_IS_AGREE_RSP,
                ef::RoomTeamEnterIsAgreeRsp {
                    retcode: 0,
                    guid: req.guid,
                }
                .encode_to_vec(),
            )])
        }
        ef::TEAM_FEEDBACK_INVITE_REQ => {
            let req = ef::TeamFeedbackInviteReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::TEAM_FEEDBACK_INVITE_RSP,
                ef::TeamFeedbackInviteRsp {
                    bgm_id: req.bgm_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }
        ef::CHAT_CHANNEL_SHIELD_NOTIFY => {
            let req = ef::ChatChannelShieldNotify::decode(body).unwrap_or_default();
            if req.is_shield {
                state.shielded_chat_channels.insert(req.channel_id);
            } else {
                state.shielded_chat_channels.remove(&req.channel_id);
            }
            Some(Vec::new())
        }

        ef::AQUARIUM_SELL_TRIGGER_REQ => {
            let req = ef::AquariumSellTriggerReq::decode(body).unwrap_or_default();
            let is_add = if req.item_id > 0 {
                state.aquarium_decos.insert(req.pos_id, req.item_id);
                true
            } else {
                state.aquarium_decos.remove(&req.pos_id);
                false
            };
            Some(vec![(
                ef::AQUARIUM_SELL_EDITOR_DECO_UPDATE_RSP,
                ef::AquariumSellEditorDecoUpdateRsp {
                    pos_id: req.pos_id,
                    retcode: 0,
                    is_add,
                    item_id: req.item_id,
                }
                .encode_to_vec(),
            )])
        }
        ef::AUTO_CHESS_BUY_REQ => {
            let req = ef::AutoChessBuyReq::decode(body).unwrap_or_default();
            state.auto_chess_bought_items.push(req.param);
            Some(vec![(
                ef::AUTO_CHESS_EQUIP_SHOP_BUY_RSP,
                ef::AutoChessEquipShopBuyRsp { retcode: 0 }.encode_to_vec(),
            )])
        }
        ef::AUTO_CHESS_SELL_REQ => {
            let req = ef::AutoChessSellReq::decode(body).unwrap_or_default();
            state.auto_chess_sold_guids.insert(req.equip_guid);
            Some(vec![(
                ef::AUTO_CHESS_EQUIP_SHOP_SELL_RSP,
                ef::AutoChessEquipShopSellRsp {
                    retcode: 0,
                    equip_guid: req.equip_guid,
                }
                .encode_to_vec(),
            )])
        }
        ef::PUZZLE_FIGHTER_CHANGE_REQ => {
            let req = ef::PuzzleFighterChangeReq::decode(body).unwrap_or_default();
            Some(vec![(
                ef::PUZZLE_FIGHTER_CHANGE_RSP,
                ef::PuzzleFighterChangeRsp {
                    puzzle_config_id: req.puzzle_config_id,
                    retcode: 0,
                }
                .encode_to_vec(),
            )])
        }
        ef::BALL_SNAPSHOT_SYNC_REQ => Some(vec![(
            ef::BALL_SNAPSHOT_SYNC_RSP,
            ef::BallSnapshotSyncRsp { retcode: 0 }.encode_to_vec(),
        )]),
        ef::DIVERSITY_BATTLE_CHOOSE_REQ => {
            let req = ef::DiversityBattleChooseReq::decode(body).unwrap_or_default();
            state.diversity_battle_choice = (req.schedule_id, req.level_id, req.play_type);
            Some(vec![(
                ef::DIVERSITY_BATTLE_CHOOSE_RSP,
                ef::DiversityBattleChooseRsp {
                    retcode: 0,
                    ugc_type: req.play_type as i32,
                }
                .encode_to_vec(),
            )])
        }
        ef::PREFS_APPLY_REQ => {
            state.prefs_applied = true;
            Some(vec![(
                ef::PREFS_APPLY_RSP,
                ef::PrefsApplyRsp::default().encode_to_vec(),
            )])
        }

        _ => None,
    }
}
