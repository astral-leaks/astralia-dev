use astralia_world::settings::current as runtime_rules;

use std::collections::BTreeMap;

use astralia_protocol::canonical::{
    self as cn, basic_features as bf, beyond_hall as bh, extended_features as ef,
    profile_resources::{self, BeyondHallEntry, BeyondHallResources, BeyondProtocolConstants},
};
use prost::Message;

pub const OPEN_LOBBY_GUID: u64 = 0x4259_4448_0000_0001;

const PUBLIC_HALL_MAX_PLAYERS: u32 = 16;
const PRIVATE_HALL_MAX_PLAYERS: u32 = 8;
const FAR_FUTURE_END_TIME: u32 = 2_082_758_400;

#[derive(Clone, Debug)]
pub struct PendingHallTransfer {
    pub scene_id: u32,
    pub pos: [f32; 3],
    pub rot: [f32; 3],
    pub enter_type: u32,
    pub is_entering_hall: bool,
    pub reason: bh::HallTransferReason,
}

#[derive(Clone, Debug)]
pub struct BeyondHallInstance {
    pub hall_guid: u64,
    pub hall_config_id: u32,
    template_id: u32,
    pub is_public: bool,
    pub main_scene_id: u32,
    pub edit_scene_id: u32,
    pub born_pos: [f32; 3],
    pub born_rot: [f32; 3],
    pub owner_uid: u32,
    pub owner_nickname: String,
    pub hall_desc: String,
    pub cover_url: String,
    pub auth_mode: i32,
    pub passcode: u64,
    pub bgm_id: u32,
    pub tags: Vec<u32>,
    pub max_players: u32,
    pub member_uids: Vec<u32>,
    pub admin_uids: Vec<u32>,
    pub archive_index: u32,
    pub end_time: u32,
    pub is_open: bool,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct SavedHall {
    #[prost(uint64, tag = "1")]
    guid: u64,
    #[prost(uint32, tag = "2")]
    template: u32,
    #[prost(uint32, tag = "3")]
    owner: u32,
    #[prost(string, tag = "4")]
    nickname: String,
    #[prost(string, tag = "5")]
    description: String,
    #[prost(int32, tag = "6")]
    auth_mode: i32,
    #[prost(uint64, tag = "7")]
    passcode: u64,
    #[prost(uint32, tag = "8")]
    bgm: u32,
    #[prost(uint32, repeated, tag = "9")]
    tags: Vec<u32>,
    #[prost(uint32, tag = "10")]
    archive: u32,
    #[prost(uint32, repeated, tag = "11")]
    admins: Vec<u32>,
    #[prost(bool, tag = "12")]
    is_open: bool,
}

#[derive(Clone, Debug)]
pub struct HallChessPiece {
    pub entity_id: u32,
    pub gadget_id: u32,
    pub camp: u8,
    pub col: i32,
    pub row: i32,
    pub alive: bool,
}

#[derive(Clone, Debug, Default)]
pub struct HallChessBoard {
    pub origin: [f32; 3],
    pub pieces: Vec<HallChessPiece>,
    pub red_sign_entity: u32,
    pub blue_sign_entity: u32,
    pub win_fx_entity: u32,
    pub spawned: bool,
}

impl HallChessBoard {
    const CELL_SIZE: f32 = 2.0;
    const ROWS: i32 = 4;

    pub fn is_chess_entity(&self, entity_id: u32) -> bool {
        self.spawned
            && (entity_id == self.red_sign_entity
                || entity_id == self.blue_sign_entity
                || entity_id == self.win_fx_entity
                || self.pieces.iter().any(|p| p.entity_id == entity_id))
    }

    pub fn cell_pos(&self, col: i32, row: i32) -> cn::SceneVector {
        cn::SceneVector {
            axis_a: self.origin[0] + (col as f32) * Self::CELL_SIZE,
            axis_b: self.origin[1],
            axis_c: self.origin[2] + (row as f32) * Self::CELL_SIZE,
        }
    }

    pub fn init_around(&mut self, center_pos: [f32; 3]) -> (Vec<cn::EntityAppearProbe>, Vec<(u16, Vec<u8>)>) {
        let mut extra = self.despawn_packets();
        self.origin = [center_pos[0] - 5.0, center_pos[1], center_pos[2] - 3.0];
        self.red_sign_entity = cn::entity_id(4, 0x0060_0011);
        self.blue_sign_entity = cn::entity_id(4, 0x0060_0012);
        self.win_fx_entity = cn::entity_id(4, 0x0060_0013);
        self.pieces.clear();
        for i in 0..6u32 {
            self.pieces.push(HallChessPiece {
                entity_id: cn::entity_id(4, 0x0060_0001 + i),
                gadget_id: runtime_rules().piece_base + i,
                camp: 1,
                col: i as i32,
                row: 0,
                alive: true,
            });
        }
        for i in 0..6u32 {
            self.pieces.push(HallChessPiece {
                entity_id: cn::entity_id(4, 0x0060_0007 + i),
                gadget_id: runtime_rules().piece_base + 6 + i,
                camp: 2,
                col: i as i32,
                row: Self::ROWS - 1,
                alive: true,
            });
        }
        self.spawned = true;
        let (appears, sgvs) = self.spawn_all_packets();
        extra.extend(sgvs);
        (appears, extra)
    }

    pub fn despawn_packets(&mut self) -> Vec<(u16, Vec<u8>)> {
        if !self.spawned {
            return Vec::new();
        }
        let mut ids: Vec<u32> = self.pieces.iter().map(|p| p.entity_id).collect();
        ids.push(self.red_sign_entity);
        ids.push(self.blue_sign_entity);
        ids.push(self.win_fx_entity);
        self.spawned = false;
        vec![(
            cn::ENTITY_DISAPPEAR_NOTIFY,
            cn::EntityDisappear {
                vision: 1,
                param: 0,
                entities: ids,
            }
            .encode_to_vec(),
        )]
    }

    fn sgv_hash(name: &str) -> u32 {
        let mut h: u32 = 0;
        for b in name.bytes() {
            h = (b as u32).wrapping_add(131u32.wrapping_mul(h));
        }
        h
    }

    fn piece_entity(&self, p: &HallChessPiece) -> cn::SceneEntityProbe {
        let rot = cn::SceneVector {
            axis_a: 0.0,
            axis_b: if p.camp == 1 { 0.0 } else { 180.0 },
            axis_c: 0.0,
        };
        cn::world::scene_gadget_entity(
            p.entity_id,
            p.gadget_id,
            0,
            0,
            0,
            0,
            0,
            0,
            self.cell_pos(p.col, p.row),
            rot,
        )
    }

    fn spawn_all_packets(&self) -> (Vec<cn::EntityAppearProbe>, Vec<(u16, Vec<u8>)>) {
        let mut entities = Vec::with_capacity(self.pieces.len() + 3);
        for p in &self.pieces {
            if p.alive {
                entities.push(self.piece_entity(p));
            }
        }
        entities.push(cn::world::scene_gadget_entity(
            self.red_sign_entity,
            runtime_rules().red_sign,
            0,
            0,
            0,
            0,
            0,
            0,
            cn::SceneVector {
                axis_a: self.origin[0] - 2.5,
                axis_b: self.origin[1],
                axis_c: self.origin[2] - 1.5,
            },
            cn::SceneVector {
                axis_a: 0.0,
                axis_b: 90.0,
                axis_c: 0.0,
            },
        ));
        entities.push(cn::world::scene_gadget_entity(
            self.blue_sign_entity,
            runtime_rules().blue_sign,
            0,
            0,
            0,
            0,
            0,
            0,
            cn::SceneVector {
                axis_a: self.origin[0] - 2.5,
                axis_b: self.origin[1],
                axis_c: self.origin[2] + (Self::ROWS as f32) * Self::CELL_SIZE + 0.5,
            },
            cn::SceneVector {
                axis_a: 0.0,
                axis_b: 90.0,
                axis_c: 0.0,
            },
        ));
        entities.push(cn::world::scene_gadget_entity(
            self.win_fx_entity,
            runtime_rules().victory_fx,
            0,
            0,
            0,
            0,
            0,
            0,
            cn::SceneVector {
                axis_a: self.origin[0] + 5.0,
                axis_b: self.origin[1],
                axis_c: self.origin[2] + 3.0,
            },
            cn::SceneVector {
                axis_a: 0.0,
                axis_b: 0.0,
                axis_c: 0.0,
            },
        ));

        let appears = vec![cn::EntityAppearProbe {
            vision: 1,
            param: 0,
            entities,
        }];
        let mut out = Vec::new();
        for p in &self.pieces {
            if p.alive {
                out.push((
                    cn::native_abilities::SERVER_GLOBAL,
                    cn::native_abilities::server_update_global(
                        p.entity_id,
                        Self::sgv_hash("SGV_Myqp_Chess_PieceCamp"),
                        f32::from(p.camp),
                    )
                    .encode_to_vec(),
                ));
            }
        }
        (appears, out)
    }

    pub fn handle_interact(
        &mut self,
        entity_id: u32,
    ) -> Option<(Vec<cn::EntityAppearProbe>, Vec<(u16, Vec<u8>)>)> {
        if !self.spawned {
            return None;
        }
        if entity_id == self.red_sign_entity || entity_id == self.blue_sign_entity {
            let center = [self.origin[0] + 5.0, self.origin[1], self.origin[2] + 3.0];
            return Some(self.init_around(center));
        }
        let idx = self.pieces.iter().position(|p| p.entity_id == entity_id && p.alive)?;
        let camp = self.pieces[idx].camp;
        let col = self.pieces[idx].col;
        let step = if camp == 1 { 1 } else { -1 };
        let next_row = (self.pieces[idx].row + step).rem_euclid(Self::ROWS);

        let mut despawn_ids = vec![entity_id];
        for other in &mut self.pieces {
            if other.alive && other.entity_id != entity_id && other.col == col && other.row == next_row {
                if other.camp != camp {
                    other.alive = false;
                    despawn_ids.push(other.entity_id);
                } else {
                    let alt_row = (next_row + step).rem_euclid(Self::ROWS);
                    self.pieces[idx].row = alt_row;
                    let moved = self.piece_entity(&self.pieces[idx]);
                    return Some((
                        vec![cn::EntityAppearProbe {
                            vision: 1,
                            param: 0,
                            entities: vec![moved],
                        }],
                        vec![(
                            cn::ENTITY_DISAPPEAR_NOTIFY,
                            cn::EntityDisappear {
                                vision: 1,
                                param: 0,
                                entities: vec![entity_id],
                            }
                            .encode_to_vec(),
                        )],
                    ));
                }
            }
        }
        self.pieces[idx].row = next_row;
        let moved = self.piece_entity(&self.pieces[idx]);
        let appears = vec![cn::EntityAppearProbe {
            vision: 1,
            param: 0,
            entities: vec![moved],
        }];
        let mut out = vec![
            (
                cn::ENTITY_DISAPPEAR_NOTIFY,
                cn::EntityDisappear {
                    vision: 1,
                    param: 0,
                    entities: despawn_ids,
                }
                .encode_to_vec(),
            ),
            (
                cn::native_abilities::SERVER_GLOBAL,
                cn::native_abilities::server_update_global(
                    entity_id,
                    Self::sgv_hash("SGV_Myqp_Chess_PieceCamp"),
                    f32::from(camp),
                )
                .encode_to_vec(),
            ),
        ];

        let enemy_alive = self.pieces.iter().any(|p| p.alive && p.camp != camp);
        if !enemy_alive {
            out.push((
                cn::native_abilities::SERVER_GLOBAL,
                cn::native_abilities::server_update_global(
                    self.win_fx_entity,
                    Self::sgv_hash("SGV_Myqp_Chess_WinResult"),
                    f32::from(camp),
                )
                .encode_to_vec(),
            ));
            out.push((
                cn::world::GADGET_STATE_NOTIFY,
                cn::world::GadgetStateNotify {
                    entity: self.win_fx_entity,
                    state: 201,
                    is_enable_interact: false,
                }
                .encode_to_vec(),
            ));
        }
        Some((appears, out))
    }
}

#[derive(Clone, Debug)]
struct HallEditSession {
    slot: u32,
    scene_id: u32,
    archive: bh::HallArchiveData,
    previous_hall_guid: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct BeyondHallState {
    pub(crate) stranger_chat_setting: Option<bf::StrangerChatSetting>,
    pub halls: BTreeMap<u64, BeyondHallInstance>,
    pub active_hall_guid: Option<u64>,
    pub in_edit_mode: bool,
    editing_archive: Option<HallEditSession>,
    pub return_point: Option<(u32, [f32; 3], [f32; 3])>,
    pub pending_transfer: Option<PendingHallTransfer>,
    pub(crate) recovering_from_fall: bool,
    pub(crate) wardrobe_sync_pending: bool,
    pub chess: HallChessBoard,
    pub archives: BTreeMap<u32, bh::HallArchiveData>,
    pub(crate) archives_initialized: bool,
    pub archive_covers: BTreeMap<u32, String>,
    pub room_cards: u32,
    pub profile_tags: Vec<bh::BeyondProfileTag>,
    pub beyond_player_level: u32,
    pub is_enter_edit_mode: bool,
    pub hall_avatar_guid: u64,
    pub next_hall_seq: u64,
    unresolved_saved_halls: Vec<SavedHall>,
    pub initialized: bool,
}

impl Default for BeyondHallState {
    fn default() -> Self {
        Self {
            stranger_chat_setting: None,
            halls: BTreeMap::new(),
            active_hall_guid: None,
            in_edit_mode: false,
            editing_archive: None,
            return_point: None,
            pending_transfer: None,
            recovering_from_fall: false,
            wardrobe_sync_pending: false,
            chess: HallChessBoard::default(),
            archives: BTreeMap::new(),
            archives_initialized: false,
            archive_covers: BTreeMap::new(),
            room_cards: 99,
            profile_tags: Vec::new(),
            beyond_player_level: 60,
            is_enter_edit_mode: false,
            hall_avatar_guid: 0,
            next_hall_seq: 1,
            unresolved_saved_halls: Vec::new(),
            initialized: false,
        }
    }
}

fn with_hall_resources<T>(f: impl FnOnce(&BeyondHallResources) -> T) -> Option<T> {
    let loaded = profile_resources::loaded()?;
    loaded.beyond_hall.as_ref().map(f)
}

pub(crate) fn hall_editor_items(player_uid: u32) -> Vec<cn::StoreItem> {
    with_hall_resources(|hall| {
        let item = |item_id| cn::StoreItem {
            item_id,
            guid: crate::basic_features::material_guid(player_uid, item_id),
            ..Default::default()
        };
        hall.facility_ids
            .iter()
            .map(|&id| cn::StoreItem {
                facility: Some(cn::FacilityItem { count: 1 }),
                ..item(id)
            })
            .chain(hall.theme_unlock_items.iter().map(|entry| cn::StoreItem {
                beyond_material: Some(cn::MaterialItem { count: 1 }),
                ..item(entry.item_id)
            }))
            .collect()
    })
    .unwrap_or_default()
}

fn valid_hall_bgm(bgm_id: u32) -> bool {
    bgm_id == 0 || with_hall_resources(|resources| resources.playable_bgm_ids.contains(&bgm_id)).unwrap_or(false)
}

fn valid_hall_layout(layout: &bh::HallArchiveLayout) -> bool {
    if !valid_hall_bgm(layout.bgm_id) {
        return false;
    }
    with_hall_resources(|resources| {
        let mut guids = std::collections::BTreeSet::new();
        layout
            .facility_list
            .iter()
            .chain(layout.group_list.iter().flat_map(|group| &group.facility_list))
            .all(|placement| {
                let valid = resources.facility_ids.contains(&placement.facility_id)
                    && guids.insert(placement.guid)
                    && [&placement.spawn_pos, &placement.spawn_rot]
                        .into_iter()
                        .flatten()
                        .all(|v| [v.axis_a, v.axis_b, v.axis_c].into_iter().all(f32::is_finite));

                valid
            })
    })
    .unwrap_or(false)
}

fn protocol_constants() -> BeyondProtocolConstants {
    with_hall_resources(|r| r.protocol_constants.clone()).unwrap_or_default()
}

pub fn private_hall_key_prop_id() -> u32 {
    protocol_constants().prop_private_hall_key
}

fn resolve_spawn_for_entry(entry: &BeyondHallEntry, use_edit_scene: bool) -> (u32, [f32; 3], [f32; 3]) {
    let target_scene = if use_edit_scene && entry.edit_scene_id != 0 {
        entry.edit_scene_id
    } else {
        entry.main_scene_id
    };
    if let Some(Some((pos, rot))) = with_hall_resources(|r| r.spawn_for_scene(target_scene)) {
        return (target_scene, pos, rot);
    }
    if entry.born_pos != [0.0, 0.0, 0.0] {
        return (target_scene, entry.born_pos, entry.born_rot);
    }
    if entry.crystal_pos != [0.0, 0.0, 0.0] {
        return (target_scene, entry.crystal_pos, entry.crystal_rot);
    }
    (target_scene, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0])
}

impl BeyondHallState {
    pub(crate) fn saved_halls(&self) -> Vec<SavedHall> {
        self.halls
            .values()
            .filter(|hall| hall.hall_guid != OPEN_LOBBY_GUID)
            .map(|hall| SavedHall {
                guid: hall.hall_guid,
                template: hall.template_id,
                owner: hall.owner_uid,
                nickname: hall.owner_nickname.clone(),
                description: hall.hall_desc.clone(),
                auth_mode: hall.auth_mode,
                passcode: hall.passcode,
                bgm: hall.bgm_id,
                tags: hall.tags.clone(),
                archive: hall.archive_index,
                admins: hall.admin_uids.clone(),
                is_open: hall.is_open,
            })
            .chain(self.unresolved_saved_halls.iter().cloned())
            .collect()
    }

    pub(crate) fn restore_halls(&mut self, saved: Vec<SavedHall>, next_sequence: u64) {
        self.next_hall_seq = next_sequence.max(1);
        let previous = std::mem::take(&mut self.halls);
        self.halls.extend(
            previous
                .get(&OPEN_LOBBY_GUID)
                .cloned()
                .map(|hall| (OPEN_LOBBY_GUID, hall)),
        );
        self.unresolved_saved_halls.clear();
        for hall in saved {
            let entry = with_hall_resources(|resources| resources.find_hall(hall.template).cloned()).flatten();
            let Some(entry) = entry else {
                self.unresolved_saved_halls.push(hall);
                continue;
            };
            let (scene, pos, rot) = resolve_spawn_for_entry(&entry, false);
            self.halls.insert(
                hall.guid,
                BeyondHallInstance {
                    hall_guid: hall.guid,
                    hall_config_id: entry.client_config_id(),
                    template_id: entry.hall_id,
                    is_public: entry.is_public,
                    main_scene_id: scene,
                    edit_scene_id: entry.edit_scene_id,
                    born_pos: pos,
                    born_rot: rot,
                    owner_uid: hall.owner,
                    owner_nickname: hall.nickname,
                    hall_desc: hall.description,
                    cover_url: self.archive_covers.get(&hall.archive).cloned().unwrap_or_default(),
                    auth_mode: hall.auth_mode,
                    passcode: hall.passcode,
                    bgm_id: hall.bgm,
                    tags: hall.tags,
                    max_players: if entry.is_public {
                        PUBLIC_HALL_MAX_PLAYERS
                    } else {
                        PRIVATE_HALL_MAX_PLAYERS
                    },
                    member_uids: previous
                        .get(&hall.guid)
                        .map(|h| h.member_uids.clone())
                        .unwrap_or_default(),
                    admin_uids: hall.admins,
                    archive_index: hall.archive,
                    end_time: FAR_FUTURE_END_TIME,
                    is_open: hall.is_open,
                },
            );
        }
    }

    pub fn ensure_initialized(&mut self) {
        let Some(loaded) = profile_resources::loaded() else {
            return;
        };
        let Some(res) = loaded.beyond_hall.as_ref() else {
            return;
        };
        let consts = &res.protocol_constants;

        if !self.halls.contains_key(&OPEN_LOBBY_GUID) {
            if let Some(pub_entry) = res.default_public_hall().or_else(|| res.halls.first()) {
                let (scene_id, pos, rot) = resolve_spawn_for_entry(pub_entry, false);
                let open_hall = BeyondHallInstance {
                    hall_guid: OPEN_LOBBY_GUID,
                    hall_config_id: pub_entry.client_config_id(),
                    template_id: pub_entry.hall_id,
                    is_public: true,
                    main_scene_id: scene_id,
                    edit_scene_id: pub_entry.edit_scene_id,
                    born_pos: pos,
                    born_rot: rot,
                    owner_uid: runtime_rules().lobby_host,
                    owner_nickname: "Open Lobby".to_string(),
                    hall_desc: "Always-Open Miliastra Lobby".to_string(),
                    cover_url: String::new(),
                    auth_mode: consts.auth_mode_freedom as i32,
                    passcode: 0,
                    bgm_id: pub_entry.default_bgm_id,
                    tags: res.default_tags(),
                    max_players: PUBLIC_HALL_MAX_PLAYERS,
                    member_uids: vec![runtime_rules().lobby_host],
                    admin_uids: vec![runtime_rules().lobby_host],
                    archive_index: 0,
                    end_time: FAR_FUTURE_END_TIME,
                    is_open: true,
                };
                self.halls.insert(OPEN_LOBBY_GUID, open_hall);
            }
        }

        if !self.archives_initialized && self.archives.is_empty() {
            if let Some(priv_entry) = res.default_private_hall().or_else(|| res.halls.first()) {
                self.archives.insert(
                    1,
                    bh::HallArchiveData {
                        layout: Some(bh::HallArchiveLayout {
                            facility_list: Vec::new(),
                            group_list: Vec::new(),
                            bgm_id: priv_entry.default_bgm_id,
                        }),
                        basic_info: Some(bh::HallArchiveBasicInfo {
                            hall_config_id: priv_entry.client_config_id(),
                            revision: 1,
                            audit_state: 1,
                            archive_index: 1,
                        }),
                        version: 1,
                    },
                );
                self.archives_initialized = true;
            }
        }

        if !self.initialized {
            if res.max_player_level > 0 {
                self.beyond_player_level = res.max_player_level.min(60);
            }
            if self.profile_tags.is_empty() {
                self.profile_tags = res
                    .profile_tag_ids
                    .iter()
                    .copied()
                    .take(3)
                    .map(|tag_id| bh::BeyondProfileTag {
                        tag_type: 0,
                        tag_id,
                        level_guid: 0,
                    })
                    .collect();
            }
            self.initialized = true;
        }
    }

    pub fn active_hall(&self) -> Option<&BeyondHallInstance> {
        self.active_hall_guid.and_then(|g| self.halls.get(&g))
    }

    pub fn active_hall_mut(&mut self) -> Option<&mut BeyondHallInstance> {
        self.active_hall_guid.and_then(|g| self.halls.get_mut(&g))
    }

    fn set_archive_bgm(&mut self, bgm_id: u32) {
        let slot = if let Some(edit) = self.editing_archive.as_mut() {
            if let Some(layout) = edit.archive.layout.as_mut() {
                layout.bgm_id = bgm_id;
            }
            let committed = self
                .archives
                .get(&edit.slot)
                .and_then(|archive| archive.basic_info.as_ref());
            edit.archive
                .basic_info
                .as_ref()
                .zip(committed)
                .filter(|(draft, saved)| draft.hall_config_id == saved.hall_config_id)
                .map(|_| edit.slot)
        } else {
            self.active_hall().map(|hall| hall.archive_index)
        };
        if let Some(layout) = slot
            .and_then(|slot| self.archives.get_mut(&slot))
            .and_then(|archive| archive.layout.as_mut())
        {
            layout.bgm_id = bgm_id;
        }
    }

    fn change_hall_bgm(&mut self, player_uid: u32, bgm_id: u32) -> bool {
        if !valid_hall_bgm(bgm_id) {
            return false;
        }
        if self.editing_archive.is_none() && self.active_hall().is_none_or(|hall| hall.owner_uid != player_uid) {
            return false;
        }
        self.set_archive_bgm(bgm_id);
        if self.editing_archive.is_none()
            && let Some(hall) = self.active_hall_mut()
        {
            hall.bgm_id = bgm_id;
        }
        true
    }

    pub fn is_in_hall(&self) -> bool {
        self.active_hall_guid.is_some_and(|g| self.halls.contains_key(&g))
    }

    pub fn is_hall_scene(scene_id: u32) -> bool {
        with_hall_resources(|r| r.is_hall_scene(scene_id)).unwrap_or(false)
    }

    pub(crate) fn recover_from_fall(
        &mut self,
        scene: u32,
        height: f32,
        vertical_speed: f32,
    ) -> Option<astralia_core::domain::TransferPoint> {
        const FALL_RECOVERY_DISTANCE: f32 = 50.0;
        if self.recovering_from_fall
            || self.pending_transfer.is_some()
            || !(self.in_edit_mode || self.active_hall().is_some_and(|hall| hall.main_scene_id == scene))
        {
            return None;
        }
        let spawn = cn::world::point_destination(scene, 0)?;
        if !height.is_finite()
            || !vertical_speed.is_finite()
            || vertical_speed >= 0.0
            || height >= spawn.position.y - FALL_RECOVERY_DISTANCE
        {
            return None;
        }
        self.recovering_from_fall = true;
        Some(spawn)
    }

    pub(crate) fn playing_bgm(&self, scene: u32) -> Option<bh::BeyondHallChangeBgmNotify> {
        let hall = self.active_hall()?;
        if self.in_edit_mode || hall.main_scene_id != scene {
            return None;
        }
        if !valid_hall_bgm(hall.bgm_id) {
            return None;
        }
        Some(bh::BeyondHallChangeBgmNotify {
            hall_guid: hall.hall_guid,
            bgm_id: hall.bgm_id,
        })
    }

    fn alloc_hall_guid(&mut self) -> u64 {
        let seq = self.next_hall_seq;
        self.next_hall_seq = self.next_hall_seq.saturating_add(1);
        0x4259_4448_0001_0000u64.saturating_add(seq)
    }

    pub fn create_hall(
        &mut self,
        player_uid: u32,
        player_nickname: &str,
        requested_hall_id: u32,
        requested_archive_index: u32,
        auth_mode: i32,
        passcode: u64,
        tags: Vec<u32>,
        hall_desc: String,
    ) -> Option<u64> {
        self.ensure_initialized();
        let loaded = profile_resources::loaded()?;
        let res = loaded.beyond_hall.as_ref()?;
        let consts = &res.protocol_constants;

        let entry = (requested_hall_id != 0)
            .then(|| res.find_hall(requested_hall_id))
            .flatten()
            .or_else(|| {
                self.archives
                    .get(&requested_archive_index)
                    .and_then(|a| a.basic_info.as_ref())
                    .and_then(|b| res.find_hall(b.hall_config_id))
            })
            .or_else(|| res.default_private_hall())
            .or_else(|| res.halls.first())?;

        let (scene_id, pos, rot) = resolve_spawn_for_entry(entry, false);
        let guid = self.alloc_hall_guid();
        let effective_auth = if auth_mode > 0 {
            auth_mode
        } else {
            consts.auth_mode_freedom as i32
        };
        let effective_tags = if tags.is_empty() { res.default_tags() } else { tags };
        let archive_idx = if requested_archive_index != 0 {
            requested_archive_index
        } else {
            1
        };
        let archive_bgm = self
            .archives
            .get(&archive_idx)
            .and_then(|a| a.layout.as_ref())
            .map(|l| l.bgm_id)
            .unwrap_or(entry.default_bgm_id);

        let desc = if hall_desc.trim().is_empty() {
            format!("{player_nickname}'s Lobby")
        } else {
            hall_desc
        };

        let instance = BeyondHallInstance {
            hall_guid: guid,
            hall_config_id: entry.client_config_id(),
            template_id: entry.hall_id,
            is_public: entry.is_public,
            main_scene_id: scene_id,
            edit_scene_id: entry.edit_scene_id,
            born_pos: pos,
            born_rot: rot,
            owner_uid: player_uid,
            owner_nickname: player_nickname.to_string(),
            hall_desc: desc,
            cover_url: self.archive_covers.get(&archive_idx).cloned().unwrap_or_default(),
            auth_mode: effective_auth,
            passcode,
            bgm_id: archive_bgm,
            tags: effective_tags,
            max_players: if entry.is_public {
                PUBLIC_HALL_MAX_PLAYERS
            } else {
                PRIVATE_HALL_MAX_PLAYERS
            },
            member_uids: Vec::new(),
            admin_uids: vec![player_uid],
            archive_index: archive_idx,
            end_time: FAR_FUTURE_END_TIME,
            is_open: true,
        };
        self.halls.insert(guid, instance);

        self.archives.entry(archive_idx).or_insert_with(|| bh::HallArchiveData {
            layout: Some(bh::HallArchiveLayout {
                facility_list: Vec::new(),
                group_list: Vec::new(),
                bgm_id: archive_bgm,
            }),
            basic_info: Some(bh::HallArchiveBasicInfo {
                hall_config_id: entry.client_config_id(),
                revision: 1,
                audit_state: 1,
                archive_index: archive_idx,
            }),
            version: 1,
        });

        Some(guid)
    }

    pub fn join_hall(
        &mut self,
        player_uid: u32,
        hall_guid: u64,
        provided_passcode: Option<u64>,
    ) -> Result<u64, i32> {
        self.ensure_initialized();
        let consts = protocol_constants();
        let target_guid = if hall_guid == 0 || !self.halls.contains_key(&hall_guid) {
            if hall_guid == 0 {
                OPEN_LOBBY_GUID
            } else {
                return Err(20001);
            }
        } else {
            hall_guid
        };

        if let Some(hall) = self.halls.get(&target_guid) {
            if !hall.is_public
                && hall.owner_uid != player_uid
                && hall.auth_mode == consts.auth_mode_passcode as i32
                && hall.passcode != 0
            {
                if provided_passcode != Some(hall.passcode) {
                    return Err(20010);
                }
            }
        } else {
            return Err(20001);
        }

        if self.active_hall_guid != Some(target_guid) {
            self.detach_player_from_active_hall(player_uid);
        }

        let Some(hall) = self.halls.get_mut(&target_guid) else {
            return Err(20001);
        };
        if !hall.member_uids.contains(&player_uid) {
            hall.member_uids.push(player_uid);
        }
        let scene_id = hall.main_scene_id;
        let pos = hall.born_pos;
        let rot = hall.born_rot;

        self.active_hall_guid = Some(target_guid);
        self.in_edit_mode = false;
        self.pending_transfer = Some(PendingHallTransfer {
            scene_id,
            pos,
            rot,
            enter_type: consts.enter_type_hall,
            is_entering_hall: true,
            reason: bh::HallTransferReason::HallMain,
        });
        Ok(target_guid)
    }

    pub fn enter_edit_mode(&mut self, player_uid: u32, hall_config_id: u32, archive_index: u32) -> Option<u32> {
        self.ensure_initialized();
        let loaded = profile_resources::loaded()?;
        let res = loaded.beyond_hall.as_ref()?;
        let consts = &res.protocol_constants;
        let slot = if archive_index == 0 {
            self.editing_archive.as_ref().map_or(1, |edit| edit.slot)
        } else {
            archive_index
        };
        let editable = |entry: &&BeyondHallEntry| !entry.is_public && entry.edit_scene_id != 0;
        let saved = self.archives.get(&slot);
        let resolved_config = if hall_config_id != 0 {
            res.find_hall(hall_config_id).filter(editable)
        } else {
            saved
                .and_then(|a| a.basic_info.as_ref())
                .and_then(|b| res.find_hall(b.hall_config_id))
                .filter(editable)
                .or_else(|| {
                    self.active_hall()
                        .and_then(|h| res.find_hall(h.hall_config_id))
                        .filter(editable)
                })
                .or_else(|| res.default_private_hall().filter(editable))
        };
        let Some(resolved_config) = resolved_config else {
            return None;
        };

        let (scene_id, pos, rot) = resolve_spawn_for_entry(resolved_config, true);
        let default_bgm = resolved_config.default_bgm_id;
        let config_id = resolved_config.client_config_id();
        let archive = self
            .editing_archive
            .as_ref()
            .filter(|edit| edit.slot == slot && edit.scene_id == scene_id)
            .map(|edit| &edit.archive)
            .or_else(|| {
                saved.filter(|archive| {
                    archive
                        .basic_info
                        .as_ref()
                        .is_some_and(|info| info.hall_config_id == config_id)
                })
            })
            .cloned()
            .unwrap_or_else(|| bh::HallArchiveData {
                layout: Some(bh::HallArchiveLayout {
                    facility_list: Vec::new(),
                    group_list: Vec::new(),
                    bgm_id: default_bgm,
                }),
                basic_info: Some(bh::HallArchiveBasicInfo {
                    hall_config_id: config_id,
                    revision: 1,
                    audit_state: 1,
                    archive_index: slot,
                }),
                version: 1,
            });

        let previous_hall_guid = self
            .editing_archive
            .as_ref()
            .and_then(|edit| edit.previous_hall_guid)
            .or(self.active_hall_guid);
        self.detach_player_from_active_hall(player_uid);
        self.in_edit_mode = true;
        self.editing_archive = Some(HallEditSession {
            slot,
            scene_id,
            archive,
            previous_hall_guid,
        });
        self.is_enter_edit_mode = true;
        self.pending_transfer = Some(PendingHallTransfer {
            scene_id,
            pos,
            rot,
            enter_type: consts.enter_type_hall,
            is_entering_hall: true,
            reason: bh::HallTransferReason::HallEdit,
        });
        Some(scene_id)
    }

    fn detach_player_from_active_hall(&mut self, player_uid: u32) {
        if let Some(guid) = self.active_hall_guid.take() {
            if let Some(hall) = self.halls.get_mut(&guid) {
                hall.member_uids.retain(|&u| u != player_uid);
                if guid == OPEN_LOBBY_GUID && !hall.member_uids.contains(&runtime_rules().lobby_host) {
                    hall.member_uids.insert(0, runtime_rules().lobby_host);
                }
            }
        }
        self.in_edit_mode = false;
        self.editing_archive = None;
        self.is_enter_edit_mode = false;
    }

    pub fn detach_from_hall(&mut self, player_uid: u32) {
        self.detach_player_from_active_hall(player_uid);
    }

    pub fn leave_hall(&mut self, player_uid: u32) -> bool {
        if !self.is_in_hall() && !self.in_edit_mode {
            return false;
        }
        self.leave_hall_forced(player_uid)
    }

    pub fn leave_hall_forced(&mut self, player_uid: u32) -> bool {
        self.detach_player_from_active_hall(player_uid);
        let (scene_id, pos, rot) = self.return_point.take().unwrap_or_else(|| {
            let default_scene = profile_resources::loaded()
                .and_then(|r| {
                    r.world_map
                        .as_ref()
                        .and_then(|wm| wm.world_scenes.first().map(|s| s.scene_id))
                })
                .unwrap_or(3);
            let arrival = cn::world::warp_destination(default_scene);
            match arrival {
                Some(tp) => (
                    tp.scene,
                    [tp.position.x, tp.position.y, tp.position.z],
                    [tp.rotation.x, tp.rotation.y, tp.rotation.z],
                ),
                None => (default_scene, [0.0, 200.0, 0.0], [0.0, 0.0, 0.0]),
            }
        });
        self.pending_transfer = Some(PendingHallTransfer {
            scene_id,
            pos,
            rot,
            enter_type: 5,
            is_entering_hall: false,
            reason: bh::HallTransferReason::BackPlayerWorld,
        });
        true
    }

    pub fn build_social_info(
        &self,
        target_uid: u32,
        player_uid: u32,
        player_nickname: &str,
        player_signature: &str,
        player_avatar_id: u32,
        player_namecard_id: u32,
    ) -> bh::FullBeyondPlayerSocialInfo {
        let is_open_host = target_uid == runtime_rules().lobby_host && target_uid != player_uid;
        let (nickname, signature, avatar_id, name_card_id) = if is_open_host {
            let host_name = self
                .halls
                .get(&OPEN_LOBBY_GUID)
                .map(|h| h.owner_nickname.clone())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Open Lobby".to_string());
            (
                host_name,
                "Always-Open Miliastra Lobby".to_string(),
                player_avatar_id,
                player_namecard_id,
            )
        } else {
            (
                player_nickname.to_string(),
                player_signature.to_string(),
                player_avatar_id,
                player_namecard_id,
            )
        };
        bh::FullBeyondPlayerSocialInfo {
            uid: target_uid,
            beyond_player_level: self.beyond_player_level,
            beyond_profile_picture: Some(bh::BeyondProfilePicture {
                profile_picture_id: avatar_id,
                is_skip_match: false,
                avatar_icon_url: String::new(),
                extra_url: String::new(),
                frame_id: 0,
            }),
            nickname,
            signature,
            total_achievement_value: 100,
            total_social_value: 100,
            platform_type: 3,
            is_enabled_beyond: false,
            online_id: String::new(),
            xbox_gamertag: String::new(),
            blacklist_uid_list: Vec::new(),
            xbox_id: String::new(),
            total_fashion_value: 500,
            name_card_id,
            beyond_profile_tag_list: self.profile_tags.clone(),
            rank_score: 1000,
            is_enter_edit_mode: self.is_enter_edit_mode,
            creator_level: 10,
            profile_picture: Some(bf::ProfilePicture {
                avatar_id,
                costume_id: 0,
                ..Default::default()
            }),
            social_level: 10,
            is_active_beyond: false,
            is_allow_stranger_chat: self
                .stranger_chat_setting
                .as_ref()
                .is_none_or(|setting| setting.is_allow_stranger_chat),
            is_open_beyond: false,
            is_enabled: false,
            is_public_profile: true,
        }
    }

    pub fn build_player_info(&self, target_uid: u32, player_uid: u32) -> bh::BeyondPlayerInfo {
        if target_uid == runtime_rules().lobby_host && target_uid != player_uid {
            return bh::BeyondPlayerInfo {
                uid: target_uid,
                online_state: 1,
                world_type: 1,
                byd_player_detail_online_info: Some(bh::BydPlayerDetailOnlineInfo {
                    online_hall_type: 1,
                    is_in_team: false,
                    hall_guid: OPEN_LOBBY_GUID,
                    is_open: true,
                    dungeon_guid: 0,
                    room_guid: 0,
                }),
            };
        }
        let in_hall_guid = self.active_hall_guid.unwrap_or(0);
        let online_hall_type = if self.in_edit_mode {
            3
        } else if in_hall_guid != 0 {
            1
        } else {
            0
        };
        bh::BeyondPlayerInfo {
            uid: target_uid,
            online_state: 1,
            world_type: if online_hall_type != 0 { 1 } else { 0 },
            byd_player_detail_online_info: Some(bh::BydPlayerDetailOnlineInfo {
                online_hall_type,
                is_in_team: false,
                hall_guid: in_hall_guid,
                is_open: true,
                dungeon_guid: 0,
                room_guid: 0,
            }),
        }
    }

    pub fn build_hall_brief(hall: &BeyondHallInstance) -> bh::BeyondHallBriefInfo {
        let consts = protocol_constants();
        let hall_type = if hall.is_public {
            consts.hall_type_public
        } else {
            consts.hall_type_private
        };
        let is_need_passcode = hall.auth_mode == consts.auth_mode_passcode as i32;
        bh::BeyondHallBriefInfo {
            owner_uid: hall.owner_uid,
            cover: Some(bh::HallCoverInfo {
                cover_url: hall.cover_url.clone(),
            }),
            hall_guid: hall.hall_guid,
            end_time: hall.end_time,
            hall_type,
            detail_wrapper: Some(bh::HallBriefDetailWrapper {
                detail: Some(bh::HallBriefDetail {
                    cur_player_num: hall.member_uids.len() as u32,
                    hall_config_id: hall.hall_config_id,
                    is_need_passcode,
                    player_uid_list: hall.member_uids.clone(),
                    max_player_num: hall.max_players,
                    admin_uid_list: hall.admin_uids.clone(),
                    desc_tags: Some(bh::HallBriefDescTags {
                        hall_desc: hall.hall_desc.clone(),
                        tag_list: hall.tags.clone(),
                    }),
                    auth: Some(bh::HallBriefAuth {
                        auth_mode: hall.auth_mode.max(0) as u32,
                        allowed_uid_list: hall.member_uids.clone(),
                    }),
                }),
            }),
        }
    }

    pub fn build_hall_full_info(&self, hall: &BeyondHallInstance) -> bh::BeyondHallFullInfo {
        let consts = protocol_constants();
        let hall_type = if hall.is_public {
            consts.hall_type_public
        } else {
            consts.hall_type_private
        };
        let is_need_passcode = hall.auth_mode == consts.auth_mode_passcode as i32;
        let player_pos_list = hall
            .member_uids
            .iter()
            .map(|&uid| bh::HallPlayerPos {
                pos: Some(cn::SceneVector {
                    axis_a: hall.born_pos[0],
                    axis_b: hall.born_pos[1],
                    axis_c: hall.born_pos[2],
                }),
                uid,
            })
            .collect();
        bh::BeyondHallFullInfo {
            hall_type,
            hall_guid: hall.hall_guid,
            body_wrapper: Some(bh::HallFullBodyWrapper {
                body: Some(bh::HallFullBody {
                    max_player_num: hall.max_players,
                    admin_uid_list: hall.admin_uids.clone(),
                    is_need_passcode,
                    player_pos_list,
                    hall_config_id: hall.hall_config_id,
                    cur_player_num: hall.member_uids.len() as u32,
                    manekin_list: Vec::new(),
                    player_uid_list: hall.member_uids.clone(),
                    meta: Some(bh::HallFullMeta {
                        tag_list: hall.tags.clone(),
                        bgm_id: hall.bgm_id,
                        hall_desc: hall.hall_desc.clone(),
                    }),
                    auth: Some(bh::HallFullAuth {
                        hall_passcode: hall.passcode,
                        auth_mode: hall.auth_mode,
                        allowed_uid_list: hall.member_uids.clone(),
                    }),
                }),
            }),
            cover: Some(bh::HallFullCoverInfo {
                cover_url: hall.cover_url.clone(),
            }),
            is_open: hall.is_open,
            owner_uid: hall.owner_uid,
            end_time: hall.end_time,
        }
    }

    pub fn build_hall_member_notify(hall: &BeyondHallInstance) -> bh::BeyondHallMemberNotify {
        let consts = protocol_constants();
        bh::BeyondHallMemberNotify {
            admin_uid_list: hall.admin_uids.clone(),
            cur_player_num: hall.member_uids.len() as u32,
            max_player_num: hall.max_players,
            player_uid_list: hall.member_uids.clone(),
            hall_guid: hall.hall_guid,
            is_need_passcode: hall.auth_mode == consts.auth_mode_passcode as i32,
        }
    }

    pub fn build_private_hall_brief_notify(&self) -> bh::BeyondPrivateHallBriefUpdateNotify {
        let cover_list = self
            .archive_covers
            .iter()
            .map(|(&archive_index, url)| bh::HallArchiveCoverEntry {
                url: url.clone(),
                archive_index,
            })
            .collect();
        let brief_list = self
            .archives
            .values()
            .map(|arch| bh::HallArchiveBriefEntry {
                basic_info: arch.basic_info.clone(),
                version: arch.version,
            })
            .collect();
        bh::BeyondPrivateHallBriefUpdateNotify { cover_list, brief_list }
    }

    pub fn build_hall_list_payloads(
        &self,
        player_uid: u32,
        player_nickname: &str,
        player_signature: &str,
        player_avatar_id: u32,
        player_namecard_id: u32,
    ) -> (Vec<bh::BeyondHallBriefInfo>, Vec<bh::FullBeyondPlayerSocialInfo>) {
        let mut briefs = Vec::new();
        let mut owners = Vec::new();
        let mut seen_owners = Vec::new();
        for hall in self.halls.values() {
            if !hall.is_open {
                continue;
            }
            briefs.push(Self::build_hall_brief(hall));
            if !seen_owners.contains(&hall.owner_uid) {
                seen_owners.push(hall.owner_uid);
                owners.push(self.build_social_info(
                    hall.owner_uid,
                    player_uid,
                    player_nickname,
                    player_signature,
                    player_avatar_id,
                    player_namecard_id,
                ));
            }
        }
        (briefs, owners)
    }

    pub fn login_bootstrap_packets(
        &self,
        player_uid: u32,
        player_nickname: &str,
        player_signature: &str,
        player_avatar_id: u32,
        player_namecard_id: u32,
    ) -> Vec<(u16, Vec<u8>)> {
        let mut fallback;
        let state = if self.initialized && self.halls.contains_key(&OPEN_LOBBY_GUID) {
            self
        } else {
            fallback = self.clone();
            fallback.ensure_initialized();
            &fallback
        };
        let mut out = Vec::new();
        let consts = protocol_constants();

        let style_ids = with_hall_resources(|resources| {
            resources
                .halls
                .iter()
                .filter(|hall| !hall.is_public)
                .map(|hall| hall.client_config_id())
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>()
        });
        match style_ids {
            Some(style_ids) if !style_ids.is_empty() => out.push((
                bh::BEYOND_HALL_UNLOCKED_STYLE_NOTIFY,
                bh::BeyondHallUnlockedStyleNotify { style_ids }.encode_to_vec(),
            )),
            _ => (),
        }
        match with_hall_resources(|hall| hall.playable_bgm_ids.clone()) {
            Some(ids) if !ids.is_empty() => out.push((
                ef::HOME_WORLD_BGM_SYNC_NOTIFY,
                ef::HomeWorldBgmSyncNotify {
                    home_world_bgm_id_list: ids,
                }
                .encode_to_vec(),
            )),
            _ => (),
        }

        let season_id = with_hall_resources(|r| r.latest_season_id)
            .filter(|&s| s > 0)
            .unwrap_or(1001);
        out.push((
            bh::BEYOND_SEASON_NOTIFY,
            bh::BeyondSeasonNotify {
                season_id,
                phase: 2,
                begin_time: 1_735_689_600,
                end_time: FAR_FUTURE_END_TIME,
            }
            .encode_to_vec(),
        ));

        out.push((
            bh::BEYOND_HALL_ROOM_CARD_CHANGE_NOTIFY,
            bh::BeyondHallRoomCardChangeNotify {
                max_value: state.room_cards,
                cur_value: state.room_cards,
                recover_time: 0,
            }
            .encode_to_vec(),
        ));

        let tag_ids: Vec<u32> = state.profile_tags.iter().map(|t| t.tag_id).collect();
        out.push((
            bh::BEYOND_PROFILE_TAG_LIST_NOTIFY,
            bh::BeyondProfileTagListNotify {
                profile_tag_list: state.profile_tags.clone(),
                tag_list: tag_ids,
            }
            .encode_to_vec(),
        ));

        out.push((
            bh::BEYOND_PROFILE_PICTURE_DATA_NOTIFY,
            bh::BeyondProfilePictureDataNotify {
                slot_info_list: vec![bh::BeyondProfilePictureSlotInfo {
                    index: 1,
                    avatar_icon_url: String::new(),
                    extra_url: String::new(),
                    frame_id: 0,
                    is_unlocked: true,
                }],
                beyond_profile_picture: Some(bh::BeyondProfilePicture {
                    profile_picture_id: player_avatar_id,
                    is_skip_match: false,
                    avatar_icon_url: String::new(),
                    extra_url: String::new(),
                    frame_id: 0,
                }),
                is_unlocked: true,
                cur_slot_index: 1,
            }
            .encode_to_vec(),
        ));

        out.push((
            bh::BEYOND_PLAYER_SOCIAL_CONFIG_NOTIFY,
            bh::BeyondPlayerSocialConfigNotify {
                stranger_chat_setting: state.stranger_chat_setting.clone(),
                is_enter_edit_mode: state.is_enter_edit_mode,
                is_public: true,
            }
            .encode_to_vec(),
        ));

        out.push((
            bh::BEYOND_PRIVATE_HALL_BRIEF_UPDATE_NOTIFY,
            state.build_private_hall_brief_notify().encode_to_vec(),
        ));

        if let Some(bp_sched) = with_hall_resources(|r| r.latest_bp_schedule_id).filter(|&id| id > 0) {
            out.push((
                bh::BEYOND_BATTLE_PASS_ALL_DATA_NOTIFY,
                bh::BeyondBattlePassAllDataNotify {
                    cur_schedule: Some(bh::BeyondBattlePassSchedule {
                        point: 0,
                        begin_time: 1_735_689_600,
                        end_time: FAR_FUTURE_END_TIME,
                        unlock_status: 3,
                        schedule_id: bp_sched,
                        is_extra_paid_reward_taken: false,
                        level: 50,
                    }),
                    have_cur_beyond_schedule: true,
                }
                .encode_to_vec(),
            ));
        }

        if let Some(list) = with_hall_resources(|res| {
            res.activity_schedules
                .iter()
                .map(|a| bh::BeyondActivityScheduleInfo {
                    is_open: true,
                    schedule_id: a.schedule_id,
                    begin_time: 1_735_689_600,
                    end_time: FAR_FUTURE_END_TIME,
                    activity_id: a.activity_id,
                })
                .collect::<Vec<_>>()
        }) && !list.is_empty()
        {
            out.push((
                bh::BEYOND_ACTIVITY_SCHEDULE_INFO_NOTIFY,
                bh::BeyondActivityScheduleInfoNotify {
                    activity_schedule_list: list,
                }
                .encode_to_vec(),
            ));
        }

        out.push((
            bh::BEYOND_GACHA_BRIEF_INFO_NOTIFY,
            bh::BeyondGachaBriefInfoNotify {
                brief_info_list: Vec::new(),
            }
            .encode_to_vec(),
        ));

        out.push((
            bh::BEYOND_CHAT_CHANNEL_DATA_NOTIFY,
            bh::BeyondChatChannelDataNotify {
                beyond_channel_info_list: vec![bh::BeyondChatChannelInfo {
                    is_open: true,
                    is_shield: false,
                    index: Some(bh::BeyondChatIndex {
                        channel_type: consts.chat_channel_hall as i32,
                        type_guid: OPEN_LOBBY_GUID,
                    }),
                    uid_list: vec![runtime_rules().lobby_host, player_uid],
                }],
            }
            .encode_to_vec(),
        ));

        let (briefs, owners) = state.build_hall_list_payloads(
            player_uid,
            player_nickname,
            player_signature,
            player_avatar_id,
            player_namecard_id,
        );
        if !briefs.is_empty() {
            out.push((
                bh::BEYOND_HALL_LIST_UPDATE_RSP,
                bh::BeyondHallListUpdateRsp {
                    retcode: 0,
                    hall_brief_list: briefs.clone(),
                    owner_social_list: owners.clone(),
                }
                .encode_to_vec(),
            ));
            out.push((
                bh::BEYOND_HALL_CONTEXT_DATA_UPDATE_RSP,
                bh::BeyondHallContextDataUpdateRsp {
                    owner_social_list: owners,
                    hall_brief_list: briefs,
                    retcode: 0,
                }
                .encode_to_vec(),
            ));
        }

        out
    }

    pub fn scene_enter_hall_packets(&self, scene_id: u32) -> Vec<(u16, Vec<u8>)> {
        let mut out = Vec::new();
        let consts = protocol_constants();

        if self.in_edit_mode {
            let archive = self.editing_archive.as_ref().map(|edit| edit.archive.clone());
            out.push((
                bh::HALL_EDIT_ARCHIVE_NOTIFY,
                bh::HallEditArchiveNotify {
                    archive_data: archive,
                    scene_id,
                }
                .encode_to_vec(),
            ));
            return out;
        }

        let Some(hall) = self.active_hall() else {
            return out;
        };

        out.push((
            bh::BEYOND_HALL_INFO_NOTIFY,
            bh::BeyondHallInfoNotify {
                hall_info: Some(self.build_hall_full_info(hall)),
            }
            .encode_to_vec(),
        ));

        out.push((
            bh::BEYOND_HALL_MEMBER_NOTIFY,
            Self::build_hall_member_notify(hall).encode_to_vec(),
        ));

        let archive = self
            .archives
            .get(&hall.archive_index)
            .cloned()
            .unwrap_or_else(|| bh::HallArchiveData {
                layout: Some(bh::HallArchiveLayout {
                    facility_list: Vec::new(),
                    group_list: Vec::new(),
                    bgm_id: hall.bgm_id,
                }),
                basic_info: Some(bh::HallArchiveBasicInfo {
                    hall_config_id: hall.hall_config_id,
                    revision: 1,
                    audit_state: 1,
                    archive_index: hall.archive_index,
                }),
                version: 1,
            });
        out.push((
            bh::HALL_PLAY_ARCHIVE_NOTIFY,
            bh::HallPlayArchiveNotify {
                scene_id,
                archive_data: Some(archive),
            }
            .encode_to_vec(),
        ));

        out.push((
            bh::BEYOND_HALL_MANEKIN_SYNC_NOTIFY,
            bh::BeyondHallManekinSyncNotify {
                manekin_list: Vec::new(),
                hall_guid: hall.hall_guid,
            }
            .encode_to_vec(),
        ));

        out.push((
            bh::BEYOND_CHAT_CHANNEL_DATA_NOTIFY,
            bh::BeyondChatChannelDataNotify {
                beyond_channel_info_list: vec![bh::BeyondChatChannelInfo {
                    is_open: true,
                    is_shield: false,
                    index: Some(bh::BeyondChatIndex {
                        channel_type: consts.chat_channel_hall as i32,
                        type_guid: hall.hall_guid,
                    }),
                    uid_list: hall.member_uids.clone(),
                }],
            }
            .encode_to_vec(),
        ));

        out
    }

    #[allow(clippy::too_many_arguments)]
    pub fn handle_packet(
        &mut self,
        cmd_id: u16,
        body: &[u8],
        player_uid: u32,
        player_nickname: &str,
        player_signature: &str,
        player_avatar_id: u32,
        player_namecard_id: u32,
    ) -> Option<Vec<(u16, Vec<u8>)>> {
        self.ensure_initialized();
        match cmd_id {
            bh::BEYOND_CREATE_HALL_REQ => {
                let req = ef::BeyondCreateHallReq::decode(body).unwrap_or_default();
                let created_guid = self.create_hall(
                    player_uid,
                    player_nickname,
                    req.beyond_hall_id,
                    req.version,
                    req.auth_mode,
                    req.beyond_hall_guid,
                    req.hall_tag_id_list,
                    req.hall_desc,
                );
                let Some(guid) = created_guid else {
                    let rsp = ef::BeyondCreateHallRsp {
                        retcode: 20001,
                        created_hall_guid: 0,
                        beyond_hall_flag: false,
                    };
                    return Some(vec![(bh::BEYOND_CREATE_HALL_RSP, rsp.encode_to_vec())]);
                };

                let mut out = vec![(
                    bh::BEYOND_CREATE_HALL_RSP,
                    ef::BeyondCreateHallRsp {
                        retcode: 0,
                        created_hall_guid: guid,
                        beyond_hall_flag: true,
                    }
                    .encode_to_vec(),
                )];
                out.push((
                    bh::BEYOND_HALL_ROOM_CARD_CHANGE_NOTIFY,
                    bh::BeyondHallRoomCardChangeNotify {
                        max_value: self.room_cards,
                        cur_value: self.room_cards,
                        recover_time: 0,
                    }
                    .encode_to_vec(),
                ));
                let (briefs, owners) = self.build_hall_list_payloads(
                    player_uid,
                    player_nickname,
                    player_signature,
                    player_avatar_id,
                    player_namecard_id,
                );
                out.push((
                    bh::BEYOND_HALL_LIST_UPDATE_RSP,
                    bh::BeyondHallListUpdateRsp {
                        retcode: 0,
                        hall_brief_list: briefs,
                        owner_social_list: owners,
                    }
                    .encode_to_vec(),
                ));
                Some(out)
            }

            bh::HALL_PASSCODE_REQ => {
                let req = bh::HallPasscodeReq::decode(body).unwrap_or_default();
                let res = self.join_hall(
                    player_uid,
                    req.hall_guid,
                    (req.hall_passcode != 0).then_some(req.hall_passcode),
                );
                let mut out = Vec::new();
                match res {
                    Ok(guid) => {
                        out.push((
                            bh::UGC_ENTERING_HALL_RSP,
                            bh::UgcEnteringHallRsp { retcode: 0 }.encode_to_vec(),
                        ));
                        if let Some(hall) = self.halls.get(&guid) {
                            out.push((
                                bh::BEYOND_HALL_INFO_NOTIFY,
                                bh::BeyondHallInfoNotify {
                                    hall_info: Some(self.build_hall_full_info(hall)),
                                }
                                .encode_to_vec(),
                            ));
                        }
                    }
                    Err(code) => {
                        out.push((
                            bh::UGC_ENTERING_HALL_RSP,
                            bh::UgcEnteringHallRsp { retcode: code }.encode_to_vec(),
                        ));
                        out.push((
                            bh::BEYOND_PRIVATE_HALL_PASSWORD_RSP,
                            bh::BeyondPrivateHallPasswordRsp { retcode: code }.encode_to_vec(),
                        ));
                    }
                }
                Some(out)
            }

            bh::INVITATION_JOIN_REQ => {
                let req = bh::InvitationJoinReq::decode(body).unwrap_or_default();
                let retcode = match self.join_hall(player_uid, req.hall_guid, None) {
                    Ok(_) => 0,
                    Err(c) => c,
                };
                let mut out = vec![(
                    bh::UGC_ENTERING_HALL_RSP,
                    bh::UgcEnteringHallRsp { retcode }.encode_to_vec(),
                )];
                if retcode == 0 {
                    if let Some(hall) = self.active_hall() {
                        out.push((
                            bh::BEYOND_HALL_INFO_NOTIFY,
                            bh::BeyondHallInfoNotify {
                                hall_info: Some(self.build_hall_full_info(hall)),
                            }
                            .encode_to_vec(),
                        ));
                    }
                }
                Some(out)
            }

            bh::BEYOND_RAND_REQ | bh::BEYOND_ENTER_RANDOM_PUBLIC_HALL_REQ => {
                let retcode = match self.join_hall(player_uid, OPEN_LOBBY_GUID, None) {
                    Ok(_) => 0,
                    Err(c) => c,
                };
                let mut out = vec![(
                    bh::BEYOND_ENTER_RANDOM_PUBLIC_HALL_RSP,
                    bh::BeyondEnterRandomPublicHallRsp { retcode }.encode_to_vec(),
                )];
                if retcode == 0 {
                    if let Some(hall) = self.active_hall() {
                        out.push((
                            bh::BEYOND_HALL_INFO_NOTIFY,
                            bh::BeyondHallInfoNotify {
                                hall_info: Some(self.build_hall_full_info(hall)),
                            }
                            .encode_to_vec(),
                        ));
                    }
                }
                Some(out)
            }

            bh::DOWNLOAD_BEYOND_CHECK_REQ => {
                let req = ef::DownloadBeyondCheckReq::decode(body).ok()?;
                let target_guid = if req.dungeon_guid != 0 && self.halls.contains_key(&req.dungeon_guid) {
                    req.dungeon_guid
                } else {
                    OPEN_LOBBY_GUID
                };
                let retcode = match self.join_hall(player_uid, target_guid, None) {
                    Ok(_) => 0,
                    Err(c) => c,
                };
                let mut out = vec![
                    (
                        bh::DOWNLOAD_BEYOND_CHECK_RSP,
                        ef::DownloadBeyondCheckRsp {
                            retcode,
                            dungeon_guid: req.dungeon_guid,
                            timestamp: req.timestamp,
                            is_interrupt: req.is_interrupt,
                        }
                        .encode_to_vec(),
                    ),
                    (
                        bh::UGC_ENTERING_HALL_RSP,
                        bh::UgcEnteringHallRsp { retcode }.encode_to_vec(),
                    ),
                ];
                if retcode == 0 {
                    if let Some(hall) = self.active_hall() {
                        out.push((
                            bh::BEYOND_HALL_INFO_NOTIFY,
                            bh::BeyondHallInfoNotify {
                                hall_info: Some(self.build_hall_full_info(hall)),
                            }
                            .encode_to_vec(),
                        ));
                    }
                }
                Some(out)
            }

            bh::BEYOND_MATCH_DOWNLOAD_ENTER_REQ => {
                let req = bh::BeyondMatchDownloadEnterReq::decode(body).ok()?;
                let target_guid = if req.dungeon_guid != 0 {
                    req.dungeon_guid
                } else {
                    OPEN_LOBBY_GUID
                };
                let retcode = match self.join_hall(player_uid, target_guid, None) {
                    Ok(_) => 0,
                    Err(c) => c,
                };
                let mut out = vec![(
                    bh::UGC_ENTERING_HALL_RSP,
                    bh::UgcEnteringHallRsp { retcode }.encode_to_vec(),
                )];
                if retcode == 0 {
                    if let Some(hall) = self.active_hall() {
                        out.push((
                            bh::BEYOND_HALL_INFO_NOTIFY,
                            bh::BeyondHallInfoNotify {
                                hall_info: Some(self.build_hall_full_info(hall)),
                            }
                            .encode_to_vec(),
                        ));
                    }
                }
                Some(out)
            }

            bh::BEYOND_MATCH_REFUSE_REQ => Some(Vec::new()),

            bh::BEYOND_HALL_LIST_UPDATE_REQ => {
                let (briefs, owners) = self.build_hall_list_payloads(
                    player_uid,
                    player_nickname,
                    player_signature,
                    player_avatar_id,
                    player_namecard_id,
                );
                Some(vec![
                    (
                        bh::BEYOND_HALL_LIST_UPDATE_RSP,
                        bh::BeyondHallListUpdateRsp {
                            retcode: 0,
                            hall_brief_list: briefs.clone(),
                            owner_social_list: owners.clone(),
                        }
                        .encode_to_vec(),
                    ),
                    (
                        bh::BEYOND_HALL_CONTEXT_DATA_UPDATE_RSP,
                        bh::BeyondHallContextDataUpdateRsp {
                            owner_social_list: owners,
                            hall_brief_list: briefs,
                            retcode: 0,
                        }
                        .encode_to_vec(),
                    ),
                ])
            }
            bh::BEYOND_ROOM_SEARCH_REQ | bh::BEYOND_ROOM_SEARCH_INSIDE_REQ => {
                let (briefs, owners) = self.build_hall_list_payloads(
                    player_uid,
                    player_nickname,
                    player_signature,
                    player_avatar_id,
                    player_namecard_id,
                );
                Some(vec![
                    (
                        bh::BEYOND_HALL_ROOM_SEARCH_RSP,
                        bh::BeyondHallRoomSearchRsp { retcode: 0 }.encode_to_vec(),
                    ),
                    (
                        bh::BEYOND_HALL_LIST_UPDATE_RSP,
                        bh::BeyondHallListUpdateRsp {
                            retcode: 0,
                            hall_brief_list: briefs.clone(),
                            owner_social_list: owners.clone(),
                        }
                        .encode_to_vec(),
                    ),
                    (
                        bh::BEYOND_HALL_CONTEXT_DATA_UPDATE_RSP,
                        bh::BeyondHallContextDataUpdateRsp {
                            owner_social_list: owners,
                            hall_brief_list: briefs,
                            retcode: 0,
                        }
                        .encode_to_vec(),
                    ),
                ])
            }

            bh::BEYOND_HALL_DATA_BATCH_UPDATE_REQ => {
                let req = ef::BeyondHallDataBatchUpdateReq::decode(body).unwrap_or_default();
                let mut briefs = Vec::new();
                let mut owners = Vec::new();
                let mut seen_owners = Vec::new();
                let mut invalid = Vec::new();

                if req.beyond_hall_guid_list.is_empty() {
                    let (b, o) = self.build_hall_list_payloads(
                        player_uid,
                        player_nickname,
                        player_signature,
                        player_avatar_id,
                        player_namecard_id,
                    );
                    briefs = b;
                    owners = o;
                } else {
                    for guid in req.beyond_hall_guid_list {
                        if let Some(hall) = self.halls.get(&guid) {
                            briefs.push(Self::build_hall_brief(hall));
                            if !seen_owners.contains(&hall.owner_uid) {
                                seen_owners.push(hall.owner_uid);
                                owners.push(self.build_social_info(
                                    hall.owner_uid,
                                    player_uid,
                                    player_nickname,
                                    player_signature,
                                    player_avatar_id,
                                    player_namecard_id,
                                ));
                            }
                        } else {
                            invalid.push(guid);
                        }
                    }
                }
                Some(vec![(
                    bh::BEYOND_HALL_DATA_BATCH_UPDATE_RSP,
                    bh::FullBeyondHallDataBatchUpdateRsp {
                        hall_brief_list: briefs,
                        retcode: 0,
                        owner_social_list: owners,
                        invalid_hall_guid_list: invalid,
                    }
                    .encode_to_vec(),
                )])
            }

            bh::BEYOND_ENTERING_DATA_REQ => {
                let req = bh::BeyondEnteringDataReq::decode(body).ok()?;
                let target_guid = if req.hall_guid != 0 {
                    req.hall_guid
                } else {
                    OPEN_LOBBY_GUID
                };
                let retcode = match self.join_hall(player_uid, target_guid, None) {
                    Ok(_) => 0,
                    Err(c) => c,
                };
                Some(vec![(
                    bh::BEYOND_ENTERING_DATA_RSP,
                    bh::BeyondEnteringDataRsp {
                        retcode,
                        hall_guid: target_guid,
                        param: req.param,
                    }
                    .encode_to_vec(),
                )])
            }

            bh::BEYOND_HALL_RETURN_TO_TEYVAT_REQ => {
                ef::BeyondHallReturnToTeyvatReq::decode(body).ok()?;
                self.leave_hall(player_uid);
                Some(Vec::new())
            }
            bh::BEYOND_WORLD_QUIT_REQ | bh::BEYOND_GO_BACK_LAST_AVAILABLE_SCENE_REQ => {
                let mut out = Vec::new();
                let editing = self.in_edit_mode;
                if self.leave_hall(player_uid) && !editing {
                    out.push((
                        bh::HALL_KICK_NOTIFY,
                        bh::BeyondHallKickNotify { reason: 2 }.encode_to_vec(),
                    ));
                }
                out.push((bh::BACK_MY_WORLD_RSP, bf::BackMyWorldRsp { retcode: 0 }.encode_to_vec()));
                Some(out)
            }
            bh::BACK_MY_WORLD_REQ if self.is_in_hall() || self.in_edit_mode => {
                let mut out = Vec::new();
                let editing = self.in_edit_mode;
                if self.leave_hall(player_uid) && !editing {
                    out.push((
                        bh::HALL_KICK_NOTIFY,
                        bh::BeyondHallKickNotify { reason: 2 }.encode_to_vec(),
                    ));
                }
                out.push((bh::BACK_MY_WORLD_RSP, bf::BackMyWorldRsp { retcode: 0 }.encode_to_vec()));
                Some(out)
            }
            bh::HALL_PLAYER_LEAVE_REQ => {
                let req = bh::HallPlayerLeaveReq::decode(body).ok()?;
                let mut out = vec![(bh::BEYOND_HALL_LEAVE_RSP, Vec::new())];
                let mut retcode = -1;
                if req.target_uid == 0 || req.target_uid == player_uid {
                    if self.leave_hall(player_uid) {
                        retcode = 0;
                    }
                } else if let Some(hall) = self.active_hall_mut().filter(|hall| {
                    (hall.owner_uid == player_uid || hall.admin_uids.contains(&player_uid))
                        && req.target_uid != hall.owner_uid
                }) {
                    retcode = 0;
                    hall.member_uids.retain(|&uid| uid != req.target_uid);
                    hall.admin_uids.retain(|&uid| uid != req.target_uid);
                    out.push((
                        bh::BEYOND_HALL_MEMBER_NOTIFY,
                        Self::build_hall_member_notify(hall).encode_to_vec(),
                    ));
                }
                out[0].1 = bh::BeyondHallLeaveRsp { retcode }.encode_to_vec();
                Some(out)
            }

            bh::BEYOND_HALL_CHANGE_AUTH_MODE_REQ => {
                let req = ef::BeyondHallChangeAuthModeReq::decode(body).ok()?;
                let can_change = self.active_hall().is_some_and(|hall| hall.owner_uid == player_uid);
                let mut out = vec![(
                    bh::BEYOND_HALL_CHANGE_AUTH_MODE_RSP,
                    ef::BeyondHallChangeAuthModeRsp {
                        hall_passcode: req.hall_passcode,
                        retcode: if can_change { 0 } else { -1 },
                        auth_mode: req.auth_mode,
                    }
                    .encode_to_vec(),
                )];
                if let Some(hall) = self.active_hall_mut().filter(|_| can_change) {
                    hall.auth_mode = req.auth_mode;
                    hall.passcode = req.hall_passcode;
                    let guid = hall.hall_guid;
                    out.push((
                        bh::BEYOND_HALL_CHANGE_AUTH_MODE_NOTIFY,
                        bh::BeyondHallChangeAuthModeNotify {
                            auth_mode: req.auth_mode,
                            hall_guid: guid,
                        }
                        .encode_to_vec(),
                    ));
                    out.push((
                        bh::BEYOND_HALL_PASSWORD_NOTIFY,
                        bh::BeyondHallPasswordNotify {
                            hall_guid: guid,
                            passcode: req.hall_passcode,
                        }
                        .encode_to_vec(),
                    ));
                }
                Some(out)
            }
            bh::BEYOND_HALL_CHANGE_TAGS_REQ => {
                let req = ef::BeyondHallChangeTagsReq::decode(body).ok()?;
                let can_change = self.active_hall().is_some_and(|hall| hall.owner_uid == player_uid);
                let mut out = vec![(
                    bh::BEYOND_HALL_CHANGE_TAGS_RSP,
                    ef::BeyondHallChangeTagsRsp {
                        tag_list: req.tag_list.clone(),
                        retcode: if can_change { 0 } else { -1 },
                    }
                    .encode_to_vec(),
                )];
                if let Some(hall) = self.active_hall_mut().filter(|_| can_change) {
                    hall.tags = req.tag_list.clone();
                    out.push((
                        bh::BEYOND_HALL_CHANGE_TAGS_NOTIFY,
                        bh::BeyondHallChangeTagsNotify {
                            tag_list: req.tag_list,
                            hall_guid: hall.hall_guid,
                        }
                        .encode_to_vec(),
                    ));
                }
                Some(out)
            }
            bh::BEYOND_HALL_CHANGE_BGM_REQ => {
                let req = ef::BeyondHallChangeBgmReq::decode(body).ok()?;
                let changed = self.change_hall_bgm(player_uid, req.bgm_id);
                let mut out = vec![(
                    bh::BEYOND_HALL_CHANGE_BGM_RSP,
                    ef::BeyondHallChangeBgmRsp {
                        retcode: if changed { 0 } else { -1 },
                        bgm_id: req.bgm_id,
                    }
                    .encode_to_vec(),
                )];
                if !self.in_edit_mode
                    && let Some(hall) = self.active_hall().filter(|_| changed)
                {
                    out.push((
                        bh::BEYOND_HALL_CHANGE_BGM_NOTIFY,
                        bh::BeyondHallChangeBgmNotify {
                            hall_guid: hall.hall_guid,
                            bgm_id: req.bgm_id,
                        }
                        .encode_to_vec(),
                    ));
                }
                Some(out)
            }
            bh::BEYOND_BGM_ID_REQ => {
                let req = ef::BeyondBgmIdReq::decode(body).ok()?;
                let changed = self.change_hall_bgm(player_uid, req.bgm_id);
                let mut out = vec![(
                    bh::BEYOND_HALL_CHANGE_BGM_ALT_RSP,
                    ef::BeyondHallChangeBgmAltRsp {
                        retcode: if changed { 0 } else { -1 },
                        bgm_id: req.bgm_id,
                    }
                    .encode_to_vec(),
                )];
                if !self.in_edit_mode
                    && let Some(hall) = self.active_hall().filter(|_| changed)
                {
                    out.push((
                        bh::BEYOND_HALL_CHANGE_BGM_NOTIFY,
                        bh::BeyondHallChangeBgmNotify {
                            hall_guid: hall.hall_guid,
                            bgm_id: req.bgm_id,
                        }
                        .encode_to_vec(),
                    ));
                }
                Some(out)
            }
            bh::BEYOND_HALL_CHANGE_DESC_REQ => {
                let req = bh::BeyondHallChangeDescReq::decode(body).ok()?;
                let can_change = self.active_hall().is_some_and(|hall| hall.owner_uid == player_uid);
                let mut out = vec![(
                    bh::BEYOND_HALL_CHANGE_DESC_RSP,
                    bh::BeyondHallChangeDescRsp {
                        hall_desc: req.hall_desc.clone(),
                        retcode: if can_change { 0 } else { -1 },
                    }
                    .encode_to_vec(),
                )];
                if let Some(hall) = self.active_hall_mut().filter(|_| can_change) {
                    hall.hall_desc = req.hall_desc.clone();
                    out.push((
                        bh::BEYOND_HALL_CHANGE_DESC_NOTIFY,
                        bh::BeyondHallChangeDescNotify {
                            hall_desc: req.hall_desc,
                            hall_guid: hall.hall_guid,
                        }
                        .encode_to_vec(),
                    ));
                }
                Some(out)
            }
            bh::HALL_PLAYER_ADMIN_REQ => {
                let req = bh::HallPlayerAdminReq::decode(body).unwrap_or_default();
                let mut out = Vec::new();
                if let Some(hall) = self.active_hall_mut() {
                    if req.is_add {
                        if !hall.admin_uids.contains(&req.player_uid) {
                            hall.admin_uids.push(req.player_uid);
                        }
                    } else if req.player_uid != hall.owner_uid {
                        hall.admin_uids.retain(|&u| u != req.player_uid);
                    }
                    out.push((
                        bh::BEYOND_HALL_MEMBER_NOTIFY,
                        Self::build_hall_member_notify(hall).encode_to_vec(),
                    ));
                    out.push((
                        bh::BEYOND_HALL_ADMIN_LIST_NOTIFY,
                        bh::BeyondHallAdminListNotify {
                            admin_uid_list: hall.admin_uids.clone(),
                            hall_guid: hall.hall_guid,
                        }
                        .encode_to_vec(),
                    ));
                }
                Some(out)
            }
            bh::BEYOND_CHANGE_HALL_AVATAR_REQ => {
                let req = ef::BeyondChangeHallAvatarReq::decode(body).unwrap_or_default();
                if req.beyond_hall_guid != 0 {
                    self.hall_avatar_guid = req.beyond_hall_guid;
                }
                let mut out = vec![(
                    bh::BEYOND_CHANGE_HALL_AVATAR_RSP,
                    ef::BeyondChangeHallAvatarRsp {
                        retcode: 0,
                        beyond_hall_guid: self.hall_avatar_guid,
                    }
                    .encode_to_vec(),
                )];
                if let Some(hall) = self.active_hall() {
                    out.push((
                        bh::BEYOND_HALL_MANEKIN_SYNC_NOTIFY,
                        bh::BeyondHallManekinSyncNotify {
                            manekin_list: Vec::new(),
                            hall_guid: hall.hall_guid,
                        }
                        .encode_to_vec(),
                    ));
                }
                Some(out)
            }

            bh::HALL_EDITMODE_SWITCH_REQ => {
                let req = bh::HallEditmodeSwitchReq::decode(body).ok()?;
                let scene = self.enter_edit_mode(player_uid, req.hall_config_id, req.archive_index);
                Some(vec![(
                    bh::BEYOND_HALL_REPLACE_WITH_TEMPLATE_RSP,
                    bh::BeyondHallReplaceWithTemplateRsp {
                        retcode: if scene.is_some() { 0 } else { -1 },
                    }
                    .encode_to_vec(),
                )])
            }
            bh::HALL_MGT_EDIT_REQ => {
                let req = bh::HallMgtEditReq::decode(body).unwrap_or_default();
                Some(
                    self.enter_edit_mode(player_uid, 0, req.archive_index)
                        .map(|scene_id| self.scene_enter_hall_packets(scene_id))
                        .unwrap_or_default(),
                )
            }
            bh::HALL_MGT_CLEAR_REQ => {
                let req = bh::HallMgtClearReq::decode(body).unwrap_or_default();
                self.archives.remove(&req.archive_index);
                self.archive_covers.remove(&req.archive_index);
                Some(vec![
                    (
                        bh::HALL_ARCHIVE_CLEAR_RSP,
                        bh::HallArchiveClearRsp {
                            retcode: 0,
                            archive_index: req.archive_index,
                        }
                        .encode_to_vec(),
                    ),
                    (
                        bh::BEYOND_PRIVATE_HALL_BRIEF_UPDATE_NOTIFY,
                        self.build_private_hall_brief_notify().encode_to_vec(),
                    ),
                ])
            }
            bh::HALL_MGT_CREATE_REQ => {
                let req = bh::HallMgtCreateReq::decode(body).unwrap_or_default();
                self.archive_covers.insert(req.archive_index, req.url.clone());
                Some(vec![
                    (
                        bh::HALL_COVER_SAVE_RSP,
                        bh::HallCoverSaveRsp {
                            archive_index: req.archive_index,
                            retcode: 0,
                            url: req.url,
                        }
                        .encode_to_vec(),
                    ),
                    (
                        bh::BEYOND_PRIVATE_HALL_BRIEF_UPDATE_NOTIFY,
                        self.build_private_hall_brief_notify().encode_to_vec(),
                    ),
                ])
            }
            bh::HALL_SAVE_ARCHIVE_REQ => {
                let req = bh::HallSaveArchiveReq::decode(body).unwrap_or_default();
                let saved = req.archive_data.and_then(|mut archive| {
                    let edit = self.editing_archive.as_mut()?;
                    let info = archive.basic_info.as_mut()?;
                    let expected = edit.archive.basic_info.as_ref()?;
                    let layout = archive.layout.as_ref()?;
                    if info.hall_config_id != expected.hall_config_id || !valid_hall_layout(layout) {
                        return None;
                    }
                    info.archive_index = edit.slot;
                    let scene_id = edit.scene_id;
                    edit.archive = archive.clone();
                    self.archives.insert(edit.slot, archive.clone());
                    self.archives_initialized = true;
                    Some((archive, scene_id))
                });
                let Some((archive, scene_id)) = saved else {
                    return Some(vec![(
                        bh::HALL_EDITMODE_SAVE_RSP,
                        bh::HallEditmodeSaveRsp { retcode: -1 }.encode_to_vec(),
                    )]);
                };
                Some(vec![
                    (
                        bh::HALL_EDITMODE_SAVE_RSP,
                        bh::HallEditmodeSaveRsp { retcode: 0 }.encode_to_vec(),
                    ),
                    (
                        bh::HALL_EDIT_ARCHIVE_NOTIFY,
                        bh::HallEditArchiveNotify {
                            archive_data: Some(archive),
                            scene_id,
                        }
                        .encode_to_vec(),
                    ),
                    (
                        bh::BEYOND_PRIVATE_HALL_BRIEF_UPDATE_NOTIFY,
                        self.build_private_hall_brief_notify().encode_to_vec(),
                    ),
                ])
            }
            bh::EDITMODE_SETUP_REQ => {
                let req = ef::EditmodeSetupReq::decode(body).ok()?;
                let edit_scene = self
                    .editing_archive
                    .as_ref()
                    .map(|edit| edit.slot)
                    .filter(|_| req.config_id != 0)
                    .and_then(|slot| self.enter_edit_mode(player_uid, req.config_id, slot));
                let preset_archive = edit_scene
                    .and(self.editing_archive.as_ref())
                    .map(|edit| edit.archive.clone());
                Some(vec![(
                    bh::EDITMODE_SETUP_RSP,
                    bh::FullEditmodeSetupRsp {
                        retcode: if edit_scene.is_some() { 0 } else { -1 },
                        preset_id: req.config_id,
                        archive_data: preset_archive,
                    }
                    .encode_to_vec(),
                )])
            }
            bh::BEYOND_HALL_DEPLOY_REQ => {
                let previous_hall = self.editing_archive.as_ref().map(|edit| edit.previous_hall_guid);
                let archive = if let Some(edit) = &self.editing_archive {
                    self.archives.get(&edit.slot)
                } else {
                    self.active_hall()
                        .and_then(|hall| self.archives.get(&hall.archive_index))
                };
                let scene = archive.and_then(|archive| {
                    let id = archive.basic_info.as_ref()?.hall_config_id;
                    with_hall_resources(|r| r.find_hall(id).map(|hall| hall.main_scene_id)).flatten()
                });
                let mut out = vec![(
                    bh::BEYOND_HALL_DEPLOY_NOTIFY,
                    ef::BeyondHallDeployNotify {
                        scene_id: scene.unwrap_or(0),
                        is_open: scene.is_some(),
                    }
                    .encode_to_vec(),
                )];
                if let Some(previous_hall) = previous_hall {
                    if let Some(guid) = previous_hall
                        && self.join_hall(player_uid, guid, None).is_ok()
                    {
                    } else {
                        self.leave_hall(player_uid);
                    }
                    return Some(out);
                }
                if let Some((scene_id, archive)) = scene.zip(archive) {
                    out.push((
                        bh::HALL_PLAY_ARCHIVE_NOTIFY,
                        bh::HallPlayArchiveNotify {
                            scene_id,
                            archive_data: Some(archive.clone()),
                        }
                        .encode_to_vec(),
                    ));
                }
                Some(out)
            }

            bh::BEYOND_CHAT_REQ => {
                let req = bh::FullBeyondChatReq::decode(body).unwrap_or_default();
                let index = req.index.or_else(|| {
                    Some(bh::BeyondChatIndex {
                        channel_type: protocol_constants().chat_channel_hall as i32,
                        type_guid: self.active_hall_guid.unwrap_or(OPEN_LOBBY_GUID),
                    })
                });
                let mut out = vec![(
                    bh::BEYOND_CHAT_RSP,
                    bh::FullBeyondChatRsp {
                        index: index.clone(),
                        retcode: 0,
                        cd: 0,
                        msg_guid: 0,
                    }
                    .encode_to_vec(),
                )];
                if let Some(chat_info) = req.chat_info {
                    out.push((
                        bh::BEYOND_CHAT_NOTIFY,
                        bh::BeyondChatNotify {
                            index,
                            chat_info: Some(chat_info),
                        }
                        .encode_to_vec(),
                    ));
                }
                Some(out)
            }

            bh::HALL_REQ => {
                let _ = ef::HallReq::decode(body);
                Some(vec![(bh::HALL_RSP, ef::HallRsp { retcode: 0 }.encode_to_vec())])
            }
            bh::HALL_TARGET_UID_REQ => {
                let req = bh::HallTargetUidReq::decode(body).unwrap_or_default();
                let mut out = vec![(
                    bh::BEYOND_ENTERING_INVITE_FAILTIPS_RSP,
                    bh::BeyondEnteringInviteFailtipsRsp { retcode: 0 }.encode_to_vec(),
                )];
                if req.hall_guid != 0 {
                    if let Some(hall) = self.halls.get(&req.hall_guid) {
                        out.push((
                            bh::BEYOND_HALL_MESSAGE_GET_RSP,
                            bh::FullBeyondHallMessageGetRsp {
                                retcode: 0,
                                owner_social_info: Some(self.build_social_info(
                                    hall.owner_uid,
                                    player_uid,
                                    player_nickname,
                                    player_signature,
                                    player_avatar_id,
                                    player_namecard_id,
                                )),
                                hall_brief_info: Some(Self::build_hall_brief(hall)),
                            }
                            .encode_to_vec(),
                        ));
                    }
                }
                Some(out)
            }
            bh::HALL_REPLY_INVITE_REQ => {
                let req = bh::HallReplyInviteReq::decode(body).unwrap_or_default();
                let mut out = Vec::new();
                if req.is_agree {
                    let _ = self.join_hall(player_uid, OPEN_LOBBY_GUID, None);
                }
                out.push((
                    bh::UGC_ENTERING_HALL_RSP,
                    bh::UgcEnteringHallRsp { retcode: 0 }.encode_to_vec(),
                ));
                Some(out)
            }
            bh::HALL_GUID_REQ => {
                let req = bh::HallGuidReq::decode(body).unwrap_or_default();
                Some(vec![(
                    bh::HALL_COMPLAINT_RSP,
                    bh::HallComplaintRsp {
                        hall_guid: req.hall_guid,
                        param: req.param_a,
                        retcode: 0,
                    }
                    .encode_to_vec(),
                )])
            }

            bh::GET_BEYOND_PLAYER_SOCIAL_INFO_REQ => {
                let req = bf::GetBeyondPlayerSocialInfoReq::decode(body).unwrap_or_default();
                let uids = if req.player_uid_list.is_empty() {
                    vec![player_uid]
                } else {
                    req.player_uid_list
                };
                let list = uids
                    .into_iter()
                    .map(|uid| {
                        self.build_social_info(
                            uid,
                            player_uid,
                            player_nickname,
                            player_signature,
                            player_avatar_id,
                            player_namecard_id,
                        )
                    })
                    .collect();
                Some(vec![(
                    bh::GET_BEYOND_PLAYER_SOCIAL_INFO_RSP,
                    bh::FullGetBeyondPlayerSocialInfoRsp {
                        retcode: 0,
                        beyond_player_social_info_list: list,
                        invalid_player_uid_list: Vec::new(),
                        param: req.param,
                    }
                    .encode_to_vec(),
                )])
            }
            bh::GET_BEYOND_PLAYER_INFO_REQ => {
                let req = ef::GetBeyondPlayerInfoReq::decode(body).unwrap_or_default();
                let uids = if req.player_uid_list.is_empty() {
                    vec![player_uid]
                } else {
                    req.player_uid_list
                };
                let list = uids
                    .into_iter()
                    .map(|uid| self.build_player_info(uid, player_uid))
                    .collect();
                Some(vec![(
                    bh::GET_BEYOND_PLAYER_INFO_RSP,
                    bh::FullGetBeyondPlayerInfoRsp {
                        retcode: 0,
                        beyond_player_info: list,
                        reason: req.reason,
                    }
                    .encode_to_vec(),
                )])
            }
            bh::GET_BEYOND_PLAYER_DETAIL_REQ => {
                let req = ef::GetBeyondPlayerDetailReq::decode(body).unwrap_or_default();
                let uids = if req.player_uid_list.is_empty() {
                    vec![player_uid]
                } else {
                    req.player_uid_list
                };
                let list = uids
                    .into_iter()
                    .map(|uid| bh::BeyondPlayerDetail {
                        beyond_player_social_info: Some(self.build_social_info(
                            uid,
                            player_uid,
                            player_nickname,
                            player_signature,
                            player_avatar_id,
                            player_namecard_id,
                        )),
                        last_online_time: 1_760_000_000,
                        recommend_level_guid_list: Vec::new(),
                        costume_info_list: Vec::new(),
                    })
                    .collect();
                Some(vec![(
                    bh::GET_BEYOND_PLAYER_DETAIL_RSP,
                    bh::FullGetBeyondPlayerDetailRsp {
                        beyond_player_detail_list: list,
                        param: req.param,
                        retcode: 0,
                        invalid_player_uid_list: Vec::new(),
                    }
                    .encode_to_vec(),
                )])
            }
            bh::BEYOND_PROFILE_TAG_LIST_UPDATE_REQ => {
                let req = bh::FullBeyondProfileTagListUpdateReq::decode(body).unwrap_or_default();
                self.profile_tags = req.profile_tag_list.clone();
                let tag_ids: Vec<u32> = self.profile_tags.iter().map(|t| t.tag_id).collect();
                Some(vec![
                    (
                        bh::BEYOND_PROFILE_TAG_LIST_UPDATE_RSP,
                        bh::FullBeyondProfileTagListUpdateRsp {
                            profile_tag_list: self.profile_tags.clone(),
                            retcode: 0,
                        }
                        .encode_to_vec(),
                    ),
                    (
                        bh::BEYOND_PROFILE_TAG_LIST_NOTIFY,
                        bh::BeyondProfileTagListNotify {
                            profile_tag_list: self.profile_tags.clone(),
                            tag_list: tag_ids,
                        }
                        .encode_to_vec(),
                    ),
                ])
            }
            bh::PLAYER_SOCIAL_BEYOND_REQ => {
                let req = bh::PlayerSocialBeyondReq::decode(body).unwrap_or_default();
                self.is_enter_edit_mode = req.is_enter_edit_mode;
                Some(vec![(
                    bh::BEYOND_PLAYER_SOCIAL_CONFIG_NOTIFY,
                    bh::BeyondPlayerSocialConfigNotify {
                        stranger_chat_setting: self.stranger_chat_setting.clone(),
                        is_enter_edit_mode: self.is_enter_edit_mode,
                        is_public: true,
                    }
                    .encode_to_vec(),
                )])
            }
            bh::GET_BEYOND_ACTIVITY_INFO_REQ => {
                let req = ef::GetBeyondActivityInfoReq::decode(body).unwrap_or_default();
                let list: Vec<bh::BeyondActivityInfo> = with_hall_resources(|r| {
                    r.activity_schedules
                        .iter()
                        .filter(|a| {
                            req.activity_id_list.is_empty() || req.activity_id_list.contains(&a.activity_id)
                        })
                        .map(|a| bh::BeyondActivityInfo {
                            is_finished: false,
                            end_time: FAR_FUTURE_END_TIME,
                            is_starting: true,
                            activity_id: a.activity_id,
                            taken_reward_list: Vec::new(),
                            activity_type: 1,
                            schedule_id: a.schedule_id,
                            begin_time: 1_735_689_600,
                            is_common_content_closed: false,
                            first_day_start_time: 1_735_689_600,
                        })
                        .collect()
                })
                .unwrap_or_default();
                Some(vec![(
                    bh::GET_BEYOND_ACTIVITY_INFO_RSP,
                    bh::FullGetBeyondActivityInfoRsp {
                        activity_info_list: list,
                        retcode: 0,
                    }
                    .encode_to_vec(),
                )])
            }

            _ => None,
        }
    }

    pub fn handle_chat_command(&mut self, text: &str, player_uid: u32, player_nickname: &str) -> Option<String> {
        let trimmed = text.trim();
        let rest = trimmed
            .strip_prefix("/hall")
            .or_else(|| trimmed.strip_prefix("/lobby"))?;
        if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
            return None;
        }
        self.ensure_initialized();
        let mut parts = rest.split_whitespace();
        let sub = parts.next().unwrap_or("open");
        match sub {
            "open" | "public" | "join" => {
                let target_guid = parts
                    .next()
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(OPEN_LOBBY_GUID);
                match self.join_hall(player_uid, target_guid, None) {
                    Ok(guid) => {
                        let scene_id = self.halls.get(&guid).map_or(0, |h| h.main_scene_id);
                        Some(format!("guid={guid} scene={scene_id}"))
                    }
                    Err(code) => Some(format!("{code}")),
                }
            }
            "create" => {
                let req_hall_id = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
                let consts = protocol_constants();
                match self.create_hall(
                    player_uid,
                    player_nickname,
                    req_hall_id,
                    1,
                    consts.auth_mode_freedom as i32,
                    0,
                    Vec::new(),
                    String::new(),
                ) {
                    Some(guid) => {
                        if let Err(code) = self.join_hall(player_uid, guid, None) {
                            return Some(format!("guid={guid} retcode={code}"));
                        }
                        let (hid, sid) = self
                            .halls
                            .get(&guid)
                            .map_or((0, 0), |h| (h.hall_config_id, h.main_scene_id));
                        Some(format!("guid={guid} hall_id={hid} scene={sid}"))
                    }
                    None => Some(String::new()),
                }
            }
            "leave" | "exit" | "back" => {
                self.leave_hall(player_uid);
                Some(String::new())
            }
            "list" => {
                let mut lines = Vec::new();
                for hall in self.halls.values() {
                    let kind = if hall.is_public { "PUBLIC" } else { "PRIVATE" };
                    lines.push(format!(
                        "[{kind}] guid={} hall_id={} scene={} members={}/{}",
                        hall.hall_guid,
                        hall.hall_config_id,
                        hall.main_scene_id,
                        hall.member_uids.len(),
                        hall.max_players
                    ));
                }
                Some(lines.join(" | "))
            }
            _ => Some(String::new()),
        }
    }
}
