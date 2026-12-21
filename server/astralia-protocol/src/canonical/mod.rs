include!("features.rs");
use crate::{ProtocolError, wire_budget};
use astralia_core::domain::Command;
use prost::Message;

pub const TOKEN_REQ: u16 = 409;
pub const TOKEN_RSP: u16 = 27583;
pub const LOGIN_REQ: u16 = 9272;
pub const LOGIN_RSP: u16 = 3566;
pub const PLAYER_DATA_NOTIFY: u16 = 22590;
pub const ENTER_SCENE_NOTIFY: u16 = 8043;
pub const ENTER_SCENE_READY_REQ: u16 = 5948;
pub const ENTER_SCENE_PEER_NOTIFY: u16 = 21877;
pub const ENTER_SCENE_READY_RSP: u16 = 25784;
pub const SCENE_INIT_FINISH_REQ: u16 = 20425;
pub const ENTER_SCENE_INFO_NOTIFY: u16 = 23241;
pub const SCENE_TEAM_UPDATE_NOTIFY: u16 = 28389;
pub const SCENE_INIT_FINISH_RSP: u16 = 28059;
pub const ENTER_SCENE_DONE_REQ: u16 = 28593;
pub const ENTER_SCENE_DONE_RSP: u16 = 23846;
pub const POST_ENTER_SCENE_REQ: u16 = 1673;
pub const POST_ENTER_SCENE_RSP: u16 = 25354;
pub const STORE_BOOTSTRAP_NOTIFY: u16 = 23974;
pub const AVATAR_DATA_NOTIFY: u16 = 24318;
pub const AVATAR_DIE_ANIMATION_END_REQ: u16 = 23328;
pub const AVATAR_DIE_ANIMATION_END_RSP: u16 = 6356;
pub const CLIENT_AI_STATE_NOTIFY: u16 = 23588;
pub const ENTITY_APPEAR_NOTIFY: u16 = 8048;
pub const ENTITY_DISAPPEAR_NOTIFY: u16 = 5057;

pub const SELECT_AVATAR_REQ: u16 = 20117;
pub const SELECT_AVATAR_RSP: u16 = 3651;
pub const ENTITY_MOVE: u16 = 3891;
pub const SCENE_ENTITY_MOVE_NOTIFY: u16 = 29707;
pub const PATHFINDING_ENTER_SCENE_REQ: u16 = 2399;
pub const PATHFINDING_ENTER_SCENE_RSP: u16 = 2385;

#[derive(Clone, PartialEq, Message)]
pub struct PathfindingEnterSceneRequest {
    #[prost(uint32, tag = "1")]
    pub scene: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct PathfindingEnterSceneResponse {
    #[prost(int32, tag = "15")]
    pub retcode: i32,
}
pub const COMBAT_INVOCATIONS: u16 = 4486;
pub const PING_REQ: u16 = 27636;
pub const PING_RSP: u16 = 22875;
pub const SKILL_SUCCEEDED_NOTIFY: u16 = 28112;
pub const CAN_USE_SKILL_NOTIFY: u16 = 28605;
#[derive(Clone, PartialEq, Message)]
pub struct PacketHead {
    #[prost(uint32, tag = "3")]
    pub client_sequence_id: u32,
    #[prost(uint64, tag = "6")]
    pub sent_ms: u64,
}

impl PacketHead {
    pub fn decode_bounded(header: prost::bytes::Bytes) -> Result<Self, ProtocolError> {
        wire_budget::validate(&header, 64)?;
        Ok(Self::decode(header)?)
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct CanUseSkill {
    #[prost(bool, tag = "12")]
    pub can_use: bool,
}
pub const LUA_SHELL_NOTIFY: u16 = 7499;
pub const CLIENT_LOADING_COSTUME_VERIFICATION_NOTIFY: u16 = 28173;
pub const OPEN_STATE_SNAPSHOT_NOTIFY: u16 = 9891;
pub const PLAYER_PROPERTIES_NOTIFY: u16 = 29030;
pub const PROP_PLAYER_RESIN: u32 = 10020;
#[derive(Clone, PartialEq, Message)]
pub struct PlayerPropertiesNotify {
    #[prost(map = "uint32, message", tag = "5")]
    pub properties: std::collections::HashMap<u32, PlayerProperty>,
}
pub fn stamina_notification(current: u32) -> PlayerPropertiesNotify {
    let kind = crate::values::PROP_CURRENT_STAMINA;
    integer_player_property(kind, i64::from(current))
}

pub fn phlogiston_notification(current: f32) -> PlayerPropertiesNotify {
    let clamped = (current.clamp(0.0, 100.0) * 100.).round() as i64;
    integer_player_property(10054, clamped)
}

fn integer_player_property(kind: u32, value: i64) -> PlayerPropertiesNotify {
    PlayerPropertiesNotify {
        properties: [(
            kind,
            PlayerProperty {
                kind,
                integer: value,
                value,
            },
        )]
        .into_iter()
        .collect(),
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct OpenStateSnapshot {
    #[prost(map = "uint32, uint32", tag = "1")]
    pub states: std::collections::HashMap<u32, u32>,
}

pub fn open_state_snapshot() -> OpenStateSnapshot {
    if let Some(res) = profile_resources::loaded()
        && let Some(os) = &res.open_states
        && !os.ids.is_empty()
    {
        let mut states: std::collections::HashMap<u32, u32> =
            os.ids.iter().map(|&id| (id, 1)).collect();
        for &id in &os.disabled_ids {
            states.insert(id, 0);
        }
        states.extend(os.feature_ids.iter().map(|&id| (id, 1)));
        return OpenStateSnapshot { states };
    }
    let states: std::collections::HashMap<u32, u32> =
        [33, 5712, 5713, 5714, 5715, 5716, 5718, 7025, 7204, 7213]
            .into_iter()
            .map(|id| (id, 1))
            .collect();
    OpenStateSnapshot { states }
}

#[derive(Clone, PartialEq, Message)]
pub struct LuaShellNotify {
    #[prost(int32, tag = "9")]
    pub shell_type: i32,
    #[prost(bytes = "bytes", tag = "10")]
    pub payload: prost::bytes::Bytes,
}

const ENTITY_TYPE_SHIFT: u32 = 27;
pub const fn entity_id(kind: u32, instance: u32) -> u32 {
    (kind << ENTITY_TYPE_SHIFT) | instance
}

#[derive(Clone, PartialEq, Message)]
pub struct SkillSucceeded {
    #[prost(uint32, tag = "6")]
    pub skill_id: u32,
    #[prost(uint32, tag = "15")]
    pub caster: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct PingRequest {
    #[prost(uint32, tag = "4")]
    pub client_time: u32,
    #[prost(uint32, tag = "7")]
    pub sequence: u32,
    #[prost(double, optional, tag = "9")]
    pub client_tick_time: Option<f64>,
}

#[derive(Clone, PartialEq, Message)]
pub struct PingResponse {
    #[prost(uint32, tag = "6")]
    pub sequence: u32,
    #[prost(uint32, tag = "9")]
    pub client_time: u32,
    #[prost(int32, tag = "13")]
    pub retcode: i32,
}

#[derive(Clone, PartialEq, Message)]
pub struct SceneEntryProbe {
    #[prost(uint32, tag = "1717")]
    pub template_loading_id: u32,
    #[prost(uint32, tag = "13")]
    pub dungeon: u32,
    #[prost(message, optional, tag = "2")]
    pub position_candidate_a: Option<SceneVector>,
    #[prost(message, optional, tag = "3")]
    pub position_candidate_b: Option<SceneVector>,
    #[prost(uint32, tag = "5")]
    pub token: u32,
    #[prost(uint32, tag = "6")]
    pub world_level: u32,
    #[prost(uint32, repeated, tag = "7")]
    pub scene_tag_id_list: Vec<u32>,
    #[prost(uint32, tag = "11")]
    pub scene: u32,
    #[prost(bool, tag = "12")]
    pub is_first_login_enter_scene: bool,
    #[prost(uint32, tag = "14")]
    pub prev_scene_id: u32,
    #[prost(int32, tag = "15")]
    pub enter_type: i32,
    #[prost(uint32, tag = "10")]
    pub target_uid: u32,
    #[prost(uint64, tag = "8")]
    pub scene_begin_time: u64,
    #[prost(string, tag = "373")]
    pub transaction: String,
    #[prost(uint32, tag = "581")]
    pub world_type: u32,
    #[prost(message, optional, tag = "721")]
    pub rot: Option<SceneVector>,
    #[prost(message, optional, tag = "853")]
    pub player_scene_info: Option<PlayerSceneInfo>,
    #[prost(message, optional, tag = "1245")]
    pub player_scene_entry: Option<PlayerSceneEntry>,
    #[prost(message, optional, tag = "1428")]
    pub restrictions: Option<EmptyMessage>,
    #[prost(uint32, optional, tag = "1620")]
    pub create_player_uid: Option<u32>,
    #[prost(message, optional, tag = "1992")]
    pub map_layer_info: Option<maps::MapLayers>,
}

#[derive(Clone, PartialEq, Message)]
pub struct PlayerSceneInfo {
    #[prost(string, tag = "3")]
    pub name: String,
    #[prost(message, optional, tag = "7")]
    pub dungeon_info: Option<PostBeyondInfo>,
    #[prost(string, tag = "9")]
    pub title: String,
    #[prost(bool, tag = "14")]
    pub is_trial: bool,
}

#[derive(Clone, PartialEq, Message)]
pub struct PostBeyondInfo {
    #[prost(uint64, tag = "1")]
    pub dungeon_guid: u64,
    #[prost(uint32, tag = "2")]
    pub version: u32,
    #[prost(bool, tag = "3")]
    pub flag: bool,
}

#[derive(Clone, PartialEq, Message)]
pub struct PlayerSceneEntry {
    #[prost(bool, tag = "5")]
    pub is_open: bool,
}

#[derive(Clone, PartialEq, Message)]
pub struct SceneVector {
    #[prost(float, tag = "1")]
    pub axis_a: f32,
    #[prost(float, tag = "2")]
    pub axis_b: f32,
    #[prost(float, tag = "3")]
    pub axis_c: f32,
}

impl SceneVector {
    pub fn is_valid_position(&self) -> bool {
        [self.axis_a, self.axis_b, self.axis_c]
            .iter()
            .all(|axis| axis.is_finite() && axis.abs() <= 100_000.0)
    }
}

pub fn spawn_position() -> SceneVector {
    SceneVector {
        axis_a: 2682.8425,
        axis_b: 197.606,
        axis_c: -1642.1592,
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct EntityAppearProbe {
    #[prost(message, repeated, tag = "2")]
    pub entities: Vec<SceneEntityProbe>,
    #[prost(int32, tag = "9")]
    pub vision: i32,
    #[prost(uint32, tag = "15")]
    pub param: u32,
}

pub fn encode_entity_appearance(
    output: &mut prost::bytes::BytesMut,
    head: &PacketHead,
    appear: EntityAppearProbe,
    limits: astralia_core::Limits,
) -> Result<u16, crate::frame::FrameError> {
    #[derive(Clone, PartialEq, Message)]
    struct AlternateAppearance {
        #[prost(int32, tag = "5")]
        vision: i32,
        #[prost(uint32, tag = "6")]
        param: u32,
        #[prost(message, repeated, tag = "10")]
        entities: Vec<SceneEntityProbe>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct SceneAppearance {
        #[prost(uint32, tag = "1")]
        param: u32,
        #[prost(message, repeated, tag = "11")]
        entities: Vec<SceneEntityProbe>,
        #[prost(int32, tag = "12")]
        vision: i32,
    }

    let route = std::env::var("GAME_SERVER_APPEAR_ROUTE");
    if route.is_err() || route.as_deref() == Ok("24227") {
        crate::frame::encode_messages(
            output,
            24227,
            head,
            &SceneAppearance {
                param: appear.param,
                entities: appear.entities,
                vision: appear.vision,
            },
            limits,
        )?;
        Ok(24227)
    } else if route.as_deref() == Ok("3707") {
        crate::frame::encode_messages(
            output,
            3707,
            head,
            &AlternateAppearance {
                vision: appear.vision,
                param: appear.param,
                entities: appear.entities,
            },
            limits,
        )?;
        Ok(3707)
    } else {
        crate::frame::encode_messages(output, ENTITY_APPEAR_NOTIFY, head, &appear, limits)?;
        Ok(ENTITY_APPEAR_NOTIFY)
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct EntityDisappear {
    #[prost(int32, tag = "5")]
    pub vision: i32,
    #[prost(uint32, tag = "7")]
    pub param: u32,
    #[prost(uint32, repeated, tag = "8")]
    pub entities: Vec<u32>,
}

pub const VISION_DIE: i32 = 6;
pub const VISION_PICKUP: i32 = 13;
pub const VISION_REMOVE: i32 = 14;

#[derive(Clone, PartialEq, Message)]
pub struct EntityDeath {
    #[prost(uint32, tag = "7")]
    pub entity: u32,
    #[prost(uint32, tag = "8")]
    pub die_type: u32,
    #[prost(uint32, tag = "11")]
    pub source_entity_id: u32,
    #[prost(uint32, tag = "15")]
    pub state: u32,
}

pub const ENTITY_LIFE_STATE_NOTIFY: u16 = 20915;
pub const AVATAR_LIFE_STATE_NOTIFY: u16 = 29198;
pub const WORLD_PLAYER_DIE_NOTIFY: u16 = 6766;
pub const LIFE_ALIVE: u32 = 1;
pub const LIFE_DEAD: u32 = 2;
pub const FIGHT_CURRENT_HP_DEBTS: u32 = 2004;

#[derive(Clone, PartialEq, Message)]
pub struct AvatarLifeState {
    #[prost(uint32, tag = "1")]
    pub source_entity_id: u32,
    #[prost(uint32, tag = "8")]
    pub state: u32,
    #[prost(uint64, tag = "11")]
    pub avatar_guid: u64,
    #[prost(uint32, tag = "14")]
    pub die_type: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct WorldPlayerDieNotify {
    #[prost(uint32, tag = "2")]
    pub die_type: u32,
    #[prost(uint32, tag = "12")]
    pub uid: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct SelectAvatarRequest {
    #[prost(uint32, tag = "4")]
    pub skill: u32,
    #[prost(uint64, tag = "6")]
    pub guid: u64,
    #[prost(message, optional, tag = "14")]
    pub position: Option<SceneVector>,
}

#[derive(Clone, PartialEq, Message)]
pub struct SelectAvatarResponse {
    #[prost(uint64, tag = "4")]
    pub guid: u64,
    #[prost(int32, tag = "8")]
    pub retcode: i32,
    #[prost(uint32, tag = "11")]
    pub skill: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct SceneEntityBeyondInfo {
    #[prost(uint32, tag = "1")]
    pub entity_beyond_id: u32,
    #[prost(uint64, tag = "5")]
    pub scene_guid: u64,
    #[prost(uint64, tag = "6")]
    pub scene_entity_guid: u64,
}

pub const RELIABLE_TRIGGER_REQ: u16 = 858;

#[derive(Clone, PartialEq, Message)]
pub struct ReliableTriggerReq {
    #[prost(uint32, tag = "2")]
    pub entry_id: u32,
    #[prost(int32, tag = "11")]
    pub option_index: i32,
    #[prost(uint32, tag = "13")]
    pub config_id: u32,
}

impl ReliableTriggerReq {
    pub fn placement(&self) -> u32 {
        if self.config_id != 0 {
            self.config_id
        } else {
            self.entry_id
        }
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct BeyondOptionGadgetDetail {
    #[prost(uint32, tag = "1")]
    pub entry_id: u32,
    #[prost(int32, tag = "2")]
    entity_type: i32,
    #[prost(message, repeated, tag = "3")]
    components: Vec<BeyondOptionComponent>,
    #[prost(uint32, tag = "8")]
    pub gadget_config_id: u32,
    #[prost(message, optional, tag = "10")]
    prefab: Option<BeyondGadgetPrefab>,
    #[prost(message, optional, tag = "11")]
    gadget: Option<BeyondGadgetBase>,
}

impl BeyondOptionGadgetDetail {
    pub fn custom(
        gadget: u32,
        prefab: u32,
        placement: u32,
        scale: SceneVector,
        options: Vec<BeyondOptionRow>,
    ) -> Self {
        const BEYOND_ENTITY_TYPE_GADGET: i32 = 1402;
        const BEYOND_COMP_TYPE_OPTION: i32 = 17;
        const CURRENT_PHASE_OFFICIAL_TYPE_CUSTOM: i32 = 1;
        Self {
            entry_id: placement,
            gadget_config_id: placement,
            entity_type: BEYOND_ENTITY_TYPE_GADGET,
            components: vec![BeyondOptionComponent {
                active: true,
                kind: BEYOND_COMP_TYPE_OPTION,
                options: Some(BeyondOptionRows { rows: options }),
            }],
            prefab: Some(BeyondGadgetPrefab {
                kind: CURRENT_PHASE_OFFICIAL_TYPE_CUSTOM,
                prefab,
            }),
            gadget: Some(BeyondGadgetBase {
                gadget,
                scale: Some(scale),
            }),
        }
    }
}

#[derive(Clone, PartialEq, Message)]
struct BeyondOptionComponent {
    #[prost(bool, tag = "1")]
    active: bool,
    #[prost(int32, tag = "2")]
    kind: i32,
    #[prost(message, optional, tag = "27")]
    options: Option<BeyondOptionRows>,
}

#[derive(Clone, PartialEq, Message)]
struct BeyondGadgetPrefab {
    #[prost(int32, tag = "1")]
    kind: i32,
    #[prost(uint32, tag = "2")]
    prefab: u32,
}

#[derive(Clone, PartialEq, Message)]
struct BeyondGadgetBase {
    #[prost(uint32, tag = "1")]
    gadget: u32,
    #[prost(message, optional, tag = "3")]
    scale: Option<SceneVector>,
}

#[derive(Clone, PartialEq, Message)]
struct BeyondOptionRows {
    #[prost(message, repeated, tag = "1")]
    rows: Vec<BeyondOptionRow>,
}

#[derive(Clone, PartialEq, Message)]
pub struct BeyondOptionRow {
    #[prost(string, tag = "1")]
    pub title: String,
    #[prost(bool, tag = "2")]
    pub active: bool,
    #[prost(int32, tag = "3")]
    pub index: i32,
}

#[derive(Clone, PartialEq, Message)]
pub struct SceneEntityProbe {
    #[prost(int32, tag = "1")]
    pub entity_type: i32,
    #[prost(uint32, tag = "2")]
    pub entity_id: u32,
    #[prost(uint32, tag = "7")]
    pub life_state: u32,
    #[prost(message, optional, tag = "4")]
    pub motion: Option<MotionProbe>,
    #[prost(message, repeated, tag = "5")]
    pub properties: Vec<EntityPropertyProbe>,
    #[prost(message, repeated, tag = "6")]
    pub fight_properties: Vec<FightPropertyProbe>,
    #[prost(message, repeated, tag = "9")]
    pub animator: Vec<EmptyMessage>,
    #[prost(message, optional, tag = "10")]
    pub avatar: Option<SceneAvatarProbe>,
    #[prost(message, optional, tag = "11")]
    pub monster: Option<world::SceneMonster>,
    #[prost(message, optional, tag = "12")]
    pub npc: Option<world::SceneNpc>,
    #[prost(message, optional, tag = "13")]
    pub gadget: Option<world::SceneGadget>,
    #[prost(message, optional, tag = "19")]
    pub client_data: Option<EmptyMessage>,
    #[prost(message, optional, tag = "21")]
    pub authority: Option<AuthorityProbe>,
    #[prost(message, optional, tag = "24")]
    pub gadget_detail: Option<BeyondOptionGadgetDetail>,
    #[prost(message, optional, tag = "25")]
    pub int_motion: Option<IntMotionProbe>,
    #[prost(uint32, tag = "26")]
    pub group_id: u32,
    #[prost(message, optional, tag = "27")]
    pub beyond: Option<SceneEntityBeyondInfo>,
}

#[derive(Clone, PartialEq, Message)]
pub struct EntityPropertyProbe {
    #[prost(uint32, tag = "1")]
    pub kind: u32,
    #[prost(message, optional, tag = "2")]
    pub value: Option<PlayerProperty>,
}

#[derive(Clone, PartialEq, Message)]
pub struct IntMotionProbe {
    #[prost(uint32, tag = "1")]
    pub entity_id: u32,
    #[prost(message, optional, tag = "2")]
    pub position: Option<IntVectorProbe>,
    #[prost(message, optional, tag = "3")]
    pub rotation: Option<IntVectorProbe>,
    #[prost(int32, tag = "4")]
    pub state: i32,
}

#[derive(Clone, PartialEq, Message)]
pub struct IntVectorProbe {
    #[prost(int32, tag = "1")]
    pub x: i32,
    #[prost(int32, tag = "2")]
    pub y: i32,
    #[prost(int32, tag = "3")]
    pub z: i32,
}

#[derive(Clone, PartialEq, Message)]
pub struct MotionProbe {
    #[prost(message, optional, tag = "1")]
    pub position: Option<SceneVector>,
    #[prost(message, optional, tag = "2")]
    pub rotation: Option<SceneVector>,
    #[prost(message, optional, tag = "3")]
    pub speed: Option<SceneVector>,
    #[prost(int32, tag = "4")]
    pub state: i32,
}

impl MotionProbe {
    pub fn force_position(position: SceneVector, rotation: SceneVector) -> Self {
        const MOTION_FORCE_SET_POS: i32 = 43;
        Self {
            rotation: Some(rotation),
            state: MOTION_FORCE_SET_POS,
            ..Self::at(position)
        }
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct EntityMove {
    #[prost(uint32, tag = "3")]
    pub entity_id: u32,
    #[prost(message, optional, tag = "4")]
    pub motion: Option<MotionProbe>,
}

#[derive(Clone, PartialEq, Message)]
pub struct SceneEntityMoveNotify {
    #[prost(uint32, tag = "1")]
    pub entity_id: u32,
    #[prost(message, optional, tag = "3")]
    pub motion: Option<MotionProbe>,
}

#[derive(Clone, PartialEq, Message)]
pub struct CombatInvocations {
    #[prost(message, repeated, tag = "8")]
    pub entries: Vec<CombatInvocation>,
}
impl CombatInvocations {
    const DISPLAY_BYTES: usize = 32 * 1024;

    pub fn display_batches(entries: Vec<CombatInvocation>) -> impl Iterator<Item = Self> {
        let mut pending = entries.into_iter().peekable();
        std::iter::from_fn(move || {
            let mut entries = Vec::new();
            let mut available = Self::DISPLAY_BYTES;
            while let Some(entry) = pending.peek() {
                let size = prost::encoding::message::encoded_len(8, entry);
                if !entries.is_empty() && (size > available || entries.len() >= 16) {
                    break;
                }
                available = available.saturating_sub(size);
                entries.push(pending.next()?);
            }
            (!entries.is_empty()).then_some(Self { entries })
        })
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct CombatInvocation {
    #[prost(bytes = "bytes", tag = "6")]
    pub body: prost::bytes::Bytes,
    #[prost(int32, tag = "7")]
    pub argument: i32,
    #[prost(int32, tag = "8")]
    pub forward: i32,
    #[prost(uint32, tag = "11")]
    pub sequence: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct DieAnimatorChange {
    #[prost(uint32, tag = "2")]
    pub entity: u32,
    #[prost(int32, tag = "6")]
    pub animator: i32,
    #[prost(message, optional, tag = "7")]
    pub rotation: Option<IntVectorProbe>,
    #[prost(uint32, tag = "9")]
    pub config: u32,
    #[prost(uint32, tag = "11")]
    pub entry: u32,
    #[prost(message, optional, tag = "15")]
    pub position: Option<IntVectorProbe>,
}

#[derive(Clone, PartialEq, Message)]
pub struct AnimatorInteger {
    #[prost(uint32, tag = "1")]
    pub parameter_type: u32,
    #[prost(int32, tag = "2")]
    pub value: i32,
}

#[derive(Clone, PartialEq, Message)]
pub struct AnimatorParameterChange {
    #[prost(message, optional, tag = "1")]
    pub value: Option<AnimatorInteger>,
    #[prost(int32, tag = "12")]
    pub name_id: i32,
    #[prost(uint32, tag = "13")]
    pub entity: u32,
    #[prost(bool, tag = "14")]
    pub is_server_cache: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonsterHitDamage {
    pub attacker: u32,
    pub defender: u32,
    pub reported_hit_token: Option<u32>,
    pub before_amplification: f32,
    pub amplification: Option<f32>,
    pub critical: bool,
    pub evidence: astralia_core::domain::CombatHitEvidence,
    pub damage: f32,
    pub ability_instance: Option<u32>,
    attack_config: Option<u32>,
}

pub fn ignored_attacker_defense_factor(defense: f32) -> Option<f32> {
    crate::resource::defense::rules()?
        .numeric()
        .ignored_attacker_defense_factor(defense)
}

impl MonsterHitDamage {
    pub fn resolve_environment_damage(&mut self, motion: Option<i32>) -> bool {
        if self.attacker != 0
            || self.evidence.kind.is_some()
            || self
                .evidence
                .ability_entity
                .is_some_and(|entity| entity != 0)
            || self.ability_instance.is_some_and(|ability| ability != 0)
            || matches!(motion, Some(12 | 20))
            || !self.damage.is_finite()
            || self.damage <= 0.
        {
            return false;
        }
        self.evidence.kind = Some(astralia_core::domain::CombatHitKind::EnvironmentDamage);
        true
    }

    pub fn resolve_redmane_damage(&mut self, control: Option<&AbilityControl>) -> bool {
        if self.attacker != self.defender
            || self.evidence.kind.is_some()
            || self.evidence.ability_entity != Some(self.defender)
            || self.damage <= 0.
        {
            return false;
        }
        let Some(ability) = self.ability_instance else {
            return false;
        };
        let expected =
            native_abilities::astralia_resource_hash("Avatar_Dehya_ElementalArt_LoanHandler");
        if !control.is_some_and(|control| {
            control
                .embryos
                .iter()
                .any(|entry| entry.id == ability && entry.name_hash == expected)
        }) {
            return false;
        }
        self.evidence.kind = Some(astralia_core::domain::CombatHitKind::RedirectedDamage);
        true
    }

    pub fn timed_evidence(
        &self,
        packet: u32,
        entry: u32,
        sent_ms: Option<u64>,
    ) -> astralia_core::domain::CombatHitEvidence {
        astralia_core::domain::CombatHitEvidence {
            packet_entry: Some((packet, entry)),
            client_packet_sent_ms: sent_ms,
            client_damage_ms: sent_ms
                .zip(self.evidence.client_hit_clock)
                .and_then(|(sent, clock)| expand_damage_clock(sent, clock)),
            ..self.evidence
        }
    }

    pub fn dendro_core_source(&self) -> Option<u32> {
        let hit = &self.evidence;
        let avatar_attacker = self.attacker >> 27 == 1;
        if hit.kind.is_some()
            || !matches!(self.attacker >> 27, 1 | 20)
            || self.defender >> 27 != 2
            || hit.element != Some(astralia_core::domain::CombatElement::Dendro)
            || hit.amplification.is_some()
        {
            return None;
        }
        let gadget = hit
            .ability_target_entity
            .filter(|entity| entity >> 27 == 20)?;
        match (hit.ability_local_code, hit.ability_entity) {
            (Some(298011), Some(entity))
                if avatar_attacker
                    && entity == gadget
                    && self.ability_instance == Some(2)
                    && hit.ability_action == Some(5) =>
            {
                Some(gadget)
            }
            (Some(265227), Some(entity))
                if avatar_attacker
                    && entity == gadget
                    && self.ability_instance == Some(2)
                    && hit.ability_action == Some(4) =>
            {
                Some(gadget)
            }
            (Some(163843), Some(0x9810_0001))
                if hit.ability_action.is_some_and(|action| action != 0) =>
            {
                Some(gadget)
            }
            _ => None,
        }
    }

    pub fn resolve_dendro_core(&mut self, resource: u32, fire_ability: Option<u32>) {
        use astralia_core::domain::{CombatCoreReaction, CombatHitKind};
        let Some(gadget) = self.dendro_core_source() else {
            return;
        };
        let reaction = match (self.evidence.ability_local_code, resource) {
            (Some(298011), 70_900_397) => CombatCoreReaction::Bloom,
            (Some(265227), 70_900_443) => CombatCoreReaction::EnhancedBloom,
            (Some(163843), 70_900_397)
                if fire_ability.is_some_and(|id| self.ability_instance == Some(id)) =>
            {
                CombatCoreReaction::Burgeon
            }
            _ => return,
        };
        self.evidence.kind = Some(CombatHitKind::DendroCore { reaction, gadget });
    }

    pub fn core_recoil_source(&self, active_avatar: u32) -> Option<u32> {
        let hit = &self.evidence;
        if active_avatar >> 27 != 1
            || self.defender != active_avatar
            || self.attacker != active_avatar
            || hit.kind.is_some()
            || hit.element != Some(astralia_core::domain::CombatElement::Dendro)
            || hit.amplification.is_some()
        {
            return None;
        }
        let gadget = hit
            .ability_target_entity
            .filter(|entity| entity >> 27 == 20)?;
        match (hit.ability_local_code, hit.ability_action) {
            (Some(196611), Some(3)) if hit.ability_entity == Some(0x9810_0001) => Some(gadget),
            (Some(265243), Some(5)) | (Some(232459), Some(4))
                if hit.ability_entity == Some(gadget) && self.ability_instance == Some(2) =>
            {
                Some(gadget)
            }
            _ => None,
        }
    }

    pub fn resolve_core_recoil(
        &mut self,
        gadget: u32,
        resource: u32,
        fire_ability: Option<u32>,
    ) -> bool {
        use astralia_core::domain::CombatCoreReaction;
        if self.core_recoil_source(self.defender) != Some(gadget) {
            return false;
        }
        let reaction = match (self.evidence.ability_local_code, resource) {
            (Some(265243), 70_900_397) => CombatCoreReaction::Bloom,
            (Some(232459), 70_900_443) => CombatCoreReaction::EnhancedBloom,
            (Some(196611), 70_900_397)
                if fire_ability.is_some() && self.ability_instance == fire_ability =>
            {
                CombatCoreReaction::Burgeon
            }
            _ => return false,
        };
        self.evidence.kind =
            Some(astralia_core::domain::CombatHitKind::DendroCore { reaction, gadget });
        true
    }

    pub fn is_burgeon_parent(name_hash: u32) -> bool {
        name_hash
            == native_abilities::astralia_resource_hash("ElementAbility_OverGrow_Mushroom_Fire")
    }

    pub fn is_dendro_core_spawner(resource: u32) -> bool {
        matches!(resource, 70_900_396 | 70_900_442)
    }

    pub fn is_reaction_core(resource: u32) -> bool {
        Self::is_dendro_core_spawner(resource)
            || matches!(resource, 70_900_397 | 70_900_443 | 70_900_411)
    }

    pub fn resolve_gadget_attack(&mut self, avatar: u32, resource: u32, creator: u32) {
        use astralia_core::domain::{
            CombatAttackClass::{Burst, Charged, Skill},
            CombatElement::{Anemo, Cryo, Dendro, Physical},
            CombatHitKind,
        };
        let hit = &mut self.evidence;
        let Some(gadget) = hit.ability_entity.filter(|entity| entity >> 27 == 20) else {
            return;
        };
        if hit.kind.is_some() || self.ability_instance != Some(1) || creator != self.attacker {
            return;
        }
        if avatar == 10_000_125
            && resource == 41_125_005
            && hit.element == Some(Dendro)
            && hit.ability_target_entity == Some(gadget)
            && matches!(
                (hit.ability_local_code, hit.ability_action),
                (Some(68_099), Some(2)) | (Some(68_107), Some(3)) | (Some(100_883), Some(4))
            )
        {
            hit.kind = Some(CombatHitKind::DirectReaction {
                avatar,
                kind: astralia_core::domain::CombatDirectReaction::LunarBloom,
                gadget: Some(gadget),
                action: Some(Charged),
            });
            hit.gadget_resource = Some(resource);
            return;
        }
        let (action, damage) = if avatar == 10_000_149
            && matches!(
                (resource, hit.ability_local_code, hit.element),
                (41_149_007, Some(1041), Some(Physical))
                    | (41_149_008, Some(1041), Some(Cryo))
                    | (41_149_009, Some(1553), Some(Cryo))
            ) {
            (Some(Charged), Charged)
        } else if avatar == 10_000_043
            && resource == 41_043_002
            && hit.element == Some(Anemo)
            && hit.ability_local_code == Some(65539)
            && hit.ability_target_entity == Some(gadget)
            && hit.ability_action.is_some_and(|action| action != 0)
        {
            (None, Burst)
        } else if avatar == 10_000_073
            && resource == 41_073_001
            && hit.element == Some(Dendro)
            && hit.ability_target_entity == Some(gadget)
            && hit.ability_local_code == Some(33283)
        {
            (Some(Charged), Charged)
        } else if avatar == 10_000_143
            && resource == 41_143_001
            && hit.element == Some(Anemo)
            && hit.ability_local_code == Some(1041)
            && hit.ability_target_entity.is_none()
        {
            (None, Skill)
        } else {
            return;
        };
        hit.kind = Some(CombatHitKind::ConfiguredGadgetAttack {
            avatar,
            gadget,
            action,
            damage,
        });
        hit.gadget_resource = Some(resource);
    }

    pub fn resolve_owned_yae_attack(&mut self, avatar: u32, resource: u32) {
        use astralia_core::domain::{CombatAttackClass as Class, CombatElement, CombatHitKind};
        let hit = &mut self.evidence;
        let Some(gadget) = hit.ability_entity.filter(|entity| entity >> 27 == 20) else {
            return;
        };
        if avatar != 10_000_058 || hit.kind.is_some() || hit.element != Some(CombatElement::Electro)
        {
            return;
        }
        let damage = match (resource, hit.ability_local_code, hit.ability_target_entity) {
            (41_058_011..=41_058_014, Some(1537 | 2049), None) => Class::Skill,
            (41_058_004, Some(32771 | 32779 | 32787 | 32795 | 32803 | 32811), Some(target))
                if target == gadget =>
            {
                Class::Charged
            }
            _ => return,
        };
        hit.kind = Some(CombatHitKind::ConfiguredGadgetAttack {
            avatar,
            gadget,
            action: (damage == Class::Charged).then_some(damage),
            damage,
        });
        hit.gadget_resource = Some(resource);
    }

    pub fn resolve_configured_gadget_attack(
        &mut self,
        avatar: u32,
        resource: u32,
        registered_parent: Option<u32>,
    ) {
        use astralia_core::domain::{CombatAttackClass as Class, CombatHitKind};
        let Some(rules) = crate::combat::rules() else {
            return;
        };
        let attacks = &rules.attacks;
        let abilities = &attacks.gadgets;
        let animations = &attacks.animations;
        let hit = &mut self.evidence;
        if hit.kind.is_some() || self.attacker >> 27 != 20 {
            return;
        }
        if hit.ability_entity.is_none() {
            if let Some(config) = self.attack_config
                && let Ok(index) =
                    animations.binary_search_by_key(&(resource, config), |row| (row.0, row.1))
            {
                let (_, _, damage, element) = animations[index];
                if element.is_none() || element == hit.element {
                    hit.kind = Some(CombatHitKind::ConfiguredGadgetAttack {
                        avatar,
                        gadget: self.attacker,
                        action: matches!(damage, Class::Normal | Class::Charged | Class::Plunging)
                            .then_some(damage),
                        damage,
                    });
                    hit.gadget_resource = Some(resource);
                }
            }
            return;
        }
        if hit.ability_entity != Some(self.attacker)
            || self.ability_instance.is_none_or(|instance| instance == 0)
        {
            return;
        }
        let Some(parent) = registered_parent.or_else(|| {
            let local = u32::try_from(hit.ability_local_code?).ok()?;
            let index = abilities
                .binary_search_by_key(&(resource, local), |row| (row.0, row.1))
                .ok()?;
            Some(abilities[index].2)
        }) else {
            return;
        };
        let Some((damage, element)) = configured_ability_attack(parent, hit.ability_local_code)
        else {
            return;
        };
        if element.is_some() && element != hit.element {
            return;
        }
        hit.kind = Some(match damage {
            ConfiguredAbilityDamage::Talent(damage, _) => CombatHitKind::ConfiguredGadgetAttack {
                avatar,
                gadget: self.attacker,
                action: (matches!(resource, 40_100_006 | 40_000_160 | 40_000_161)
                    && damage == Class::Charged)
                    .then_some(damage),
                damage,
            },
            ConfiguredAbilityDamage::Reaction(kind) => CombatHitKind::DirectReaction {
                avatar,
                kind,
                gadget: Some(self.attacker),
                action: None,
            },
            ConfiguredAbilityDamage::StellarSwirl => CombatHitKind::StellarSwirl {
                avatar,
                gadget: Some(self.attacker),
                action: None,
            },
        });
        hit.ability_parent = Some(parent);
        hit.gadget_resource = Some(resource);
    }

    pub fn resolve_celestial_gadget(&mut self, resource: u32, avatar: Option<u32>) {
        use astralia_core::domain::{
            CombatCelestialGadgetHit as Lunar, CombatElement as E, CombatHitKind,
        };
        let hit = &mut self.evidence;
        let Some(gadget) = hit.ability_entity.filter(|entity| entity >> 27 == 20) else {
            return;
        };
        if hit.kind.is_some() || hit.amplification.is_some() {
            return;
        }
        let target = hit.ability_target_entity;
        let avatar_attacker = self.attacker >> 27 == 1;
        let gadget_attacker = self.attacker == gadget && avatar == Some(10_000_125);
        let kind = match (
            resource,
            self.ability_instance,
            hit.ability_local_code,
            hit.element,
        ) {
            (70_950_227, Some(1), Some(229427), Some(E::Electro))
                if avatar_attacker
                    && target == Some(self.defender)
                    && hit.ability_action.is_some_and(|action| action != 0) =>
            {
                Lunar::ChargedStorm
            }
            (70_950_233, Some(1), Some(2097164), Some(E::Geo))
                if avatar_attacker && target == Some(gadget) && hit.ability_action == Some(3) =>
            {
                Lunar::CrystallizeBullet
            }
            (41_125_003, Some(1), Some(1041), Some(E::Dendro))
                if gadget_attacker && target.is_none() =>
            {
                Lunar::BloomFollowUp
            }
            (41_125_002, Some(1), Some(68123), Some(E::Geo))
                if gadget_attacker && target == Some(gadget) && hit.ability_action == Some(2) =>
            {
                Lunar::CrystallizeFollowUp
            }
            (70_950_237, Some(2), Some(360467), Some(E::Cryo))
                if avatar_attacker
                    && target == Some(gadget)
                    && matches!(hit.ability_action, Some(8 | 9)) =>
            {
                Lunar::StellarSwirlBurst
            }
            (70_950_237, Some(2), Some(98323), Some(E::Cryo))
                if avatar_attacker && target == Some(gadget) && hit.ability_action == Some(8) =>
            {
                Lunar::StellarSwirlBurst
            }
            _ => return,
        };
        hit.kind = Some(CombatHitKind::CelestialGadget { kind, gadget });
    }

    pub fn resolve_avatar_ability(&mut self, avatar: u32, control: Option<&AbilityControl>) {
        use astralia_core::domain::CombatHitKind as K;
        let hit = &mut self.evidence;
        let expected = match hit.kind {
            Some(
                K::Skill { avatar } | K::Burst { avatar } | K::ConfiguredAttack { avatar, .. },
            ) => Some(avatar),
            Some(K::LinkedMarkHit) => Some(10_000_073),
            _ => None,
        };
        if expected.is_some_and(|expected| expected != avatar) {
            hit.kind = None;
        }
        if !matches!(
            hit.kind,
            None | Some(K::ConfiguredAttack {
                normal_stage: None,
                ..
            })
        ) || hit.ability_entity != Some(self.attacker)
            || self.attacker >> 27 != 1
        {
            return;
        }
        let (Some(instance), Some(local), Some(control)) =
            (self.ability_instance, hit.ability_local_code, control)
        else {
            return;
        };
        let Some(binding) = control
            .embryos
            .iter()
            .find(|binding| binding.id == instance)
        else {
            return;
        };
        if binding.override_hash != 0
            && binding.override_hash != native_abilities::astralia_resource_hash("Default")
        {
            return;
        }
        let Some((damage, element)) = configured_ability_attack(binding.name_hash, Some(local))
        else {
            return;
        };
        if element.is_some() && element != hit.element {
            return;
        }
        hit.ability_parent = Some(binding.name_hash);
        let (damage, normal_stage) = match damage {
            ConfiguredAbilityDamage::Talent(damage, normal_stage) => (damage, normal_stage),
            ConfiguredAbilityDamage::Reaction(kind) => {
                let action = (binding.name_hash
                    == native_abilities::astralia_resource_hash(
                        "Avatar_Mitya_ExtraAttack_Enhance",
                    ))
                .then_some(astralia_core::domain::CombatAttackClass::Charged)
                .or_else(|| {
                    (avatar == 10_000_149 && binding.name_hash == 2853044264)
                        .then_some(astralia_core::domain::CombatAttackClass::Normal)
                });
                hit.kind = Some(K::DirectReaction {
                    avatar,
                    kind,
                    gadget: None,
                    action,
                });
                return;
            }
            ConfiguredAbilityDamage::StellarSwirl => {
                let action = (binding.name_hash
                    == native_abilities::astralia_resource_hash(
                        "Avatar_Girl_Sword_Vesna_AniEvent_Attack",
                    ))
                .then_some(astralia_core::domain::CombatAttackClass::Skill);
                hit.kind = Some(K::StellarSwirl {
                    avatar,
                    gadget: None,
                    action,
                });
                return;
            }
        };
        if let Some(K::ConfiguredAttack {
            action,
            damage: previous,
            ..
        }) = hit.kind
            && (action != damage || previous != damage)
        {
            return;
        }
        let opening_parent = match (avatar, local) {
            (10_000_032, 2065) => Some("Avatar_Bennett_ElementalArt_Strike01_01"),
            (10_000_143, 1553) => Some("Avatar_Vesna_ElementalArt"),
            _ => None,
        };
        if opening_parent
            .is_some_and(|name| binding.name_hash == native_abilities::astralia_resource_hash(name))
        {
            hit.kind = Some(K::Skill { avatar });
            return;
        }
        hit.kind = Some(K::ConfiguredAttack {
            avatar,
            action: damage,
            damage,
            normal_stage,
        });
    }

    pub fn resolve_avatar_attack_config(&mut self, avatar: u32) {
        use astralia_core::domain::CombatHitKind;
        let hit = &mut self.evidence;
        if hit.kind.is_some() || hit.ability_entity.is_some() || self.attacker >> 27 != 1 {
            return;
        }
        let Some(config) = self.attack_config else {
            return;
        };
        let Some(rules) = crate::combat::rules() else {
            return;
        };
        let definitions = &rules.attacks.avatars;
        let Ok(index) = definitions.binary_search_by_key(&(avatar, config), |row| (row.0, row.1))
        else {
            return;
        };
        let (_, _, action, damage, element, normal_stage) = definitions[index];
        if element.is_some() && element != hit.element {
            return;
        }
        hit.kind = Some(CombatHitKind::ConfiguredAttack {
            avatar,
            action,
            damage,
            normal_stage,
        });
    }

    pub fn resolve_scoped_reaction(&mut self, scopes: &native_abilities::ReactionScopes) {
        let shared_attacker = self.reaction_ability_source().is_some();
        let hit = &mut self.evidence;
        if hit.kind.is_some() || hit.ability_entity != Some(0x9810_0001) {
            return;
        }
        if let (Some(target), Some(instance), Some(modifier), Some(element)) = (
            hit.ability_target_entity,
            self.ability_instance,
            hit.ability_action,
            hit.element,
        ) && let Some(reaction) = scopes.reaction(target, instance, modifier, element)
        {
            use astralia_core::domain::CombatTransformativeReaction as R;
            let valid = match reaction {
                R::Burning => {
                    hit.ability_local_code == Some(35331)
                        && self.attacker == target
                        && self.defender >> 27 == 2
                }
                R::Superconduct => {
                    matches!(hit.ability_local_code, Some(65539 | 65547))
                        && self.attacker >> 27 == 1
                }
                R::Shatter => {
                    shared_attacker
                        && target == self.defender
                        && hit.ability_local_code == Some(98307)
                        && self.amplification.is_none()
                        && self.damage > 0.0
                }
                R::Overloaded => hit.ability_local_code == Some(65539) && self.attacker >> 27 == 1,
                R::Swirl(_) => {
                    (hit.ability_local_code == Some(65539) && self.attacker >> 27 == 1)
                        || (shared_attacker
                            && target == self.defender
                            && hit.ability_local_code == Some(98307)
                            && self.amplification.is_none()
                            && self.damage > 0.0)
                }
            };
            if !valid {
                return;
            }
            hit.kind = Some(astralia_core::domain::CombatHitKind::ScopedReaction {
                reaction,
                emitter: target & 0x07ff_ffff,
            });
        }
    }

    pub fn shared_reaction_attacker(&self) -> Option<astralia_core::domain::CombatSource> {
        let Some(astralia_core::domain::CombatHitKind::ScopedReaction {
            reaction:
                astralia_core::domain::CombatTransformativeReaction::Shatter
                | astralia_core::domain::CombatTransformativeReaction::Swirl(_),
            ..
        }) = self.evidence.kind
        else {
            return None;
        };
        self.reaction_ability_source()
            .map(astralia_core::domain::CombatSource::ReactionAbility)
    }

    fn reaction_ability_source(&self) -> Option<u32> {
        (self.evidence.ability_entity == Some(0x9810_0001) && self.attacker == 0x9810_0001)
            .then_some(self.attacker)
    }
}

use crate::combat::ConfiguredAbilityDamage;

fn configured_ability_attack(
    parent: u32,
    local: Option<i32>,
) -> Option<(
    ConfiguredAbilityDamage,
    Option<astralia_core::domain::CombatElement>,
)> {
    let definitions = &crate::combat::rules()?.attacks.abilities;
    let local = u32::try_from(local?).ok()?;
    let index = definitions
        .binary_search_by_key(&(parent, local), |row| (row.0, row.1))
        .ok()?;
    let (_, _, damage, element) = definitions[index];
    Some((damage, element))
}

impl CombatInvocation {
    pub const DIE_ANIMATOR_CHANGE: i32 = 25;

    pub fn die_animator_change(&self) -> Option<DieAnimatorChange> {
        if self.argument != Self::DIE_ANIMATOR_CHANGE
            || prost::encoding::message::encoded_len(8, self) > CombatInvocations::DISPLAY_BYTES
        {
            return None;
        }
        wire_budget::validate(&self.body, 6).ok()?;
        DieAnimatorChange::decode(self.body.clone()).ok()
    }

    pub fn monster_hit(&self) -> Option<(u32, u32, f32)> {
        let hit = self.monster_hit_damage()?;
        Some((hit.attacker, hit.defender, hit.damage))
    }

    pub fn monster_hit_damage(&self) -> Option<MonsterHitDamage> {
        self.hit_damage(2)
    }
    pub fn avatar_hit_damage(&self) -> Option<MonsterHitDamage> {
        self.hit_damage(1)
    }
    pub fn gadget_hit_damage(&self) -> Option<MonsterHitDamage> {
        self.hit_damage(20)
    }
    pub fn native_gadget_hit_damage(&self) -> Option<MonsterHitDamage> {
        self.hit_damage(crate::values::GADGET_ENTITY_TYPE)
    }
    fn checked_hit(&self) -> Option<BeingHit> {
        if self.argument != 1
            || prost::encoding::message::encoded_len(8, self) > CombatInvocations::DISPLAY_BYTES
        {
            return None;
        }
        wire_budget::validate(&self.body, 64).ok()?;
        let hit = BeingHit::decode(self.body.clone()).ok()?;
        wire_budget::validate(&hit.attack, 128).ok()?;
        (!hit.attack.is_empty()).then_some(hit)
    }
    pub fn attack_mining_info(&self) -> Option<AttackMiningInfo> {
        let hit = self.checked_hit()?;
        let attack = AttackResult::decode(hit.attack).ok()?;
        let ability = attack.ability.as_ref();
        Some(AttackMiningInfo {
            anim_event_id: attack.anim_event_id,
            attack_config: attack.attack_config.unwrap_or(0),
            element_code: attack.element_code.unwrap_or(0) as u8,
            ability_instance: ability.and_then(|a| a.instance).unwrap_or(0),
            ability_local_code: ability.and_then(|a| a.local_code).unwrap_or(0),
            attack_level: attack.attack_code.unwrap_or(0),
        })
    }
    fn hit_damage(&self, defender_kind: u32) -> Option<MonsterHitDamage> {
        let hit = self.checked_hit()?;
        let reported_hit_token = hit.reported_hit_token;
        let attack = AttackResult::decode(hit.attack).ok()?;
        let amplification = attack.amplification_bonus.map(|bonus| 1.0 + bonus);
        if attack.defender >> 27 != defender_kind {
            return None;
        }
        let damage = if defender_kind == crate::values::GADGET_ENTITY_TYPE {
            if !attack.hp_damage.is_finite() || attack.hp_damage < 0. {
                return None;
            }
            if attack.hp_damage > 0. {
                attack.hp_damage
            } else {
                attack.damage * amplification.unwrap_or(1.)
            }
        } else if defender_kind == 1 {
            attack.hp_damage
        } else {
            attack.damage * amplification.unwrap_or(1.0)
        };
        use astralia_core::domain::{
            CombatAdditiveReaction as Additive, CombatElectroChargedHit as Shock,
            CombatElement as E, CombatHitKind as K,
        };
        let element = match attack.element_code {
            None | Some(0) => Some(E::Physical),
            Some(1) => Some(E::Pyro),
            Some(2) => Some(E::Hydro),
            Some(3) => Some(E::Dendro),
            Some(4) => Some(E::Electro),
            Some(5) => Some(E::Cryo),
            Some(7) => Some(E::Anemo),
            Some(8) => Some(E::Geo),
            _ => None,
        };
        let additive_reaction = if attack.attacker >> 27 == 1 && defender_kind == 2 {
            match (
                attack.reaction_code,
                attack.reaction_code_secondary,
                element,
            ) {
                (Some(34), Some(34), Some(E::Electro)) => Some(Additive::Aggravate),
                (Some(35), Some(35), Some(E::Dendro)) => Some(Additive::Spread),
                _ => None,
            }
        } else {
            None
        };
        use astralia_core::domain::CombatAmplifyingReaction as Amplifying;
        let amplifying_reaction = if amplification.is_some_and(|factor| factor > 1.0) {
            match (
                attack.reaction_code,
                attack.reaction_code_secondary,
                element,
            ) {
                (Some(2), Some(2), Some(E::Hydro | E::Pyro)) => Some(Amplifying::Vaporize),
                (Some(7), Some(7), Some(E::Cryo | E::Pyro)) => Some(Amplifying::Melt),
                _ => None,
            }
        } else {
            None
        };
        let kind = attack
            .ability
            .as_ref()
            .and_then(|ability| {
                let entity = ability.entity?;
                if entity == attack.attacker && entity >> 27 == 1 {
                    use astralia_core::domain::CombatAttackClass as Class;
                    return match (ability.local_code?, element?, ability.action) {
                        (1553, E::Cryo, _) => Some(K::Skill { avatar: 10_000_015 }),
                        (65546, E::Dendro, _)
                            if additive_reaction.is_some()
                                || (attack.reaction_code.is_none()
                                    && attack.reaction_code_secondary.is_none()) =>
                        {
                            Some(K::LinkedMarkHit)
                        }
                        (98835, E::Electro, Some(30 | 37)) => Some(K::Burst { avatar: 10_000_052 }),
                        (
                            32779 | 32787 | 32795 | 32803 | 32811 | 32819 | 32827,
                            E::Physical,
                            Some(23 | 24 | 26),
                        ) if ability.target == Some(entity) => Some(K::ConfiguredAttack {
                            avatar: 10_000_143,
                            action: Class::Normal,
                            damage: Class::Normal,
                            normal_stage: None,
                        }),
                        (32835, E::Physical, Some(27)) if ability.target == Some(entity) => {
                            Some(K::ConfiguredAttack {
                                avatar: 10_000_143,
                                action: Class::Charged,
                                damage: Class::Charged,
                                normal_stage: None,
                            })
                        }
                        (3089, E::Physical, None) if ability.target.is_none() => {
                            Some(K::ConfiguredAttack {
                                avatar: 10_000_143,
                                action: Class::Plunging,
                                damage: Class::Plunging,
                                normal_stage: None,
                            })
                        }
                        _ => None,
                    };
                }
                match (ability.local_code?, element?, ability.action) {
                    (35331, E::Cryo, Some(4))
                        if entity == attack.attacker && entity >> 27 == 20 =>
                    {
                        Some(K::Burst { avatar: 10_000_002 })
                    }
                    (196619, E::Dendro, Some(2))
                        if defender_kind == 2
                            && entity >> 27 == 20
                            && ability.target == Some(entity)
                            && amplification.is_none() =>
                    {
                        Some(K::HyperbloomProjectile(entity))
                    }
                    (229387, E::Dendro, Some(2))
                        if defender_kind == 1
                            && attack.attacker == attack.defender
                            && entity >> 27 == 20
                            && ability.target == Some(entity)
                            && amplification.is_none() =>
                    {
                        Some(K::HyperbloomProjectile(entity))
                    }
                    (32811 | 2097708 | 131075, E::Electro, _)
                        if defender_kind == 2
                            && attack.attacker == attack.defender
                            && entity == 0x9810_0001
                            && ability.target == Some(attack.defender)
                            && amplification.is_none() =>
                    {
                        if ability.action? == 0 {
                            return None;
                        }
                        match ability.local_code? {
                            32811 => Some(K::ElectroCharged(Shock::Initial)),
                            2097708 => Some(K::ElectroCharged(Shock::Periodic)),
                            131075 => Some(K::ElectroCharged(Shock::Conducted)),
                            _ => None,
                        }
                    }
                    _ => None,
                }
            })
            .or_else(|| {
                (attack.ability.is_none() && attack.attacker >> 27 == 1)
                    .then(|| shougun_configured_attack(attack.attack_config?, element?))
                    .flatten()
            });
        (attack.damage.is_finite()
            && attack.damage >= 0.
            && attack
                .amplification_bonus
                .is_none_or(|bonus| bonus.is_finite() && bonus >= 0.0)
            && damage.is_finite()
            && damage >= 0.)
            .then_some(MonsterHitDamage {
                attacker: attack.attacker,
                defender: attack.defender,
                reported_hit_token,
                before_amplification: attack.damage,
                amplification,
                critical: attack.critical,
                damage,
                ability_instance: attack.ability.as_ref().and_then(|id| id.instance),
                attack_config: attack
                    .ability
                    .is_none()
                    .then_some(attack.attack_config)
                    .flatten(),
                evidence: astralia_core::domain::CombatHitEvidence {
                    numeric: crate::resource::defense::rules().map(|rules| rules.numeric()),
                    gadget_resource: None,
                    additive_reaction,
                    amplifying_reaction,
                    element,
                    kind,
                    amplification_owner: attack.ability.as_ref().is_some_and(|ability| {
                        ability.entity == Some(attack.attacker)
                            && matches!(attack.attacker >> 27, 1 | 20)
                    }),
                    element_code: attack.element_code,
                    attack_code: attack.attack_code,
                    ability_entity: attack.ability.as_ref().and_then(|id| id.entity),
                    ability_parent: None,
                    ability_local_code: attack.ability.as_ref().and_then(|id| id.local_code),
                    ability_action: attack.ability.as_ref().and_then(|id| id.action),
                    ability_target_entity: attack.ability.as_ref().and_then(|id| id.target),
                    packet_entry: None,
                    client_packet_sent_ms: None,
                    hit_token: reported_hit_token,
                    client_hit_clock: attack.client_hit_clock,
                    client_damage_ms: None,
                    critical: attack.critical,
                    damage_before_amplification: attack.damage,
                    amplification,
                    guard_impact: None,
                    reported_hp_damage: attack.hp_damage,
                },
            })
    }
    pub fn heavy_attack(&self) -> bool {
        self.checked_hit().is_some_and(|hit| {
            let mut cursor = hit.attack.as_ref();
            for _ in 0..256 {
                if cursor.is_empty() {
                    return false;
                }
                let Ok(tag_key) = crate::wire_budget::varint(&mut cursor) else {
                    return false;
                };
                let field_num = tag_key >> 3;
                let wire_type = (tag_key & 7) as u8;
                if field_num == 1 && wire_type == 2 {
                    return true;
                }
                let skip_ok = match wire_type {
                    0 => crate::wire_budget::varint(&mut cursor).is_ok(),
                    1 => cursor.get(8..).map(|rest| cursor = rest).is_some(),
                    2 => crate::wire_budget::varint(&mut cursor)
                        .ok()
                        .and_then(|n| usize::try_from(n).ok())
                        .and_then(|n| cursor.get(n..))
                        .map(|rest| cursor = rest)
                        .is_some(),
                    5 => cursor.get(4..).map(|rest| cursor = rest).is_some(),
                    _ => false,
                };
                if !skip_ok {
                    return false;
                }
            }
            false
        })
    }
    pub fn for_damage_display(mut self) -> Option<Self> {
        self.forward = 1;
        self.checked_hit()?;
        Some(self)
    }

    pub fn resolved_avatar_display(body: &[u8], sequence: u32, amount: f32) -> Option<Self> {
        use prost::encoding::{WireType, bytes, decode_key, decode_varint, float, skip_field};
        let mut entry = Self {
            argument: 1,
            body: body.to_vec().into(),
            sequence,
            forward: 1,
        };
        let hit = entry.avatar_hit_damage()?;
        if hit.damage != 0. || !amount.is_finite() || amount <= 0. {
            return None;
        }
        let mut cursor = body;
        let mut patched = Vec::with_capacity(body.len() + 12);
        let mut seen = false;
        while !cursor.is_empty() {
            let start = cursor;
            let (tag, wire) = decode_key(&mut cursor).ok()?;
            if tag != 15 {
                skip_field(wire, tag, &mut cursor, Default::default()).ok()?;
                patched.extend_from_slice(&start[..start.len() - cursor.len()]);
                continue;
            }
            if seen || wire != WireType::LengthDelimited {
                return None;
            }
            seen = true;
            let len = usize::try_from(decode_varint(&mut cursor).ok()?).ok()?;
            let mut attack = cursor.get(..len)?;
            cursor = cursor.get(len..)?;
            let mut result = Vec::with_capacity(len + 12);
            while !attack.is_empty() {
                let start = attack;
                let (field, kind) = decode_key(&mut attack).ok()?;
                skip_field(kind, field, &mut attack, Default::default()).ok()?;
                if !matches!(field, 14 | 208) {
                    result.extend_from_slice(&start[..start.len() - attack.len()]);
                }
            }
            float::encode(14, &amount, &mut result);
            float::encode(
                208,
                &(amount / hit.amplification.unwrap_or(1.)),
                &mut result,
            );
            bytes::encode(15, &result, &mut patched);
        }
        entry.body = patched.into();
        entry.avatar_hit_damage()?;
        Some(entry)
    }

    pub fn resolved_monster_display(body: Vec<u8>, sequence: u32, scale: f32) -> Option<Self> {
        use prost::encoding::{WireType, decode_key, decode_varint, skip_field};
        let mut entry = Self {
            argument: 1,
            body: body.into(),
            sequence,
            forward: 1,
        };
        let hit = entry.monster_hit_damage()?;
        if !scale.is_finite() || scale <= 0. || !(hit.damage * scale).is_finite() {
            return None;
        }
        if scale == 1. {
            return Some(entry);
        }
        let mut body = entry.body.to_vec();
        let mut outer = body.as_slice();
        let mut range = None;
        while !outer.is_empty() {
            let (tag, wire) = decode_key(&mut outer).ok()?;
            if tag == 15 && wire == WireType::LengthDelimited {
                let len = usize::try_from(decode_varint(&mut outer).ok()?).ok()?;
                let start = body.len() - outer.len();
                outer = outer.get(len..)?;
                range = Some(start..start + len);
            } else {
                skip_field(wire, tag, &mut outer, Default::default()).ok()?;
            }
        }
        let attack = body.get_mut(range?)?;
        let mut offset = 0;
        while offset < attack.len() {
            let mut rest = &attack[offset..];
            let (tag, wire) = decode_key(&mut rest).ok()?;
            skip_field(wire, tag, &mut rest, Default::default()).ok()?;
            offset = attack.len() - rest.len();
            if matches!(tag, 14 | 208) && wire == WireType::ThirtyTwoBit {
                let bytes = &mut attack[offset - 4..offset];
                let value = f32::from_le_bytes(bytes[..].try_into().ok()?) * scale;
                if !value.is_finite() {
                    return None;
                }
                bytes.copy_from_slice(&value.to_le_bytes());
            }
        }
        entry.body = body.into();
        Some(entry)
    }
}

fn expand_damage_clock(sent_ms: u64, clock: u32) -> Option<u64> {
    let age = (sent_ms as u32).wrapping_sub(clock);
    if age > 60_000 {
        return None;
    }
    sent_ms.checked_sub(u64::from(age))
}

fn shougun_configured_attack(
    config: u32,
    element: astralia_core::domain::CombatElement,
) -> Option<astralia_core::domain::CombatHitKind> {
    use astralia_core::domain::{
        CombatAttackClass as Class, CombatElement as Element, CombatHitKind,
    };
    let matches_config = |names: &[&str]| {
        names
            .iter()
            .any(|name| native_abilities::astralia_resource_hash(name) == config)
    };
    let (action, damage) = match element {
        Element::Electro
            if matches_config(&[
                "Katana_ATK01",
                "Katana_ATK02",
                "Katana_ATK03",
                "Katana_ATK04_01",
                "Katana_ATK04_02",
                "Katana_ATK05",
            ]) =>
        {
            (Class::Normal, Class::Burst)
        }
        Element::Electro if matches_config(&["Katana_ExtraAttack_01", "Katana_ExtraAttack_02"]) => {
            (Class::Charged, Class::Burst)
        }
        _ => return None,
    };
    Some(CombatHitKind::ConfiguredAttack {
        avatar: 10_000_052,
        action,
        damage,
        normal_stage: None,
    })
}

#[derive(Clone, PartialEq, Message)]
struct BeingHit {
    #[prost(uint32, optional, tag = "9")]
    reported_hit_token: Option<u32>,
    #[prost(bytes = "bytes", tag = "15")]
    attack: prost::bytes::Bytes,
}

#[derive(Clone, Debug, Default)]
pub struct AttackMiningInfo {
    pub anim_event_id: String,
    pub attack_config: u32,
    pub element_code: u8,
    pub ability_instance: u32,
    pub ability_local_code: i32,
    pub attack_level: u32,
}
impl AttackMiningInfo {
    pub fn event_hash(&self) -> Option<u32> {
        if self.anim_event_id.is_empty() {
            (self.attack_config != 0).then_some(self.attack_config)
        } else {
            Some(crate::resource::ability_hash(&self.anim_event_id))
        }
    }
}

#[derive(Clone, PartialEq, Message)]
struct AttackResult {
    #[prost(message, optional, tag = "1")]
    ability: Option<AttackAbilityIdentifier>,
    #[prost(uint32, tag = "8")]
    attacker: u32,
    #[prost(string, tag = "9")]
    anim_event_id: String,
    #[prost(bool, tag = "10")]
    critical: bool,
    #[prost(uint32, optional, tag = "11")]
    element_code: Option<u32>,
    #[prost(uint32, tag = "12")]
    defender: u32,
    #[prost(float, tag = "14")]
    hp_damage: f32,
    #[prost(uint32, optional, tag = "15")]
    attack_code: Option<u32>,
    #[prost(float, tag = "208")]
    damage: f32,
    #[prost(uint32, optional, tag = "204")]
    reaction_code: Option<u32>,
    #[prost(uint32, optional, tag = "241")]
    reaction_code_secondary: Option<u32>,
    #[prost(uint32, optional, tag = "858")]
    client_hit_clock: Option<u32>,
    #[prost(uint32, optional, tag = "1189")]
    attack_config: Option<u32>,
    #[prost(float, optional, tag = "1851")]
    amplification_bonus: Option<f32>,
}

#[derive(Clone, PartialEq, Message)]
struct AttackAbilityIdentifier {
    #[prost(uint32, optional, tag = "2")]
    entity: Option<u32>,
    #[prost(int32, optional, tag = "4")]
    local_code: Option<i32>,
    #[prost(uint32, optional, tag = "10")]
    instance: Option<u32>,
    #[prost(uint32, optional, tag = "14")]
    target: Option<u32>,
    #[prost(uint32, optional, tag = "15")]
    action: Option<u32>,
}

pub const ENTITY_PROP_UPDATE: u16 = 29300;
#[derive(Clone, PartialEq, Message)]
pub struct EntityPropertyUpdate {
    #[prost(uint32, tag = "8")]
    pub entity: u32,
    #[prost(map = "uint32, message", tag = "14")]
    pub properties: std::collections::HashMap<u32, PlayerProperty>,
}

pub const ENTITY_FIGHT_PROP_UPDATE: u16 = 20782;
#[derive(Clone, PartialEq, Message)]
pub struct EntityFightPropertyUpdate {
    #[prost(uint32, tag = "15")]
    pub entity: u32,
    #[prost(map = "uint32, float", tag = "8")]
    pub properties: std::collections::HashMap<u32, f32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct CombatEntityMove {
    #[prost(uint32, tag = "1")]
    pub entity_id: u32,
    #[prost(message, optional, tag = "2")]
    pub motion: Option<MotionProbe>,
}

impl MotionProbe {
    pub fn at(position: SceneVector) -> Self {
        Self {
            position: Some(position),
            rotation: Some(SceneVector::default()),
            speed: Some(SceneVector::default()),
            state: 2,
        }
    }

    pub fn apply_update(&mut self, update: Self) -> bool {
        if !update
            .position
            .as_ref()
            .is_some_and(SceneVector::is_valid_position)
            || update
                .rotation
                .as_ref()
                .is_some_and(|v| !v.is_valid_position())
            || update
                .speed
                .as_ref()
                .is_some_and(|v| !v.is_valid_position())
        {
            return false;
        }
        self.position = update.position;
        self.rotation = update.rotation.or(self.rotation.take());
        self.speed = update.speed;
        self.state = update.state;
        true
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct EmptyMessage {}

#[derive(Clone, PartialEq, Message)]
pub struct AbilityProbe {
    #[prost(bool, tag = "1")]
    pub initialized: bool,
    #[prost(message, repeated, tag = "2")]
    pub dynamic_values: Vec<crate::core_types::AbilityScalar>,
    #[prost(message, repeated, tag = "3")]
    applied_abilities: Vec<native_abilities::ConfiguredAbility>,
    #[prost(message, repeated, tag = "6")]
    pub server_global_values: Vec<crate::core_types::AbilityScalar>,
}

impl AbilityProbe {
    pub fn set_server_global(&mut self, name: &str, value: f32) {
        use crate::core_types::{AbilityScalar, AbilityString, ability_string::Kind};
        let hash = crate::resource::ability_hash(name);
        if let Some(entry) = self.server_global_values.iter_mut().find(|entry| {
            match entry.key.as_ref().and_then(|k| k.kind.as_ref()) {
                Some(Kind::Str(s)) => s == name,
                Some(Kind::Hash(h)) => *h == hash,
                None => false,
            }
        }) {
            entry.float_value = value;
        } else {
            self.server_global_values.push(AbilityScalar {
                key: Some(AbilityString {
                    kind: Some(Kind::Str(name.to_owned())),
                }),
                float_value: value,
            });
        }
    }

    pub fn remove_configured(&mut self, id: u32) {
        self.applied_abilities.retain(|ability| ability.id != id);
    }

    pub fn configure(&mut self, id: u32, name: &str, parameters: &[(&str, f32)]) {
        use crate::core_types::{AbilityScalar, AbilityString, ability_string::Kind};
        self.applied_abilities.retain(|ability| ability.id != id);
        self.applied_abilities
            .push(native_abilities::ConfiguredAbility {
                id,
                name: Some(AbilityString {
                    kind: Some(Kind::Str(name.into())),
                }),
                override_name: Some(AbilityString {
                    kind: Some(Kind::Str("Default".into())),
                }),
                overrides: parameters
                    .iter()
                    .map(|&(key, float_value)| AbilityScalar {
                        key: Some(AbilityString {
                            kind: Some(Kind::Str(key.into())),
                        }),
                        float_value,
                    })
                    .collect(),
            });
    }

    pub fn configured_parameter(&self, id: u32, key: &str) -> Option<f32> {
        use crate::core_types::ability_string::Kind;
        let hash = native_abilities::astralia_resource_hash(key);
        self.applied_abilities
            .iter()
            .find(|ability| ability.id == id)?
            .overrides
            .iter()
            .find(|value| {
                value
                    .key
                    .as_ref()
                    .is_some_and(|name| match name.kind.as_ref() {
                        Some(Kind::Str(value)) => value == key,
                        Some(Kind::Hash(value)) => *value == hash,
                        None => false,
                    })
            })
            .map(|value| value.float_value)
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct AuthorityProbe {
    #[prost(message, optional, tag = "1")]
    pub abilities: Option<AbilityProbe>,
    #[prost(message, optional, tag = "2")]
    pub renderer: Option<EmptyMessage>,
    #[prost(message, optional, tag = "3")]
    pub ai: Option<SceneAi>,
    #[prost(message, optional, tag = "4")]
    pub born_position: Option<SceneVector>,
    #[prost(message, optional, tag = "8")]
    pub born_rot: Option<SceneVector>,
}

#[derive(Clone, PartialEq, Message)]
pub struct SceneAi {
    #[prost(map = "uint32, uint32", tag = "5")]
    pub threat: std::collections::HashMap<u32, u32>,
    #[prost(bool, tag = "8")]
    pub enabled: bool,
}

pub const SCENE_PLAYERS_NOTIFY: u16 = 28414;

#[derive(Clone, PartialEq, Message)]
pub struct ScenePlayers {
    #[prost(message, repeated, tag = "14")]
    pub players: Vec<ScenePlayer>,
}

#[derive(Clone, PartialEq, Message)]
pub struct ScenePlayer {
    #[prost(uint32, tag = "14")]
    pub peer: u32,
    #[prost(uint32, tag = "15")]
    pub uid: u32,
    #[prost(uint32, tag = "3")]
    pub scene: u32,
    #[prost(string, tag = "11")]
    pub nickname: String,
    #[prost(bool, tag = "12")]
    pub connected: bool,
    #[prost(message, optional, tag = "8")]
    pub online: Option<crate::core_types::OnlinePlayer>,
}

pub fn scene_players(uid: u32, scene: u32) -> ScenePlayers {
    ScenePlayers {
        players: vec![ScenePlayer {
            peer: 1,
            uid,
            scene,
            nickname: "Player".into(),
            connected: true,
            online: Some(crate::core_types::OnlinePlayer {
                uid,
                nickname: "Player".into(),
                level: 60,
                avatar_id: STARTER_TEAM[0].avatar_id,
                player_count: 1,
                world_level: 9,
                ..Default::default()
            }),
        }],
    }
}

pub fn profile_scene_players(uid: u32, scene: u32, avatar: u32, profile: [u32; 3]) -> ScenePlayers {
    let mut roster = scene_players(uid, scene);
    let picture_id = if profile[0] != 0 { profile[0] } else { 2 };
    let frame_id = if profile[1] != 0 { profile[1] } else { 100000 };
    let name_card = if profile[2] != 0 { profile[2] } else { 210001 };
    for player in &mut roster.players {
        if let Some(online) = &mut player.online {
            online.avatar_id = avatar;
            online.signature = "".into();
            online.name_card = name_card;
            online.picture = Some(crate::core_types::NativeProfilePicture {
                avatar_id: avatar,
                costume_id: 0,
                picture_id,
                frame_id,
            });
        }
    }
    roster
}

#[derive(Clone, PartialEq, Message)]
pub struct AbilityControl {
    #[prost(message, repeated, tag = "1")]
    pub embryos: Vec<AbilityEmbryo>,
}

pub const ABILITY_CHANGE_NOTIFY: u16 = 6958;

#[derive(Clone, PartialEq, Message)]
pub struct AbilityChangeNotify {
    #[prost(message, optional, tag = "5")]
    pub control: Option<AbilityControl>,
    #[prost(uint32, tag = "11")]
    pub entity: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct AbilityEmbryo {
    #[prost(uint32, tag = "1")]
    pub id: u32,
    #[prost(fixed32, tag = "2")]
    pub name_hash: u32,
    #[prost(fixed32, tag = "3")]
    pub override_hash: u32,
}

pub fn ability_control(hashes: &[u32]) -> AbilityControl {
    AbilityControl {
        embryos: hashes
            .iter()
            .enumerate()
            .map(|(index, &name_hash)| AbilityEmbryo {
                id: index as u32 + 1,
                name_hash,
                override_hash: native_abilities::astralia_resource_hash("Default"),
            })
            .collect(),
    }
}
#[derive(Clone, PartialEq, Message)]
pub struct FightPropertyProbe {
    #[prost(uint32, tag = "1")]
    pub kind: u32,
    #[prost(float, tag = "2")]
    pub value: f32,
}

#[derive(Clone, PartialEq, Message)]
pub struct SceneAvatarProbe {
    #[prost(message, repeated, tag = "31")]
    pub tps_weapon_list: Vec<SceneWeaponProbe>,
    #[prost(uint32, repeated, tag = "7")]
    pub talents: Vec<u32>,
    #[prost(message, repeated, tag = "9")]
    pub reliquaries: Vec<crate::core_types::SceneReliquary>,
    #[prost(uint32, tag = "11")]
    pub core_proud_skill_level: u32,
    #[prost(uint32, repeated, tag = "12")]
    pub inherent: Vec<u32>,
    #[prost(map = "uint32, uint32", tag = "14")]
    pub extra_levels: std::collections::HashMap<u32, u32>,
    #[prost(uint32, repeated, tag = "16")]
    pub team_resonances: Vec<u32>,
    #[prost(uint32, repeated, tag = "29")]
    pub special: Vec<u32>,
    #[prost(uint32, tag = "1")]
    pub uid: u32,
    #[prost(uint32, tag = "2")]
    pub avatar_id: u32,
    #[prost(uint64, tag = "3")]
    pub guid: u64,
    #[prost(uint32, tag = "4")]
    pub peer: u32,
    #[prost(uint32, repeated, tag = "5")]
    pub equip_ids: Vec<u32>,
    #[prost(uint32, tag = "6")]
    pub skill_depot: u32,
    #[prost(message, optional, tag = "8")]
    pub weapon: Option<SceneWeaponProbe>,
    #[prost(map = "uint32, uint32", tag = "13")]
    pub skill_levels: std::collections::HashMap<u32, u32>,
    #[prost(uint32, tag = "17")]
    pub flycloak: u32,
    #[prost(uint32, tag = "19")]
    pub costume_id: u32,
    #[prost(message, optional, tag = "21")]
    pub excel_info: Option<AvatarExcelProbe>,
    #[prost(uint32, tag = "23")]
    pub trace_effect_id: u32,
    #[prost(uint32, tag = "24")]
    pub weapon_skin_id: u32,
    #[prost(message, optional, tag = "25")]
    pub avatar_costume_set: Option<BeyondCostumeSetInfo>,
    #[prost(uint32, tag = "26")]
    pub voice_id: u32,
    #[prost(message, repeated, tag = "27")]
    pub costume_set_list: Vec<BeyondCostumeSetInfo>,
    #[prost(uint32, repeated, tag = "30")]
    pub unlocked_skill_depot_id_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "32")]
    pub ornament_ids: Vec<u32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct AvatarExcelProbe {
    #[prost(uint64, tag = "1")]
    pub prefab: u64,
    #[prost(uint64, tag = "2")]
    pub remote_prefab: u64,
    #[prost(uint64, tag = "3")]
    pub controller: u64,
    #[prost(uint64, tag = "4")]
    pub remote_controller: u64,
    #[prost(uint64, tag = "5")]
    pub combat: u64,
}

#[derive(Clone, PartialEq, Message)]
pub struct TpsWeaponAmmunitionInfo {
    #[prost(uint32, tag = "1")]
    pub ammunition_type: u32,
    #[prost(uint32, tag = "2")]
    pub ammunition_config_id: u32,
    #[prost(uint32, tag = "3")]
    pub current_ammunition: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct SceneWeaponProbe {
    #[prost(map = "uint32, uint32", tag = "8")]
    pub affixes: std::collections::HashMap<u32, u32>,
    #[prost(uint32, tag = "11")]
    pub weapon_skin_id: u32,
    #[prost(message, repeated, tag = "12")]
    pub ammunition_list: Vec<TpsWeaponAmmunitionInfo>,
    #[prost(uint32, tag = "1")]
    pub entity_id: u32,
    #[prost(uint32, tag = "2")]
    pub gadget_id: u32,
    #[prost(uint32, tag = "3")]
    pub item_id: u32,
    #[prost(uint64, tag = "4")]
    pub guid: u64,
    #[prost(uint32, tag = "5")]
    pub level: u32,
    #[prost(uint32, tag = "6")]
    pub promote: u32,
    #[prost(message, optional, tag = "7")]
    pub abilities: Option<AbilityProbe>,
}

struct StarterAvatar {
    avatar_id: u32,
    skill_depot: u32,
    weapon: u32,
    weapon_gadget: u32,
    slot: u32,
    skills: &'static [u32],
    ability_hashes: &'static [u32],
    energy: Option<(u32, u32, f32)>,
    excel: AvatarExcelProbe,
}

const STARTER_TEAM: [StarterAvatar; 2] = [
    StarterAvatar {
        avatar_id: 10000149,
        skill_depot: 14901,
        weapon: 15101,
        weapon_gadget: 50015101,
        slot: 5,
        skills: &[11491, 11492, 11495],
        ability_hashes: abilities::ANASTASYA,
        energy: Some((75, 1005, 50.0)),
        excel: AvatarExcelProbe {
            prefab: 8169768450336996169,
            remote_prefab: 16630064291624825334,
            controller: 11841777097741158094,
            remote_controller: 3981328490037289034,
            combat: 16386418103765345400,
        },
    },
    StarterAvatar {
        avatar_id: 10000147,
        skill_depot: 14701,
        weapon: 12101,
        weapon_gadget: 50012101,
        slot: 7,
        skills: &[11471, 11472, 11475],
        ability_hashes: abilities::DANICA,
        energy: Some((71, 1001, 60.0)),
        excel: AvatarExcelProbe {
            prefab: 17550224847237220512,
            remote_prefab: 13482719668278554834,
            controller: 7767736753920470336,
            remote_controller: 7568211712604672314,
            combat: 15790101987800185906,
        },
    },
];

impl StarterAvatar {
    fn guid(&self, uid: u32) -> u64 {
        (u64::from(uid) << 32) | u64::from(self.slot)
    }
    fn weapon_guid(&self, uid: u32) -> u64 {
        self.guid(uid) + 1
    }
    fn entity(&self) -> u32 {
        entity_id(1, self.slot)
    }
    fn weapon_entity(&self) -> u32 {
        entity_id(6, self.slot + 1)
    }
}

pub fn entity_appear(uid: u32) -> EntityAppearProbe {
    entity_appear_at(uid, &MotionProbe::at(spawn_position()))
}

pub fn entity_appear_at(uid: u32, motion: &MotionProbe) -> EntityAppearProbe {
    EntityAppearProbe {
        vision: 1,
        param: 0,
        entities: vec![avatar_entity_with_motion(uid, &STARTER_TEAM[0], motion)],
    }
}

pub fn replace_avatar(
    uid: u32,
    current_guid: u64,
    next_guid: u64,
    motion: &MotionProbe,
) -> Option<(EntityDisappear, EntityAppearProbe)> {
    if current_guid == next_guid {
        return None;
    }
    let previous = STARTER_TEAM
        .iter()
        .find(|avatar| avatar.guid(uid) == current_guid)?;
    let next = STARTER_TEAM
        .iter()
        .find(|avatar| avatar.guid(uid) == next_guid)?;
    let previous_entity = previous.entity();
    Some((
        EntityDisappear {
            vision: 3,
            param: 0,
            entities: vec![previous_entity],
        },
        EntityAppearProbe {
            vision: 3,
            param: previous_entity,
            entities: vec![avatar_entity_with_motion(uid, next, motion)],
        },
    ))
}

pub fn initial_avatar_guid(uid: u32) -> u64 {
    STARTER_TEAM[0].guid(uid)
}

pub fn owns_avatar(uid: u32, guid: u64) -> bool {
    avatar_entity_id(uid, guid).is_some()
}

pub fn avatar_entity_id(uid: u32, guid: u64) -> Option<u32> {
    STARTER_TEAM
        .iter()
        .find(|avatar| avatar.guid(uid) == guid)
        .map(StarterAvatar::entity)
}

pub fn is_active_skill(uid: u32, guid: u64, report: &SkillSucceeded) -> bool {
    STARTER_TEAM.iter().any(|avatar| {
        avatar.guid(uid) == guid
            && avatar.entity() == report.caster
            && avatar.skills.contains(&report.skill_id)
    })
}

fn starter_fight_properties(starter: &StarterAvatar) -> impl Iterator<Item = (u32, f32)> {
    let base = [
        (1, 1000.0),
        (2000, 1000.0),
        (1010, 1000.0),
        (2001, 100.0),
        (2002, 100.0),
    ];
    base.into_iter().chain(
        starter
            .energy
            .into_iter()
            .flat_map(|(max, current, value)| [(max, value), (current, value)]),
    )
}

fn avatar_entity_with_motion(
    uid: u32,
    starter: &StarterAvatar,
    motion: &MotionProbe,
) -> SceneEntityProbe {
    let position = motion.position.clone().unwrap_or_else(spawn_position);
    SceneEntityProbe {
        entity_type: 1,
        entity_id: starter.entity(),
        life_state: 1,
        motion: Some(motion.clone()),
        properties: vec![EntityPropertyProbe {
            kind: 4001,
            value: Some(avatar_level()),
        }],
        animator: vec![EmptyMessage {}],
        fight_properties: starter_fight_properties(starter)
            .map(|(kind, value)| FightPropertyProbe { kind, value })
            .collect(),
        avatar: Some(SceneAvatarProbe {
            uid,
            avatar_id: starter.avatar_id,
            guid: starter.guid(uid),
            peer: 1,
            skill_depot: starter.skill_depot,
            skill_levels: starter.skills.iter().map(|skill| (*skill, 1)).collect(),
            equip_ids: vec![starter.weapon],
            flycloak: 140001,
            excel_info: Some(starter.excel.clone()),
            weapon: Some(SceneWeaponProbe {
                entity_id: starter.weapon_entity(),
                item_id: starter.weapon,
                gadget_id: starter.weapon_gadget,
                guid: starter.weapon_guid(uid),
                level: 1,
                promote: 0,
                abilities: Some(AbilityProbe {
                    initialized: true,
                    ..Default::default()
                }),
                ..Default::default()
            }),
            ..Default::default()
        }),
        monster: None,
        npc: None,
        gadget: None,
        client_data: Some(EmptyMessage {}),
        authority: Some(AuthorityProbe {
            abilities: Some(AbilityProbe {
                initialized: true,
                ..Default::default()
            }),
            renderer: Some(EmptyMessage {}),
            ai: Some(SceneAi {
                enabled: true,
                ..Default::default()
            }),
            born_position: Some(position.clone()),
            born_rot: motion.rotation.clone(),
        }),
        int_motion: Some(IntMotionProbe {
            entity_id: starter.entity(),
            position: Some(IntVectorProbe {
                x: (position.axis_a * 1000.0) as i32,
                y: (position.axis_b * 1000.0) as i32,
                z: (position.axis_c * 1000.0) as i32,
            }),
            rotation: motion.rotation.as_ref().map(|rotation| IntVectorProbe {
                x: (rotation.axis_a * 1000.0) as i32,
                y: (rotation.axis_b * 1000.0) as i32,
                z: (rotation.axis_c * 1000.0) as i32,
            }),
            state: motion.state,
        }),
        group_id: 0,
        gadget_detail: None,
        beyond: None,
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct LoginResponse {
    #[prost(int32, tag = "1")]
    pub retcode: i32,
    #[prost(uint32, tag = "15")]
    pub target_uid: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct ScenePeerProbe {
    #[prost(uint32, tag = "5")]
    pub peer: u32,
    #[prost(uint32, tag = "12")]
    pub scene: u32,
    #[prost(uint32, tag = "8")]
    pub token: u32,
    #[prost(uint32, tag = "2")]
    pub host_peer: u32,
}

pub fn scene_peer(scene: u32, token: u32) -> ScenePeerProbe {
    ScenePeerProbe {
        peer: 1,
        scene,
        host_peer: 1,
        token,
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct SceneReadyProbe {
    #[prost(uint32, optional, tag = "11")]
    pub token: Option<u32>,
    #[prost(int32, optional, tag = "7")]
    pub retcode: Option<i32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct SceneInitProbe {
    #[prost(uint32, optional, tag = "3")]
    pub token: Option<u32>,
    #[prost(int32, optional, tag = "1")]
    pub retcode: Option<i32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct SceneDoneProbe {
    #[prost(uint32, optional, tag = "5")]
    pub token: Option<u32>,
    #[prost(int32, optional, tag = "9")]
    pub retcode: Option<i32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct ScenePostProbe {
    #[prost(uint32, optional, tag = "5")]
    pub token: Option<u32>,
    #[prost(int32, optional, tag = "12")]
    pub retcode: Option<i32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct EnterSceneInfoProbe {
    #[prost(message, optional, tag = "1")]
    pub team: Option<TeamEntityProbe>,
    #[prost(uint32, tag = "2")]
    pub current_avatar_entity: u32,
    #[prost(message, repeated, tag = "6")]
    pub avatars: Vec<AvatarEntityProbe>,
    #[prost(message, optional, tag = "3")]
    pub level: Option<LevelEntityProbe>,
    #[prost(uint32, tag = "15")]
    pub token: u32,
}

pub const LOCAL_TEAM_ENTITY: u32 = 0x4800_0003;
pub const LOCAL_LEVEL_ENTITY: u32 = entity_id(11, 4);

#[derive(Clone, PartialEq, Message)]
pub struct TeamEntityProbe {
    #[prost(uint32, tag = "1")]
    pub entity: u32,
    #[prost(message, optional, tag = "2")]
    pub abilities: Option<TeamAbilityState>,
    #[prost(message, optional, tag = "9")]
    pub control: Option<AbilityControl>,
}

#[derive(Clone, PartialEq, Message)]
pub struct TeamAbilityState {
    #[prost(bool, tag = "1")]
    pub is_inited: bool,
    #[prost(message, repeated, tag = "2")]
    dynamic_values: Vec<crate::core_types::AbilityScalar>,
    #[prost(message, repeated, tag = "3")]
    applied_abilities: Vec<native_abilities::ConfiguredAbility>,
    #[prost(message, repeated, tag = "6")]
    pub values: Vec<crate::core_types::AbilityScalar>,
}

impl TeamAbilityState {
    pub fn set_server_gauges<'a>(&mut self, gauges: impl IntoIterator<Item = (&'a str, f32)>) {
        use crate::core_types::{AbilityScalar, AbilityString, ability_string::Kind};
        self.values
            .extend(gauges.into_iter().map(|(key, value)| AbilityScalar {
                key: Some(AbilityString {
                    kind: Some(Kind::Str(key.to_owned())),
                }),
                float_value: value,
            }));
    }

    pub fn set_journal_visibility(&mut self, enabled: bool) {
        let resources = profile_resources::loaded();
        if let Some(visibility) = resources
            .as_deref()
            .and_then(|profile| profile.snezhnaya_content.as_ref())
            .and_then(|content| content.snez_book_visibility.as_ref())
        {
            let value = if enabled {
                visibility.active
            } else {
                visibility.inactive
            };
            self.set_server_gauges([(visibility.key.as_str(), value)]);
        }
    }

    pub fn set_phlogiston(&mut self, current: f32) {
        self.set_shared_gauge(&native_abilities::phlogiston_global_key(), current);
    }

    pub fn set_shared_gauge(&mut self, name: &str, current: f32) {
        use crate::core_types::ability_string::Kind;
        let hash = native_abilities::astralia_resource_hash(name);
        let other = |entry: &crate::core_types::AbilityScalar| match entry
            .key
            .as_ref()
            .and_then(|key| key.kind.as_ref())
        {
            Some(Kind::Hash(key)) => *key != hash,
            Some(Kind::Str(key)) => key != name,
            None => true,
        };
        self.dynamic_values.retain(other);
        self.values.retain(other);
        self.set_server_gauges([(name, current)]);
        if let Some(value) = self.values.last() {
            self.dynamic_values.push(value.clone());
        }
    }

    pub fn set_team_global_value(&mut self, key: &str, value: f32) {
        use crate::core_types::{AbilityScalar, AbilityString, ability_string::Kind};
        let hash = native_abilities::astralia_resource_hash(key);
        self.values.retain(|entry| {
            !matches!(entry.key.as_ref().and_then(|entry_key| entry_key.kind.as_ref()),
                Some(Kind::Hash(existing)) if *existing == hash)
        });
        self.values.push(AbilityScalar {
            key: Some(AbilityString {
                kind: Some(Kind::Hash(hash)),
            }),
            float_value: value,
        });
    }

    pub fn set_moonsign_level(&mut self, level: u8) {
        self.set_team_global_value("SGV_MoonPhaseLevel", f32::from(level));
    }

    pub fn configure_moonsign(
        &mut self,
        control: &AbilityControl,
        parameters: &[(&str, f32)],
    ) -> Option<u32> {
        use crate::core_types::{AbilityScalar, AbilityString, ability_string::Kind};
        const NAME: &str = "TeamAbility_MoonPhase";
        let hash = native_abilities::astralia_resource_hash(NAME);
        let embryo = control
            .embryos
            .iter()
            .find(|entry| entry.name_hash == hash)?;
        self.is_inited = false;
        let name = |name: &str| {
            Some(AbilityString {
                kind: Some(Kind::Str(name.into())),
            })
        };
        self.applied_abilities
            .retain(|ability| ability.id != embryo.id);
        self.applied_abilities
            .push(native_abilities::ConfiguredAbility {
                name: name(NAME),
                override_name: name("Default"),
                overrides: parameters
                    .iter()
                    .map(|&(key, float_value)| AbilityScalar {
                        key: Some(AbilityString {
                            kind: Some(Kind::Hash(native_abilities::astralia_resource_hash(key))),
                        }),
                        float_value,
                    })
                    .collect(),
                id: embryo.id,
            });
        Some(embryo.id)
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct LevelEntityProbe {
    #[prost(uint32, tag = "11")]
    pub entity: u32,
    #[prost(uint32, tag = "6")]
    pub authority_peer: u32,
    #[prost(message, optional, tag = "5")]
    pub abilities: Option<AbilityProbe>,
}

#[derive(Clone, PartialEq, Message)]
pub struct AvatarEntityProbe {
    #[prost(message, repeated, tag = "11")]
    pub tps_weapon_list: Vec<SceneWeaponProbe>,
    #[prost(uint32, tag = "2")]
    pub avatar_entity: u32,
    #[prost(uint64, tag = "7")]
    pub avatar_guid: u64,
    #[prost(uint64, tag = "6")]
    pub weapon_guid: u64,
    #[prost(uint32, tag = "10")]
    pub weapon_entity: u32,
    #[prost(message, optional, tag = "9")]
    pub avatar_abilities: Option<AbilityProbe>,
    #[prost(message, optional, tag = "14")]
    pub weapon_abilities: Option<AbilityProbe>,
}

pub fn enter_scene_info(uid: u32, token: u32) -> EnterSceneInfoProbe {
    EnterSceneInfoProbe {
        token,
        team: Some(TeamEntityProbe {
            entity: entity_id(9, 3),
            abilities: Some(TeamAbilityState {
                is_inited: true,
                ..Default::default()
            }),
            control: Some(ability_control({
                let dynamic = crate::resource::catalogs::team_factions::team_abilities();
                if dynamic.is_empty() {
                    abilities::TEAM
                } else {
                    dynamic
                }
            })),
        }),
        level: Some(LevelEntityProbe {
            entity: LOCAL_LEVEL_ENTITY,
            authority_peer: 1,
            abilities: Some(AbilityProbe {
                initialized: true,
                ..Default::default()
            }),
        }),
        current_avatar_entity: STARTER_TEAM[0].entity(),
        avatars: STARTER_TEAM
            .iter()
            .map(|starter| AvatarEntityProbe {
                tps_weapon_list: Vec::new(),
                avatar_entity: starter.entity(),
                avatar_guid: starter.guid(uid),
                weapon_guid: starter.weapon_guid(uid),
                weapon_entity: starter.weapon_entity(),
                avatar_abilities: Some(AbilityProbe {
                    initialized: true,
                    ..Default::default()
                }),
                weapon_abilities: Some(AbilityProbe {
                    initialized: true,
                    ..Default::default()
                }),
            })
            .collect(),
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct PlayerDataProbe {
    #[prost(string, tag = "5")]
    pub nickname: String,
    #[prost(uint64, tag = "4")]
    pub server_time: u64,
    #[prost(map = "uint32, message", tag = "11")]
    pub properties: std::collections::HashMap<u32, PlayerProperty>,
}

#[derive(Clone, PartialEq, Message)]
pub struct PlayerProperty {
    #[prost(uint32, tag = "1")]
    pub kind: u32,
    #[prost(int64, tag = "2")]
    pub integer: i64,
    #[prost(int64, tag = "4")]
    pub value: i64,
}

pub fn bootstrap_properties() -> std::collections::HashMap<u32, PlayerProperty> {
    use crate::values as v;
    let mut properties: std::collections::HashMap<_, _> = [
        (10002, 850_000),
        (10003, 850_000),
        (10004, 1),
        (10005, 100),
        (10006, 1),
        (10009, 1),
        (10010, 24_000),
        (10011, 24_000),
        (10013, i64::from(v::SANDBOX_PLAYER_LEVEL)),
        (10014, 0),
        (10015, 999_999),
        (10016, 99_999_999),
        (10018, 1),
        (PROP_PLAYER_RESIN, 200),
        (10025, 999_999),
        (10029, 300_000),
        (10059, 0),
        (10100, 1),
    ]
    .into_iter()
    .map(|(kind, value)| {
        (
            kind,
            PlayerProperty {
                kind,
                integer: value,
                value,
            },
        )
    })
    .collect();
    overlay_world_level_properties(&mut properties, v::SANDBOX_WORLD_LEVEL);
    if let Some(resources) = profile_resources::loaded()
        && let Some(stamina) = resources.regional_stamina.as_ref()
    {
        for config in [&stamina.tps, &stamina.dive.properties] {
            if config.maximum > 0 && config.max_property != 0 && config.current_property != 0 {
                let value = i64::from(config.maximum) * 100;
                properties.extend(integer_player_property(config.max_property, value).properties);
                properties
                    .extend(integer_player_property(config.current_property, value).properties);
            }
        }
    }
    properties
}

pub fn overlay_world_level_properties(
    properties: &mut std::collections::HashMap<u32, PlayerProperty>,
    level: u32,
) {
    if let Some(keys) = profile_resources::world_level_properties() {
        properties.extend(world_level_property_updates(keys, level));
    }
}

pub fn world_level_property_updates(
    keys: profile_resources::WorldLevelProperties,
    level: u32,
) -> std::collections::HashMap<u32, PlayerProperty> {
    [
        (keys.current, i64::from(level)),
        (keys.limit, i64::from(crate::values::SANDBOX_WORLD_LEVEL)),
        (keys.cooldown, 0),
    ]
    .into_iter()
    .flat_map(|(kind, value)| integer_player_property(kind, value).properties)
    .collect()
}

pub const STORE_WEIGHT_NOTIFY: u16 = 8765;
pub const BAG_SELECTION_STATE_NOTIFY: u16 = 27039;

#[derive(Clone, PartialEq, Message)]
pub struct StoreWeightLimit {
    #[prost(int32, tag = "2")]
    pub store: i32,
    #[prost(uint32, tag = "7")]
    pub capacity: u32,
    #[prost(uint32, tag = "4")]
    pub capacity4: u32,
    #[prost(uint32, tag = "5")]
    pub capacity5: u32,
    #[prost(uint32, tag = "9")]
    pub capacity9: u32,
    #[prost(uint32, tag = "10")]
    pub capacity10: u32,
    #[prost(uint32, tag = "12")]
    pub capacity12: u32,
    #[prost(uint32, tag = "14")]
    pub capacity14: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct StoreBootstrap {
    #[prost(int32, tag = "7")]
    pub store: i32,
    #[prost(uint32, tag = "9")]
    pub capacity: u32,
    #[prost(message, repeated, tag = "15")]
    pub items: Vec<StoreItem>,
}

#[derive(Clone, PartialEq, Message)]
pub struct TpsWeaponItem {
    #[prost(uint32, repeated, tag = "2")]
    pub accessory_id_list: Vec<u32>,
    #[prost(map = "uint32, uint32", tag = "3")]
    pub affix_map: std::collections::HashMap<u32, u32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct StoreItem {
    #[prost(uint32, tag = "1")]
    pub item_id: u32,
    #[prost(uint64, tag = "2")]
    pub guid: u64,
    #[prost(message, optional, tag = "6")]
    pub equipment: Option<EquipmentItem>,
    #[prost(message, optional, tag = "5")]
    pub material: Option<MaterialItem>,
    #[prost(message, optional, tag = "7")]
    pub furniture: Option<FurnitureItem>,
    #[prost(message, optional, tag = "8")]
    pub beyond_material: Option<MaterialItem>,
    #[prost(message, optional, tag = "9")]
    pub facility: Option<FacilityItem>,
    #[prost(message, optional, tag = "10")]
    pub tps_weapon: Option<TpsWeaponItem>,
}

#[derive(Clone, PartialEq, Message)]
pub struct FacilityItem {
    #[prost(uint32, tag = "1")]
    pub count: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct FurnitureItem {
    #[prost(uint32, tag = "1")]
    pub count: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct MaterialItem {
    #[prost(uint32, tag = "1")]
    pub count: u32,
}

pub const STORE_CHANGE_NOTIFY: u16 = 7228;
pub const STORE_DELETE_NOTIFY: u16 = 29573;

#[derive(Clone, PartialEq, Message)]
pub struct StoreDelete {
    #[prost(int32, tag = "14")]
    pub store: i32,
    #[prost(uint64, repeated, tag = "5")]
    pub guids: Vec<u64>,
}

#[derive(Clone, PartialEq, Message)]
pub struct StoreChange {
    #[prost(int32, tag = "1")]
    pub store: i32,
    #[prost(message, repeated, tag = "8")]
    pub items: Vec<StoreItem>,
}

#[derive(Clone, PartialEq, Message)]
pub struct ReliquaryItem {
    #[prost(uint32, tag = "1")]
    pub level: u32,
    #[prost(uint32, tag = "2")]
    pub exp: u32,
    #[prost(uint32, tag = "3")]
    pub promote_level: u32,
    #[prost(uint32, tag = "4")]
    pub main_prop: u32,
    #[prost(uint32, repeated, tag = "5")]
    pub append_props: Vec<u32>,
    #[prost(bool, tag = "6")]
    pub is_relic_starred: bool,
}

#[derive(Clone, PartialEq, Message)]
pub struct EquipmentItem {
    #[prost(message, optional, tag = "1")]
    pub reliquary: Option<ReliquaryItem>,
    #[prost(message, optional, tag = "2")]
    pub weapon: Option<WeaponItem>,
    #[prost(bool, tag = "3")]
    pub is_locked: bool,
}

#[derive(Clone, PartialEq, Message)]
pub struct WeaponItem {
    #[prost(uint32, tag = "1")]
    pub level: u32,
    #[prost(uint32, tag = "3")]
    pub promote: u32,
    #[prost(map = "uint32, uint32", tag = "4")]
    pub affixes: std::collections::HashMap<u32, u32>,
}

pub fn store_bootstrap(uid: u32) -> StoreBootstrap {
    StoreBootstrap {
        store: 1,
        capacity: 20_000,
        items: STARTER_TEAM
            .iter()
            .map(|starter| StoreItem {
                item_id: starter.weapon,
                guid: starter.weapon_guid(uid),
                material: None,
                equipment: Some(EquipmentItem {
                    reliquary: None,
                    is_locked: false,
                    weapon: Some(WeaponItem {
                        level: 1,
                        ..Default::default()
                    }),
                }),
                beyond_material: None,
                facility: None,
                furniture: None,
                tps_weapon: None,
            })
            .collect(),
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct AvatarBootstrap {
    #[prost(uint32, repeated, tag = "2")]
    pub backup_team_order: Vec<u32>,
    #[prost(uint32, repeated, tag = "3")]
    pub owned_trace_effects: Vec<u32>,
    #[prost(message, repeated, tag = "4")]
    pub avatars: Vec<AvatarProbe>,
    #[prost(map = "uint32, message", tag = "8")]
    pub teams: std::collections::HashMap<u32, AvatarTeamProbe>,
    #[prost(uint32, repeated, tag = "9")]
    pub owned_costumes: Vec<u32>,
    #[prost(uint32, tag = "10")]
    pub current_team: u32,
    #[prost(uint32, repeated, tag = "14")]
    pub owned_flycloaks: Vec<u32>,
    #[prost(uint64, tag = "15")]
    pub selected_guid: u64,
}

#[derive(Clone, PartialEq, Message)]
pub struct AvatarTeamProbe {
    #[prost(uint64, repeated, tag = "8")]
    pub guids: Vec<u64>,
    #[prost(string, tag = "11")]
    pub name: String,
}

pub const AVATAR_TEAM_ALL_DATA: u16 = 22766;

#[derive(Clone, PartialEq, Message)]
pub struct AvatarTeamAllData {
    #[prost(map = "uint32, message", tag = "11")]
    pub teams: std::collections::HashMap<u32, AvatarTeamProbe>,
    #[prost(uint32, tag = "12")]
    pub current_team: u32,
    #[prost(uint32, repeated, tag = "10")]
    pub backup_team_order: Vec<u32>,
}

pub const AVATAR_TEAM_RESONANCE: u16 = 23337;
pub const AVATAR_SKILL_DEPOT_CHANGE: u16 = 8551;

#[derive(Clone, PartialEq, Message)]
pub struct AvatarSkillDepotChange {
    #[prost(uint64, tag = "2")]
    pub guid: u64,
    #[prost(uint32, tag = "13")]
    pub entity: u32,
    #[prost(uint32, tag = "12")]
    pub depot: u32,
    #[prost(uint32, tag = "3")]
    pub constellation: u32,
    #[prost(map = "uint32, uint32", tag = "10")]
    pub skill_levels: std::collections::HashMap<u32, u32>,
    #[prost(map = "uint32, uint32", tag = "11")]
    pub extra_levels: std::collections::HashMap<u32, u32>,
    #[prost(uint32, repeated, tag = "5")]
    pub inherent: Vec<u32>,
    #[prost(uint32, repeated, tag = "1")]
    pub talents: Vec<u32>,
    #[prost(uint32, repeated, tag = "8")]
    pub unlocked_depots: Vec<u32>,
    #[prost(uint32, repeated, tag = "14")]
    pub special: Vec<u32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct AvatarTeamResonance {
    #[prost(message, repeated, tag = "12")]
    pub avatars: Vec<AvatarResonance>,
}

#[derive(Clone, PartialEq, Message)]
pub struct AvatarResonance {
    #[prost(uint64, tag = "5")]
    pub guid: u64,
    #[prost(uint32, tag = "7")]
    pub entity: u32,
    #[prost(uint32, repeated, tag = "9")]
    pub add: Vec<u32>,
    #[prost(uint32, repeated, tag = "15")]
    pub remove: Vec<u32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct AvatarSkillInfo {
    #[prost(uint32, tag = "1")]
    pub pass_cd_time: u32,
    #[prost(uint32, repeated, tag = "2")]
    pub full_cd_time_list: Vec<u32>,
    #[prost(uint32, tag = "3")]
    pub max_charge_count: u32,
}

pub const AVATAR_SKILL_INFO_NOTIFY: u16 = 477;

#[derive(Clone, PartialEq, Message)]
pub struct AvatarSkillInfoNotify {
    #[prost(map = "uint32, message", tag = "11")]
    pub skills: std::collections::HashMap<u32, AvatarSkillInfo>,
    #[prost(uint64, tag = "14")]
    pub guid: u64,
}

#[derive(Clone, PartialEq, Message)]
pub struct FetterData {
    #[prost(uint32, tag = "1")]
    pub fetter_id: u32,
    #[prost(uint32, tag = "2")]
    pub fetter_state: u32,
    #[prost(uint32, repeated, tag = "3")]
    pub cond_index_list: Vec<u32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct AvatarFetterInfo {
    #[prost(uint32, tag = "1")]
    pub exp_number: u32,
    #[prost(uint32, tag = "2")]
    pub exp_level: u32,
    #[prost(uint32, repeated, tag = "3")]
    pub open_id_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "4")]
    pub finish_id_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "5")]
    pub rewarded_fetter_level_list: Vec<u32>,
    #[prost(message, repeated, tag = "6")]
    pub fetter_list: Vec<FetterData>,
}

impl AvatarFetterInfo {
    pub fn default_friendship() -> Self {
        Self {
            exp_number: 0,
            exp_level: 10,
            open_id_list: Vec::new(),
            finish_id_list: Vec::new(),
            rewarded_fetter_level_list: Vec::new(),
            fetter_list: Vec::new(),
        }
    }

    pub fn for_avatar(avatar_id: u32) -> Self {
        let mut info = Self::default_friendship();
        if let Some(res) = profile_resources::loaded()
            && let Some(ids) = res.avatar_fetters.get(&avatar_id)
        {
            info.finish_id_list = ids.clone();
            info.fetter_list = ids
                .iter()
                .map(|&fetter_id| FetterData {
                    fetter_id,
                    fetter_state: 3,
                    cond_index_list: Vec::new(),
                })
                .collect();
        }
        info
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct BeyondCostumePieceInfo {
    #[prost(uint32, tag = "1")]
    pub costume_id: u32,
    #[prost(uint32, tag = "2")]
    pub costume_slot_index: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct BeyondCostumePieceAdjustment {
    #[prost(uint32, tag = "1")]
    pub beyond_config_id: u32,
    #[prost(uint32, tag = "2")]
    pub beyond_entry_id: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct BeyondCostumeSetDetail {
    #[prost(message, repeated, tag = "1")]
    pub piece_info: Vec<BeyondCostumePieceInfo>,
    #[prost(message, repeated, tag = "2")]
    pub piece_adjustment: Vec<BeyondCostumePieceAdjustment>,
}

#[derive(Clone, PartialEq, Message)]
pub struct BeyondCostumeSetInfo {
    #[prost(uint32, tag = "1")]
    pub style_index: u32,
    #[prost(message, optional, tag = "2")]
    pub costume_set: Option<BeyondCostumeSetDetail>,
    #[prost(message, optional, tag = "3")]
    pub makeup_set: Option<BeyondCostumeSetDetail>,
}

pub fn doll_defaults_for_avatar(avatar_id: u32) -> (Option<BeyondCostumeSetInfo>, u32) {
    let Some(res) = profile_resources::loaded() else {
        return (None, 0);
    };
    let Some(doll) = res.beyond_doll.as_ref() else {
        return (None, 0);
    };
    let is_boy = doll.doll_boy_ids.contains(&avatar_id);
    let is_girl = doll.doll_girl_ids.contains(&avatar_id);
    if !is_boy && !is_girl {
        return (None, 0);
    }
    let voice = if is_boy {
        doll.boy_voices.first()
    } else {
        doll.girl_voices.first()
    };
    let voice_id = voice.copied().unwrap_or_default();
    let preset_ids = res.beyond_hall.as_ref().map(|bh| {
        if is_boy {
            bh.starter_presets.boy.as_slice()
        } else {
            bh.starter_presets.girl.as_slice()
        }
    });
    let Some(preset) = preset_ids
        .filter(|ids| !ids.is_empty() && ids.iter().all(|id| doll.costume_ids.contains(id)))
    else {
        return (None, voice_id);
    };
    let (costume, appearance) = match doll.outfit_pieces(preset.iter().copied()) {
        Ok(pieces) => pieces,
        Err(_) => return (None, voice_id),
    };
    let set_info = BeyondCostumeSetInfo {
        style_index: 0,
        costume_set: Some(BeyondCostumeSetDetail {
            piece_info: costume,
            ..Default::default()
        }),
        makeup_set: Some(BeyondCostumeSetDetail {
            piece_info: appearance,
            ..Default::default()
        }),
    };
    (Some(set_info), voice_id)
}

#[derive(Clone, PartialEq, Message)]
pub struct TrialAvatarInfo {
    #[prost(uint32, tag = "1")]
    pub trial_avatar_id: u32,
}
#[derive(Clone, PartialEq, Message)]
pub struct MirrorAvatarInfo {
    #[prost(uint32, tag = "1")]
    pub copy_from_avatar_type: u32,
    #[prost(uint64, tag = "2")]
    pub guid: u64,
}
#[derive(Clone, PartialEq, Message)]
pub struct AvatarProbe {
    #[prost(message, repeated, tag = "37")]
    pub tps_weapon_list: Vec<SceneWeaponProbe>,
    #[prost(message, optional, tag = "9")]
    pub trial_avatar_info: Option<TrialAvatarInfo>,
    #[prost(message, optional, tag = "28")]
    pub mirror_avatar_info: Option<MirrorAvatarInfo>,
    #[prost(uint32, repeated, tag = "6")]
    pub talents: Vec<u32>,
    #[prost(uint32, repeated, tag = "14")]
    pub inherent: Vec<u32>,
    #[prost(uint32, repeated, tag = "35")]
    pub special: Vec<u32>,
    #[prost(map = "uint32, uint32", tag = "17")]
    pub extra_levels: std::collections::HashMap<u32, u32>,
    #[prost(uint32, tag = "1")]
    pub avatar_id: u32,
    #[prost(uint64, tag = "2")]
    pub guid: u64,
    #[prost(uint64, repeated, tag = "5")]
    pub equip_guids: Vec<u64>,
    #[prost(map = "uint32, message", tag = "3")]
    pub properties: std::collections::HashMap<u32, PlayerProperty>,
    #[prost(uint32, tag = "4")]
    pub life_state: u32,
    #[prost(map = "uint32, float", tag = "7")]
    pub fight_properties: std::collections::HashMap<u32, f32>,
    #[prost(map = "uint32, message", tag = "10")]
    pub skill_info: std::collections::HashMap<u32, AvatarSkillInfo>,
    #[prost(uint32, tag = "11")]
    pub skill_depot: u32,
    #[prost(message, optional, tag = "12")]
    pub fetter_info: Option<AvatarFetterInfo>,
    #[prost(uint32, tag = "13")]
    pub core_proud_skill_level: u32,
    #[prost(map = "uint32, uint32", tag = "15")]
    pub skill_levels: std::collections::HashMap<u32, u32>,
    #[prost(bool, tag = "18")]
    pub is_focus: bool,
    #[prost(uint32, tag = "19")]
    pub avatar_type: u32,
    #[prost(uint32, tag = "21")]
    pub flycloak: u32,
    #[prost(uint32, tag = "25")]
    pub costume_id: u32,
    #[prost(message, optional, tag = "26")]
    pub excel_info: Option<AvatarExcelProbe>,
    #[prost(uint32, tag = "31")]
    pub trace_effect_id: u32,
    #[prost(uint32, tag = "32")]
    pub weapon_skin_id: u32,
    #[prost(message, optional, tag = "33")]
    pub avatar_costume_set: Option<BeyondCostumeSetInfo>,
    #[prost(uint32, tag = "34")]
    pub voice_id: u32,
    #[prost(uint32, repeated, tag = "36")]
    pub unlocked_skill_depot_id_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "38")]
    pub ornament_ids: Vec<u32>,
}

pub fn avatar_bootstrap(uid: u32) -> AvatarBootstrap {
    let (owned_flycloaks, owned_costumes, owned_trace_effects) = profile_resources::loaded()
        .and_then(|r| r.cosmetics_extra.clone())
        .map(|c| (c.flycloaks, c.costumes, c.traces))
        .unwrap_or_else(|| {
            (
                basic_features::ALL_FLYCLOAK_IDS.to_vec(),
                basic_features::ALL_ALT_COSTUME_IDS.to_vec(),
                Vec::new(),
            )
        });
    AvatarBootstrap {
        backup_team_order: vec![1],
        owned_trace_effects,
        avatars: STARTER_TEAM
            .iter()
            .map(|starter| avatar_info(uid, starter))
            .collect(),
        teams: [(
            1,
            AvatarTeamProbe {
                guids: STARTER_TEAM
                    .iter()
                    .map(|starter| starter.guid(uid))
                    .collect(),
                name: "Player".into(),
            },
        )]
        .into(),
        owned_costumes,
        current_team: 1,
        owned_flycloaks,
        selected_guid: STARTER_TEAM[0].guid(uid),
    }
}

fn avatar_info(uid: u32, starter: &StarterAvatar) -> AvatarProbe {
    let (avatar_costume_set, voice_id) = doll_defaults_for_avatar(starter.avatar_id);
    AvatarProbe {
        tps_weapon_list: Vec::new(),
        avatar_id: starter.avatar_id,
        guid: starter.guid(uid),
        life_state: 1,
        equip_guids: vec![starter.weapon_guid(uid)],
        properties: [(4001, avatar_level())].into(),
        fight_properties: starter_fight_properties(starter).collect(),
        skill_depot: starter.skill_depot,
        fetter_info: Some(AvatarFetterInfo::for_avatar(starter.avatar_id)),
        skill_info: Default::default(),
        skill_levels: starter.skills.iter().map(|skill| (*skill, 1)).collect(),
        is_focus: false,
        avatar_type: 1,
        trial_avatar_info: None,
        mirror_avatar_info: None,
        flycloak: 140001,
        costume_id: 0,
        excel_info: Some(starter.excel.clone()),
        trace_effect_id: 0,
        weapon_skin_id: 0,
        avatar_costume_set,
        voice_id,
        unlocked_skill_depot_id_list: Vec::new(),
        ornament_ids: Vec::new(),
        talents: Vec::new(),
        inherent: Vec::new(),
        special: Vec::new(),
        extra_levels: Default::default(),
        core_proud_skill_level: 0,
    }
}

fn avatar_level() -> PlayerProperty {
    PlayerProperty {
        kind: 4001,
        integer: 1,
        value: 1,
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct SceneTeamBootstrap {
    #[prost(message, repeated, tag = "2")]
    pub avatars: Vec<SceneTeamAvatarProbe>,
}

#[derive(Clone, PartialEq, Message)]
pub struct SceneTeamAvatarProbe {
    #[prost(message, repeated, tag = "1119")]
    pub tps_weapon_list: Vec<SceneWeaponProbe>,
    #[prost(message, optional, tag = "1")]
    pub avatar_abilities: Option<AbilityProbe>,
    #[prost(message, optional, tag = "2")]
    pub weapon_abilities: Option<AbilityProbe>,
    #[prost(bool, tag = "4")]
    pub current: bool,
    #[prost(bool, tag = "1276")]
    pub on_scene: bool,
    #[prost(message, optional, tag = "5")]
    pub control: Option<AbilityControl>,
    #[prost(uint64, tag = "6")]
    pub avatar_guid: u64,
    #[prost(message, optional, tag = "7")]
    pub avatar_info: Option<AvatarProbe>,
    #[prost(uint32, tag = "8")]
    pub weapon_entity: u32,
    #[prost(message, optional, tag = "9")]
    pub scene_avatar: Option<SceneAvatarProbe>,
    #[prost(message, optional, tag = "10")]
    pub entity: Option<SceneEntityProbe>,
    #[prost(uint32, tag = "11")]
    pub scene: u32,
    #[prost(uint32, tag = "13")]
    pub uid: u32,
    #[prost(uint64, tag = "14")]
    pub weapon_guid: u64,
    #[prost(uint32, tag = "15")]
    pub avatar_entity: u32,
}

impl SceneTeamAvatarProbe {
    pub fn resonance_eligible(&self) -> bool {
        self.avatar_info
            .as_ref()
            .is_some_and(|info| info.avatar_type != 2)
    }
}

pub fn scene_team(uid: u32) -> SceneTeamBootstrap {
    scene_team_at(uid, 3, &MotionProbe::at(spawn_position()))
}

pub fn scene_team_at(uid: u32, scene: u32, motion: &MotionProbe) -> SceneTeamBootstrap {
    SceneTeamBootstrap {
        avatars: STARTER_TEAM
            .iter()
            .enumerate()
            .map(|(index, starter)| {
                let entity = avatar_entity_with_motion(uid, starter, motion);
                let avatar = avatar_info(uid, starter);
                SceneTeamAvatarProbe {
                    tps_weapon_list: Vec::new(),
                    avatar_abilities: Some(AbilityProbe {
                        initialized: true,
                        ..Default::default()
                    }),
                    weapon_abilities: Some(AbilityProbe {
                        initialized: true,
                        ..Default::default()
                    }),
                    current: index == 0,
                    on_scene: index == 0,
                    control: Some(ability_control(starter.ability_hashes)),
                    avatar_guid: avatar.guid,
                    avatar_info: Some(avatar),
                    weapon_entity: starter.weapon_entity(),
                    scene_avatar: entity.avatar.clone(),
                    entity: Some(entity),
                    scene,
                    uid,
                    weapon_guid: starter.weapon_guid(uid),
                    avatar_entity: starter.entity(),
                }
            })
            .collect(),
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct TokenFailure {
    #[prost(int32, tag = "5")]
    pub retcode: i32,
}

#[derive(Clone, PartialEq, Message)]
struct TokenSuccess {
    #[prost(int32, optional, tag = "5")]
    retcode: Option<i32>,
    #[prost(string, tag = "8")]
    account_uid: String,
    #[prost(uint32, tag = "12")]
    uid: u32,
    #[prost(uint32, tag = "191")]
    key_id: u32,
    #[prost(string, tag = "949")]
    server_rand_key: String,
    #[prost(string, tag = "1339")]
    sign: String,
}

pub fn encode_token_success(
    account_uid: &str,
    uid: u32,
    server_rand_key: &str,
    sign: &str,
    key_id: u32,
) -> Vec<u8> {
    TokenSuccess {
        retcode: Some(0),
        account_uid: account_uid.into(),
        uid,
        key_id,
        server_rand_key: server_rand_key.into(),
        sign: sign.into(),
    }
    .encode_to_vec()
}

#[derive(Clone, PartialEq, Message)]
struct TokenRequest {
    #[prost(string, tag = "8")]
    account_uid: String,
    #[prost(string, tag = "15")]
    account_token: String,
    #[prost(string, tag = "220")]
    client_rand_key: String,
    #[prost(uint32, tag = "1488")]
    key_id: u32,
}

pub fn decode_token(body: &[u8]) -> Result<Command, ProtocolError> {
    if body.len() > 4096 {
        return Err(ProtocolError::Budget);
    }
    wire_budget::check_u32(body, &[1488])?;
    let request = TokenRequest::decode(body)?;
    if request.account_uid.is_empty()
        || request.account_uid.len() > 128
        || !(32..=512).contains(&request.account_token.len())
        || request.client_rand_key.is_empty()
        || request.client_rand_key.len() > 1024
        || request.key_id == 0
    {
        return Err(ProtocolError::InvalidInput);
    }
    Ok(Command::Token {
        account: request.account_uid,
        token: request.account_token,
        client_rand_key: request.client_rand_key,
        key_id: request.key_id,
    })
}

pub const TOWER_SURRENDER_RSP: u16 = 2241;
pub const BUY_BATTLE_PASS_LEVEL_ALT_RSP: u16 = 21756;
pub const RETRY_SETTLE_RSP: u16 = 22479;
pub const USER_REFRESH_HEALTH_EMPTY_REQ: u16 = 26566;
pub const CULTIVATE_PLAYER_REQ: u16 = 28548;

pub mod availability {
    use std::collections::BTreeSet;

    use prost::Message;

    pub const PASS_ALL: u16 = 27535;
    pub const PASS_SCHEDULE_UPDATE: u16 = 29553;
    pub const EVENT_SCHEDULE: u16 = 164;
    pub const EVENT_INFO: u16 = 23991;
    pub const EVENT_UPDATE: u16 = 8192;
    pub const OPEN_STATE_UPDATE: u16 = 24768;
    pub const PUSH_TIPS_ALL_DATA: u16 = 6205;
    pub const SERVER_RED_POINT_RECORD_NOTIFY: u16 = 26260;

    #[derive(Clone, PartialEq, Message)]
    pub struct ServerRedPointRecordNotify {
        #[prost(uint32, repeated, packed = "true", tag = "1")]
        pub words: Vec<u32>,
        #[prost(string, tag = "15")]
        pub version: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PushTipsAllData {
        #[prost(message, repeated, tag = "9")]
        tips: Vec<PushTipsData>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct PushTipsData {
        #[prost(uint32, tag = "14")]
        id: u32,
        #[prost(uint32, tag = "10")]
        state: u32,
    }

    pub fn tutorial_codex() -> PushTipsAllData {
        tutorial_codex_with_read(&std::collections::BTreeSet::new())
    }

    pub fn tutorial_codex_with_read(
        read_tips: &std::collections::BTreeSet<u32>,
    ) -> PushTipsAllData {
        if let Some(res) = super::profile_resources::loaded()
            && let Some(codex) = &res.codex
            && !codex.push_tip_ids.is_empty()
        {
            return PushTipsAllData {
                tips: codex
                    .push_tip_ids
                    .iter()
                    .map(|&id| {
                        let auto_finish = codex.auto_finish_push_tips.binary_search(&id).is_ok();
                        let state = if auto_finish || read_tips.contains(&id) {
                            3
                        } else {
                            1
                        };
                        PushTipsData { id, state }
                    })
                    .collect(),
            };
        }
        PushTipsAllData { tips: Vec::new() }
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct OpenStateUpdate {
        #[prost(map = "uint32, uint32", tag = "2")]
        pub states: std::collections::HashMap<u32, u32>,
    }

    pub fn activity_entry() -> OpenStateUpdate {
        OpenStateUpdate {
            states: [(121, 1)].into(),
        }
    }

    pub const SNEZHNAYA_BOOK_OPEN_STATE: u32 = 7025;

    pub fn snezhnaya_book_unlock() -> OpenStateUpdate {
        OpenStateUpdate {
            states: [
                SNEZHNAYA_BOOK_OPEN_STATE,
                7010,
                7014,
                7015,
                7016,
                7020,
                7021,
                7022,
                7055,
                7058,
                7200,
                7201,
            ]
            .into_iter()
            .map(|id| (id, 1))
            .collect(),
        }
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PassAll {
        #[prost(bool, tag = "1")]
        battle_pass_flag: bool,
        #[prost(uint32, tag = "4")]
        plan: u32,
        #[prost(message, optional, tag = "7")]
        schedule: Option<PassSchedule>,
        #[prost(message, repeated, tag = "12")]
        missions: Vec<PassMission>,
        #[prost(bool, tag = "14")]
        have_schedule: bool,
        #[prost(bool, tag = "15")]
        viewed: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PassMission {
        #[prost(uint32, tag = "2")]
        pub cur_progress: u32,
        #[prost(uint32, tag = "3")]
        pub mission_id: u32,
        #[prost(uint32, tag = "5")]
        pub reward_battle_pass_point: u32,
        #[prost(uint32, tag = "7")]
        pub total_progress: u32,
        #[prost(uint32, tag = "10")]
        pub mission_type: u32,
        #[prost(uint32, tag = "15")]
        pub mission_status: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PassRewardPlanOption {
        #[prost(uint32, tag = "6")]
        pub battle_pass_plan: u32,
        #[prost(uint32, tag = "11")]
        pub plan_option_id: u32,
        #[prost(bool, tag = "15")]
        pub plan_option_flag: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PassProduct {
        #[prost(string, tag = "2")]
        pub battle_desc: String,
        #[prost(string, tag = "4")]
        pub name: String,
        #[prost(string, tag = "7")]
        pub battle_title: String,
        #[prost(string, tag = "10")]
        pub pass_product_str: String,
        #[prost(string, tag = "11")]
        pub battle_name: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PassRewardTag {
        #[prost(uint32, tag = "5")]
        pub config_id: u32,
        #[prost(uint32, tag = "10")]
        pub unlock_status: u32,
        #[prost(uint32, tag = "11")]
        pub reward_id: u32,
        #[prost(uint32, tag = "13")]
        pub level: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PassSchedule {
        #[prost(uint32, tag = "1")]
        pub battle_config_id: u32,
        #[prost(uint32, tag = "2")]
        pub battle_entry_id: u32,
        #[prost(bool, tag = "3")]
        pub pass_schedule_flag: bool,
        #[prost(message, optional, tag = "4")]
        pub product_info: Option<PassProduct>,
        #[prost(uint32, tag = "5")]
        pub begin: u32,
        #[prost(uint32, tag = "6")]
        pub level: u32,
        #[prost(message, repeated, tag = "7")]
        pub reward_taken_list: Vec<PassRewardTag>,
        #[prost(bool, tag = "8")]
        pub is_extra_paid_reward_taken: bool,
        #[prost(uint32, tag = "9")]
        pub id: u32,
        #[prost(uint32, tag = "10")]
        pub unlock: u32,
        #[prost(message, repeated, tag = "11")]
        pub reward_plan_option_list: Vec<PassRewardPlanOption>,
        #[prost(message, optional, tag = "12")]
        pub cycle: Option<PassCycle>,
        #[prost(uint32, tag = "13")]
        pub point: u32,
        #[prost(bool, tag = "14")]
        pub viewed: bool,
        #[prost(uint32, tag = "15")]
        pub end: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PassScheduleUpdateNotify {
        #[prost(uint32, tag = "3")]
        pub battle_pass_plan: u32,
        #[prost(bool, tag = "4")]
        pub battle_pass_flag: bool,
        #[prost(bool, tag = "10")]
        pub have_cur_schedule: bool,
        #[prost(bool, tag = "14")]
        pub is_viewed: bool,
        #[prost(message, optional, tag = "15")]
        pub cur_schedule: Option<PassSchedule>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PassCycle {
        #[prost(uint32, tag = "2")]
        pub begin: u32,
        #[prost(uint32, tag = "3")]
        pub index: u32,
        #[prost(uint32, tag = "8")]
        pub end: u32,
    }

    pub fn pass(begin: u32, end: u32) -> PassAll {
        pass_with_state(begin, end, 1, 50, 0, &[])
    }

    pub fn pass_with_state(
        begin: u32,
        end: u32,
        plan: u32,
        level: u32,
        point: u32,
        taken_rewards: &[(u32, u32, u32)],
    ) -> PassAll {
        let bp = super::profile_resources::loaded().and_then(|r| r.battle_pass.clone());
        let schedule_id = bp
            .as_ref()
            .map(|b| b.schedule_id)
            .filter(|&id| id > 0)
            .unwrap_or(0);
        let selected_plan = if (1..=4).contains(&plan) { plan } else { 1 };
        let plan_options: Vec<PassRewardPlanOption> = bp
            .as_ref()
            .map(|b| {
                let opts: Vec<u32> = if !b.plan_options.is_empty() {
                    b.plan_options.clone()
                } else {
                    vec![1, 2, 3, 4]
                };
                opts.into_iter()
                    .map(|opt_id| PassRewardPlanOption {
                        battle_pass_plan: opt_id,
                        plan_option_id: opt_id,
                        plan_option_flag: opt_id == selected_plan,
                    })
                    .collect()
            })
            .unwrap_or_default();
        let reward_taken_list: Vec<PassRewardTag> = taken_rewards
            .iter()
            .copied()
            .filter(|&(unlock_status, lv, reward_id)| {
                (unlock_status == 1 || unlock_status == 2)
                    && (1..=50).contains(&lv)
                    && reward_id > 0
            })
            .map(|(unlock_status, lv, reward_id)| PassRewardTag {
                config_id: 0,
                unlock_status,
                reward_id,
                level: lv,
            })
            .collect();
        let missions: Vec<PassMission> = bp
            .as_ref()
            .map(|b| {
                b.missions
                    .iter()
                    .take(64)
                    .map(|m| PassMission {
                        cur_progress: m.total_progress.max(1),
                        mission_id: m.mission_id,
                        reward_battle_pass_point: m.add_point.max(120),
                        total_progress: m.total_progress.max(1),
                        mission_type: m.mission_type.clamp(1, 3),
                        mission_status: 2,
                    })
                    .collect()
            })
            .unwrap_or_default();
        PassAll {
            battle_pass_flag: schedule_id > 0,
            plan: selected_plan,
            schedule: (schedule_id > 0).then(|| PassSchedule {
                battle_config_id: 1,
                battle_entry_id: 0,
                pass_schedule_flag: false,
                product_info: Some(PassProduct {
                    battle_desc: String::new(),
                    name: "ys_battlepass_normal".to_string(),
                    battle_title: "ys_battlepass_extra".to_string(),
                    pass_product_str: "ys_battlepass_upgrade".to_string(),
                    battle_name: String::new(),
                }),
                begin,
                level: level.max(1),
                reward_taken_list,
                is_extra_paid_reward_taken: false,
                id: schedule_id,
                unlock: 2,
                reward_plan_option_list: plan_options,
                cycle: Some(PassCycle {
                    begin,
                    index: 1,
                    end,
                }),
                point,
                viewed: true,
                end,
            }),
            missions,
            have_schedule: schedule_id > 0,
            viewed: true,
        }
    }

    pub fn pass_schedule_update(
        begin: u32,
        end: u32,
        plan: u32,
        level: u32,
        point: u32,
        taken_rewards: &[(u32, u32, u32)],
    ) -> PassScheduleUpdateNotify {
        let full = pass_with_state(begin, end, plan, level, point, taken_rewards);
        PassScheduleUpdateNotify {
            battle_pass_plan: full.plan,
            battle_pass_flag: full.battle_pass_flag,
            have_cur_schedule: full.have_schedule,
            is_viewed: full.viewed,
            cur_schedule: full.schedule,
        }
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EventSchedules {
        #[prost(message, repeated, tag = "9")]
        schedules: Vec<EventSchedule>,
    }

    impl EventSchedules {
        pub fn open_window(&self, schedule_id: u32, now: u32) -> Option<(u32, u32)> {
            self.schedules
                .iter()
                .find(|event| {
                    event.schedule == schedule_id
                        && event.open
                        && (event.begin..=event.end).contains(&now)
                })
                .map(|event| (event.begin, event.end))
        }
    }

    #[derive(Clone, PartialEq, Message)]
    struct EventSchedule {
        #[prost(uint32, tag = "8")]
        activity: u32,
        #[prost(uint32, tag = "13")]
        schedule: u32,
        #[prost(uint32, tag = "7")]
        begin: u32,
        #[prost(uint32, tag = "14")]
        end: u32,
        #[prost(bool, tag = "12")]
        open: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EventInfos {
        #[prost(message, repeated, tag = "7")]
        events: Vec<EventInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EventUpdate {
        #[prost(message, optional, tag = "6")]
        info: Option<EventInfo>,
    }

    impl EventInfos {
        pub fn week_active_update(&self, schedule: u32) -> Option<EventUpdate> {
            let info = self
                .events
                .iter()
                .find(|event| event.schedule == schedule && event.week_active.is_some())?;
            Some(EventUpdate {
                info: Some(info.clone()),
            })
        }

        pub fn with_week_active_selection(
            mut self,
            selections: &std::collections::BTreeMap<u32, u32>,
        ) -> Self {
            for event in &mut self.events {
                if let Some(detail) = &mut event.week_active {
                    detail.avatar = selections.get(&event.schedule).copied().unwrap_or_default();
                }
            }
            self
        }

        pub fn with_stygian(mut self, detail: super::stygian::Detail) -> Self {
            if let Some(event) = self
                .events
                .iter_mut()
                .find(|event| event.ley_line.is_some())
            {
                event.ley_line = Some(detail);
            }
            self
        }
        pub fn updates(&self) -> impl ExactSizeIterator<Item = EventUpdate> + '_ {
            self.events
                .iter()
                .cloned()
                .map(|info| EventUpdate { info: Some(info) })
        }
    }

    #[derive(Clone, PartialEq, Message)]
    struct TrialActivityDetail {
        #[prost(message, repeated, tag = "11")]
        entries: Vec<TrialActivityEntry>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct TrialActivityEntry {
        #[prost(uint32, tag = "1")]
        index: u32,
        #[prost(uint32, tag = "2")]
        reward: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    struct WeekActiveDetail {
        #[prost(uint32, tag = "14")]
        schedule: u32,
        #[prost(uint32, tag = "7")]
        avatar: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityWeekReq {
        #[prost(uint32, tag = "10")]
        pub schedule: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WeekActiveDetailUpdateNotify {
        #[prost(uint32, repeated, packed = "true", tag = "4")]
        pub completed_days: Vec<u32>,
        #[prost(uint32, tag = "7")]
        pub schedule: u32,
        #[prost(uint32, tag = "9")]
        pub week: u32,
        #[prost(bool, repeated, packed = "true", tag = "12")]
        pub active_days: Vec<bool>,
    }

    impl EventInfos {
        pub fn week_status(
            &self,
            requested: u32,
            now: u32,
        ) -> Option<WeekActiveDetailUpdateNotify> {
            let mut current = self.events.iter().filter(|event| {
                event.week_active.is_some()
                    && (requested == 0 || requested == event.schedule)
                    && (event.begin..event.end).contains(&now)
            });
            let event = current.next()?;
            if current.next().is_some() {
                return None;
            }
            let day = (now - event.begin) / 86400;
            let week = day / 7;
            let count = (event.end - event.begin).div_ceil(86400);
            let remaining = (count - week * 7).min(7);
            Some(WeekActiveDetailUpdateNotify {
                schedule: event.schedule,
                week: week + 1,
                active_days: vec![false; remaining as usize],
                completed_days: Vec::new(),
            })
        }
    }
    #[derive(Clone, PartialEq, Message)]
    struct EventInfo {
        #[prost(message, optional, tag = "918")]
        ley_line: Option<super::stygian::Detail>,
        #[prost(message, optional, tag = "14")]
        trial: Option<TrialActivityDetail>,
        #[prost(message, optional, tag = "137")]
        week_active: Option<WeekActiveDetail>,
        #[prost(uint32, tag = "13")]
        activity: u32,
        #[prost(uint32, tag = "15")]
        schedule: u32,
        #[prost(uint32, tag = "4")]
        begin: u32,
        #[prost(uint32, tag = "5")]
        end: u32,
        #[prost(uint32, tag = "12")]
        kind: u32,
        #[prost(uint32, repeated, tag = "11")]
        conditions: Vec<u32>,
        #[prost(bool, tag = "10")]
        starting: bool,
        #[prost(uint32, tag = "116")]
        first_day_start: u32,
    }

    pub fn events(begin: u32, end: u32) -> (EventSchedules, EventInfos) {
        if let Some(res) = super::profile_resources::loaded()
            && let Some(ev) = &res.events
            && !ev.events.is_empty()
        {
            let stygian_sched = super::stygian::active_schedule();
            let is_stygian = |event: &super::profile_resources::ProfileEventEntry| {
                event.is_stygian
                    || res
                        .stygian
                        .as_ref()
                        .is_some_and(|data| data.schedule == event.schedule_id)
            };
            let event_begin = |event: &super::profile_resources::ProfileEventEntry| {
                begin.saturating_sub(event.start_advance_days.saturating_mul(86_400))
            };
            let event_end = |event: &super::profile_resources::ProfileEventEntry| {
                event.week_active.as_ref().map_or(end, |week| {
                    begin
                        .saturating_add(week.duration_days.saturating_mul(86_400))
                        .min(end)
                })
            };
            let schedules = ev
                .events
                .iter()
                .map(|event| EventSchedule {
                    activity: event.activity_id,
                    schedule: if is_stygian(event) {
                        stygian_sched
                    } else {
                        event.schedule_id
                    },
                    begin: event_begin(event),
                    end: event_end(event),
                    open: true,
                })
                .collect();
            let events = ev
                .events
                .iter()
                .map(|event| EventInfo {
                    ley_line: is_stygian(event).then(super::stygian::detail),
                    week_active: event.week_active.as_ref().map(|_| WeekActiveDetail {
                        schedule: event.schedule_id,
                        ..Default::default()
                    }),
                    trial: (!event.trial_roster.is_empty()).then(|| TrialActivityDetail {
                        entries: event
                            .trial_roster
                            .iter()
                            .map(|row| TrialActivityEntry {
                                index: row.index,
                                reward: row.reward,
                            })
                            .collect(),
                    }),
                    activity: event.activity_id,
                    schedule: if is_stygian(event) {
                        stygian_sched
                    } else {
                        event.schedule_id
                    },
                    begin: event_begin(event),
                    end: event_end(event),
                    kind: event.kind,
                    conditions: event.conditions.clone(),
                    starting: true,
                    first_day_start: event_begin(event),
                })
                .collect();
            return (EventSchedules { schedules }, EventInfos { events });
        }
        (
            EventSchedules {
                schedules: Vec::new(),
            },
            EventInfos { events: Vec::new() },
        )
    }

    pub const CODEX_DATA_FULL: u16 = 7902;

    #[derive(Clone, PartialEq, Message)]
    pub struct CodexDataFull {
        #[prost(message, repeated, tag = "7")]
        categories: Vec<CodexTypeData>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct CodexTypeData {
        #[prost(uint32, tag = "2")]
        category: u32,
        #[prost(uint32, repeated, packed = "true", tag = "4")]
        ids: Vec<u32>,
        #[prost(bool, repeated, packed = "true", tag = "5")]
        viewed: Vec<bool>,
        #[prost(map = "uint32, uint32", tag = "15")]
        weapon_max_promote_level_map: std::collections::HashMap<u32, u32>,
    }

    pub fn tutorial_codex_entries(read_tips: &BTreeSet<u32>) -> CodexDataFull {
        if let Some(res) = super::profile_resources::loaded()
            && let Some(codex) = &res.codex
        {
            let mut categories = Vec::with_capacity(8);
            let weapon_promote_map: std::collections::HashMap<u32, u32> = codex
                .weapon_promote_ids
                .iter()
                .map(|&wid| (wid, 6))
                .collect();
            let buckets: [(u32, &[u32]); 8] = [
                (1, &codex.quest),
                (2, &codex.weapon),
                (3, &codex.animal),
                (4, &codex.material),
                (5, &codex.books),
                (6, &codex.pushtips),
                (7, &codex.view),
                (8, &codex.reliquary),
            ];
            for (category, ids) in buckets {
                if ids.is_empty() {
                    continue;
                }
                categories.push(CodexTypeData {
                    category,
                    viewed: if category == 6 {
                        tutorial_codex_viewed(codex, read_tips)
                    } else {
                        vec![true; ids.len()]
                    },
                    ids: ids.to_vec(),
                    weapon_max_promote_level_map: if category == 2 {
                        weapon_promote_map.clone()
                    } else {
                        std::collections::HashMap::new()
                    },
                });
            }
            if !categories.is_empty() {
                return CodexDataFull { categories };
            }
        }
        CodexDataFull {
            categories: Vec::new(),
        }
    }

    fn tutorial_codex_viewed(
        codex: &super::profile_resources::CodexResources,
        read_tips: &BTreeSet<u32>,
    ) -> Vec<bool> {
        codex
            .pushtips
            .iter()
            .map(|id| {
                !codex.unread_tutorial_codex_ids.contains(id)
                    || codex.codex_push_tip_ids.get(id).is_none_or(|tip_id| {
                        read_tips.contains(tip_id)
                            || codex.auto_finish_push_tips.binary_search(tip_id).is_ok()
                    })
            })
            .collect()
    }
}

pub mod chat {
    use prost::Message;

    pub const GET_PLAYER_FRIEND_LIST_REQ: u16 = 4203;
    pub const GET_PLAYER_ASK_FRIEND_LIST_REQ: u16 = 3046;
    pub const CONTACT: u16 = 6421;
    pub const FRIEND_LIST: u16 = 9210;
    pub const SEND_REQ: u16 = 29890;
    pub const SEND_RSP: u16 = 27209;
    pub const NOTIFY: u16 = 29773;
    pub const RECENT: u16 = 84;
    pub const PULL_PRIVATE_REQ: u16 = 25206;
    pub const PULL_PRIVATE_RSP: u16 = 28278;
    pub const PULL_RECENT_REQ: u16 = 24615;
    pub const PULL_RECENT_CHAT_REQ: u16 = 2201;
    pub const PULL_RECENT_CHAT_RSP: u16 = 26992;
    pub const READ_PRIVATE_CHAT_REQ: u16 = 2691;
    #[derive(Clone, PartialEq, Message)]
    pub struct PullPrivateRequest {
        #[prost(uint32, tag = "5")]
        pub from_sequence: u32,
        #[prost(uint32, tag = "6")]
        pub count: u32,
        #[prost(uint32, tag = "12")]
        pub target: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PullRecentRequest {
        #[prost(uint32, tag = "12")]
        pub target: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PullRecentChatRequest {
        #[prost(uint32, tag = "4")]
        pub begin_sequence: u32,
        #[prost(uint32, tag = "13")]
        pub pull_num: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PullRecentChatResponse {
        #[prost(message, repeated, tag = "7")]
        pub chat_info: Vec<Info>,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }
    pub const READ_REQ: u16 = 6614;
    pub const READ_RSP: u16 = 25503;
    pub fn bot_uid() -> u32 {
        use std::hash::{BuildHasher, RandomState};
        static UID: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        *UID.get_or_init(|| (RandomState::new().hash_one(()) % 10_000) as u32 + 1)
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Contact {
        #[prost(uint32, tag = "1")]
        uid: u32,
        #[prost(string, tag = "2")]
        nickname: String,
        #[prost(uint32, tag = "3")]
        level: u32,
        #[prost(uint32, tag = "4")]
        avatar: u32,
        #[prost(string, tag = "6")]
        signature: String,
        #[prost(int32, tag = "7")]
        online: i32,
        #[prost(uint32, tag = "5")]
        world_level: u32,
        #[prost(message, optional, tag = "24")]
        picture: Option<ProfilePicture>,
        #[prost(bool, tag = "25")]
        game_source: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    struct ProfilePicture {
        #[prost(uint32, tag = "1")]
        avatar: u32,
        #[prost(uint32, tag = "3")]
        picture: u32,
        #[prost(uint32, tag = "4")]
        frame: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Contacts {
        #[prost(message, repeated, tag = "9")]
        pub friends: Vec<Contact>,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FriendList {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "10")]
        pub ask_friends: Vec<Contact>,
        #[prost(message, repeated, tag = "12")]
        pub friends: Vec<Contact>,
    }

    fn bot_contact() -> Contact {
        Contact {
            uid: bot_uid(),
            nickname: astralia_core::domain::CHAT_BOT_NAME.into(),
            level: 60,
            avatar: 10000007,
            signature: astralia_core::domain::CHAT_BOT_SIGNATURE.into(),
            online: 1,
            world_level: 9,
            picture: Some(ProfilePicture {
                avatar: 10000007,
                picture: 2,
                frame: 100021,
            }),
            game_source: true,
        }
    }

    pub fn friend_list() -> FriendList {
        FriendList {
            retcode: 0,
            ask_friends: Vec::new(),
            friends: vec![bot_contact()],
        }
    }

    pub fn contacts() -> Contacts {
        Contacts {
            friends: Vec::new(),
            retcode: 0,
        }
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SendRequest {
        #[prost(string, tag = "6")]
        pub text: String,
        #[prost(uint32, tag = "9")]
        pub target: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReadRequest {
        #[prost(uint64, tag = "4")]
        pub index: u64,
        #[prost(uint32, tag = "14")]
        pub sequence: u32,
        #[prost(uint32, tag = "5")]
        pub target: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReadResponse {
        #[prost(uint64, tag = "4")]
        pub index: u64,
        #[prost(uint32, tag = "2")]
        pub sequence: u32,
        #[prost(uint32, tag = "6")]
        pub target: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SendResponse {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub target: u32,
        #[prost(message, optional, tag = "4")]
        pub message: Option<Info>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Info {
        #[prost(uint32, tag = "8")]
        sender: u32,
        #[prost(uint32, tag = "7")]
        recipient: u32,
        #[prost(uint32, tag = "12")]
        sequence: u32,
        #[prost(uint64, tag = "9")]
        index: u64,
        #[prost(uint32, tag = "6")]
        time: u32,
        #[prost(string, tag = "664")]
        text: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Notify {
        #[prost(message, optional, tag = "13")]
        pub message: Option<Info>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Recent {
        #[prost(message, repeated, tag = "2")]
        pub messages: Vec<Info>,
        #[prost(uint32, tag = "15")]
        pub target: u32,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PrivateHistory {
        #[prost(message, repeated, tag = "10")]
        pub messages: Vec<Info>,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub fn info(sender: u32, recipient: u32, time: u64, sequence: u32, text: String) -> Info {
        Info {
            sender,
            recipient,
            sequence,
            index: u64::from(sequence),
            time: (time / 1000) as u32,
            text,
        }
    }
}

pub mod coop {
    use prost::Message;
    pub const COOP_CHAPTER_UPDATE_NOTIFY: u16 = 6938;
    #[derive(Clone, PartialEq, Message)]
    pub struct CoopChapter {
        #[prost(uint32, tag = "12")]
        pub id: u32,
        #[prost(uint32, tag = "9")]
        pub state: u32,
        #[prost(uint32, tag = "14")]
        pub finished_end_count: u32,
        #[prost(uint32, tag = "15")]
        pub total_end_count: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CoopChapterUpdate {
        #[prost(message, repeated, tag = "10")]
        pub chapters: Vec<CoopChapter>,
    }
    pub fn all_chapters() -> &'static [u32] {
        &[
            101401, 101501, 102401, 102701, 103201, 103401, 103402, 103601, 103901, 105001, 105301,
            105501, 105901, 106401, 106501, 107401, 107601, 108101, 108301,
        ]
    }
    pub const TRIBAL_CHAPTER_UPDATE_NOTIFY: u16 = 21158;
    #[derive(Clone, PartialEq, Message)]
    pub struct TribalChapterInfo {
        #[prost(uint32, tag = "2")]
        pub start_time: u32,
        #[prost(uint32, tag = "3")]
        pub state: u32,
        #[prost(uint32, tag = "13")]
        pub chapter_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TribalChapterUpdate {
        #[prost(message, repeated, tag = "1")]
        pub chapters: Vec<TribalChapterInfo>,
    }
    pub fn all_tribal_chapters() -> &'static [u32] {
        &[
            2052, 2053, 2054, 2055, 2056, 2057, 2058, 2059, 2060, 2061, 2062, 2063, 2064, 2065,
            2066, 2070, 2071, 2073, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
        ]
    }
}

pub mod cosmetics {
    use prost::Message;

    pub const PICTURE_REQUEST: u16 = 21638;
    pub const FRAME_REQUEST: u16 = 21358;
    pub const NAMECARD_REQUEST: u16 = 20931;
    pub const QUEST_UPDATE_NOTIFY: u16 = 2724;
    pub const SIGNATURE_NOTIFY: u16 = 7808;
    pub const PICTURE_RSP: u16 = 24090;
    pub const FRAME_RSP: u16 = 20916;
    pub const NAMECARD_RSP: u16 = 29663;
    pub const GET_UNLOCK_PICTURES_REQ: u16 = 175;
    pub const GET_UNLOCK_FRAMES_REQ: u16 = 26966;
    pub const GET_ALL_UNLOCK_NAMECARD_REQ: u16 = 28256;

    #[derive(Clone, PartialEq, Message)]
    pub struct PictureRequest {
        #[prost(uint32, tag = "9")]
        pub id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FrameRequest {
        #[prost(uint32, tag = "8")]
        pub id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct NamecardRequest {
        #[prost(uint32, tag = "11")]
        pub id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct Picture {
        #[prost(uint32, tag = "1")]
        pub avatar: u32,
        #[prost(uint32, tag = "2")]
        pub costume: u32,
        #[prost(uint32, tag = "3")]
        pub picture: u32,
        #[prost(uint32, tag = "4")]
        pub frame: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PictureResponse {
        #[prost(message, optional, tag = "12")]
        pub picture: Option<Picture>,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FrameResponse {
        #[prost(message, optional, tag = "14")]
        pub picture: Option<Picture>,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct NamecardResponse {
        #[prost(uint32, tag = "4")]
        pub id: u32,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ParentQuest {
        #[prost(uint32, tag = "6")]
        pub id: u32,
        #[prost(uint32, tag = "3")]
        pub state: u32,
        #[prost(bool, tag = "12")]
        pub finished: bool,
        #[prost(message, repeated, tag = "8")]
        pub children: Vec<ChildQuest>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ChildQuest {
        #[prost(uint32, tag = "11")]
        pub id: u32,
        #[prost(uint32, tag = "6")]
        pub config: u32,
        #[prost(uint32, tag = "15")]
        pub state: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestUpdate {
        #[prost(message, repeated, tag = "3")]
        pub parents: Vec<ParentQuest>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SignatureNotify {
        #[prost(string, tag = "12")]
        pub signature: String,
    }

    pub const PICTURES_RESPONSE: u16 = 682;
    pub const PICTURES_UPDATE: u16 = 24999;
    pub const NAMECARDS_RESPONSE: u16 = 21665;

    #[derive(Clone, PartialEq, Message)]
    pub struct Pictures {
        #[prost(uint32, repeated, tag = "4")]
        pub pictures: Vec<u32>,
        #[prost(uint32, repeated, tag = "12")]
        pub frames: Vec<u32>,
        #[prost(int32, tag = "2")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PicturesUpdate {
        #[prost(uint32, repeated, tag = "11")]
        pub pictures: Vec<u32>,
        #[prost(uint32, repeated, tag = "12")]
        pub frames: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct NamecardsResponse {
        #[prost(uint32, repeated, tag = "8")]
        pub ids: Vec<u32>,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }
}

pub mod equipment {
    use prost::Message;

    pub const WEAR_REQ: u16 = 9410;
    pub const WEAR_RSP: u16 = 25036;
    pub const TAKEOFF_REQ: u16 = 8923;
    pub const TAKEOFF_RSP: u16 = 20034;
    pub const CHANGE: u16 = 6940;
    pub const AVATAR_FIGHT_PROPERTIES: u16 = 9569;
    pub const AVATAR_FIGHT_PROPERTY_UPDATE: u16 = 9596;

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarFightPropertyUpdate {
        #[prost(uint64, tag = "10")]
        pub avatar_guid: u64,
        #[prost(map = "uint32, float", tag = "7")]
        pub properties: std::collections::HashMap<u32, f32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarFightProperties {
        #[prost(uint64, tag = "10")]
        pub avatar_guid: u64,
        #[prost(map = "uint32, float", tag = "8")]
        pub properties: std::collections::HashMap<u32, f32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WearRequest {
        #[prost(uint64, tag = "3")]
        pub avatar_guid: u64,
        #[prost(uint64, tag = "8")]
        pub item_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WearResponse {
        #[prost(uint64, tag = "9")]
        pub avatar_guid: u64,
        #[prost(uint64, tag = "2")]
        pub item_guid: u64,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeoffRequest {
        #[prost(uint64, tag = "11")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "3")]
        pub slot: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeoffResponse {
        #[prost(uint64, tag = "6")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "7")]
        pub slot: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Change {
        #[prost(uint64, tag = "2")]
        pub avatar_guid: u64,
        #[prost(uint64, tag = "4")]
        pub item_guid: u64,
        #[prost(uint32, tag = "8")]
        pub slot: u32,
        #[prost(message, optional, tag = "11")]
        pub reliquary: Option<crate::core_types::SceneReliquary>,
        #[prost(message, optional, tag = "14")]
        pub weapon: Option<super::SceneWeaponProbe>,
        #[prost(uint32, tag = "15")]
        pub item_id: u32,
    }
}

pub mod gacha {
    use super::profile_resources::GachaBannerTemplateEntry;
    use prost::Message;

    type Wishes = std::collections::BTreeMap<(u32, u32), (u32, u32)>;
    pub const INFO_REQ: u16 = 7843;
    pub const INFO_RSP: u16 = 6506;
    pub const PULL_REQ: u16 = 24752;
    pub const PULL_RSP: u16 = 1599;
    pub const RANDOM: u32 = 12345;

    #[derive(Clone, PartialEq, Message)]
    pub struct InfoResponse {
        #[prost(message, repeated, tag = "14")]
        pub banners: Vec<Banner>,
        #[prost(uint32, tag = "6")]
        pub random: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct Banner {
        #[prost(uint32, tag = "15")]
        pub schedule: u32,
        #[prost(uint32, tag = "4")]
        pub kind: u32,
        #[prost(uint32, tag = "1")]
        pub begin: u32,
        #[prost(uint32, tag = "7")]
        pub end: u32,
        #[prost(uint32, tag = "13")]
        pub cost_item: u32,
        #[prost(uint32, tag = "14")]
        pub cost_count: u32,
        #[prost(uint32, tag = "6")]
        pub ten_cost_item_id: u32,
        #[prost(uint32, tag = "9")]
        pub ten_cost_count: u32,
        #[prost(uint32, tag = "2")]
        pub remaining: u32,
        #[prost(uint32, tag = "10")]
        pub limit: u32,
        #[prost(uint32, tag = "8")]
        pub sort: u32,
        #[prost(string, tag = "3")]
        pub prefab: String,
        #[prost(string, tag = "5")]
        pub preview: String,
        #[prost(string, tag = "11")]
        pub history_url: String,
        #[prost(string, tag = "1407")]
        pub regional_history_url: String,
        #[prost(string, tag = "12")]
        pub details_url: String,
        #[prost(string, tag = "565")]
        pub regional_details_url: String,
        #[prost(string, tag = "644")]
        pub title: String,
        #[prost(bool, tag = "1040")]
        pub is_new_wish: bool,
        #[prost(uint32, tag = "1093")]
        pub wish_item_id: u32,
        #[prost(uint32, repeated, tag = "1148")]
        pub display_up4_item_list: Vec<u32>,
        #[prost(uint32, tag = "1304")]
        pub wish_max_progress: u32,
        #[prost(uint32, repeated, tag = "1713")]
        pub display_chronicle_5_item_list: Vec<u32>,
        #[prost(uint32, tag = "1716")]
        pub wish_progress: u32,
        #[prost(bool, tag = "1965")]
        pub gacha_flag: bool,
        #[prost(uint32, repeated, tag = "2031")]
        pub five_stars: Vec<u32>,
        #[prost(message, repeated, tag = "2020")]
        pub up: Vec<UpInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UpInfo {
        #[prost(uint32, repeated, tag = "14")]
        pub items: Vec<u32>,
        #[prost(uint32, tag = "6")]
        pub parent: u32,
    }
    pub fn info() -> InfoResponse {
        info_with_wishes(&Wishes::new())
    }

    impl Banner {
        pub fn uses_featured_pool(&self) -> bool {
            self.kind == 302 || !self.display_chronicle_5_item_list.is_empty()
        }
    }

    fn collection_card(t: &GachaBannerTemplateEntry, item: u32) -> Option<u32> {
        let card = t.avatar_cards.get(&item).copied().unwrap_or(item);
        t.chronicle_five_stars.contains(&card).then_some(card)
    }

    fn collection_target(kind: u32, schedule: u32, item: u32) -> Option<Option<u32>> {
        super::profile_resources::loaded()?
            .extended_gameplay
            .as_ref()?
            .gacha_banners
            .iter()
            .find(|t| {
                t.schedule_id == schedule && t.gacha_type == kind && !t.avatar_cards.is_empty()
            })
            .map(|t| collection_card(t, item))
    }

    pub fn valid_wish(kind: u32, schedule: u32, item: u32) -> bool {
        if item != 0
            && let Some(card) = collection_target(kind, schedule, item)
        {
            return card.is_some();
        }
        if item == 0 || kind != 302 {
            return true;
        }
        info()
            .banners
            .iter()
            .any(|b| b.kind == kind && b.schedule == schedule && b.five_stars.contains(&item))
    }

    pub fn resolve_wish_reward(kind: u32, schedule: u32, wish: u32) -> u32 {
        if let Some(card) = collection_target(kind, schedule, wish) {
            return card.unwrap_or_default();
        }
        if !(10_000_000..11_000_000).contains(&wish) {
            return wish;
        }
        let suffix = wish - 10_000_000;
        super::profile_resources::loaded()
            .and_then(|profile| {
                let banner = profile
                    .extended_gameplay
                    .as_ref()?
                    .gacha_banners
                    .iter()
                    .find(|banner| banner.schedule_id == schedule && banner.gacha_type == kind)?;
                banner
                    .chronicle_five_stars
                    .iter()
                    .chain(&banner.five_stars)
                    .copied()
                    .find(|&id| id == 1000 + suffix || id == 4000 + suffix)
            })
            .unwrap_or(1000 + suffix)
    }
    fn profile_banner(index: usize, t: &GachaBannerTemplateEntry, wishes: &Wishes) -> Banner {
        let (wish_item_id, wish_progress) = wishes
            .get(&(t.gacha_type, t.schedule_id))
            .copied()
            .filter(|(item, _)| t.avatar_cards.is_empty() || collection_card(t, *item).is_some())
            .filter(|(item, _)| t.gacha_type != 302 || t.five_stars.contains(item))
            .unwrap_or((0, 0));
        let cost_item = if t.cost_item > 0 {
            t.cost_item
        } else if t.gacha_type == 200 {
            224
        } else {
            223
        };
        let title = if !t.title_id.is_empty() {
            t.title_id.clone()
        } else {
            format!(
                "UI_GACHA_SHOW_PANEL_{}_TITLE",
                if t.panel.starts_with('A') && t.panel.len() == 4 {
                    t.panel.replacen('A', "A0", 1)
                } else {
                    t.panel.clone()
                }
            )
        };
        let mut up = Vec::new();
        if !t.five_stars.is_empty() {
            up.push(UpInfo {
                items: t.five_stars.clone(),
                parent: 1,
            });
        }
        if !t.four_stars.is_empty() {
            up.push(UpInfo {
                items: t.four_stars.clone(),
                parent: 2,
            });
        }
        Banner {
            schedule: t.schedule_id,
            kind: t.gacha_type,
            begin: 1700000000,
            end: 1924992000,
            cost_item,
            cost_count: 1,
            ten_cost_item_id: cost_item,
            ten_cost_count: 10,
            remaining: i32::MAX as u32,
            limit: i32::MAX as u32,
            sort: if t.sort > 0 {
                t.sort
            } else {
                10000 - index as u32
            },
            prefab: if !t.prefab.is_empty() {
                t.prefab.clone()
            } else {
                format!("GachaShowPanel_{}", t.panel)
            },
            preview: if !t.preview.is_empty() {
                t.preview.clone()
            } else {
                format!("UI_Tab_GachaShowPanel_{}", t.panel)
            },
            title,
            history_url: t.history_url.clone(),
            regional_history_url: t.regional_history_url.clone(),
            details_url: t.details_url.clone(),
            regional_details_url: t.regional_details_url.clone(),
            is_new_wish: t.wish_max_progress > 0 && wish_item_id == 0,
            wish_item_id,
            display_up4_item_list: t.four_stars.clone(),
            wish_max_progress: t.wish_max_progress,
            display_chronicle_5_item_list: t.chronicle_five_stars.clone(),
            wish_progress,
            gacha_flag: t.gacha_flag,
            five_stars: t.five_stars.clone(),
            up,
        }
    }

    pub fn info_with_wishes(wishes: &Wishes) -> InfoResponse {
        let loaded = super::profile_resources::loaded();
        let catalog = loaded
            .as_deref()
            .and_then(|profile| profile.extended_gameplay.as_ref())
            .map(|resources| resources.gacha_banners.as_slice())
            .filter(|banners| !banners.is_empty());
        let banners = if let Some(catalog) = catalog {
            catalog
                .iter()
                .enumerate()
                .map(|(index, banner)| profile_banner(index, banner, wishes))
                .collect()
        } else {
            Vec::new()
        };
        InfoResponse {
            banners,
            random: RANDOM,
            retcode: 0,
        }
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PullRequest {
        #[prost(uint32, tag = "1")]
        pub kind: u32,
        #[prost(uint32, tag = "7")]
        pub schedule: u32,
        #[prost(uint32, tag = "12")]
        pub times: u32,
        #[prost(uint32, tag = "15")]
        pub random: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct Item {
        #[prost(message, optional, tag = "15")]
        pub item: Option<crate::core_types::ItemParam>,
        #[prost(bool, tag = "2")]
        pub is_new: bool,
        #[prost(bool, tag = "3")]
        pub flash: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PullResponse {
        #[prost(message, repeated, tag = "1")]
        pub items: Vec<Item>,
        #[prost(uint32, tag = "2")]
        pub wish_max_progress: u32,
        #[prost(uint32, tag = "7")]
        pub wish_item_id: u32,
        #[prost(uint32, tag = "9")]
        pub wish_progress: u32,
        #[prost(uint32, tag = "11")]
        pub kind: u32,
        #[prost(uint32, tag = "13")]
        pub times: u32,
        #[prost(uint32, tag = "6")]
        pub schedule: u32,
        #[prost(uint32, tag = "10")]
        pub random: u32,
        #[prost(uint32, tag = "5")]
        pub cost_item: u32,
        #[prost(uint32, tag = "12")]
        pub cost_count: u32,
        #[prost(uint32, tag = "8")]
        pub ten_cost_count: u32,
        #[prost(uint32, tag = "3")]
        pub remaining: u32,
        #[prost(uint32, tag = "14")]
        pub limit: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }
    pub fn pull(
        schedule: u32,
        kind: u32,
        times: u32,
        retcode: i32,
        rewards: &[(u32, bool, Vec<(u32, u32)>)],
    ) -> PullResponse {
        pull_with_wish(schedule, kind, times, retcode, rewards, 0, 0, 0)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn pull_with_wish(
        schedule: u32,
        kind: u32,
        times: u32,
        retcode: i32,
        rewards: &[(u32, bool, Vec<(u32, u32)>)],
        wish_item_id: u32,
        wish_progress: u32,
        wish_max_progress: u32,
    ) -> PullResponse {
        PullResponse {
            schedule,
            kind,
            times,
            retcode,
            random: RANDOM,
            cost_item: if kind == 200 { 224 } else { 223 },
            cost_count: 1,
            ten_cost_count: 10,
            remaining: i32::MAX as u32,
            limit: i32::MAX as u32,
            wish_item_id,
            wish_progress,
            wish_max_progress,
            items: rewards
                .iter()
                .map(|(id, new, _)| Item {
                    item: Some(crate::core_types::ItemParam {
                        item_id: *id,
                        count: 1,
                    }),
                    is_new: *new,
                    flash: true,
                })
                .collect(),
        }
    }
}

pub mod journal {
    use prost::Message;
    use serde::Deserialize;
    use std::collections::BTreeMap;

    pub use super::extended_features::SNEZHNAYA_BOOK_DATA_UPDATE_NOTIFY as PROGRESS_NOTIFY;
    pub const WATCHER_UPDATE_NOTIFY: u16 = 22643;
    pub const OFFERINGS_NOTIFY: u16 = 21438;
    pub const WEEKLY_NOTIFY: u16 = 9540;
    pub const TUTORIAL_TIP: u32 = 14241;
    pub const FIELD_NOTES_NOTIFY: u16 = 22348;

    #[derive(Debug, Clone, Deserialize)]
    pub struct JournalCatalog {
        #[serde(default)]
        pub parent_quests: Vec<u32>,
        #[serde(default)]
        pub unlock_quests: Vec<u32>,
        chapters: BTreeMap<u32, u32>,
        shadow_realms: Vec<u32>,
        watchers: BTreeMap<u32, u32>,
        offerings: BTreeMap<u32, Vec<u32>>,
        weekly_stage: u32,
        weekly_tasks: Vec<u32>,
        field_notes: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FieldNotes {
        #[prost(message, repeated, tag = "12")]
        entries: Vec<NoteState>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct NoteState {
        #[prost(uint32, tag = "1")]
        id: u32,
        #[prost(uint32, tag = "2")]
        state: u32,
    }

    pub fn completed_field_notes() -> FieldNotes {
        let entries = super::profile_resources::loaded()
            .into_iter()
            .flat_map(|profile| {
                profile
                    .snezhnaya_content
                    .iter()
                    .filter_map(|content| content.journal.as_ref())
                    .flat_map(|journal| {
                        journal
                            .field_notes
                            .iter()
                            .map(|&id| NoteState { id, state: 2 })
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        FieldNotes { entries }
    }

    use super::extended_features::{
        SnezhnayaBookData as ProgressEntry, SnezhnayaBookDataUpdateNotify as Progress,
    };

    pub fn completed_progress() -> Progress {
        let entries = super::profile_resources::loaded()
            .into_iter()
            .flat_map(|profile| {
                profile
                    .snezhnaya_content
                    .iter()
                    .filter_map(|content| content.journal.as_ref())
                    .flat_map(|journal| {
                        journal
                            .chapters
                            .iter()
                            .map(|(&id, &count)| (id, count))
                            .chain(
                                journal
                                    .shadow_realms
                                    .iter()
                                    .filter(|id| !journal.chapters.contains_key(id))
                                    .map(|&id| (id, 1)),
                            )
                            .map(|(id, total)| ProgressEntry {
                                snezhnaya_group_id: id,
                                snezhnaya_entry_id: total,
                                snezhnaya_config_id: total,
                                flag: true,
                            })
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        Progress {
            snezhnaya_book_data_list: entries,
        }
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WatcherUpdate {
        #[prost(message, repeated, tag = "6")]
        watchers: Vec<Watcher>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct Watcher {
        #[prost(uint32, tag = "6")]
        id: u32,
        #[prost(uint32, tag = "12")]
        progress: u32,
        #[prost(uint32, tag = "8")]
        total: u32,
        #[prost(bool, tag = "15")]
        rewarded: bool,
    }

    pub fn completed_quotes() -> WatcherUpdate {
        let watchers = super::profile_resources::loaded()
            .into_iter()
            .flat_map(|profile| {
                profile
                    .snezhnaya_content
                    .iter()
                    .filter_map(|content| content.journal.as_ref())
                    .flat_map(|journal| {
                        journal.watchers.iter().map(|(&id, &total)| Watcher {
                            id,
                            progress: total,
                            total,
                            rewarded: true,
                        })
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        WatcherUpdate { watchers }
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Offerings {
        #[prost(message, repeated, tag = "12")]
        offerings: Vec<Offering>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct Offering {
        #[prost(uint32, tag = "14")]
        id: u32,
        #[prost(uint32, tag = "5")]
        level: u32,
        #[prost(uint32, repeated, tag = "4")]
        rewarded_levels: Vec<u32>,
    }

    pub fn completed_offerings() -> Offerings {
        let offerings = super::profile_resources::loaded()
            .into_iter()
            .flat_map(|profile| {
                profile
                    .snezhnaya_content
                    .iter()
                    .filter_map(|content| content.journal.as_ref())
                    .flat_map(|journal| {
                        journal.offerings.iter().filter_map(|(&id, levels)| {
                            Some(Offering {
                                id,
                                level: *levels.last()?,
                                rewarded_levels: levels.clone(),
                            })
                        })
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        Offerings { offerings }
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Weekly {
        #[prost(message, optional, tag = "13")]
        info: Option<WeeklyInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct WeeklyInfo {
        #[prost(uint32, tag = "4")]
        uid: u32,
        #[prost(uint32, tag = "6")]
        current_stage: u32,
        #[prost(uint32, repeated, tag = "12")]
        finished_tasks: Vec<u32>,
        #[prost(int32, tag = "2")]
        state: i32,
    }

    pub fn completed_weekly(uid: u32) -> Weekly {
        let info = super::profile_resources::loaded().and_then(|profile| {
            profile
                .snezhnaya_content
                .as_ref()
                .and_then(|content| content.journal.as_ref())
                .map(|journal| WeeklyInfo {
                    uid,
                    current_stage: journal.weekly_stage,
                    finished_tasks: journal.weekly_tasks.clone(),
                    state: 2,
                })
        });
        Weekly { info }
    }
}

pub mod maps {
    use prost::Message;

    #[allow(dead_code)]
    struct MapScene {
        id: u32,
        points: &'static [u32],
        statues: &'static [u32],
    }

    mod world_map_data {
        use super::MapScene;

        pub(super) const SCENES: &[MapScene] = &[
            MapScene {
                id: 3,
                points: &[
                    3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15, 25, 29, 33, 34, 35, 36, 37, 57, 58,
                    59, 60, 61, 69, 72, 73, 74, 75, 76, 77, 78, 79, 81, 82, 84, 85, 86, 87, 91, 92,
                    93, 95, 96, 97, 99, 100, 103, 104, 105, 114, 116, 121, 122, 127, 128, 152, 153,
                    154, 155, 156, 162, 165, 166, 167, 168, 180, 181, 182, 197, 200, 204, 205, 206,
                    208, 209, 210, 211, 212, 213, 214, 222, 225, 228, 234, 235, 236, 241, 242, 244,
                    245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 256, 257, 258, 293, 296,
                    298, 301, 302, 304, 305, 306, 307, 314, 316, 318, 319, 320, 321, 322, 324, 325,
                    326, 327, 328, 329, 330, 331, 332, 356, 365, 366, 380, 381, 382, 383, 384, 432,
                    435, 438, 442, 443, 444, 445, 446, 462, 463, 464, 465, 471, 472, 480, 481, 482,
                    483, 484, 485, 486, 487, 488, 489, 490, 491, 492, 493, 494, 495, 496, 497, 498,
                    499, 500, 501, 502, 517, 518, 519, 534, 535, 536, 537, 538, 539, 540, 541, 542,
                    543, 544, 545, 546, 547, 548, 549, 550, 551, 552, 553, 555, 557, 558, 575, 577,
                    586, 587, 588, 589, 598, 599, 602, 603, 604, 605, 606, 612, 615, 616, 623, 625,
                    626, 629, 631, 632, 633, 634, 635, 636, 637, 638, 639, 640, 641, 642, 643, 644,
                    645, 652, 653, 655, 665, 666, 667, 668, 670, 676, 691, 702, 703, 706, 735, 744,
                    745, 746, 747, 748, 749, 750, 751, 752, 753, 754, 764, 767, 770, 771, 772, 782,
                    783, 784, 797, 798, 811, 814, 815, 817, 818, 819, 820, 821, 822, 823, 824, 825,
                    826, 827, 828, 829, 830, 831, 833, 841, 842, 855, 856, 857, 858, 861, 862, 864,
                    867, 868, 870, 871, 872, 873, 874, 875, 876, 877, 878, 879, 880, 881, 882, 883,
                    884, 885, 887, 904, 905, 906, 909, 910, 911, 912, 915, 921, 922, 923, 926, 929,
                    933, 934, 935, 947, 948, 949, 950, 951, 952, 953, 954, 955, 956, 957, 958, 959,
                    960, 961, 962, 963, 964, 965, 966, 971, 985, 990, 999, 1002, 1008, 1010, 1011,
                    1012, 1013, 1014, 1015, 1016, 1021, 1022, 1028, 1029, 1030, 1031, 1032, 1045,
                    1062, 1063, 1064, 1065, 1070, 1071, 1072, 1081, 1084, 1087, 1095, 1104, 1105,
                    1121, 1122, 1125, 1126, 1127, 1128, 1129, 1130, 1136, 1144, 1148, 1155, 1158,
                    1166, 1167, 1168, 1169, 1170, 1172, 1173, 1174, 1175, 1176, 1177, 1178, 1179,
                    1181, 1182, 1183, 1184, 1185, 1200, 1201, 1204, 1206, 1219, 1220, 1227, 1228,
                    1232, 1233, 1237, 1238, 1239, 1240, 1243, 1244, 1245, 1246, 1249, 1250, 1251,
                    1252, 1253, 1254, 1268, 1269, 1270, 1271, 1272, 1273, 1274, 1284, 1297, 1298,
                    1299, 1300, 1301, 1302, 1303, 1304, 1305, 1306, 1314, 1316, 1318, 1319, 1320,
                    1324, 1325, 1327, 1329, 1332, 1333, 1334, 1336, 1337, 1341, 1349, 1350, 1359,
                    1363, 1368, 1371, 1372, 1373, 1374, 1376, 1392, 1394, 1395, 1396, 1405, 1407,
                    1408, 1417, 1418, 1419, 1421, 1422, 1427, 1428, 1429, 1432, 1437, 1438, 1439,
                    1440, 1448, 1449, 1465, 1477, 1479, 1480, 1490, 1515, 1516, 1517, 1518, 1526,
                    1535, 1542, 1545, 1546, 1547, 1548, 1549, 1555, 1556, 1557, 1558, 1559, 1560,
                    1561, 1562, 1563, 1565, 1568, 1571, 1572, 1578, 1579, 1580, 1581, 1582, 1583,
                    1584, 1585, 1586, 1587, 1588, 1589, 1590, 1592, 1593, 1594, 1595, 1596, 1597,
                    1598, 1600, 1602, 1603, 1604, 1605, 1606, 1607, 1609, 1610, 1611, 1613, 1614,
                    1615, 1625, 1643, 1644, 1645, 1646, 1647, 1649, 1650, 1665, 1666, 1667, 1668,
                    1669, 1670, 1671, 1672, 1673, 1674, 1675, 1676, 1677, 1678, 1679, 1680, 1681,
                    1682, 1698, 1707, 1712, 1719, 1724, 1725, 1726, 1727, 1728, 1729, 1730, 1731,
                    1732, 1733, 1734, 1735, 1736, 1742, 1752, 1757, 1758, 1759, 1760, 1761, 1770,
                    1771, 1772, 1785, 1803, 1829, 1830, 1831, 1833, 1834, 1835, 1842, 1865, 1866,
                    1873, 1884, 1885, 1886, 1914, 1915, 1916, 1917, 1918, 1922, 1923, 1924, 1925,
                    1927, 1930, 1931, 1932, 1933, 1934, 1939, 1953, 1954, 1956, 1957, 1959, 1960,
                    1963, 1969, 1970, 1975, 1976, 1991, 1992, 1993, 1994, 1997, 2004, 2009, 2014,
                    2015, 2021, 2022, 2023, 2024, 2033, 2034, 2044, 2051, 2052, 2059, 2064, 2071,
                    2080, 2081, 2121, 2122, 2123, 2128, 2130, 2134, 2135, 2136, 2137, 2138, 2139,
                    2140, 2141, 2144, 2145, 2146, 2147, 2148, 2150, 2151, 2152, 2155, 2157, 2164,
                    2174, 2175, 2176, 2185, 2186, 2187, 2197, 2198, 2202, 2203, 2204, 2205, 2206,
                    2209, 2210, 2211, 2219, 2220, 2225, 2228, 2230, 2231, 2232, 2233, 2237, 2239,
                    2240, 2241, 2242, 2243, 2261, 2262, 2278, 2319, 2320, 2352, 2353, 2354, 2360,
                    2380, 2391,
                ],
                statues: &[
                    3, 4, 7, 29, 72, 73, 74, 75, 182, 204, 234, 235, 236, 293, 314, 316, 318, 442,
                    462, 463, 464, 465, 471, 472, 534, 535, 536, 625, 629, 744, 770, 771, 772, 811,
                    814, 815, 922, 923, 947, 948, 1121, 1166, 1167, 1168, 1169, 1204, 1232, 1233,
                    1359, 1376, 1429, 1515, 1516, 1517, 1613, 1614, 1615, 1625, 1752, 1757, 1758,
                    1759, 1760, 1761, 1885, 1975, 1976,
                ],
            },
            MapScene {
                id: 4,
                points: &[1, 2, 3, 5, 6, 8, 9, 10, 28, 29, 30],
                statues: &[1, 3, 5, 6],
            },
            MapScene {
                id: 5,
                points: &[
                    1, 2, 3, 4, 6, 9, 10, 12, 14, 17, 20, 21, 22, 24, 25, 26, 27, 29, 30, 31, 32,
                    33, 34, 35, 36, 37, 38, 39,
                ],
                statues: &[39],
            },
            MapScene {
                id: 6,
                points: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 17],
                statues: &[],
            },
            MapScene {
                id: 7,
                points: &[2, 3, 5, 7, 8, 9, 10, 11, 12, 13, 15, 16, 17],
                statues: &[],
            },
            MapScene {
                id: 9,
                points: &[1, 2, 3, 4, 5, 6, 7, 8, 33, 34, 35, 56, 60, 62],
                statues: &[1, 2, 3, 4],
            },
            MapScene {
                id: 10,
                points: &[1, 2, 3, 4, 5, 6, 8, 9, 13, 20],
                statues: &[1],
            },
            MapScene {
                id: 11,
                points: &[
                    1, 2, 3, 5, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 24, 26, 27, 28,
                ],
                statues: &[26],
            },
            MapScene {
                id: 100,
                points: &[
                    1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14, 15, 16, 17, 20, 31,
                ],
                statues: &[],
            },
            MapScene {
                id: 101,
                points: &[
                    1, 2, 3, 4, 5, 6, 7, 8, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
                ],
                statues: &[1],
            },
            MapScene {
                id: 102,
                points: &[
                    1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 27,
                    28, 29, 30, 31, 32, 33, 34, 36, 37, 39, 43, 45, 46, 47, 48, 49, 50, 51, 54, 56,
                    57, 58, 62,
                ],
                statues: &[1, 21, 22],
            },
            MapScene {
                id: 103,
                points: &[
                    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 14, 15, 16, 17, 18, 19, 20, 25, 26, 27,
                ],
                statues: &[14],
            },
            MapScene {
                id: 51195,
                points: &[1],
                statues: &[1],
            },
        ];
    }

    pub const POINT_REQ: u16 = 6827;
    pub const POINT_RSP: u16 = 9611;
    pub const AREA_REQ: u16 = 9033;
    pub const AREA_RSP: u16 = 4610;
    pub const WORLD_NOTIFY: u16 = 20462;
    pub const SCENE_NOTIFY: u16 = 25056;
    pub const DUNGEON_REQ: u16 = 1047;
    pub const DUNGEON_RSP: u16 = 29624;
    pub const HOME_ARRANGEMENT_RSP: u16 = 160;
    pub const HOME_BASIC_NOTIFY: u16 = 23986;

    pub fn is_home_scene(scene: u32) -> bool {
        super::profile_resources::loaded()
            .and_then(|resources| {
                resources
                    .world_map
                    .as_ref()
                    .map(|map| map.home_scenes.contains(&scene))
            })
            .unwrap_or(false)
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeBasicInfo {
        #[prost(uint32, tag = "2")]
        pub owner_uid: u32,
        #[prost(bool, tag = "7")]
        pub in_edit_mode: bool,
        #[prost(uint32, tag = "13")]
        pub level: u32,
        #[prost(uint32, tag = "15")]
        pub module: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeBasicNotify {
        #[prost(message, optional, tag = "3")]
        pub info: Option<HomeBasicInfo>,
    }

    pub fn home_basic(scene: u32, uid: u32) -> Option<HomeBasicNotify> {
        let resources = super::profile_resources::loaded()?;
        let map = resources.world_map.as_ref()?;
        let home = map.home_maps.get(&scene)?;
        Some(HomeBasicNotify {
            info: Some(HomeBasicInfo {
                owner_uid: uid,
                in_edit_mode: false,
                level: map.home_level,
                module: home.module,
            }),
        })
    }

    pub(crate) fn home_vector([axis_a, axis_b, axis_c]: [f32; 3]) -> super::SceneVector {
        super::SceneVector {
            axis_a,
            axis_b,
            axis_c,
        }
    }

    pub fn home_arrangement(
        scene: u32,
    ) -> Option<super::extended_features::HomeSceneArrangementInfo> {
        let resources = super::profile_resources::loaded()?;
        let home = resources.world_map.as_ref()?.home_maps.get(&scene)?;
        Some(arrangement_from_profile(scene, home))
    }

    fn arrangement_from_profile(
        scene: u32,
        home: &super::profile_resources::HomeMap,
    ) -> super::extended_features::HomeSceneArrangementInfo {
        use super::extended_features::{
            HomeBlockArrangementInfo, HomeMainHouse, HomeSceneArrangementInfo,
        };
        let furniture = |item: &super::profile_resources::HomeMapFurniture| HomeMainHouse {
            id: item.id,
            parent_index: item.parent_index,
            position: Some(home_vector(item.position)),
            rotation: Some(home_vector(item.rotation)),
            ..Default::default()
        };
        HomeSceneArrangementInfo {
            tmp_version: home.version,
            scene_id: scene,
            blocks: home
                .blocks
                .iter()
                .map(|&id| HomeBlockArrangementInfo {
                    id,
                    unlocked: true,
                    furniture: home
                        .house_placement
                        .as_ref()
                        .filter(|_| home.house_block == Some(id))
                        .map(furniture)
                        .into_iter()
                        .collect(),
                    ..Default::default()
                })
                .collect(),
            born_pos: Some(home_vector(home.born_pos)),
            born_rot: Some(home_vector(home.born_rot)),
            home_state_flag: true,
            home_flag: true,
            main_house: Some(furniture(&home.house)),
            ..Default::default()
        }
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Uint32Pair {
        #[prost(uint32, tag = "1")]
        pub key: u32,
        #[prost(uint32, tag = "2")]
        pub value: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonRequest {
        #[prost(bool, tag = "1")]
        pub query: bool,
        #[prost(uint32, tag = "4")]
        pub scene: u32,
        #[prost(uint32, tag = "11")]
        pub point: u32,
        #[prost(message, repeated, tag = "14")]
        pub scene_point_id_list: Vec<Uint32Pair>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonEntryPointInfo {
        #[prost(uint32, tag = "2")]
        pub first_pass_reward_status: u32,
        #[prost(uint32, tag = "11")]
        pub recommend_dungeon_id: u32,
        #[prost(message, repeated, tag = "13")]
        pub dungeon_entry_list: Vec<DungeonEntry>,
        #[prost(uint32, tag = "14")]
        pub scene_id: u32,
        #[prost(uint32, tag = "15")]
        pub point_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonResponse {
        #[prost(message, repeated, tag = "2")]
        pub dungeon_entry_point_list: Vec<DungeonEntryPointInfo>,
        #[prost(uint32, tag = "6")]
        pub point: u32,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "9")]
        pub entries: Vec<DungeonEntry>,
        #[prost(bool, tag = "10")]
        pub query: bool,
        #[prost(uint32, tag = "13")]
        pub first_pass_reward_status: u32,
        #[prost(uint32, tag = "15")]
        pub recommend_dungeon_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonEntry {
        #[prost(uint32, tag = "1")]
        pub boss_chest_num: u32,
        #[prost(uint32, tag = "3")]
        pub next_refresh_time: u32,
        #[prost(uint32, tag = "8")]
        pub id: u32,
        #[prost(bool, tag = "9")]
        pub is_passed: bool,
        #[prost(uint32, tag = "13")]
        pub max_boss_chest_num: u32,
    }

    fn dungeon_entries_for(scene_id: u32, point_id: u32) -> Vec<DungeonEntry> {
        let make = |id: u32| DungeonEntry {
            boss_chest_num: 3,
            next_refresh_time: 0,
            id,
            is_passed: true,
            max_boss_chest_num: 3,
        };
        if let Some(res) = super::profile_resources::loaded()
            && let Some(wm) = &res.world_map
        {
            if let Some(d) = wm
                .dungeons
                .iter()
                .find(|d| d.scene_id == scene_id && d.point_id == point_id)
            {
                return d.dungeon_ids.iter().copied().map(make).collect();
            }
        }
        Vec::new()
    }

    pub fn dungeons(request: DungeonRequest) -> DungeonResponse {
        let id = request.scene;
        let entries = if request.point != 0 {
            dungeon_entries_for(id, request.point)
        } else {
            Vec::new()
        };
        let recommend_dungeon_id = entries.last().map_or(0, |e| e.id);
        let dungeon_entry_point_list: Vec<DungeonEntryPointInfo> = request
            .scene_point_id_list
            .iter()
            .map(|pair| {
                let sid = pair.key;
                let list = dungeon_entries_for(sid, pair.value);
                let rec = list.last().map_or(0, |e| e.id);
                DungeonEntryPointInfo {
                    first_pass_reward_status: 2,
                    recommend_dungeon_id: rec,
                    dungeon_entry_list: list,
                    scene_id: pair.key,
                    point_id: pair.value,
                }
            })
            .collect();
        DungeonResponse {
            dungeon_entry_point_list,
            point: request.point,
            retcode: 0,
            entries,
            query: request.query,
            first_pass_reward_status: 2,
            recommend_dungeon_id,
        }
    }

    pub fn daily_dungeons(scene: u32) -> Vec<super::basic_features::DailyDungeonEntryInfo> {
        let Some(resources) = super::profile_resources::loaded() else {
            return Vec::new();
        };
        let Some(map) = resources.world_map.as_ref() else {
            return Vec::new();
        };
        map.daily_dungeons
            .iter()
            .filter(|entry| entry.scene_id == scene)
            .filter_map(|entry| {
                let recommend_dungeon_id = entry.dungeon_ids.last().copied()?;
                let recommend_dungeon_entry_info = dungeon_entries_for(scene, entry.point_id)
                    .into_iter()
                    .find(|dungeon| dungeon.id == recommend_dungeon_id);
                let mut ordered = Vec::with_capacity(entry.dungeon_ids.len());
                ordered.push(recommend_dungeon_id);
                for &id in &entry.dungeon_ids {
                    if id != recommend_dungeon_id {
                        ordered.push(id);
                    }
                }
                Some(super::basic_features::DailyDungeonEntryInfo {
                    recommend_dungeon_entry_info,
                    is_open: true,
                    is_quick_open: true,
                    recommend_dungeon_id,
                    dungeon_entry_config_id: entry.config_id,
                    dungeon_entry_id: entry.point_id,
                    daily_dungeon_id_list: ordered,
                    is_unlocked: true,
                })
            })
            .collect()
    }

    pub fn dungeon_entry_exists(scene: u32, point: u32, config_id: u32) -> bool {
        let Some(resources) = super::profile_resources::loaded() else {
            return false;
        };
        let Some(map) = resources.world_map.as_ref() else {
            return false;
        };
        if config_id != 0 {
            return map.daily_dungeons.iter().any(|entry| {
                entry.scene_id == scene
                    && entry.config_id == config_id
                    && (point == 0 || entry.point_id == point)
            });
        }
        point != 0
            && map.dungeons.iter().any(|entry| {
                entry.scene_id == scene && entry.point_id == point && !entry.dungeon_ids.is_empty()
            })
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PointRequest {
        #[prost(uint32, tag = "1")]
        pub scene: u32,
        #[prost(uint32, tag = "3")]
        pub uid: u32,
        #[prost(bool, tag = "4")]
        pub relogin: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AreaRequest {
        #[prost(uint32, tag = "11")]
        pub scene: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PointResponse {
        #[prost(uint32, repeated, tag = "14")]
        pub unlocked_points: Vec<u32>,
        #[prost(uint32, repeated, tag = "2")]
        pub group_unlimit_point_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "15")]
        pub unhide_point_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "6")]
        pub unlocked_areas: Vec<u32>,
        #[prost(bool, tag = "8")]
        pub relogin: bool,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub scene: u32,
        #[prost(uint32, tag = "13")]
        pub uid: u32,
    }

    pub fn unlock_scenes(map: &super::profile_resources::WorldMapResources) -> Vec<u32> {
        let mut scenes: Vec<_> = map.world_scenes.iter().map(|s| s.scene_id).collect();
        let mut additional = std::collections::BTreeSet::new();
        for (key, points) in &map.scene_unlock_points {
            if points.is_empty() {
                continue;
            }
            match key.parse::<u32>() {
                Ok(scene) if map.scene_points.contains_key(key) => {
                    additional.insert(scene);
                }
                _ => {}
            }
        }
        if let Some(range) = crate::resource::snezhnaya_content::range() {
            if map
                .scene_points
                .get(&range.scene.to_string())
                .is_some_and(|ids| ids.contains(&range.point))
            {
                additional.insert(range.scene);
            }
        }
        additional.retain(|scene| !scenes.contains(scene));
        scenes.extend(additional);
        scenes
    }

    pub fn snapshots(uid: u32, current_scene: u32) -> Vec<(PointResponse, AreaResponse)> {
        if let Some(res) = super::profile_resources::loaded()
            && let Some(wm) = &res.world_map
            && !wm.world_scenes.is_empty()
        {
            let mut scenes = unlock_scenes(wm);
            if !scenes.contains(&current_scene)
                && wm.scene_points.contains_key(&current_scene.to_string())
            {
                scenes.push(current_scene);
            }
            return scenes
                .into_iter()
                .map(|scene| {
                    (
                        points(
                            uid,
                            PointRequest {
                                scene,
                                uid,
                                relogin: false,
                            },
                        ),
                        areas(AreaRequest { scene }),
                    )
                })
                .collect();
        }
        world_map_data::SCENES
            .iter()
            .map(|row| {
                (
                    points(
                        uid,
                        PointRequest {
                            scene: row.id,
                            uid,
                            relogin: false,
                        },
                    ),
                    areas(AreaRequest { scene: row.id }),
                )
            })
            .collect()
    }

    impl PointResponse {
        pub fn visibility_update(&self) -> Option<super::basic_features::ScenePointUnlockNotify> {
            if self.retcode != 0 || self.unhide_point_list.is_empty() {
                return None;
            }
            let res = super::profile_resources::loaded()?;
            let declared = res
                .world_map
                .as_ref()?
                .scene_unlock_points
                .get(&self.scene.to_string())?;
            let visible: Vec<_> = declared
                .iter()
                .copied()
                .filter(|id| {
                    self.unhide_point_list.binary_search(id).is_ok()
                        && self.unlocked_points.binary_search(id).is_ok()
                })
                .collect();
            (!visible.is_empty()).then_some(super::basic_features::ScenePointUnlockNotify {
                scene_id: self.scene,
                unhide_point_list: visible,
                ..Default::default()
            })
        }
    }

    pub fn unlock_delta(scene_id: u32) -> Option<super::basic_features::ScenePointUnlockNotify> {
        let res = super::profile_resources::loaded()?;
        let wm = res.world_map.as_ref()?;
        let key = scene_id.to_string();
        let existing = wm.scene_points.get(&key)?;
        let mut points = wm
            .scene_unlock_points
            .get(&key)
            .cloned()
            .unwrap_or_default();
        if let Some(range) = crate::resource::snezhnaya_content::range()
            && range.scene == scene_id
            && existing.contains(&range.point)
        {
            points.push(range.point);
        }
        let towers: std::collections::BTreeSet<_> = res
            .scene_gadgets
            .iter()
            .flat_map(|rows| rows.statue_points(scene_id))
            .collect();
        points.retain(|id| !towers.contains(id));
        points.sort_unstable();
        points.dedup();
        if points.is_empty() {
            return None;
        }
        let visible = wm.scene_unhide_points.get(&key);
        let unhide_point_list = points
            .iter()
            .copied()
            .filter(|id| visible.is_some_and(|ids| ids.contains(id)))
            .collect();
        Some(super::basic_features::ScenePointUnlockNotify {
            scene_id,
            point_list: points,
            unhide_point_list,
        })
    }

    pub fn points(uid: u32, request: PointRequest) -> PointResponse {
        let uid = if request.uid == 0 { uid } else { request.uid };
        let mut response = PointResponse {
            uid,
            scene: request.scene,
            relogin: request.relogin,
            ..Default::default()
        };
        if let Some(res) = super::profile_resources::loaded()
            && let Some(wm) = &res.world_map
        {
            let sid = request.scene;
            if let Some(area_ids) = wm.scene_areas.get(&sid.to_string()) {
                response.unlocked_areas = area_ids.clone();
            }
            if let Some(pts) = wm.scene_points.get(&sid.to_string()) {
                let mut merged = pts.clone();
                merged.sort_unstable();
                merged.dedup();
                response.group_unlimit_point_list = merged.clone();
                response.unlocked_points = merged;
                if let Some(unhide) = wm.scene_unhide_points.get(&sid.to_string()) {
                    let mut u = unhide.clone();
                    u.sort_unstable();
                    u.dedup();
                    u.retain(|id| response.unlocked_points.binary_search(id).is_ok());
                    response.unhide_point_list = u;
                }
                return response;
            }
            if wm.all_scenes.contains(&sid) {
                return response;
            }
        }
        response.retcode = 1;
        response
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct City {
        #[prost(uint32, tag = "6")]
        pub level: u32,
        #[prost(uint32, tag = "5")]
        pub id: u32,
        #[prost(uint32, tag = "7")]
        pub crystal_num: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AreaResponse {
        #[prost(message, repeated, tag = "5")]
        pub cities: Vec<City>,
        #[prost(uint32, tag = "9")]
        pub scene: u32,
        #[prost(uint32, repeated, tag = "13")]
        pub areas: Vec<u32>,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub fn areas(request: AreaRequest) -> AreaResponse {
        let mut response = AreaResponse {
            scene: request.scene,
            ..Default::default()
        };
        if let Some(res) = super::profile_resources::loaded()
            && let Some(wm) = &res.world_map
        {
            let sid = request.scene;
            if let Some(area_ids) = wm.scene_areas.get(&sid.to_string()) {
                response.areas = area_ids.clone();
                response.cities = wm
                    .cities
                    .iter()
                    .map(|&id| City {
                        id,
                        level: 10,
                        crystal_num: 0,
                    })
                    .collect();
                return response;
            }
            if wm.all_scenes.contains(&sid) {
                response.cities = wm
                    .cities
                    .iter()
                    .map(|&id| City {
                        id,
                        level: 10,
                        crystal_num: 0,
                    })
                    .collect();
                return response;
            }
        }
        response.retcode = 1;
        response
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WorldScene {
        #[prost(uint32, tag = "2")]
        pub scene: u32,
        #[prost(message, optional, tag = "10")]
        pub restrictions: Option<super::EmptyMessage>,
        #[prost(uint32, repeated, tag = "1")]
        pub tags: Vec<u32>,
        #[prost(message, optional, tag = "7")]
        pub layers: Option<MapLayers>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WorldNotify {
        #[prost(message, repeated, tag = "2")]
        pub scenes: Vec<WorldScene>,
        #[prost(uint32, repeated, tag = "1418")]
        pub parent_areas: Vec<u32>,
    }

    fn map_layers_from_scene(scene: &super::profile_resources::WorldMapScene) -> Option<MapLayers> {
        if !scene.map_layer_groups.is_empty()
            || !scene.map_layer_configs.is_empty()
            || !scene.map_layer_floors.is_empty()
        {
            let layer_ids = scene.map_layer_configs.clone();
            return Some(MapLayers {
                ids4: layer_ids,
                ids6: scene.map_layer_groups.clone(),
                ids12: scene.map_layer_groups.clone(),
            });
        }
        (!scene.layer_ids.is_empty()).then(|| MapLayers {
            ids4: scene.layer_ids.clone(),
            ids6: scene.layer_ids.clone(),
            ids12: scene.layer_ids.clone(),
        })
    }

    pub fn layers_for_scene(scene: u32) -> Option<MapLayers> {
        scene_layers(scene)
    }

    pub fn is_hall_scene(scene: u32) -> bool {
        super::profile_resources::loaded().is_some_and(|resources| {
            resources
                .world_map
                .as_ref()
                .is_some_and(|map| map.hall_scenes.contains(&scene))
        })
    }

    pub fn scene_enter_type(scene: u32, default: i32) -> i32 {
        let resources = super::profile_resources::loaded();
        if let Some(map) = resources.as_deref().and_then(|r| r.world_map.as_ref())
            && map.home_scenes.contains(&scene)
            && map.home_enter_type != 0
        {
            return map.home_enter_type;
        }
        let halls = resources.as_deref().and_then(|r| r.beyond_hall.as_ref());
        let enter_hall = halls.map_or(14i32, |bh| bh.protocol_constants.enter_type_hall as i32);
        if is_hall_scene(scene) || halls.is_some_and(|bh| bh.is_hall_scene(scene)) {
            enter_hall
        } else {
            default
        }
    }

    pub fn scene_world_type(scene: u32) -> u32 {
        let resources = super::profile_resources::loaded();
        if let Some(map) = resources.as_deref().and_then(|r| r.world_map.as_ref())
            && map.home_scenes.contains(&scene)
            && map.home_world_type != 0
        {
            return map.home_world_type;
        }
        let halls = resources.as_deref().and_then(|r| r.beyond_hall.as_ref());
        if is_hall_scene(scene) || halls.is_some_and(|bh| bh.is_hall_scene(scene)) {
            halls.map_or(4u32, |bh| bh.protocol_constants.world_type_hall)
        } else {
            halls.map_or(1u32, |bh| bh.protocol_constants.world_type_player)
        }
    }

    pub fn scene_creator_uid(scene: u32, owner: u32) -> Option<u32> {
        let resources = super::profile_resources::loaded()?;
        let map = resources.world_map.as_ref()?;
        if !map.scene_creator_uid_verified
            || map.home_scenes.contains(&scene)
            || map.hall_scenes.contains(&scene)
            || is_hall_scene(scene)
        {
            return None;
        }
        Some(owner)
    }

    pub fn world() -> WorldNotify {
        if let Some(res) = super::profile_resources::loaded()
            && let Some(wm) = &res.world_map
            && !wm.world_scenes.is_empty()
        {
            return WorldNotify {
                scenes: wm
                    .world_scenes
                    .iter()
                    .map(|scene| WorldScene {
                        scene: scene.scene_id,
                        restrictions: Some(super::EmptyMessage {}),
                        tags: scene.tags.clone(),
                        layers: map_layers_from_scene(scene),
                    })
                    .collect(),
                parent_areas: wm.parent_areas.clone(),
            };
        }
        WorldNotify {
            scenes: world_map_data::SCENES
                .iter()
                .map(|scene| WorldScene {
                    scene: scene.id,
                    restrictions: Some(super::EmptyMessage {}),
                    tags: scene_tags(scene.id),
                    layers: scene_layers(scene.id),
                })
                .collect(),
            parent_areas: Vec::new(),
        }
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SceneNotify {
        #[prost(message, optional, tag = "5")]
        pub restrictions: Option<super::EmptyMessage>,
        #[prost(uint32, tag = "6")]
        pub scene: u32,
        #[prost(uint32, repeated, tag = "8")]
        pub tags: Vec<u32>,
        #[prost(message, optional, tag = "10")]
        pub layers: Option<MapLayers>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MapLayers {
        #[prost(uint32, repeated, tag = "4")]
        ids4: Vec<u32>,
        #[prost(uint32, repeated, tag = "6")]
        ids6: Vec<u32>,
        #[prost(uint32, repeated, tag = "12")]
        ids12: Vec<u32>,
    }

    pub fn scene_tags(scene: u32) -> Vec<u32> {
        if let Some(res) = super::profile_resources::loaded()
            && let Some(wm) = &res.world_map
        {
            if let Some(row) = wm.world_scenes.iter().find(|s| s.scene_id == scene) {
                return row.tags.clone();
            }
            if let Some(tags) = wm.local_scene_tags.get(&scene.to_string()) {
                return tags.clone();
            }
        }
        Vec::new()
    }

    fn scene_layers(scene: u32) -> Option<MapLayers> {
        if let Some(res) = super::profile_resources::loaded()
            && let Some(wm) = &res.world_map
            && let Some(row) = wm.world_scenes.iter().find(|s| s.scene_id == scene)
        {
            return map_layers_from_scene(row);
        }
        None
    }

    pub fn scene_notify(scene: u32) -> SceneNotify {
        SceneNotify {
            scene,
            restrictions: Some(super::EmptyMessage {}),
            tags: scene_tags(scene),
            layers: scene_layers(scene),
        }
    }
}

pub mod native_abilities {
    use prost::Message;

    use crate::{ProtocolError, wire_budget};
    use astralia_core::domain::Command;

    pub const INVOCATIONS: u16 = 7612;
    pub const INIT_FINISH: u16 = 21462;
    pub const CHANGE: u16 = 5924;
    pub const CLIENT_GADGET: u16 = 2948;
    pub const SERVER_GLOBAL: u16 = 3972;
    pub const SERVER_UPDATE_GLOBAL: u16 = 22726;
    pub const METATRON_CONSTRAIN_ID: u32 = 63_202;
    const METATRON_AVATAR_HANDLER_ID: u32 = 63_200;
    const METATRON_AVATAR_HANDLER: &str = "Monster_Metatron_S01_AvatarHandler";
    const METATRON_LEVEL_TEAM_ABILITIES: [(u32, &str); 4] = [
        (METATRON_AVATAR_HANDLER_ID, METATRON_AVATAR_HANDLER),
        (63_201, "Monster_Metatron_S01_AvatarNoFallDamage"),
        (METATRON_CONSTRAIN_ID, "Monster_Metatron_S03_Team_Constrain"),
        (63_203, "Monster_Metatron_03_AvatarShield"),
    ];
    const METATRON_LEVEL_AVATAR_ABILITIES: [(u32, &str); 7] = [
        (63_204, "Monster_Metatron_S01_Void01_AvatarTransmit"),
        (63_205, "Monster_Metatron_S01_Void02_AvatarTransmit"),
        (63_206, "Monster_Metatron_S01_Void03_AvatarTransmit"),
        (63_207, "Monster_Metatron_S01_Void04_AvatarTransmit"),
        (63_208, "Monster_Metatron_S03_Avatar_Constrain"),
        (63_216, "Avatar_Anastasya_Monster_Metatron_ExtraBlade"),
        (63_217, "Avatar_Anastasya_Monster_Metatron_Initialize"),
    ];
    const METATRON_SPACE_TEAM_ABILITIES: [(u32, &str); 3] = [
        (63_210, "DynamicAbility_HPBoss_SpaceStage_Team"),
        (63_211, "DynamicAbility_HPBoss_SpaceStage_Camera_Team"),
        (63_212, "DynamicAbility_HPBoss_SpaceStage_Support_Team"),
    ];
    const METATRON_SPACE_AVATAR_ABILITIES: [(u32, &str); 3] = [
        (63_213, "DynamicAbility_HPBoss_SpaceStage_Avatar"),
        (63_214, "DynamicAbility_HPBoss_SpaceStage_GeoSupport_Avatar"),
        (
            63_215,
            "DynamicAbility_HPBoss_SpaceStage_MoonSupport_Avatar",
        ),
    ];

    fn set_ability_embryos(
        control: &mut super::AbilityControl,
        abilities: &[(u32, &str)],
        enabled: bool,
    ) {
        if enabled {
            for &(id, name) in abilities {
                if !control.embryos.iter().any(|entry| entry.id == id) {
                    control.embryos.push(super::AbilityEmbryo {
                        id,
                        name_hash: astralia_resource_hash(name),
                        override_hash: astralia_resource_hash("Default"),
                    });
                }
            }
        } else {
            control
                .embryos
                .retain(|entry| !abilities.iter().any(|&(id, _)| entry.id == id));
        }
    }

    pub fn configure_metatron_team_control(control: &mut super::AbilityControl) {
        set_ability_embryos(control, &METATRON_LEVEL_TEAM_ABILITIES, true);
    }

    fn metatron_avatar_abilities(avatar: u32) -> &'static [(u32, &'static str)] {
        if avatar == 10000149 {
            &METATRON_LEVEL_AVATAR_ABILITIES
        } else {
            &METATRON_LEVEL_AVATAR_ABILITIES[..5]
        }
    }

    pub fn configure_metatron_avatar_level_control(
        control: &mut super::AbilityControl,
        avatar: u32,
    ) {
        set_ability_embryos(control, metatron_avatar_abilities(avatar), true);
        if avatar != 10000149 {
            set_ability_embryos(control, &METATRON_LEVEL_AVATAR_ABILITIES[5..], false);
        }
    }

    pub fn configure_metatron_space_team_control(control: &mut super::AbilityControl, enter: bool) {
        set_ability_embryos(control, &METATRON_SPACE_TEAM_ABILITIES, enter);
    }

    pub fn configure_metatron_space_avatar_control(
        control: &mut super::AbilityControl,
        enter: bool,
    ) {
        set_ability_embryos(control, &METATRON_SPACE_AVATAR_ABILITIES, enter);
    }

    pub fn dynamic_ability_toggle(entity: u32, id: u32, name: &str, enable: bool) -> Invocations {
        Invocations {
            entries: configured_resource_effect(entity, id, name, &[], enable, true, None).entries,
        }
    }

    pub fn metatron_level_abilities(avatars: impl IntoIterator<Item = (u32, u32)>) -> Invocations {
        let mut entries = Vec::new();
        for (id, name) in METATRON_LEVEL_TEAM_ABILITIES {
            entries.extend(
                configured_resource_effect(
                    super::LOCAL_TEAM_ENTITY,
                    id,
                    name,
                    &[],
                    true,
                    true,
                    None,
                )
                .entries,
            );
        }
        for (entity, avatar) in avatars {
            for &(id, name) in metatron_avatar_abilities(avatar) {
                entries.extend(
                    configured_resource_effect(entity, id, name, &[], true, true, None).entries,
                );
            }
        }
        entries.extend(
            configured_resource_effect(
                super::entity_id(11, 4),
                63_209,
                "Monster_Metatron_ReviveDialog_Override",
                &[],
                true,
                true,
                None,
            )
            .entries,
        );
        Invocations { entries }
    }

    pub fn bind_scene_parameters(
        entity: u32,
        control: &super::AbilityControl,
        ability: &str,
        parameters: &[(&str, f32)],
    ) -> Option<Invocations> {
        let hash = astralia_resource_hash(ability);
        let id = control
            .embryos
            .iter()
            .find(|e| e.name_hash == hash && e.id != 0)?
            .id;
        if parameters.is_empty()
            || parameters
                .iter()
                .any(|(k, v)| k.is_empty() || !v.is_finite())
        {
            return None;
        }
        Some(Invocations {
            entries: configured_resource_effect(entity, id, ability, parameters, true, false, None)
                .entries,
        })
    }

    pub fn metatron_space_stage(avatar: u32, enter: bool) -> Invocations {
        let mut entries = Vec::new();
        let team = super::LOCAL_TEAM_ENTITY;
        for (entity, id, name) in METATRON_SPACE_TEAM_ABILITIES
            .into_iter()
            .map(|(id, name)| (team, id, name))
            .chain(
                METATRON_SPACE_AVATAR_ABILITIES
                    .into_iter()
                    .map(|(id, name)| (avatar, id, name)),
            )
        {
            entries.extend(configured_relic_effect_at(entity, id, name, &[], enter, None).entries);
        }
        Invocations { entries }
    }

    pub fn metatron_space_presentation(_avatar: u32, enter: bool) -> Invocations {
        let mut entries = metatron_team_modifier(
            63_210,
            "DynamicAbility_HPBoss_SpaceStage_Team",
            14,
            63_230,
            enter,
        )
        .entries;
        entries.extend(
            metatron_team_modifier(
                63_211,
                "DynamicAbility_HPBoss_SpaceStage_Camera_Team",
                3,
                63_233,
                enter,
            )
            .entries,
        );
        Invocations { entries }
    }

    fn metatron_team_modifier(
        id: u32,
        name: &str,
        config: i32,
        instance: u32,
        enter: bool,
    ) -> Invocations {
        let mut entries = configured_resource_effect(
            super::LOCAL_TEAM_ENTITY,
            id,
            name,
            &[],
            enter,
            false,
            Some(config),
        )
        .entries;
        for entry in &mut entries {
            if let Ok(mut head) = Head::decode(entry.head.clone()) {
                head.modifier = instance;
                entry.head = head.encode_to_vec().into();
            }
        }
        Invocations { entries }
    }

    pub fn metatron_trial_warp(stage: u8) -> Option<Invocations> {
        let config = match stage {
            1 => 21,
            2 => 15,
            3 => 17,
            4 => 19,
            5 => 23,
            _ => return None,
        };
        Some(metatron_team_modifier(
            METATRON_AVATAR_HANDLER_ID,
            METATRON_AVATAR_HANDLER,
            config,
            63_220 + u32::from(stage),
            true,
        ))
    }
    pub const TEAM_PHLOGISTON_MAX: f32 = 100.;
    pub const TEAM_PHLOGISTON_KEY: &str = "SGV_PlayerTeam_Phlogiston";
    pub fn phlogiston_global_key() -> String {
        super::profile_resources::loaded()
            .and_then(|profile| {
                profile
                    .phlogiston
                    .as_ref()
                    .map(|fuel| fuel.team_key.clone())
            })
            .filter(|key| !key.is_empty())
            .unwrap_or_else(|| TEAM_PHLOGISTON_KEY.to_owned())
    }

    pub fn phlogiston_limit() -> f32 {
        super::profile_resources::loaded()
            .and_then(|profile| profile.phlogiston.as_ref().map(|fuel| fuel.team_limit))
            .filter(|value| value.is_finite() && *value > 0.0)
            .unwrap_or(TEAM_PHLOGISTON_MAX)
    }

    pub fn vehicle_phlogiston_limit() -> f32 {
        super::profile_resources::loaded()
            .and_then(|profile| profile.phlogiston.as_ref().map(|fuel| fuel.vehicle_limit))
            .filter(|value| value.is_finite() && *value > 0.0)
            .unwrap_or(TEAM_PHLOGISTON_MAX)
    }
    const PHLOGISTON_ABILITY_ID: u32 = 63150;

    pub fn phlogiston_area_ability() -> Option<String> {
        let profile = super::profile_resources::loaded()?;
        let fuel = profile.phlogiston.as_ref()?;
        (!fuel.area_ability.is_empty() && !fuel.team_key.is_empty())
            .then(|| fuel.area_ability.clone())
    }

    pub fn configure_phlogiston_control(control: &mut super::AbilityControl, enabled: bool) {
        if let Some(name) = phlogiston_area_ability() {
            set_ability_embryos(control, &[(PHLOGISTON_ABILITY_ID, &name)], enabled);
        }
    }

    pub fn configure_phlogiston_party(party: &mut super::SceneTeamBootstrap, enabled: bool) {
        if !enabled {
            return;
        }
        for avatar in &mut party.avatars {
            configure_phlogiston_control(avatar.control.get_or_insert_with(Default::default), true);
        }
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AbilityScalarString {
        #[prost(string, tag = "1")]
        pub str_val: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AbilityScalarUpdate {
        #[prost(message, optional, tag = "1")]
        pub key: Option<AbilityScalarString>,
        #[prost(float, tag = "3")]
        pub float_value: f32,
    }

    pub fn phlogiston_global_invoke(value: f32) -> Invocations {
        team_global_invoke(&phlogiston_global_key(), value)
    }

    const SNEZHNAYA_FRIGID_ABILITY_ID: u32 = 63_250;
    const SNEZHNAYA_WARM_ABILITY_ID: u32 = 63_251;
    const SNEZHNAYA_ICE_CREATURE_TEAM_ABILITY_ID: u32 = 63_252;
    const SNEZHNAYA_GLASSES_EFF_ABILITY_ID: u32 = 63_253;
    const SNEZHNAYA_LOCAL_TRIGGER_ABILITY_ID: u32 = 63_254;
    const SNEZHNAYA_JOURNAL_INSTANCE: u32 = 63_190;
    const TRAIN_ONBOARD_INSTANCE: u32 = 63_191;
    const FIRST_ICE_AVATAR_INSTANCE: u32 = 63_255;

    pub fn snezhnaya_team_abilities(enable: bool) -> Invocations {
        let resources = super::profile_resources::loaded();
        let Some(gauges) = resources
            .as_deref()
            .and_then(|profile| profile.snezhnaya_content.as_ref())
            .map(|content| &content.gauges)
        else {
            return Invocations {
                entries: Vec::new(),
            };
        };
        let bindings = [
            (
                SNEZHNAYA_ICE_CREATURE_TEAM_ABILITY_ID,
                gauges
                    .coagulation_activation
                    .as_ref()
                    .map(|a| a.ability.as_str()),
            ),
            (
                SNEZHNAYA_GLASSES_EFF_ABILITY_ID,
                Some(gauges.glasses_ability.as_str()),
            ),
            (
                SNEZHNAYA_LOCAL_TRIGGER_ABILITY_ID,
                Some(gauges.local_trigger_ability.as_str()),
            ),
        ];
        let mut entries = Vec::new();
        for (id, name) in bindings {
            if let Some(name) = name.filter(|s| !s.is_empty()) {
                entries.extend(toggle_team_ability(id, name, enable));
            }
        }
        Invocations { entries }
    }

    pub fn snezhnaya_frigid_ability(
        entity: u32,
        name: &str,
        modifier: Option<i32>,
        enable: bool,
    ) -> Invocations {
        configured_relic_effect_at(
            entity,
            SNEZHNAYA_FRIGID_ABILITY_ID,
            name,
            &[],
            enable,
            modifier,
        )
        .into_invocations()
    }

    pub fn snezhnaya_journal_abilities(enable: bool) -> Invocations {
        let mut entries = Vec::new();
        let resources = super::profile_resources::loaded();
        let journal = resources
            .as_deref()
            .and_then(|profile| profile.snezhnaya_content.as_ref());
        let journal_ability = journal
            .map(|content| content.snez_book_team_ability.as_str())
            .filter(|name| !name.is_empty());
        if let Some(name) = journal_ability {
            entries.extend(toggle_team_ability(
                SNEZHNAYA_JOURNAL_INSTANCE,
                name,
                enable,
            ));
        }
        if let Some(visibility) = journal.and_then(|content| content.snez_book_visibility.as_ref())
        {
            let value = if enable {
                visibility.active
            } else {
                visibility.inactive
            };
            entries.extend(team_global_invoke(&visibility.key, value).entries);
        }
        Invocations { entries }
    }

    pub fn train_onboard_ability(name: &str) -> Invocations {
        dynamic_ability_toggle(super::LOCAL_TEAM_ENTITY, TRAIN_ONBOARD_INSTANCE, name, true)
    }

    fn toggle_team_ability(id: u32, name: &str, enable: bool) -> Vec<Entry> {
        toggle_ability(super::LOCAL_TEAM_ENTITY, id, name, enable)
    }

    fn toggle_ability(entity: u32, id: u32, name: &str, enable: bool) -> Vec<Entry> {
        if enable {
            return dynamic_ability_toggle(entity, id, name, true).entries;
        }
        remove_ability_instances(entity, [id]).entries
    }

    pub fn remove_ability_instances(
        entity: u32,
        ids: impl IntoIterator<Item = u32>,
    ) -> Invocations {
        Invocations {
            entries: ids
                .into_iter()
                .map(|id| Entry {
                    entity,
                    argument: 14,
                    ignore_authority: true,
                    forward: 1,
                    head: Head {
                        ability: id,
                        source: 2,
                        ..Default::default()
                    }
                    .encode_to_vec()
                    .into(),
                    ..Default::default()
                })
                .collect(),
        }
    }

    pub fn snezhnaya_warm_area_ability(enable: bool) -> Invocations {
        if enable {
            let resources = super::profile_resources::loaded();
            let Some(name) = resources
                .as_deref()
                .and_then(|p| p.snezhnaya_content.as_ref())
                .map(|c| c.gauges.warm_area_ability.as_str())
                .filter(|name| !name.is_empty())
            else {
                return Invocations {
                    entries: Vec::new(),
                };
            };
            configured_resource_effect(
                super::LOCAL_TEAM_ENTITY,
                SNEZHNAYA_WARM_ABILITY_ID,
                name,
                &[],
                true,
                true,
                None,
            )
            .into_invocations()
        } else {
            Invocations {
                entries: vec![Entry {
                    entity: super::LOCAL_TEAM_ENTITY,
                    argument: 14,
                    ignore_authority: true,
                    forward: 1,
                    head: Head {
                        ability: SNEZHNAYA_WARM_ABILITY_ID,
                        source: 2,
                        ..Default::default()
                    }
                    .encode_to_vec()
                    .into(),
                    ..Default::default()
                }],
            }
        }
    }

    pub fn snezhnaya_avatar_abilities(avatar: u32, enable: bool) -> Invocations {
        let mut entries = Vec::new();
        let resources = super::profile_resources::loaded();
        let Some(gauges) = resources
            .as_deref()
            .and_then(|p| p.snezhnaya_content.as_ref())
            .map(|r| &r.gauges)
            .filter(|g| !g.ice_avatar_skills.is_empty())
        else {
            return Invocations { entries };
        };
        for (index, name) in gauges.ice_avatar_skills.iter().enumerate() {
            let id = FIRST_ICE_AVATAR_INSTANCE + index as u32;
            if enable {
                entries.extend(
                    configured_resource_effect(avatar, id, name, &[], true, true, None).entries,
                );
            } else {
                entries.push(Entry {
                    entity: avatar,
                    argument: 14,
                    ignore_authority: true,
                    forward: 1,
                    head: Head {
                        ability: id,
                        source: 2,
                        ..Default::default()
                    }
                    .encode_to_vec()
                    .into(),
                    ..Default::default()
                });
            }
        }
        Invocations { entries }
    }

    pub fn team_global_invoke(key: &str, value: f32) -> Invocations {
        set_global_invoke(super::LOCAL_TEAM_ENTITY, key, value)
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ServerGlobal {
        #[prost(uint32, tag = "8")]
        pub entity: u32,
        #[prost(uint32, tag = "15")]
        pub key: u32,
        #[prost(float, tag = "7")]
        pub value: f32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ServerUpdateGlobalValueNotify {
        #[prost(uint32, tag = "1")]
        pub entity_id: u32,
        #[prost(int32, tag = "2")]
        pub update_type: i32,
        #[prost(float, tag = "3")]
        pub value: f32,
        #[prost(uint32, tag = "5")]
        pub key_hash: u32,
        #[prost(float, tag = "6")]
        pub delta: f32,
    }

    pub fn server_update_global(
        entity_id: u32,
        key_hash: u32,
        value: f32,
    ) -> ServerUpdateGlobalValueNotify {
        server_update_global_typed(entity_id, 2, key_hash, value, 0.0)
    }

    pub fn add_global(
        entity_id: u32,
        key_hash: u32,
        value: f32,
        delta: f32,
    ) -> ServerUpdateGlobalValueNotify {
        server_update_global_typed(entity_id, 1, key_hash, value, delta)
    }

    pub fn server_update_global_typed(
        entity_id: u32,
        update_type: i32,
        key_hash: u32,
        value: f32,
        delta: f32,
    ) -> ServerUpdateGlobalValueNotify {
        ServerUpdateGlobalValueNotify {
            entity_id,
            update_type,
            value,
            key_hash,
            delta,
        }
    }

    pub fn set_global_invoke(entity: u32, key: &str, value: f32) -> Invocations {
        set_global_scalar(
            entity,
            crate::core_types::ability_string::Kind::Str(key.to_owned()),
            value,
        )
    }

    pub fn set_global_hash_invoke(entity: u32, key: u32, value: f32) -> Invocations {
        set_global_scalar(
            entity,
            crate::core_types::ability_string::Kind::Hash(key),
            value,
        )
    }

    fn set_global_scalar(
        entity: u32,
        key: crate::core_types::ability_string::Kind,
        value: f32,
    ) -> Invocations {
        use crate::core_types::{AbilityScalar, AbilityString};
        let data = AbilityScalar {
            key: Some(AbilityString { kind: Some(key) }),
            float_value: value,
        }
        .encode_to_vec();
        Invocations {
            entries: vec![server_meta(entity, 7, data)],
        }
    }

    fn server_meta(entity: u32, argument: i32, data: Vec<u8>) -> Entry {
        Entry {
            entity,
            argument,
            ignore_authority: true,
            forward: 1,
            head: Head {
                source: 2,
                ..Default::default()
            }
            .encode_to_vec()
            .into(),
            data: data.into(),
            ..Default::default()
        }
    }

    #[derive(Clone, PartialEq, Message)]
    struct PoseParameter {
        #[prost(message, optional, tag = "14")]
        value: Option<PosePair>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct PosePair {
        #[prost(int32, tag = "1")]
        name_id: i32,
        #[prost(message, optional, tag = "2")]
        parameter: Option<PoseValue>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct PoseValue {
        #[prost(uint32, tag = "1")]
        kind: u32,
        #[prost(bool, optional, tag = "4")]
        enabled: Option<bool>,
    }

    impl Invocations {
        pub fn append_pose_bools(&mut self, entity: u32, changes: &[(i32, bool)]) {
            for &(name_id, enabled) in changes {
                let value = PosePair {
                    name_id,
                    parameter: Some(PoseValue {
                        kind: 4,
                        enabled: Some(enabled),
                    }),
                };
                self.entries.push(server_meta(
                    entity,
                    18,
                    PoseParameter { value: Some(value) }.encode_to_vec(),
                ));
            }
        }
    }

    impl Entry {
        pub fn pose_bool(&self) -> Option<(i32, bool)> {
            if self.argument != 18 {
                return None;
            }
            let pair = PoseParameter::decode(self.data.clone()).ok()?.value?;
            let param = pair.parameter?;
            (param.kind == 4).then_some((pair.name_id, param.enabled?))
        }
    }

    #[derive(Clone, PartialEq, Message)]
    struct AbilityActionCallPlayerSnezhnayaTrain {
        #[prost(message, optional, tag = "6")]
        curve_info: Option<super::extended_features::SnezhnayaTrainCurveInfo>,
    }

    pub fn is_hyperbloom_gadget(gadget: u32) -> bool {
        gadget == 70_900_411
    }

    pub fn is_scene_celestial_gadget(gadget: u32, owner: u32) -> bool {
        (owner >> 27 == 9 && matches!(gadget, 70_950_227 | 70_950_231 | 70_950_236))
            || (owner == 0x9810_0001 && gadget == 70_950_237)
    }

    pub fn is_geo_construct_gadget(gadget: u32) -> bool {
        matches!(
            gadget,
            41_005_004 | 41_027_000 | 41_030_002 | 41_038_001 | 41_057_003 | 70_950_231
        )
    }

    pub fn records_combat_gadget_placement(gadget: u32) -> bool {
        is_geo_construct_gadget(gadget)
            || matches!(
                gadget,
                41_125_001 | 41_125_005 | 41_148_005 | 70_950_236 | 70_950_237
            )
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ClientGadget {
        #[prost(uint32, tag = "7")]
        pub gadget: u32,
        #[prost(uint32, tag = "8")]
        pub entity: u32,
        #[prost(uint32, tag = "10")]
        pub owner: u32,
        #[prost(message, optional, tag = "15")]
        pub position: Option<super::SceneVector>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Invocations {
        #[prost(message, repeated, tag = "11")]
        pub entries: Vec<Entry>,
    }

    pub fn override_value(entity: u32, ability: u32, key: u32, value: f32) -> Invocations {
        use crate::core_types::{AbilityScalar, AbilityString, ability_string::Kind};
        Invocations {
            entries: vec![Entry {
                entity,
                argument: 4,
                forward: 1,
                head: Head {
                    source: 2,
                    ability,
                    ..Default::default()
                }
                .encode_to_vec()
                .into(),
                data: AbilityScalar {
                    key: Some(AbilityString {
                        kind: Some(Kind::Hash(key)),
                    }),
                    float_value: value,
                }
                .encode_to_vec()
                .into(),
                ..Default::default()
            }],
        }
    }

    pub fn configured_effect(
        entity: u32,
        id: u32,
        name: &str,
        parameters: &[(&str, f32)],
        enabled: bool,
        initial: bool,
    ) -> Change {
        configured_resource_effect(
            entity,
            id,
            name,
            parameters,
            enabled,
            initial,
            Some(handler_config(name)),
        )
    }

    pub fn configured_relic_effect(
        entity: u32,
        id: u32,
        name: &str,
        parameters: &[(&str, f32)],
        enabled: bool,
        attach_handler: bool,
    ) -> Change {
        configured_relic_effect_at(
            entity,
            id,
            name,
            parameters,
            enabled,
            attach_handler.then(|| handler_config(name)),
        )
    }

    pub fn configured_relic_effect_at(
        entity: u32,
        id: u32,
        name: &str,
        parameters: &[(&str, f32)],
        enabled: bool,
        handler: Option<i32>,
    ) -> Change {
        let mut change =
            configured_resource_effect(entity, id, name, parameters, enabled, enabled, handler);
        if !enabled {
            change.entries.push(Entry {
                entity,
                argument: 14,
                ignore_authority: true,
                forward: 1,
                head: Head {
                    ability: id,
                    source: 2,
                    ..Default::default()
                }
                .encode_to_vec()
                .into(),
                ..Default::default()
            });
        }
        change
    }

    pub fn update_parameters(entity: u32, id: u32, parameters: &[(&str, f32)]) -> Change {
        configured_resource_effect(entity, id, "", parameters, true, false, None)
    }

    pub fn moonsign_handler(
        entity: u32,
        ability: u32,
        parameters: &[(&str, f32)],
        enabled: bool,
    ) -> Change {
        configured_resource_effect(
            entity,
            ability,
            "TeamAbility_MoonPhase",
            parameters,
            enabled,
            false,
            Some(3),
        )
    }

    fn handler_config(name: &str) -> i32 {
        match name {
            "Relic_6.0_Carry"
            | "Weapon_Catalyst_Brisingamen"
            | "Weapon_Pole_TummaLyhty"
            | "TeamAbility_MoonPhase" => 3,
            "Weapon_Pole_Perdix" | "Relic_ShieldCostUpWhenElementalArtHit" => 2,
            "Relic_7.3_Queen" => 4,
            _ => 0,
        }
    }

    fn configured_resource_effect(
        entity: u32,
        id: u32,
        name: &str,
        parameters: &[(&str, f32)],
        enabled: bool,
        initial: bool,
        handler: Option<i32>,
    ) -> Change {
        use crate::core_types::{AbilityScalar, AbilityString, ability_string::Kind};
        let parent = AbilityString {
            kind: Some(Kind::Str(name.into())),
        };
        let default_override = AbilityString {
            kind: Some(Kind::Str("Default".into())),
        };
        let scalar = |key: &str, float_value| AbilityScalar {
            key: Some(AbilityString {
                kind: Some(Kind::Str(key.into())),
            }),
            float_value,
        };
        let make = |argument, modifier, data: Vec<u8>| Entry {
            entity,
            argument,
            ignore_authority: true,
            forward: 1,
            head: Head {
                ability: if argument == 13 { 0 } else { id },
                modifier,
                source: 2,
                ..Default::default()
            }
            .encode_to_vec()
            .into(),
            data: data.into(),
            ..Default::default()
        };
        let mut entries = Vec::new();
        if !enabled && let Some(config) = handler {
            entries.push(make(
                1,
                id,
                ModifierChange {
                    action: 1,
                    config,
                    apply_entity: entity,
                    parent: Some(parent.clone()),
                    parent_override: Some(default_override.clone()),
                    ..Default::default()
                }
                .encode_to_vec(),
            ));
        }
        if enabled {
            if initial {
                entries.push(make(
                    13,
                    0,
                    ConfiguredAddAbility {
                        ability: Some(ConfiguredAbility {
                            id,
                            name: Some(parent.clone()),
                            override_name: Some(default_override.clone()),
                            overrides: parameters
                                .iter()
                                .map(|&(key, value)| scalar(key, value))
                                .collect(),
                        }),
                    }
                    .encode_to_vec(),
                ));
            }
            for &(key, value) in parameters {
                entries.push(make(4, 0, scalar(key, value).encode_to_vec()));
            }
            if let Some(config) = handler {
                entries.push(make(
                    1,
                    id,
                    ModifierChange {
                        action: 0,
                        config,
                        apply_entity: entity,
                        parent: Some(parent),
                        parent_override: Some(default_override),
                        ..Default::default()
                    }
                    .encode_to_vec(),
                ));
            }
        }
        Change { entity, entries }
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Entry {
        #[prost(double, optional, tag = "1")]
        time: Option<f64>,
        #[prost(bool, tag = "2")]
        ignore_authority: bool,
        #[prost(int32, tag = "3")]
        pub argument: i32,
        #[prost(uint32, tag = "4")]
        pub entity: u32,
        #[prost(bytes = "bytes", tag = "5")]
        head: prost::bytes::Bytes,
        #[prost(bytes = "bytes", tag = "7")]
        pub data: prost::bytes::Bytes,
        #[prost(uint32, tag = "9")]
        sequence: u32,
        #[prost(uint32, tag = "11")]
        total: u32,
        #[prost(int32, tag = "14")]
        pub forward: i32,
    }

    impl Entry {
        pub fn metatron_team_transmit_written(&self) -> bool {
            use crate::core_types::{AbilityScalar, ability_string::Kind};
            if self.entity != super::LOCAL_TEAM_ENTITY {
                return false;
            }
            let target_hash = astralia_resource_hash("_MONSTER_METATRON_S01_AVATARTRANS_STATE_");
            let matches = |scalar: &AbilityScalar| {
                scalar.float_value != 0.0
                    && scalar
                        .key
                        .as_ref()
                        .and_then(|k| k.kind.as_ref())
                        .is_some_and(|kind| match kind {
                            Kind::Hash(hash) => *hash == target_hash,
                            Kind::Str(name) => astralia_resource_hash(name) == target_hash,
                        })
            };
            match self.argument {
                7 => AbilityScalar::decode(self.data.clone()).is_ok_and(|scalar| matches(&scalar)),
                18 => GlobalBatch::decode(self.data.clone())
                    .is_ok_and(|batch| batch.values.iter().any(matches)),
                _ => false,
            }
        }

        pub fn metatron_rip_space_loaded(&self) -> bool {
            matches!(self.argument, 0 | 59)
                && self.entity == super::LOCAL_TEAM_ENTITY
                && self.energy_action().is_some_and(|(ability, local, _)| {
                    ability == METATRON_AVATAR_HANDLER_ID && local == 33003
                })
        }

        pub fn metatron_moon_support_triggered(&self) -> bool {
            self.metatron_space_support_triggered(63_215, &[8, 11])
        }

        pub fn metatron_geo_support_triggered(&self) -> bool {
            self.metatron_space_support_triggered(63_214, &[6, 10])
        }

        fn metatron_space_support_triggered(
            &self,
            avatar_ability: u32,
            team_configs: &[i32],
        ) -> bool {
            if matches!(self.argument, 0 | 59)
                && self
                    .energy_action()
                    .is_some_and(|(ability, _, _)| ability == avatar_ability)
            {
                return true;
            }
            if self.argument != 1 || self.data.len() > 512 {
                return false;
            }
            let Ok(change) = ModifierChange::decode(self.data.clone()) else {
                return false;
            };
            if change.action != 0 || !team_configs.contains(&change.config) {
                return false;
            }
            let ability_matches =
                Head::decode(self.head.clone()).is_ok_and(|head| head.ability == 63_212);
            let parent_matches = change.parent.and_then(name_hash)
                == Some(astralia_resource_hash(
                    "DynamicAbility_HPBoss_SpaceStage_Support_Team",
                ));
            ability_matches || parent_matches
        }

        pub fn energy_action(&self) -> Option<(u32, u32, u32)> {
            let head = Head::decode(self.head.clone()).ok()?;
            (head.ability != 0).then_some((
                head.ability,
                head.local.max(0) as u32,
                head.source_entity,
            ))
        }
        pub fn health_action(&self) -> Option<(u32, u32, u32, u32)> {
            let head = Head::decode(self.head.clone()).ok()?;
            if head.ability == 0 && head.modifier == 0 {
                return None;
            }
            Some((
                head.ability,
                u32::try_from(head.local).ok()?,
                head.source_entity,
                head.modifier,
            ))
        }
        pub fn trigger_endpoints(&self) -> Option<(u32, u32, u32)> {
            #[derive(Clone, PartialEq, Message)]
            struct TriggerAbility {
                #[prost(uint32, tag = "11")]
                other_id: u32,
            }
            if self.argument != 50 || !matches!(self.forward, 1 | 3) {
                return None;
            }
            let (instance, local, target) = self.energy_action()?;
            wire_budget::validate(&self.data, 1).ok()?;
            let other = TriggerAbility::decode(self.data.clone()).ok()?.other_id;
            (local != 0).then_some((instance, target, other))
        }
        pub fn energy_parameter(&self) -> Option<(u32, u32, f32)> {
            if self.argument != 4 {
                return None;
            }
            let head = Head::decode(self.head.clone()).ok()?;
            let value = crate::core_types::AbilityScalar::decode(self.data.clone()).ok()?;
            value.float_value.is_finite().then_some((
                head.ability,
                name_hash(value.key?)?,
                value.float_value,
            ))
        }
        pub fn is_phlogiston_cost_tick(&self, active_avatar: u32) -> bool {
            self.phlogiston_cost_head(active_avatar).is_some()
        }

        pub fn is_phlogiston_cost_invocation(&self) -> bool {
            self.argument == 135
        }

        pub fn phlogiston_cost_head(&self, active_avatar: u32) -> Option<(u32, i32, i32)> {
            if !self.is_phlogiston_cost_invocation()
                || self.entity != active_avatar
                || self.ignore_authority
                || !self.data.is_empty()
            {
                return None;
            }
            let head = Head::decode(self.head.as_ref()).ok()?;
            (head.ability != 0 && head.local != 0 && head.source == 0).then_some((
                head.ability,
                head.modifier_config,
                head.local,
            ))
        }

        pub fn team_phlogiston(&self) -> Option<f32> {
            let limit = phlogiston_limit();
            self.client_team_global_values()
                .into_iter()
                .rev()
                .find_map(|(key, value)| {
                    (key == astralia_resource_hash(&phlogiston_global_key())
                        && (0. ..=limit).contains(&value))
                    .then_some(value)
                })
        }

        pub fn metatron_shield_change(&self) -> Option<bool> {
            if self.ignore_authority || self.entity != super::LOCAL_TEAM_ENTITY {
                return None;
            }
            let modifier = self.energy_modifier()?;
            let ability = "Metatron_S03_Barrier";
            if modifier.parent != Some(astralia_resource_hash(ability)) {
                return None;
            }
            let source = crate::resource::legend_actions::catalog();
            let index = modifier.config as usize;
            let name = "Metatron_S03_Barrier_Shield";
            let original = source
                .modifier_order
                .get(ability)
                .and_then(|names| names.get(index));
            let sorted = source.abilities.get(ability)?["modifiers"]
                .as_object()?
                .keys()
                .nth(index);
            [original, sorted]
                .into_iter()
                .flatten()
                .any(|key| key == name)
                .then_some(modifier.added)
        }

        pub fn metatron_team_modifier(&self) -> Option<Command> {
            if self.ignore_authority || self.entity != super::LOCAL_TEAM_ENTITY {
                return None;
            }
            let change = self.energy_modifier()?;
            let parent = astralia_resource_hash("Monster_Metatron_S03_Team_Constrain");
            if !change.added
                || change.instance == 0
                || change.config >= 256
                || change.parent.is_some_and(|hash| hash != parent)
                || (change.ability != METATRON_CONSTRAIN_ID && change.parent != Some(parent))
            {
                return None;
            }
            Some(Command::MonsterModifier {
                entity: self.entity,
                ability: change.ability,
                modifier: change.instance,
                config: change.config as i32,
                action: 0,
                parent_hash: Some(parent),
                source_entity: None,
                client_ability_time: self.reported_time(),
                client_packet_sent_ms: None,
                aura_change: None,
                aura_applier: None,
            })
        }

        pub fn metatron_team_action(&self) -> Option<(u32, u32)> {
            if self.ignore_authority
                || self.entity != super::LOCAL_TEAM_ENTITY
                || !matches!(self.argument, 0 | 59)
            {
                return None;
            }
            let (ability, local, _) = self.energy_action()?;
            (ability == METATRON_CONSTRAIN_ID && local > 0).then_some((ability, local))
        }

        pub fn client_team_global_values(&self) -> Vec<(u32, f32)> {
            if self.ignore_authority {
                return Vec::new();
            }
            self.team_global_values()
        }

        fn team_global_values(&self) -> Vec<(u32, f32)> {
            self.decode_team_global_values(super::LOCAL_TEAM_ENTITY)
                .unwrap_or_default()
        }

        pub fn is_client_team_entry(&self, team: u32) -> bool {
            team != 0 && self.entity == team && !self.ignore_authority
        }

        pub fn client_globals_for_team(&self, team: u32) -> Vec<(u32, f32)> {
            if !self.is_client_team_entry(team) {
                return Vec::new();
            }
            self.decode_team_global_values(team).unwrap_or_default()
        }

        fn decode_team_global_values(&self, team: u32) -> Option<Vec<(u32, f32)>> {
            use crate::core_types::AbilityScalar;
            if self.entity != team {
                return None;
            }
            let scalars = match self.argument {
                7 => {
                    wire_budget::validate(&self.data, 16).ok()?;
                    vec![AbilityScalar::decode(self.data.clone()).ok()?]
                }
                27 => {
                    wire_budget::validate(&self.data, 128).ok()?;
                    GlobalBatch::decode(self.data.clone()).ok()?.values
                }
                _ => return None,
            };
            Some(
                scalars
                    .into_iter()
                    .filter_map(|scalar| {
                        let key = scalar.key.and_then(name_hash)?;
                        scalar
                            .float_value
                            .is_finite()
                            .then_some((key, scalar.float_value))
                    })
                    .collect(),
            )
        }

        pub fn snezhnaya_train_call(
            &self,
        ) -> Option<super::extended_features::SnezhnayaTrainCurveInfo> {
            if self.argument != 78 || self.data.len() > 2048 {
                return None;
            }
            AbilityActionCallPlayerSnezhnayaTrain::decode(self.data.clone())
                .ok()?
                .curve_info
        }

        pub fn lunar_weapon_transition(&self) -> Option<(u32, u32, i32, i32, u32)> {
            if self.argument != 1 || self.entity >> 27 != 1 || self.data.len() > 512 {
                return None;
            }
            let change = ModifierChange::decode(self.data.clone()).ok()?;
            let parent = change.parent.and_then(name_hash)?;
            let expected = match parent {
                hash if hash == astralia_resource_hash("Weapon_Pole_Perdix") => 1,
                hash if hash == astralia_resource_hash("Weapon_Pole_TummaLyhty") => 0,
                hash if hash == astralia_resource_hash("Weapon_Catalyst_Brisingamen") => 0,
                _ => return None,
            };
            if change.config != expected || !matches!(change.action, 0 | 1) {
                return None;
            }
            let head = Head::decode(self.head.clone()).ok()?;
            Some((
                head.ability,
                head.modifier,
                change.action,
                change.config,
                change.apply_entity,
            ))
        }

        pub fn avatar_modifier_removed(&self) -> Option<(u32, u32)> {
            if self.argument != 1 || self.entity >> 27 != 1 || self.data.len() > 512 {
                return None;
            }
            let change = ModifierChange::decode(self.data.clone()).ok()?;
            let head = Head::decode(self.head.clone()).ok()?;
            (change.action == 1 && head.modifier != 0).then_some((head.ability, head.modifier))
        }

        pub fn lunar_relic_common(&self) -> Option<(u32, i32, u32)> {
            if self.argument != 1 || self.entity >> 27 != 1 || self.data.len() > 512 {
                return None;
            }
            let change = ModifierChange::decode(self.data.clone()).ok()?;
            let parent = change.parent.and_then(name_hash)?;
            if change.action != 0
                || !matches!(
                    (parent, change.config),
                    (hash, 4) if hash == astralia_resource_hash("Relic_6.0_Carry")
                ) && !matches!(
                    (parent, change.config),
                    (hash, 3) if hash == astralia_resource_hash("Relic_6.0_Support")
                )
            {
                return None;
            }
            let head = Head::decode(self.head.clone()).ok()?;
            if !matches!((head.ability, change.config), (63_160, 4) | (63_161, 3)) {
                return None;
            }
            Some((head.ability, change.config, change.apply_entity))
        }

        pub fn correct_carry_bonus(
            &self,
            recipient: u32,
            holder: u32,
            ratio: f32,
        ) -> Option<Change> {
            let (ability, config, source) = self.lunar_relic_common()?;
            let head = Head::decode(self.head.clone()).ok()?;
            if recipient != self.entity
                || config != 4
                || source != holder
                || head.source_entity != holder
                || head.modifier == 0
                || recipient >> 27 != 1
                || !ratio.is_finite()
                || ratio <= 0.
            {
                return None;
            }
            const KEYS: [&str; 3] = [
                "Actor_ElemReactMoonShockDelta",
                "Actor_ElemReactMoonOvergrowDelta",
                "Actor_ElemReactMoonCrystallizeWaterDelta",
            ];
            let mut seen = [false; 3];
            let mut repaired = false;
            let mut fields = self.data.as_ref();
            let mut data = Vec::with_capacity(fields.len());
            while !fields.is_empty() {
                let start = fields;
                let (tag, wire) = prost::encoding::decode_key(&mut fields).ok()?;
                if tag == 6 {
                    let mut property = ModifierProperty::default();
                    prost::encoding::message::merge(
                        wire,
                        &mut property,
                        &mut fields,
                        prost::encoding::DecodeContext::default(),
                    )
                    .ok()?;
                    let key = name_hash(property.key.clone()?)?;
                    let index = KEYS
                        .iter()
                        .position(|name| astralia_resource_hash(name) == key)?;
                    if std::mem::replace(&mut seen[index], true)
                        || (property.value != 0. && property.value != ratio)
                    {
                        return None;
                    }
                    repaired |= property.value == 0.;
                    property.value = ratio;
                    prost::encoding::message::encode(tag, &property, &mut data);
                } else {
                    prost::encoding::skip_field(
                        wire,
                        tag,
                        &mut fields,
                        prost::encoding::DecodeContext::default(),
                    )
                    .ok()?;
                    data.extend_from_slice(&start[..start.len() - fields.len()]);
                }
            }
            if !repaired || !seen.into_iter().all(|present| present) {
                return None;
            }
            let modifier = ability.checked_add(1000)?;
            let mut change = self.relay_lunar_modifier(recipient, modifier, data.into());
            let mut corrected_head = change.entries[0].head.to_vec();
            prost::encoding::uint32::encode(3, &modifier, &mut corrected_head);
            change.entries[0].head = corrected_head.into();
            {
                let mut removal = self.clone();
                removal.forward = 1;
                removal.ignore_authority = true;
                removal.data = ModifierChange {
                    action: 1,
                    ..Default::default()
                }
                .encode_to_vec()
                .into();
                removal.sequence = 0;
                removal.total = 0;
                change.entries[0].sequence = 0;
                change.entries[0].total = 0;
                change.entries.insert(0, removal);
            }
            Some(change)
        }

        fn relay_lunar_modifier(
            &self,
            recipient: u32,
            modifier: u32,
            data: prost::bytes::Bytes,
        ) -> Change {
            let mut entry = self.clone();
            entry.entity = recipient;
            entry.forward = 1;
            entry.ignore_authority = true;
            entry.data = data;
            let mut head = self.head.to_vec();
            prost::encoding::uint32::encode(9, &2, &mut head);
            prost::encoding::uint32::encode(14, &modifier, &mut head);
            entry.head = head.into();
            Change {
                entity: recipient,
                entries: vec![entry],
            }
        }

        pub fn is_element_attachment(&self) -> bool {
            if self.argument != 1 || self.data.len() > 256 {
                return false;
            }
            ModifierChange::decode(self.data.clone()).is_ok_and(|change| {
                matches!(
                    aura_change(
                        change.action,
                        change.config,
                        change.parent.and_then(name_hash)
                    ),
                    Some(astralia_core::domain::CombatAuraChange::Apply(_))
                )
            })
        }

        pub fn removed_ability(&self) -> Option<u32> {
            if self.argument != 14 {
                return None;
            }
            Some(Head::decode(self.head.clone()).ok()?.ability).filter(|&ability| ability != 0)
        }

        pub fn dendro_reaction(&self) -> Option<(bool, u32)> {
            if self.argument != 1 || self.data.len() > 256 {
                return None;
            }
            let change = ModifierChange::decode(self.data.clone()).ok()?;
            if change.action != 0 || change.apply_entity >> 27 != 1 {
                return None;
            }
            let parent = name_hash(change.parent?)?;
            let matches = |names: &[&str]| {
                names
                    .iter()
                    .any(|name| astralia_resource_hash(name) == parent)
            };
            let advanced = if matches(&[
                "ElementAbility_OverGrow_Mushroom_Electric",
                "ElementAbility_OverGrow_Mushroom_Fire",
            ]) {
                true
            } else if matches(&[
                "ElementAbility_OverGrow",
                "ElementAbility_MoonOvergrow",
                "ElementAbility_Overdose_ApplyModifier",
            ]) {
                false
            } else {
                return None;
            };
            Some((advanced, change.apply_entity))
        }

        pub fn electro_charged_owner(&self) -> Option<u32> {
            if self.argument != 19 || self.data.len() > 512 {
                return None;
            }
            wire_budget::validate(&self.data, 24).ok()?;
            let update = BaseReactionDamage::decode(self.data.clone()).ok()?;
            (update.reaction == 12
                && name_hash(update.ability?)
                    == Some(astralia_resource_hash("ElementAbility_Electric"))
                && name_hash(update.key?)
                    == Some(astralia_resource_hash(
                        "ElementAbility_Electric_BaseReactionDamage",
                    ))
                && update.caster >> 27 == 1
                && update.caster & 0x07ff_ffff != 0)
                .then_some(update.caster)
        }

        pub fn transformative_owner(
            &self,
        ) -> Option<(astralia_core::domain::CombatTransformativeReaction, u32)> {
            use astralia_core::domain::{CombatElement as E, CombatTransformativeReaction as R};
            if self.argument != 19 || self.data.len() > 512 {
                return None;
            }
            wire_budget::validate(&self.data, 24).ok()?;
            let update = BaseReactionDamage::decode(self.data.clone()).ok()?;
            if update.caster >> 27 != 1 || update.caster & 0x07ff_ffff == 0 {
                return None;
            }
            let parent = name_hash(update.ability?)?;
            let key = name_hash(update.key?)?;
            [
                (3, "ElementAbility_Burning", R::Burning),
                (1, "ElementAbility_Explode", R::Overloaded),
                (16, "ElementAbility_Superconductor", R::Superconduct),
                (31, "ElementAbility_Frozen_Broken", R::Shatter),
                (17, "ElementAbility_Swirl_Fire", R::Swirl(E::Pyro)),
                (18, "ElementAbility_Swirl_Water", R::Swirl(E::Hydro)),
                (19, "ElementAbility_Swirl_Electric", R::Swirl(E::Electro)),
                (20, "ElementAbility_Swirl_Ice", R::Swirl(E::Cryo)),
            ]
            .into_iter()
            .find_map(|(code, ability, reaction)| {
                (update.reaction == code
                    && parent == astralia_resource_hash(ability)
                    && key == astralia_resource_hash(&format!("{ability}_BaseReactionDamage")))
                .then_some((reaction, update.caster))
            })
        }

        pub fn electro_charged_conducted(&self) -> Option<ElectroChargedConduct> {
            if self.argument != 1 || self.entity >> 27 != 2 || self.data.len() > 256 {
                return None;
            }
            let change = ModifierChange::decode(self.data.clone()).ok()?;
            if change.action != 0
                || change.config != 7
                || change.parent.and_then(name_hash)
                    != Some(astralia_resource_hash("ElementAbility_Electric"))
            {
                return None;
            }
            let other_monster = |entity: u32| entity >> 27 == 2 && entity != self.entity;
            let applier = Some(change.apply_entity).filter(|&entity| other_monster(entity));
            let source = Head::decode(self.head.clone())
                .ok()
                .map(|head| head.source_entity)
                .filter(|&entity| other_monster(entity));
            let origin = match (applier, source) {
                (Some(a), Some(b)) if a != b => None,
                _ => applier.or(source),
            };
            Some(ElectroChargedConduct { origin })
        }

        pub fn electro_charged_applied(&self) -> bool {
            self.argument == 1
                && self.data.len() <= 256
                && ModifierChange::decode(self.data.clone()).is_ok_and(|change| {
                    change.action == 0
                        && change.config == 5
                        && change.parent.and_then(name_hash)
                            == Some(astralia_resource_hash("ElementAbility_Electric"))
                })
        }

        pub fn stellar_target(parent: Option<u32>, config: i32) -> bool {
            parent == Some(astralia_resource_hash("ElementAbility_StarSuperconductor"))
                && matches!(config, 0 | 4)
        }

        pub fn stellar_conduct_applied(&self) -> bool {
            self.argument == 1
                && self.entity >> 27 == 2
                && self.data.len() <= 256
                && ModifierChange::decode(self.data.clone()).is_ok_and(|change| {
                    change.action == 0
                        && Self::stellar_target(change.parent.and_then(name_hash), change.config)
                })
        }

        pub fn freeze_transition(&self) -> Option<(&'static str, i32)> {
            if self.argument != 1 || self.data.len() > 256 {
                return None;
            }
            let change = ModifierChange::decode(self.data.clone()).ok()?;
            let parent = name_hash(change.parent?)?;
            [
                "ElementAbility_Freeze",
                "ElementAbility_Frozen",
                "ElementAbility_Frozen_Broken",
            ]
            .into_iter()
            .find(|name| astralia_resource_hash(name) == parent)
            .map(|name| (name, change.action))
        }

        pub fn shield_transition(&self) -> Option<(&'static str, i32, i32, u32)> {
            if self.argument != 1 || self.data.len() > 256 {
                return None;
            }
            let change = ModifierChange::decode(self.data.clone()).ok()?;
            let parent = name_hash(change.parent?)?;
            [
                "ElementAbility_CrystalSeed_Water",
                "Avatar_Zhongli_RockShield",
                "Avatar_Diona_ElementalArt_Shield",
            ]
            .into_iter()
            .find(|name| astralia_resource_hash(name) == parent)
            .map(|name| (name, change.action, change.config, change.apply_entity))
        }

        pub fn particle_action(&self) -> Option<(u32, u32, u32)> {
            if !matches!(self.argument, 0 | 57) || self.data.len() > 128 {
                return None;
            }
            let head = Head::decode(self.head.clone()).ok()?;
            (head.ability != 0 && (head.local > 0 || self.argument == 57)).then_some((
                head.ability,
                head.local.max(0) as u32,
                head.source_entity,
            ))
        }

        pub fn energy_modifier(&self) -> Option<EnergyModifierEvent> {
            if self.argument != 1 {
                return None;
            }
            let head = Head::decode(self.head.clone()).ok()?;
            let change = ModifierChange::decode(self.data.clone()).ok()?;
            let parent = change
                .parent
                .and_then(name_hash)
                .filter(|&hash| hash != astralia_resource_hash("Default"))
                .or_else(|| {
                    change
                        .parent_override
                        .and_then(name_hash)
                        .filter(|&hash| hash != astralia_resource_hash("Default"))
                });
            let source = if head.source_entity != 0 {
                head.source_entity
            } else {
                change.apply_entity
            };
            matches!(change.action, 0 | 1).then_some(EnergyModifierEvent {
                added: change.action == 0,
                parent,
                config: u32::try_from(change.config).ok()?,
                instance: head.modifier,
                ability: head.ability,
                source,
            })
        }

        pub fn modifier_instance(&self) -> u32 {
            Head::decode(self.head.clone()).map_or(0, |head| head.modifier)
        }

        pub fn ability_binding(&self) -> Option<(u32, u32)> {
            match self.argument {
                13 => {
                    let ability = AddAbility::decode(self.data.clone()).ok()?.ability?;
                    Some((ability.id, name_hash(ability.name?)?))
                }
                1 => {
                    let change = ModifierChange::decode(self.data.clone()).ok()?;
                    if change.action != 0 {
                        return None;
                    }
                    let head = Head::decode(self.head.clone()).ok()?;
                    let hash = name_hash(change.parent.or(change.parent_override)?)?;
                    (hash != astralia_resource_hash("Default")).then_some((head.ability, hash))
                }
                _ => None,
            }
        }

        pub fn anastasya_stamina_modifier(
            &self,
            parent_hash: u32,
            bound_ability: u32,
            config: i32,
        ) -> Option<(u32, bool)> {
            if self.argument != 1 {
                return None;
            }
            let head = Head::decode(self.head.clone()).ok()?;
            if head.modifier == 0 {
                return None;
            }
            let change = ModifierChange::decode(self.data.clone()).ok()?;
            match change.action {
                1 => Some((head.modifier, false)),
                0 => (bound_ability != 0
                    && head.ability == bound_ability
                    && change.config == config
                    && change
                        .parent
                        .map(name_hash)
                        .is_none_or(|hash| hash == Some(parent_hash))
                    && (change.apply_entity == 0 || change.apply_entity == self.entity))
                    .then_some((head.modifier, true)),
                _ => None,
            }
        }
        pub fn removes_locked_element(&self) -> bool {
            self.argument == 1
                && Head::decode(self.head.clone())
                    .is_ok_and(|head| (62000..62007).contains(&head.modifier))
                && ModifierChange::decode(self.data.clone()).is_ok_and(|change| change.action == 1)
        }
        pub fn reported_time(&self) -> Option<f64> {
            self.time.filter(|time| time.is_finite() && *time >= 0.0)
        }
    }

    pub struct EnergyModifierEvent {
        pub added: bool,
        pub parent: Option<u32>,
        pub config: u32,
        pub instance: u32,
        pub ability: u32,
        pub source: u32,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ElectroChargedConduct {
        pub origin: Option<u32>,
    }

    #[derive(Default)]
    pub struct ReactionScopes {
        entries: std::collections::BTreeMap<(u32, u32), (u32, u32)>,
    }

    impl ReactionScopes {
        pub fn retain(&mut self, present: impl Fn(u32) -> bool) {
            self.entries.retain(|&(entity, _), _| present(entity));
        }

        pub fn observe(&mut self, entry: &Entry) {
            if entry.argument != 1 || entry.data.len() > 256 || entry.entity >> 27 != 2 {
                return;
            }
            let (Ok(head), Ok(change)) = (
                Head::decode(entry.head.clone()),
                ModifierChange::decode(entry.data.clone()),
            ) else {
                return;
            };
            if head.modifier == 0 {
                return;
            }
            let key = (entry.entity, head.modifier);
            match change.action {
                0 => {
                    self.entries.remove(&key);
                    if let Some(parent) = change.parent.and_then(name_hash)
                        && [
                            astralia_core::domain::CombatElement::Pyro,
                            astralia_core::domain::CombatElement::Cryo,
                            astralia_core::domain::CombatElement::Hydro,
                            astralia_core::domain::CombatElement::Electro,
                            astralia_core::domain::CombatElement::Physical,
                        ]
                        .into_iter()
                        .any(|element| scoped_reaction(parent, element).is_some())
                        && self.entries.len() < 1024
                    {
                        self.entries.insert(key, (head.ability, parent));
                    }
                }
                1 => {
                    self.entries.remove(&key);
                }
                _ => {}
            }
        }

        pub(super) fn reaction(
            &self,
            entity: u32,
            ability: u32,
            modifier: u32,
            element: astralia_core::domain::CombatElement,
        ) -> Option<astralia_core::domain::CombatTransformativeReaction> {
            let &(bound, parent) = self.entries.get(&(entity, modifier))?;
            if bound == 0 || bound != ability {
                return None;
            }
            scoped_reaction(parent, element)
        }
    }

    fn scoped_reaction(
        parent: u32,
        element: astralia_core::domain::CombatElement,
    ) -> Option<astralia_core::domain::CombatTransformativeReaction> {
        use astralia_core::domain::{CombatElement as E, CombatTransformativeReaction as R};
        if element == E::Physical {
            return (parent == astralia_resource_hash("ElementAbility_Frozen_Broken"))
                .then_some(R::Shatter);
        }
        let swirl = match element {
            E::Pyro => "ElementAbility_Swirl_Fire",
            E::Cryo => "ElementAbility_Swirl_Ice",
            E::Hydro => "ElementAbility_Swirl_Water",
            E::Electro => "ElementAbility_Swirl_Electric",
            _ => return None,
        };
        if parent == astralia_resource_hash(swirl) {
            return Some(R::Swirl(element));
        }
        match element {
            E::Pyro if parent == astralia_resource_hash("ElementAbility_Burning") => {
                Some(R::Burning)
            }
            E::Pyro if parent == astralia_resource_hash("ElementAbility_Explode") => {
                Some(R::Overloaded)
            }
            E::Cryo if parent == astralia_resource_hash("ElementAbility_Superconductor") => {
                Some(R::Superconduct)
            }
            _ => None,
        }
    }

    pub fn locked_element(
        entity: u32,
        element: Option<astralia_core::domain::ProtagonistElement>,
        initial: bool,
    ) -> Change {
        use crate::core_types::{AbilityString, AppliedAbility, ability_string::Kind};
        use astralia_core::domain::ProtagonistElement;
        let elements = [
            ProtagonistElement::Fire,
            ProtagonistElement::Water,
            ProtagonistElement::Grass,
            ProtagonistElement::Electric,
            ProtagonistElement::Ice,
            ProtagonistElement::Wind,
            ProtagonistElement::Rock,
        ];
        let make = |argument, ability, modifier, data: Vec<u8>| Entry {
            time: None,
            ignore_authority: true,
            argument,
            entity,
            head: Head {
                ability,
                modifier,
                local: 0,
                source: 2,
                ..Default::default()
            }
            .encode_to_vec()
            .into(),
            data: data.into(),
            sequence: 0,
            total: 0,
            forward: 1,
        };
        let mut entries = Vec::new();
        if initial && element.is_none() {
            for id in 62000..62007 {
                entries.push(make(
                    1,
                    0,
                    id,
                    ModifierChange {
                        action: 1,
                        parent: None,
                        parent_override: None,
                        config: 2,
                        apply_entity: entity,
                        ..Default::default()
                    }
                    .encode_to_vec(),
                ));
            }
        }
        if let Some(element) = element {
            let index = elements
                .iter()
                .position(|value| *value == element)
                .unwrap_or(0);
            let id = 62000 + index as u32;
            let name = AbilityString {
                kind: Some(Kind::Str(format!(
                    "QATest_SelfElem{}Add",
                    element.resource_key()
                ))),
            };
            let default_override = AbilityString {
                kind: Some(Kind::Str("Default".into())),
            };
            if initial {
                entries.push(make(
                    13,
                    0,
                    0,
                    AddAbility {
                        ability: Some(AppliedAbility {
                            id,
                            name: Some(name.clone()),
                            override_name: Some(default_override.clone()),
                        }),
                    }
                    .encode_to_vec(),
                ));
            }
            entries.push(make(
                1,
                id,
                id,
                ModifierChange {
                    action: 0,
                    parent: Some(name),
                    parent_override: Some(default_override),
                    config: 2,
                    apply_entity: entity,
                    ..Default::default()
                }
                .encode_to_vec(),
            ));
        }
        Change { entries, entity }
    }
    pub(super) fn astralia_resource_hash(name: &str) -> u32 {
        name.encode_utf16().fold(0u32, |h, ch| {
            h.wrapping_mul(131).wrapping_add(u32::from(ch))
        })
    }

    pub fn remove_locked_element(
        entity: u32,
        element: astralia_core::domain::ProtagonistElement,
    ) -> Change {
        use astralia_core::domain::ProtagonistElement::*;
        let index = match element {
            Fire => 0,
            Water => 1,
            Grass => 2,
            Electric => 3,
            Ice => 4,
            Wind => 5,
            Rock => 6,
        };
        let mut change = locked_element(entity, None, true);
        change.entries.retain(|entry| {
            Head::decode(entry.head.clone()).is_ok_and(|h| h.modifier == 62000 + index)
        });
        change
    }

    pub fn avatar_mirror_change(
        entity_wire: u32,
        ability: u32,
        modifier: u32,
        local: i32,
        parent_hash: Option<u32>,
    ) -> Change {
        avatar_modifier_change(entity_wire, ability, modifier, local, parent_hash, 0, 0)
    }

    pub fn monster_modifier(
        entity: u32,
        caster: u32,
        ability: u32,
        modifier: u32,
        parent: &str,
        config: i32,
        added: bool,
    ) -> Invocations {
        use crate::core_types::{AbilityString, ability_string::Kind};
        let string = |s: &str| {
            Some(AbilityString {
                kind: Some(Kind::Str(s.to_owned())),
            })
        };
        Invocations {
            entries: vec![Entry {
                entity,
                argument: 1,
                ignore_authority: true,
                forward: 1,
                head: Head {
                    ability,
                    modifier,
                    source: 2,
                    source_entity: caster,
                    ..Default::default()
                }
                .encode_to_vec()
                .into(),
                data: ModifierChange {
                    config,
                    action: i32::from(!added),
                    apply_entity: caster,
                    parent: string(parent),
                    parent_override: string("Default"),
                    ..Default::default()
                }
                .encode_to_vec()
                .into(),
                ..Default::default()
            }],
        }
    }

    pub fn remove_avatar_modifier(
        entity: u32,
        ability: u32,
        modifier: u32,
        parent: u32,
        config: u32,
    ) -> Entry {
        avatar_modifier_change(entity, ability, modifier, 0, Some(parent), config as i32, 1)
            .entries
            .remove(0)
    }

    fn avatar_modifier_change(
        entity_wire: u32,
        ability: u32,
        modifier: u32,
        local: i32,
        parent_hash: Option<u32>,
        config: i32,
        action: i32,
    ) -> Change {
        use crate::core_types::{AbilityString, ability_string::Kind};
        let parent = parent_hash.map(|hash| AbilityString {
            kind: Some(Kind::Hash(hash)),
        });
        Change {
            entity: entity_wire,
            entries: vec![Entry {
                time: None,
                ignore_authority: true,
                argument: 1,
                entity: entity_wire,
                head: Head {
                    ability,
                    modifier,
                    local,
                    source: 2,
                    ..Default::default()
                }
                .encode_to_vec()
                .into(),
                data: ModifierChange {
                    apply_entity: entity_wire,
                    action,
                    parent,
                    parent_override: None,
                    config,
                    ..Default::default()
                }
                .encode_to_vec()
                .into(),
                sequence: 0,
                total: 0,
                forward: 1,
            }],
        }
    }

    pub fn mitya_skill_window(
        entity: u32,
        ability: u32,
        mode: u8,
        active: bool,
        configs: [i32; 2],
    ) -> Change {
        use crate::core_types::{AbilityString, ability_string::Kind};
        let mut entries = Vec::new();
        for (index, config) in configs.into_iter().enumerate() {
            entries.push(Entry {
                entity,
                argument: 1,
                forward: 1,
                ignore_authority: true,
                head: Head {
                    source: 2,
                    ability,
                    modifier: 62050 + index as u32,
                    ..Default::default()
                }
                .encode_to_vec()
                .into(),
                data: ModifierChange {
                    apply_entity: entity,
                    action: 1,
                    config,
                    ..Default::default()
                }
                .encode_to_vec()
                .into(),
                ..Default::default()
            });
        }
        if active && matches!(mode, 1 | 2) {
            let index = usize::from(mode - 1);
            entries.push(Entry {
                entity,
                argument: 1,
                forward: 1,
                ignore_authority: true,
                head: Head {
                    source: 2,
                    ability,
                    modifier: 62050 + index as u32,
                    ..Default::default()
                }
                .encode_to_vec()
                .into(),
                data: ModifierChange {
                    apply_entity: entity,
                    action: 0,
                    config: configs[index],
                    parent: Some(AbilityString {
                        kind: Some(Kind::Str("Avatar_Mitya_ElementalArt".into())),
                    }),
                    parent_override: Some(AbilityString {
                        kind: Some(Kind::Str("Default".into())),
                    }),
                    ..Default::default()
                }
                .encode_to_vec()
                .into(),
                ..Default::default()
            });
        }
        Change { entity, entries }
    }

    #[derive(Clone, PartialEq, Message)]
    struct InitFinish {
        #[prost(message, repeated, tag = "15")]
        entries: Vec<Entry>,
        #[prost(uint32, tag = "10")]
        entity: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Change {
        #[prost(message, repeated, tag = "10")]
        entries: Vec<Entry>,
        #[prost(uint32, tag = "13")]
        pub entity: u32,
    }

    impl Change {
        pub fn for_entity(entity: u32, entries: Vec<Entry>) -> Self {
            Self { entity, entries }
        }

        pub fn into_invocations(self) -> Invocations {
            Invocations {
                entries: self.entries,
            }
        }

        pub fn removed_abilities(&self) -> impl Iterator<Item = u32> + '_ {
            self.entries.iter().filter_map(Entry::removed_ability)
        }

        pub fn added_abilities(&self) -> Vec<super::AbilityEmbryo> {
            self.entries
                .iter()
                .filter(|entry| entry.argument == 13)
                .filter_map(|entry| {
                    let ability = AddAbility::decode(entry.data.clone()).ok()?.ability?;
                    Some(super::AbilityEmbryo {
                        id: ability.id,
                        name_hash: name_hash(ability.name?)?,
                        override_hash: name_hash(ability.override_name?)?,
                    })
                })
                .collect()
        }
    }

    #[derive(Clone, PartialEq, Message)]
    struct AddAbility {
        #[prost(message, optional, tag = "10")]
        ability: Option<crate::core_types::AppliedAbility>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub(super) struct ConfiguredAbility {
        #[prost(message, optional, tag = "1")]
        pub(super) name: Option<crate::core_types::AbilityString>,
        #[prost(message, optional, tag = "2")]
        pub(super) override_name: Option<crate::core_types::AbilityString>,
        #[prost(message, repeated, tag = "3")]
        pub(super) overrides: Vec<crate::core_types::AbilityScalar>,
        #[prost(uint32, tag = "4")]
        pub(super) id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    struct ConfiguredAddAbility {
        #[prost(message, optional, tag = "10")]
        ability: Option<ConfiguredAbility>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct Head {
        #[prost(uint32, tag = "11")]
        source_entity: u32,
        #[prost(int32, tag = "9")]
        source: i32,
        #[prost(uint32, tag = "3")]
        ability: u32,
        #[prost(int32, tag = "4")]
        modifier_config: i32,
        #[prost(uint32, tag = "14")]
        modifier: u32,
        #[prost(int32, tag = "15")]
        local: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    struct ElementShield {
        #[prost(float, optional, tag = "1")]
        shield: Option<f32>,
        #[prost(float, optional, tag = "4")]
        maximum: Option<f32>,
        #[prost(bool, tag = "9")]
        broken: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    struct DamageShieldBar {
        #[prost(float, optional, tag = "11")]
        shield: Option<f32>,
        #[prost(float, optional, tag = "2")]
        maximum: Option<f32>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct ModifierChange {
        #[prost(uint32, tag = "2")]
        apply_entity: u32,
        #[prost(int32, tag = "1")]
        action: i32,
        #[prost(bool, tag = "4")]
        is_attached_parent_ability: bool,
        #[prost(message, optional, tag = "7")]
        parent: Option<crate::core_types::AbilityString>,
        #[prost(message, optional, tag = "5")]
        parent_override: Option<crate::core_types::AbilityString>,
        #[prost(int32, tag = "15")]
        config: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    struct ModifierProperty {
        #[prost(float, tag = "6")]
        value: f32,
        #[prost(message, optional, tag = "14")]
        key: Option<crate::core_types::AbilityString>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct BaseReactionDamage {
        #[prost(message, optional, tag = "2")]
        key: Option<crate::core_types::AbilityString>,
        #[prost(message, optional, tag = "4")]
        ability: Option<crate::core_types::AbilityString>,
        #[prost(uint32, tag = "9")]
        reaction: u32,
        #[prost(uint32, tag = "11")]
        caster: u32,
    }

    fn aura_change(
        action: i32,
        config: i32,
        parent: Option<u32>,
    ) -> Option<astralia_core::domain::CombatAuraChange> {
        use astralia_core::domain::{CombatAuraChange as Change, CombatElement as E};
        if action == 1 {
            return Some(Change::Remove);
        }
        if action != 0 {
            return None;
        }
        let parent = parent?;
        [
            ("ElementAbility_Fire", 0, E::Pyro),
            ("ElementAbility_StickWater", 0, E::Hydro),
            ("ElementAbility_StickGrass", 0, E::Dendro),
            ("ElementAbility_StickElectric", 0, E::Electro),
            ("ElementAbility_Ice", 0, E::Cryo),
        ]
        .into_iter()
        .find_map(|(name, expected_config, element)| {
            (config == expected_config && parent == astralia_resource_hash(name))
                .then_some(Change::Apply(element))
        })
    }

    #[derive(Clone, PartialEq, Message)]
    struct GlobalBatch {
        #[prost(message, repeated, tag = "15")]
        values: Vec<crate::core_types::AbilityScalar>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct CreateGadget {
        #[prost(message, optional, tag = "7")]
        rotation: Option<super::SceneVector>,
        #[prost(message, optional, tag = "13")]
        position: Option<super::SceneVector>,
        #[prost(uint32, tag = "15")]
        room: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    struct Summon {
        #[prost(message, optional, tag = "4")]
        rotation: Option<super::SceneVector>,
        #[prost(message, optional, tag = "14")]
        position: Option<super::SceneVector>,
    }

    fn name_hash(name: crate::core_types::AbilityString) -> Option<u32> {
        use crate::core_types::ability_string::Kind;
        Some(match name.kind? {
            Kind::Hash(hash) => hash,
            Kind::Str(name) => name.encode_utf16().fold(0u32, |hash, ch| {
                hash.wrapping_mul(131).wrapping_add(u32::from(ch))
            }),
        })
    }

    pub fn decode(id: u16, body: prost::bytes::Bytes) -> Result<Vec<Entry>, ProtocolError> {
        decode_batch(id, body).map(|batch| batch.entries)
    }

    pub struct AbilityBatch {
        pub initialized_entity: Option<u32>,
        pub entries: Vec<Entry>,
    }

    pub fn decode_batch(id: u16, body: prost::bytes::Bytes) -> Result<AbilityBatch, ProtocolError> {
        wire_budget::validate(&body, 256)?;
        let (mut entries, owner) = match id {
            INIT_FINISH => {
                let root = InitFinish::decode(body)?;
                (root.entries, root.entity)
            }
            CHANGE => {
                let root = Change::decode(body)?;
                (root.entries, root.entity)
            }
            INVOCATIONS => (Invocations::decode(body)?.entries, 0),
            _ => return Err(ProtocolError::InvalidInput),
        };
        entries.truncate(256);
        entries.retain(|entry| {
            entry.data.len() <= 4096
                && entry.head.len() <= 128
                && entry.time.is_none_or(f64::is_finite)
                && wire_budget::validate(&entry.head, 16).is_ok()
        });
        for entry in &mut entries {
            if entry.entity == 0 {
                entry.entity = owner;
            }
        }
        Ok(AbilityBatch {
            initialized_entity: (id == INIT_FINISH && owner != 0).then_some(owner),
            entries,
        })
    }

    fn reported_global(entity: u32, scalar: crate::core_types::AbilityScalar) -> Option<Command> {
        let value = scalar.float_value;
        if !value.is_finite() {
            return None;
        }
        let key = name_hash(scalar.key?)?;
        let v = &astralia_combat::profile::rules().values;
        if key == crate::resource::ability_hash(&v.mavuika_energy_global)
            || key == crate::resource::ability_hash(&v.skirk_energy_global)
        {
            return None;
        }
        Some(Command::AvatarGlobal { entity, key, value })
    }
    pub fn lower_avatar(entry: &Entry) -> Result<Option<Command>, ProtocolError> {
        if entry.entity >> 27 != 1 || entry.entity & 0x07ff_ffff == 0 {
            return Ok(None);
        }
        let entity = entry.entity & 0x07ff_ffff;
        match entry.argument {
            7 => {
                if wire_budget::validate(&entry.data, 32).is_err() {
                    return Ok(None);
                }
                let Ok(scalar) = crate::core_types::AbilityScalar::decode(entry.data.clone())
                else {
                    return Ok(None);
                };
                Ok(reported_global(entity, scalar))
            }
            27 => {
                if wire_budget::validate(&entry.data, 512).is_err() {
                    return Ok(None);
                }
                let Ok(batch) = GlobalBatch::decode(entry.data.clone()) else {
                    return Ok(None);
                };
                let commands: Vec<_> = batch
                    .values
                    .into_iter()
                    .take(128)
                    .filter_map(|scalar| reported_global(entity, scalar))
                    .collect();
                Ok((!commands.is_empty()).then_some(Command::Batch(commands)))
            }
            1 => {
                wire_budget::validate(&entry.data, 64)?;
                let head = Head::decode(entry.head.clone())?;
                let change = ModifierChange::decode(entry.data.clone())?;
                if head.modifier == 0 || !matches!(change.action, 0 | 1) {
                    return Ok(None);
                }
                let parent_hash = change
                    .parent
                    .clone()
                    .and_then(name_hash)
                    .filter(|&hash| hash != astralia_resource_hash("Default"))
                    .or_else(|| change.parent_override.clone().and_then(name_hash));
                if change.action == 0
                    && head.ability == 0
                    && parent_hash.is_none_or(|hash| hash == astralia_resource_hash("Default"))
                {
                    return Ok(None);
                }
                Ok(Some(Command::AvatarModifier {
                    entity,
                    ability: head.ability,
                    modifier: head.modifier,
                    local: head.local,
                    config: Some(change.config),
                    action: change.action,
                    parent_hash,
                    aura_change: {
                        use astralia_core::domain::{CombatAuraChange, CombatElement};
                        if change.action == 0
                            && change.config == 5
                            && parent_hash
                                == Some(astralia_resource_hash("Avatar_Barbara_WetShiled_Heal"))
                        {
                            Some(CombatAuraChange::Apply(CombatElement::Hydro))
                        } else {
                            aura_change(change.action, change.config, parent_hash)
                        }
                    },
                }))
            }
            13 => {
                wire_budget::validate(&entry.data, 64)?;
                let Ok(added) = AddAbility::decode(entry.data.clone()) else {
                    return Ok(None);
                };
                let Some(ability) = added.ability else {
                    return Ok(None);
                };
                if ability.id == 0 {
                    return Ok(None);
                }
                let Some(name_hash) = ability.name.and_then(name_hash) else {
                    return Ok(None);
                };
                Ok(Some(Command::AvatarAbility {
                    entity,
                    ability: ability.id,
                    name_hash,
                }))
            }
            _ => Ok(None),
        }
    }

    pub fn lower_lunar_team(entry: &Entry) -> Result<Option<Command>, ProtocolError> {
        use crate::core_types::AbilityScalar;
        use astralia_core::domain::LunarTeamCounter;
        if entry.entity != super::LOCAL_TEAM_ENTITY {
            return Ok(None);
        }
        let scalars = match entry.argument {
            7 => {
                wire_budget::validate(&entry.data, 32)?;
                vec![AbilityScalar::decode(entry.data.clone())?]
            }
            27 => {
                wire_budget::validate(&entry.data, 512)?;
                GlobalBatch::decode(entry.data.clone())?.values
            }
            _ => return Ok(None),
        };
        let commands: Vec<_> = scalars
            .into_iter()
            .take(128)
            .filter_map(|scalar| {
                let key_hash = scalar.key.and_then(name_hash)?;
                let (counter, valid) = match key_hash {
                    1031130579 => (
                        LunarTeamCounter::TeamBonusLevel,
                        (0.0..=2.0).contains(&scalar.float_value)
                            && scalar.float_value.fract() == 0.0,
                    ),
                    2248205906 => (
                        LunarTeamCounter::StoredCharges,
                        (0.0..=3.0).contains(&scalar.float_value),
                    ),
                    3619239937 => (
                        LunarTeamCounter::ReactionTriggers,
                        (0.0..=3.0).contains(&scalar.float_value)
                            && scalar.float_value.fract() == 0.0,
                    ),
                    _ => return None,
                };
                valid.then_some(Command::LunarTeamObserved {
                    counter,
                    value: scalar.float_value,
                })
            })
            .collect();
        Ok((!commands.is_empty()).then_some(Command::Batch(commands)))
    }

    pub fn lower_team_corrosion(entry: &Entry) -> Option<Command> {
        if entry.entity != super::LOCAL_TEAM_ENTITY || entry.argument != 1 || entry.data.len() > 256
        {
            return None;
        }
        let head = Head::decode(entry.head.clone()).ok()?;
        let change = ModifierChange::decode(entry.data.clone()).ok()?;
        if head.modifier == 0 {
            return None;
        }
        let source = match change.action {
            0 if change.config == 1
                && change.parent.and_then(name_hash)
                    == Some(astralia_resource_hash("Monster_Hound_Corruption_LoseHP"))
                && change.apply_entity >> 27 == 2 =>
            {
                Some(change.apply_entity & 0x07ff_ffff)
            }
            1 => None,
            _ => return None,
        };
        Some(Command::TeamCorrosion {
            modifier: head.modifier,
            source,
            applied: change.action == 0,
        })
    }
    pub fn lower(entry: &Entry) -> Result<Option<Command>, ProtocolError> {
        lower_with_packet_time(entry, None)
    }

    pub fn lower_with_packet_time(
        entry: &Entry,
        client_packet_sent_ms: Option<u64>,
    ) -> Result<Option<Command>, ProtocolError> {
        if entry.entity & 0x07ff_ffff == 0 {
            return Ok(None);
        }
        let entity = match entry.entity >> 27 {
            2 => entry.entity & 0x07ff_ffff,
            4 | 20 if matches!(entry.argument, 53 | 55) => entry.entity,
            4 | 20 => return lower_gadget(entry, client_packet_sent_ms),
            _ => return Ok(None),
        };
        match entry.argument {
            14 => {
                let head = Head::decode(entry.head.clone())?;
                Ok((head.ability != 0
                    && (head.source_entity == 0 || head.source_entity == entry.entity))
                    .then_some(Command::MonsterAbilityRemoved {
                        entity,
                        ability: head.ability,
                    }))
            }
            105 | 160 => {
                wire_budget::validate(&entry.data, 16)?;
                let head = Head::decode(entry.head.clone())?;
                if (head.ability == 0 && head.modifier == 0)
                    || (head.source_entity != 0 && head.source_entity != entry.entity)
                {
                    return Ok(None);
                }
                let damage_bar = entry.argument == 160;
                let (remaining, maximum, broken) = if damage_bar {
                    let bar = DamageShieldBar::decode(entry.data.clone())?;
                    (bar.shield, bar.maximum, false)
                } else {
                    let bar = ElementShield::decode(entry.data.clone())?;
                    (bar.shield, bar.maximum, bar.broken)
                };
                if remaining
                    .into_iter()
                    .chain(maximum)
                    .any(|v| !v.is_finite() || v < 0.)
                {
                    return Ok(None);
                }
                if !broken
                    && !matches!(remaining, Some(0.))
                    && !(damage_bar && remaining.is_none() && maximum.is_some_and(|v| v > 0.))
                {
                    return Ok(None);
                }
                Ok(Some(Command::MonsterShieldBroken {
                    entity,
                    ability: head.ability,
                    modifier: head.modifier,
                    damage_bar,
                }))
            }
            55 => {
                wire_budget::validate(&entry.data, 16)?;
                let head = Head::decode(entry.head.clone())?;
                if head.ability == 0 || head.local <= 0 {
                    return Ok(None);
                }
                let born = CreateGadget::decode(entry.data.clone())?;
                let (Some(position), Some(rotation)) = (born.position, born.rotation) else {
                    return Err(ProtocolError::InvalidInput);
                };
                if !position.is_valid_position() || !rotation.is_valid_position() {
                    return Err(ProtocolError::InvalidInput);
                }
                Ok(Some(Command::MonsterCreateGadget {
                    entity,
                    event_id: entry.sequence,
                    ability: head.ability,
                    local: head.local as u32,
                    position: astralia_core::Vec3 {
                        x: position.axis_a,
                        y: position.axis_b,
                        z: position.axis_c,
                    },
                    rotation: astralia_core::Vec3 {
                        x: rotation.axis_a,
                        y: rotation.axis_b,
                        z: rotation.axis_c,
                    },
                }))
            }
            27 => lower_global_batch(entry, entity),
            53 => {
                wire_budget::validate(&entry.data, 16)?;
                let head = Head::decode(entry.head.clone())?;
                if head.ability == 0 || head.local <= 0 {
                    return Ok(None);
                }
                let born = Summon::decode(entry.data.clone())?;
                let (Some(position), Some(rotation)) = (born.position, born.rotation) else {
                    return Err(ProtocolError::InvalidInput);
                };
                if !position.is_valid_position() || !rotation.is_valid_position() {
                    return Err(ProtocolError::InvalidInput);
                }
                Ok(Some(Command::MonsterSummon {
                    entity,
                    ability: head.ability,
                    modifier: head.modifier,
                    local: head.local as u32,
                    position: astralia_core::Vec3 {
                        x: position.axis_a,
                        y: position.axis_b,
                        z: position.axis_c,
                    },
                    rotation: astralia_core::Vec3 {
                        x: rotation.axis_a,
                        y: rotation.axis_b,
                        z: rotation.axis_c,
                    },
                }))
            }
            0 | 59 => {
                let head = Head::decode(entry.head.clone())?;
                if head.ability == 0 || head.local <= 0 {
                    return Ok(None);
                }
                Ok(Some(if head.modifier != 0 {
                    Command::MonsterScopedAction {
                        entity,
                        ability: head.ability,
                        modifier: head.modifier,
                        local: head.local as u32,
                    }
                } else {
                    Command::MonsterServerAction {
                        entity,
                        ability: head.ability,
                        local: head.local as u32,
                    }
                }))
            }
            1 => {
                wire_budget::validate(&entry.data, 64)?;
                let head = Head::decode(entry.head.clone())?;
                let change = ModifierChange::decode(entry.data.clone())?;
                let parent_hash = [change.parent, change.parent_override]
                    .into_iter()
                    .flatten()
                    .filter_map(name_hash)
                    .find(|hash| *hash != astralia_resource_hash("Default"));
                let targeting =
                    change.action == 0 && Entry::stellar_target(parent_hash, change.config);
                if !targeting
                    && (head.modifier == 0
                        || !matches!(change.action, 0 | 1)
                        || (change.action == 0 && head.ability == 0))
                {
                    return Ok(None);
                }
                let aura_change = aura_change(change.action, change.config, parent_hash);
                let aura_applier = match aura_change {
                    Some(astralia_core::domain::CombatAuraChange::Apply(_)) => {
                        let applier = change.apply_entity;
                        let instance = applier & 0x07ff_ffff;
                        match (applier >> 27, instance) {
                            (_, 0) => None,
                            (1, id) => Some(astralia_core::domain::CombatSource::Avatar(id)),
                            (2, id) => Some(astralia_core::domain::CombatSource::NativeMonster(id)),
                            (20, _) => {
                                Some(astralia_core::domain::CombatSource::ClientGadget(applier))
                            }
                            _ => None,
                        }
                    }
                    _ => None,
                };
                let modifier = Command::MonsterModifier {
                    entity,
                    ability: head.ability,
                    modifier: head.modifier,
                    config: change.config,
                    action: change.action,
                    parent_hash,
                    client_ability_time: entry.reported_time(),
                    client_packet_sent_ms,
                    aura_change,
                    aura_applier,
                    source_entity: match head.source_entity >> 27 {
                        2 => Some(head.source_entity & 0x07ff_ffff),
                        4 | 20 => Some(head.source_entity),
                        _ if head.source_entity == 0
                            && matches!(change.apply_entity >> 27, 4 | 20)
                            && change.apply_entity & 0x07ff_ffff != 0 =>
                        {
                            Some(change.apply_entity)
                        }
                        _ => None,
                    },
                };
                Ok(Some(
                    if let Some(name_hash) =
                        parent_hash.filter(|_| change.action == 0 && !targeting)
                    {
                        Command::Batch(vec![
                            Command::MonsterAbility {
                                entity,
                                ability: head.ability,
                                name_hash,
                            },
                            modifier,
                        ])
                    } else {
                        modifier
                    },
                ))
            }
            13 => {
                wire_budget::validate(&entry.data, 128)?;
                let payload = AddAbility::decode(entry.data.clone())?;
                Ok(payload.ability.and_then(|ability| {
                    let name_hash = match ability.name?.kind? {
                        crate::core_types::ability_string::Kind::Hash(hash) => hash,
                        crate::core_types::ability_string::Kind::Str(name) => {
                            name.encode_utf16().fold(0u32, |hash, ch| {
                                hash.wrapping_mul(131).wrapping_add(u32::from(ch))
                            })
                        }
                    };
                    (ability.id != 0).then_some(Command::MonsterAbility {
                        entity,
                        ability: ability.id,
                        name_hash,
                    })
                }))
            }
            7 => {
                wire_budget::validate(&entry.data, 32)?;
                let scalar = crate::core_types::AbilityScalar::decode(entry.data.clone())?;
                if !scalar.float_value.is_finite() {
                    return Err(ProtocolError::InvalidInput);
                }
                let key = scalar.key.and_then(|key| key.kind).map(|key| match key {
                    crate::core_types::ability_string::Kind::Hash(hash) => hash,
                    crate::core_types::ability_string::Kind::Str(name) => {
                        name.encode_utf16().fold(0u32, |hash, ch| {
                            hash.wrapping_mul(131).wrapping_add(u32::from(ch))
                        })
                    }
                });
                Ok(key.map(|key| Command::MonsterGlobal {
                    entity,
                    key,
                    value: scalar.float_value,
                }))
            }
            _ => Ok(None),
        }
    }

    fn lower_global_batch(entry: &Entry, entity: u32) -> Result<Option<Command>, ProtocolError> {
        wire_budget::validate(&entry.data, 128)?;
        let batch = GlobalBatch::decode(entry.data.clone())?;
        if batch.values.len() > 64 {
            return Err(ProtocolError::Budget);
        }
        let mut commands = Vec::new();
        for scalar in batch.values {
            if !scalar.float_value.is_finite() {
                return Err(ProtocolError::InvalidInput);
            }
            if let Some(key) = scalar.key.and_then(name_hash) {
                commands.push(Command::MonsterGlobal {
                    entity,
                    key,
                    value: scalar.float_value,
                });
            }
        }
        Ok(Some(Command::Batch(commands)))
    }

    fn lower_gadget(
        entry: &Entry,
        client_packet_sent_ms: Option<u64>,
    ) -> Result<Option<Command>, ProtocolError> {
        let entity = entry.entity;
        let head = Head::decode(entry.head.clone())?;
        match entry.argument {
            7 => {
                wire_budget::validate(&entry.data, 32)?;
                let scalar = crate::core_types::AbilityScalar::decode(entry.data.clone())?;
                if !scalar.float_value.is_finite() {
                    return Err(ProtocolError::InvalidInput);
                }
                Ok(scalar
                    .key
                    .and_then(name_hash)
                    .map(|key| Command::MonsterGlobal {
                        entity,
                        key,
                        value: scalar.float_value,
                    }))
            }
            27 => lower_global_batch(entry, entity),
            13 => {
                wire_budget::validate(&entry.data, 128)?;
                let payload = AddAbility::decode(entry.data.clone())?;
                Ok(payload.ability.and_then(|ability| {
                    Some(Command::LegendGadgetAbility {
                        entity,
                        ability: (ability.id != 0).then_some(ability.id)?,
                        name_hash: name_hash(ability.name?)?,
                    })
                }))
            }
            1 => {
                wire_budget::validate(&entry.data, 64)?;
                let change = ModifierChange::decode(entry.data.clone())?;
                let parent_hash = change
                    .parent
                    .and_then(name_hash)
                    .or_else(|| change.parent_override.and_then(name_hash));
                let registration = (change.action == 0 && head.ability != 0)
                    .then(|| {
                        parent_hash.map(|name_hash| Command::LegendGadgetAbility {
                            entity,
                            ability: head.ability,
                            name_hash,
                        })
                    })
                    .flatten();
                let aura = aura_change(change.action, change.config, parent_hash);
                let tugarin_candidate = entity >> 27 == 20
                    && change.config == 4
                    && matches!(change.action, 0 | 1)
                    && parent_hash.is_none_or(|hash| {
                        hash == astralia_resource_hash("Skillobj_Alyosha_ElementalBurst_Material")
                    });
                let modifier =
                    (head.modifier != 0 && (aura.is_some() || tugarin_candidate)).then(|| {
                        Command::MonsterModifier {
                            entity,
                            ability: head.ability,
                            modifier: head.modifier,
                            config: change.config,
                            action: change.action,
                            parent_hash,
                            client_ability_time: entry.reported_time(),
                            client_packet_sent_ms,
                            aura_change: aura,
                            aura_applier: None,
                            source_entity: None,
                        }
                    });
                Ok(match (registration, modifier) {
                    (Some(registration), Some(modifier)) => {
                        Some(Command::Batch(vec![registration, modifier]))
                    }
                    (registration, modifier) => registration.or(modifier),
                })
            }
            0 | 59 if head.ability != 0 && head.local > 0 => {
                Ok(Some(Command::LegendGadgetAction {
                    entity,
                    ability: head.ability,
                    local: head.local as u32,
                }))
            }
            _ => Ok(None),
        }
    }

    pub const INIT_FINISH_COMBINE: u16 = 26092;

    #[derive(Clone, PartialEq, Message)]
    struct CombinedInit {
        #[prost(bytes = "bytes", repeated, tag = "5")]
        groups: Vec<prost::bytes::Bytes>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct InitGroup {
        #[prost(uint32, tag = "10")]
        entity: u32,
        #[prost(bytes = "bytes", repeated, tag = "7")]
        invokes: Vec<prost::bytes::Bytes>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct SingleInit {
        #[prost(uint32, tag = "10")]
        entity: u32,
        #[prost(bytes = "bytes", repeated, tag = "15")]
        invokes: Vec<prost::bytes::Bytes>,
    }

    pub(crate) fn expand_init_finish(
        frame: crate::frame::Frame,
        budget: &mut usize,
        out: &mut Vec<crate::frame::Frame>,
    ) -> Result<(), ProtocolError> {
        crate::wire_budget::validate(&frame.body, 256)?;
        let batch = CombinedInit::decode(frame.body)?;
        *budget = budget
            .checked_sub(batch.groups.len())
            .ok_or(ProtocolError::Budget)?;
        for bytes in batch.groups {
            crate::wire_budget::validate(&bytes, 256)?;
            let group = InitGroup::decode(bytes)?;
            let single = SingleInit {
                entity: group.entity,
                invokes: group.invokes,
            };
            out.push(crate::frame::Frame {
                cmd_id: INIT_FINISH,
                header: frame.header.clone(),
                body: single.encode_to_vec().into(),
            });
        }
        Ok(())
    }
}

pub mod party {
    use prost::Message;
    pub const SETUP_REQ: u16 = 29270;
    pub const SETUP_RSP: u16 = 22566;
    pub const FIGHT_PROPERTIES: u16 = 20782;

    #[derive(Clone, PartialEq, Message)]
    pub struct SetupRequest {
        #[prost(uint64, repeated, tag = "3")]
        pub members: Vec<u64>,
        #[prost(uint32, tag = "4")]
        pub team: u32,
        #[prost(uint64, tag = "7")]
        pub selected: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SetupResponse {
        #[prost(uint64, repeated, tag = "2")]
        pub members: Vec<u64>,
        #[prost(uint32, tag = "3")]
        pub team: u32,
        #[prost(uint64, tag = "13")]
        pub selected: u64,
        #[prost(int32, optional, tag = "15")]
        pub retcode: Option<i32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FightProperties {
        #[prost(map = "uint32, float", tag = "8")]
        pub properties: std::collections::HashMap<u32, f32>,
        #[prost(uint32, tag = "15")]
        pub entity: u32,
    }

    pub fn avatar_id_from_guid(guid: u64, uid: u32, initial: u32) -> Option<u32> {
        if guid >> 32 != u64::from(uid) {
            return None;
        }
        match guid as u32 {
            1 => Some(initial),
            low if low != 0 && low % 2 == 0 && low / 2 != initial => Some(low / 2),
            _ => None,
        }
    }

    pub fn avatar_guid(avatar: u32, uid: u32, initial: u32) -> u64 {
        (u64::from(uid) << 32)
            | if avatar == initial {
                1
            } else {
                u64::from(avatar) * 2
            }
    }

    pub fn setup(
        request: SetupRequest,
        uid: u32,
        initial: u32,
    ) -> Result<astralia_core::domain::Command, crate::ProtocolError> {
        if request.members.is_empty() || request.members.len() > 4 {
            return Err(crate::ProtocolError::InvalidInput);
        }
        let id = |guid| {
            avatar_id_from_guid(guid, uid, initial).ok_or(crate::ProtocolError::InvalidInput)
        };
        let mut members = [0; 4];
        for (slot, guid) in request.members.into_iter().enumerate() {
            members[slot] = id(guid)?;
        }
        Ok(astralia_core::domain::Command::EditSavedTeam {
            owner: uid,
            team: request.team,
            members,
            selected: if request.selected == 0 {
                0
            } else {
                id(request.selected)?
            },
        })
    }
}

pub mod scene_context {
    use super::scene_players;
    use prost::Message;
    use std::collections::HashMap;

    pub const SERVER_TIME: u16 = 27529;
    pub const WORLD_DATA: u16 = 6779;
    pub const WORLD_PLAYERS: u16 = 23993;
    pub const WORLD_OWNER_UID: u16 = 26170;
    pub const SCENE_TIME: u16 = 23022;
    pub const CHANGE_GAME_TIME_REQ: u16 = 25531;
    pub const CHANGE_GAME_TIME_RSP: u16 = 25738;
    pub const CLIENT_SET_GAME_TIME_REQ: u16 = 25750;
    pub const CLIENT_SET_GAME_TIME_RSP: u16 = 22067;

    #[derive(Clone, PartialEq, Message)]
    pub struct ClientSetGameTimeRequest {
        #[prost(bool, tag = "6")]
        pub force_set: bool,
        #[prost(uint32, tag = "8")]
        pub client_game_time: u32,
        #[prost(uint32, tag = "10")]
        pub game_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ClientSetGameTimeResponse {
        #[prost(uint32, repeated, tag = "1")]
        pub locked_quests: Vec<u32>,
        #[prost(uint32, tag = "12")]
        pub game_time: u32,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub client_game_time: u32,
    }

    pub fn client_game_minute(game_time: u32) -> u32 {
        game_time % 1440
    }

    pub fn saved_game_minute(game_time: u32) -> u32 {
        if game_time < 1440 {
            game_time
        } else {
            (game_time % 86_400) / 60
        }
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ChangeGameTimeRequest {
        #[prost(uint32, tag = "2")]
        pub game_time: u32,
        #[prost(bool, tag = "9")]
        pub is_force_set: bool,
        #[prost(uint32, tag = "15")]
        pub extra_days: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ChangeGameTimeResponse {
        #[prost(uint32, tag = "9")]
        pub current_game_time: u32,
        #[prost(uint32, tag = "8")]
        pub extra_days: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ServerTime {
        #[prost(uint64, tag = "11")]
        pub milliseconds: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WorldData {
        #[prost(map = "uint32, message", tag = "7")]
        pub properties: HashMap<u32, WorldProperty>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WorldProperty {
        #[prost(uint32, tag = "1")]
        pub kind: u32,
        #[prost(int64, optional, tag = "2")]
        pub integer: Option<i64>,
        #[prost(int64, tag = "4")]
        pub value: i64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WorldOwnerUidNotify {
        #[prost(uint32, tag = "3")]
        pub owner_uid: u32,
        #[prost(uint32, tag = "15")]
        pub world_type: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WorldPlayers {
        #[prost(message, repeated, tag = "5")]
        pub players: Vec<crate::core_types::OnlinePlayer>,
        #[prost(uint32, repeated, tag = "11")]
        pub uids: Vec<u32>,
        #[prost(message, repeated, tag = "12")]
        pub beyond_player_info_list: Vec<super::beyond_hall::BeyondPlayerInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SceneTime {
        #[prost(bool, tag = "5")]
        pub paused: bool,
        #[prost(uint32, tag = "11")]
        pub scene: u32,
        #[prost(uint64, tag = "13")]
        pub elapsed_ms: u64,
    }

    pub fn world_data(world_level: u32) -> WorldData {
        use crate::values as v;
        WorldData {
            properties: [
                (v::WORLD_PROP_LEVEL, i64::from(world_level)),
                (v::WORLD_PROP_MULTIPLAYER, 0),
            ]
            .into_iter()
            .map(|(kind, value)| {
                (
                    kind,
                    WorldProperty {
                        kind,
                        integer: Some(value),
                        value,
                    },
                )
            })
            .collect(),
        }
    }

    pub fn world_players(uid: u32, scene: u32) -> WorldPlayers {
        WorldPlayers {
            players: scene_players(uid, scene)
                .players
                .into_iter()
                .filter_map(|player| player.online)
                .collect(),
            uids: vec![uid],
            beyond_player_info_list: Vec::new(),
        }
    }
}

pub mod union {
    use prost::Message;

    use crate::{ProtocolError, frame::Frame, wire_budget};

    pub const NOTIFY: u16 = 23914;

    #[derive(Clone, PartialEq, Message)]
    struct Union {
        #[prost(message, repeated, tag = "11")]
        entries: Vec<Entry>,
    }

    #[derive(Clone, PartialEq, Message)]
    struct Entry {
        #[prost(bytes = "bytes", tag = "5")]
        body: prost::bytes::Bytes,
        #[prost(uint32, tag = "15")]
        command: u32,
    }

    pub fn expand(frames: impl Iterator<Item = Frame>) -> Result<Vec<Frame>, ProtocolError> {
        let mut output = Vec::new();
        let mut budget = 256;
        for frame in frames {
            expand_one(frame, 0, &mut budget, &mut output)?;
        }
        Ok(output)
    }

    fn expand_one(
        frame: Frame,
        depth: usize,
        budget: &mut usize,
        output: &mut Vec<Frame>,
    ) -> Result<(), ProtocolError> {
        *budget = budget.checked_sub(1).ok_or(ProtocolError::Budget)?;
        if frame.cmd_id != NOTIFY {
            output.push(frame);
            return Ok(());
        }
        if depth >= 4 {
            return Err(ProtocolError::Budget);
        }
        wire_budget::validate(&frame.body, 256)?;
        let union = Union::decode(frame.body)?;
        for entry in union.entries {
            let command = u16::try_from(entry.command).map_err(|_| ProtocolError::InvalidInput)?;
            if command == 0 {
                return Err(ProtocolError::InvalidInput);
            }
            expand_one(
                Frame {
                    cmd_id: command,
                    header: frame.header.clone(),
                    body: entry.body,
                },
                depth + 1,
                budget,
                output,
            )?;
        }
        Ok(())
    }
}

pub mod world {
    use std::{collections::BTreeMap, sync::LazyLock};

    use prost::Message;

    use super::{
        AbilityProbe, AuthorityProbe, EmptyMessage, EntityAppearProbe, EntityPropertyProbe,
        FightPropertyProbe, IntMotionProbe, IntVectorProbe, MotionProbe, SceneAi, SceneEntityProbe,
        SceneVector, avatar_level, entity_id,
    };

    pub const QUERY_PATH_REQ: u16 = 2370;
    pub const QUERY_PATH_RSP: u16 = 2301;

    #[derive(Clone, PartialEq, Message)]
    pub struct QueryPathReq {
        #[prost(int32, tag = "15")]
        pub query_id: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QueryPathRsp {
        #[prost(int32, tag = "5")]
        pub query_status: i32,
        #[prost(int32, tag = "13")]
        pub query_id: i32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SceneNpc {
        #[prost(uint32, tag = "1")]
        pub id: u32,
        #[prost(uint32, tag = "2")]
        pub room: u32,
        #[prost(uint32, tag = "3")]
        pub parent_quest: u32,
    }

    pub fn npc(instance: u32, id: u32, position: astralia_core::Vec3) -> EntityAppearProbe {
        let entity = entity_id(3, instance);
        let position = SceneVector {
            axis_a: position.x,
            axis_b: position.y,
            axis_c: position.z,
        };
        EntityAppearProbe {
            vision: 12,
            param: 0,
            entities: vec![SceneEntityProbe {
                entity_type: 3,
                entity_id: entity,
                life_state: 1,
                motion: Some(MotionProbe::at(position.clone())),
                int_motion: Some(IntMotionProbe {
                    entity_id: entity,
                    position: Some(IntVectorProbe {
                        x: (position.axis_a * 1000.) as i32,
                        y: (position.axis_b * 1000.) as i32,
                        z: (position.axis_c * 1000.) as i32,
                    }),
                    rotation: Some(IntVectorProbe::default()),
                    state: 2,
                }),
                npc: Some(SceneNpc {
                    id,
                    ..Default::default()
                }),
                client_data: Some(EmptyMessage {}),
                animator: vec![EmptyMessage {}],
                authority: Some(AuthorityProbe {
                    abilities: Some(AbilityProbe {
                        initialized: false,
                        ..Default::default()
                    }),
                    renderer: Some(EmptyMessage {}),
                    ai: Some(SceneAi {
                        enabled: true,
                        ..Default::default()
                    }),
                    born_position: Some(position),
                    born_rot: None,
                }),
                ..Default::default()
            }],
        }
    }

    static MONSTER_COMBAT: LazyLock<BTreeMap<u32, Vec<(u32, f32)>>> = LazyLock::new(|| {
        super::profile_resources::loaded()
            .and_then(|res| {
                let m = res.monsters.as_ref()?;
                Some(
                    m.combat
                        .iter()
                        .map(|(id, vals)| {
                            (
                                *id,
                                vals.iter()
                                    .copied()
                                    .filter(|(_, v)| v.is_finite())
                                    .collect(),
                            )
                        })
                        .collect(),
                )
            })
            .unwrap_or_default()
    });

    static MONSTER_DISPLAYS: LazyLock<BTreeMap<u32, (u32, Vec<u32>)>> = LazyLock::new(|| {
        super::profile_resources::loaded()
            .and_then(|res| {
                let m = res.monsters.as_ref()?;
                Some(
                    m.display
                        .iter()
                        .map(|(id, title, names)| (*id, (*title, names.clone())))
                        .collect(),
                )
            })
            .unwrap_or_default()
    });

    pub fn scene_known(scene: u32) -> bool {
        super::profile_resources::loaded().is_some_and(|res| {
            res.world_map
                .as_ref()
                .is_some_and(|map| map.all_scenes.contains(&scene))
                || res
                    .beyond_hall
                    .as_ref()
                    .is_some_and(|bh| bh.is_hall_scene(scene))
        })
    }

    #[derive(Clone)]
    pub struct Arrival {
        pub scene: u32,
        pub motion: MotionProbe,
    }

    struct MonsterDefinition {
        stats: [f32; 3],
        elite: bool,
        affixes: Vec<u32>,
    }

    static MONSTER_DEFINITIONS: LazyLock<BTreeMap<u32, MonsterDefinition>> = LazyLock::new(|| {
        super::profile_resources::loaded()
            .and_then(|res| {
                let m = res.monsters.as_ref()?;
                Some(
                    m.definitions
                        .iter()
                        .map(|(id, hp, atk, def, elite, affixes)| {
                            (
                                *id,
                                MonsterDefinition {
                                    stats: [*hp, *atk, *def],
                                    elite: *elite,
                                    affixes: affixes.clone(),
                                },
                            )
                        })
                        .collect(),
                )
            })
            .unwrap_or_default()
    });

    pub fn arrival(scene: u32, point: u32) -> Option<Arrival> {
        if let Some(res) = super::profile_resources::loaded() {
            if point == 0
                && let Some(home) = res
                    .world_map
                    .as_ref()
                    .and_then(|map| map.home_maps.get(&scene))
            {
                let mut motion = MotionProbe::at(super::maps::home_vector(home.born_pos));
                motion.rotation = Some(super::maps::home_vector(home.born_rot));
                return Some(Arrival { scene, motion });
            }
            if let Some(&(target_scene, [x, y, z, rot_y])) =
                res.scene_jump_index.get(&(scene, point))
            {
                let mut motion = MotionProbe::at(SceneVector {
                    axis_a: x,
                    axis_b: y,
                    axis_c: z,
                });
                motion.rotation = Some(SceneVector {
                    axis_a: 0.0,
                    axis_b: rot_y,
                    axis_c: 0.0,
                });
                return Some(Arrival {
                    scene: target_scene,
                    motion,
                });
            }
            if let Some(&[x, y, z]) = res.warp_index.get(&(scene, point)) {
                let mut motion = MotionProbe::at(SceneVector {
                    axis_a: x,
                    axis_b: y,
                    axis_c: z,
                });
                let [rx, ry, rz] = res
                    .warp_rotation_index
                    .get(&(scene, point))
                    .copied()
                    .unwrap_or([0.0; 3]);
                motion.rotation = Some(SceneVector {
                    axis_a: rx,
                    axis_b: ry,
                    axis_c: rz,
                });
                return Some(Arrival { scene, motion });
            }
            if point == 0 {
                if let Some((pos, rot)) = res
                    .beyond_hall
                    .as_ref()
                    .and_then(|bh| bh.spawn_for_scene(scene))
                {
                    let mut motion = MotionProbe::at(SceneVector {
                        axis_a: pos[0],
                        axis_b: pos[1],
                        axis_c: pos[2],
                    });
                    motion.rotation = Some(SceneVector {
                        axis_a: rot[0],
                        axis_b: rot[1],
                        axis_c: rot[2],
                    });
                    return Some(Arrival { scene, motion });
                }
                if let Some(&[x, y, z]) = res.scene_default_warp.get(&scene) {
                    let mut motion = MotionProbe::at(SceneVector {
                        axis_a: x,
                        axis_b: y,
                        axis_c: z,
                    });
                    motion.rotation = Some(SceneVector::default());
                    return Some(Arrival { scene, motion });
                }
            }
        }
        None
    }

    pub fn point_destination(
        scene: u32,
        point: u32,
    ) -> Option<astralia_core::domain::TransferPoint> {
        let arrival = arrival(scene, point)?;
        let xyz = |v: SceneVector| astralia_core::Vec3 {
            x: v.axis_a,
            y: v.axis_b,
            z: v.axis_c,
        };
        Some(astralia_core::domain::TransferPoint {
            scene: arrival.scene,
            point,
            position: xyz(arrival.motion.position?),
            rotation: xyz(arrival.motion.rotation?),
        })
    }

    pub const TELEPORT_REQ: u16 = 24590;
    pub const TELEPORT_RSP: u16 = 27642;
    pub const PERSONAL_SCENE_JUMP_REQ: u16 = 3023;
    pub const PERSONAL_SCENE_JUMP_RSP: u16 = 9256;
    pub const ENTER_DUNGEON_REQ: u16 = 9053;
    pub const ENTER_DUNGEON_RSP: u16 = 6295;
    pub const QUIT_DUNGEON_REQ: u16 = 20187;
    pub const QUIT_DUNGEON_RSP: u16 = 9622;
    pub const QUEST_TRANSMIT_REQ: u16 = 20414;
    pub const QUEST_TRANSMIT_RSP: u16 = 5895;
    pub const ACT7_DUNGEON: u32 = 1367;
    pub const ACT7_DUNGEON_ENTRANCE: u32 = 2282;
    pub const ACT7_DUNGEON_SCENE: u32 = 20400;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct QuestDungeon {
        pub id: u32,
        pub scene: u32,
        pub entrances: &'static [(u32, u32)],
    }

    pub fn quest_dungeon(sub: u32) -> Option<QuestDungeon> {
        let (id, scene, entrances): (u32, u32, &[(u32, u32)]) = match sub {
            703335 | 703337 | 703339 => (1367, 20400, &[(3, 2282)]),
            703342 => (1366, 20399, &[(3, 2283), (20400, 2)]),
            703344 => (1361, 20394, &[(3, 2284), (20399, 1)]),
            703345 | 703347 => (1361, 20394, &[(3, 2284)]),
            703352 => (1368, 20401, &[(3, 2285), (20394, 1)]),
            703354 => (1369, 20402, &[(3, 2286), (20401, 1)]),
            703355 => (1369, 20402, &[(3, 2286)]),
            703424 | 703514 => (1363, 20396, &[(3, 2306)]),
            703520 => (1363, 20396, &[(3, 2309), (20404, 2309)]),
            703421 => (1362, 20395, &[(1162, 8)]),
            703422 => (1362, 20395, &[(1162, 10)]),
            703423 => (1371, 20404, &[(20395, 1), (3, 2312)]),
            703640 => (1365, 20398, &[(3, 2355)]),
            id if id == super::quests::metatron_entrance_quest() => {
                let arena = &astralia_core::profile::current().arena;
                (
                    arena.dungeon,
                    arena.scene,
                    std::slice::from_ref(&arena.entrance),
                )
            }
            703718 => (1357, 20390, &[(3, 2357)]),
            703716 => (1364, 20397, &[(3, 2369)]),
            _ => return None,
        };
        Some(QuestDungeon {
            id,
            scene,
            entrances,
        })
    }

    pub fn quest_entrance_gadget(scene: u32, point: u32) -> Option<SceneEntityProbe> {
        let (id, x, y, z) = match (scene, point) {
            (3, 2282..=2286) => (70010001, 8950.262, 203.369, 3214.034),
            (3, 2306) => (71700754, 9966.692, 418.286, 6753.372),
            (3, 2309) => (70010002, 9956.135, 419.6094, 6708.971),
            (20404, 2309) => (70010002, 9210.423, 737.0872, 2054.547),
            (3, 2312) => (71700754, 9499.978, 380.304, 6738.412),
            (3, 2355) => (71700754, 8882.577, 210.875, 3168.152),
            (3, 2357 | 2369) => (71700754, 9757.631, 450.415, 6487.828),
            (1162, 8) => (71700754, -0.149, -1.898, 138.760),
            (1162, 10) => (71700754, -0.242, -1.898, 138.845),
            pair if pair == astralia_core::profile::current().arena.entrance => {
                let (id, [x, y, z]) = astralia_core::profile::current().arena.gate;
                (id, x, y, z)
            }
            (20394, 1) => (70010001, 7684.725, 221.467, 7737.737),
            (20395, 1) => (70010001, 9500.863, 380.304, 6737.598),
            (20399, 1) => (70010001, 9245.399, 343.322, 5557.354),
            (20400, 2) => (70010001, 8915.600, 202.075, 3608.855),
            (20401, 1) => (70010001, 9255.257, 412.438, 2435.742),
            _ => return None,
        };
        let position = SceneVector {
            axis_a: x,
            axis_b: y,
            axis_c: z,
        };
        Some(SceneEntityProbe {
            entity_type: 4,
            entity_id: entity_id(4, 0x1c0000 + point),
            life_state: 1,
            motion: Some(MotionProbe::at(position.clone())),
            gadget: Some(SceneGadget {
                id,
                config: point,
                authority_peer: 1,
                interactive: true,
                ..Default::default()
            }),
            animator: vec![EmptyMessage {}],
            client_data: Some(EmptyMessage {}),
            authority: Some(AuthorityProbe {
                renderer: Some(EmptyMessage {}),
                born_position: Some(position),
                ..Default::default()
            }),
            ..Default::default()
        })
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EnterDungeonRequest {
        #[prost(message, optional, tag = "12")]
        pub enter_pos_info: Option<DungeonEnterPosInfo>,
        #[prost(uint32, tag = "3")]
        pub dungeon: u32,
        #[prost(uint32, tag = "10")]
        pub point: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonEnterPosInfo {
        #[prost(uint32, tag = "2")]
        pub quest_id: u32,
        #[prost(uint32, tag = "12")]
        pub point_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EnterDungeonResponse {
        #[prost(uint32, tag = "5")]
        pub dungeon: u32,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub point: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QuitDungeonRequest {
        #[prost(uint32, tag = "13")]
        pub point: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QuitDungeonResponse {
        #[prost(uint32, tag = "4")]
        pub point: u32,
        #[prost(int32, tag = "1")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QuestTransmitRequest {
        #[prost(uint32, tag = "5")]
        pub template_loading_id: u32,
        #[prost(bool, tag = "13")]
        pub quest_transmit_flag: bool,
        #[prost(uint32, tag = "12")]
        pub point: u32,
        #[prost(uint32, tag = "15")]
        pub quest: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QuestTransmitResponse {
        #[prost(uint32, tag = "10")]
        pub point: u32,
        #[prost(uint32, tag = "13")]
        pub quest: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const NPC_TALK_REQ: u16 = 5750;
    pub const NPC_TALK_RSP: u16 = 29824;
    pub const SEEN_MONSTER_REQ: u16 = 23742;
    pub const SEEN_MONSTER_RSP: u16 = 649;
    #[derive(Clone, PartialEq, Message)]
    pub struct SeenMonster {
        #[prost(uint32, tag = "14")]
        pub entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct NpcTalkRequest {
        #[prost(uint32, tag = "5")]
        pub talk_id: u32,
        #[prost(uint32, tag = "14")]
        pub entity_id: u32,
        #[prost(uint32, tag = "15")]
        pub npc_entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct NpcTalkResponse {
        #[prost(uint32, tag = "1")]
        pub entity_id: u32,
        #[prost(uint32, tag = "2")]
        pub cur_talk_id: u32,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub npc_entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TeleportRequest {
        #[prost(uint32, tag = "6")]
        pub point: u32,
        #[prost(uint32, tag = "15")]
        pub scene: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TeleportResponse {
        #[prost(uint32, tag = "10")]
        pub point: u32,
        #[prost(uint32, tag = "13")]
        pub scene: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PersonalSceneJumpRequest {
        #[prost(uint32, tag = "7")]
        pub point: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PersonalSceneJumpResponse {
        #[prost(message, optional, tag = "3")]
        pub destination: Option<SceneVector>,
        #[prost(uint32, tag = "5")]
        pub scene: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub fn personal_scene_jump_destination(scene: u32, point: u32) -> Option<Arrival> {
        if point == 0 {
            return None;
        }
        if let Some(res) = super::profile_resources::loaded()
            && let Some(&(target_scene, [x, y, z, rot_y])) =
                res.scene_jump_index.get(&(scene, point))
            && target_scene != 0
            && target_scene != scene
        {
            let mut motion = MotionProbe::at(SceneVector {
                axis_a: x,
                axis_b: y,
                axis_c: z,
            });
            motion.rotation = Some(SceneVector {
                axis_a: 0.0,
                axis_b: rot_y,
                axis_c: 0.0,
            });
            return Some(Arrival {
                scene: target_scene,
                motion,
            });
        }
        arrival(scene, point).filter(|target| target.scene != scene)
    }

    pub fn dungeon_destination(dungeon_id: u32) -> Option<Arrival> {
        let res = super::profile_resources::loaded()?;
        let &(target_scene, [x, y, z, rot_y]) = res.dungeon_entry_index.get(&dungeon_id)?;
        if target_scene == 0 {
            return None;
        }
        let mut motion = MotionProbe::at(SceneVector {
            axis_a: x,
            axis_b: y,
            axis_c: z,
        });
        motion.rotation = Some(SceneVector {
            axis_a: 0.0,
            axis_b: rot_y,
            axis_c: 0.0,
        });
        Some(Arrival {
            scene: target_scene,
            motion,
        })
    }

    pub fn warp_destination(scene: u32) -> Option<astralia_core::domain::TransferPoint> {
        if !scene_known(scene) {
            return None;
        }
        let arrival = arrival(scene, 0).unwrap_or_else(|| Arrival {
            scene,
            motion: MotionProbe::at(SceneVector::default()),
        });
        let xyz = |v: SceneVector| astralia_core::Vec3 {
            x: v.axis_a,
            y: v.axis_b,
            z: v.axis_c,
        };
        Some(astralia_core::domain::TransferPoint {
            scene: arrival.scene,
            point: 0,
            position: xyz(arrival.motion.position?),
            rotation: xyz(arrival.motion.rotation?),
        })
    }

    pub fn monster_rows() -> impl Iterator<Item = (u32, [f32; 3], bool, &'static [u32])> {
        MONSTER_DEFINITIONS.iter().map(|(&id, definition)| {
            (
                id,
                definition.stats,
                definition.elite,
                definition.affixes.as_slice(),
            )
        })
    }

    pub fn has_monster_appearance(id: u32) -> bool {
        MONSTER_DEFINITIONS.contains_key(&id)
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SceneMonster {
        #[prost(uint32, tag = "1")]
        pub id: u32,
        #[prost(uint32, tag = "2")]
        pub group_id: u32,
        #[prost(uint32, tag = "3")]
        pub config_id: u32,
        #[prost(message, repeated, tag = "4")]
        pub weapons: Vec<super::SceneWeaponProbe>,
        #[prost(uint32, tag = "5")]
        pub authority_peer: u32,
        #[prost(uint32, repeated, tag = "6")]
        pub affixes: Vec<u32>,
        #[prost(bool, tag = "7")]
        pub elite: bool,
        #[prost(uint32, tag = "8")]
        pub owner_entity: u32,
        #[prost(uint32, tag = "11")]
        pub pose_id: u32,
        #[prost(int32, tag = "12")]
        pub born_type: i32,
        #[prost(uint32, tag = "13")]
        pub block_id: u32,
        #[prost(uint32, tag = "15")]
        pub title_id: u32,
        #[prost(uint32, tag = "16")]
        pub special_name_id: u32,
        #[prost(uint32, tag = "17")]
        pub attack_target_id: u32,
        #[prost(uint32, tag = "19")]
        pub ai_config_id: u32,
        #[prost(uint32, tag = "20")]
        pub level_route_id: u32,
        #[prost(uint32, tag = "21")]
        pub init_pose_id: u32,
    }

    pub const SET_ATTACK_TARGET_NOTIFY: u16 = 22159;

    #[derive(Clone, PartialEq, Message)]
    pub struct AttackTarget {
        #[prost(uint32, tag = "14")]
        pub target_entity: u32,
        #[prost(uint32, tag = "15")]
        pub entity: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetAttackTargetNotify {
        #[prost(message, optional, tag = "14")]
        pub target: Option<AttackTarget>,
        #[prost(int32, tag = "6")]
        pub forward: i32,
    }

    pub fn metatron_quest_appearance(
        entity: &mut SceneEntityProbe,
        avatar_entity: u32,
    ) -> Option<SetAttackTargetNotify> {
        let monster = entity.monster.as_mut()?;
        if !matches!(monster.id, 29170101 | 29170102 | 29170103) || avatar_entity >> 27 != 1 {
            return None;
        }
        let layout = crate::resource::legend_actions::catalog()
            .boss_billboards
            .get(&super::quests::metatron_arena());
        let placement = layout.and_then(|row| {
            if row["billboardHpBarStyle"] != "Boss" || row["billboardHasUIBar"] != true {
                return None;
            }
            Some((
                u32::try_from(row["groupId"].as_u64()?).ok()?,
                u32::try_from(row["mapInstId"].as_u64()?).ok()?,
            ))
        });
        (monster.group_id, monster.config_id) = placement.unwrap_or((220384001, 1001));
        if let Some(ai) = entity
            .authority
            .as_mut()
            .and_then(|authority| authority.ai.as_mut())
        {
            ai.enabled = true;
            ai.threat.insert(avatar_entity, 1000);
        }
        let phase3 = matches!(monster.id, 29170102 | 29170103);
        let yaw = if phase3 { 180.0 } else { 90.0 };
        if let Some(motion) = entity.motion.as_mut() {
            motion.rotation = Some(SceneVector {
                axis_a: 0.0,
                axis_b: yaw,
                axis_c: 0.0,
            });
        }
        if let Some(motion) = entity.int_motion.as_mut() {
            motion.rotation = Some(IntVectorProbe {
                x: 0,
                y: if phase3 { 180_000 } else { 90_000 },
                z: 0,
            });
        }
        if let Some(authority) = entity.authority.as_mut() {
            authority.born_rot = Some(SceneVector {
                axis_a: 0.0,
                axis_b: yaw,
                axis_c: 0.0,
            });
        }
        Some(SetAttackTargetNotify {
            target: Some(AttackTarget {
                target_entity: avatar_entity,
                entity: entity.entity_id,
            }),
            forward: 1,
        })
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AbilityGadget {
        #[prost(uint32, tag = "1")]
        pub camp_id: u32,
        #[prost(uint32, tag = "2")]
        pub camp_target_type: u32,
        #[prost(uint32, tag = "3")]
        pub target_entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WorktopInfo {
        #[prost(uint32, repeated, tag = "1")]
        pub option_list: Vec<u32>,
        #[prost(bool, tag = "2")]
        pub is_guest_can_operate: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct OfferingInfo {
        #[prost(uint32, tag = "1")]
        pub offering_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FishPoolInfo {
        #[prost(uint32, tag = "1")]
        pub pool_id: u32,
        #[prost(uint32, repeated, tag = "2")]
        pub fish_area_list: Vec<u32>,
        #[prost(uint32, tag = "3")]
        pub today_fish_num: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlatformInfo {
        #[prost(uint32, tag = "1")]
        pub route_id: u32,
        #[prost(int32, tag = "2")]
        pub start_index: i32,
        #[prost(uint32, tag = "3")]
        pub start_route_time: u32,
        #[prost(uint32, tag = "4")]
        pub start_scene_time: u32,
        #[prost(message, optional, tag = "7")]
        pub start_pos: Option<SceneVector>,
        #[prost(bool, tag = "8")]
        pub is_started: bool,
        #[prost(bool, tag = "14")]
        pub is_active: bool,
        #[prost(uint32, tag = "16")]
        pub point_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SceneGadget {
        #[prost(uint32, tag = "1")]
        pub id: u32,
        #[prost(uint32, tag = "2")]
        group: u32,
        #[prost(uint32, tag = "3")]
        config: u32,
        #[prost(uint32, tag = "4")]
        owner_entity: u32,
        #[prost(uint32, tag = "5")]
        born_type: u32,
        #[prost(uint32, tag = "6")]
        pub state: u32,
        #[prost(uint32, tag = "9")]
        authority_peer: u32,
        #[prost(bool, tag = "10")]
        pub interactive: bool,
        #[prost(message, optional, tag = "13")]
        gather: Option<GatherGadget>,
        #[prost(message, optional, tag = "14")]
        pub worktop: Option<WorktopInfo>,
        #[prost(message, optional, tag = "18")]
        pub ability_gadget: Option<AbilityGadget>,
        #[prost(message, optional, tag = "19")]
        statue: Option<StatueState>,
        #[prost(message, optional, tag = "20")]
        pub boss_chest: Option<BossChestInfo>,
        #[prost(message, optional, tag = "23")]
        pub platform: Option<PlatformInfo>,
        #[prost(message, optional, tag = "27")]
        pub curve_info: Option<super::extended_features::SnezhnayaTrainCurveInfo>,
        #[prost(message, optional, tag = "41")]
        pub blossom_chest: Option<BlossomChestInfo>,
        #[prost(message, optional, tag = "44")]
        pub offering_info: Option<OfferingInfo>,
        #[prost(message, optional, tag = "59")]
        pub fish_pool_info: Option<FishPoolInfo>,
        #[prost(message, optional, tag = "67")]
        trifle: Option<TrifleGadget>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BossChestInfo {
        #[prost(uint32, tag = "1")]
        pub monster_config_id: u32,
        #[prost(uint32, tag = "2")]
        pub resin: u32,
        #[prost(uint32, repeated, tag = "3")]
        pub remain_uid_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "4")]
        pub qualify_uid_list: Vec<u32>,
        #[prost(fixed32, tag = "6")]
        pub dead_time: u32,
        #[prost(bool, tag = "7")]
        pub boss_chest_flag: bool,
    }

    pub const GADGET_AUTO_PICK_DROP_INFO_NOTIFY: u16 = 1739;
    pub const BOSS_CHEST_ACTIVATE_NOTIFY: u16 = 29734;

    #[derive(Clone, PartialEq, Message)]
    pub struct GadgetAutoPickDropInfoNotify {
        #[prost(message, repeated, tag = "1")]
        pub item_list: Vec<super::StoreItem>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BossChestActivateNotify {
        #[prost(uint32, repeated, tag = "4")]
        pub qualify_uid_list: Vec<u32>,
        #[prost(uint32, tag = "15")]
        pub entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BlossomChestInfo {
        #[prost(uint32, tag = "1")]
        pub resin: u32,
        #[prost(uint32, repeated, tag = "2")]
        pub qualify_uid_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "3")]
        pub remain_uid_list: Vec<u32>,
        #[prost(uint32, tag = "5")]
        pub blossom_refresh_type: u32,
        #[prost(uint32, tag = "6")]
        pub refresh_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    struct GatherGadget {
        #[prost(uint32, tag = "1")]
        item_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    struct TrifleGadget {
        #[prost(message, optional, tag = "1")]
        item: Option<super::StoreItem>,
    }

    pub const PARTICLE_PICK_REQ: u16 = 21741;
    pub const PARTICLE_PICK_RSP: u16 = 6217;

    #[derive(Clone, PartialEq, Message)]
    pub struct ParticlePickRequest {
        #[prost(uint32, tag = "1")]
        pub operation: u32,
        #[prost(uint32, tag = "2")]
        pub entity: u32,
        #[prost(uint32, tag = "5")]
        pub gadget: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ParticlePickResponse {
        #[prost(uint32, tag = "1")]
        pub gadget: u32,
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "9")]
        pub interaction: u32,
        #[prost(uint32, tag = "11")]
        pub operation: u32,
        #[prost(uint32, tag = "14")]
        pub entity: u32,
    }

    pub fn widget_gadget_entity(
        entity: u32,
        gadget_id: u32,
        owner_entity: u32,
        position: SceneVector,
        rotation: SceneVector,
    ) -> SceneEntityProbe {
        scene_gadget_entity(
            entity,
            gadget_id,
            0,
            0,
            owner_entity,
            1,
            0,
            0,
            position,
            rotation,
        )
    }

    pub fn statue_gadget_entity(
        entity: u32,
        point_id: u32,
        gadget_id: u32,
        active_state: u32,
        uid: u32,
        position: SceneVector,
        rotation: SceneVector,
    ) -> SceneEntityProbe {
        let mut motion = MotionProbe::at(position.clone());
        motion.rotation = Some(rotation.clone());
        SceneEntityProbe {
            entity_type: 4,
            entity_id: entity,
            life_state: 1,
            motion: Some(motion),
            int_motion: None,
            gadget: Some(SceneGadget {
                id: gadget_id,
                group: 0,
                config: point_id,
                born_type: 0,
                state: active_state,
                owner_entity: 0,
                authority_peer: 1,
                interactive: true,
                worktop: None,
                ability_gadget: None,
                statue: Some(StatueState {
                    opened_uids: vec![uid],
                }),
                platform: None,
                curve_info: None,
                boss_chest: None,
                blossom_chest: None,
                offering_info: None,
                fish_pool_info: None,
                gather: None,
                trifle: None,
            }),
            authority: Some(AuthorityProbe {
                abilities: Some(AbilityProbe::default()),
                renderer: Some(EmptyMessage {}),
                ai: Some(SceneAi::default()),
                born_position: Some(position),
                born_rot: None,
            }),
            client_data: Some(EmptyMessage {}),
            ..Default::default()
        }
    }

    pub fn fish_pool_gadget_entity(
        entity: u32,
        gadget_id: u32,
        pool_id: u32,
        fish_area_id: u32,
        position: SceneVector,
        rotation: SceneVector,
    ) -> SceneEntityProbe {
        let mut motion = MotionProbe::at(position.clone());
        motion.rotation = Some(rotation.clone());
        let fish_area_list = if fish_area_id > 0 {
            vec![fish_area_id]
        } else {
            Vec::new()
        };
        SceneEntityProbe {
            entity_type: 4,
            entity_id: entity,
            life_state: 1,
            motion: Some(motion),
            int_motion: None,
            gadget: Some(SceneGadget {
                id: gadget_id,
                born_type: 0,
                state: 0,
                authority_peer: 1,
                interactive: true,
                fish_pool_info: Some(FishPoolInfo {
                    pool_id,
                    fish_area_list,
                    today_fish_num: 0,
                }),
                ..Default::default()
            }),
            authority: Some(AuthorityProbe {
                abilities: Some(AbilityProbe {
                    initialized: false,
                    ..Default::default()
                }),
                renderer: Some(EmptyMessage {}),
                ai: Some(SceneAi {
                    enabled: false,
                    ..Default::default()
                }),
                born_position: Some(position),
                born_rot: None,
            }),
            animator: vec![EmptyMessage {}],
            client_data: Some(EmptyMessage {}),
            ..Default::default()
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn scene_gadget_entity(
        entity: u32,
        gadget_id: u32,
        group_id: u32,
        config_id: u32,
        owner_entity: u32,
        born_type: u32,
        gadget_state: u32,
        offering_id: u32,
        position: SceneVector,
        rotation: SceneVector,
    ) -> SceneEntityProbe {
        let mut motion = MotionProbe::at(position.clone());
        motion.rotation = Some(rotation.clone());
        SceneEntityProbe {
            entity_type: 4,
            entity_id: entity,
            life_state: 1,
            motion: Some(motion),
            int_motion: None,
            gadget: Some(SceneGadget {
                id: gadget_id,
                group: group_id,
                config: config_id,
                owner_entity,
                born_type,
                state: gadget_state,
                authority_peer: 1,
                interactive: true,
                offering_info: (offering_id > 0).then_some(OfferingInfo { offering_id }),
                ..Default::default()
            }),
            authority: Some(AuthorityProbe {
                abilities: Some(AbilityProbe {
                    initialized: false,
                    ..Default::default()
                }),
                renderer: Some(EmptyMessage {}),
                ai: Some(SceneAi {
                    enabled: false,
                    ..Default::default()
                }),
                born_position: Some(position),
                born_rot: None,
            }),
            animator: vec![EmptyMessage {}],
            client_data: Some(EmptyMessage {}),
            group_id: 0,
            ..Default::default()
        }
    }

    pub fn configure_quest_device(
        entity: &mut SceneEntityProbe,
        interactive: bool,
        options: Vec<u32>,
    ) {
        if let Some(gadget) = entity.gadget.as_mut() {
            gadget.interactive = interactive;
            if !options.is_empty() {
                gadget.worktop = Some(WorktopInfo {
                    option_list: options,
                    is_guest_can_operate: false,
                });
            }
        }
    }

    pub fn non_interactive_world_gadget(
        entity: u32,
        gadget: u32,
        state: u32,
        position: SceneVector,
    ) -> SceneEntityProbe {
        let mut appearance = scene_gadget_entity(
            entity,
            gadget,
            0,
            0,
            0,
            0,
            state,
            0,
            position,
            SceneVector::default(),
        );
        if let Some(info) = appearance.gadget.as_mut() {
            info.interactive = false;
        }
        appearance
    }

    impl SceneGadget {
        pub fn configure_encounter(&mut self, camp: u32, target: u32) {
            self.interactive = false;
            self.ability_gadget = Some(AbilityGadget {
                camp_id: camp,
                camp_target_type: 2,
                target_entity_id: target,
            });
        }
    }

    pub const GADGET_APPEAR_CMD: u16 = 24227;

    pub fn scene_gadget_appear_body(entity: SceneEntityProbe) -> (u16, Vec<u8>) {
        #[derive(Clone, PartialEq, Message)]
        struct SceneAppearance {
            #[prost(uint32, tag = "1")]
            param: u32,
            #[prost(message, repeated, tag = "11")]
            entities: Vec<SceneEntityProbe>,
            #[prost(int32, tag = "12")]
            vision: i32,
        }
        let body = SceneAppearance {
            param: 0,
            entities: vec![entity],
            vision: 1,
        }
        .encode_to_vec();
        (GADGET_APPEAR_CMD, body)
    }

    pub fn energy_particle(
        entity: u32,
        item: u32,
        gadget: u32,
        position: SceneVector,
    ) -> SceneEntityProbe {
        attract_item(entity, item, gadget, position)
    }

    pub fn attract_item(
        entity: u32,
        item: u32,
        gadget: u32,
        position: SceneVector,
    ) -> SceneEntityProbe {
        SceneEntityProbe {
            entity_type: 4,
            entity_id: entity,
            life_state: 1,
            motion: Some(MotionProbe::at(position.clone())),
            gadget: Some(SceneGadget {
                id: gadget,
                born_type: 1,
                authority_peer: 1,
                interactive: true,
                trifle: Some(TrifleGadget {
                    item: Some(super::StoreItem {
                        item_id: item,
                        guid: u64::from(entity),
                        material: Some(super::MaterialItem { count: 1 }),
                        ..Default::default()
                    }),
                }),
                ..Default::default()
            }),
            authority: Some(AuthorityProbe {
                abilities: Some(AbilityProbe {
                    initialized: false,
                    ..Default::default()
                }),
                renderer: Some(EmptyMessage {}),
                ai: Some(SceneAi {
                    enabled: true,
                    ..Default::default()
                }),
                born_position: Some(position),
                born_rot: None,
            }),
            animator: vec![EmptyMessage {}],
            client_data: Some(EmptyMessage {}),
            ..Default::default()
        }
    }

    pub const GADGET_STATE_NOTIFY: u16 = 24660;

    #[derive(Clone, PartialEq, Message)]
    pub struct GadgetStateNotify {
        #[prost(uint32, tag = "4")]
        pub entity: u32,
        #[prost(uint32, tag = "5")]
        pub state: u32,
        #[prost(bool, tag = "12")]
        pub is_enable_interact: bool,
    }

    pub const SNEZHNAYA_TRAIN_ENTITY: u32 = entity_id(4, 0x07ff_0100);
    pub const SNEZHNAYA_TRAIN_GADGET_ID: u32 = 73_094_085;

    pub fn snezhnaya_train_entity_ids(child_count: usize) -> Vec<u32> {
        (0..child_count)
            .map(|i| SNEZHNAYA_TRAIN_ENTITY + 1 + i as u32)
            .chain(std::iter::once(SNEZHNAYA_TRAIN_ENTITY))
            .collect()
    }

    pub fn snezhnaya_train_appear<'a>(
        engine_gadget: u32,
        engine_interactive: bool,
        engine_globals: Option<&std::collections::BTreeMap<String, f32>>,
        player_train_role: Option<&(String, f32)>,
        owner_avatar: u32,
        position: SceneVector,
        yaw: f32,
        curve: super::extended_features::SnezhnayaTrainCurveInfo,
        children: impl IntoIterator<
            Item = (
                u32,
                bool,
                &'a std::collections::BTreeMap<String, f32>,
                &'a [String],
            ),
        >,
    ) -> EntityAppearProbe {
        use crate::core_types::{AbilityScalar, AbilityString, ability_string::Kind};
        let server_globals = |globals: &std::collections::BTreeMap<String, f32>| {
            globals
                .iter()
                .map(|(name, &float_value)| AbilityScalar {
                    key: Some(AbilityString {
                        kind: Some(Kind::Str(name.clone())),
                    }),
                    float_value,
                })
                .collect()
        };
        let mut engine_motion = MotionProbe::at(position.clone());
        engine_motion.rotation = Some(SceneVector {
            axis_b: yaw,
            ..Default::default()
        });
        engine_motion.state = 104;

        let mut entities = vec![SceneEntityProbe {
            entity_type: 4,
            entity_id: SNEZHNAYA_TRAIN_ENTITY,
            life_state: 1,
            motion: Some(engine_motion),
            int_motion: None,
            animator: vec![EmptyMessage {}],
            client_data: Some(EmptyMessage {}),
            gadget: Some(SceneGadget {
                id: engine_gadget,
                owner_entity: owner_avatar,
                authority_peer: 1,
                interactive: engine_interactive,
                curve_info: Some(curve),
                ..Default::default()
            }),
            authority: Some(AuthorityProbe {
                abilities: Some(AbilityProbe {
                    initialized: false,
                    dynamic_values: player_train_role
                        .into_iter()
                        .map(|(name, value)| AbilityScalar {
                            key: Some(AbilityString {
                                kind: Some(Kind::Str(name.clone())),
                            }),
                            float_value: *value,
                        })
                        .collect(),
                    server_global_values: engine_globals.map(server_globals).unwrap_or_default(),
                    ..Default::default()
                }),
                born_position: Some(position.clone()),
                renderer: Some(EmptyMessage {}),
                ..Default::default()
            }),
            ..Default::default()
        }];
        for (index, (gadget_id, interactive, globals, disabled_selectors)) in
            children.into_iter().enumerate()
        {
            entities.push(snezhnaya_train_child(
                index,
                gadget_id,
                interactive,
                globals,
                disabled_selectors,
                position.clone(),
                yaw,
            ));
        }
        EntityAppearProbe {
            vision: 12,
            param: 0,
            entities,
        }
    }

    fn snezhnaya_train_child(
        index: usize,
        id: u32,
        interactive: bool,
        globals: &std::collections::BTreeMap<String, f32>,
        disabled_selectors: &[String],
        position: SceneVector,
        yaw: f32,
    ) -> SceneEntityProbe {
        use crate::core_types::{AbilityScalar, AbilityString, ability_string::Kind};
        let mut motion = MotionProbe::at(position.clone());
        motion.rotation = Some(SceneVector {
            axis_b: yaw,
            ..Default::default()
        });
        motion.state = 2;
        SceneEntityProbe {
            entity_type: 4,
            entity_id: SNEZHNAYA_TRAIN_ENTITY + 1 + index as u32,
            life_state: 1,
            motion: Some(motion),
            gadget: Some(SceneGadget {
                id,
                owner_entity: SNEZHNAYA_TRAIN_ENTITY,
                born_type: 5,
                authority_peer: 1,
                interactive,
                ..Default::default()
            }),
            authority: Some(AuthorityProbe {
                abilities: Some(AbilityProbe {
                    dynamic_values: disabled_selectors
                        .iter()
                        .map(|name| AbilityScalar {
                            key: Some(AbilityString {
                                kind: Some(Kind::Str(name.clone())),
                            }),
                            float_value: 0.0,
                        })
                        .collect(),
                    server_global_values: globals
                        .iter()
                        .map(|(name, &float_value)| AbilityScalar {
                            key: Some(AbilityString {
                                kind: Some(Kind::Str(name.clone())),
                            }),
                            float_value,
                        })
                        .collect(),
                    ..Default::default()
                }),
                born_position: Some(position),
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    pub fn native_gadget(
        instance: u32,
        gadget: u32,
        owner: u32,
        position: astralia_core::Vec3,
        rotation: astralia_core::Vec3,
        on_kill: Option<astralia_core::domain::MonsterDeathGadget>,
    ) -> EntityAppearProbe {
        let position = SceneVector {
            axis_a: position.x,
            axis_b: position.y,
            axis_c: position.z,
        };
        let mut motion = MotionProbe::at(position.clone());
        motion.rotation = Some(SceneVector {
            axis_a: rotation.x,
            axis_b: rotation.y,
            axis_c: rotation.z,
        });
        let stellar =
            on_kill.is_none() && gadget == crate::resource::ores::STAR_SUPERCONDUCTOR_FIELD.id;
        let ability_gadget = if let Some(rule) = on_kill {
            let tracks_owner = crate::resource::legend_actions::catalog()
                .gadget_startup_bullets(gadget)
                .any(|op| op["trackTarget"] == "OriginOwner");
            Some(AbilityGadget {
                camp_id: rule.camp_id,
                camp_target_type: rule.camp_target_type,
                target_entity_id: if tracks_owner {
                    monster_entity_id(owner)
                } else {
                    0
                },
            })
        } else {
            let camp_id = match gadget {
                _ if stellar => Some(1001),
                42917018 => Some(5004),
                42917014 | 42917019 | 42917030 | 42917200 => Some(4001),
                _ => crate::resource::legend_actions::catalog()
                    .gadgets
                    .get(&gadget.to_string())
                    .and_then(|g| g["gadget"]["campID"].as_u64())
                    .and_then(|id| u32::try_from(id).ok()),
            };
            camp_id.map(|camp_id| AbilityGadget {
                camp_id,
                camp_target_type: if stellar { 3 } else { 2 },
                target_entity_id: 0,
            })
        };
        EntityAppearProbe {
            vision: 12,
            param: 0,
            entities: vec![SceneEntityProbe {
                entity_type: 4,
                entity_id: entity_id(4, instance),
                life_state: 1,
                motion: Some(motion),
                gadget: Some(SceneGadget {
                    id: gadget,
                    owner_entity: if stellar {
                        entity_id(1, owner)
                    } else {
                        monster_entity_id(owner)
                    },
                    born_type: on_kill.map_or(0, |rule| rule.born_type),
                    authority_peer: 1,
                    ability_gadget,
                    ..Default::default()
                }),
                authority: Some(AuthorityProbe {
                    abilities: Some(AbilityProbe {
                        initialized: false,
                        ..Default::default()
                    }),
                    renderer: Some(EmptyMessage {}),
                    born_position: Some(position),
                    ..Default::default()
                }),
                animator: vec![EmptyMessage {}],
                client_data: Some(EmptyMessage {}),
                ..Default::default()
            }],
        }
    }

    pub fn metatron_space_gadget(
        instance: u32,
        gadget: u32,
        group: u32,
        config: u32,
        position: astralia_core::Vec3,
    ) -> EntityAppearProbe {
        metatron_space_gadget_with_yaw(instance, gadget, group, config, position, None)
    }

    pub fn metatron_space_gadget_with_yaw(
        instance: u32,
        gadget: u32,
        group: u32,
        config: u32,
        position: astralia_core::Vec3,
        yaw_override: Option<f32>,
    ) -> EntityAppearProbe {
        let center = astralia_core::domain::arena_stage_center();
        let rotation = if let Some(yaw) = yaw_override {
            SceneVector {
                axis_a: 0.,
                axis_b: yaw,
                axis_c: 0.,
            }
        } else if matches!(gadget, 73193031 | 42917026) {
            SceneVector {
                axis_a: 0.,
                axis_b: (center.x - position.x)
                    .atan2(center.z - position.z)
                    .to_degrees(),
                axis_c: 0.,
            }
        } else {
            SceneVector::default()
        };
        let ability_gadget = matches!(gadget, 73193031 | 42917026).then_some(AbilityGadget {
            camp_id: 4001,
            camp_target_type: 2,
            target_entity_id: 0,
        });
        let fight_properties = if gadget == 42917026 {
            [
                (1, 100.0_f32),
                (4, 10.0),
                (7, 0.0),
                (1010, 100.0),
                (2000, 100.0),
            ]
            .into_iter()
            .map(|(kind, value)| FightPropertyProbe { kind, value })
            .collect()
        } else {
            Vec::new()
        };
        let position = SceneVector {
            axis_a: position.x,
            axis_b: position.y,
            axis_c: position.z,
        };
        EntityAppearProbe {
            vision: 12,
            param: 0,
            entities: vec![SceneEntityProbe {
                entity_type: 4,
                entity_id: entity_id(4, instance),
                life_state: 1,
                motion: Some(MotionProbe {
                    rotation: Some(rotation),
                    ..MotionProbe::at(position.clone())
                }),
                gadget: Some(SceneGadget {
                    id: gadget,
                    group,
                    config,
                    born_type: 0,
                    authority_peer: 1,
                    ability_gadget,
                    ..Default::default()
                }),
                authority: Some(AuthorityProbe {
                    abilities: Some(AbilityProbe {
                        initialized: false,
                        ..Default::default()
                    }),
                    renderer: Some(EmptyMessage {}),
                    born_position: Some(position),
                    ..Default::default()
                }),
                fight_properties,
                animator: vec![EmptyMessage {}],
                client_data: Some(EmptyMessage {}),
                ..Default::default()
            }],
        }
    }

    pub const ARENA_CENTER: astralia_core::Vec3 = astralia_core::Vec3 {
        x: 500.,
        y: 249.8728,
        z: 500.,
    };
    pub const PLAYER_SPAWN: astralia_core::Vec3 = astralia_core::Vec3 {
        x: 488.,
        y: 249.8728,
        z: 500.,
    };
    pub const STYGIAN_BARRIER_RING: u32 = entity_id(4, 0xffe0);
    pub const STYGIAN_BARRIER_BOX: u32 = entity_id(4, 0xffe1);
    pub const STYGIAN_BARRIER_BOX_OPEN_STATE: u32 = 201;
    fn barrier_wall(index: u32, gadget: u32, x: f32, y: f32, z: f32, rot: f32) -> SceneEntityProbe {
        let position = SceneVector {
            axis_a: x,
            axis_b: y,
            axis_c: z,
        };
        let mut motion = MotionProbe::at(position.clone());
        motion.rotation = Some(SceneVector {
            axis_a: 0.,
            axis_b: rot,
            axis_c: 0.,
        });
        SceneEntityProbe {
            entity_type: 4,
            entity_id: entity_id(4, 0xffe0 + index),
            life_state: 1,
            motion: Some(motion),
            gadget: Some(SceneGadget {
                id: gadget,
                authority_peer: 1,
                interactive: false,
                ..Default::default()
            }),
            animator: vec![EmptyMessage {}],
            client_data: Some(EmptyMessage {}),
            authority: Some(AuthorityProbe {
                abilities: Some(AbilityProbe {
                    initialized: false,
                    ..Default::default()
                }),
                renderer: Some(EmptyMessage {}),
                ai: Some(SceneAi {
                    enabled: false,
                    ..Default::default()
                }),
                born_position: Some(position),
                born_rot: None,
            }),
            ..Default::default()
        }
    }
    pub fn stygian_barrier(scene: u32) -> Vec<SceneEntityProbe> {
        if !super::stygian::is_stygian_scene(scene) {
            return Vec::new();
        }
        if ![
            ARENA_CENTER.x,
            ARENA_CENTER.y,
            ARENA_CENTER.z,
            PLAYER_SPAWN.x,
            PLAYER_SPAWN.y,
            PLAYER_SPAWN.z,
        ]
        .iter()
        .all(|v| v.is_finite() && v.abs() <= 100000.)
        {
            return Vec::new();
        }
        let y = ARENA_CENTER.y;
        let (cx, cz) = (ARENA_CENTER.x, ARENA_CENTER.z);
        let spots = [
            (70310544u32, cx, cz, 0., 0),
            (70310056, PLAYER_SPAWN.x, PLAYER_SPAWN.z, 0., 1),
        ];
        spots
            .iter()
            .map(|(gadget, x, z, rot, i)| barrier_wall(*i, *gadget, *x, y, *z, *rot))
            .collect()
    }
    pub fn preload_spawn(
        monster: &astralia_core::domain::SpawnedMonster,
        scene: u32,
    ) -> Option<EntityAppearProbe> {
        let mut appear = shared_spawn(monster, scene)?;
        if let Some(entity) = appear.entities.first_mut() {
            if let Some(info) = entity.monster.as_mut() {
                info.title_id = 0;
                info.special_name_id = 0;
            }
            if let Some(ai) = entity
                .authority
                .as_mut()
                .and_then(|authority| authority.ai.as_mut())
            {
                ai.enabled = false;
            }
        }
        Some(appear)
    }
    pub fn supporter_summon(
        monster: &astralia_core::domain::SpawnedMonster,
        scene: u32,
        rotation: astralia_core::Vec3,
        parent: u32,
    ) -> Option<EntityAppearProbe> {
        let mut appear = shared_summon(monster, scene, rotation, parent)?;
        if let Some(entity) = appear.entities.first_mut() {
            if scene == super::quests::metatron_arena() {
                let ratios = crate::resource::legend_actions::catalog()
                    .metatron_quest_ratios(monster.monster_id);
                for property in &mut entity.fight_properties {
                    let index = match property.kind {
                        1 => 0,
                        4 => 1,
                        7 => 2,
                        _ => continue,
                    };
                    if ratios[index] > 0. {
                        property.value /= ratios[index];
                    }
                }
            }
            if let Some(info) = entity.monster.as_mut() {
                info.title_id = 0;
                info.special_name_id = 0;
            }
        }
        Some(appear)
    }
    pub fn stygian_barrier_ids() -> Vec<u32> {
        vec![STYGIAN_BARRIER_RING, STYGIAN_BARRIER_BOX]
    }
    pub fn stygian_overworld_enter(
        entrance: &super::profile_resources::StygianEntrance,
    ) -> SceneEntityProbe {
        let position = SceneVector {
            axis_a: entrance.position[0],
            axis_b: entrance.position[1],
            axis_c: entrance.position[2],
        };
        let mut motion = MotionProbe::at(position.clone());
        motion.rotation = Some(SceneVector {
            axis_a: entrance.rotation[0],
            axis_b: entrance.rotation[1],
            axis_c: entrance.rotation[2],
        });
        SceneEntityProbe {
            entity_type: 4,
            entity_id: entity_id(4, 0xfff2),
            life_state: 1,
            motion: Some(motion),
            gadget: Some(SceneGadget {
                id: entrance.gadget,
                config: entrance.config,
                group: entrance.group,
                state: entrance.state,
                authority_peer: 1,
                interactive: true,
                ..Default::default()
            }),
            animator: vec![EmptyMessage {}],
            client_data: Some(EmptyMessage {}),
            authority: Some(AuthorityProbe {
                abilities: Some(AbilityProbe {
                    initialized: false,
                    ..Default::default()
                }),
                renderer: Some(EmptyMessage {}),
                ai: Some(SceneAi {
                    enabled: true,
                    ..Default::default()
                }),
                born_position: Some(position),
                born_rot: None,
            }),
            ..Default::default()
        }
    }
    pub fn stygian_key(scene: u32) -> SceneEntityProbe {
        let position = SceneVector {
            axis_a: ARENA_CENTER.x,
            axis_b: ARENA_CENTER.y,
            axis_c: ARENA_CENTER.z,
        };
        let mut motion = MotionProbe::at(position.clone());
        motion.rotation = Some(SceneVector {
            axis_a: 0.,
            axis_b: 90.,
            axis_c: 0.,
        });
        SceneEntityProbe {
            entity_type: 4,
            entity_id: entity_id(4, 0xfff1),
            life_state: 1,
            motion: Some(motion),
            gadget: Some(SceneGadget {
                id: 73051002,
                config: 501,
                group: 200000000 + scene * 1000 + 1,
                authority_peer: 1,
                interactive: true,
                ..Default::default()
            }),
            animator: vec![EmptyMessage {}],
            client_data: Some(EmptyMessage {}),
            authority: Some(AuthorityProbe {
                abilities: Some(AbilityProbe {
                    initialized: false,
                    ..Default::default()
                }),
                renderer: Some(EmptyMessage {}),
                ai: Some(SceneAi {
                    enabled: true,
                    ..Default::default()
                }),
                born_position: Some(position),
                born_rot: None,
            }),
            ..Default::default()
        }
    }
    pub fn stygianarena_flower(scene: u32) -> SceneEntityProbe {
        let position = SceneVector {
            axis_a: ARENA_CENTER.x + 3.,
            axis_b: ARENA_CENTER.y,
            axis_c: ARENA_CENTER.z,
        };
        let mut motion = MotionProbe::at(position.clone());
        motion.rotation = Some(SceneVector {
            axis_a: 0.,
            axis_b: 90.,
            axis_c: 0.,
        });
        SceneEntityProbe {
            entity_type: 4,
            entity_id: entity_id(4, 0xfff4),
            life_state: 1,
            motion: Some(motion),
            gadget: Some(SceneGadget {
                id: 73051003,
                config: 503,
                group: 200000000 + scene * 1000 + 1,
                authority_peer: 1,
                interactive: true,
                ..Default::default()
            }),
            animator: vec![EmptyMessage {}],
            client_data: Some(EmptyMessage {}),
            authority: Some(AuthorityProbe {
                abilities: Some(AbilityProbe {
                    initialized: false,
                    ..Default::default()
                }),
                renderer: Some(EmptyMessage {}),
                ai: Some(SceneAi {
                    enabled: true,
                    ..Default::default()
                }),
                born_position: Some(position),
                born_rot: None,
            }),
            ..Default::default()
        }
    }

    #[derive(Clone, PartialEq, Message)]
    struct StatueState {
        #[prost(uint32, repeated, tag = "1")]
        opened_uids: Vec<u32>,
    }

    pub fn statues(scene: u32, uid: u32) -> Vec<SceneEntityProbe> {
        let Some(res) = super::profile_resources::loaded() else {
            return Vec::new();
        };
        let Some(gadgets) = &res.scene_gadgets else {
            return Vec::new();
        };
        let kind = crate::values::GADGET_ENTITY_TYPE;
        gadgets
            .gadgets
            .iter()
            .filter(|g| g.scene_id == scene && g.kind == "statue")
            .map(|g| {
                let position = SceneVector {
                    axis_a: g.x,
                    axis_b: g.y,
                    axis_c: g.z,
                };
                let mut motion = MotionProbe::at(position.clone());
                motion.rotation = Some(SceneVector {
                    axis_a: g.rot_x,
                    axis_b: g.rot_y,
                    axis_c: g.rot_z,
                });
                SceneEntityProbe {
                    entity_type: kind as i32,
                    entity_id: entity_id(kind, 0x100000 | g.point_id),
                    life_state: 1,
                    motion: Some(motion),
                    gadget: Some(SceneGadget {
                        id: g.gadget_id,
                        group: 0,
                        config: g.point_id,
                        born_type: 1,
                        state: g.gadget_state,
                        owner_entity: 0,
                        authority_peer: 1,
                        interactive: true,
                        worktop: None,
                        ability_gadget: None,
                        statue: Some(StatueState {
                            opened_uids: vec![uid],
                        }),
                        platform: None,
                        curve_info: None,
                        boss_chest: None,
                        blossom_chest: None,
                        offering_info: None,
                        fish_pool_info: None,
                        gather: None,
                        trifle: None,
                    }),
                    authority: Some(AuthorityProbe {
                        abilities: Some(AbilityProbe::default()),
                        renderer: Some(EmptyMessage {}),
                        ai: Some(SceneAi::default()),
                        born_position: Some(position),
                        born_rot: None,
                    }),
                    client_data: Some(EmptyMessage {}),
                    ..Default::default()
                }
            })
            .collect()
    }

    pub fn shared_spawn(
        monster: &astralia_core::domain::SpawnedMonster,
        scene: u32,
    ) -> Option<EntityAppearProbe> {
        let p = monster.position;
        encode_spawn(
            monster.monster_id,
            monster.entity_id,
            monster.level,
            MotionProbe::at(SceneVector {
                axis_a: p.x,
                axis_b: p.y,
                axis_c: p.z,
            }),
            monster.stats,
            scene,
        )
    }

    pub fn placement_appearance(
        entry: astralia_core::domain::PlacementEntity,
        scene: u32,
    ) -> Option<EntityAppearProbe> {
        use astralia_core::domain::PlacementEntity;
        let vector = |p: astralia_core::Vec3| SceneVector {
            axis_a: p.x,
            axis_b: p.y,
            axis_c: p.z,
        };
        match entry {
            PlacementEntity::Drop {
                instance,
                gadget,
                item,
                count,
                weapon,
                position,
            } => {
                let mut entity =
                    attract_item(entity_id(4, instance), item, gadget, vector(position));
                let payload = entity.gadget.as_mut()?.trifle.as_mut()?.item.as_mut()?;
                if weapon {
                    payload.material = None;
                    payload.equipment = Some(super::EquipmentItem {
                        weapon: Some(super::WeaponItem {
                            level: 1,
                            ..Default::default()
                        }),
                        ..Default::default()
                    });
                } else {
                    payload.material.as_mut()?.count = count;
                }
                entity.properties.push(EntityPropertyProbe {
                    kind: 4001,
                    value: Some(super::PlayerProperty {
                        integer: 1,
                        value: 1,
                        ..avatar_level()
                    }),
                });
                Some(EntityAppearProbe {
                    vision: 1,
                    param: 0,
                    entities: vec![entity],
                })
            }
            PlacementEntity::Npc {
                instance,
                npc: id,
                position,
                rotation,
            } => {
                let mut appearance = npc(instance, id, position);
                let entity = appearance.entities.first_mut()?;
                if let Some(motion) = entity.motion.as_mut() {
                    motion.rotation = Some(vector(rotation));
                }
                if let Some(motion) = entity.int_motion.as_mut() {
                    motion.rotation = Some(IntVectorProbe {
                        x: (rotation.x * 1000.0) as i32,
                        y: (rotation.y * 1000.0) as i32,
                        z: (rotation.z * 1000.0) as i32,
                    });
                }
                Some(appearance)
            }
            PlacementEntity::Monster {
                monster,
                rotation,
                current_health,
                pose,
                ai_config,
                route,
            } => {
                let mut appearance = shared_spawn(&monster, scene)?;
                let entity = appearance.entities.first_mut()?;
                if let Some(info) = entity.monster.as_mut() {
                    info.pose_id = pose;
                    info.init_pose_id = pose;
                    info.ai_config_id = ai_config;
                    info.level_route_id = route;
                }
                if let Some(health) = current_health
                    && let Some(prop) = entity
                        .fight_properties
                        .iter_mut()
                        .find(|prop| prop.kind == 1010)
                {
                    prop.value = health;
                }
                if let Some(motion) = entity.motion.as_mut() {
                    motion.rotation = Some(vector(rotation));
                }
                if let Some(int_motion) = entity.int_motion.as_mut() {
                    int_motion.rotation = Some(IntVectorProbe {
                        x: (rotation.x * 1000.0) as i32,
                        y: (rotation.y * 1000.0) as i32,
                        z: (rotation.z * 1000.0) as i32,
                    });
                }
                Some(appearance)
            }
            PlacementEntity::Gadget {
                instance,
                gadget,
                position,
                rotation,
                group,
                config,
                state,
                item,
                chest,
                interactive,
                health,
                worktop_options,
                platform,
            } => {
                let unbound = chest || item.is_some();
                let (group, config) = if unbound { (0, 0) } else { (group, config) };
                let mut entity = scene_gadget_entity(
                    entity_id(4, instance),
                    gadget,
                    group,
                    config,
                    0,
                    0,
                    state,
                    0,
                    vector(position),
                    vector(rotation),
                );
                if let Some(info) = entity.gadget.as_mut() {
                    info.interactive = interactive || !worktop_options.is_empty();
                    info.gather = item.map(|item_id| GatherGadget { item_id });
                    if !worktop_options.is_empty() {
                        info.worktop = Some(WorktopInfo {
                            option_list: worktop_options,
                            is_guest_can_operate: true,
                        });
                    }
                    if let Some(pf) = platform {
                        info.platform = Some(PlatformInfo {
                            route_id: pf.route_id,
                            start_index: pf.start_index,
                            start_route_time: 0,
                            start_scene_time: 0,
                            start_pos: Some(vector(position)),
                            is_started: pf.is_started,
                            is_active: true,
                            point_id: pf.point_id,
                        });
                    }
                }
                if unbound {
                    entity.properties.push(EntityPropertyProbe {
                        kind: 4001,
                        value: Some(super::PlayerProperty {
                            integer: 1,
                            value: 1,
                            ..avatar_level()
                        }),
                    });
                }
                if let Some((current, maximum)) = health {
                    entity.fight_properties.extend([
                        FightPropertyProbe {
                            kind: 1,
                            value: maximum,
                        },
                        FightPropertyProbe {
                            kind: 1010,
                            value: current,
                        },
                        FightPropertyProbe {
                            kind: 2000,
                            value: maximum,
                        },
                    ]);
                }
                Some(EntityAppearProbe {
                    vision: 1,
                    param: 0,
                    entities: vec![entity],
                })
            }
        }
    }

    pub fn monster_entity_id(instance: u32) -> u32 {
        entity_id(2, instance)
    }

    fn monster_weapons(monster: u32, instance: u32) -> Vec<super::SceneWeaponProbe> {
        let Some(weapon_base) = instance.checked_mul(4).filter(|id| *id < 0x0400_0000) else {
            return Vec::new();
        };
        static EQUIPMENT: LazyLock<BTreeMap<u32, Vec<u32>>> = LazyLock::new(|| {
            super::profile_resources::loaded()
                .and_then(|res| {
                    let m = res.monsters.as_ref()?;
                    Some(
                        m.equipment
                            .iter()
                            .map(|(id, eqs)| (*id, eqs.clone()))
                            .collect(),
                    )
                })
                .unwrap_or_default()
        });
        EQUIPMENT
            .get(&monster)
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(slot, &gadget)| super::SceneWeaponProbe {
                entity_id: entity_id(6, 0x0400_0000 + weapon_base + slot as u32),
                gadget_id: gadget,
                ..Default::default()
            })
            .collect()
    }

    pub fn shared_summon(
        monster: &astralia_core::domain::SpawnedMonster,
        scene: u32,
        rotation: astralia_core::Vec3,
        parent: u32,
    ) -> Option<EntityAppearProbe> {
        let mut appearance = shared_spawn(monster, scene)?;
        let entity = appearance.entities.first_mut()?;
        let info = entity.monster.as_mut()?;
        info.owner_entity = monster_entity_id(parent);
        info.born_type = 1;
        entity.motion.as_mut()?.rotation = Some(SceneVector {
            axis_a: rotation.x,
            axis_b: rotation.y,
            axis_c: rotation.z,
        });
        entity.int_motion.as_mut()?.rotation = Some(IntVectorProbe {
            x: (rotation.x * 1000.) as i32,
            y: (rotation.y * 1000.) as i32,
            z: (rotation.z * 1000.) as i32,
        });
        Some(appearance)
    }

    fn encode_spawn(
        monster: u32,
        instance: u32,
        level: u16,
        mut motion: MotionProbe,
        stats: [f32; 3],
        scene: u32,
    ) -> Option<EntityAppearProbe> {
        let definition = MONSTER_DEFINITIONS.get(&monster)?;
        let display = MONSTER_DISPLAYS.get(&monster).filter(|_| {
            scene != super::quests::metatron_arena()
                || !crate::resource::legend_actions::catalog()
                    .monster_definitions
                    .get(&monster.to_string())
                    .and_then(|v| v["monsterName"].as_str())
                    .is_some_and(|name| name.contains("_Underling"))
        });
        let [health, attack, defense] = stats;
        let position = motion.position.as_ref()?;
        if !position.is_valid_position() {
            return None;
        }
        let born_position = position.clone();
        motion.speed = Some(SceneVector::default());
        motion.state = 2;
        let entity = monster_entity_id(instance);
        let mut abilities = AbilityProbe::default();
        if let Some(res) = super::profile_resources::loaded()
            && let Some(data) = &res.local_legends
            && data
                .legends
                .iter()
                .any(|row| row.models().any(|m| m == monster))
        {
            for (key, &value) in &data.marker_globals {
                abilities.set_server_global(key, value);
            }
        }
        for (name, value) in
            crate::resource::legend_actions::catalog().initial_server_globals(monster)
        {
            abilities.set_server_global(name, value);
        }
        Some(EntityAppearProbe {
            vision: 12,
            param: 0,
            entities: vec![SceneEntityProbe {
                entity_type: 2,
                entity_id: entity,
                life_state: 1,
                motion: Some(motion),
                int_motion: Some(IntMotionProbe {
                    entity_id: entity,
                    position: Some(IntVectorProbe {
                        x: (born_position.axis_a * 1000.0) as i32,
                        y: (born_position.axis_b * 1000.0) as i32,
                        z: (born_position.axis_c * 1000.0) as i32,
                    }),
                    rotation: Some(IntVectorProbe::default()),
                    state: 2,
                }),
                monster: Some(SceneMonster {
                    id: monster,
                    group_id: 0,
                    config_id: 0,
                    weapons: monster_weapons(monster, instance),
                    authority_peer: 1,
                    affixes: definition.affixes.clone(),
                    elite: false,
                    owner_entity: 0,
                    pose_id: 0,
                    born_type: 1,
                    block_id: scene,
                    title_id: display.map_or(0, |row| row.0),
                    special_name_id: display
                        .and_then(|row| {
                            let names = &row.1;
                            match monster {
                                29170101 => names.iter().min().copied(),
                                29170102 | 29170103 => names.iter().max().copied(),
                                _ => (!names.is_empty())
                                    .then(|| names[instance as usize % names.len()]),
                            }
                        })
                        .unwrap_or(0),
                    init_pose_id: 0,
                    attack_target_id: 0,
                    ai_config_id: 0,
                    level_route_id: 0,
                }),
                client_data: Some(EmptyMessage {}),
                animator: vec![EmptyMessage {}],
                authority: Some(AuthorityProbe {
                    abilities: Some(abilities),
                    renderer: Some(EmptyMessage {}),
                    ai: Some(SceneAi {
                        enabled: true,
                        ..Default::default()
                    }),
                    born_position: Some(born_position),
                    born_rot: None,
                }),
                properties: vec![EntityPropertyProbe {
                    kind: 4001,
                    value: Some(super::PlayerProperty {
                        integer: i64::from(level),
                        value: i64::from(level),
                        ..avatar_level()
                    }),
                }],
                fight_properties: [
                    (1, health),
                    (4, attack),
                    (7, defense),
                    (1010, health),
                    (2000, health),
                    (2001, attack),
                    (2002, defense),
                ]
                .into_iter()
                .chain(MONSTER_COMBAT.get(&monster).into_iter().flatten().copied())
                .map(|(kind, value)| FightPropertyProbe { kind, value })
                .collect(),
                ..Default::default()
            }],
        })
    }
}
