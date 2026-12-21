mod abilities {

    pub(super) const TEAM: &[u32] = &[
        1590488132, 2613390082, 2301684124, 281606607, 749283044, 4276340207,
    ];

    pub(super) const DANICA: &[u32] = &[
        3946012053, 3566596796, 1242269213, 3429757188, 3904353529, 1306517291, 4163381299,
        1142510252, 798322067, 1817455949, 2251181076, 2306062007, 3105629177, 3889765114,
        3771526669, 100636247, 1564404322, 497711942, 3531639848, 4255783285, 3829597473,
        1871806254, 2133655177, 3424337903,
    ];

    pub(super) const ANASTASYA: &[u32] = &[
        3996771126, 2728104686, 3044104115, 1432284313, 2674391110, 4163918790, 2902315743,
        2853044264, 341831693, 1820616880, 1411311307, 3418598110, 4052061017, 1532393790,
        2131448907, 266203960, 3153797572, 3153797573, 3600480762, 3600480763, 3602728853,
        3602728854, 3602728855, 3153797576, 988458432, 2306062007, 3105629177, 3889765114,
        3771526669, 100636247, 1564404322, 497711942, 3531639848, 4255783285, 3829597473,
        1871806254, 2133655177, 3424337903,
    ];
}

pub mod basic_features {

    use prost::Message;

    pub const SET_PLAYER_NAME_REQ: u16 = 6417;
    pub const SET_PLAYER_NAME_RSP: u16 = 24262;
    pub const PLAYER_DATA_NOTIFY: u16 = 22590;

    pub const SET_PLAYER_SIGNATURE_REQ: u16 = 8464;
    pub const SET_PLAYER_SIGNATURE_RSP: u16 = 8962;

    pub const SET_PLAYER_BIRTHDAY_REQ: u16 = 521;
    pub const SET_PLAYER_BIRTHDAY_RSP: u16 = 4637;

    pub const GET_PLAYER_SOCIAL_DETAIL_REQ: u16 = 26933;
    pub const GET_PLAYER_SOCIAL_DETAIL_RSP: u16 = 20986;

    pub const UPDATE_PLAYER_SHOW_AVATAR_LIST_REQ: u16 = 25454;
    pub const UPDATE_PLAYER_SHOW_AVATAR_LIST_RSP: u16 = 25580;

    pub const UPDATE_PLAYER_SHOW_NAMECARD_LIST_REQ: u16 = 26970;
    pub const UPDATE_PLAYER_SHOW_NAMECARD_LIST_RSP: u16 = 20921;

    pub const SET_FRIEND_REMARK_NAME_REQ: u16 = 21083;
    pub const SET_FRIEND_REMARK_NAME_RSP: u16 = 3246;

    pub const GET_FRIEND_SHOW_AVATAR_INFO_REQ: u16 = 24299;
    pub const GET_FRIEND_SHOW_AVATAR_INFO_RSP: u16 = 1680;

    pub const MARK_MAP_REQ: u16 = 20611;
    pub const MARK_MAP_RSP: u16 = 4929;
    pub const ALL_MARK_POINT_NOTIFY: u16 = 9459;

    pub const SET_OPEN_STATE_REQ: u16 = 27963;
    pub const SET_OPEN_STATE_RSP: u16 = 2991;
    pub const OPEN_STATE_CHANGE_NOTIFY: u16 = 24768;

    pub const GET_DAILY_DUNGEON_ENTRY_INFO_REQ: u16 = 24032;
    pub const GET_DAILY_DUNGEON_ENTRY_INFO_RSP: u16 = 28038;

    pub const GET_ALL_SCENE_GALLERY_INFO_REQ: u16 = 25383;
    pub const GET_ALL_SCENE_GALLERY_INFO_RSP: u16 = 29362;

    pub const AVATAR_WEAR_FLYCLOAK_REQ: u16 = 6543;
    pub const AVATAR_WEAR_FLYCLOAK_RSP: u16 = 22206;
    pub const AVATAR_FLYCLOAK_CHANGE_NOTIFY: u16 = 20893;
    pub const AVATAR_GAIN_FLYCLOAK_NOTIFY: u16 = 24867;

    pub const AVATAR_CHANGE_COSTUME_REQ: u16 = 7145;
    pub const AVATAR_CHANGE_COSTUME_RSP: u16 = 27541;
    pub const AVATAR_GAIN_COSTUME_NOTIFY: u16 = 21163;

    pub const CHANGE_TEAM_NAME_REQ: u16 = 1721;
    pub const CHANGE_TEAM_NAME_RSP: u16 = 8010;
    pub const AVATAR_TEAM_UPDATE_NOTIFY: u16 = 5287;

    pub const CHOOSE_CUR_AVATAR_TEAM_REQ: u16 = 6881;
    pub const CHOOSE_CUR_AVATAR_TEAM_RSP: u16 = 29175;

    pub const DEL_BACKUP_AVATAR_TEAM_REQ: u16 = 25230;
    pub const DEL_BACKUP_AVATAR_TEAM_RSP: u16 = 2594;

    pub const UNLOCK_AVATAR_TALENT_REQ: u16 = 2736;
    pub const UNLOCK_AVATAR_TALENT_RSP: u16 = 28506;
    pub const AVATAR_UNLOCK_TALENT_NOTIFY: u16 = 29829;

    pub const AVATAR_SKILL_UPGRADE_REQ: u16 = 26651;
    pub const AVATAR_SKILL_UPGRADE_RSP: u16 = 28208;
    pub const AVATAR_SKILL_CHANGE_NOTIFY: u16 = 6270;

    pub const SET_EQUIP_LOCK_STATE_REQ: u16 = 29782;
    pub const SET_EQUIP_LOCK_STATE_RSP: u16 = 21121;
    pub const SET_EQUIP_LOCK_STATE_BATCH_REQ: u16 = 1150;
    pub const SET_EQUIP_LOCK_STATE_BATCH_RSP: u16 = 25438;

    pub const GET_WIDGET_SLOT_REQ: u16 = 5419;
    pub const GET_WIDGET_SLOT_RSP: u16 = 718;
    pub const SET_WIDGET_SLOT_REQ: u16 = 5947;
    pub const SET_WIDGET_SLOT_RSP: u16 = 4161;
    pub const WIDGET_SLOT_CHANGE_NOTIFY: u16 = 20498;
    pub const QUICK_USE_WIDGET_REQ: u16 = 635;
    pub const QUICK_USE_WIDGET_RSP: u16 = 9567;
    pub const GET_WIDGET_QUICK_SLOT_LIST_REQ: u16 = 9998;
    pub const GET_WIDGET_QUICK_SLOT_LIST_RSP: u16 = 1002;
    pub const SET_WIDGET_QUICK_SLOT_LIST_REQ: u16 = 22693;
    pub const SET_WIDGET_QUICK_SLOT_LIST_RSP: u16 = 8167;
    pub const ALL_WIDGET_DATA_NOTIFY: u16 = 7419;

    pub const GET_CHAT_EMOJI_COLLECTION_REQ: u16 = 20262;
    pub const GET_CHAT_EMOJI_COLLECTION_RSP: u16 = 24804;
    pub const SET_CHAT_EMOJI_COLLECTION_REQ: u16 = 72;

    pub const FORGE_GET_QUEUE_DATA_REQ: u16 = 305;
    pub const FORGE_GET_QUEUE_DATA_RSP: u16 = 3078;
    pub const FORGE_FORMULA_DATA_NOTIFY: u16 = 28919;

    pub const GET_ACTIVITY_INFO_REQ: u16 = 8176;
    pub const GET_ACTIVITY_INFO_RSP: u16 = 23991;

    pub const AVATAR_FETTER_LEVEL_REWARD_REQ: u16 = 22390;
    pub const AVATAR_FETTER_LEVEL_REWARD_RSP: u16 = 25719;

    pub const TAKE_PLAYER_LEVEL_REWARD_REQ: u16 = 22575;
    pub const TAKE_PLAYER_LEVEL_REWARD_RSP: u16 = 22686;

    pub const ALL_FLYCLOAK_IDS: &[u32] = &[
        140001, 140002, 140003, 140004, 140005, 140006, 140007, 140008, 140009, 140010, 140011,
        140012, 140013, 140014, 140015, 140016, 140017, 140018, 140019,
    ];

    pub const ALL_ALT_COSTUME_IDS: &[u32] = &[
        200201, 200301, 200302, 200501, 200601, 200701, 201401, 201501, 201601, 202101, 202301,
        202501, 202701, 202901, 203101, 203201, 203701, 204101, 204201, 204501, 204601, 206001,
        206101, 206301, 207001, 207701, 208701, 208801, 210701, 212301,
    ];

    #[derive(Clone, PartialEq, Message)]
    pub struct Vector {
        #[prost(float, tag = "1")]
        pub x: f32,
        #[prost(float, tag = "2")]
        pub y: f32,
        #[prost(float, tag = "3")]
        pub z: f32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetPlayerNameReq {
        #[prost(string, tag = "14")]
        pub nick_name: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetPlayerNameRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(string, tag = "7")]
        pub nick_name: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerDataNotify {
        #[prost(uint64, tag = "4")]
        pub server_time: u64,
        #[prost(string, tag = "5")]
        pub nick_name: String,
        #[prost(bool, tag = "6")]
        pub is_first_login_today: bool,
        #[prost(uint32, tag = "13")]
        pub region_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetPlayerSignatureReq {
        #[prost(string, tag = "2")]
        pub signature: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetPlayerSignatureRsp {
        #[prost(string, tag = "1")]
        pub signature: String,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Birthday {
        #[prost(uint32, tag = "1")]
        pub month: u32,
        #[prost(uint32, tag = "2")]
        pub day: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetPlayerBirthdayReq {
        #[prost(message, optional, tag = "1")]
        pub birthday: Option<Birthday>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetPlayerBirthdayRsp {
        #[prost(message, optional, tag = "9")]
        pub birthday: Option<Birthday>,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SocialShowAvatarInfo {
        #[prost(uint32, tag = "1")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "2")]
        pub level: u32,
        #[prost(uint32, tag = "3")]
        pub costume_id: u32,
        #[prost(uint32, tag = "4")]
        pub talent_level: u32,
        #[prost(uint32, tag = "5")]
        pub avatar_element_type: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ProfilePicture {
        #[prost(uint32, tag = "1")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "2")]
        pub costume_id: u32,
        #[prost(uint32, tag = "3")]
        pub profile_picture_id: u32,
        #[prost(uint32, tag = "4")]
        pub profile_frame_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SocialDetail {
        #[prost(uint32, tag = "1")]
        pub uid: u32,
        #[prost(string, tag = "2")]
        pub nickname: String,
        #[prost(uint32, tag = "3")]
        pub level: u32,
        #[prost(uint32, tag = "4")]
        pub avatar_id: u32,
        #[prost(string, tag = "5")]
        pub signature: String,
        #[prost(message, optional, tag = "6")]
        pub birthday: Option<Birthday>,
        #[prost(uint32, tag = "7")]
        pub world_level: u32,
        #[prost(int32, tag = "9")]
        pub online_state: i32,
        #[prost(bool, tag = "11")]
        pub is_friend: bool,
        #[prost(bool, tag = "12")]
        pub is_mp_mode_available: bool,
        #[prost(uint32, tag = "10")]
        pub param: u32,
        #[prost(uint32, tag = "14")]
        pub name_card_id: u32,
        #[prost(string, tag = "17")]
        pub remark_name: String,
        #[prost(uint32, tag = "18")]
        pub finish_achievement_num: u32,
        #[prost(uint32, tag = "19")]
        pub tower_floor_index: u32,
        #[prost(uint32, tag = "20")]
        pub tower_level_index: u32,
        #[prost(bool, tag = "21")]
        pub is_show_avatar: bool,
        #[prost(message, repeated, tag = "22")]
        pub show_avatar_info_list: Vec<SocialShowAvatarInfo>,
        #[prost(uint32, repeated, tag = "23")]
        pub show_name_card_id_list: Vec<u32>,
        #[prost(message, optional, tag = "25")]
        pub profile_picture: Option<ProfilePicture>,
        #[prost(bool, tag = "33")]
        pub is_show_constellation_num: bool,
        #[prost(uint32, tag = "35")]
        pub tower_star_count: u32,
        #[prost(uint32, tag = "36")]
        pub data_version: u32,
        #[prost(bool, tag = "40")]
        pub use_alternate_ley_line_challenge_medal: bool,
        #[prost(bool, tag = "42")]
        pub is_banned: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetPlayerSocialDetailReq {
        #[prost(uint32, tag = "3")]
        pub param: u32,
        #[prost(uint32, tag = "14")]
        pub uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetPlayerSocialDetailRsp {
        #[prost(message, optional, tag = "5")]
        pub detail_data: Option<SocialDetail>,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, tag = "9")]
        pub param: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UpdatePlayerShowAvatarListReq {
        #[prost(uint32, repeated, tag = "7")]
        pub show_avatar_id_list: Vec<u32>,
        #[prost(bool, tag = "11")]
        pub is_show_avatar: bool,
        #[prost(bool, tag = "12")]
        pub is_show_constellation_num: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UpdatePlayerShowAvatarListRsp {
        #[prost(bool, tag = "1")]
        pub is_show_avatar: bool,
        #[prost(bool, tag = "4")]
        pub is_show_constellation_num: bool,
        #[prost(uint32, repeated, tag = "7")]
        pub show_avatar_id_list: Vec<u32>,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UpdatePlayerShowNameCardListReq {
        #[prost(uint32, repeated, tag = "7")]
        pub show_name_card_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UpdatePlayerShowNameCardListRsp {
        #[prost(uint32, repeated, tag = "4")]
        pub show_name_card_id_list: Vec<u32>,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetFriendRemarkNameReq {
        #[prost(string, tag = "3")]
        pub remark_name: String,
        #[prost(uint32, tag = "8")]
        pub uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetFriendRemarkNameRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(string, tag = "6")]
        pub remark_name: String,
        #[prost(bool, tag = "9")]
        pub is_clear_remark: bool,
        #[prost(uint32, tag = "12")]
        pub uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetFriendShowAvatarInfoReq {
        #[prost(uint32, tag = "9")]
        pub uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetFriendShowAvatarInfoRsp {
        #[prost(message, repeated, tag = "1")]
        pub avatars: Vec<ShowAvatarInfo>,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ShowAvatarInfo {
        #[prost(uint32, tag = "1")]
        pub avatar_id: u32,
        #[prost(map = "uint32, message", tag = "2")]
        pub properties: std::collections::HashMap<u32, super::PlayerProperty>,
        #[prost(uint32, repeated, tag = "3")]
        pub talents: Vec<u32>,
        #[prost(map = "uint32, float", tag = "4")]
        pub fight_properties: std::collections::HashMap<u32, f32>,
        #[prost(uint32, tag = "5")]
        pub skill_depot: u32,
        #[prost(uint32, repeated, tag = "7")]
        pub inherent: Vec<u32>,
        #[prost(map = "uint32, uint32", tag = "8")]
        pub skill_levels: std::collections::HashMap<u32, u32>,
        #[prost(map = "uint32, uint32", tag = "9")]
        pub extra_levels: std::collections::HashMap<u32, u32>,
        #[prost(uint64, tag = "15")]
        pub guid: u64,
        #[prost(uint32, repeated, tag = "17")]
        pub special: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MapMarkPoint {
        #[prost(uint32, tag = "1")]
        pub scene_id: u32,
        #[prost(string, tag = "2")]
        pub name: String,
        #[prost(message, optional, tag = "3")]
        pub pos: Option<Vector>,
        #[prost(int32, tag = "4")]
        pub point_type: i32,
        #[prost(uint32, tag = "5")]
        pub monster_id: u32,
        #[prost(int32, tag = "6")]
        pub from_type: i32,
        #[prost(uint32, tag = "7")]
        pub quest_id: u32,
        #[prost(uint32, tag = "8")]
        pub map_layer_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MarkMapReq {
        #[prost(message, optional, tag = "5")]
        pub mark: Option<MapMarkPoint>,
        #[prost(int32, tag = "11")]
        pub op: i32,
        #[prost(message, optional, tag = "14")]
        pub old_mark: Option<MapMarkPoint>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MarkMapRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "15")]
        pub mark_list: Vec<MapMarkPoint>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AllMarkPointNotify {
        #[prost(message, repeated, tag = "13")]
        pub mark_list: Vec<MapMarkPoint>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetOpenStateReq {
        #[prost(uint32, tag = "14")]
        pub key: u32,
        #[prost(uint32, tag = "15")]
        pub value: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetOpenStateRsp {
        #[prost(uint32, tag = "1")]
        pub key: u32,
        #[prost(uint32, tag = "2")]
        pub value: u32,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct OpenStateChangeNotify {
        #[prost(map = "uint32, uint32", tag = "2")]
        pub open_state_map: std::collections::HashMap<u32, u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetDailyDungeonEntryInfoReq {
        #[prost(uint32, tag = "7")]
        pub scene_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetDailyDungeonEntryInfoRsp {
        #[prost(message, repeated, tag = "7")]
        pub daily_dungeon_info_list: Vec<DailyDungeonEntryInfo>,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DailyDungeonEntryInfo {
        #[prost(message, optional, tag = "2")]
        pub recommend_dungeon_entry_info: Option<super::maps::DungeonEntry>,
        #[prost(bool, tag = "5")]
        pub is_open: bool,
        #[prost(bool, tag = "6")]
        pub is_quick_open: bool,
        #[prost(uint32, tag = "7")]
        pub recommend_dungeon_id: u32,
        #[prost(uint32, tag = "10")]
        pub dungeon_entry_config_id: u32,
        #[prost(uint32, tag = "11")]
        pub dungeon_entry_id: u32,
        #[prost(uint32, repeated, tag = "12")]
        pub daily_dungeon_id_list: Vec<u32>,
        #[prost(bool, tag = "13")]
        pub is_unlocked: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetAllSceneGalleryInfoRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarWearFlycloakReq {
        #[prost(uint64, repeated, tag = "4")]
        pub avatar_guid_list: Vec<u64>,
        #[prost(uint32, tag = "8")]
        pub flycloak_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarWearFlycloakRsp {
        #[prost(uint64, repeated, tag = "5")]
        pub fail_avatar_guid_list: Vec<u64>,
        #[prost(uint32, tag = "6")]
        pub flycloak_id: u32,
        #[prost(uint64, repeated, tag = "13")]
        pub avatar_guid_list: Vec<u64>,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarFlycloakChangeNotify {
        #[prost(uint64, repeated, tag = "10")]
        pub avatar_guid_list: Vec<u64>,
        #[prost(uint32, tag = "12")]
        pub flycloak_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarGainFlycloakNotify {
        #[prost(uint32, tag = "15")]
        pub flycloak_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarChangeCostumeReq {
        #[prost(uint32, tag = "2")]
        pub costume_id: u32,
        #[prost(uint64, tag = "6")]
        pub avatar_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarChangeCostumeRsp {
        #[prost(uint32, tag = "2")]
        pub costume_id: u32,
        #[prost(uint64, tag = "10")]
        pub avatar_guid: u64,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarGainCostumeNotify {
        #[prost(uint32, tag = "7")]
        pub costume_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ChangeTeamNameReq {
        #[prost(int32, tag = "4")]
        pub team_id: i32,
        #[prost(string, tag = "8")]
        pub team_name: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ChangeTeamNameRsp {
        #[prost(int32, tag = "4")]
        pub team_id: i32,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(string, tag = "11")]
        pub team_name: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarTeamUpdateNotify {
        #[prost(map = "uint32, message", tag = "13")]
        pub avatar_team_map: std::collections::HashMap<u32, super::AvatarTeamProbe>,
        #[prost(uint64, repeated, tag = "15")]
        pub temp_avatar_guid_list: Vec<u64>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ChooseCurAvatarTeamReq {
        #[prost(uint32, tag = "15")]
        pub team_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ChooseCurAvatarTeamRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub cur_team_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DelBackupAvatarTeamReq {
        #[prost(uint32, tag = "5")]
        pub backup_avatar_team_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DelBackupAvatarTeamRsp {
        #[prost(uint32, tag = "1")]
        pub backup_avatar_team_id: u32,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UnlockAvatarTalentReq {
        #[prost(uint32, tag = "11")]
        pub talent_id: u32,
        #[prost(uint64, tag = "15")]
        pub avatar_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UnlockAvatarTalentRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "3")]
        pub talent_id: u32,
        #[prost(uint64, tag = "14")]
        pub avatar_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarUnlockTalentNotify {
        #[prost(uint32, tag = "4")]
        pub entity_id: u32,
        #[prost(uint64, tag = "5")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "10")]
        pub talent_id: u32,
        #[prost(uint32, tag = "14")]
        pub skill_depot_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarSkillUpgradeReq {
        #[prost(uint64, tag = "2")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "4")]
        pub old_level: u32,
        #[prost(uint32, tag = "13")]
        pub avatar_skill_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarSkillUpgradeRsp {
        #[prost(uint32, tag = "4")]
        pub cur_level: u32,
        #[prost(uint32, tag = "5")]
        pub old_level: u32,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub avatar_skill_id: u32,
        #[prost(uint64, tag = "14")]
        pub avatar_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarSkillChangeNotify {
        #[prost(uint32, tag = "1")]
        pub old_level: u32,
        #[prost(uint32, tag = "2")]
        pub avatar_skill_id: u32,
        #[prost(uint64, tag = "8")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "11")]
        pub skill_depot_id: u32,
        #[prost(uint32, tag = "14")]
        pub cur_level: u32,
        #[prost(uint32, tag = "15")]
        pub entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetEquipLockStateReq {
        #[prost(bool, tag = "1")]
        pub is_locked: bool,
        #[prost(uint64, tag = "11")]
        pub target_equip_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetEquipLockStateRsp {
        #[prost(uint64, tag = "6")]
        pub target_equip_guid: u64,
        #[prost(bool, tag = "7")]
        pub is_locked: bool,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetEquipLockStateBatchReq {
        #[prost(bool, tag = "4")]
        pub is_locked: bool,
        #[prost(uint64, repeated, tag = "14")]
        pub equip_guid_list: Vec<u64>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetEquipLockStateBatchRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(bool, tag = "6")]
        pub is_locked: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetSlotData {
        #[prost(int32, tag = "5")]
        pub tag: i32,
        #[prost(uint32, tag = "6")]
        pub material_id: u32,
        #[prost(bool, tag = "7")]
        pub is_active: bool,
        #[prost(uint32, tag = "10")]
        pub cd_over_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetWidgetSlotRsp {
        #[prost(message, repeated, tag = "7")]
        pub slot_list: Vec<WidgetSlotData>,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetWidgetSlotReq {
        #[prost(int32, repeated, tag = "5")]
        pub tag_list: Vec<i32>,
        #[prost(uint32, tag = "8")]
        pub material_id: u32,
        #[prost(int32, tag = "12")]
        pub op: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetWidgetSlotRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(int32, tag = "6")]
        pub op: i32,
        #[prost(int32, repeated, tag = "7")]
        pub tag_list: Vec<i32>,
        #[prost(uint32, tag = "8")]
        pub material_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetSlotChangeNotify {
        #[prost(message, optional, tag = "2")]
        pub slot: Option<WidgetSlotData>,
        #[prost(int32, tag = "7")]
        pub op: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetCreateLocationInfo {
        #[prost(message, optional, tag = "9")]
        pub rot: Option<Vector>,
        #[prost(message, optional, tag = "11")]
        pub pos: Option<Vector>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetCreatorInfo {
        #[prost(uint32, tag = "3")]
        pub entity_id: u32,
        #[prost(message, optional, tag = "5")]
        pub location_info: Option<WidgetCreateLocationInfo>,
        #[prost(int32, tag = "11")]
        pub op_type: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QuickUseWidgetReq {
        #[prost(uint32, tag = "433")]
        pub quick_id: u32,
        #[prost(bool, tag = "643")]
        pub is_force_ignore_cd: bool,
        #[prost(message, optional, tag = "598")]
        pub creator_info: Option<WidgetCreatorInfo>,
        #[prost(message, optional, tag = "940")]
        pub location_info: Option<WidgetCreateLocationInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QuickUseWidgetRsp {
        #[prost(uint32, tag = "3")]
        pub quick_id: u32,
        #[prost(uint32, tag = "7")]
        pub material_id: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetWidgetQuickSlotListRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "14")]
        pub material_id_list: Vec<u32>,
        #[prost(uint32, tag = "15")]
        pub current_slot_num: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetWidgetQuickSlotListReq {
        #[prost(uint32, tag = "11")]
        pub current_slot_num: u32,
        #[prost(uint32, repeated, tag = "12")]
        pub material_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetWidgetQuickSlotListRsp {
        #[prost(uint32, tag = "1")]
        pub current_slot_num: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "14")]
        pub material_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct LunchBoxData {
        #[prost(map = "uint32, uint32", tag = "12")]
        pub slot_material_map: std::collections::HashMap<u32, u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AllWidgetDataNotify {
        #[prost(uint32, repeated, tag = "8")]
        pub background_active_widget_list: Vec<u32>,
        #[prost(message, repeated, tag = "9")]
        pub anchor_point_list: Vec<AnchorPointData>,
        #[prost(message, optional, tag = "11")]
        pub lunch_box_data: Option<LunchBoxData>,
        #[prost(message, repeated, tag = "12")]
        pub slot_list: Vec<WidgetSlotData>,
        #[prost(message, repeated, tag = "974")]
        pub widget_setting_list: Vec<Uint32Pair>,
        #[prost(uint32, tag = "1152")]
        pub current_slot_num: u32,
        #[prost(uint32, repeated, tag = "1318")]
        pub material_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ChatEmojiCollectionData {
        #[prost(uint32, repeated, tag = "1")]
        pub id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "2")]
        pub secondary_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetChatEmojiCollectionRsp {
        #[prost(message, optional, tag = "1")]
        pub chat_emoji_collection_data: Option<ChatEmojiCollectionData>,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetChatEmojiCollectionReq {
        #[prost(message, optional, tag = "10")]
        pub chat_emoji_collection_data: Option<ChatEmojiCollectionData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ForgeGetQueueDataRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "2")]
        pub max_queue_num: u32,
        #[prost(map = "uint32, message", tag = "8")]
        pub forge_queue_map: std::collections::HashMap<u32, ForgeQueueData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetActivityInfoReq {
        #[prost(uint32, repeated, tag = "5")]
        pub activity_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetActivityInfoRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarFetterLevelRewardReq {
        #[prost(uint32, tag = "6")]
        pub fetter_level: u32,
        #[prost(uint64, tag = "7")]
        pub avatar_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarFetterLevelRewardRsp {
        #[prost(uint32, tag = "1")]
        pub reward_id: u32,
        #[prost(uint32, tag = "2")]
        pub fetter_level: u32,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint64, tag = "7")]
        pub avatar_guid: u64,
        #[prost(uint32, repeated, tag = "9")]
        pub reward_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakePlayerLevelRewardReq {
        #[prost(uint32, tag = "7")]
        pub level: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakePlayerLevelRewardRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, tag = "5")]
        pub level: u32,
        #[prost(uint32, tag = "14")]
        pub reward_id: u32,
    }

    pub const ACHIEVEMENT_ALL_DATA_NOTIFY: u16 = 21512;
    pub const ACHIEVEMENT_UPDATE_NOTIFY: u16 = 29588;
    pub const ACHIEVEMENT_ID_LIST_REQ: u16 = 25973;
    pub const TAKE_ACHIEVEMENT_REWARD_RSP: u16 = 3685;
    pub const ACHIEVEMENT_REQ: u16 = 22499;
    pub const TAKE_ACHIEVEMENT_GOAL_REWARD_RSP: u16 = 1005;

    #[derive(Clone, PartialEq, Message)]
    pub struct AchievementProto {
        #[prost(int32, tag = "2")]
        pub status: i32,
        #[prost(uint32, tag = "3")]
        pub id: u32,
        #[prost(uint32, tag = "7")]
        pub cur_progress: u32,
        #[prost(uint32, tag = "10")]
        pub finish_timestamp: u32,
        #[prost(uint32, tag = "12")]
        pub total_progress: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AchievementAllDataNotify {
        #[prost(message, repeated, tag = "5")]
        pub achievement_list: Vec<AchievementProto>,
        #[prost(uint32, repeated, tag = "6")]
        pub reward_taken_goal_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AchievementUpdateNotify {
        #[prost(message, repeated, tag = "13")]
        pub achievement_list: Vec<AchievementProto>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AchievementIdListReq {
        #[prost(uint32, repeated, tag = "14")]
        pub id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeAchievementRewardRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "11")]
        pub id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AchievementReq {
        #[prost(uint32, repeated, tag = "6")]
        pub id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeAchievementGoalRewardRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "8")]
        pub id_list: Vec<u32>,
    }

    pub const CODEX_DATA_UPDATE_NOTIFY: u16 = 9710;
    pub const VIEW_CODEX_REQ: u16 = 25979;
    pub const VIEW_CODEX_RSP: u16 = 23024;
    pub const QUERY_CODEX_MONSTER_BE_KILLED_NUM_REQ: u16 = 25459;
    pub const QUERY_CODEX_MONSTER_BE_KILLED_NUM_RSP: u16 = 8915;
    pub const PUSH_TIPS_READ_FINISH_REQ: u16 = 4611;
    pub const PUSH_TIPS_READ_FINISH_RSP: u16 = 3871;

    #[derive(Clone, PartialEq, Message)]
    pub struct FullCodexTypeData {
        #[prost(int32, tag = "2")]
        pub r#type: i32,
        #[prost(uint32, repeated, tag = "4")]
        pub codex_id_list: Vec<u32>,
        #[prost(bool, repeated, tag = "5")]
        pub have_viewed_list: Vec<bool>,
        #[prost(map = "uint32, uint32", tag = "15")]
        pub weapon_max_promote_level_map: std::collections::HashMap<u32, u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ViewCodexReq {
        #[prost(message, repeated, tag = "7")]
        pub type_data_list: Vec<FullCodexTypeData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ViewCodexRsp {
        #[prost(uint32, repeated, tag = "3")]
        pub codex_entry_id_list: Vec<u32>,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "6")]
        pub codex_config_id_list: Vec<u32>,
        #[prost(message, repeated, tag = "9")]
        pub type_data_list: Vec<FullCodexTypeData>,
        #[prost(uint32, repeated, tag = "13")]
        pub recent_viewed_pushtips_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QueryCodexMonsterBeKilledNumReq {
        #[prost(uint32, repeated, tag = "8")]
        pub codex_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QueryCodexMonsterBeKilledNumRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "8")]
        pub query_entry_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "10")]
        pub query_config_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "12")]
        pub codex_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PushTipsReadFinishReq {
        #[prost(uint32, tag = "4")]
        pub push_tips_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PushTipsReadFinishRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "4")]
        pub push_tips_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct OwnedCatalog {
        #[prost(message, repeated, tag = "1")]
        pub entries: Vec<OwnedEntry>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct OwnedEntry {
        #[prost(uint32, tag = "1")]
        pub id: u32,
    }

    pub const COOK_DATA_NOTIFY: u16 = 29046;
    pub const FORGE_DATA_NOTIFY: u16 = 20871;

    #[derive(Clone, PartialEq, Message)]
    pub struct CookRecipeData {
        #[prost(uint32, tag = "7")]
        pub recipe_id: u32,
        #[prost(uint32, tag = "14")]
        pub proficiency: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CookDataNotify {
        #[prost(uint32, tag = "2")]
        pub grade: u32,
        #[prost(message, repeated, tag = "13")]
        pub recipe_data_list: Vec<CookRecipeData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ForgeDataNotify {
        #[prost(uint32, repeated, tag = "5")]
        pub forge_id_list: Vec<u32>,
        #[prost(uint32, tag = "6")]
        pub max_queue_num: u32,
        #[prost(map = "uint32, message", tag = "14")]
        pub forge_queue_map: std::collections::HashMap<u32, ForgeQueueData>,
    }

    pub const USE_WIDGET_CREATE_GADGET_REQ: u16 = 8557;
    pub const USE_WIDGET_CREATE_GADGET_RSP: u16 = 29719;
    pub const USE_WIDGET_RETRACT_GADGET_REQ: u16 = 25236;
    pub const USE_WIDGET_RETRACT_GADGET_RSP: u16 = 25516;
    pub const WIDGET_GADGET_ALL_DATA_NOTIFY: u16 = 21369;
    pub const WIDGET_GADGET_DATA_NOTIFY: u16 = 3558;
    pub const WIDGET_GADGET_DESTROY_NOTIFY: u16 = 7277;
    pub const WIDGET_DO_BAG_REQ: u16 = 6550;
    pub const WIDGET_DO_BAG_RSP: u16 = 9154;
    pub const CHANGE_WIDGET_BACKGROUND_ACTIVE_STATE_REQ: u16 = 7447;
    pub const CHANGE_WIDGET_BACKGROUND_ACTIVE_STATE_RSP: u16 = 28288;
    pub const ALL_WIDGET_BACKGROUND_ACTIVE_STATE_NOTIFY: u16 = 6391;
    pub const SET_UP_LUNCH_BOX_WIDGET_REQ: u16 = 24753;
    pub const SET_UP_LUNCH_BOX_WIDGET_RSP: u16 = 21798;
    pub const WIDGET_QUICK_HIT_TREE_REQ: u16 = 2490;
    pub const WIDGET_QUICK_HIT_TREE_RSP: u16 = 29637;
    pub const WIDGET_CAPTURE_ANIMAL_REQ: u16 = 1902;
    pub const WIDGET_CAPTURE_ANIMAL_RSP: u16 = 3643;
    pub const WIDGET_COOL_DOWN_NOTIFY: u16 = 28979;
    pub const WIDGET_ACTIVE_CHANGE_NOTIFY: u16 = 8220;

    #[derive(Clone, PartialEq, Message)]
    pub struct UseWidgetCreateGadgetReq {
        #[prost(message, optional, tag = "4")]
        pub pos: Option<Vector>,
        #[prost(uint32, tag = "9")]
        pub material_id: u32,
        #[prost(message, optional, tag = "10")]
        pub rot: Option<Vector>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UseWidgetCreateGadgetRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "10")]
        pub material_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UseWidgetRetractGadgetReq {
        #[prost(uint32, tag = "12")]
        pub entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UseWidgetRetractGadgetRsp {
        #[prost(uint32, tag = "10")]
        pub entity_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetGadgetData {
        #[prost(uint32, tag = "3")]
        pub gadget_id: u32,
        #[prost(uint32, repeated, tag = "10")]
        pub gadget_entity_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetGadgetAllDataNotify {
        #[prost(message, repeated, tag = "6")]
        pub widget_gadget_data: Vec<WidgetGadgetData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetGadgetDataNotify {
        #[prost(message, optional, tag = "4")]
        pub widget_gadget_data: Option<WidgetGadgetData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetGadgetDestroyNotify {
        #[prost(uint32, tag = "5")]
        pub entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetDoBagReq {
        #[prost(uint32, tag = "7")]
        pub material_id: u32,
        #[prost(message, optional, tag = "130")]
        pub location_info: Option<WidgetCreateLocationInfo>,
        #[prost(message, optional, tag = "922")]
        pub widget_creator_info: Option<WidgetCreatorInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetDoBagRsp {
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(uint32, tag = "13")]
        pub material_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ChangeWidgetBackgroundActiveStateReq {
        #[prost(uint32, tag = "1")]
        pub material_id: u32,
        #[prost(bool, tag = "13")]
        pub is_active: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ChangeWidgetBackgroundActiveStateRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, tag = "10")]
        pub material_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AllWidgetBackgroundActiveStateNotify {
        #[prost(uint32, repeated, tag = "9")]
        pub background_active_widget_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetUpLunchBoxWidgetReq {
        #[prost(message, optional, tag = "1")]
        pub lunch_box_data: Option<LunchBoxData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetUpLunchBoxWidgetRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(message, optional, tag = "9")]
        pub lunch_box_data: Option<LunchBoxData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HitTreeInfo {
        #[prost(uint32, tag = "9")]
        pub tree_type: u32,
        #[prost(message, optional, tag = "15")]
        pub tree_pos: Option<Vector>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetQuickHitTreeReq {
        #[prost(message, repeated, tag = "9")]
        pub hit_tree_info_list: Vec<HitTreeInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetQuickHitTreeRsp {
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetCaptureAnimalReq {
        #[prost(uint32, tag = "2")]
        pub material_id: u32,
        #[prost(message, optional, tag = "6")]
        pub pos: Option<Vector>,
        #[prost(uint32, tag = "12")]
        pub entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetCaptureAnimalRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub entity_id: u32,
        #[prost(uint32, tag = "10")]
        pub material_id: u32,
        #[prost(message, optional, tag = "11")]
        pub pos: Option<Vector>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetCoolDownData {
        #[prost(bool, tag = "3")]
        pub is_success: bool,
        #[prost(uint32, tag = "6")]
        pub id: u32,
        #[prost(uint64, tag = "8")]
        pub cool_down_time: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetCoolDownNotify {
        #[prost(message, repeated, tag = "4")]
        pub group_cool_down_data_list: Vec<WidgetCoolDownData>,
        #[prost(message, repeated, tag = "13")]
        pub normal_cool_down_data_list: Vec<WidgetCoolDownData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetActiveChangeNotify {
        #[prost(message, repeated, tag = "1")]
        pub widget_data_list: Vec<WidgetSlotData>,
    }

    pub const GET_FRIEND_SHOW_NAME_CARD_INFO_REQ: u16 = 20726;
    pub const GET_FRIEND_SHOW_NAME_CARD_INFO_RSP: u16 = 25630;
    pub const GET_BEYOND_PLAYER_SOCIAL_INFO_REQ: u16 = 26590;
    pub const GET_BEYOND_PLAYER_SOCIAL_INFO_RSP: u16 = 28309;

    #[derive(Clone, PartialEq, Message)]
    pub struct GetFriendShowNameCardInfoReq {
        #[prost(uint32, tag = "13")]
        pub uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetFriendShowNameCardInfoRsp {
        #[prost(uint32, tag = "3")]
        pub uid: u32,
        #[prost(uint32, repeated, tag = "5")]
        pub show_name_card_id_list: Vec<u32>,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetBeyondPlayerSocialInfoReq {
        #[prost(uint32, repeated, tag = "1")]
        pub player_uid_list: Vec<u32>,
        #[prost(uint32, tag = "9")]
        pub param: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondPlayerSocialInfo {
        #[prost(uint32, tag = "1")]
        pub uid: u32,
        #[prost(uint32, tag = "2")]
        pub beyond_player_level: u32,
        #[prost(string, tag = "4")]
        pub nickname: String,
        #[prost(string, tag = "5")]
        pub signature: String,
        #[prost(uint32, tag = "8")]
        pub total_achievement_value: u32,
        #[prost(bool, tag = "11")]
        pub is_enabled_beyond: bool,
        #[prost(uint32, tag = "18")]
        pub name_card_id: u32,
        #[prost(bool, tag = "21")]
        pub is_active_beyond: bool,
        #[prost(message, optional, tag = "23")]
        pub profile_picture: Option<ProfilePicture>,
        #[prost(bool, tag = "28")]
        pub is_open_beyond: bool,
        #[prost(bool, tag = "29")]
        pub is_enabled: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetBeyondPlayerSocialInfoRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "2")]
        pub beyond_player_social_info_list: Vec<BeyondPlayerSocialInfo>,
        #[prost(uint32, repeated, tag = "3")]
        pub invalid_player_uid_list: Vec<u32>,
        #[prost(uint32, tag = "15")]
        pub param: u32,
    }

    pub const CHANGE_GAME_TIME_REQ: u16 = 25531;
    pub const CHANGE_GAME_TIME_RSP: u16 = 25738;
    pub const PLAYER_GAME_TIME_NOTIFY: u16 = 8735;
    pub const ADJUST_WORLD_LEVEL_REQ: u16 = 25596;
    pub const ADJUST_WORLD_LEVEL_RSP: u16 = 22223;
    pub const SCENE_WEATHER_FORCAST_REQ: u16 = 197;
    pub const SCENE_WEATHER_FORCAST_RSP: u16 = 167;
    pub const PLAYER_SET_PAUSE_REQ: u16 = 4867;
    pub const GET_INVESTIGATION_MONSTER_REQ: u16 = 1587;
    pub const GET_INVESTIGATION_MONSTER_RSP: u16 = 5639;
    pub const SET_PLAYER_PROP_REQ: u16 = 6468;

    #[derive(Clone, PartialEq, Message)]
    pub struct ChangeGameTimeReq {
        #[prost(uint32, tag = "2")]
        pub game_time: u32,
        #[prost(bool, tag = "9")]
        pub is_force_set: bool,
        #[prost(uint32, tag = "15")]
        pub extra_days: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ChangeGameTimeRsp {
        #[prost(uint32, tag = "8")]
        pub extra_days: u32,
        #[prost(uint32, tag = "9")]
        pub cur_game_time: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerGameTimeNotify {
        #[prost(uint32, tag = "8")]
        pub uid: u32,
        #[prost(bool, tag = "12")]
        pub is_home: bool,
        #[prost(uint32, tag = "13")]
        pub game_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AdjustWorldLevelReq {
        #[prost(uint32, tag = "12")]
        pub cur_world_level: u32,
        #[prost(uint32, tag = "13")]
        pub expect_world_level: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AdjustWorldLevelRsp {
        #[prost(uint32, tag = "3")]
        pub after_world_level: u32,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub cd_over_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SceneWeatherForcastReq {
        #[prost(uint32, tag = "1")]
        pub weather_area_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SceneWeatherForcastRsp {
        #[prost(uint64, tag = "8")]
        pub next_climate_time: u64,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "15")]
        pub forcast_climate_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerSetPauseReq {
        #[prost(bool, tag = "4")]
        pub is_paused: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetInvestigationMonsterReq {
        #[prost(bool, tag = "3")]
        pub is_for_mark: bool,
        #[prost(uint32, repeated, tag = "7")]
        pub city_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct InvestigationMonsterConfig {
        #[prost(uint32, tag = "9")]
        pub scene_id: u32,
        #[prost(uint32, tag = "10")]
        pub monster_id: u32,
        #[prost(uint32, tag = "13")]
        pub group_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct InvestigationMonsterDetail {
        #[prost(message, optional, tag = "1")]
        pub pos: Option<Vector>,
        #[prost(uint32, tag = "2")]
        pub level: u32,
        #[prost(uint32, tag = "3")]
        pub config_id: u32,
        #[prost(uint32, tag = "4")]
        pub entry_id: u32,
        #[prost(bool, tag = "5")]
        pub is_active_investigation: bool,
        #[prost(bool, tag = "6")]
        pub is_alive: bool,
        #[prost(uint32, tag = "8")]
        pub investigation_config_id: u32,
        #[prost(message, optional, tag = "9")]
        pub monster_config: Option<InvestigationMonsterConfig>,
        #[prost(uint32, tag = "10")]
        pub resin: u32,
        #[prost(uint32, tag = "11")]
        pub map_layer_id: u32,
        #[prost(uint32, tag = "13")]
        pub next_refresh_time: u32,
        #[prost(bool, tag = "14")]
        pub is_enabled_investigation: bool,
        #[prost(uint32, tag = "15")]
        pub investigation_entry_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct InvestigationMonster {
        #[prost(uint32, tag = "1")]
        pub id: u32,
        #[prost(int32, tag = "11")]
        pub lock_state: i32,
        #[prost(uint32, tag = "13")]
        pub city_id: u32,
        #[prost(message, repeated, tag = "1409")]
        pub investigation_monster_detail_list: Vec<InvestigationMonsterDetail>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetInvestigationMonsterRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(bool, tag = "12")]
        pub is_for_mark: bool,
        #[prost(message, repeated, tag = "14")]
        pub monster_list: Vec<InvestigationMonster>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetPlayerPropReq {
        #[prost(message, repeated, tag = "6")]
        pub prop_list: Vec<super::PlayerProperty>,
    }

    pub const PLAYER_COOK_ARGS_REQ: u16 = 28115;
    pub const PLAYER_COOK_ARGS_RSP: u16 = 27176;
    pub const PLAYER_COOK_REQ: u16 = 23535;
    pub const PLAYER_COOK_RSP: u16 = 28296;
    pub const FORGE_START_REQ: u16 = 25994;
    pub const FORGE_START_RSP: u16 = 27837;
    pub const FORGE_QUEUE_MANIPULATE_REQ: u16 = 380;
    pub const FORGE_QUEUE_MANIPULATE_RSP: u16 = 2825;
    pub const FORGE_QUEUE_DATA_NOTIFY: u16 = 5385;
    pub const COMBINE_FORMULA_DATA_NOTIFY: u16 = 7319;
    pub const COMBINE_DATA_NOTIFY: u16 = 346;
    pub const CLIENT_MULTI_LIST_NOTIFY: u16 = 22340;
    pub const COMBINE_REQ: u16 = 1872;
    pub const COMBINE_RSP: u16 = 6039;
    pub const COMPOUND_DATA_NOTIFY: u16 = 22260;
    pub const PLAYER_COMPOUND_MATERIAL_REQ: u16 = 29969;
    pub const PLAYER_COMPOUND_MATERIAL_RSP: u16 = 21864;
    pub const TAKE_COMPOUND_OUTPUT_REQ: u16 = 5381;
    pub const TAKE_COMPOUND_OUTPUT_RSP: u16 = 22691;

    #[derive(Clone, PartialEq, Message)]
    pub struct ItemParam {
        #[prost(uint32, tag = "1")]
        pub item_id: u32,
        #[prost(uint32, tag = "2")]
        pub count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ItemHint {
        #[prost(uint32, tag = "1")]
        pub item_id: u32,
        #[prost(uint32, tag = "2")]
        pub count: u32,
        #[prost(bool, tag = "3")]
        pub is_new: bool,
        #[prost(uint64, tag = "4")]
        pub guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerCookArgsReq {
        #[prost(uint32, tag = "7")]
        pub recipe_id: u32,
        #[prost(uint32, tag = "8")]
        pub assist_avatar: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerCookArgsRsp {
        #[prost(float, tag = "8")]
        pub qte_range_ratio: f32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerCookReq {
        #[prost(uint32, tag = "1")]
        pub player_config_id: u32,
        #[prost(uint32, tag = "2")]
        pub recipe_id: u32,
        #[prost(uint32, tag = "3")]
        pub assist_avatar: u32,
        #[prost(uint32, tag = "6")]
        pub qte_quality: u32,
        #[prost(uint32, tag = "7")]
        pub cook_count: u32,
        #[prost(uint32, tag = "8")]
        pub player_entry_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerCookRsp {
        #[prost(message, optional, tag = "1")]
        pub recipe_data: Option<CookRecipeData>,
        #[prost(message, repeated, tag = "3")]
        pub extral_item_list: Vec<ItemParam>,
        #[prost(uint32, tag = "4")]
        pub cook_count: u32,
        #[prost(uint32, tag = "9")]
        pub qte_quality: u32,
        #[prost(message, repeated, tag = "12")]
        pub item_list: Vec<ItemParam>,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ForgeStartReq {
        #[prost(uint32, tag = "5")]
        pub forge_id: u32,
        #[prost(uint32, tag = "7")]
        pub forge_count: u32,
        #[prost(uint32, tag = "10")]
        pub avatar_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ForgeStartRsp {
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ForgeQueueData {
        #[prost(uint32, tag = "5")]
        pub finish_count: u32,
        #[prost(uint32, tag = "6")]
        pub forge_id: u32,
        #[prost(uint32, tag = "8")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "9")]
        pub next_finish_timestamp: u32,
        #[prost(uint32, tag = "10")]
        pub total_finish_timestamp: u32,
        #[prost(uint32, tag = "11")]
        pub queue_id: u32,
        #[prost(uint32, tag = "12")]
        pub unfinish_count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ForgeQueueDataNotify {
        #[prost(uint32, repeated, tag = "1")]
        pub removed_forge_queue_list: Vec<u32>,
        #[prost(map = "uint32, message", tag = "12")]
        pub forge_queue_map: std::collections::HashMap<u32, ForgeQueueData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ForgeQueueManipulateReq {
        #[prost(int32, tag = "2")]
        pub manipulate_type: i32,
        #[prost(uint32, tag = "3")]
        pub forge_queue_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ForgeQueueManipulateRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "2")]
        pub item_param_list: Vec<ItemHint>,
        #[prost(int32, tag = "4")]
        pub manipulate_type: i32,
        #[prost(message, repeated, tag = "12")]
        pub take_item_param_list: Vec<ItemHint>,
        #[prost(message, repeated, tag = "15")]
        pub forge_data_list: Vec<ItemHint>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CombineFormulaDataNotify {
        #[prost(uint32, tag = "1")]
        pub combine_id: u32,
        #[prost(bool, tag = "2")]
        pub is_locked: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CombineDataNotify {
        #[prost(uint32, repeated, tag = "13")]
        pub combine_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ClientMultiListNotify {
        #[prost(uint32, repeated, tag = "6")]
        pub multi_config_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "11")]
        pub multi_entry_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CombineReq {
        #[prost(uint32, tag = "8")]
        pub combine_count: u32,
        #[prost(uint64, tag = "9")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "15")]
        pub combine_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CombineRsp {
        #[prost(message, repeated, tag = "1")]
        pub absolute_result_item_list: Vec<ItemParam>,
        #[prost(uint64, tag = "2")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "3")]
        pub combine_id: u32,
        #[prost(message, repeated, tag = "5")]
        pub total_return_item_list: Vec<ItemParam>,
        #[prost(message, repeated, tag = "6")]
        pub total_random_item_list: Vec<ItemParam>,
        #[prost(message, repeated, tag = "7")]
        pub result_item_list: Vec<ItemParam>,
        #[prost(message, repeated, tag = "8")]
        pub total_extra_item_list: Vec<ItemParam>,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "12")]
        pub cost_item_list: Vec<ItemParam>,
        #[prost(uint32, tag = "14")]
        pub combine_count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CompoundQueueData {
        #[prost(uint32, tag = "1")]
        pub compound_entry_id: u32,
        #[prost(uint32, tag = "4")]
        pub compound_id: u32,
        #[prost(uint32, tag = "6")]
        pub compound_group_id: u32,
        #[prost(uint32, tag = "13")]
        pub compound_config_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CompoundDataNotify {
        #[prost(uint32, repeated, tag = "8")]
        pub unlock_compound_list: Vec<u32>,
        #[prost(message, repeated, tag = "12")]
        pub compound_que_data_list: Vec<CompoundQueueData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerCompoundMaterialReq {
        #[prost(uint32, tag = "7")]
        pub compound_id: u32,
        #[prost(uint32, tag = "10")]
        pub count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerCompoundMaterialRsp {
        #[prost(message, optional, tag = "3")]
        pub compound_que_data: Option<CompoundQueueData>,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeCompoundOutputReq {
        #[prost(uint32, tag = "2")]
        pub compound_id: u32,
        #[prost(bool, tag = "11")]
        pub is_claim_all: bool,
        #[prost(uint32, tag = "15")]
        pub compound_group_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeCompoundOutputRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(int32, repeated, tag = "10")]
        pub take_delta_list: Vec<i32>,
        #[prost(message, repeated, tag = "12")]
        pub item_list: Vec<ItemParam>,
    }

    pub const AVATAR_UPGRADE_REQ: u16 = 5013;
    pub const AVATAR_UPGRADE_RSP: u16 = 5826;
    pub const AVATAR_PROMOTE_REQ: u16 = 4463;
    pub const AVATAR_PROMOTE_RSP: u16 = 26112;
    pub const AVATAR_PROMOTE_GET_REWARD_REQ: u16 = 29627;
    pub const AVATAR_PROMOTE_GET_REWARD_RSP: u16 = 7566;
    pub const WEAPON_UPGRADE_REQ: u16 = 22721;
    pub const WEAPON_UPGRADE_RSP: u16 = 26573;
    pub const WEAPON_PROMOTE_REQ: u16 = 9977;
    pub const WEAPON_PROMOTE_RSP: u16 = 7215;
    pub const WEAPON_AWAKEN_REQ: u16 = 22954;
    pub const WEAPON_AWAKEN_RSP: u16 = 20400;
    pub const RELIQUARY_UPGRADE_REQ: u16 = 5510;
    pub const RELIQUARY_UPGRADE_RSP: u16 = 26180;

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarUpgradeReq {
        #[prost(uint64, tag = "6")]
        pub avatar_guid: u64,
        #[prost(message, repeated, tag = "8")]
        pub item_param_list: Vec<ItemParam>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarUpgradeRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "6")]
        pub cur_level: u32,
        #[prost(uint64, tag = "9")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "15")]
        pub old_level: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarPromoteReq {
        #[prost(uint64, tag = "8")]
        pub guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarPromoteRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint64, tag = "12")]
        pub guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarPromoteGetRewardReq {
        #[prost(uint64, tag = "6")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "15")]
        pub promote_level: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarPromoteGetRewardRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "2")]
        pub reward_id: u32,
        #[prost(uint32, tag = "5")]
        pub promote_level: u32,
        #[prost(uint64, tag = "9")]
        pub avatar_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WeaponUpgradeReq {
        #[prost(uint64, repeated, tag = "5")]
        pub food_weapon_guid_list: Vec<u64>,
        #[prost(message, repeated, tag = "8")]
        pub item_param_list: Vec<ItemParam>,
        #[prost(uint64, tag = "15")]
        pub target_weapon_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WeaponUpgradeRsp {
        #[prost(uint32, tag = "1")]
        pub old_level: u32,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint64, tag = "8")]
        pub target_weapon_guid: u64,
        #[prost(uint32, tag = "10")]
        pub cur_level: u32,
        #[prost(message, repeated, tag = "14")]
        pub item_param_list: Vec<ItemParam>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WeaponPromoteReq {
        #[prost(uint64, tag = "13")]
        pub target_weapon_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WeaponPromoteRsp {
        #[prost(uint32, tag = "3")]
        pub promote_id: u32,
        #[prost(uint32, tag = "4")]
        pub weapon_id: u32,
        #[prost(uint64, tag = "11")]
        pub target_weapon_guid: u64,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WeaponAwakenReq {
        #[prost(uint64, tag = "1")]
        pub target_weapon_guid: u64,
        #[prost(uint64, repeated, tag = "3")]
        pub item_guid_list: Vec<u64>,
        #[prost(uint32, tag = "10")]
        pub awaken_material_count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WeaponAwakenRsp {
        #[prost(uint64, tag = "1")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "7")]
        pub target_weapon_awaken_level: u32,
        #[prost(map = "uint32, uint32", tag = "8")]
        pub weapon_awaken_value_map: std::collections::HashMap<u32, u32>,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(map = "uint32, uint32", tag = "13")]
        pub weapon_map: std::collections::HashMap<u32, u32>,
        #[prost(uint64, tag = "14")]
        pub target_weapon_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryUpgradeReq {
        #[prost(message, repeated, tag = "1")]
        pub item_param_list: Vec<ItemParam>,
        #[prost(uint64, repeated, tag = "2")]
        pub food_reliquary_guid_list: Vec<u64>,
        #[prost(uint64, tag = "7")]
        pub target_reliquary_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryUpgradeRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "2")]
        pub reliquary_id_list: Vec<u32>,
        #[prost(uint32, tag = "3")]
        pub cur_level: u32,
        #[prost(uint64, tag = "5")]
        pub target_reliquary_guid: u64,
        #[prost(uint32, tag = "6")]
        pub power_up_rate: u32,
        #[prost(uint32, repeated, tag = "8")]
        pub reliquary_config_id_list: Vec<u32>,
        #[prost(uint32, tag = "13")]
        pub old_level: u32,
    }

    pub const EVT_AVATAR_SIT_DOWN_NOTIFY: u16 = 7120;
    pub const EVT_AVATAR_STAND_UP_NOTIFY: u16 = 4548;

    pub const ANCHOR_POINT_DATA_NOTIFY: u16 = 9776;
    pub const ANCHOR_POINT_OP_REQ: u16 = 20710;
    pub const ANCHOR_POINT_OP_RSP: u16 = 2195;

    pub const GADGET_INTERACT_REQ: u16 = 21741;
    pub const GADGET_INTERACT_RSP: u16 = 6217;

    #[derive(Clone, PartialEq, Message)]
    pub struct EvtAvatarSitDownNotify {
        #[prost(uint32, tag = "2")]
        pub entity_id: u32,
        #[prost(uint64, tag = "4")]
        pub chair_id: u64,
        #[prost(message, optional, tag = "5")]
        pub position: Option<Vector>,
        #[prost(int32, tag = "6")]
        pub direction: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EvtAvatarStandUpNotify {
        #[prost(int32, tag = "2")]
        pub perform_id: i32,
        #[prost(uint32, tag = "4")]
        pub entity_id: u32,
        #[prost(int32, tag = "5")]
        pub direction: i32,
        #[prost(uint64, tag = "8")]
        pub chair_id: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnchorPointData {
        #[prost(message, optional, tag = "3")]
        pub pos: Option<Vector>,
        #[prost(uint32, tag = "4")]
        pub scene_id: u32,
        #[prost(uint32, tag = "6")]
        pub end_time: u32,
        #[prost(message, optional, tag = "7")]
        pub rot: Option<Vector>,
        #[prost(uint32, tag = "10")]
        pub material_id: u32,
        #[prost(uint32, tag = "12")]
        pub anchor_point_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnchorPointDataNotify {
        #[prost(message, repeated, tag = "2")]
        pub anchor_point_list: Vec<AnchorPointData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnchorPointOpReq {
        #[prost(uint32, tag = "3")]
        pub anchor_point_op_type: u32,
        #[prost(uint32, tag = "9")]
        pub anchor_point_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnchorPointOpRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub anchor_point_op_type: u32,
        #[prost(uint32, tag = "10")]
        pub anchor_point_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GadgetInteractReq {
        #[prost(int32, tag = "1")]
        pub op_type: i32,
        #[prost(uint32, tag = "2")]
        pub gadget_entity_id: u32,
        #[prost(uint32, tag = "5")]
        pub gadget_id: u32,
        #[prost(uint32, tag = "6")]
        pub gadget_config_id: u32,
        #[prost(uint32, tag = "7")]
        pub config_id: u32,
        #[prost(int32, tag = "14")]
        pub resin_cost_type: i32,
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    #[repr(i32)]
    pub enum ResinCostType {
        None = 0,
        Normal = 1,
        Condense = 2,
        Hcoin = 8,
    }

    pub const RESIN_CHANGE_NOTIFY: u16 = 4546;

    #[derive(Clone, PartialEq, Message)]
    pub struct ResinChangeNotify {
        #[prost(uint32, tag = "3")]
        pub cur_buy_count: u32,
        #[prost(uint32, tag = "9")]
        pub cur_value: u32,
        #[prost(uint32, tag = "14")]
        pub next_add_timestamp: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GadgetInteractRsp {
        #[prost(uint32, tag = "1")]
        pub gadget_id: u32,
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(int32, tag = "9")]
        pub interact_type: i32,
        #[prost(int32, tag = "11")]
        pub op_type: i32,
        #[prost(uint32, tag = "14")]
        pub gadget_entity_id: u32,
        #[prost(uint32, tag = "15")]
        pub gadget_config_id: u32,
    }

    pub const GET_SHOPMALL_DATA_REQ: u16 = 26514;
    pub const GET_SHOPMALL_DATA_RSP: u16 = 1301;
    pub const GET_SHOP_REQ: u16 = 26176;
    pub const GET_SHOP_RSP: u16 = 20067;
    pub const GET_SHOP_BATCH_REQ: u16 = 8716;
    pub const GET_SHOP_BATCH_RSP: u16 = 4567;
    pub const BUY_GOODS_REQ: u16 = 26053;
    pub const BUY_GOODS_RSP: u16 = 20698;
    pub const BATCH_BUY_GOODS_REQ: u16 = 1351;
    pub const BATCH_BUY_GOODS_RSP: u16 = 20798;

    #[derive(Clone, PartialEq, Message)]
    pub struct ShopGoods {
        #[prost(message, repeated, tag = "1")]
        pub cost_item_list: Vec<ItemParam>,
        #[prost(uint32, tag = "2")]
        pub min_level: u32,
        #[prost(uint32, tag = "3")]
        pub mcoin: u32,
        #[prost(uint32, tag = "4")]
        pub next_refresh_time: u32,
        #[prost(uint32, tag = "5")]
        pub max_level: u32,
        #[prost(uint32, tag = "6")]
        pub end_time: u32,
        #[prost(uint32, repeated, tag = "7")]
        pub pre_goods_id_list: Vec<u32>,
        #[prost(uint32, tag = "8")]
        pub begin_time: u32,
        #[prost(uint32, tag = "9")]
        pub disable_type: u32,
        #[prost(uint32, tag = "10")]
        pub goods_id: u32,
        #[prost(uint32, tag = "11")]
        pub hcoin: u32,
        #[prost(uint32, tag = "12")]
        pub bought_num: u32,
        #[prost(message, optional, tag = "13")]
        pub goods_item: Option<ItemParam>,
        #[prost(uint32, tag = "14")]
        pub buy_limit: u32,
        #[prost(uint32, tag = "15")]
        pub scoin: u32,
        #[prost(uint32, tag = "89")]
        pub discount_id: u32,
        #[prost(uint32, tag = "946")]
        pub shop_id: u32,
        #[prost(uint32, tag = "1530")]
        pub discount_end_time: u32,
        #[prost(uint32, tag = "1547")]
        pub beyond_mcoin: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Shop {
        #[prost(uint32, tag = "2")]
        pub city_id: u32,
        #[prost(uint32, tag = "4")]
        pub shop_entry_id: u32,
        #[prost(uint32, tag = "7")]
        pub shop_type: u32,
        #[prost(message, repeated, tag = "9")]
        pub goods_list: Vec<ShopGoods>,
        #[prost(message, repeated, tag = "11")]
        pub mcoin_product_list: Vec<ShopMcoinProduct>,
        #[prost(message, repeated, tag = "12")]
        pub card_product_list: Vec<ShopCardProduct>,
        #[prost(uint32, tag = "14")]
        pub next_refresh_time: u32,
        #[prost(uint32, tag = "15")]
        pub shop_config_id: u32,
    }

    #[derive(Clone, PartialEq, Message, serde::Deserialize)]
    pub struct ShopMcoinProduct {
        #[prost(string, tag = "1")]
        pub product_id: String,
        #[prost(string, tag = "2")]
        pub price_tier: String,
        #[prost(uint32, tag = "3")]
        pub mcoin_base: u32,
        #[prost(uint32, tag = "4")]
        pub mcoin_non_first: u32,
        #[prost(uint32, tag = "5")]
        pub mcoin_first: u32,
        #[prost(uint32, tag = "6")]
        #[serde(default)]
        pub bought_num: u32,
    }

    #[derive(Clone, PartialEq, Message, serde::Deserialize)]
    pub struct ShopCardProduct {
        #[prost(string, tag = "1")]
        pub product_id: String,
        #[prost(string, tag = "2")]
        pub price_tier: String,
        #[prost(uint32, tag = "3")]
        pub mcoin_base: u32,
        #[prost(uint32, tag = "4")]
        pub hcoin_per_day: u32,
        #[prost(uint32, tag = "5")]
        pub days: u32,
        #[prost(uint32, tag = "6")]
        #[serde(default)]
        pub remain_reward_days: u32,
        #[prost(uint32, tag = "7")]
        pub card_product_type: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetShopmallDataReq {
        #[prost(uint32, tag = "4")]
        pub param: u32,
        #[prost(uint32, tag = "14")]
        pub shop_type: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetShopmallDataRsp {
        #[prost(uint32, tag = "2")]
        pub config_id: u32,
        #[prost(uint32, repeated, tag = "6")]
        pub shop_type_list: Vec<u32>,
        #[prost(uint32, tag = "7")]
        pub param: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(uint32, tag = "13")]
        pub shop_type: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetShopReq {
        #[prost(uint32, tag = "13")]
        pub shop_type: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetShopRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "6")]
        pub shop_type: u32,
        #[prost(message, optional, tag = "13")]
        pub shop: Option<Shop>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetShopBatchReq {
        #[prost(uint32, repeated, tag = "13")]
        pub shop_type_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetShopBatchRsp {
        #[prost(message, repeated, tag = "2")]
        pub shop_list: Vec<Shop>,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BuyGoodsReq {
        #[prost(uint32, tag = "2")]
        pub shop_type: u32,
        #[prost(uint32, tag = "4")]
        pub buy_count: u32,
        #[prost(message, optional, tag = "13")]
        pub goods: Option<ShopGoods>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BuyGoodsRsp {
        #[prost(message, repeated, tag = "4")]
        pub goods_list: Vec<ShopGoods>,
        #[prost(uint32, tag = "7")]
        pub shop_type: u32,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, tag = "9")]
        pub buy_count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BuyGoodsParam {
        #[prost(uint32, tag = "11")]
        pub buy_count: u32,
        #[prost(uint32, tag = "14")]
        pub shop_type: u32,
        #[prost(message, optional, tag = "15")]
        pub goods: Option<ShopGoods>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BatchBuyGoodsReq {
        #[prost(uint32, tag = "2")]
        pub shop_type: u32,
        #[prost(message, repeated, tag = "4")]
        pub buy_goods_list: Vec<BuyGoodsParam>,
        #[prost(uint32, tag = "7")]
        pub batch_buy_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BatchBuyGoodsRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "6")]
        pub batch_buy_id: u32,
        #[prost(message, repeated, tag = "11")]
        pub buy_goods_list: Vec<BuyGoodsParam>,
        #[prost(message, repeated, tag = "12")]
        pub goods_list: Vec<ShopGoods>,
        #[prost(uint32, tag = "14")]
        pub shop_type: u32,
    }

    pub const AVATAR_CHANGE_COSTUME_NOTIFY: u16 = 5920;
    pub const AVATAR_GAIN_TRACE_EFFECT_NOTIFY: u16 = 4474;
    pub const AVATAR_CHANGE_TRACE_EFFECT_REQ: u16 = 1841;
    pub const AVATAR_CHANGE_TRACE_EFFECT_RSP: u16 = 28225;
    pub const AVATAR_CHANGE_TRACE_EFFECT_NOTIFY: u16 = 773;
    pub const AVATAR_TRACE_EFFECT_CHANGE_NOTIFY: u16 = 29095;
    pub const AVATAR_WEAPON_SKIN_DATA_NOTIFY: u16 = 22617;
    pub const SYNTHESIS_CITY_REQ: u16 = 188;
    pub const AVATAR_CHANGE_WEAPON_SKIN_REQ: u16 = 22714;
    pub const AVATAR_CHANGE_WEAPON_SKIN_RSP: u16 = 8592;
    pub const AVATAR_EQUIP_CHANGE_NOTIFY: u16 = 6940;

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarEquipChangeNotify {
        #[prost(uint64, tag = "2")]
        pub avatar_guid: u64,
        #[prost(uint64, tag = "4")]
        pub equip_guid: u64,
        #[prost(uint32, tag = "8")]
        pub equip_type: u32,
        #[prost(message, optional, tag = "14")]
        pub weapon: Option<super::SceneWeaponProbe>,
        #[prost(uint32, tag = "15")]
        pub item_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarGainTraceEffectNotify {
        #[prost(uint32, tag = "6")]
        pub trace_effect_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarChangeTraceEffectReq {
        #[prost(uint64, tag = "1")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "11")]
        pub trace_effect_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarChangeTraceEffectRsp {
        #[prost(uint64, tag = "6")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "10")]
        pub trace_effect_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WeaponSkinInfo {
        #[prost(uint32, tag = "8")]
        pub weapon_skin_id: u32,
        #[prost(uint64, repeated, tag = "10")]
        pub equipped_avatar_guid_list: Vec<u64>,
        #[prost(uint64, tag = "13")]
        pub expire_time: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarWeaponSkinDataNotify {
        #[prost(message, repeated, tag = "1")]
        pub info_list: Vec<WeaponSkinInfo>,
        #[prost(uint64, tag = "11")]
        pub timestamp: u64,
        #[prost(uint32, repeated, tag = "13")]
        pub record_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarChangeWeaponSkinReq {
        #[prost(uint64, repeated, tag = "5")]
        pub avatar_guid_list: Vec<u64>,
        #[prost(uint32, tag = "7")]
        pub weapon_skin_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarChangeWeaponSkinRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "3")]
        pub weapon_skin_id: u32,
        #[prost(uint64, repeated, tag = "9")]
        pub fail_avatar_guid_list: Vec<u64>,
        #[prost(uint64, repeated, tag = "11")]
        pub avatar_guid_list: Vec<u64>,
    }

    pub const PLAYER_INVESTIGATION_ALL_INFO_NOTIFY: u16 = 20204;
    pub const PLAYER_INVESTIGATION_NOTIFY: u16 = 29793;
    pub const PLAYER_INVESTIGATION_TARGET_NOTIFY: u16 = 25018;
    pub const ADVENTURE_HANDBOOK_MARK_REQ: u16 = 6776;

    #[derive(Clone, PartialEq, Message)]
    pub struct AdventureHandbookMarkReq {}
    pub const TAKE_INVESTIGATION_REWARD_REQ: u16 = 5676;
    pub const TAKE_INVESTIGATION_REWARD_RSP: u16 = 21873;
    pub const TAKE_INVESTIGATION_TARGET_REWARD_REQ: u16 = 9374;
    pub const TAKE_INVESTIGATION_TARGET_REWARD_RSP: u16 = 25903;
    pub const MARK_TARGET_INVESTIGATION_MONSTER_NOTIFY: u16 = 9680;

    #[derive(Clone, PartialEq, Message)]
    pub struct Investigation {
        #[prost(uint32, tag = "5")]
        pub total_progress: u32,
        #[prost(uint32, tag = "6")]
        pub id: u32,
        #[prost(uint32, tag = "11")]
        pub progress: u32,
        #[prost(int32, tag = "12")]
        pub state: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct InvestigationTarget {
        #[prost(uint32, tag = "2")]
        pub total_progress: u32,
        #[prost(uint32, tag = "4")]
        pub progress: u32,
        #[prost(uint32, tag = "5")]
        pub quest_id: u32,
        #[prost(int32, tag = "12")]
        pub state: i32,
        #[prost(uint32, tag = "14")]
        pub investigation_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerInvestigationAllInfoNotify {
        #[prost(message, repeated, tag = "2")]
        pub investigation_list: Vec<Investigation>,
        #[prost(message, repeated, tag = "6")]
        pub investigation_target_list: Vec<InvestigationTarget>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerInvestigationNotify {
        #[prost(message, repeated, tag = "5")]
        pub investigation_list: Vec<Investigation>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerInvestigationTargetNotify {
        #[prost(message, repeated, tag = "3")]
        pub investigation_target_list: Vec<InvestigationTarget>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeInvestigationRewardReq {
        #[prost(uint32, tag = "13")]
        pub id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeInvestigationRewardRsp {
        #[prost(uint32, tag = "3")]
        pub id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeInvestigationTargetRewardReq {
        #[prost(uint32, tag = "9")]
        pub quest_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeInvestigationTargetRewardRsp {
        #[prost(uint32, tag = "5")]
        pub quest_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MarkTargetInvestigationMonsterNotify {
        #[prost(uint32, tag = "7")]
        pub investigation_monster_id: u32,
    }

    pub const ADD_BLACKLIST_REQ: u16 = 7090;
    pub const ADD_BLACKLIST_RSP: u16 = 21539;
    pub const REMOVE_BLACKLIST_REQ: u16 = 7411;
    pub const REMOVE_BLACKLIST_RSP: u16 = 7638;
    pub const ASK_ADD_FRIEND_REQ: u16 = 29547;
    pub const ASK_ADD_FRIEND_RSP: u16 = 20173;
    pub const SET_FRIEND_ENTER_HOME_OPTION_REQ: u16 = 21344;
    pub const HOME_GET_BLUEPRINT_SLOT_INFO_REQ: u16 = 22129;
    pub const HOMEWORLD_OPEN_BUILD_PAGE_REQ: u16 = 28710;
    pub const HOME_GET_BLUEPRINT_SLOT_INFO_RSP: u16 = 21661;
    pub const GCG_DS_DATA_NOTIFY: u16 = 24915;
    pub const GCG_DS_DECK_UPDATE_NOTIFY: u16 = 24663;
    pub const GCG_DECK_REQ: u16 = 25749;
    pub const GCG_DECK_REFRESH_RSP: u16 = 20618;

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgDeckReq {
        #[prost(uint32, repeated, tag = "5")]
        pub gcg_deck_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgDeckRefreshRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "11")]
        pub gcg_deck_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GCGDSCardData {
        #[prost(uint32, repeated, tag = "11")]
        pub proficiency_rewards_taken: Vec<u32>,
        #[prost(uint32, repeated, tag = "13")]
        pub unlocked_face_types: Vec<u32>,
        #[prost(uint32, tag = "2")]
        pub face_type: u32,
        #[prost(uint32, tag = "3")]
        pub card_id: u32,
        #[prost(uint32, tag = "5")]
        pub num: u32,
        #[prost(uint32, tag = "8")]
        pub proficiency: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GCGDSDeckData {
        #[prost(uint32, tag = "1")]
        pub field_id: u32,
        #[prost(fixed32, tag = "2")]
        pub create_time: u32,
        #[prost(uint32, repeated, tag = "5")]
        pub card_list: Vec<u32>,
        #[prost(bool, tag = "9")]
        pub is_valid: bool,
        #[prost(uint32, repeated, tag = "10")]
        pub character_card_list: Vec<u32>,
        #[prost(string, tag = "11")]
        pub name: String,
        #[prost(uint32, tag = "12")]
        pub card_back_id: u32,
        #[prost(uint32, tag = "15")]
        pub id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GCGDSDataNotify {
        #[prost(uint32, tag = "3")]
        pub cur_deck_id: u32,
        #[prost(message, repeated, tag = "5")]
        pub card_list: Vec<GCGDSCardData>,
        #[prost(uint32, repeated, tag = "6")]
        pub unlocked_card_back_ids: Vec<u32>,
        #[prost(message, repeated, tag = "8")]
        pub deck_list: Vec<GCGDSDeckData>,
        #[prost(uint32, repeated, tag = "11")]
        pub unlocked_deck_ids: Vec<u32>,
        #[prost(uint32, repeated, tag = "14")]
        pub unlocked_field_ids: Vec<u32>,
    }

    pub const GCGTC_TAVERN_CHALLENGE_DATA_NOTIFY: u16 = 22978;
    pub const GCG_TAVERN_NPC_INFO_NOTIFY: u16 = 20863;
    pub const GCGTC_TAVERN_INFO_NOTIFY: u16 = 2001;

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgTavernNpcInfoNotify {
        #[prost(message, repeated, tag = "3")]
        pub gcg_tavern_npc_info_list: Vec<GcgTavernNpcInfo>,
        #[prost(message, repeated, tag = "5")]
        pub main_gcg_tavern_npc_info_list: Vec<GcgTavernNpcInfo>,
        #[prost(message, optional, tag = "7")]
        pub character_npc: Option<GcgTavernNpcInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgTavernNpcInfo {
        #[prost(uint32, tag = "3")]
        pub level_id: u32,
        #[prost(uint32, tag = "7")]
        pub id: u32,
        #[prost(uint32, tag = "8")]
        pub scene_point_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgtcTavernInfoNotify {
        #[prost(bool, tag = "1")]
        pub show_invited_avatar: bool,
        #[prost(uint32, tag = "2")]
        pub level_id: u32,
        #[prost(bool, tag = "3")]
        pub is_owner_in_duel: bool,
        #[prost(uint32, tag = "9")]
        pub element_type: u32,
        #[prost(uint32, tag = "10")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "11")]
        pub character_id: u32,
        #[prost(uint32, tag = "14")]
        pub point_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GCGTCTavernChallengeDataNotify {
        #[prost(message, repeated, tag = "4")]
        pub tavern_challenge_list: Vec<GCGTCTavernChallengeData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GCGTCTavernChallengeData {
        #[prost(uint32, tag = "3")]
        pub character_id: u32,
        #[prost(uint32, repeated, tag = "10")]
        pub unlock_level_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GCGDSDeckUpdateNotify {
        #[prost(uint32, tag = "5")]
        pub deck_id: u32,
        #[prost(bool, tag = "14")]
        pub is_valid: bool,
    }

    pub const GET_CITY_REPUTATION_INFO_REQ: u16 = 7180;
    pub const GET_CITY_REPUTATION_INFO_RSP: u16 = 2512;
    pub const GET_CITY_REPUTATION_MAP_INFO_REQ: u16 = 7618;
    pub const GET_CITY_REPUTATION_MAP_INFO_RSP: u16 = 674;
    pub const CITY_REPUTATION_DONATION_INFO_RSP: u16 = 21671;
    pub const PLAYER_OFFERING_DATA_NOTIFY: u16 = 21438;
    pub const PLAYER_OFFERING_REQ: u16 = 28294;
    pub const PLAYER_OFFERING_RSP: u16 = 23343;
    pub const OFFERING_INTERACT_REQ: u16 = 27271;
    pub const OFFERING_INTERACT_RSP: u16 = 22200;
    pub const UNLOCK_PERSONAL_LINE_REQ: u16 = 23796;
    pub const UNLOCK_PERSONAL_LINE_RSP: u16 = 20887;
    pub const GET_MAP_AREA_REQ: u16 = 5133;
    pub const GET_MAP_AREA_RSP: u16 = 21878;
    pub const GET_MAP_MARK_TIPS_REQ: u16 = 27960;
    pub const GET_MAP_MARK_TIPS_RSP: u16 = 6754;
    pub const GET_SCENE_NPC_POSITION_REQ: u16 = 4322;
    pub const GET_SCENE_NPC_POSITION_RSP: u16 = 25131;
    pub const GET_BLOSSOM_BRIEF_INFO_LIST_REQ: u16 = 9877;
    pub const GET_BLOSSOM_BRIEF_INFO_LIST_RSP: u16 = 24349;
    pub const USE_ITEM_REQ: u16 = 945;
    pub const USE_ITEM_RSP: u16 = 2240;
    pub const DESTROY_MATERIAL_REQ: u16 = 8504;
    pub const DESTROY_MATERIAL_RSP: u16 = 9785;
    pub const RELIQUARY_DECOMPOSE_REQ: u16 = 29711;
    pub const RELIQUARY_DECOMPOSE_RSP: u16 = 21093;
    pub const AVATAR_CHANGE_ANIM_HASH_REQ: u16 = 26499;
    pub const AVATAR_CHANGE_ANIM_HASH_RSP: u16 = 29812;
    pub const GET_ONLINE_PLAYER_INFO_REQ: u16 = 29542;
    pub const GET_ONLINE_PLAYER_INFO_RSP: u16 = 24177;
    pub const GET_ALL_ACTIVATED_BARGAIN_DATA_REQ: u16 = 21046;
    pub const GET_ALL_ACTIVATED_BARGAIN_DATA_RSP: u16 = 619;
    pub const GET_BATTLE_PASS_PRODUCT_REQ: u16 = 7112;
    pub const GET_BATTLE_PASS_PRODUCT_RSP: u16 = 28958;
    pub const CHANGE_MAIL_STAR_NOTIFY: u16 = 4046;

    #[derive(Clone, PartialEq, Message)]
    pub struct AddBlacklistReq {
        #[prost(uint32, tag = "10")]
        pub target_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AddBlacklistRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct RemoveBlacklistReq {
        #[prost(uint32, tag = "8")]
        pub target_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct RemoveBlacklistRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "4")]
        pub target_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AskAddFriendReq {
        #[prost(uint32, tag = "6")]
        pub target_uid: u32,
        #[prost(uint32, tag = "8")]
        pub source_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AskAddFriendRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub param: u32,
        #[prost(uint32, tag = "13")]
        pub target_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetFriendEnterHomeOptionReq {
        #[prost(int32, tag = "2")]
        pub option: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeGetBlueprintSlotInfoRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "6")]
        pub delete_slot_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CityReputationExploreInfo {
        #[prost(uint32, tag = "4")]
        pub explore_percent: u32,
        #[prost(uint32, repeated, tag = "7")]
        pub taken_explore_reward_list: Vec<u32>,
        #[prost(bool, tag = "8")]
        pub is_open: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CityReputationHuntInfo {
        #[prost(uint32, tag = "1")]
        pub cur_week_finish_num: u32,
        #[prost(bool, tag = "2")]
        pub has_reward: bool,
        #[prost(bool, tag = "9")]
        pub is_open: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CityReputationQuestInfo {
        #[prost(bool, tag = "1")]
        pub is_open: bool,
        #[prost(uint32, repeated, tag = "13")]
        pub finished_parent_quest_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "14")]
        pub taken_parent_quest_reward_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReputationRequestInfo {
        #[prost(uint32, tag = "4")]
        pub quest_id: u32,
        #[prost(uint32, tag = "11")]
        pub request_id: u32,
        #[prost(bool, tag = "13")]
        pub is_taken_reward: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CityReputationRequestInfo {
        #[prost(message, repeated, tag = "2")]
        pub request_info_list: Vec<ReputationRequestInfo>,
        #[prost(bool, tag = "14")]
        pub is_open: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CityReputationInfo {
        #[prost(uint32, tag = "2")]
        pub level: u32,
        #[prost(uint32, repeated, tag = "3")]
        pub taken_level_reward_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "4")]
        pub extra_level_reward_list: Vec<u32>,
        #[prost(uint32, tag = "5")]
        pub extra_accept_request_num: u32,
        #[prost(uint32, tag = "6")]
        pub next_refresh_time: u32,
        #[prost(uint32, tag = "7")]
        pub exp: u32,
        #[prost(message, optional, tag = "10")]
        pub request_info: Option<CityReputationRequestInfo>,
        #[prost(message, optional, tag = "12")]
        pub hunt_info: Option<CityReputationHuntInfo>,
        #[prost(uint32, tag = "13")]
        pub total_accept_request_num: u32,
        #[prost(message, optional, tag = "14")]
        pub explore_info: Option<CityReputationExploreInfo>,
        #[prost(message, optional, tag = "15")]
        pub quest_info: Option<CityReputationQuestInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CityReputationDonationInfoRsp {
        #[prost(uint32, tag = "4")]
        pub extra_accept_request_num: u32,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "10")]
        pub city_id: u32,
        #[prost(uint32, tag = "12")]
        pub total_accept_request_num: u32,
        #[prost(uint32, tag = "15")]
        pub next_refresh_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CityReputationRewardInfo {
        #[prost(uint32, repeated, tag = "8")]
        pub city_config_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "11")]
        pub city_entry_id_list: Vec<u32>,
        #[prost(int32, tag = "14")]
        pub reward_type: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetCityReputationInfoReq {
        #[prost(uint32, tag = "7")]
        pub city_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetCityReputationInfoRsp {
        #[prost(uint32, tag = "3")]
        pub city_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
        #[prost(message, optional, tag = "15")]
        pub city_reputation_info: Option<CityReputationInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetCityReputationMapInfoRsp {
        #[prost(message, repeated, tag = "6")]
        pub reward_info_list: Vec<CityReputationRewardInfo>,
        #[prost(bool, tag = "7")]
        pub is_open_city: bool,
        #[prost(bool, tag = "8")]
        pub is_active_city: bool,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(bool, tag = "12")]
        pub is_enabled_city: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerOfferingData {
        #[prost(bool, tag = "1")]
        pub is_first_interact: bool,
        #[prost(bool, tag = "2")]
        pub is_new_max_level: bool,
        #[prost(uint32, repeated, tag = "4")]
        pub taken_level_reward_list: Vec<u32>,
        #[prost(uint32, tag = "5")]
        pub level: u32,
        #[prost(uint32, tag = "14")]
        pub offering_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerOfferingDataNotify {
        #[prost(message, repeated, tag = "12")]
        pub offering_data_list: Vec<PlayerOfferingData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerOfferingReq {
        #[prost(uint32, tag = "1")]
        pub offering_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerOfferingRsp {
        #[prost(message, repeated, tag = "8")]
        pub item_list: Vec<ItemParam>,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(message, optional, tag = "11")]
        pub offering_data: Option<PlayerOfferingData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct OfferingInteractReq {
        #[prost(uint32, tag = "11")]
        pub offering_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct OfferingInteractRsp {
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(message, optional, tag = "13")]
        pub offering_data: Option<PlayerOfferingData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UnlockPersonalLineReq {
        #[prost(uint32, tag = "12")]
        pub personal_line_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UnlockPersonalLineRsp {
        #[prost(uint32, tag = "5")]
        pub personal_line_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetMapAreaRsp {
        #[prost(message, repeated, tag = "10")]
        pub map_area_info_list: Vec<super::quests::MapAreaInfo>,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetMapMarkTipsRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetSceneNpcPositionReq {
        #[prost(uint32, tag = "3")]
        pub scene_id: u32,
        #[prost(uint32, repeated, tag = "5")]
        pub npc_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetSceneNpcPositionRsp {
        #[prost(message, repeated, tag = "5")]
        pub npc_info_list: Vec<NpcPositionInfo>,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub scene_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct NpcPositionInfo {
        #[prost(uint32, tag = "1")]
        pub npc_id: u32,
        #[prost(message, optional, tag = "2")]
        pub pos: Option<super::SceneVector>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetBlossomBriefInfoListRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "5")]
        pub brief_info_list: Vec<super::extended_features::BlossomBriefInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UseItemReq {
        #[prost(bool, tag = "1")]
        pub is_enter_mp_dungeon_team: bool,
        #[prost(uint64, tag = "5")]
        pub target_guid: u64,
        #[prost(uint32, tag = "8")]
        pub count: u32,
        #[prost(uint64, tag = "9")]
        pub guid: u64,
        #[prost(uint32, tag = "10")]
        pub option_idx: u32,
        #[prost(uint32, repeated, tag = "11")]
        pub option_idx_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UseItemRsp {
        #[prost(uint32, repeated, tag = "1")]
        pub option_idx_list: Vec<u32>,
        #[prost(uint32, tag = "3")]
        pub option_idx: u32,
        #[prost(uint32, tag = "5")]
        pub item_id: u32,
        #[prost(uint64, tag = "6")]
        pub target_guid: u64,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(uint64, tag = "14")]
        pub guid: u64,
    }

    pub const GAME_PUSH_REQ: u16 = 5523;
    pub const PUSH_TIPS_CHANGE_NOTIFY: u16 = 22201;

    #[derive(Clone, PartialEq, Message)]
    pub struct GamePushReq {
        #[prost(uint32, tag = "14")]
        pub push_tips_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PushTipsDataEntry {
        #[prost(uint32, tag = "10")]
        pub state: u32,
        #[prost(uint32, tag = "14")]
        pub push_tips_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PushTipsChangeNotify {
        #[prost(uint32, repeated, tag = "6")]
        pub repeated_push_tips_id_list: Vec<u32>,
        #[prost(message, repeated, tag = "8")]
        pub push_tips_list: Vec<PushTipsDataEntry>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MaterilaInfo {
        #[prost(uint64, tag = "1")]
        pub guid: u64,
        #[prost(uint32, tag = "6")]
        pub count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DestroyMaterialReq {
        #[prost(message, repeated, tag = "8")]
        pub material_list: Vec<MaterilaInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DestroyMaterialRsp {
        #[prost(uint32, repeated, tag = "9")]
        pub item_count_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "10")]
        pub item_id_list: Vec<u32>,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryDecomposeReq {
        #[prost(uint32, tag = "5")]
        pub config_id: u32,
        #[prost(uint64, repeated, tag = "9")]
        pub guid_list: Vec<u64>,
        #[prost(uint32, tag = "15")]
        pub target_count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryDecomposeRsp {
        #[prost(uint64, repeated, tag = "3")]
        pub guid_list: Vec<u64>,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarChangeAnimHashReq {
        #[prost(uint64, tag = "4")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "7")]
        pub anim_hash: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarChangeAnimHashRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint64, tag = "6")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "15")]
        pub anim_hash: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetOnlinePlayerInfoReq {
        #[prost(bool, tag = "6")]
        pub is_online_id: bool,
        #[prost(uint32, tag = "12")]
        pub target_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetOnlinePlayerInfoRsp {
        #[prost(uint32, tag = "6")]
        pub param: u32,
        #[prost(uint32, tag = "7")]
        pub target_uid: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(message, optional, tag = "14")]
        pub target_player_info: Option<crate::core_types::OnlinePlayer>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetAllActivatedBargainDataRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetBattlePassProductReq {
        #[prost(uint32, tag = "1")]
        pub pass_product_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetBattlePassProductRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(string, tag = "3")]
        pub product_id: String,
        #[prost(uint32, tag = "5")]
        pub schedule_id: u32,
        #[prost(string, tag = "7")]
        pub price_tier: String,
        #[prost(uint32, tag = "9")]
        pub pass_product_id: u32,
    }

    pub const OFFERING_UNLOCK_REQ: u16 = 21425;
    pub const OFFERING_UNLOCK_RSP: u16 = 22082;
    pub const OFFERING_REQ: u16 = 9757;
    pub const OFFERING_RSP: u16 = 4142;
    pub const OFFERING_FINISH_REQ: u16 = 27;
    pub const OFFERING_WATCHER_ID_REQ: u16 = 100;

    #[derive(Clone, PartialEq, Message)]
    pub struct OfferingUnlockReq {
        #[prost(uint32, tag = "12")]
        pub offering_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct OfferingUnlockRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(message, optional, tag = "3")]
        pub offering_data: Option<PlayerOfferingData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct OfferingReq {
        #[prost(uint32, tag = "13")]
        pub offering_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct OfferingRsp {
        #[prost(message, repeated, tag = "9")]
        pub item_list: Vec<ItemParam>,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub offering_id: u32,
    }

    pub const ANECDOTE_GET_DATA_REQ: u16 = 3946;
    pub const ANECDOTE_REQ: u16 = 9460;
    pub const ANECDOTE_GET_DATA_RSP: u16 = 7617;
    pub const ANECDOTE_INFO_UPDATE_NOTIFY: u16 = 118;
    pub const ANECDOTE_AREA_INFO_UPDATE_NOTIFY: u16 = 2416;
    pub const ANECDOTE_REWARD_INFO_UPDATE_NOTIFY: u16 = 28314;
    pub const ANECDOTE_WISH_INFO_UPDATE_NOTIFY: u16 = 28190;
    pub const ANECDOTE_CAN_WISH_REQ: u16 = 20619;
    pub const ANECDOTE_CAN_WISH_RSP: u16 = 5432;
    pub const ANECDOTE_MAKE_WISH_REQ: u16 = 8021;
    pub const ANECDOTE_MAKE_WISH_RSP: u16 = 9195;
    pub const ANECDOTE_CONFLICT_INFO_REQ: u16 = 2504;
    pub const ANECDOTE_CONFLICT_INFO_RSP: u16 = 25512;
    pub const ANECDOTE_FINISH_REQ: u16 = 27086;
    pub const ANECDOTE_FINISH_RSP: u16 = 3990;
    pub const ANECDOTE_FINISH_NOTIFY: u16 = 8256;
    pub const ANECDOTE_TAKE_REWARD_REQ: u16 = 7563;
    pub const ANECDOTE_NPC_ID_REQ: u16 = 25778;

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteInfo {
        #[prost(uint32, tag = "6")]
        pub id: u32,
        #[prost(uint32, tag = "7")]
        pub finish_count: u32,
        #[prost(uint32, tag = "12")]
        pub state: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteAreaInfo {
        #[prost(uint32, repeated, tag = "9")]
        pub unlock_area_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteRewardInfo {
        #[prost(uint32, tag = "2")]
        pub progress: u32,
        #[prost(uint32, repeated, tag = "3")]
        pub completed_anecdote_id_list: Vec<u32>,
        #[prost(uint32, tag = "5")]
        pub entry_id: u32,
        #[prost(bool, tag = "7")]
        pub is_finished: bool,
        #[prost(uint32, tag = "9")]
        pub reward_index: u32,
        #[prost(bool, tag = "13")]
        pub is_reward_taken: bool,
        #[prost(uint32, tag = "14")]
        pub reward_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteWishInfo {
        #[prost(uint32, tag = "3")]
        pub anecdote_entry_id: u32,
        #[prost(uint32, tag = "7")]
        pub anecdote_config_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteReq {
        #[prost(uint32, tag = "10")]
        pub npc_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteGetDataRsp {
        #[prost(message, repeated, tag = "1")]
        pub anecdote_info_list: Vec<AnecdoteInfo>,
        #[prost(message, optional, tag = "2")]
        pub anecdote_wish_info: Option<AnecdoteWishInfo>,
        #[prost(message, optional, tag = "6")]
        pub anecdote_area_info: Option<AnecdoteAreaInfo>,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(message, optional, tag = "14")]
        pub anecdote_reward_info: Option<AnecdoteRewardInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteInfoUpdateNotify {
        #[prost(message, repeated, tag = "14")]
        pub anecdote_info_list: Vec<AnecdoteInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteAreaInfoUpdateNotify {
        #[prost(message, optional, tag = "3")]
        pub anecdote_area_info: Option<AnecdoteAreaInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteRewardInfoUpdateNotify {
        #[prost(message, optional, tag = "11")]
        pub anecdote_reward_info: Option<AnecdoteRewardInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteWishInfoUpdateNotify {
        #[prost(message, optional, tag = "5")]
        pub anecdote_wish_info: Option<AnecdoteWishInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteCanWishReq {
        #[prost(uint32, tag = "8")]
        pub npc_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteCanWishRsp {
        #[prost(uint32, tag = "2")]
        pub npc_id: u32,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(bool, tag = "13")]
        pub is_wish_available: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteMakeWishReq {
        #[prost(uint32, tag = "4")]
        pub player_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteMakeWishRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, tag = "10")]
        pub npc_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteConflictInfoRsp {
        #[prost(uint32, tag = "2")]
        pub npc_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteFinishReq {
        #[prost(uint32, tag = "13")]
        pub anecdote_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteFinishRsp {
        #[prost(uint32, tag = "10")]
        pub anecdote_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteFinishInfo {
        #[prost(uint32, tag = "1")]
        pub anecdote_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteFinishNotify {
        #[prost(message, repeated, tag = "1")]
        pub anecdote_finish_info_list: Vec<AnecdoteFinishInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AnecdoteTakeRewardReq {
        #[prost(uint32, tag = "9")]
        pub reward_index: u32,
    }

    pub const BATTLE_PASS_CUR_SCHEDULE_UPDATE_NOTIFY: u16 = 29553;
    pub const BATTLE_PASS_MISSION_UPDATE_NOTIFY: u16 = 6366;
    pub const TAKE_BATTLE_PASS_MISSION_POINT_REQ: u16 = 650;
    pub const TAKE_BATTLE_PASS_MISSION_POINT_RSP: u16 = 4782;
    pub const TAKE_BATTLE_PASS_REWARD_REQ: u16 = 20479;
    pub const TAKE_BATTLE_PASS_REWARD_RSP: u16 = 27710;
    pub const BUY_LEVEL_REQ: u16 = 20899;
    pub const BUY_BATTLE_PASS_LEVEL_REQ: u16 = 24635;
    pub const BUY_BATTLE_PASS_LEVEL_RSP: u16 = 26006;
    pub const BATTLE_PASS_PURCHASE_REQ: u16 = 20617;
    pub const BATTLE_PASS_SET_REWARD_PLAN_REQ: u16 = 26118;
    pub const BATTLE_PASS_SET_REWARD_PLAN_RSP: u16 = 21409;
    pub const BATTLE_PASS_BUY_SUCCESS_NOTIFY: u16 = 23238;

    #[derive(Clone, PartialEq, Message)]
    pub struct BattlePassRewardTag {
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
    pub struct BattlePassRewardTakeOption {
        #[prost(uint32, tag = "3")]
        pub option_idx: u32,
        #[prost(uint32, tag = "4")]
        pub battle_pass_plan: u32,
        #[prost(message, optional, tag = "15")]
        pub tag: Option<BattlePassRewardTag>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeBattlePassMissionPointReq {
        #[prost(uint32, repeated, tag = "2")]
        pub mission_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeBattlePassMissionPointRsp {
        #[prost(uint32, repeated, tag = "9")]
        pub mission_id_list: Vec<u32>,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeBattlePassRewardReq {
        #[prost(message, repeated, tag = "8")]
        pub take_option_list: Vec<BattlePassRewardTakeOption>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeBattlePassRewardRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "2")]
        pub take_option_list: Vec<BattlePassRewardTakeOption>,
        #[prost(message, repeated, tag = "12")]
        pub item_list: Vec<ItemParam>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BuyLevelReq {
        #[prost(uint32, tag = "7")]
        pub buy_level: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BuyBattlePassLevelReq {
        #[prost(uint32, tag = "4")]
        pub buy_level: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BuyBattlePassLevelRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, tag = "6")]
        pub buy_level: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BattlePassPurchaseReq {
        #[prost(uint32, tag = "11")]
        pub battle_pass_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BattlePassSetRewardPlanReq {
        #[prost(bool, tag = "1")]
        pub is_no_remind: bool,
        #[prost(uint32, tag = "4")]
        pub battle_pass_plan: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BattlePassSetRewardPlanRsp {
        #[prost(uint32, tag = "2")]
        pub battle_pass_plan: u32,
        #[prost(bool, tag = "4")]
        pub have_cur_schedule: bool,
        #[prost(uint32, repeated, tag = "5")]
        pub affected_tier_id_list: Vec<u32>,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(bool, tag = "15")]
        pub is_reward_taken: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BattlePassBuySuccessNotify {
        #[prost(uint32, tag = "6")]
        pub battle_pass_id: u32,
        #[prost(message, repeated, tag = "9")]
        pub item_list: Vec<ItemParam>,
        #[prost(uint32, tag = "13")]
        pub pass_success_id: u32,
        #[prost(uint32, tag = "15")]
        pub schedule_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BattlePassMissionUpdateNotify {
        #[prost(message, repeated, tag = "11")]
        pub mission_list: Vec<super::availability::PassMission>,
    }

    pub const CITY_REPUTATION_DATA_NOTIFY: u16 = 7716;
    pub const REPUTATION_BRIEF_NOTIFY: u16 = 4895;
    pub const REPUTATION_SNEZ_DATA_NOTIFY: u16 = 9540;
    pub const REPUTATION_REQ: u16 = 289;
    pub const REPUTATION_RSP: u16 = 21519;
    pub const REPUTATION_REFRESH_REQ: u16 = 20484;
    pub const REPUTATION_SELECT_REQ: u16 = 26701;
    pub const REPUTATION_CITY_ID_REQ: u16 = 5641;

    #[derive(Clone, PartialEq, Message)]
    pub struct CityReputationSimpleInfo {
        #[prost(uint32, tag = "10")]
        pub level: u32,
        #[prost(uint32, tag = "15")]
        pub city_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CityReputationDataNotify {
        #[prost(message, repeated, tag = "1")]
        pub simple_info_list: Vec<CityReputationSimpleInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReputationBriefNotify {
        #[prost(uint32, repeated, tag = "8")]
        pub reputation_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReputationSnezInfo {
        #[prost(uint32, tag = "2")]
        pub reputation_state: u32,
        #[prost(uint32, tag = "4")]
        pub uid: u32,
        #[prost(uint32, tag = "6")]
        pub current_stage_id: u32,
        #[prost(uint32, tag = "8")]
        pub reputation_id: u32,
        #[prost(uint32, repeated, tag = "12")]
        pub finished_reputation_task_id_list: Vec<u32>,
        #[prost(uint32, tag = "14")]
        pub next_refresh_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReputationSnezDataNotify {
        #[prost(message, optional, tag = "13")]
        pub info: Option<ReputationSnezInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReputationRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "4")]
        pub city_id: u32,
        #[prost(uint32, tag = "5")]
        pub request_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReputationReq {
        #[prost(uint32, tag = "9")]
        pub city_id: u32,
        #[prost(uint32, tag = "10")]
        pub config_id: u32,
    }

    pub const SELECT_WORKTOP_OPTION_REQ: u16 = 9217;
    pub const SELECT_WORKTOP_OPTION_RSP: u16 = 3139;
    pub const COOK_RECIPE_DATA_NOTIFY: u16 = 1727;
    pub const AVATAR_EXPEDITION_ALL_DATA_REQ: u16 = 60;
    pub const AVATAR_EXPEDITION_ALL_DATA_RSP: u16 = 6090;
    pub const AVATAR_EXPEDITION_START_REQ: u16 = 29655;
    pub const AVATAR_EXPEDITION_START_RSP: u16 = 22434;
    pub const AVATAR_EXPEDITION_CALL_BACK_REQ: u16 = 1285;
    pub const AVATAR_EXPEDITION_CALL_BACK_RSP: u16 = 22038;
    pub const AVATAR_EXPEDITION_GET_REWARD_REQ: u16 = 29910;
    pub const AVATAR_EXPEDITION_GET_REWARD_RSP: u16 = 5325;
    pub const AVATAR_EXPEDITION_FINISH_WAIT_REWARD: i32 = 2;
    pub const AVATAR_DIE_ANIMATION_END_REQ: u16 = 23328;
    pub const AVATAR_DIE_ANIMATION_END_RSP: u16 = 6356;
    pub const AVATAR_CHANGE_ELEMENT_TYPE_REQ: u16 = 20965;
    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarChangeElementTypeReq {
        #[prost(uint32, tag = "1")]
        pub area_id: u32,
        #[prost(uint32, tag = "2")]
        pub scene_id: u32,
    }
    pub const AVATAR_EXTRA_LEVEL_UPGRADE_REQ: u16 = 26926;
    pub const AVATAR_EXTRA_LEVEL_UPGRADE_RSP: u16 = 25157;
    pub const UNLOCK_MAP_LAYER_GROUP_REQ: u16 = 27914;
    pub const GET_PLAYER_FRIEND_BRIEF_REQ: u16 = 24685;
    pub const GET_PLAYER_FRIEND_BRIEF_RSP: u16 = 9539;
    pub const PROFILE_PICTURE_CHANGE_REQ: u16 = 28322;
    pub const PROFILE_PICTURE_RSP: u16 = 3204;
    pub const BUY_RESIN_REQ: u16 = 1384;
    pub const BUY_RESIN_RSP: u16 = 2820;
    pub const SPRING_USE_REQ: u16 = 9564;
    pub const SPRING_USE_RSP: u16 = 29429;
    pub const DROP_ITEM_REQ: u16 = 3140;
    pub const DROP_ITEM_RSP: u16 = 27702;
    pub const COOP_UNLOCK_CHAPTER_REQ: u16 = 23684;
    pub const BONUS_ACTIVITY_INFO_REQ: u16 = 9211;
    pub const BONUS_ACTIVITY_INFO_RSP: u16 = 7522;
    pub const PLAYER_PROFILE_REQ: u16 = 8879;
    pub const PLAYER_PROFILE_MENU_REQ: u16 = 28716;

    #[derive(Clone, PartialEq, Message)]
    pub struct SelectWorktopOptionReq {
        #[prost(uint32, tag = "6")]
        pub option_id: u32,
        #[prost(uint32, tag = "8")]
        pub gadget_config_id: u32,
        #[prost(uint32, tag = "13")]
        pub gadget_entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SelectWorktopOptionRsp {
        #[prost(uint32, tag = "4")]
        pub option_id: u32,
        #[prost(uint32, tag = "10")]
        pub gadget_entity_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarExpeditionInfo {
        #[prost(int32, tag = "1")]
        pub state: i32,
        #[prost(uint32, tag = "2")]
        pub exp_id: u32,
        #[prost(uint32, tag = "3")]
        pub hour_time: u32,
        #[prost(uint32, tag = "4")]
        pub start_time: u32,
        #[prost(float, tag = "5")]
        pub shorten_ratio: f32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarExpeditionAllDataRsp {
        #[prost(uint32, repeated, tag = "6")]
        pub open_expedition_list: Vec<u32>,
        #[prost(map = "uint64, message", tag = "8")]
        pub expedition_info_map: std::collections::HashMap<u64, AvatarExpeditionInfo>,
        #[prost(uint32, tag = "11")]
        pub expedition_count_limit: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarExpeditionStartRsp {
        #[prost(map = "uint64, message", tag = "2")]
        pub expedition_info_map: std::collections::HashMap<u64, AvatarExpeditionInfo>,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarExpeditionCallBackReq {
        #[prost(uint64, repeated, tag = "9")]
        pub avatar_guid: Vec<u64>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarExpeditionCallBackRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(map = "uint64, message", tag = "10")]
        pub expedition_info_map: std::collections::HashMap<u64, AvatarExpeditionInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarExpeditionGetRewardReq {
        #[prost(uint64, tag = "2")]
        pub avatar_guid: u64,
        #[prost(bool, tag = "8")]
        pub is_claim_all: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarExpeditionGetRewardRsp {
        #[prost(map = "uint64, message", tag = "9")]
        pub expedition_info_map: std::collections::HashMap<u64, AvatarExpeditionInfo>,
        #[prost(message, repeated, tag = "12")]
        pub expedition_reward_list: Vec<AvatarExpeditionRewardInfo>,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarExpeditionRewardInfo {
        #[prost(message, repeated, tag = "6")]
        pub item_list: Vec<ItemParam>,
        #[prost(message, optional, tag = "9")]
        pub basic_info: Option<AvatarExpeditionBasicInfo>,
        #[prost(message, repeated, tag = "14")]
        pub extra_item_list: Vec<ItemParam>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarDieAnimationEndReq {
        #[prost(uint64, tag = "2")]
        pub die_guid: u64,
        #[prost(message, optional, tag = "11")]
        pub reborn_pos: Option<Vector>,
        #[prost(uint32, tag = "15")]
        pub skill_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarDieAnimationEndRsp {
        #[prost(uint64, tag = "2")]
        pub die_guid: u64,
        #[prost(uint32, tag = "5")]
        pub skill_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarExtraLevelUpgradeReq {
        #[prost(uint32, tag = "4")]
        pub require_level: u32,
        #[prost(uint64, tag = "15")]
        pub avatar_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarExtraLevelUpgradeRsp {
        #[prost(uint64, tag = "1")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "4")]
        pub cur_level: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub old_level: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UnlockMapLayerGroupReq {
        #[prost(uint32, tag = "14")]
        pub group_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetPlayerFriendBriefReq {
        #[prost(uint32, tag = "9")]
        pub param: u32,
        #[prost(uint32, repeated, tag = "12")]
        pub player_uid_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetPlayerFriendBriefRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub param: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ProfilePictureChangeReq {
        #[prost(bool, tag = "4")]
        pub profile_flag: bool,
        #[prost(uint32, tag = "6")]
        pub profile_config_id: u32,
        #[prost(uint32, tag = "8")]
        pub profile_picture_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ProfilePictureRsp {
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BuyResinRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "6")]
        pub cur_value: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SpringUseReq {
        #[prost(uint64, tag = "10")]
        pub guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SpringUseRsp {
        #[prost(uint64, tag = "11")]
        pub guid: u64,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DropItemReq {
        #[prost(message, optional, tag = "5")]
        pub pos: Option<Vector>,
        #[prost(uint64, tag = "9")]
        pub guid: u64,
        #[prost(int32, tag = "12")]
        pub store_type: i32,
        #[prost(uint32, tag = "13")]
        pub count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DropItemRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(int32, tag = "2")]
        pub store_type: i32,
        #[prost(uint64, tag = "11")]
        pub guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BonusActivityInfoRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const PLAYER_PROP_NOTIFY: u16 = 29030;
    pub const PLAYER_PROP_CHANGE_REASON_NOTIFY: u16 = 26146;
    pub const AVATAR_PROP_NOTIFY: u16 = 52;
    pub const AVATAR_EXTRA_LEVEL_NOTIFY: u16 = 4944;
    pub const AVATAR_EXPEDITION_DATA_NOTIFY: u16 = 8411;

    pub const EVT_AVATAR_LOCK_CHAIR_REQ: u16 = 5728;
    pub const EVT_AVATAR_LOCK_CHAIR_RSP: u16 = 26300;

    pub const LEVELUP_CITY_REQ: u16 = 2579;
    pub const LEVELUP_CITY_RSP: u16 = 1190;

    pub const TAKE_CITY_REPUTATION_LEVEL_REWARD_REQ: u16 = 20105;
    pub const TAKE_CITY_REPUTATION_LEVEL_REWARD_RSP: u16 = 4666;
    pub const TAKE_CITY_REPUTATION_EXPLORE_REWARD_REQ: u16 = 20264;
    pub const TAKE_CITY_REPUTATION_EXPLORE_REWARD_RSP: u16 = 9975;
    pub const TAKE_CITY_REPUTATION_PARENT_QUEST_REQ: u16 = 7803;
    pub const TAKE_CITY_REPUTATION_PARENT_QUEST_RSP: u16 = 5522;
    pub const ACCEPT_CITY_REPUTATION_REQUEST_REQ: u16 = 24882;
    pub const ACCEPT_CITY_REPUTATION_REQUEST_RSP: u16 = 9483;
    pub const CANCEL_CITY_REPUTATION_REQUEST_REQ: u16 = 23363;
    pub const CANCEL_CITY_REPUTATION_REQUEST_RSP: u16 = 6683;
    pub const GET_CITY_HUNTING_OFFER_REQ: u16 = 23854;
    pub const GET_CITY_HUNTING_OFFER_RSP: u16 = 21544;

    pub const SET_BATTLE_PASS_VIEWED_REQ: u16 = 24380;
    pub const SET_BATTLE_PASS_VIEWED_RSP: u16 = 6602;

    pub const GET_RELIQUARY_DUST_REQ: u16 = 3031;
    pub const GET_RELIQUARY_DUST_RSP: u16 = 4759;
    pub const GET_RELIQUARY_DUST_SELECT_REQ: u16 = 21111;
    pub const GET_RELIQUARY_DUST_SELECT_RSP: u16 = 21730;

    pub const GET_DUNGEON_ENTRY_EXPLORE_CONDITION_REQ: u16 = 7613;
    pub const GET_DUNGEON_ENTRY_EXPLORE_CONDITION_RSP: u16 = 7473;
    pub const GET_ACTIVITY_SHOP_SHEET_INFO_REQ: u16 = 4035;
    pub const GET_ACTIVITY_SHOP_SHEET_INFO_RSP: u16 = 28074;
    pub const GET_BARGAIN_DATA_REQ: u16 = 21267;
    pub const GET_BARGAIN_DATA_RSP: u16 = 8153;
    pub const TOWER_TEAM_SELECT_REQ: u16 = 1989;
    pub const TOWER_TEAM_SELECT_RSP: u16 = 23962;
    pub const TOWER_ENTER_LEVEL_REQ: u16 = 21418;
    pub const TOWER_ENTER_LEVEL_RSP: u16 = 4687;
    pub const TRY_ENTER_HOME_REQ: u16 = 300;
    pub const TRY_ENTER_HOME_RSP: u16 = 25410;
    pub const CLIENT_TRANSMIT_REQ: u16 = 165;
    pub const CLIENT_TRANSMIT_RSP: u16 = 2224;
    pub const GET_SCENE_AREA_REQ: u16 = 9033;
    pub const GET_SCENE_AREA_RSP: u16 = 4610;
    pub const CHANGE_MP_TEAM_AVATAR_REQ: u16 = 26172;
    pub const CHANGE_MP_TEAM_AVATAR_RSP: u16 = 21591;
    pub const UNLOCK_TRANS_POINT_REQ: u16 = 1400;

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerPropNotify {
        #[prost(map = "uint32, message", tag = "5")]
        pub prop_map: std::collections::HashMap<u32, super::PlayerProperty>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerPropChangeReasonNotify {
        #[prost(float, tag = "1")]
        pub old_value: f32,
        #[prost(float, tag = "13")]
        pub cur_value: f32,
        #[prost(int32, tag = "14")]
        pub reason: i32,
        #[prost(uint32, tag = "15")]
        pub prop_type: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarPropNotify {
        #[prost(uint64, tag = "1")]
        pub avatar_guid: u64,
        #[prost(map = "uint32, int64", tag = "6")]
        pub prop_map: std::collections::HashMap<u32, i64>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarExtraLevelNotify {
        #[prost(uint32, tag = "1")]
        pub extra_level: u32,
        #[prost(uint64, tag = "2")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "9")]
        pub entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarExpeditionBasicInfo {
        #[prost(uint64, tag = "5")]
        pub avatar_guid: u64,
        #[prost(float, tag = "6")]
        pub shorten_ratio: f32,
        #[prost(uint32, tag = "13")]
        pub exp_id: u32,
        #[prost(uint32, tag = "15")]
        pub hour_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarExpeditionStartReq {
        #[prost(message, repeated, tag = "11")]
        pub basic_info_list: Vec<AvatarExpeditionBasicInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarExpeditionDataNotify {
        #[prost(map = "uint64, message", tag = "3")]
        pub expedition_info_map: std::collections::HashMap<u64, AvatarExpeditionInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EvtAvatarLockChairReq {
        #[prost(int32, tag = "2")]
        pub direction: i32,
        #[prost(uint64, tag = "8")]
        pub chair_id: u64,
        #[prost(message, optional, tag = "15")]
        pub position: Option<Vector>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EvtAvatarLockChairRsp {
        #[prost(int32, tag = "4")]
        pub direction: i32,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint64, tag = "6")]
        pub chair_id: u64,
        #[prost(message, optional, tag = "9")]
        pub position: Option<Vector>,
        #[prost(uint32, tag = "12")]
        pub entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CityInfo {
        #[prost(uint32, tag = "5")]
        pub city_id: u32,
        #[prost(uint32, tag = "6")]
        pub level: u32,
        #[prost(uint32, tag = "7")]
        pub crystal_num: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct LevelupCityReq {
        #[prost(uint32, tag = "1")]
        pub scene_id: u32,
        #[prost(uint32, tag = "4")]
        pub area_id: u32,
        #[prost(uint32, tag = "12")]
        pub item_num: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct LevelupCityRsp {
        #[prost(message, optional, tag = "3")]
        pub city_info: Option<CityInfo>,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub area_id: u32,
        #[prost(uint32, tag = "11")]
        pub scene_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeCityReputationLevelRewardReq {
        #[prost(uint32, tag = "2")]
        pub level: u32,
        #[prost(uint32, tag = "11")]
        pub city_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeCityReputationLevelRewardRsp {
        #[prost(uint32, tag = "9")]
        pub city_id: u32,
        #[prost(message, repeated, tag = "10")]
        pub item_list: Vec<ItemParam>,
        #[prost(uint32, tag = "13")]
        pub level: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeCityReputationExploreRewardReq {
        #[prost(uint32, tag = "8")]
        pub city_id: u32,
        #[prost(uint32, repeated, tag = "13")]
        pub explore_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeCityReputationExploreRewardRsp {
        #[prost(uint32, tag = "5")]
        pub city_id: u32,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "10")]
        pub item_list: Vec<ItemParam>,
        #[prost(uint32, repeated, tag = "15")]
        pub explore_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeCityReputationParentQuestReq {
        #[prost(uint32, repeated, tag = "1")]
        pub parent_quest_list: Vec<u32>,
        #[prost(uint32, tag = "14")]
        pub city_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeCityReputationParentQuestRsp {
        #[prost(message, repeated, tag = "6")]
        pub item_list: Vec<ItemParam>,
        #[prost(uint32, tag = "9")]
        pub city_id: u32,
        #[prost(uint32, repeated, tag = "10")]
        pub parent_quest_list: Vec<u32>,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AcceptCityReputationRequestReq {
        #[prost(uint32, tag = "10")]
        pub city_id: u32,
        #[prost(uint32, tag = "12")]
        pub request_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AcceptCityReputationRequestRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, tag = "9")]
        pub config_id: u32,
        #[prost(uint32, tag = "15")]
        pub accept_config_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CancelCityReputationRequestReq {
        #[prost(uint32, tag = "3")]
        pub request_id: u32,
        #[prost(uint32, tag = "4")]
        pub city_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CancelCityReputationRequestRsp {
        #[prost(uint32, tag = "1")]
        pub config_id: u32,
        #[prost(uint32, tag = "7")]
        pub city_id: u32,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetBattlePassViewedReq {
        #[prost(uint32, tag = "10")]
        pub schedule_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetBattlePassViewedRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "5")]
        pub schedule_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquaryDustReq {
        #[prost(uint32, repeated, tag = "1")]
        pub append_prop_type_list: Vec<u32>,
        #[prost(uint64, tag = "4")]
        pub guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquaryDustRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint64, tag = "6")]
        pub guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquaryDustSelectReq {
        #[prost(bool, tag = "12")]
        pub is_use_new: bool,
        #[prost(uint64, tag = "14")]
        pub guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquaryDustSelectRsp {
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetDungeonEntryExploreConditionReq {
        #[prost(uint32, tag = "6")]
        pub dungeon_entry_config_id: u32,
        #[prost(uint32, tag = "9")]
        pub dungeon_entry_scene_point_id: u32,
        #[prost(uint32, tag = "10")]
        pub scene_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetDungeonEntryExploreConditionRsp {
        #[prost(message, optional, tag = "10")]
        pub dungeon_entry_cond: Option<DungeonEntryCond>,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonEntryCond {
        #[prost(int32, tag = "6")]
        pub cond_reason: i32,
        #[prost(uint32, tag = "14")]
        pub param1: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetActivityShopSheetInfoReq {
        #[prost(uint32, tag = "5")]
        pub shop_type: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetActivityShopSheetInfoRsp {
        #[prost(message, repeated, tag = "4")]
        pub sheet_info_list: Vec<ActivityShopSheetInfo>,
        #[prost(uint32, tag = "5")]
        pub shop_type: u32,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityShopSheetInfo {
        #[prost(uint32, tag = "6")]
        pub sheet_id: u32,
        #[prost(uint32, tag = "7")]
        pub begin_time: u32,
        #[prost(uint32, tag = "14")]
        pub end_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetBargainDataReq {
        #[prost(uint32, tag = "2")]
        pub bargain_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetBargainDataRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub bargain_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TowerTeamSelectRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TowerEnterLevelReq {
        #[prost(bool, tag = "10")]
        pub is_restart_floor: bool,
        #[prost(uint32, tag = "14")]
        pub enter_point_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TowerEnterLevelRsp {
        #[prost(uint32, tag = "2")]
        pub floor_id: u32,
        #[prost(uint32, repeated, tag = "9")]
        pub tower_buff_id_list: Vec<u32>,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub level_index: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TryEnterHomeReq {
        #[prost(uint32, tag = "2")]
        pub target_uid: u32,
        #[prost(bool, tag = "6")]
        pub try_home_flag: bool,
        #[prost(uint32, tag = "12")]
        pub target_point: u32,
        #[prost(bool, tag = "13")]
        pub home_flag: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TryEnterHomeRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "9")]
        pub param_list: Vec<u32>,
        #[prost(uint32, tag = "12")]
        pub target_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ClientTransmitReq {
        #[prost(message, optional, tag = "3")]
        pub rot: Option<Vector>,
        #[prost(message, optional, tag = "7")]
        pub pos: Option<Vector>,
        #[prost(uint32, tag = "8")]
        pub scene_id: u32,
        #[prost(int32, tag = "15")]
        pub reason: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ClientTransmitRsp {
        #[prost(int32, tag = "1")]
        pub reason: i32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetCityHuntingOfferReq {
        #[prost(uint32, tag = "6")]
        pub city_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HuntingOfferData {
        #[prost(uint32, tag = "5")]
        pub city_id: u32,
        #[prost(message, optional, tag = "10")]
        pub hunting_pair: Option<HuntingPair>,
        #[prost(int32, tag = "14")]
        pub state: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetCityHuntingOfferRsp {
        #[prost(uint32, tag = "3")]
        pub city_id: u32,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "6")]
        pub hunting_offer_list: Vec<HuntingOfferData>,
        #[prost(uint32, tag = "9")]
        pub next_refresh_time: u32,
        #[prost(uint32, tag = "15")]
        pub cur_week_finished_count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetSceneAreaReq {
        #[prost(uint32, tag = "6")]
        pub belong_uid: u32,
        #[prost(uint32, tag = "11")]
        pub scene_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetSceneAreaRsp {
        #[prost(message, repeated, tag = "5")]
        pub city_info_list: Vec<CityInfo>,
        #[prost(uint32, tag = "9")]
        pub scene_id: u32,
        #[prost(uint32, repeated, tag = "13")]
        pub area_id_list: Vec<u32>,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ChangeMpTeamAvatarReq {
        #[prost(uint64, repeated, tag = "6")]
        pub avatar_guid_list: Vec<u64>,
        #[prost(uint64, tag = "12")]
        pub cur_avatar_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ChangeMpTeamAvatarRsp {
        #[prost(uint64, repeated, tag = "6")]
        pub avatar_guid_list: Vec<u64>,
        #[prost(uint64, tag = "12")]
        pub cur_avatar_guid: u64,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UnlockTransPointReq {
        #[prost(uint32, tag = "1")]
        pub scene_id: u32,
        #[prost(uint32, tag = "8")]
        pub point_id: u32,
    }

    pub const ENTER_WORLD_AREA_REQ: u16 = 28252;
    pub const ENTER_WORLD_AREA_RSP: u16 = 7128;
    pub const TO_THE_MOON_ENTER_SCENE_REQ: u16 = 6156;
    pub const TO_THE_MOON_ENTER_SCENE_RSP: u16 = 6102;
    pub const PULL_RECENT_CHAT_REQ: u16 = 2201;
    pub const PULL_RECENT_CHAT_RSP: u16 = 26992;
    pub const GET_QUEST_LACKING_RESOURCE_REQ: u16 = 28083;
    pub const GET_QUEST_LACKING_RESOURCE_RSP: u16 = 24367;
    pub const GET_AREA_EXPLORE_POINT_REQ: u16 = 5818;
    pub const GET_AREA_EXPLORE_POINT_RSP: u16 = 26713;
    pub const REUNION_BRIEF_INFO_REQ: u16 = 22027;
    pub const REUNION_BRIEF_INFO_RSP: u16 = 22777;
    pub const LAN_V5_GREETING_REQ: u16 = 4203;
    pub const LAN_V5_GREETING_RSP: u16 = 8145;
    pub const FIX_MATH_REQ: u16 = 7417;
    pub const FIX_MATH_RSP: u16 = 7507;
    pub const UI_SETTING_INPUT_TYPE_NOTIFY: u16 = 20316;
    pub const HOME_AVATAR_ALL_FINISH_REWARD_NOTIFY: u16 = 9807;
    #[derive(Clone, PartialEq, prost::Message)]
    pub struct InvestigationCheckReq {
        #[prost(string, tag = "3")]
        pub client_params: String,
        #[prost(uint32, tag = "9")]
        pub item_id: u32,
    }

    #[derive(Clone, PartialEq, prost::Message)]
    pub struct InvestigationCheckRsp {
        #[prost(string, tag = "1")]
        pub client_params: String,
        #[prost(int32, tag = "2")]
        pub retcode: i32,
    }
    pub const SESSION_FLAG_UPDATE_REQ: u16 = 2080;
    pub const APPLICATION_WARMUP_REQ: u16 = 3046;
    pub const CHAT_APPLICATION_WARMUP_REQ: u16 = 3739;
    pub const CLOUDDATA_PICSUPLOADED_REQ: u16 = 20666;
    pub const CONTROL_EMPTY_REQ: u16 = 21387;
    pub const SEARCH_MISMATCH_REQ: u16 = 1636;
    pub const HOME_PING_REQ: u16 = 26597;
    pub const HOME_CHECK_REQ: u16 = 6449;
    pub const HOME_ACK_REQ: u16 = 29476;
    pub const GET_ALL_UNLOCK_NAME_CARD_REQ: u16 = 28256;
    pub const GET_ALL_UNLOCK_NAME_CARD_RSP: u16 = 21665;
    pub const GET_MULTI_AREA_EXPLORE_PERCENT_REQ: u16 = 7372;
    pub const GET_MULTI_AREA_EXPLORE_PERCENT_RSP: u16 = 21233;
    pub const GET_LOCAL_LEGEND_INFO_REQ: u16 = 9879;
    pub const GET_LOCAL_LEGEND_INFO_RSP: u16 = 28216;
    pub const GET_PUSH_TIPS_REWARD_REQ: u16 = 29662;
    pub const GET_PUSH_TIPS_REWARD_RSP: u16 = 21515;
    pub const AVATAR_CARD_CHANGE_REQ: u16 = 25878;
    pub const AVATAR_CARD_CHANGE_RSP: u16 = 7403;
    pub const BEYOND_GET_PLAYER_SOCIAL_DISPLAY_COSTUME_REQ: u16 = 4874;
    pub const BEYOND_GET_PLAYER_SOCIAL_DISPLAY_COSTUME_RSP: u16 = 3798;
    pub const DELETE_FRIEND_REQ: u16 = 27735;
    pub const DELETE_FRIEND_RSP: u16 = 23536;
    pub const HUNTING_GIVE_UP_REQ: u16 = 20546;
    pub const HUNTING_GIVE_UP_RSP: u16 = 7478;
    pub const DUNGEON_ENTRY_INFO_REQ: u16 = 1047;
    pub const DUNGEON_ENTRY_INFO_RSP: u16 = 29624;
    pub const DUNGEON_QUICK_OPEN_REQ: u16 = 26479;
    pub const DUNGEON_QUICK_OPEN_RSP: u16 = 3820;
    pub const DUNGEON_LOWER_DIFFICULTY_REQ: u16 = 26219;
    pub const DUNGEON_LOWER_DIFFICULTY_RSP: u16 = 29068;
    pub const DUNGEON_DIE_OPTION_REQ: u16 = 4863;
    pub const DUNGEON_DIE_OPTION_RSP: u16 = 26771;
    pub const DUNGEON_PLAYER_DIE_REQ: u16 = 29732;
    pub const DUNGEON_PLAYER_DIE_RSP: u16 = 5969;
    pub const DUNGEON_INTERRUPT_CHALLENGE_REQ: u16 = 21084;
    pub const DUNGEON_INTERRUPT_CHALLENGE_RSP: u16 = 21816;
    pub const GET_DUNGEON_ENTRY_FIRST_PASS_REWARD_STATUS_REQ: u16 = 9487;
    pub const GET_DUNGEON_ENTRY_FIRST_PASS_REWARD_STATUS_RSP: u16 = 7199;
    pub const GET_FOCUS_MODE_CONFLICT_PARENT_QUEST_REQ: u16 = 4416;
    pub const GET_FOCUS_MODE_CONFLICT_PARENT_QUEST_RSP: u16 = 9209;
    pub const GET_RELIQUARY_LOCK_GENERAL_OPTION_REQ: u16 = 27604;
    pub const GET_RELIQUARY_LOCK_GENERAL_OPTION_RSP: u16 = 29324;
    pub const GET_RELIQUARY_OFFERING_REQ: u16 = 2857;
    pub const GET_RELIQUARY_OFFERING_RSP: u16 = 7474;
    pub const GET_RELIQUARY_TRANSFER_REQ: u16 = 24712;
    pub const GET_RELIQUARY_TRANSFER_RSP: u16 = 27751;
    pub const HOME_CHANGE_MODULE_REQ: u16 = 4242;
    pub const HOME_CHANGE_MODULE_RSP: u16 = 2156;
    pub const HOME_CHOOSE_MODULE_REQ: u16 = 3768;
    pub const HOME_CHOOSE_MODULE_RSP: u16 = 27077;
    pub const HOME_CHANGE_EDIT_MODE_REQ: u16 = 27687;
    pub const HOME_CHANGE_EDIT_MODE_RSP: u16 = 28402;
    pub const HOME_PRE_CHANGE_EDIT_MODE_NOTIFY: u16 = 25088;
    pub const GET_HOME_LEVEL_UP_REWARD_REQ: u16 = 27168;
    pub const GET_HOME_LEVEL_UP_REWARD_RSP: u16 = 4128;
    pub const GET_HOME_EXCHANGE_WOOD_INFO_REQ: u16 = 8425;
    pub const GET_HOME_EXCHANGE_WOOD_INFO_RSP: u16 = 26155;
    pub const HOME_AVATAR_REWARD_EVENT_GET_REQ: u16 = 7872;
    pub const HOME_AVATAR_REWARD_EVENT_GET_RSP: u16 = 26341;
    pub const FURNITURE_MAKE_SLOT_UNLOCK_REQ: u16 = 835;
    pub const FURNITURE_MAKE_SLOT_UNLOCK_RSP: u16 = 22737;
    pub const TRIBAL_REPUTATION_REQ: u16 = 6321;
    pub const TRIBAL_REPUTATION_EXPLORE_ID_REQ: u16 = 177;
    pub const REPUTATION_REFRESH_CITY_ID_REQ: u16 = 9478;
    pub const EVT_ENTITY_START_DIE_END_NOTIFY: u16 = 6898;
    pub const EVT_DESTROY_GADGET_NOTIFY: u16 = 20537;

    #[derive(Clone, PartialEq, Message)]
    pub struct EvtDestroyGadgetNotify {
        #[prost(uint32, tag = "11")]
        pub entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EvtEntityStartDieEndNotify {
        #[prost(bool, tag = "1")]
        pub immediately: bool,
        #[prost(int32, tag = "2")]
        pub forward_type: i32,
        #[prost(uint32, tag = "6")]
        pub die_state_flag: u32,
        #[prost(uint32, tag = "14")]
        pub entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EnterWorldAreaReq {
        #[prost(uint32, tag = "2")]
        pub area_type: u32,
        #[prost(uint32, tag = "11")]
        pub area_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EnterWorldAreaRsp {
        #[prost(uint32, tag = "6")]
        pub area_id: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub area_type: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ToTheMoonEnterSceneReq {
        #[prost(uint32, tag = "6")]
        pub config_id: u32,
        #[prost(uint32, tag = "7")]
        pub entry_id: u32,
        #[prost(uint32, tag = "11")]
        pub scene_id: u32,
        #[prost(uint32, tag = "14")]
        pub version: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ToTheMoonEnterSceneRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PullRecentChatReq {
        #[prost(uint32, tag = "4")]
        pub begin_sequence: u32,
        #[prost(uint32, tag = "13")]
        pub pull_num: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PullRecentChatRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetQuestLackingResourceReq {
        #[prost(uint32, tag = "11")]
        pub quest_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetQuestLackingResourceRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, tag = "10")]
        pub quest_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetAreaExplorePointReq {
        #[prost(uint32, repeated, tag = "11")]
        pub area_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetAreaExplorePointRsp {
        #[prost(uint32, repeated, tag = "6")]
        pub explore_point_list: Vec<u32>,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "9")]
        pub area_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReunionBriefInfoRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(bool, tag = "15")]
        pub is_activate: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct LanV5GreetingRsp {
        #[prost(string, repeated, tag = "1")]
        pub v5_greeting_str_list: Vec<String>,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FixMathRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetAllUnlockNameCardRsp {
        #[prost(uint32, repeated, tag = "8")]
        pub name_card_list: Vec<u32>,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetMultiAreaExplorePercentReq {
        #[prost(uint32, repeated, tag = "10")]
        pub area_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetMultiAreaExplorePercentRsp {
        #[prost(uint32, repeated, tag = "2")]
        pub area_id_list: Vec<u32>,
        #[prost(uint32, tag = "5")]
        pub area_explore_percent: u32,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetLocalLegendInfoReq {
        #[prost(uint32, repeated, tag = "8")]
        pub local_legend_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct LocalLegendMonsterInfo {
        #[prost(uint32, tag = "2")]
        pub next_refresh_time: u32,
        #[prost(uint32, tag = "4")]
        pub scene_id: u32,
        #[prost(message, optional, tag = "5")]
        pub pos: Option<Vector>,
        #[prost(uint32, tag = "6")]
        pub local_legend_id: u32,
        #[prost(bool, tag = "7")]
        pub is_alive: bool,
        #[prost(uint32, tag = "13")]
        pub legend_monster_id: u32,
        #[prost(uint32, tag = "14")]
        pub map_layer_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetLocalLegendInfoRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "9")]
        pub local_legend_id_list: Vec<u32>,
        #[prost(message, repeated, tag = "13")]
        pub monster_info_list: Vec<LocalLegendMonsterInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetPushTipsRewardReq {
        #[prost(uint32, repeated, tag = "1")]
        pub push_tips_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetPushTipsRewardRsp {
        #[prost(uint32, repeated, tag = "6")]
        pub push_tips_id_list: Vec<u32>,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarCardChangeReq {
        #[prost(uint64, tag = "8")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "14")]
        pub count: u32,
        #[prost(uint32, tag = "15")]
        pub item_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarCardChangeRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGetPlayerSocialDisplayCostumeReq {
        #[prost(uint32, tag = "11")]
        pub target_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGetPlayerSocialDisplayCostumeRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(message, optional, tag = "4")]
        pub display_costume_entry: Option<DisplayCostumeEntry>,
        #[prost(uint32, tag = "9")]
        pub target_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DisplayCostumeEntry {
        #[prost(message, repeated, tag = "1")]
        pub beyond_costume_entry_list: Vec<BeyondCostumeEntry>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCostumeEntry {
        #[prost(uint32, tag = "1")]
        pub avatar_id: u32,
        #[prost(message, repeated, tag = "2")]
        pub beyond_costume_set_info_list: Vec<super::BeyondCostumeSetInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DeleteFriendReq {
        #[prost(uint32, tag = "9")]
        pub target_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DeleteFriendRsp {
        #[prost(uint32, tag = "7")]
        pub target_uid: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HuntingPair {
        #[prost(uint32, tag = "4")]
        pub monster_config_id: u32,
        #[prost(uint32, tag = "7")]
        pub refresh_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HuntingGiveUpReq {
        #[prost(message, optional, tag = "14")]
        pub hunting_pair: Option<HuntingPair>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HuntingGiveUpRsp {
        #[prost(message, optional, tag = "5")]
        pub hunting_pair: Option<HuntingPair>,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonEntryInfoReq {
        #[prost(bool, tag = "1")]
        pub dungeon_flag: bool,
        #[prost(uint32, tag = "4")]
        pub scene_id: u32,
        #[prost(uint32, tag = "11")]
        pub point_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonEntryInfo {
        #[prost(uint32, tag = "1")]
        pub cur_progress: u32,
        #[prost(uint32, tag = "3")]
        pub next_refresh_time: u32,
        #[prost(uint32, tag = "8")]
        pub dungeon_id: u32,
        #[prost(bool, tag = "9")]
        pub is_passed: bool,
        #[prost(uint32, tag = "13")]
        pub max_boss_chest_num: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonEntryPointInfo {
        #[prost(uint32, tag = "2")]
        pub first_pass_reward_status: u32,
        #[prost(uint32, tag = "11")]
        pub recommend_dungeon_id: u32,
        #[prost(message, repeated, tag = "13")]
        pub dungeon_entry_list: Vec<DungeonEntryInfo>,
        #[prost(uint32, tag = "14")]
        pub scene_id: u32,
        #[prost(uint32, tag = "15")]
        pub point_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonEntryInfoRsp {
        #[prost(message, repeated, tag = "2")]
        pub dungeon_entry_point_list: Vec<DungeonEntryPointInfo>,
        #[prost(uint32, tag = "6")]
        pub point_id: u32,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "9")]
        pub dungeon_entry_list: Vec<DungeonEntryInfo>,
        #[prost(bool, tag = "10")]
        pub dungeon_flag: bool,
        #[prost(uint32, tag = "13")]
        pub first_pass_reward_status: u32,
        #[prost(uint32, tag = "15")]
        pub recommend_dungeon_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonQuickOpenReq {
        #[prost(uint32, tag = "15")]
        pub dungeon_entry_config_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonQuickOpenRsp {
        #[prost(uint32, tag = "2")]
        pub dungeon_entry_config_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonLowerDifficultyReq {
        #[prost(uint32, tag = "6")]
        pub dungeon_id: u32,
        #[prost(uint32, tag = "7")]
        pub lower_difficulty_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonLowerDifficultyRsp {
        #[prost(uint32, tag = "12")]
        pub dungeon_id: u32,
        #[prost(uint32, tag = "13")]
        pub lower_difficulty_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonDieOptionReq {
        #[prost(int32, tag = "1")]
        pub die_option: i32,
        #[prost(bool, tag = "4")]
        pub is_quit_immediately: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonDieOptionRsp {
        #[prost(int32, tag = "1")]
        pub die_option: i32,
        #[prost(uint32, tag = "2")]
        pub revive_count: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonPlayerDieRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonInterruptChallengeReq {
        #[prost(uint32, tag = "3")]
        pub challenge_id: u32,
        #[prost(uint32, tag = "6")]
        pub challenge_index: u32,
        #[prost(uint32, tag = "7")]
        pub group_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonInterruptChallengeRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub challenge_index: u32,
        #[prost(uint32, tag = "12")]
        pub group_id: u32,
        #[prost(uint32, tag = "14")]
        pub challenge_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonCandidateTeamLeaveRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetDungeonEntryFirstPassRewardStatusRsp {
        #[prost(uint32, repeated, tag = "1")]
        pub dungeon_config_id_list: Vec<u32>,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "8")]
        pub dungeon_entry_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetFocusModeConflictParentQuestReq {
        #[prost(bool, tag = "4")]
        pub parent_quest_flag: bool,
        #[prost(uint32, tag = "5")]
        pub parent_quest_id: u32,
        #[prost(bool, tag = "10")]
        pub conflict_quest_flag: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetFocusModeConflictParentQuestRsp {
        #[prost(bool, tag = "2")]
        pub conflict_quest_flag: bool,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "8")]
        pub conflict_config_id_list: Vec<u32>,
        #[prost(uint32, tag = "9")]
        pub parent_quest_id: u32,
        #[prost(uint32, repeated, tag = "15")]
        pub quest_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquaryLockGeneralOptionRsp {
        #[prost(uint32, repeated, tag = "1")]
        pub reliquary_entry_id_list: Vec<u32>,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "15")]
        pub reliquary_config_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquaryOfferingReq {
        #[prost(uint32, tag = "2")]
        pub schedule_id: u32,
        #[prost(message, repeated, tag = "4")]
        pub item_list: Vec<ItemParam>,
        #[prost(uint64, repeated, tag = "6")]
        pub reliquary_guid_list: Vec<u64>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquaryOfferingRsp {
        #[prost(message, repeated, tag = "2")]
        pub item_list: Vec<ItemParam>,
        #[prost(uint64, repeated, tag = "4")]
        pub reliquary_guid_list: Vec<u64>,
        #[prost(uint32, tag = "6")]
        pub schedule_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquaryTransferReq {
        #[prost(uint64, repeated, tag = "6")]
        pub guid_list: Vec<u64>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquaryTransferRsp {
        #[prost(uint32, tag = "5")]
        pub reliquary_entry_id: u32,
        #[prost(uint32, tag = "8")]
        pub reliquary_group_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub reliquary_config_id: u32,
        #[prost(message, repeated, tag = "14")]
        pub transfer_item_list: Vec<ItemParam>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeChangeModuleReq {
        #[prost(uint32, tag = "2")]
        pub target_module_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeChangeModuleRsp {
        #[prost(uint32, tag = "9")]
        pub target_module_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeChooseModuleReq {
        #[prost(uint32, tag = "8")]
        pub module_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeChooseModuleRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "4")]
        pub module_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeChangeEditModeReq {
        #[prost(bool, tag = "11")]
        pub is_enter_edit_mode: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomePreChangeEditModeNotify {
        #[prost(bool, tag = "4")]
        pub is_enter_edit_mode: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeChangeEditModeRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(bool, tag = "11")]
        pub is_enter_edit_mode: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetHomeLevelUpRewardReq {
        #[prost(uint32, tag = "14")]
        pub level: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetHomeLevelUpRewardRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "9")]
        pub level: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetHomeExchangeWoodInfoRsp {
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeAvatarRewardEventGetReq {
        #[prost(uint32, tag = "7")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "8")]
        pub event_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeAvatarRewardEventGetRsp {
        #[prost(uint32, tag = "1")]
        pub event_id: u32,
        #[prost(message, repeated, tag = "3")]
        pub item_list: Vec<ItemParam>,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FurnitureMakeSlotUnlockReq {
        #[prost(uint32, tag = "6")]
        pub furniture_make_slot_num: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FurnitureMakeSlotUnlockRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub furniture_make_slot_num: u32,
    }

    pub const BACK_MY_WORLD_REQ: u16 = 28543;
    pub const BACK_MY_WORLD_RSP: u16 = 5124;
    pub const PLAYER_APPLY_ENTER_MP_REQ: u16 = 8655;
    pub const PLAYER_APPLY_ENTER_MP_RSP: u16 = 456;
    pub const SCENE_KICK_PLAYER_REQ: u16 = 6826;
    pub const SCENE_KICK_PLAYER_RSP: u16 = 3267;
    pub const MP_PLAY_OWNER_CHECK_REQ: u16 = 26089;
    pub const MP_PLAY_OWNER_CHECK_RSP: u16 = 9365;
    pub const MP_PLAY_OWNER_START_INVITE_REQ: u16 = 22180;
    pub const MP_PLAY_OWNER_START_INVITE_RSP: u16 = 4807;
    pub const MP_PLAY_GUEST_REPLY_INVITE_REQ: u16 = 8391;
    pub const MP_PLAY_GUEST_REPLY_INVITE_RSP: u16 = 2812;
    pub const SCENE_PLAY_GUEST_REPLY_INVITE_REQ: u16 = 29837;
    pub const SCENE_PLAY_GUEST_REPLY_INVITE_RSP: u16 = 3527;
    pub const ENTER_FISHING_REQ: u16 = 25368;
    pub const ENTER_FISHING_RSP: u16 = 23115;
    pub const START_FISHING_REQ: u16 = 23935;
    pub const START_FISHING_RSP: u16 = 22220;
    pub const TOWER_BUFF_SELECT_REQ: u16 = 24761;
    pub const TOWER_BUFF_SELECT_RSP: u16 = 4839;
    pub const TOWER_GET_FLOOR_STAR_REWARD_REQ: u16 = 6292;
    pub const TOWER_GET_FLOOR_STAR_REWARD_RSP: u16 = 27116;
    pub const TOWER_RECORD_HANDBOOK_REQ: u16 = 1683;
    pub const TOWER_RECORD_HANDBOOK_RSP: u16 = 6037;
    pub const TAKE_TOWER_SKIP_REWARD_REQ: u16 = 29495;
    pub const TAKE_TOWER_SKIP_REWARD_RSP: u16 = 3706;
    pub const ROLE_COMBAT_SET_RENT_AVATAR_REQ: u16 = 29464;
    pub const ROLE_COMBAT_SET_RENT_AVATAR_RSP: u16 = 27468;
    pub const GCGDS_CHANGE_CARD_FACE_REQ: u16 = 3746;
    pub const GCGDS_CHANGE_CARD_FACE_RSP: u16 = 3260;
    pub const GCGDS_CHANGE_DECK_NAME_REQ: u16 = 7657;
    pub const GCGDS_CHANGE_DECK_NAME_RSP: u16 = 23827;
    pub const GCG_GROWTH_LEVEL_TAKE_REWARD_REQ: u16 = 26925;
    pub const GCG_GROWTH_LEVEL_TAKE_REWARD_RSP: u16 = 8216;
    pub const GCG_REPLAY_SET_FAVORITE_REQ: u16 = 22138;
    pub const GCG_REPLAY_SET_FAVORITE_RSP: u16 = 27801;
    pub const GCG_INVITE_GUEST_BATTLE_REQ: u16 = 24587;
    pub const GCG_INVITE_GUEST_BATTLE_RSP: u16 = 3933;
    pub const GCGTC_INVITE_REQ: u16 = 25920;
    pub const GCGTC_INVITE_RSP: u16 = 22493;
    pub const SET_CODEX_PUSHTIPS_READ_REQ: u16 = 621;
    pub const SET_CODEX_PUSHTIPS_READ_RSP: u16 = 24920;
    pub const SET_RELIQUARY_STAR_STATE_REQ: u16 = 20545;
    pub const SET_RELIQUARY_STAR_STATE_RSP: u16 = 26792;
    pub const RELIQUARY_PROMOTE_REQ: u16 = 25102;
    pub const RELIQUARY_PROMOTE_RSP: u16 = 26976;
    pub const GET_RELIQUARY_PURCHASE_REQ: u16 = 27686;
    pub const GET_RELIQUARY_PURCHASE_RSP: u16 = 8830;
    pub const FOCUS_AVATAR_REQ: u16 = 20561;
    pub const FOCUS_AVATAR_RSP: u16 = 565;
    pub const FINISH_MAIN_COOP_REQ: u16 = 4500;
    pub const FINISH_MAIN_COOP_RSP: u16 = 8516;
    pub const TAKE_COOP_REWARD_REQ: u16 = 7963;
    pub const TAKE_COOP_REWARD_RSP: u16 = 26543;
    pub const TAKE_REGION_SEARCH_REWARD_REQ: u16 = 23582;
    pub const TAKE_REGION_SEARCH_REWARD_RSP: u16 = 3753;
    pub const EXECUTE_GADGET_LUA_REQ: u16 = 29570;
    pub const EXECUTE_GADGET_LUA_RSP: u16 = 6516;
    pub const TAKE_DUNGEON_ENTRY_FIRST_PASS_REWARD_REQ: u16 = 29179;
    pub const TAKE_DUNGEON_ENTRY_FIRST_PASS_REWARD_RSP: u16 = 37064;
    pub const DUNGEON_CANDIDATE_TEAM_INVITE_REQ: u16 = 5630;
    pub const DUNGEON_CANDIDATE_TEAM_INVITE_RSP: u16 = 9508;
    pub const PERSISTENT_DUNGEON_SWITCH_AVATAR_REQ: u16 = 4124;
    pub const PERSISTENT_DUNGEON_SWITCH_AVATAR_RSP: u16 = 24381;
    pub const MUSIC_GAME_BOOK_SAVE_MODS_REQ: u16 = 3949;
    pub const MUSIC_GAME_BOOK_SAVE_MODS_RSP: u16 = 1293;
    pub const PHOTO_ACTIVITY_FINISH_REQ: u16 = 6851;
    pub const PHOTO_ACTIVITY_FINISH_RSP: u16 = 26449;
    pub const BEYOND_PHOTO_START_REQ: u16 = 537;
    pub const BEYOND_PHOTO_START_RSP: u16 = 7882;
    pub const TAKE_BEYOND_BATTLE_PASS_MISSION_POINT_REQ: u16 = 28105;
    pub const TAKE_BEYOND_BATTLE_PASS_MISSION_POINT_RSP: u16 = 25415;
    pub const HOME_AVATAR_SUMMON_EVENT_REQ: u16 = 23487;
    pub const HOME_AVATAR_SUMMON_EVENT_RSP: u16 = 22650;
    pub const HOME_AVATAR_SUMMON_FINISH_REQ: u16 = 20610;
    pub const HOME_AVATAR_SUMMON_FINISH_RSP: u16 = 1747;
    pub const HOME_DELETE_BLUEPRINT_REQ: u16 = 22423;
    pub const HOME_DELETE_BLUEPRINT_RSP: u16 = 5387;
    pub const HOME_KICK_PLAYER_REQ: u16 = 22119;
    pub const HOME_KICK_PLAYER_RSP: u16 = 1097;
    pub const HOME_MODULE_SEEN_REQ: u16 = 29567;
    pub const HOME_MODULE_SEEN_RSP: u16 = 23806;
    pub const HOME_PLANT_SEED_REQ: u16 = 21657;
    pub const HOME_PLANT_SEED_RSP: u16 = 28650;
    pub const HOME_SAVE_ARRANGEMENT_NO_CHANGE_REQ: u16 = 27611;
    pub const HOME_SAVE_ARRANGEMENT_NO_CHANGE_RSP: u16 = 6682;
    pub const HOME_SCENE_INIT_FINISH_REQ: u16 = 26421;
    pub const HOME_SCENE_INIT_FINISH_RSP: u16 = 21237;
    pub const HOME_SET_BLUEPRINT_FRIEND_OPTION_REQ: u16 = 28764;
    pub const HOME_SET_BLUEPRINT_FRIEND_OPTION_RSP: u16 = 924;
    pub const HOME_SET_BLUEPRINT_SLOT_OPTION_REQ: u16 = 29605;
    pub const HOME_SET_BLUEPRINT_SLOT_OPTION_RSP: u16 = 9332;

    #[derive(Clone, PartialEq, Message)]
    pub struct BackMyWorldRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerApplyEnterMpReq {
        #[prost(uint32, tag = "15")]
        pub target_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerApplyEnterMpRsp {
        #[prost(uint32, tag = "2")]
        pub target_uid: u32,
        #[prost(uint32, tag = "7")]
        pub param: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SceneKickPlayerReq {
        #[prost(uint32, tag = "7")]
        pub target_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SceneKickPlayerRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub target_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MpPlayOwnerCheckReq {
        #[prost(uint32, tag = "5")]
        pub mp_play_id: u32,
        #[prost(bool, tag = "13")]
        pub is_skip_match: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MpPlayOwnerCheckRsp {
        #[prost(bool, tag = "6")]
        pub is_skip_match: bool,
        #[prost(uint32, tag = "8")]
        pub wrong_uid: u32,
        #[prost(uint32, tag = "13")]
        pub mp_play_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MpPlayOwnerStartInviteReq {
        #[prost(bool, tag = "7")]
        pub is_skip_match: bool,
        #[prost(uint32, tag = "9")]
        pub mp_play_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MpPlayOwnerStartInviteRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(bool, tag = "7")]
        pub is_skip_match: bool,
        #[prost(uint32, tag = "8")]
        pub mp_play_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MpPlayGuestReplyInviteReq {
        #[prost(bool, tag = "1")]
        pub is_agree: bool,
        #[prost(uint32, tag = "4")]
        pub mp_play_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MpPlayGuestReplyInviteRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub mp_play_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ScenePlayGuestReplyInviteReq {
        #[prost(bool, tag = "2")]
        pub is_agree: bool,
        #[prost(uint32, tag = "7")]
        pub play_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ScenePlayGuestReplyInviteRsp {
        #[prost(uint32, tag = "2")]
        pub play_id: u32,
        #[prost(bool, tag = "9")]
        pub is_agree: bool,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EnterFishingReq {
        #[prost(uint32, tag = "14")]
        pub fish_pool_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EnterFishingRsp {
        #[prost(uint32, tag = "4")]
        pub fish_pool_id: u32,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct StartFishingReq {
        #[prost(uint32, tag = "5")]
        pub fish_pool_id: u32,
        #[prost(uint32, tag = "13")]
        pub rod_entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct StartFishingRsp {
        #[prost(uint32, tag = "2")]
        pub fish_pool_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TowerBuffSelectReq {
        #[prost(uint32, tag = "4")]
        pub tower_buff_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TowerBuffSelectRsp {
        #[prost(uint32, tag = "5")]
        pub tower_buff_id: u32,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TowerGetFloorStarRewardReq {
        #[prost(uint32, tag = "10")]
        pub floor_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TowerGetFloorStarRewardRsp {
        #[prost(uint32, tag = "8")]
        pub floor_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TowerRecordHandbookRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeTowerSkipRewardRsp {
        #[prost(bool, tag = "4")]
        pub is_reward_taken: bool,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatSetRentAvatarReq {
        #[prost(uint32, repeated, tag = "2")]
        pub combat_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatSetRentAvatarRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "10")]
        pub combat_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgdsChangeCardFaceReq {
        #[prost(uint32, tag = "2")]
        pub card_id: u32,
        #[prost(uint32, tag = "10")]
        pub face_type: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgdsChangeCardFaceRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub face_type: u32,
        #[prost(uint32, tag = "13")]
        pub card_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgdsChangeDeckNameReq {
        #[prost(bool, tag = "3")]
        pub is_only_check: bool,
        #[prost(string, tag = "5")]
        pub name: String,
        #[prost(uint32, tag = "12")]
        pub deck_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgdsChangeDeckNameRsp {
        #[prost(string, tag = "3")]
        pub name: String,
        #[prost(bool, tag = "4")]
        pub is_only_check: bool,
        #[prost(uint32, tag = "7")]
        pub deck_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgGrowthLevelTakeRewardReq {
        #[prost(uint32, tag = "10")]
        pub level: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgGrowthLevelTakeRewardRsp {
        #[prost(uint32, tag = "8")]
        pub level: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgReplaySetFavoriteReq {
        #[prost(bool, tag = "2")]
        pub is_favorite: bool,
        #[prost(uint32, tag = "12")]
        pub id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgReplaySetFavoriteRsp {
        #[prost(bool, tag = "1")]
        pub is_favorite: bool,
        #[prost(uint32, tag = "13")]
        pub id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgInviteGuestBattleReq {
        #[prost(uint32, tag = "3")]
        pub festival_mode_type: u32,
        #[prost(uint32, tag = "12")]
        pub uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgInviteGuestBattleRsp {
        #[prost(uint32, tag = "2")]
        pub confirm_end_time: u32,
        #[prost(uint32, tag = "4")]
        pub festival_mode_type: u32,
        #[prost(uint32, tag = "6")]
        pub uid: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub punish_end_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgtcInviteReq {
        #[prost(uint32, tag = "10")]
        pub character_id: u32,
        #[prost(uint32, tag = "12")]
        pub level_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgtcInviteRsp {
        #[prost(uint32, tag = "2")]
        pub character_id: u32,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetCodexPushtipsReadReq {
        #[prost(uint32, tag = "1")]
        pub codex_id: u32,
        #[prost(uint32, tag = "4")]
        pub type_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetCodexPushtipsReadRsp {
        #[prost(uint32, tag = "6")]
        pub type_id: u32,
        #[prost(uint32, tag = "7")]
        pub codex_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetReliquaryStarStateReq {
        #[prost(uint64, tag = "6")]
        pub target_reliquary_guid: u64,
        #[prost(bool, tag = "14")]
        pub is_relic_starred: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetReliquaryStarStateRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint64, tag = "10")]
        pub target_reliquary_guid: u64,
        #[prost(bool, tag = "14")]
        pub is_relic_starred: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryPromoteReq {
        #[prost(uint64, tag = "11")]
        pub item_guid: u64,
        #[prost(uint64, tag = "13")]
        pub target_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryPromoteRsp {
        #[prost(uint32, repeated, tag = "1")]
        pub reliquary_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "5")]
        pub reliquary_config_id_list: Vec<u32>,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint64, tag = "9")]
        pub target_reliquary_guid: u64,
        #[prost(uint32, tag = "14")]
        pub reliquary_id: u32,
        #[prost(uint32, tag = "15")]
        pub promote_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquaryPurchaseReq {
        #[prost(uint32, repeated, tag = "3")]
        pub append_prop_type_list: Vec<u32>,
        #[prost(uint32, tag = "10")]
        pub config_id: u32,
        #[prost(uint32, tag = "11")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "13")]
        pub reliquary_entry_id: u32,
        #[prost(uint32, tag = "14")]
        pub reliquary_config_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquaryPurchaseRsp {
        #[prost(uint32, tag = "4")]
        pub config_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub schedule_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FocusAvatarReq {
        #[prost(uint64, tag = "7")]
        pub avatar_guid: u64,
        #[prost(bool, tag = "14")]
        pub is_focus: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FocusAvatarRsp {
        #[prost(uint64, tag = "1")]
        pub avatar_guid: u64,
        #[prost(bool, tag = "7")]
        pub is_focus: bool,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FinishMainCoopReq {
        #[prost(uint32, tag = "3")]
        pub id: u32,
        #[prost(uint32, tag = "6")]
        pub ending_save_point_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FinishMainCoopRsp {
        #[prost(uint32, tag = "2")]
        pub id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub ending_save_point_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeCoopRewardReq {
        #[prost(uint32, tag = "11")]
        pub reward_config_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeCoopRewardRsp {
        #[prost(uint32, tag = "10")]
        pub reward_config_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeRegionSearchRewardReq {
        #[prost(uint32, tag = "1")]
        pub id: u32,
        #[prost(uint32, tag = "10")]
        pub search_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeRegionSearchRewardRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub id: u32,
        #[prost(uint32, tag = "12")]
        pub search_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ExecuteGadgetLuaReq {
        #[prost(int32, tag = "4")]
        pub param1: i32,
        #[prost(uint32, tag = "5")]
        pub source_entity_id: u32,
        #[prost(int32, tag = "6")]
        pub param3: i32,
        #[prost(int32, tag = "8")]
        pub param2: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ExecuteGadgetLuaRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeDungeonEntryFirstPassRewardReq {
        #[prost(uint32, repeated, tag = "13")]
        pub pass_reward_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeDungeonEntryFirstPassRewardRsp {
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonCandidateTeamInviteReq {
        #[prost(uint32, repeated, tag = "4")]
        pub player_uids: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonCandidateTeamInviteRsp {
        #[prost(uint32, repeated, tag = "2")]
        pub invalid_player_uids: Vec<u32>,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PersistentDungeonSwitchAvatarReq {
        #[prost(uint64, tag = "2")]
        pub cur_avatar_guid: u64,
        #[prost(uint64, repeated, tag = "8")]
        pub avatar_team_guid_list: Vec<u64>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PersistentDungeonSwitchAvatarRsp {
        #[prost(uint64, repeated, tag = "1")]
        pub avatar_team_guid_list: Vec<u64>,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint64, tag = "14")]
        pub cur_avatar_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MusicGameBookSaveModsReq {
        #[prost(uint32, repeated, tag = "12")]
        pub game_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MusicGameBookSaveModsRsp {
        #[prost(uint32, repeated, tag = "13")]
        pub game_id_list: Vec<u32>,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PhotoActivityFinishReq {
        #[prost(bool, tag = "1")]
        pub is_succ: bool,
        #[prost(bool, tag = "3")]
        pub need_continuous_shot: bool,
        #[prost(uint32, tag = "8")]
        pub pos_id: u32,
        #[prost(uint32, repeated, tag = "10")]
        pub photo_id_list: Vec<u32>,
        #[prost(uint32, tag = "11")]
        pub check_root_id: u32,
        #[prost(uint32, repeated, tag = "14")]
        pub photo_activity_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PhotoActivityFinishRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub pos_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondPhotoStartReq {
        #[prost(uint32, tag = "6")]
        pub beyond_config_id: u32,
        #[prost(uint32, tag = "8")]
        pub index: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondPhotoStartRsp {
        #[prost(uint32, tag = "1")]
        pub index: u32,
        #[prost(string, tag = "2")]
        pub beyond_photo_str: String,
        #[prost(uint32, tag = "3")]
        pub beyond_config_id: u32,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(string, tag = "6")]
        pub url: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeBeyondBattlePassMissionPointReq {
        #[prost(uint32, repeated, tag = "6")]
        pub mission_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeBeyondBattlePassMissionPointRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "13")]
        pub mission_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeAvatarSummonEventReq {
        #[prost(uint32, tag = "7")]
        pub guid: u32,
        #[prost(uint32, tag = "11")]
        pub suit_id: u32,
        #[prost(uint32, tag = "15")]
        pub avatar_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeAvatarSummonEventRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub event_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeAvatarSummonFinishReq {
        #[prost(uint32, tag = "8")]
        pub event_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeAvatarSummonFinishRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "13")]
        pub event_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeDeleteBlueprintReq {
        #[prost(uint32, tag = "10")]
        pub slot_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeDeleteBlueprintRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub slot_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeKickPlayerReq {
        #[prost(uint32, tag = "4")]
        pub target_uid: u32,
        #[prost(bool, tag = "13")]
        pub is_kick_all: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeKickPlayerRsp {
        #[prost(bool, tag = "5")]
        pub is_kick_all: bool,
        #[prost(uint32, tag = "7")]
        pub target_uid: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeModuleSeenReq {
        #[prost(uint32, repeated, tag = "5")]
        pub seen_module_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeModuleSeenRsp {
        #[prost(uint32, repeated, tag = "1")]
        pub seen_module_id_list: Vec<u32>,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomePlantSeedReq {
        #[prost(uint32, tag = "5")]
        pub field_guid: u32,
        #[prost(uint32, tag = "9")]
        pub index: u32,
        #[prost(uint32, repeated, tag = "10")]
        pub seed_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomePlantSeedRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeSaveArrangementNoChangeReq {
        #[prost(uint32, tag = "13")]
        pub scene_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeSaveArrangementNoChangeRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub scene_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeSceneInitFinishRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeSetBlueprintFriendOptionReq {
        #[prost(bool, tag = "10")]
        pub is_active_home: bool,
        #[prost(bool, tag = "15")]
        pub is_enabled_home: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeSetBlueprintFriendOptionRsp {
        #[prost(bool, tag = "4")]
        pub is_active_home: bool,
        #[prost(bool, tag = "9")]
        pub is_enabled_home: bool,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeSetBlueprintSlotOptionReq {
        #[prost(bool, tag = "2")]
        pub is_allow_copy: bool,
        #[prost(uint32, tag = "6")]
        pub slot_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeSetBlueprintSlotOptionRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(bool, tag = "10")]
        pub is_allow_copy: bool,
        #[prost(uint32, tag = "14")]
        pub slot_id: u32,
    }

    pub const SCENE_AREA_UNLOCK_NOTIFY: u16 = 7554;
    pub const SCENE_POINT_UNLOCK_NOTIFY: u16 = 3095;
    pub const AVATAR_FETTER_DATA_NOTIFY: u16 = 1703;
    pub const FISH_POOL_DATA_NOTIFY: u16 = 2808;
    pub const MARK_NEW_NOTIFY: u16 = 9679;
    pub const TOWER_BRIEF_DATA_NOTIFY: u16 = 29526;
    pub const PLAYER_EYE_POINT_STATE_NOTIFY: u16 = 7689;
    pub const CLIENT_COLLECTOR_DATA_NOTIFY: u16 = 768;
    pub const ENTER_TRANS_POINT_REGION_NOTIFY: u16 = 2565;
    pub const EXIT_TRANS_POINT_REGION_NOTIFY: u16 = 21959;
    pub const OBSTACLE_MODIFY_NOTIFY: u16 = 2387;

    #[derive(Clone, PartialEq, Message)]
    pub struct EnterTransPointRegionNotify {
        #[prost(uint32, tag = "1")]
        pub scene_id: u32,
        #[prost(uint32, tag = "13")]
        pub point_id: u32,
    }

    pub const FISH_CAST_ROD_REQ: u16 = 23171;
    pub const FISH_CAST_ROD_RSP: u16 = 28324;
    pub const FISH_BATTLE_END_REQ: u16 = 6636;
    pub const FISH_BATTLE_END_RSP: u16 = 21426;
    pub const EXIT_FISHING_RSP: u16 = 20263;

    pub const TAKE_OFFERING_LEVEL_REWARD_REQ: u16 = 29766;
    pub const TAKE_OFFERING_LEVEL_REWARD_RSP: u16 = 25897;

    pub const SCENE_AVATAR_STAMINA_STEP_REQ: u16 = 27390;
    pub const SCENE_AVATAR_STAMINA_STEP_RSP: u16 = 2819;
    pub const GET_RELIC_RECOMMEND_DATA_REQ: u16 = 5427;
    pub const GET_RELIC_RECOMMEND_DATA_RSP: u16 = 22881;
    pub const TAKE_MATERIAL_DELETE_RETURN_REQ: u16 = 23102;
    pub const ENTER_MAP_LAYER_REQ: u16 = 27743;
    pub const TO_THE_MOON_QUERY_PATH_REQ: u16 = 6132;
    pub const TO_THE_MOON_QUERY_PATH_RSP: u16 = 6124;

    pub const GET_REUNION_MISSION_INFO_REQ: u16 = 25348;
    pub const GET_REUNION_MISSION_INFO_RSP: u16 = 28864;
    pub const GET_REUNION_PRIVILEGE_INFO_REQ: u16 = 8818;
    pub const GET_REUNION_PRIVILEGE_INFO_RSP: u16 = 854;
    pub const TAKE_REUNION_SIGN_IN_REWARD_REQ: u16 = 8738;
    pub const TAKE_REUNION_SIGN_IN_REWARD_RSP: u16 = 8300;
    pub const TAKE_REUNION_MISSION_REWARD_REQ: u16 = 1134;
    pub const TAKE_REUNION_MISSION_REWARD_RSP: u16 = 21600;
    pub const TAKE_REUNION_WATCHER_REWARD_REQ: u16 = 9576;
    pub const TAKE_REUNION_WATCHER_REWARD_RSP: u16 = 24917;
    pub const GET_AUTHKEY_REQ: u16 = 26417;
    pub const GET_AUTHKEY_RSP: u16 = 247;
    pub const SIGN_IN_INFO_REQ: u16 = 8867;
    pub const SIGN_IN_INFO_RSP: u16 = 4345;
    pub const GET_SIGN_IN_REWARD_REQ: u16 = 27287;
    pub const GET_SIGN_IN_REWARD_RSP: u16 = 20037;
    pub const GET_BONUS_ACTIVITY_REWARD_REQ: u16 = 855;
    pub const GET_BONUS_ACTIVITY_REWARD_RSP: u16 = 21408;
    pub const TAKE_RESIN_CARD_DAILY_REWARD_REQ: u16 = 7910;
    pub const TAKE_RESIN_CARD_DAILY_REWARD_RSP: u16 = 9946;

    pub const TAKE_FURNITURE_MAKE_REQ: u16 = 5311;
    pub const TAKE_FURNITURE_MAKE_RSP: u16 = 23373;
    pub const TAKE_FURNITURE_MAKE_ALL_REQ: u16 = 21285;
    pub const TAKE_FURNITURE_MAKE_ALL_RSP: u16 = 23752;
    pub const GET_PLAYER_MP_MODE_AVAILABILITY_REQ: u16 = 2759;
    pub const GET_PLAYER_MP_MODE_AVAILABILITY_RSP: u16 = 3742;
    pub const HOME_GET_ONLINE_STATUS_REQ: u16 = 8864;
    pub const HOME_GET_ONLINE_STATUS_RSP: u16 = 1175;

    #[derive(Clone, PartialEq, Message)]
    pub struct GetPlayerMpModeAvailabilityRsp {
        #[prost(int32, tag = "4")]
        pub mp_ret: i32,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }
    pub const HOME_TRANSFER_REQ: u16 = 6376;
    pub const HOME_AVATAR_TALK_REQ: u16 = 26723;
    pub const HOME_AVATAR_TALK_RSP: u16 = 20383;
    pub const HOME_LIMITED_SHOP_GOODS_LIST_REQ: u16 = 8544;
    pub const HOME_LIMITED_SHOP_GOODS_LIST_RSP: u16 = 25210;
    pub const HOME_LIMITED_SHOP_BUY_GOODS_REQ: u16 = 5477;
    pub const HOME_LIMITED_SHOP_BUY_GOODS_RSP: u16 = 3448;

    pub const SAVE_MAIN_COOP_REQ: u16 = 27532;
    pub const SAVE_MAIN_COOP_RSP: u16 = 20018;
    pub const START_COOP_POINT_REQ: u16 = 29560;
    pub const START_COOP_POINT_RSP: u16 = 26040;
    pub const QUEST_FOCUS_QUIT_REQ: u16 = 1557;
    pub const QUEST_FOCUS_QUIT_RSP: u16 = 24245;
    pub const QUEST_RENAME_AVATAR_REQ: u16 = 20161;
    pub const QUEST_RENAME_AVATAR_RSP: u16 = 4508;

    pub const DAILY_TASK_FILTER_CITY_REQ: u16 = 7816;
    pub const DAILY_TASK_FILTER_CITY_RSP: u16 = 23828;
    pub const TAKE_DAILY_TASK_SCORE_REWARD_REQ: u16 = 26516;
    pub const TAKE_DAILY_TASK_SCORE_REWARD_RSP: u16 = 20757;
    pub const TAKE_ALL_FORGE_OUTPUT_REQ: u16 = 24469;
    pub const TAKE_ALL_FORGE_OUTPUT_RSP: u16 = 3259;
    pub const PLAYER_COMPOUND_MATERIAL_BOOST_REQ: u16 = 20890;
    pub const PLAYER_COMPOUND_MATERIAL_BOOST_RSP: u16 = 9586;
    pub const SET_FOOD_STAR_STATE_REQ: u16 = 2765;
    pub const SET_FOOD_STAR_STATE_RSP: u16 = 24134;
    pub const SET_WIDGET_SETTING_REQ: u16 = 20551;
    pub const SET_WIDGET_SETTING_RSP: u16 = 26674;
    pub const WIDGET_UPDATE_EXTRA_CD_REQ: u16 = 24829;
    pub const WIDGET_UPDATE_EXTRA_CD_RSP: u16 = 20699;
    pub const VEHICLE_INTERACT_REQ: u16 = 26987;
    pub const VEHICLE_INTERACT_RSP: u16 = 26271;

    pub const PLAYER_START_MATCH_REQ: u16 = 9704;
    pub const PLAYER_START_MATCH_RSP: u16 = 20172;
    pub const PLAYER_CANCEL_MATCH_REQ: u16 = 1056;
    pub const PLAYER_CANCEL_MATCH_RSP: u16 = 6809;
    pub const PLAYER_CONFIRM_MATCH_REQ: u16 = 5356;
    pub const PLAYER_CONFIRM_MATCH_RSP: u16 = 6752;
    pub const PLAYER_SET_STRANGER_CHAT_SETTING_REQ: u16 = 2451;
    pub const PLAYER_SET_STRANGER_CHAT_SETTING_RSP: u16 = 8109;
    pub const SET_UGC_MUSIC_OPTION_REQ: u16 = 24550;
    pub const SET_UGC_MUSIC_OPTION_RSP: u16 = 2267;
    pub const SET_ACTIVITY_SOCIAL_PUBLIC_REQ: u16 = 20767;
    pub const SET_ACTIVITY_SOCIAL_PUBLIC_RSP: u16 = 27211;

    #[derive(Clone, PartialEq, Message)]
    pub struct Uint32Pair {
        #[prost(uint32, tag = "1")]
        pub key: u32,
        #[prost(uint32, tag = "2")]
        pub value: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SceneAreaUnlockNotify {
        #[prost(uint32, repeated, tag = "10")]
        pub area_list: Vec<u32>,
        #[prost(uint32, tag = "15")]
        pub scene_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ScenePointUnlockNotify {
        #[prost(uint32, repeated, tag = "3")]
        pub point_list: Vec<u32>,
        #[prost(uint32, tag = "6")]
        pub scene_id: u32,
        #[prost(uint32, repeated, tag = "15")]
        pub unhide_point_list: Vec<u32>,
    }

    impl ScenePointUnlockNotify {
        pub fn unlocked(scene_id: u32, point_list: Vec<u32>) -> Self {
            Self {
                scene_id,
                unhide_point_list: point_list.clone(),
                point_list,
            }
        }
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarFetterDataNotify {
        #[prost(map = "uint64, message", tag = "12")]
        pub fetter_info_map: std::collections::HashMap<u64, super::AvatarFetterInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FishPoolDataNotify {
        #[prost(uint32, tag = "1")]
        pub entity_id: u32,
        #[prost(uint32, tag = "9")]
        pub today_fish_num: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MarkNewNotify {
        #[prost(uint32, tag = "7")]
        pub mark_new_type: u32,
        #[prost(uint32, repeated, tag = "12")]
        pub id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TowerBriefDataNotify {
        #[prost(uint32, tag = "1")]
        pub next_schedule_change_time: u32,
        #[prost(uint32, tag = "11")]
        pub schedule_start_time: u32,
        #[prost(uint32, tag = "14")]
        pub tower_schedule_id: u32,
        #[prost(bool, tag = "15")]
        pub is_finished_entrance_floor: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FishCastRodReq {
        #[prost(uint32, tag = "1")]
        pub bait_id: u32,
        #[prost(uint32, tag = "2")]
        pub rod_entity_id: u32,
        #[prost(message, optional, tag = "3")]
        pub pos: Option<Vector>,
        #[prost(uint32, tag = "12")]
        pub rod_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FishCastRodRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FishBattleEndReq {
        #[prost(bool, tag = "4")]
        pub is_always_bonus: bool,
        #[prost(int32, tag = "5")]
        pub battle_result: i32,
        #[prost(uint32, tag = "7")]
        pub max_bonus_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FishBattleEndRsp {
        #[prost(message, repeated, tag = "1")]
        pub item_param_list: Vec<ItemParam>,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "7")]
        pub aquarium_diving_item_list: Vec<ItemParam>,
        #[prost(int32, tag = "9")]
        pub no_reward_reason: i32,
        #[prost(int32, tag = "12")]
        pub battle_result: i32,
        #[prost(message, repeated, tag = "14")]
        pub reward_item_list: Vec<ItemParam>,
        #[prost(bool, tag = "15")]
        pub is_got_reward: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ExitFishingRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeOfferingLevelRewardReq {
        #[prost(uint32, tag = "4")]
        pub level: u32,
        #[prost(uint32, tag = "14")]
        pub offering_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeOfferingLevelRewardRsp {
        #[prost(uint32, tag = "5")]
        pub offering_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "14")]
        pub item_list: Vec<ItemParam>,
        #[prost(uint32, tag = "15")]
        pub take_level: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SceneAvatarStaminaStepReq {
        #[prost(bool, tag = "8")]
        pub use_client_rot: bool,
        #[prost(message, optional, tag = "12")]
        pub rot: Option<Vector>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SceneAvatarStaminaStepRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(bool, tag = "7")]
        pub use_client_rot: bool,
        #[prost(message, optional, tag = "12")]
        pub rot: Option<Vector>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetRelicRecommendDataReq {
        #[prost(uint32, tag = "3")]
        pub element_type: u32,
        #[prost(uint32, tag = "8")]
        pub avatar_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct RelicEntry {
        #[prost(map = "uint32, uint32", tag = "1")]
        pub relic_value_map: std::collections::HashMap<u32, u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryData {
        #[prost(map = "uint32, message", tag = "1")]
        pub relic_entry_map: std::collections::HashMap<u32, RelicEntry>,
        #[prost(uint32, repeated, tag = "4")]
        pub reliquary_set_id_list: Vec<u32>,
        #[prost(map = "uint32, uint32", tag = "5")]
        pub reliquary_value_map: std::collections::HashMap<u32, u32>,
        #[prost(uint32, repeated, tag = "14")]
        pub append_prop_type_list: Vec<u32>,
        #[prost(uint32, tag = "15")]
        pub permillage: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationReliquarySetResponse {
        #[prost(message, repeated, tag = "4")]
        pub reliquary_data_list: Vec<ReliquaryData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationElementReliquarySetResponse {
        #[prost(uint32, tag = "1")]
        pub element_type: u32,
        #[prost(message, repeated, tag = "6")]
        pub reliquary_data_list: Vec<ReliquaryData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationReliquaryMainPropData {
        #[prost(uint32, tag = "2")]
        pub main_prop_id: u32,
        #[prost(uint32, tag = "13")]
        pub permillage: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct RelicGameplayRecommendationEntry {
        #[prost(uint32, tag = "2")]
        pub relic_config_id: u32,
        #[prost(uint32, tag = "9")]
        pub rate: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationReliquaryResponse {
        #[prost(message, repeated, tag = "2")]
        pub relic_gameplay_recommendation_entry_list: Vec<RelicGameplayRecommendationEntry>,
        #[prost(uint32, tag = "4")]
        pub equip_type: u32,
        #[prost(message, repeated, tag = "6")]
        pub main_prop_data_list: Vec<GameplayRecommendationReliquaryMainPropData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationElementReliquaryResponse {
        #[prost(message, repeated, tag = "3")]
        pub main_prop_data_list: Vec<GameplayRecommendationReliquaryMainPropData>,
        #[prost(uint32, tag = "5")]
        pub equip_type: u32,
        #[prost(uint32, tag = "7")]
        pub element_type: u32,
        #[prost(message, repeated, tag = "15")]
        pub relic_gameplay_recommendation_entry_list: Vec<RelicGameplayRecommendationEntry>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetRelicRecommendDataRsp {
        #[prost(message, optional, tag = "2")]
        pub reliquary_set_response: Option<GameplayRecommendationElementReliquarySetResponse>,
        #[prost(uint32, tag = "3")]
        pub avatar_id: u32,
        #[prost(message, optional, tag = "5")]
        pub gameplay_recommendation_reliquary_set_response:
            Option<GameplayRecommendationReliquarySetResponse>,
        #[prost(message, repeated, tag = "7")]
        pub element_reliquary_response_list: Vec<GameplayRecommendationElementReliquaryResponse>,
        #[prost(message, repeated, tag = "10")]
        pub gameplay_recommendation_reliquary_response_list:
            Vec<GameplayRecommendationReliquaryResponse>,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub element_type: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeMaterialDeleteReturnReq {
        #[prost(int32, tag = "2")]
        pub return_type: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EnterMapLayerReq {
        #[prost(uint32, tag = "14")]
        pub map_layer_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ExitTransPointRegionNotify {
        #[prost(uint32, tag = "11")]
        pub scene_id: u32,
        #[prost(uint32, tag = "12")]
        pub point_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ObstacleModifyNotify {
        #[prost(uint32, tag = "12")]
        pub scene_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ToTheMoonQueryPathReq {
        #[prost(message, optional, tag = "3")]
        pub source_pos: Option<Vector>,
        #[prost(int32, tag = "4")]
        pub query_id: i32,
        #[prost(uint32, tag = "5")]
        pub scene_id: u32,
        #[prost(message, optional, tag = "8")]
        pub destination_pos: Option<Vector>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ToTheMoonQueryPathRsp {
        #[prost(int32, tag = "3")]
        pub query_status: i32,
        #[prost(int32, tag = "4")]
        pub query_id: i32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "15")]
        pub corners: Vec<Vector>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReunionMissionInfoReq {
        #[prost(uint32, tag = "15")]
        pub mission_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReunionMissionInfoRsp {
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReunionPrivilegeInfoReq {
        #[prost(uint32, tag = "10")]
        pub privilege_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetReunionPrivilegeInfoRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeReunionSignInRewardReq {
        #[prost(uint32, tag = "4")]
        pub reward_day: u32,
        #[prost(uint32, tag = "11")]
        pub config_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeReunionSignInRewardRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeReunionMissionRewardReq {
        #[prost(uint32, tag = "2")]
        pub reward_index: u32,
        #[prost(uint32, tag = "12")]
        pub reward_id: u32,
        #[prost(uint32, tag = "13")]
        pub mission_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeReunionMissionRewardRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, tag = "9")]
        pub reward_id: u32,
        #[prost(uint32, tag = "15")]
        pub reward_index: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeReunionWatcherRewardReq {
        #[prost(uint32, tag = "5")]
        pub watcher_id: u32,
        #[prost(uint32, tag = "12")]
        pub mission_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeReunionWatcherRewardRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "9")]
        pub mission_id: u32,
        #[prost(uint32, tag = "14")]
        pub watcher_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetAuthkeyReq {
        #[prost(string, tag = "7")]
        pub auth_appid: String,
        #[prost(uint32, tag = "13")]
        pub sign_type: u32,
        #[prost(uint32, tag = "14")]
        pub authkey_ver: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetAuthkeyRsp {
        #[prost(uint32, tag = "7")]
        pub sign_type: u32,
        #[prost(uint32, tag = "8")]
        pub authkey_ver: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(string, tag = "11")]
        pub authkey: String,
        #[prost(string, tag = "12")]
        pub game_biz: String,
        #[prost(string, tag = "14")]
        pub auth_appid: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SignInInfoRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetSignInRewardReq {
        #[prost(uint32, tag = "4")]
        pub reward_day: u32,
        #[prost(uint32, tag = "9")]
        pub schedule_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetSignInRewardRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetBonusActivityRewardReq {
        #[prost(uint32, tag = "6")]
        pub hexenzirkel_reward_index: u32,
        #[prost(uint32, tag = "7")]
        pub bonus_activity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GetBonusActivityRewardRsp {
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeResinCardDailyRewardReq {
        #[prost(uint32, tag = "3")]
        pub product_config_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeResinCardDailyRewardRsp {
        #[prost(message, repeated, tag = "12")]
        pub item_vec: Vec<ItemParam>,
        #[prost(uint32, tag = "13")]
        pub product_config_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeFurnitureMakeReq {
        #[prost(uint32, tag = "5")]
        pub index: u32,
        #[prost(bool, tag = "12")]
        pub is_fast_finish: bool,
        #[prost(uint32, tag = "15")]
        pub make_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeFurnitureMakeRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub make_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeFurnitureMakeAllRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "9")]
        pub make_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeGetOnlineStatusRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeTransferReq {
        #[prost(uint32, tag = "8")]
        pub guid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeAvatarTalkFinishInfo {
        #[prost(uint32, repeated, tag = "2")]
        pub finish_talk_id_list: Vec<u32>,
        #[prost(uint32, tag = "9")]
        pub avatar_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeAvatarTalkReq {
        #[prost(uint32, tag = "8")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "13")]
        pub talk_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeAvatarTalkRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(message, optional, tag = "10")]
        pub avatar_talk_info: Option<HomeAvatarTalkFinishInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeLimitedShopGoods {
        #[prost(uint32, tag = "2")]
        pub bought_num: u32,
        #[prost(uint32, tag = "3")]
        pub disable_type: u32,
        #[prost(uint32, tag = "6")]
        pub buy_limit: u32,
        #[prost(uint32, tag = "11")]
        pub goods_id: u32,
        #[prost(message, optional, tag = "12")]
        pub goods_item: Option<ItemParam>,
        #[prost(message, repeated, tag = "14")]
        pub cost_item_list: Vec<ItemParam>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeLimitedShopGoodsListRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeLimitedShopBuyGoodsReq {
        #[prost(message, optional, tag = "3")]
        pub goods: Option<HomeLimitedShopGoods>,
        #[prost(uint32, tag = "14")]
        pub buy_count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HomeLimitedShopBuyGoodsRsp {
        #[prost(message, repeated, tag = "2")]
        pub goods_list: Vec<HomeLimitedShopGoods>,
        #[prost(message, optional, tag = "3")]
        pub goods: Option<HomeLimitedShopGoods>,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub buy_count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SaveMainCoopReq {
        #[prost(uint32, tag = "5")]
        pub save_point_id: u32,
        #[prost(uint32, tag = "7")]
        pub id: u32,
        #[prost(uint32, tag = "14")]
        pub self_confidence: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SaveMainCoopRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "9")]
        pub save_point_id_list: Vec<u32>,
        #[prost(uint32, tag = "11")]
        pub id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct StartCoopPointReq {
        #[prost(uint32, tag = "12")]
        pub coop_point: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct StartCoopPointRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(bool, tag = "11")]
        pub is_start: bool,
        #[prost(uint32, tag = "12")]
        pub coop_point: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QuestFocusQuitReq {
        #[prost(int32, tag = "11")]
        pub reason: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QuestFocusQuitRsp {
        #[prost(int32, tag = "5")]
        pub reason: i32,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QuestRenameAvatarReq {
        #[prost(string, tag = "4")]
        pub avatar_name: String,
        #[prost(bool, tag = "5")]
        pub is_check: bool,
        #[prost(uint32, tag = "8")]
        pub rename_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QuestRenameAvatarRsp {
        #[prost(uint32, tag = "4")]
        pub rename_id: u32,
        #[prost(bool, tag = "6")]
        pub is_check: bool,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(string, tag = "12")]
        pub avatar_name: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DailyTaskFilterCityReq {
        #[prost(uint32, tag = "1")]
        pub city_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DailyTaskFilterCityRsp {
        #[prost(uint32, tag = "5")]
        pub city_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeDailyTaskScoreRewardReq {
        #[prost(bool, tag = "1")]
        pub is_claim_daily_attendance: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeDailyTaskScoreRewardRsp {
        #[prost(uint32, repeated, tag = "1")]
        pub item_id_list: Vec<u32>,
        #[prost(bool, tag = "5")]
        pub is_claim_daily_attendance: bool,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "15")]
        pub item_list: Vec<ItemParam>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TakeAllForgeOutputRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerCompoundMaterialBoostReq {
        #[prost(bool, tag = "3")]
        pub is_boost_all: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerCompoundMaterialBoostRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(int32, tag = "10")]
        pub take_status: i32,
        #[prost(message, repeated, tag = "14")]
        pub take_item_list: Vec<ItemParam>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetFoodStarStateReq {
        #[prost(uint32, tag = "6")]
        pub food_id: u32,
        #[prost(bool, tag = "9")]
        pub is_starred: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetFoodStarStateRsp {
        #[prost(uint32, tag = "1")]
        pub food_id: u32,
        #[prost(bool, tag = "10")]
        pub is_starred: bool,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetWidgetSettingReq {
        #[prost(message, repeated, tag = "3")]
        pub widget_setting_list: Vec<Uint32Pair>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetWidgetSettingRsp {
        #[prost(message, repeated, tag = "7")]
        pub widget_setting_list: Vec<Uint32Pair>,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetUpdateExtraCdReq {
        #[prost(int32, tag = "2")]
        pub extra_cd_type: i32,
        #[prost(uint32, tag = "7")]
        pub material_id: u32,
        #[prost(uint32, tag = "10")]
        pub cd_group: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetUpdateExtraCdRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(int32, tag = "2")]
        pub extra_cd_type: i32,
        #[prost(message, optional, tag = "4")]
        pub cool_data: Option<WidgetCoolDownData>,
        #[prost(uint32, tag = "5")]
        pub material_id: u32,
        #[prost(uint32, tag = "6")]
        pub cd_group: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct VehicleMember {
        #[prost(uint32, tag = "1")]
        pub uid: u32,
        #[prost(uint64, tag = "2")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "3")]
        pub pos: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct VehicleInteractReq {
        #[prost(uint32, tag = "1")]
        pub entity_id: u32,
        #[prost(int32, tag = "3")]
        pub interact_type: i32,
        #[prost(uint32, tag = "6")]
        pub pos: u32,
        #[prost(bool, tag = "14")]
        pub is_need_destroy: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct VehicleInteractRsp {
        #[prost(uint32, tag = "1")]
        pub gadget_id: u32,
        #[prost(uint32, tag = "2")]
        pub entity_id: u32,
        #[prost(int32, tag = "3")]
        pub interact_type: i32,
        #[prost(uint32, tag = "6")]
        pub vehicle_type: u32,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(int32, tag = "8")]
        pub interact_reason: i32,
        #[prost(message, optional, tag = "13")]
        pub member: Option<VehicleMember>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerStartMatchReq {
        #[prost(int32, tag = "4")]
        pub match_type: i32,
        #[prost(uint32, repeated, tag = "7")]
        pub match_param_list: Vec<u32>,
        #[prost(uint32, tag = "11")]
        pub dungeon_id: u32,
        #[prost(uint32, tag = "13")]
        pub mp_play_id: u32,
        #[prost(uint32, tag = "14")]
        pub match_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerStartMatchRsp {
        #[prost(uint32, tag = "1")]
        pub mp_play_id: u32,
        #[prost(uint32, tag = "2")]
        pub param: u32,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, tag = "5")]
        pub dungeon_id: u32,
        #[prost(int32, tag = "9")]
        pub match_type: i32,
        #[prost(uint32, tag = "10")]
        pub match_id: u32,
        #[prost(uint32, tag = "11")]
        pub punish_end_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerCancelMatchReq {
        #[prost(int32, tag = "6")]
        pub match_type: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerCancelMatchRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(int32, tag = "12")]
        pub match_type: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerConfirmMatchReq {
        #[prost(int32, tag = "12")]
        pub match_type: i32,
        #[prost(bool, tag = "14")]
        pub is_agreed: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerConfirmMatchRsp {
        #[prost(uint32, tag = "5")]
        pub match_id: u32,
        #[prost(int32, tag = "9")]
        pub match_type: i32,
        #[prost(bool, tag = "10")]
        pub is_agreed: bool,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerSetStrangerChatSettingReq {
        #[prost(message, optional, tag = "2")]
        pub stranger_chat_setting: Option<StrangerChatSetting>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerSetStrangerChatSettingRsp {
        #[prost(message, optional, tag = "1")]
        pub stranger_chat_setting: Option<StrangerChatSetting>,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct StrangerChatSetting {
        #[prost(bool, tag = "1")]
        pub is_allow_stranger_chat: bool,
        #[prost(int32, tag = "2")]
        pub hint_type: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetUgcMusicOptionReq {
        #[prost(int32, tag = "6")]
        pub ugc_type: i32,
        #[prost(bool, tag = "10")]
        pub is_allow_import: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetUgcMusicOptionRsp {
        #[prost(bool, tag = "3")]
        pub is_allow_import: bool,
        #[prost(int32, tag = "8")]
        pub ugc_type: i32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetActivitySocialPublicReq {
        #[prost(uint32, tag = "2")]
        pub schedule_id: u32,
        #[prost(bool, tag = "6")]
        pub is_on: bool,
        #[prost(uint32, tag = "11")]
        pub play_type: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SetActivitySocialPublicRsp {
        #[prost(uint32, tag = "2")]
        pub schedule_id: u32,
        #[prost(bool, tag = "9")]
        pub is_on: bool,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub play_type: u32,
    }

    pub const GADGET_CHAIN_LEVEL_UPDATE_NOTIFY: u16 = 24191;
    pub const FISH_CHOSEN_NOTIFY: u16 = 1694;
    pub const FISH_SELECT_BAIT_REQ: u16 = 23676;
    pub const FISH_REQ: u16 = 6724;
    pub const FISH_RSP: u16 = 28734;
    pub const VEHICLE_PHLOGISTON_POINTS_NOTIFY: u16 = 29626;
    pub const GALLANT_PATH_INFO_NOTIFY: u16 = 27739;
    pub const LOCAL_LEGEND_ID_REQ: u16 = 1523;
    pub const LEGEND_NOTIFY: u16 = 8518;

    #[derive(Clone, PartialEq, Message)]
    pub struct LegendNotify {
        #[prost(uint32, tag = "4")]
        pub local_legend_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GadgetChainLevelUpdateNotify {
        #[prost(map = "uint32, uint32", tag = "13")]
        pub gadget_chain_level_map: std::collections::HashMap<u32, u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FishChosenNotify {
        #[prost(uint32, tag = "10")]
        pub fish_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FishSelectBaitReq {}

    #[derive(Clone, PartialEq, Message)]
    pub struct FishReq {}

    #[derive(Clone, PartialEq, Message)]
    pub struct FishRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarChangeCostumeNotify {
        #[prost(int32, tag = "1")]
        pub costume_change_reason: i32,
        #[prost(message, optional, tag = "6")]
        pub entity_info: Option<super::SceneEntityProbe>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarChangeTraceEffectNotify {
        #[prost(message, optional, tag = "9")]
        pub entity_info: Option<super::SceneEntityProbe>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarTraceEffectChangeNotify {
        #[prost(message, optional, tag = "1")]
        pub entity_info: Option<super::SceneEntityProbe>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SynthesisCityReq {
        #[prost(uint32, tag = "4")]
        pub city_id: u32,
    }

    pub const COSTUME_CHANGE_REASON_SAVE: i32 = 1;
    pub const COSTUME_CHANGE_REASON_SWITCH: i32 = 2;
    pub const COSTUME_CHANGE_REASON_DELETE: i32 = 3;
    pub const COSTUME_CHANGE_REASON_CLIENT_REQUEST: i32 = 5;

    #[derive(Clone, PartialEq, Message)]
    pub struct VehiclePhlogistonPointsNotify {
        #[prost(float, tag = "4")]
        pub cur_phlogiston: f32,
        #[prost(uint32, tag = "8")]
        pub entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GallantPathInfo {
        #[prost(uint32, repeated, tag = "1")]
        pub finished_local_legend_group_reward_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "5")]
        pub unlocked_local_legend_group_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "6")]
        pub taken_local_legend_group_reward_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "8")]
        pub seen_local_legend_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GallantPathInfoNotify {
        #[prost(message, optional, tag = "5")]
        pub gallant_path_info: Option<GallantPathInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct LocalLegendIdReq {
        #[prost(uint32, tag = "13")]
        pub local_legend_id: u32,
    }
}

pub mod beyond_hall {

    use prost::Message;

    use super::{
        BeyondCostumeSetInfo, SceneVector, basic_features::ProfilePicture,
        extended_features::ChatInfo,
    };

    pub use super::basic_features::{
        BACK_MY_WORLD_REQ, BACK_MY_WORLD_RSP, GET_BEYOND_PLAYER_SOCIAL_INFO_REQ,
        GET_BEYOND_PLAYER_SOCIAL_INFO_RSP,
    };
    pub use super::extended_features::{
        BEYOND_BGM_ID_REQ, BEYOND_CHANGE_HALL_AVATAR_REQ, BEYOND_CHANGE_HALL_AVATAR_RSP,
        BEYOND_CHAT_REQ, BEYOND_CHAT_RSP, BEYOND_CREATE_HALL_REQ, BEYOND_CREATE_HALL_RSP,
        BEYOND_HALL_CHANGE_AUTH_MODE_REQ, BEYOND_HALL_CHANGE_AUTH_MODE_RSP,
        BEYOND_HALL_CHANGE_BGM_ALT_RSP, BEYOND_HALL_CHANGE_BGM_REQ, BEYOND_HALL_CHANGE_BGM_RSP,
        BEYOND_HALL_CHANGE_TAGS_REQ, BEYOND_HALL_CHANGE_TAGS_RSP,
        BEYOND_HALL_DATA_BATCH_UPDATE_REQ, BEYOND_HALL_DATA_BATCH_UPDATE_RSP,
        BEYOND_HALL_DEPLOY_NOTIFY, BEYOND_HALL_DEPLOY_REQ, BEYOND_HALL_MESSAGE_GET_REQ,
        BEYOND_HALL_MESSAGE_GET_RSP, BEYOND_HALL_RETURN_TO_TEYVAT_REQ,
        BEYOND_PROFILE_TAG_LIST_UPDATE_REQ, BEYOND_PROFILE_TAG_LIST_UPDATE_RSP,
        DOWNLOAD_BEYOND_CHECK_REQ, DOWNLOAD_BEYOND_CHECK_RSP, EDITMODE_SETUP_REQ,
        EDITMODE_SETUP_RSP, GET_BEYOND_ACTIVITY_INFO_REQ, GET_BEYOND_ACTIVITY_INFO_RSP,
        GET_BEYOND_GACHA_INFO_REQ, GET_BEYOND_GACHA_INFO_RSP, GET_BEYOND_PLAYER_DETAIL_REQ,
        GET_BEYOND_PLAYER_DETAIL_RSP, GET_BEYOND_PLAYER_INFO_REQ, GET_BEYOND_PLAYER_INFO_RSP,
        HALL_REQ, HALL_RSP, HALL_SAVE_ARCHIVE_REQ,
    };

    pub const BEYOND_HALL_LIST_UPDATE_REQ: u16 = 27860;
    pub const BEYOND_MATCH_DOWNLOAD_ENTER_REQ: u16 = 302;
    pub const BEYOND_ENTERING_RSP: u16 = 21839;
    pub const POST_BEYOND_CUR_DUNGEON_DATA_STATUS_NOTIFY: u16 = 25716;
    pub const BEYOND_ACTIVE_SUITE_READY_NOTIFY: u16 = 20976;
    pub const BEYOND_ENTERING_DATA_REQ: u16 = 26691;
    pub const BEYOND_MATCH_REFUSE_REQ: u16 = 26082;
    pub const BEYOND_ENTERING_DATA_RSP: u16 = 27450;
    pub const BEYOND_ENTER_RANDOM_PUBLIC_HALL_RSP: u16 = 5571;
    pub const BEYOND_ENTER_RANDOM_PUBLIC_HALL_REQ: u16 = 25653;
    pub const BEYOND_HALL_LIST_UPDATE_RSP: u16 = 5864;
    pub const BEYOND_HALL_CONTEXT_DATA_UPDATE_RSP: u16 = 23358;
    pub const HALL_PASSCODE_REQ: u16 = 22016;
    pub const INVITATION_JOIN_REQ: u16 = 5921;
    pub const UGC_ENTERING_HALL_RSP: u16 = 21993;
    pub const BEYOND_PRIVATE_HALL_PASSWORD_RSP: u16 = 9297;
    pub const BEYOND_HALL_ROOM_SEARCH_RSP: u16 = 9444;
    pub const BEYOND_ENTERING_INVITE_FAILTIPS_RSP: u16 = 6907;
    pub const HALL_PLAYER_LEAVE_REQ: u16 = 25305;
    pub const BEYOND_HALL_LEAVE_RSP: u16 = 25310;
    pub const HALL_KICK_NOTIFY: u16 = 1560;
    pub const HALL_PLAYER_ADMIN_REQ: u16 = 6404;
    pub const HALL_TARGET_UID_REQ: u16 = 24650;
    pub const HALL_REPLY_INVITE_REQ: u16 = 2872;
    pub const HALL_INVITATION_NOTIFY: u16 = 4126;
    pub const HALL_GUID_REQ: u16 = 3453;
    pub const HALL_COMPLAINT_RSP: u16 = 28853;
    pub const BEYOND_WORLD_QUIT_REQ: u16 = 21988;
    pub const BEYOND_GO_BACK_LAST_AVAILABLE_SCENE_REQ: u16 = 8225;
    pub const BEYOND_RAND_REQ: u16 = 23586;
    pub const BEYOND_ROOM_SEARCH_REQ: u16 = 3196;
    pub const BEYOND_ROOM_SEARCH_INSIDE_REQ: u16 = 5525;
    pub const PLAYER_SOCIAL_BEYOND_REQ: u16 = 24556;
    pub const PLAYER_TRANSFER_CLIENT_NOTIFY: u16 = 21140;

    pub const BEYOND_HALL_INFO_NOTIFY: u16 = 20796;
    pub const BEYOND_HALL_MEMBER_NOTIFY: u16 = 4534;
    pub const BEYOND_HALL_OWNER_NOTIFY: u16 = 24851;
    pub const BEYOND_HALL_CHANGE_AUTH_MODE_NOTIFY: u16 = 23852;
    pub const BEYOND_HALL_PASSWORD_NOTIFY: u16 = 4214;
    pub const BEYOND_HALL_CHANGE_TAGS_NOTIFY: u16 = 23527;
    pub const BEYOND_HALL_CHANGE_BGM_NOTIFY: u16 = 8955;
    pub const BEYOND_HALL_CHANGE_DESC_REQ: u16 = 21503;
    pub const BEYOND_HALL_CHANGE_DESC_RSP: u16 = 28187;
    pub const BEYOND_HALL_CHANGE_DESC_NOTIFY: u16 = 25656;
    pub const BEYOND_HALL_ROOM_CARD_CHANGE_NOTIFY: u16 = 26898;
    pub const BEYOND_HALL_MANEKIN_SYNC_NOTIFY: u16 = 1617;
    pub const BEYOND_HALL_GUID_NOTIFY: u16 = 6597;
    pub const BEYOND_HALL_ADMIN_LIST_NOTIFY: u16 = 24929;
    pub const BEYOND_HALL_BRIEF_NOTIFY: u16 = 4744;
    pub const BEYOND_HALL_MANAGE_DEPLOY_NOTIFY: u16 = 5361;
    pub const BEYOND_HALL_PLAY_SOCIAL_LIKE_NOTIFY: u16 = 25451;

    pub const BEYOND_PRIVATE_HALL_BRIEF_UPDATE_NOTIFY: u16 = 20655;
    pub const HALL_EDITMODE_SWITCH_REQ: u16 = 23114;
    pub const HALL_MGT_EDIT_REQ: u16 = 9668;
    pub const HALL_MGT_CLEAR_REQ: u16 = 21954;
    pub const HALL_ARCHIVE_CLEAR_RSP: u16 = 20813;
    pub const HALL_MGT_CREATE_REQ: u16 = 23936;
    pub const HALL_COVER_SAVE_RSP: u16 = 28693;
    pub const HALL_EDIT_ARCHIVE_NOTIFY: u16 = 24302;
    pub const HALL_PLAY_ARCHIVE_NOTIFY: u16 = 29817;
    pub const HALL_EDITMODE_SEARCH_REQ: u16 = 5751;
    pub const HALL_EDITMODE_SAVE_RSP: u16 = 7529;
    pub const HALL_MANAGE_SAVE_BRIEF_REQ: u16 = 22149;

    pub const BEYOND_SEASON_NOTIFY: u16 = 1350;
    pub const BEYOND_PROFILE_TAG_LIST_NOTIFY: u16 = 22993;
    pub const BEYOND_PROFILE_PICTURE_DATA_NOTIFY: u16 = 27492;
    pub const BEYOND_PLAYER_SOCIAL_CONFIG_NOTIFY: u16 = 1032;
    pub const REFRESH_BEYOND_PLAYER_DETAIL_ONLINE_INFO_NOTIFY: u16 = 27773;
    pub const BEYOND_CHAT_CHANNEL_DATA_NOTIFY: u16 = 9797;
    pub const BEYOND_CHAT_NOTIFY: u16 = 24319;
    pub const BEYOND_BATTLE_PASS_ALL_DATA_NOTIFY: u16 = 24195;
    pub const BEYOND_BATTLE_PASS_CUR_SCHEDULE_UPDATE_NOTIFY: u16 = 26230;
    pub const BEYOND_BATTLE_PASS_MISSION_UPDATE_NOTIFY: u16 = 7752;
    pub const BEYOND_BATTLE_PASS_MISSION_DEL_NOTIFY: u16 = 20791;
    pub const BEYOND_GACHA_BRIEF_INFO_NOTIFY: u16 = 21996;
    pub const BEYOND_ACTIVITY_INFO_NOTIFY: u16 = 34455;
    pub const BEYOND_ACTIVITY_SCHEDULE_INFO_NOTIFY: u16 = 38271;
    pub const BEYOND_ACTIVITY_COIN_INFO_NOTIFY: u16 = 33115;
    pub const BEYOND_ACTIVITY_INFO_UPDATE_NOTIFY: u16 = 36724;
    pub const BEYOND_ACTIVITY_UPDATE_WATCHER_NOTIFY: u16 = 30353;
    pub const GET_BEYOND_ACTIVITY_SCHEDULE_RSP: u16 = 33599;

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondProfilePicture {
        #[prost(uint32, tag = "1")]
        pub profile_picture_id: u32,
        #[prost(bool, tag = "2")]
        pub is_skip_match: bool,
        #[prost(string, tag = "3")]
        pub avatar_icon_url: String,
        #[prost(string, tag = "4")]
        pub extra_url: String,
        #[prost(uint32, tag = "5")]
        pub frame_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondProfilePictureSlotInfo {
        #[prost(uint32, tag = "1")]
        pub index: u32,
        #[prost(string, tag = "2")]
        pub avatar_icon_url: String,
        #[prost(string, tag = "3")]
        pub extra_url: String,
        #[prost(uint32, tag = "4")]
        pub frame_id: u32,
        #[prost(bool, tag = "5")]
        pub is_unlocked: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondProfileTag {
        #[prost(int32, tag = "1")]
        pub tag_type: i32,
        #[prost(uint32, tag = "2")]
        pub tag_id: u32,
        #[prost(uint64, tag = "3")]
        pub level_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FullBeyondPlayerSocialInfo {
        #[prost(uint32, tag = "1")]
        pub uid: u32,
        #[prost(uint32, tag = "2")]
        pub beyond_player_level: u32,
        #[prost(message, optional, tag = "3")]
        pub beyond_profile_picture: Option<BeyondProfilePicture>,
        #[prost(string, tag = "4")]
        pub nickname: String,
        #[prost(string, tag = "5")]
        pub signature: String,
        #[prost(uint32, tag = "8")]
        pub total_achievement_value: u32,
        #[prost(uint32, tag = "9")]
        pub total_social_value: u32,
        #[prost(uint32, tag = "10")]
        pub platform_type: u32,
        #[prost(bool, tag = "11")]
        pub is_enabled_beyond: bool,
        #[prost(string, tag = "12")]
        pub online_id: String,
        #[prost(string, tag = "13")]
        pub xbox_gamertag: String,
        #[prost(uint32, repeated, packed = "true", tag = "14")]
        pub blacklist_uid_list: Vec<u32>,
        #[prost(string, tag = "15")]
        pub xbox_id: String,
        #[prost(uint32, tag = "16")]
        pub total_fashion_value: u32,
        #[prost(uint32, tag = "18")]
        pub name_card_id: u32,
        #[prost(message, repeated, tag = "19")]
        pub beyond_profile_tag_list: Vec<BeyondProfileTag>,
        #[prost(uint32, tag = "20")]
        pub rank_score: u32,
        #[prost(bool, tag = "21")]
        pub is_enter_edit_mode: bool,
        #[prost(uint32, tag = "22")]
        pub creator_level: u32,
        #[prost(message, optional, tag = "23")]
        pub profile_picture: Option<ProfilePicture>,
        #[prost(uint32, tag = "24")]
        pub social_level: u32,
        #[prost(bool, tag = "26")]
        pub is_active_beyond: bool,
        #[prost(bool, tag = "27")]
        pub is_allow_stranger_chat: bool,
        #[prost(bool, tag = "28")]
        pub is_open_beyond: bool,
        #[prost(bool, tag = "29")]
        pub is_enabled: bool,
        #[prost(bool, tag = "31")]
        pub is_public_profile: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FullGetBeyondPlayerSocialInfoRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "2")]
        pub beyond_player_social_info_list: Vec<FullBeyondPlayerSocialInfo>,
        #[prost(uint32, repeated, packed = "true", tag = "3")]
        pub invalid_player_uid_list: Vec<u32>,
        #[prost(uint32, tag = "15")]
        pub param: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BydPlayerDetailOnlineInfo {
        #[prost(int32, tag = "1")]
        pub online_hall_type: i32,
        #[prost(bool, tag = "2")]
        pub is_in_team: bool,
        #[prost(uint64, tag = "4")]
        pub hall_guid: u64,
        #[prost(bool, tag = "5")]
        pub is_open: bool,
        #[prost(uint64, tag = "7")]
        pub dungeon_guid: u64,
        #[prost(uint64, tag = "8")]
        pub room_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondPlayerInfo {
        #[prost(uint32, tag = "1")]
        pub uid: u32,
        #[prost(int32, tag = "2")]
        pub online_state: i32,
        #[prost(int32, tag = "3")]
        pub world_type: i32,
        #[prost(message, optional, tag = "11")]
        pub byd_player_detail_online_info: Option<BydPlayerDetailOnlineInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FullGetBeyondPlayerInfoRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "14")]
        pub beyond_player_info: Vec<BeyondPlayerInfo>,
        #[prost(uint32, tag = "15")]
        pub reason: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CostumeInfo {
        #[prost(uint32, tag = "1")]
        pub avatar_id: u32,
        #[prost(message, optional, tag = "2")]
        pub costume_set_detail: Option<BeyondCostumeSetInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondPlayerDetail {
        #[prost(message, optional, tag = "1")]
        pub beyond_player_social_info: Option<FullBeyondPlayerSocialInfo>,
        #[prost(int64, tag = "100")]
        pub last_online_time: i64,
        #[prost(uint64, repeated, packed = "true", tag = "105")]
        pub recommend_level_guid_list: Vec<u64>,
        #[prost(message, repeated, tag = "106")]
        pub costume_info_list: Vec<CostumeInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FullGetBeyondPlayerDetailRsp {
        #[prost(message, repeated, tag = "3")]
        pub beyond_player_detail_list: Vec<BeyondPlayerDetail>,
        #[prost(uint32, tag = "4")]
        pub param: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, repeated, packed = "true", tag = "14")]
        pub invalid_player_uid_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallCoverInfo {
        #[prost(string, tag = "4")]
        pub cover_url: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallFullCoverInfo {
        #[prost(string, tag = "12")]
        pub cover_url: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallBriefDescTags {
        #[prost(string, tag = "2")]
        pub hall_desc: String,
        #[prost(uint32, repeated, packed = "true", tag = "11")]
        pub tag_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallBriefAuth {
        #[prost(uint32, tag = "1")]
        pub auth_mode: u32,
        #[prost(uint32, repeated, packed = "true", tag = "6")]
        pub allowed_uid_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallBriefDetail {
        #[prost(uint32, tag = "1")]
        pub cur_player_num: u32,
        #[prost(uint32, tag = "7")]
        pub hall_config_id: u32,
        #[prost(bool, tag = "8")]
        pub is_need_passcode: bool,
        #[prost(uint32, repeated, packed = "true", tag = "9")]
        pub player_uid_list: Vec<u32>,
        #[prost(uint32, tag = "10")]
        pub max_player_num: u32,
        #[prost(uint32, repeated, packed = "true", tag = "13")]
        pub admin_uid_list: Vec<u32>,
        #[prost(message, optional, tag = "1270")]
        pub desc_tags: Option<HallBriefDescTags>,
        #[prost(message, optional, tag = "1688")]
        pub auth: Option<HallBriefAuth>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallBriefDetailWrapper {
        #[prost(message, optional, tag = "8")]
        pub detail: Option<HallBriefDetail>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallBriefInfo {
        #[prost(uint32, tag = "2")]
        pub owner_uid: u32,
        #[prost(message, optional, tag = "3")]
        pub cover: Option<HallCoverInfo>,
        #[prost(uint64, tag = "12")]
        pub hall_guid: u64,
        #[prost(uint32, tag = "13")]
        pub end_time: u32,
        #[prost(uint32, tag = "14")]
        pub hall_type: u32,
        #[prost(message, optional, tag = "15")]
        pub detail_wrapper: Option<HallBriefDetailWrapper>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallPlayerPos {
        #[prost(message, optional, tag = "5")]
        pub pos: Option<SceneVector>,
        #[prost(uint32, tag = "8")]
        pub uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PrimitiveAvatarInfo {
        #[prost(uint32, tag = "2")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "7")]
        pub avatar_element_type: u32,
        #[prost(uint32, tag = "15")]
        pub costume_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallManekinDetail {
        #[prost(message, optional, tag = "1")]
        pub primitive_avatar_info: Option<PrimitiveAvatarInfo>,
        #[prost(message, optional, tag = "2")]
        pub costume_info: Option<CostumeInfo>,
        #[prost(uint32, tag = "10")]
        pub slot_id: u32,
        #[prost(message, optional, tag = "12")]
        pub pos: Option<SceneVector>,
        #[prost(message, optional, tag = "13")]
        pub rot: Option<SceneVector>,
        #[prost(uint32, tag = "14")]
        pub uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallFullMeta {
        #[prost(uint32, repeated, packed = "true", tag = "9")]
        pub tag_list: Vec<u32>,
        #[prost(uint32, tag = "14")]
        pub bgm_id: u32,
        #[prost(string, tag = "15")]
        pub hall_desc: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallFullAuth {
        #[prost(uint64, tag = "6")]
        pub hall_passcode: u64,
        #[prost(int32, tag = "7")]
        pub auth_mode: i32,
        #[prost(uint32, repeated, packed = "true", tag = "9")]
        pub allowed_uid_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallFullBody {
        #[prost(uint32, tag = "2")]
        pub max_player_num: u32,
        #[prost(uint32, repeated, packed = "true", tag = "4")]
        pub admin_uid_list: Vec<u32>,
        #[prost(bool, tag = "6")]
        pub is_need_passcode: bool,
        #[prost(message, repeated, tag = "10")]
        pub player_pos_list: Vec<HallPlayerPos>,
        #[prost(uint32, tag = "11")]
        pub hall_config_id: u32,
        #[prost(uint32, tag = "12")]
        pub cur_player_num: u32,
        #[prost(message, repeated, tag = "13")]
        pub manekin_list: Vec<HallManekinDetail>,
        #[prost(uint32, repeated, packed = "true", tag = "15")]
        pub player_uid_list: Vec<u32>,
        #[prost(message, optional, tag = "978")]
        pub meta: Option<HallFullMeta>,
        #[prost(message, optional, tag = "1446")]
        pub auth: Option<HallFullAuth>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallFullBodyWrapper {
        #[prost(message, optional, tag = "2")]
        pub body: Option<HallFullBody>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallFullInfo {
        #[prost(uint32, tag = "1")]
        pub hall_type: u32,
        #[prost(uint64, tag = "2")]
        pub hall_guid: u64,
        #[prost(message, optional, tag = "3")]
        pub body_wrapper: Option<HallFullBodyWrapper>,
        #[prost(message, optional, tag = "8")]
        pub cover: Option<HallFullCoverInfo>,
        #[prost(bool, tag = "9")]
        pub is_open: bool,
        #[prost(uint32, tag = "11")]
        pub owner_uid: u32,
        #[prost(uint32, tag = "12")]
        pub end_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallFacilityPlacement {
        #[prost(uint32, tag = "1")]
        pub guid: u32,
        #[prost(message, optional, tag = "5")]
        pub spawn_pos: Option<SceneVector>,
        #[prost(uint32, tag = "6")]
        pub facility_id: u32,
        #[prost(int32, tag = "11")]
        pub state: i32,
        #[prost(message, optional, tag = "14")]
        pub spawn_rot: Option<SceneVector>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallFacilityGroup {
        #[prost(uint32, tag = "3")]
        pub group_id: u32,
        #[prost(message, repeated, tag = "11")]
        pub facility_list: Vec<HallFacilityPlacement>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallArchiveLayout {
        #[prost(message, repeated, tag = "6")]
        pub facility_list: Vec<HallFacilityPlacement>,
        #[prost(message, repeated, tag = "9")]
        pub group_list: Vec<HallFacilityGroup>,
        #[prost(uint32, tag = "15")]
        pub bgm_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallArchiveBasicInfo {
        #[prost(uint32, tag = "2")]
        pub hall_config_id: u32,
        #[prost(uint32, tag = "5")]
        pub audit_state: u32,
        #[prost(uint32, tag = "15")]
        pub archive_index: u32,
        #[prost(uint32, tag = "3")]
        pub revision: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallArchiveData {
        #[prost(message, optional, tag = "6")]
        pub layout: Option<HallArchiveLayout>,
        #[prost(message, optional, tag = "7")]
        pub basic_info: Option<HallArchiveBasicInfo>,
        #[prost(uint32, tag = "10")]
        pub version: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallListUpdateReq {
        #[prost(bool, tag = "12")]
        pub flag: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondMatchDownloadEnterReq {
        #[prost(uint32, tag = "11")]
        pub timestamp: u32,
        #[prost(uint64, tag = "15")]
        pub dungeon_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PostBeyondCurDungeonDataStatusNotify {
        #[prost(string, tag = "2")]
        pub title: String,
        #[prost(message, optional, tag = "7")]
        pub dungeon_info: Option<super::PostBeyondInfo>,
        #[prost(message, repeated, tag = "11")]
        pub post_beyond_entry_list: Vec<PostBeyondEntry>,
        #[prost(string, tag = "13")]
        pub name: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PostBeyondEntry {
        #[prost(uint32, tag = "1")]
        pub uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondActiveSuiteReadyNotify {
        #[prost(int32, repeated, tag = "15")]
        pub suite_ready_num_list: Vec<i32>,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq, prost::Enumeration)]
    pub enum PrepareAvatarType {
        SelfDefineAvatar = 0,
        PrimitiveAvatar = 1,
    }

    include!("beyond_stage.inc.rs");

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondEnteringDataReq {
        #[prost(uint32, tag = "2")]
        pub param: u32,
        #[prost(uint64, tag = "3")]
        pub hall_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallArchiveCoverEntry {
        #[prost(string, tag = "3")]
        pub url: String,
        #[prost(uint32, tag = "10")]
        pub archive_index: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallArchiveBriefEntry {
        #[prost(message, optional, tag = "11")]
        pub basic_info: Option<HallArchiveBasicInfo>,
        #[prost(uint32, tag = "14")]
        pub version: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallPasscodeReq {
        #[prost(uint64, tag = "2")]
        pub hall_guid: u64,
        #[prost(uint64, tag = "4")]
        pub hall_passcode: u64,
        #[prost(uint64, tag = "11")]
        pub token: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct InvitationJoinReq {
        #[prost(uint64, tag = "4")]
        pub hall_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UgcEnteringHallRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondEnterRandomPublicHallRsp {
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondPrivateHallPasswordRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallRoomSearchRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondEnteringInviteFailtipsRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallListUpdateRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "14")]
        pub hall_brief_list: Vec<BeyondHallBriefInfo>,
        #[prost(message, repeated, tag = "15")]
        pub owner_social_list: Vec<FullBeyondPlayerSocialInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallContextDataUpdateRsp {
        #[prost(message, repeated, tag = "5")]
        pub owner_social_list: Vec<FullBeyondPlayerSocialInfo>,
        #[prost(message, repeated, tag = "6")]
        pub hall_brief_list: Vec<BeyondHallBriefInfo>,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FullBeyondHallDataBatchUpdateRsp {
        #[prost(message, repeated, tag = "3")]
        pub hall_brief_list: Vec<BeyondHallBriefInfo>,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "10")]
        pub owner_social_list: Vec<FullBeyondPlayerSocialInfo>,
        #[prost(uint64, repeated, packed = "true", tag = "12")]
        pub invalid_hall_guid_list: Vec<u64>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondEnteringDataRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint64, tag = "7")]
        pub hall_guid: u64,
        #[prost(uint32, tag = "14")]
        pub param: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FullBeyondHallMessageGetRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(message, optional, tag = "4")]
        pub owner_social_info: Option<FullBeyondPlayerSocialInfo>,
        #[prost(message, optional, tag = "11")]
        pub hall_brief_info: Option<BeyondHallBriefInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallInfoNotify {
        #[prost(message, optional, tag = "5")]
        pub hall_info: Option<BeyondHallFullInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallMemberNotify {
        #[prost(uint32, repeated, packed = "true", tag = "2")]
        pub admin_uid_list: Vec<u32>,
        #[prost(uint32, tag = "11")]
        pub cur_player_num: u32,
        #[prost(uint32, tag = "12")]
        pub max_player_num: u32,
        #[prost(uint32, repeated, packed = "true", tag = "13")]
        pub player_uid_list: Vec<u32>,
        #[prost(uint64, tag = "14")]
        pub hall_guid: u64,
        #[prost(bool, tag = "15")]
        pub is_need_passcode: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallOwnerNotify {
        #[prost(uint32, tag = "3")]
        pub owner_uid: u32,
        #[prost(uint64, tag = "14")]
        pub hall_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallKickNotify {
        #[prost(int32, tag = "13")]
        pub reason: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallChangeAuthModeNotify {
        #[prost(int32, tag = "1")]
        pub auth_mode: i32,
        #[prost(uint64, tag = "8")]
        pub hall_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallPasswordNotify {
        #[prost(uint64, tag = "5")]
        pub hall_guid: u64,
        #[prost(uint64, tag = "8")]
        pub passcode: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallChangeTagsNotify {
        #[prost(uint32, repeated, packed = "true", tag = "2")]
        pub tag_list: Vec<u32>,
        #[prost(uint64, tag = "5")]
        pub hall_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallChangeBgmNotify {
        #[prost(uint64, tag = "5")]
        pub hall_guid: u64,
        #[prost(uint32, tag = "7")]
        pub bgm_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallChangeDescReq {
        #[prost(string, tag = "2")]
        pub hall_desc: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallChangeDescRsp {
        #[prost(string, tag = "5")]
        pub hall_desc: String,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallChangeDescNotify {
        #[prost(string, tag = "4")]
        pub hall_desc: String,
        #[prost(uint64, tag = "8")]
        pub hall_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallRoomCardChangeNotify {
        #[prost(uint32, tag = "4")]
        pub max_value: u32,
        #[prost(uint32, tag = "10")]
        pub cur_value: u32,
        #[prost(uint32, tag = "12")]
        pub recover_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallManekinSyncNotify {
        #[prost(message, repeated, tag = "6")]
        pub manekin_list: Vec<HallManekinDetail>,
        #[prost(uint64, tag = "12")]
        pub hall_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallGuidNotify {
        #[prost(uint64, tag = "9")]
        pub hall_guid: u64,
        #[prost(uint32, repeated, packed = "true", tag = "11")]
        pub uid_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallAdminListNotify {
        #[prost(uint32, repeated, packed = "true", tag = "5")]
        pub admin_uid_list: Vec<u32>,
        #[prost(uint64, tag = "10")]
        pub hall_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallBriefNotify {
        #[prost(uint32, tag = "4")]
        pub param: u32,
        #[prost(uint64, tag = "8")]
        pub hall_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallPlayerLeaveReq {
        #[prost(uint32, tag = "7")]
        pub target_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallLeaveRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallPlayerAdminReq {
        #[prost(bool, tag = "7")]
        pub is_add: bool,
        #[prost(uint32, tag = "9")]
        pub player_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallTargetUidReq {
        #[prost(uint64, tag = "8")]
        pub hall_guid: u64,
        #[prost(uint32, tag = "12")]
        pub target_uid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallReplyInviteReq {
        #[prost(uint32, tag = "3")]
        pub mp_play_id: u32,
        #[prost(uint64, tag = "4")]
        pub invite_guid: u64,
        #[prost(bool, tag = "5")]
        pub is_trial: bool,
        #[prost(bool, tag = "12")]
        pub is_agree: bool,
        #[prost(uint64, tag = "15")]
        pub hall_passcode: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallGuidReq {
        #[prost(uint64, tag = "6")]
        pub hall_guid: u64,
        #[prost(string, tag = "11")]
        pub param_str: String,
        #[prost(uint32, tag = "13")]
        pub param_a: u32,
        #[prost(uint32, tag = "14")]
        pub param_b: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallComplaintRsp {
        #[prost(uint64, tag = "4")]
        pub hall_guid: u64,
        #[prost(uint32, tag = "6")]
        pub param: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondRandReq {
        #[prost(bool, tag = "15")]
        pub flag: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondRoomSearchReq {
        #[prost(bool, tag = "5")]
        pub flag: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondRoomSearchInsideReq {
        #[prost(bool, tag = "15")]
        pub flag: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerSocialBeyondReq {
        #[prost(bool, tag = "3")]
        pub is_enter_edit_mode: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerTransferClientNotify {
        #[prost(enumeration = "HallTransferReason", tag = "6")]
        pub transfer_reason: i32,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq, prost::Enumeration)]
    #[repr(i32)]
    pub enum HallTransferReason {
        None = 0,
        BeyondPlay = 1,
        BeyondEdit = 2,
        HallMain = 3,
        HallEdit = 4,
        BackPlayerWorld = 5,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondEnteringRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FullBeyondHallRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(message, optional, tag = "10")]
        pub archive_data: Option<HallArchiveData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondPrivateHallBriefUpdateNotify {
        #[prost(message, repeated, tag = "4")]
        pub cover_list: Vec<HallArchiveCoverEntry>,
        #[prost(message, repeated, tag = "10")]
        pub brief_list: Vec<HallArchiveBriefEntry>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallEditmodeSwitchReq {
        #[prost(uint32, tag = "2")]
        pub hall_config_id: u32,
        #[prost(uint32, tag = "5")]
        pub archive_index: u32,
    }

    pub const BEYOND_HALL_REPLACE_WITH_TEMPLATE_RSP: u16 = 27870;

    pub const BEYOND_HALL_UNLOCKED_STYLE_NOTIFY: u16 = 27881;

    #[derive(Clone, PartialEq, prost::Message)]
    pub struct BeyondHallUnlockedStyleNotify {
        #[prost(uint32, repeated, tag = "12")]
        pub style_ids: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallReplaceWithTemplateRsp {
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallMgtEditReq {
        #[prost(uint32, tag = "13")]
        pub archive_index: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallMgtClearReq {
        #[prost(uint32, tag = "2")]
        pub archive_index: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallArchiveClearRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "9")]
        pub archive_index: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallMgtCreateReq {
        #[prost(uint32, tag = "2")]
        pub archive_index: u32,
        #[prost(string, tag = "6")]
        pub url: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallCoverSaveRsp {
        #[prost(uint32, tag = "4")]
        pub archive_index: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(string, tag = "11")]
        pub url: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallSaveArchiveReq {
        #[prost(uint32, tag = "2")]
        pub param_a: u32,
        #[prost(uint32, tag = "8")]
        pub param_b: u32,
        #[prost(uint32, tag = "10")]
        pub param_c: u32,
        #[prost(message, optional, tag = "11")]
        pub archive_data: Option<HallArchiveData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FullEditmodeSetupRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "5")]
        pub preset_id: u32,
        #[prost(message, optional, tag = "8")]
        pub archive_data: Option<HallArchiveData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallEditArchiveNotify {
        #[prost(message, optional, tag = "4")]
        pub archive_data: Option<HallArchiveData>,
        #[prost(uint32, tag = "6")]
        pub scene_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallPlayArchiveNotify {
        #[prost(uint32, tag = "1")]
        pub scene_id: u32,
        #[prost(message, optional, tag = "8")]
        pub archive_data: Option<HallArchiveData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct HallEditmodeSaveRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondSeasonNotify {
        #[prost(uint32, tag = "6")]
        pub season_id: u32,
        #[prost(int32, tag = "12")]
        pub phase: i32,
        #[prost(uint32, tag = "14")]
        pub begin_time: u32,
        #[prost(uint32, tag = "15")]
        pub end_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondProfileTagListNotify {
        #[prost(message, repeated, tag = "2")]
        pub profile_tag_list: Vec<BeyondProfileTag>,
        #[prost(uint32, repeated, packed = "true", tag = "7")]
        pub tag_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FullBeyondProfileTagListUpdateReq {
        #[prost(message, repeated, tag = "2")]
        pub profile_tag_list: Vec<BeyondProfileTag>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FullBeyondProfileTagListUpdateRsp {
        #[prost(message, repeated, tag = "4")]
        pub profile_tag_list: Vec<BeyondProfileTag>,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondProfilePictureDataNotify {
        #[prost(message, repeated, tag = "1")]
        pub slot_info_list: Vec<BeyondProfilePictureSlotInfo>,
        #[prost(message, optional, tag = "3")]
        pub beyond_profile_picture: Option<BeyondProfilePicture>,
        #[prost(bool, tag = "4")]
        pub is_unlocked: bool,
        #[prost(uint32, tag = "5")]
        pub cur_slot_index: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondPlayerSocialConfigNotify {
        #[prost(message, optional, tag = "2")]
        pub stranger_chat_setting: Option<super::basic_features::StrangerChatSetting>,
        #[prost(bool, tag = "9")]
        pub is_enter_edit_mode: bool,
        #[prost(bool, tag = "12")]
        pub is_public: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondChatIndex {
        #[prost(int32, tag = "1")]
        pub channel_type: i32,
        #[prost(uint64, tag = "2")]
        pub type_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondChatChannelInfo {
        #[prost(bool, tag = "1")]
        pub is_open: bool,
        #[prost(bool, tag = "6")]
        pub is_shield: bool,
        #[prost(message, optional, tag = "12")]
        pub index: Option<BeyondChatIndex>,
        #[prost(uint32, repeated, packed = "true", tag = "14")]
        pub uid_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondChatChannelDataNotify {
        #[prost(message, repeated, tag = "10")]
        pub beyond_channel_info_list: Vec<BeyondChatChannelInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FullBeyondChatReq {
        #[prost(message, optional, tag = "4")]
        pub index: Option<BeyondChatIndex>,
        #[prost(message, optional, tag = "6")]
        pub chat_info: Option<ChatInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FullBeyondChatRsp {
        #[prost(message, optional, tag = "3")]
        pub index: Option<BeyondChatIndex>,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub cd: u32,
        #[prost(uint64, tag = "13")]
        pub msg_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondChatNotify {
        #[prost(message, optional, tag = "12")]
        pub index: Option<BeyondChatIndex>,
        #[prost(message, optional, tag = "14")]
        pub chat_info: Option<ChatInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondBattlePassSchedule {
        #[prost(uint32, tag = "2")]
        pub point: u32,
        #[prost(uint32, tag = "6")]
        pub begin_time: u32,
        #[prost(uint32, tag = "7")]
        pub end_time: u32,
        #[prost(int32, tag = "10")]
        pub unlock_status: i32,
        #[prost(uint32, tag = "12")]
        pub schedule_id: u32,
        #[prost(bool, tag = "14")]
        pub is_extra_paid_reward_taken: bool,
        #[prost(uint32, tag = "15")]
        pub level: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondBattlePassAllDataNotify {
        #[prost(message, optional, tag = "4")]
        pub cur_schedule: Option<BeyondBattlePassSchedule>,
        #[prost(bool, tag = "14")]
        pub have_cur_beyond_schedule: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGachaBriefInfo {
        #[prost(uint32, tag = "1")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "4")]
        pub begin_time: u32,
        #[prost(uint32, tag = "8")]
        pub end_time: u32,
        #[prost(uint32, tag = "15")]
        pub beyond_gacha_type: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGachaBriefInfoNotify {
        #[prost(message, repeated, tag = "15")]
        pub brief_info_list: Vec<BeyondGachaBriefInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondActivityScheduleInfo {
        #[prost(bool, tag = "2")]
        pub is_open: bool,
        #[prost(uint32, tag = "4")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "9")]
        pub begin_time: u32,
        #[prost(uint32, tag = "14")]
        pub end_time: u32,
        #[prost(uint32, tag = "15")]
        pub activity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondActivityScheduleInfoNotify {
        #[prost(message, repeated, tag = "11")]
        pub activity_schedule_list: Vec<BeyondActivityScheduleInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondActivityInfo {
        #[prost(bool, tag = "1")]
        pub is_finished: bool,
        #[prost(uint32, tag = "2")]
        pub end_time: u32,
        #[prost(bool, tag = "4")]
        pub is_starting: bool,
        #[prost(uint32, tag = "5")]
        pub activity_id: u32,
        #[prost(uint32, repeated, packed = "true", tag = "6")]
        pub taken_reward_list: Vec<u32>,
        #[prost(uint32, tag = "9")]
        pub activity_type: u32,
        #[prost(uint32, tag = "11")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "12")]
        pub begin_time: u32,
        #[prost(bool, tag = "14")]
        pub is_common_content_closed: bool,
        #[prost(uint32, tag = "15")]
        pub first_day_start_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondActivityInfoNotify {
        #[prost(message, optional, tag = "8")]
        pub activity_info: Option<BeyondActivityInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FullGetBeyondActivityInfoRsp {
        #[prost(message, repeated, tag = "1")]
        pub activity_info_list: Vec<BeyondActivityInfo>,
        #[prost(int32, tag = "2")]
        pub retcode: i32,
    }
}

pub mod extended_features {

    use prost::Message;

    pub const CHECK_GROUP_REPLACED_REQ: u16 = 7571;
    pub const CHECK_GROUP_REPLACED_RSP: u16 = 5482;
    #[derive(Clone, PartialEq, Message)]
    pub struct CheckGroupReplacedReq {
        #[prost(uint32, repeated, tag = "4")]
        pub group_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CheckGroupReplacedRsp {
        #[prost(uint32, repeated, tag = "5")]
        pub replaced_group_id_list: Vec<u32>,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const CREATE_VEHICLE_REQ: u16 = 9116;
    pub const CREATE_VEHICLE_RSP: u16 = 28794;
    #[derive(Clone, PartialEq, Message)]
    pub struct CreateVehicleReq {
        #[prost(uint32, tag = "11")]
        pub vehicle_id: u32,
        #[prost(uint32, tag = "15")]
        pub scene_point_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CreateVehicleRsp {
        #[prost(uint32, tag = "4")]
        pub entity_id: u32,
        #[prost(uint32, tag = "8")]
        pub vehicle_id: u32,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const EXECUTE_GROUP_TRIGGER_REQ: u16 = 6768;
    pub const EXECUTE_GROUP_TRIGGER_RSP: u16 = 7987;
    #[derive(Clone, PartialEq, Message)]
    pub struct ExecuteGroupTriggerReq {
        #[prost(uint32, tag = "1")]
        pub target_entity_id: u32,
        #[prost(string, tag = "2")]
        pub source_name: String,
        #[prost(int32, tag = "3")]
        pub param1: i32,
        #[prost(uint32, tag = "8")]
        pub source_entity_id: u32,
        #[prost(int32, tag = "9")]
        pub param2: i32,
        #[prost(int32, tag = "13")]
        pub param3: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ExecuteGroupTriggerRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(int32, repeated, tag = "5")]
        pub param_list: Vec<i32>,
        #[prost(string, tag = "10")]
        pub source_name: String,
    }

    pub const ASYNC_GADGET_DESTROY_REQ: u16 = 21215;
    pub const ASYNC_GADGET_DESTROY_RSP: u16 = 29952;
    #[derive(Clone, PartialEq, Message)]
    pub struct AsyncGadgetDestroyReq {
        #[prost(fixed64, repeated, tag = "2")]
        pub gadget_guid_list: Vec<u64>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AsyncGadgetDestroyRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(fixed64, repeated, tag = "15")]
        pub gadget_guid_list: Vec<u64>,
    }

    pub const SCENE_CREATE_ENTITY_REQ: u16 = 23492;
    pub const SCENE_CREATE_ENTITY_RSP: u16 = 26521;
    #[derive(Clone, PartialEq, Message)]
    pub struct SceneCreateEntityReq {
        #[prost(bool, tag = "7")]
        pub is_destroy_when_disconnect: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SceneCreateEntityRsp {
        #[prost(uint32, tag = "11")]
        pub entity_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const USE_TREASURE_KEY_REQ: u16 = 28025;
    pub const USE_TREASURE_KEY_RSP: u16 = 24181;
    #[derive(Clone, PartialEq, Message)]
    pub struct UseTreasureKeyReq {
        #[prost(uint32, tag = "12")]
        pub material_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UseTreasureKeyRsp {
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const USE_MIRACLE_RING_REQ: u16 = 2920;
    pub const USE_MIRACLE_RING_RSP: u16 = 5298;
    #[derive(Clone, PartialEq, Message)]
    pub struct UseMiracleRingReq {
        #[prost(uint32, tag = "5")]
        pub miracle_ring_op_type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UseMiracleRingRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub miracle_ring_op_type: u32,
    }

    pub const MIRACLE_RING_DELIVER_ITEM_REQ: u16 = 26074;
    pub const MIRACLE_RING_DELIVER_ITEM_RSP: u16 = 502;
    #[derive(Clone, PartialEq, Message)]
    pub struct MiracleRingDeliverItemReq {
        #[prost(uint64, repeated, tag = "2")]
        pub food_weapon_guid_list: Vec<u64>,
        #[prost(uint32, tag = "9")]
        pub gadget_id: u32,
        #[prost(uint32, tag = "15")]
        pub gadget_entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MiracleRingDeliverItemRsp {
        #[prost(uint32, tag = "7")]
        pub gadget_id: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub gadget_entity_id: u32,
    }

    pub const MIRACLE_RING_TAKE_REWARD_REQ: u16 = 5067;
    pub const MIRACLE_RING_TAKE_REWARD_RSP: u16 = 7179;
    #[derive(Clone, PartialEq, Message)]
    pub struct MiracleRingTakeRewardReq {
        #[prost(uint32, tag = "5")]
        pub gadget_id: u32,
        #[prost(uint32, tag = "15")]
        pub gadget_entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MiracleRingTakeRewardRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
    }

    pub const PROJECTOR_OPTION_REQ: u16 = 22980;
    pub const PROJECTOR_OPTION_RSP: u16 = 27678;
    #[derive(Clone, PartialEq, Message)]
    pub struct ProjectorOptionReq {
        #[prost(uint32, tag = "4")]
        pub op_type: u32,
        #[prost(uint32, tag = "15")]
        pub entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ProjectorOptionRsp {
        #[prost(uint32, tag = "7")]
        pub op_type: u32,
        #[prost(uint32, tag = "9")]
        pub entity_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SnezhnayaTrainRoute {
        #[prost(uint32, repeated, tag = "1")]
        pub point_list: Vec<u32>,
    }

    pub const SNEZHNAYA_TRAIN_SET_ROUTE_REQ: u16 = 6048;
    pub const SNEZHNAYA_TRAIN_SET_ROUTE_RSP: u16 = 7425;
    #[derive(Clone, PartialEq, Message)]
    pub struct SnezhnayaTrainSetRouteReq {
        #[prost(uint32, repeated, tag = "3")]
        pub station_list: Vec<u32>,
        #[prost(uint32, tag = "4")]
        pub dest_station_id: u32,
        #[prost(message, repeated, tag = "8")]
        pub route_list: Vec<SnezhnayaTrainRoute>,
        #[prost(uint32, tag = "12")]
        pub source_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SnezhnayaTrainSetRouteRsp {
        #[prost(message, repeated, tag = "1")]
        pub route_list: Vec<SnezhnayaTrainRoute>,
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "4")]
        pub snezhnaya_train_ban_tips_id: u32,
        #[prost(uint32, tag = "7")]
        pub source_id: u32,
        #[prost(uint32, tag = "8")]
        pub dest_station_id: u32,
        #[prost(uint32, repeated, tag = "14")]
        pub station_list: Vec<u32>,
    }

    pub const SEE_LOCAL_LEGEND_REQ: u16 = 25741;
    pub const SEE_LOCAL_LEGEND_RSP: u16 = 469;
    #[derive(Clone, PartialEq, Message)]
    pub struct SeeLocalLegendReq {
        #[prost(uint32, tag = "13")]
        pub local_legend_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SeeLocalLegendRsp {
        #[prost(uint32, tag = "5")]
        pub local_legend_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const PROUD_SKILL_UPGRADE_REQ: u16 = 24552;
    pub const PROUD_SKILL_UPGRADE_RSP: u16 = 6361;
    #[derive(Clone, PartialEq, Message)]
    pub struct ProudSkillUpgradeReq {
        #[prost(uint64, tag = "8")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "9")]
        pub proud_skill_id: u32,
        #[prost(uint32, tag = "14")]
        pub old_proud_skill_level: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ProudSkillUpgradeRsp {
        #[prost(uint64, tag = "3")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "8")]
        pub proud_skill_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const CALC_WEAPON_UPGRADE_RETURN_ITEMS_REQ: u16 = 9093;
    pub const CALC_WEAPON_UPGRADE_RETURN_ITEMS_RSP: u16 = 20430;
    #[derive(Clone, PartialEq, Message)]
    pub struct CalcWeaponUpgradeReturnItemsReq {
        #[prost(uint64, tag = "2")]
        pub target_weapon_guid: u64,
        #[prost(uint64, repeated, tag = "7")]
        pub food_weapon_guid_list: Vec<u64>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CalcWeaponUpgradeReturnItemsRsp {
        #[prost(uint64, tag = "3")]
        pub target_weapon_guid: u64,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    pub const GET_GAMEPLAY_RECOMMENDATION_REQ: u16 = 29928;
    pub const GET_GAMEPLAY_RECOMMENDATION_RSP: u16 = 22473;
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationSkillRequest {
        #[prost(uint32, tag = "9")]
        pub skill_depot_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationReliquaryRequest {
        #[prost(uint32, tag = "13")]
        pub equip_type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationElementReliquaryRequest {
        #[prost(uint32, tag = "5")]
        pub equip_type: u32,
        #[prost(uint32, tag = "13")]
        pub element_type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationReliquarySetRequest {}
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationElementReliquarySetRequest {
        #[prost(uint32, tag = "8")]
        pub element_type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationWeaponRequest {}
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationElementWeaponRequest {
        #[prost(uint32, tag = "14")]
        pub element_type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetGameplayRecommendationReq {
        #[prost(uint32, tag = "8")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "9")]
        pub r#type: u32,
        #[prost(message, optional, tag = "1639")]
        pub skill_request: Option<GameplayRecommendationSkillRequest>,
        #[prost(message, optional, tag = "1688")]
        pub reliquary_request: Option<GameplayRecommendationReliquaryRequest>,
        #[prost(message, optional, tag = "1497")]
        pub element_reliquary_request: Option<GameplayRecommendationElementReliquaryRequest>,
        #[prost(message, optional, tag = "879")]
        pub reliquary_set_request: Option<GameplayRecommendationReliquarySetRequest>,
        #[prost(message, optional, tag = "321")]
        pub element_reliquary_set_request: Option<GameplayRecommendationElementReliquarySetRequest>,
        #[prost(message, optional, tag = "117")]
        pub weapon_request: Option<GameplayRecommendationWeaponRequest>,
        #[prost(message, optional, tag = "826")]
        pub element_weapon_request: Option<GameplayRecommendationElementWeaponRequest>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationSkillResponse {
        #[prost(uint32, repeated, tag = "6")]
        pub skill_id_list: Vec<u32>,
        #[prost(uint32, tag = "11")]
        pub skill_depot_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationReliquaryMainPropData {
        #[prost(uint32, tag = "2")]
        pub main_prop_id: u32,
        #[prost(uint32, tag = "13")]
        pub permillage: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryRelicEntry {
        #[prost(uint32, tag = "2")]
        pub reliquary_config_id: u32,
        #[prost(uint32, tag = "9")]
        pub rate: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationReliquaryResponse {
        #[prost(message, repeated, tag = "2")]
        pub reliquary_relic_entry_list: Vec<ReliquaryRelicEntry>,
        #[prost(uint32, tag = "4")]
        pub equip_type: u32,
        #[prost(message, repeated, tag = "6")]
        pub main_prop_data_list: Vec<GameplayRecommendationReliquaryMainPropData>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationElementReliquaryResponse {
        #[prost(message, repeated, tag = "3")]
        pub main_prop_data_list: Vec<GameplayRecommendationReliquaryMainPropData>,
        #[prost(uint32, tag = "5")]
        pub equip_type: u32,
        #[prost(uint32, tag = "7")]
        pub element_type: u32,
        #[prost(message, repeated, tag = "15")]
        pub reliquary_relic_entry_list: Vec<ReliquaryRelicEntry>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryEntry {
        #[prost(map = "uint32, uint32", tag = "1")]
        pub reliquary_value_map: std::collections::HashMap<u32, u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryData {
        #[prost(map = "uint32, message", tag = "1")]
        pub reliquary_entry_map: std::collections::HashMap<u32, ReliquaryEntry>,
        #[prost(uint32, repeated, tag = "4")]
        pub reliquary_set_id_list: Vec<u32>,
        #[prost(map = "uint32, uint32", tag = "5")]
        pub reliquary_value_map: std::collections::HashMap<u32, u32>,
        #[prost(uint32, repeated, tag = "14")]
        pub append_prop_type_list: Vec<u32>,
        #[prost(uint32, tag = "15")]
        pub permillage: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationReliquarySetResponse {
        #[prost(message, repeated, tag = "4")]
        pub reliquary_data_list: Vec<ReliquaryData>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationElementReliquarySetResponse {
        #[prost(uint32, tag = "1")]
        pub element_type: u32,
        #[prost(message, repeated, tag = "6")]
        pub reliquary_data_list: Vec<ReliquaryData>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationWeaponUseData {
        #[prost(uint32, tag = "1")]
        pub source: u32,
        #[prost(uint32, tag = "11")]
        pub tps_weapon_id: u32,
        #[prost(uint32, tag = "12")]
        pub data_value: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationWeaponResponse {
        #[prost(message, repeated, tag = "12")]
        pub weapon_list: Vec<GameplayRecommendationWeaponUseData>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameplayRecommendationElementWeaponResponse {
        #[prost(uint32, tag = "8")]
        pub element_type: u32,
        #[prost(message, repeated, tag = "14")]
        pub weapon_list: Vec<GameplayRecommendationWeaponUseData>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetGameplayRecommendationRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "9")]
        pub r#type: u32,
        #[prost(uint32, tag = "13")]
        pub avatar_id: u32,
        #[prost(message, optional, tag = "1710")]
        pub skill_response: Option<GameplayRecommendationSkillResponse>,
        #[prost(message, optional, tag = "60")]
        pub reliquary_response: Option<GameplayRecommendationReliquaryResponse>,
        #[prost(message, optional, tag = "838")]
        pub element_reliquary_response: Option<GameplayRecommendationElementReliquaryResponse>,
        #[prost(message, optional, tag = "1260")]
        pub reliquary_set_response: Option<GameplayRecommendationReliquarySetResponse>,
        #[prost(message, optional, tag = "519")]
        pub element_reliquary_set_response:
            Option<GameplayRecommendationElementReliquarySetResponse>,
        #[prost(message, optional, tag = "1637")]
        pub weapon_response: Option<GameplayRecommendationWeaponResponse>,
        #[prost(message, optional, tag = "554")]
        pub element_weapon_response: Option<GameplayRecommendationElementWeaponResponse>,
    }

    pub const GET_RELIQUARY_WEAR_CUSTOM_DATA_REQ: u16 = 28744;
    pub const GET_RELIQUARY_WEAR_CUSTOM_DATA_RSP: u16 = 26498;
    pub const SAVE_RELIQUARY_WEAR_CUSTOM_DATA_REQ: u16 = 1999;
    pub const DELETE_RELIQUARY_WEAR_CUSTOM_DATA_REQ: u16 = 21020;

    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryWearCustomData {
        #[prost(uint32, repeated, tag = "1")]
        pub main_prop_type_list: Vec<u32>,
        #[prost(message, repeated, tag = "4")]
        pub main_prop_type_map: Vec<super::basic_features::Uint32Pair>,
        #[prost(uint32, repeated, tag = "5")]
        pub append_prop_type_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "6")]
        pub reliquary_set_id_list: Vec<u32>,
        #[prost(uint32, tag = "7")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "8")]
        pub index: u32,
        #[prost(uint32, tag = "9")]
        pub avatar_element_type: u32,
        #[prost(bool, tag = "10")]
        pub is_all: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SaveReliquaryWearCustomDataReq {
        #[prost(message, optional, tag = "8")]
        pub custom_data: Option<ReliquaryWearCustomData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DeleteReliquaryWearCustomDataReq {
        #[prost(uint32, tag = "3")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "10")]
        pub index: u32,
        #[prost(uint32, tag = "15")]
        pub avatar_element_type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquaryWearCustomDataReq {
        #[prost(uint32, tag = "2")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "9")]
        pub avatar_element_type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquaryWearCustomDataRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "9")]
        pub custom_data_list: Vec<ReliquaryWearCustomData>,
    }

    pub const SAVE_RELIQUARY_SET_SCHEME_REQ: u16 = 23099;
    pub const SAVE_RELIQUARY_SET_SCHEME_RSP: u16 = 3455;
    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryLockMainPropFilter {
        #[prost(uint32, tag = "7")]
        pub equip_type: u32,
        #[prost(uint32, repeated, tag = "10")]
        pub main_prop_type_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryLockAppendPropFilter {
        #[prost(uint32, repeated, tag = "5")]
        pub required_append_prop_list: Vec<u32>,
        #[prost(uint32, tag = "8")]
        pub equip_type: u32,
        #[prost(uint32, tag = "10")]
        pub min_count: u32,
        #[prost(uint32, repeated, tag = "14")]
        pub optional_append_prop_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryLockScheme {
        #[prost(uint32, tag = "1")]
        pub scheme_id: u32,
        #[prost(bool, tag = "2")]
        pub is_default: bool,
        #[prost(message, repeated, tag = "3")]
        pub main_prop_filter_list: Vec<ReliquaryLockMainPropFilter>,
        #[prost(uint32, tag = "6")]
        pub version: u32,
        #[prost(message, repeated, tag = "7")]
        pub append_prop_filter_list: Vec<ReliquaryLockAppendPropFilter>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquarySetSchemeData {
        #[prost(message, repeated, tag = "4")]
        pub custom_scheme_list: Vec<ReliquaryLockScheme>,
        #[prost(uint32, tag = "10")]
        pub reliquary_set_id: u32,
        #[prost(message, repeated, tag = "13")]
        pub default_scheme_list: Vec<ReliquaryLockScheme>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SaveReliquarySetSchemeReq {
        #[prost(message, optional, tag = "7")]
        pub scheme: Option<ReliquaryLockScheme>,
        #[prost(uint32, tag = "10")]
        pub reliquary_set_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SaveReliquarySetSchemeRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
    }

    pub const SET_EQUIP_AVATAR_PREVIEW_REQ: u16 = 24489;
    pub const SET_EQUIP_AVATAR_PREVIEW_RSP: u16 = 25933;
    #[derive(Clone, PartialEq, Message)]
    pub struct SetEquipAvatarPreviewReq {
        #[prost(uint64, tag = "6")]
        pub avatar_guid: u64,
        #[prost(uint64, repeated, tag = "9")]
        pub equip_guid_list: Vec<u64>,
        #[prost(uint32, tag = "11")]
        pub index: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SetEquipAvatarPreviewRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(message, optional, tag = "2")]
        pub before: Option<super::AvatarProbe>,
        #[prost(uint32, tag = "10")]
        pub index: u32,
        #[prost(message, optional, tag = "15")]
        pub after: Option<super::AvatarProbe>,
    }

    pub const SET_EQUIP_BATCH_REQ: u16 = 24464;
    pub const SET_EQUIP_BATCH_RSP: u16 = 8323;
    #[derive(Clone, PartialEq, Message)]
    pub struct SetEquipBatchReq {
        #[prost(uint64, repeated, tag = "2")]
        pub equip_guid_list: Vec<u64>,
        #[prost(uint32, tag = "4")]
        pub equip_type: u32,
        #[prost(uint32, tag = "8")]
        pub equip_id: u32,
        #[prost(uint64, tag = "11")]
        pub avatar_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SetEquipBatchRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    pub const WEAR_TPS_EQUIP_REQ: u16 = 24204;
    pub const WEAR_TPS_EQUIP_RSP: u16 = 22888;
    #[derive(Clone, PartialEq, Message)]
    pub struct WearTpsEquipReq {
        #[prost(uint64, repeated, tag = "9")]
        pub equip_guid_list: Vec<u64>,
        #[prost(uint64, tag = "15")]
        pub avatar_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WearTpsEquipRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint64, repeated, tag = "7")]
        pub equip_guid_list: Vec<u64>,
        #[prost(uint64, tag = "8")]
        pub avatar_guid: u64,
    }

    pub const ITEM_RENAME_AVATAR_REQ: u16 = 6706;
    pub const ITEM_RENAME_AVATAR_RSP: u16 = 23950;
    #[derive(Clone, PartialEq, Message)]
    pub struct ItemRenameAvatarReq {
        #[prost(string, tag = "9")]
        pub avatar_name: String,
        #[prost(uint32, tag = "12")]
        pub rename_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ItemRenameAvatarRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub rename_id: u32,
        #[prost(uint32, tag = "14")]
        pub cd_time: u32,
    }

    pub const GET_ACTIVITY_PREVIEW_AVATAR_INFO_REQ: u16 = 7448;
    pub const GET_ACTIVITY_PREVIEW_AVATAR_INFO_RSP: u16 = 29072;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetActivityPreviewAvatarInfoReq {
        #[prost(uint32, tag = "1")]
        pub avatar_trial_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetActivityPreviewAvatarInfoRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub avatar_trial_id: u32,
    }

    pub const QUEST_CREATE_ENTITY_REQ: u16 = 24699;
    pub const QUEST_CREATE_ENTITY_RSP: u16 = 20922;
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestCreateEntityReq {
        #[prost(uint32, tag = "2")]
        pub parent_quest_id: u32,
        #[prost(bool, tag = "5")]
        pub is_rewind: bool,
        #[prost(uint32, tag = "12")]
        pub quest_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestCreateEntityRsp {
        #[prost(uint32, tag = "2")]
        pub entity_id: u32,
        #[prost(uint32, tag = "4")]
        pub quest_id: u32,
        #[prost(uint32, tag = "8")]
        pub parent_quest_id: u32,
        #[prost(bool, tag = "11")]
        pub is_rewind: bool,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const QUEST_UPDATE_QUEST_VAR_REQ: u16 = 28954;
    pub const QUEST_UPDATE_QUEST_VAR_RSP: u16 = 1547;
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestUpdateQuestVarReq {
        #[prost(uint32, tag = "3")]
        pub parent_quest_id: u32,
        #[prost(uint32, tag = "6")]
        pub quest_id: u32,
        #[prost(uint32, tag = "11")]
        pub parent_quest_var_seq: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestUpdateQuestVarRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "6")]
        pub quest_id: u32,
        #[prost(uint32, tag = "7")]
        pub parent_quest_id: u32,
        #[prost(uint32, tag = "13")]
        pub parent_quest_var_seq: u32,
    }

    pub const QUEST_QUICK_LAUNCH_REQ: u16 = 3353;
    pub const QUEST_QUICK_LAUNCH_RSP: u16 = 21976;
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestQuickLaunchReq {
        #[prost(uint32, tag = "4")]
        pub quest_id: u32,
        #[prost(bool, tag = "15")]
        pub is_enter_focus_mode: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestQuickLaunchRsp {
        #[prost(uint32, tag = "5")]
        pub quest_id: u32,
        #[prost(int32, tag = "8")]
        pub quick_launch_num: i32,
        #[prost(bool, tag = "10")]
        pub is_enter_focus_mode: bool,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const QUEST_MUTUAL_CONTINUE_REQ: u16 = 3575;
    pub const QUEST_MUTUAL_CONTINUE_RSP: u16 = 7396;
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestMutualContinueReq {
        #[prost(uint32, repeated, tag = "6")]
        pub continue_quest_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestMutualContinueRsp {
        #[prost(uint32, repeated, tag = "4")]
        pub continue_quest_id_list: Vec<u32>,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(bool, tag = "12")]
        pub mutual_continue_flag: bool,
    }

    pub const QUEST_CHECK_ROLL_REQ: u16 = 6528;
    pub const QUEST_CHECK_ROLL_RSP: u16 = 26882;
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestCheckRollReq {
        #[prost(uint32, tag = "1")]
        pub quest_id: u32,
        #[prost(uint32, tag = "10")]
        pub parent_quest_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestCheckRollRsp {
        #[prost(uint32, tag = "1")]
        pub config_id: u32,
        #[prost(uint32, repeated, tag = "8")]
        pub quest_roll_id_list: Vec<u32>,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "10")]
        pub parent_quest_id: u32,
        #[prost(bool, tag = "12")]
        pub is_success: bool,
        #[prost(uint32, tag = "13")]
        pub check_id: u32,
    }

    pub const ITEM_GIVING_REQ: u16 = 25136;
    pub const ITEM_GIVING_RSP: u16 = 4220;
    #[derive(Clone, PartialEq, Message)]
    pub struct ItemGivingReq {
        #[prost(uint32, tag = "9")]
        pub giving_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ItemGivingRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub giving_id: u32,
        #[prost(uint32, tag = "15")]
        pub giving_group_id: u32,
    }

    pub const TAKE_BACK_GIVING_ITEM_REQ: u16 = 28462;
    pub const TAKE_BACK_GIVING_ITEM_RSP: u16 = 24306;
    #[derive(Clone, PartialEq, Message)]
    pub struct TakeBackGivingItemReq {
        #[prost(uint32, tag = "9")]
        pub giving_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TakeBackGivingItemRsp {
        #[prost(uint32, tag = "8")]
        pub giving_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const SUBMIT_QUEST_EVENTS_GIVING_REQ: u16 = 25363;
    pub const SUBMIT_QUEST_EVENTS_GIVING_RSP: u16 = 3889;
    #[derive(Clone, PartialEq, Message)]
    pub struct SubmitQuestEventsGivingReq {
        #[prost(uint32, tag = "6")]
        pub quest_events_id: u32,
        #[prost(uint32, tag = "12")]
        pub events_giving_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SubmitQuestEventsGivingRsp {
        #[prost(uint32, tag = "1")]
        pub quest_events_id: u32,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, tag = "9")]
        pub events_giving_id: u32,
    }

    pub const ASSOCIATE_INFERENCE_WORD_REQ: u16 = 28182;
    pub const ASSOCIATE_INFERENCE_WORD_RSP: u16 = 26309;
    #[derive(Clone, PartialEq, Message)]
    pub struct AssociateInferenceWordReq {
        #[prost(uint32, tag = "5")]
        pub base_word_id: u32,
        #[prost(uint32, tag = "10")]
        pub associate_word_id: u32,
        #[prost(uint32, tag = "12")]
        pub page_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AssociateInferenceWordRsp {
        #[prost(uint32, tag = "1")]
        pub page_id: u32,
        #[prost(uint32, tag = "2")]
        pub base_word_id: u32,
        #[prost(uint32, tag = "5")]
        pub associate_word_id: u32,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }

    pub const INTERPRET_INFERENCE_WORD_REQ: u16 = 26269;
    pub const INTERPRET_INFERENCE_WORD_RSP: u16 = 22006;
    #[derive(Clone, PartialEq, Message)]
    pub struct InterpretInferenceWordReq {
        #[prost(uint32, tag = "6")]
        pub page_id: u32,
        #[prost(uint32, tag = "14")]
        pub word_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct InterpretInferenceWordRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub page_id: u32,
        #[prost(uint32, tag = "14")]
        pub word_id: u32,
    }

    pub const SUBMIT_INFERENCE_WORD_REQ: u16 = 26084;
    pub const SUBMIT_INFERENCE_WORD_RSP: u16 = 24359;
    #[derive(Clone, PartialEq, Message)]
    pub struct SubmitInferenceWordReq {
        #[prost(uint32, tag = "5")]
        pub word_id: u32,
        #[prost(uint32, tag = "13")]
        pub page_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SubmitInferenceWordRsp {
        #[prost(uint32, tag = "4")]
        pub word_id: u32,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "10")]
        pub conclusion_id: u32,
        #[prost(uint32, tag = "15")]
        pub page_id: u32,
    }

    pub const BARGAIN_OFFER_PRICE_REQ: u16 = 6955;
    pub const BARGAIN_OFFER_PRICE_RSP: u16 = 23995;
    #[derive(Clone, PartialEq, Message)]
    pub struct BargainOfferPriceReq {
        #[prost(uint32, tag = "13")]
        pub bargain_id: u32,
        #[prost(uint32, tag = "14")]
        pub price: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BargainOfferPriceRsp {
        #[prost(uint32, tag = "4")]
        pub result_param: u32,
        #[prost(int32, tag = "8")]
        pub cur_mood: i32,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const GACHA_WISH_REQ: u16 = 7124;
    pub const GACHA_WISH_RSP: u16 = 2086;
    #[derive(Clone, PartialEq, Message)]
    pub struct GachaWishReq {
        #[prost(uint32, tag = "4")]
        pub gacha_type: u32,
        #[prost(uint32, tag = "8")]
        pub gacha_schedule_id: u32,
        #[prost(uint32, tag = "11")]
        pub item_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GachaWishRsp {
        #[prost(uint32, tag = "1")]
        pub wish_progress: u32,
        #[prost(uint32, tag = "6")]
        pub gacha_type: u32,
        #[prost(uint32, tag = "7")]
        pub gacha_schedule_id: u32,
        #[prost(uint32, tag = "9")]
        pub wish_max_progress: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub wish_item_id: u32,
    }

    pub const MCOIN_EXCHANGE_HCOIN_REQ: u16 = 5629;
    pub const MCOIN_EXCHANGE_HCOIN_RSP: u16 = 2789;
    #[derive(Clone, PartialEq, Message)]
    pub struct McoinExchangeHcoinReq {
        #[prost(uint32, tag = "5")]
        pub hcoin: u32,
        #[prost(uint32, tag = "13")]
        pub mcoin_cost: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct McoinExchangeHcoinRsp {
        #[prost(uint32, tag = "2")]
        pub hcoin: u32,
        #[prost(uint32, tag = "9")]
        pub mcoin_cost: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const RECHARGE_REQ: u16 = 6233;
    pub const RECHARGE_RSP: u16 = 20408;
    #[derive(Clone, PartialEq, Message)]
    pub struct RechargeReq {
        #[prost(message, optional, tag = "12")]
        pub product_id_entry: Option<RechargeProductIdEntry>,
        #[prost(message, optional, tag = "13")]
        pub card_product: Option<super::basic_features::ShopCardProduct>,
        #[prost(message, optional, tag = "14")]
        pub mcoin_product: Option<super::basic_features::ShopMcoinProduct>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RechargeProductIdEntry {
        #[prost(string, tag = "1")]
        pub product_id: String,
        #[prost(string, tag = "2")]
        pub price_tier: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RechargeRsp {
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(string, tag = "14")]
        pub product_id: String,
        #[prost(bool, tag = "15")]
        pub is_show_minors_hint: bool,
    }

    pub const ORDER_FINISH_NOTIFY: u16 = 9412;
    #[derive(Clone, PartialEq, Message)]
    pub struct OrderFinishNotify {
        #[prost(uint32, tag = "7")]
        pub card_product_remain_days: u32,
        #[prost(message, repeated, tag = "8")]
        pub item_list: Vec<super::basic_features::ItemParam>,
        #[prost(uint32, tag = "10")]
        pub config_id: u32,
        #[prost(string, tag = "14")]
        pub product_id: String,
    }

    pub const CARD_PRODUCT_REWARD_NOTIFY: u16 = 1387;
    #[derive(Clone, PartialEq, Message)]
    pub struct CardProductRewardNotify {
        #[prost(string, tag = "2")]
        pub product_id: String,
        #[prost(uint32, tag = "5")]
        pub remain_days: u32,
        #[prost(uint32, tag = "15")]
        pub hcoin: u32,
    }

    pub const INTELLIGENCE_BUY_GOODS_REQ: u16 = 27711;
    pub const INTELLIGENCE_BUY_GOODS_RSP: u16 = 24578;
    #[derive(Clone, PartialEq, Message)]
    pub struct IntelligenceBuyGoodsReq {
        #[prost(uint32, tag = "15")]
        pub id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IntelligenceBuyGoodsRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    pub const DAILY_ATTENDANCE_TAKE_REWARD_REQ: u16 = 21075;
    pub const DAILY_ATTENDANCE_TAKE_REWARD_RSP: u16 = 7354;
    #[derive(Clone, PartialEq, Message)]
    pub struct DailyAttendanceTakeRewardReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct DailyAttendanceTakeRewardRsp {
        #[prost(message, repeated, tag = "1")]
        pub item_list: Vec<super::basic_features::ItemParam>,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub attendance_reward_id: u32,
    }

    pub const DAILY_TASK_DATA_NOTIFY: u16 = 774;
    #[derive(Clone, PartialEq, Message)]
    pub struct DailyTaskDataNotify {
        #[prost(message, repeated, tag = "2")]
        pub finished_uid_daily_task_list: Vec<super::basic_features::Uint32Pair>,
        #[prost(uint32, tag = "4")]
        pub score_reward_id: u32,
        #[prost(bool, tag = "8")]
        pub is_taken_score_reward: bool,
        #[prost(uint32, tag = "10")]
        pub finished_num: u32,
    }

    pub const DAILY_TASK_PROGRESS_NOTIFY: u16 = 26901;
    #[derive(Clone, PartialEq, Message)]
    pub struct DailyTaskProgressNotify {
        #[prost(message, optional, tag = "3")]
        pub info: Option<DailyTaskInfo>,
    }

    pub const DAILY_TASK_SCORE_REWARD_NOTIFY: u16 = 29784;
    #[derive(Clone, PartialEq, Message)]
    pub struct DailyTaskScoreRewardNotify {
        #[prost(uint32, tag = "4")]
        pub reward_id: u32,
    }

    pub const DAILY_ATTENDANCE_DATA_NOTIFY: u16 = 7813;
    #[derive(Clone, PartialEq, Message)]
    pub struct DailyAttendanceDataNotify {
        #[prost(uint32, tag = "2")]
        pub reward_preview_id: u32,
        #[prost(uint32, tag = "4")]
        pub cur_progress: u32,
        #[prost(uint32, tag = "5")]
        pub daily_entry_id: u32,
        #[prost(uint32, tag = "8")]
        pub max_progress: u32,
        #[prost(uint32, tag = "9")]
        pub daily_group_id: u32,
        #[prost(uint32, tag = "11")]
        pub time_stamp: u32,
        #[prost(uint32, tag = "15")]
        pub daily_config_id: u32,
    }

    pub const WEEK_ACTIVE_GET_REWARD_REQ: u16 = 28707;
    pub const WEEK_ACTIVE_GET_REWARD_RSP: u16 = 6956;
    #[derive(Clone, PartialEq, Message)]
    pub struct WeekActiveGetRewardReq {
        #[prost(uint32, tag = "2")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "11")]
        pub progress: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WeekActiveGetRewardRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub progress: u32,
        #[prost(uint32, tag = "13")]
        pub schedule_id: u32,
    }

    pub const ACTIVITY_WEEK_REQ: u16 = 6313;
    pub const WEEK_ACTIVE_DETAIL_UPDATE_NOTIFY: u16 = 3986;
    pub const WEEK_ACTIVE_SELECT_AVATAR_REQ: u16 = 6334;
    pub const WEEK_ACTIVE_SELECT_AVATAR_RSP: u16 = 23777;
    #[derive(Clone, PartialEq, Message)]
    pub struct WeekActiveSelectAvatarReq {
        #[prost(uint32, tag = "8")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "15")]
        pub avatar_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WeekActiveSelectAvatarRsp {
        #[prost(uint32, tag = "3")]
        pub schedule_id: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub avatar_id: u32,
    }

    pub const SALESMAN_TAKE_REWARD_REQ: u16 = 8644;
    pub const SALESMAN_TAKE_REWARD_RSP: u16 = 4014;
    #[derive(Clone, PartialEq, Message)]
    pub struct SalesmanTakeRewardReq {
        #[prost(uint32, tag = "12")]
        pub position: u32,
        #[prost(uint32, tag = "14")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SalesmanTakeRewardRsp {
        #[prost(uint32, tag = "1")]
        pub schedule_id: u32,
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "4")]
        pub reward_id: u32,
        #[prost(uint32, tag = "6")]
        pub position: u32,
    }

    pub const FURNITURE_MAKE_CANCEL_REQ: u16 = 1436;
    pub const FURNITURE_MAKE_CANCEL_RSP: u16 = 8191;
    #[derive(Clone, PartialEq, Message)]
    pub struct FurnitureMakeCancelReq {
        #[prost(uint32, tag = "2")]
        pub make_id: u32,
        #[prost(uint32, tag = "15")]
        pub index: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FurnitureMakeCancelRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub make_id: u32,
    }

    pub const HOME_EXCHANGE_WOOD_REQ: u16 = 24368;
    pub const HOME_EXCHANGE_WOOD_RSP: u16 = 2644;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeExchangeWoodReq {
        #[prost(uint32, tag = "3")]
        pub wood_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeExchangeWoodRsp {
        #[prost(uint32, tag = "7")]
        pub exchanged_count: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "13")]
        pub wood_id: u32,
        #[prost(uint32, tag = "15")]
        pub wood_count: u32,
    }

    pub const HOME_CREATE_BLUEPRINT_REQ: u16 = 26783;
    pub const HOME_CREATE_BLUEPRINT_RSP: u16 = 4652;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeCreateBlueprintReq {
        #[prost(string, tag = "6")]
        pub server_share_code: String,
        #[prost(uint32, tag = "8")]
        pub gen_share_code_count: u32,
        #[prost(uint32, tag = "13")]
        pub slot_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeCreateBlueprintRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const HOME_PREVIEW_BLUEPRINT_REQ: u16 = 9610;
    pub const HOME_PREVIEW_BLUEPRINT_RSP: u16 = 29831;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomePreviewBlueprintReq {
        #[prost(string, tag = "3")]
        pub share_code: String,
        #[prost(uint32, tag = "13")]
        pub slot_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomePreviewBlueprintRsp {
        #[prost(string, tag = "3")]
        pub share_code: String,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const HOME_SEARCH_BLUEPRINT_REQ: u16 = 29380;
    pub const HOME_SEARCH_BLUEPRINT_RSP: u16 = 29661;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeSearchBlueprintReq {
        #[prost(string, tag = "13")]
        pub share_code: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeSearchBlueprintRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    pub const HOME_EDIT_CUSTOM_FURNITURE_REQ: u16 = 881;
    pub const HOME_EDIT_CUSTOM_FURNITURE_RSP: u16 = 26039;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeEditCustomFurnitureReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeEditCustomFurnitureRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const HOME_UPDATE_FISH_FARMING_INFO_REQ: u16 = 6652;
    pub const HOME_UPDATE_FISH_FARMING_INFO_RSP: u16 = 1648;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeUpdateFishFarmingInfoReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeUpdateFishFarmingInfoRsp {
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    pub const HOME_UPDATE_PICTURE_FRAME_INFO_REQ: u16 = 6646;
    pub const HOME_UPDATE_PICTURE_FRAME_INFO_RSP: u16 = 21250;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeUpdatePictureFrameInfoReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeUpdatePictureFrameInfoRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    pub const HOME_GET_GROUP_RECORD_REQ: u16 = 2175;
    pub const HOME_GET_GROUP_RECORD_RSP: u16 = 1842;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeGetGroupRecordReq {
        #[prost(uint32, tag = "9")]
        pub group_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeGetGroupRecordRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub record_type: u32,
    }

    pub const HOME_SHOP_CART_INFO_UPDATE_REQ: u16 = 6829;
    pub const HOME_SHOP_CART_INFO_UPDATE_RSP: u16 = 5405;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeShopCartInfoUpdateReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeShopCartInfoUpdateRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
    }

    pub const HOMEWORLD_CONSTRUCT_MAPPING_CHANGE_REQ: u16 = 5955;
    pub const HOMEWORLD_CONSTRUCT_MAPPING_CHANGE_RSP: u16 = 26418;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeworldConstructMappingChangeReq {
        #[prost(uint32, tag = "6")]
        pub furniture_type: u32,
        #[prost(uint32, tag = "9")]
        pub avatar_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeworldConstructMappingChangeRsp {
        #[prost(uint32, tag = "1")]
        pub avatar_id: u32,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, tag = "13")]
        pub furniture_type: u32,
    }

    pub const GCGDS_DECK_SAVE_REQ: u16 = 25730;
    pub const GCGDS_DECK_SAVE_RSP: u16 = 4815;
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGDSDeckSaveReq {
        #[prost(uint32, tag = "1")]
        pub deck_id: u32,
        #[prost(uint32, repeated, tag = "7")]
        pub card_list: Vec<u32>,
        #[prost(string, tag = "12")]
        pub name: String,
        #[prost(uint32, repeated, tag = "13")]
        pub character_card_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGDSDeckSaveRsp {
        #[prost(bool, tag = "1")]
        pub is_valid: bool,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub deck_id: u32,
        #[prost(fixed32, tag = "15")]
        pub create_time: u32,
    }

    pub const GCG_OPERATION_REQ: u16 = 20523;
    pub const GCG_OPERATION_RSP: u16 = 4830;
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperationRedraw {
        #[prost(uint32, repeated, tag = "14")]
        pub card_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperationOnStageSelect {
        #[prost(uint32, repeated, tag = "10")]
        pub cost_dice_index_list: Vec<u32>,
        #[prost(uint32, tag = "11")]
        pub card_guid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperationReroll {
        #[prost(uint32, repeated, tag = "1")]
        pub dice_index_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperationAttack {
        #[prost(uint32, repeated, tag = "3")]
        pub cost_dice_index_list: Vec<u32>,
        #[prost(uint32, tag = "8")]
        pub skill_id: u32,
        #[prost(uint32, repeated, tag = "13")]
        pub target_card_guid_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperationPass {}
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperationPlayCard {
        #[prost(uint32, tag = "1")]
        pub replace_card_guid: u32,
        #[prost(uint32, repeated, tag = "6")]
        pub cost_dice_index_list: Vec<u32>,
        #[prost(uint32, tag = "11")]
        pub card_guid: u32,
        #[prost(uint32, repeated, tag = "15")]
        pub target_card_guid_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperationReboot {
        #[prost(uint32, repeated, tag = "9")]
        pub cost_card_guid_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "10")]
        pub dice_index_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperationSurrender {}
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperationChangeCharacterIndex {
        #[prost(uint32, repeated, tag = "1")]
        pub character_index_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperationVehicle {
        #[prost(uint32, repeated, tag = "6")]
        pub cost_dice_index_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "9")]
        pub target_card_guid_list: Vec<u32>,
        #[prost(uint32, tag = "15")]
        pub skill_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperationDiscover {
        #[prost(uint32, tag = "7")]
        pub card_guid: u32,
        #[prost(uint32, tag = "11")]
        pub operation_discover_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperationDiscoverRefresh {}
    #[derive(Clone, PartialEq, ::prost::Oneof)]
    pub enum GCGOperationKind {
        #[prost(message, tag = "1")]
        OpRedraw(GCGOperationRedraw),
        #[prost(message, tag = "2")]
        OpSurrender(GCGOperationSurrender),
        #[prost(message, tag = "3")]
        OpAttack(GCGOperationAttack),
        #[prost(message, tag = "4")]
        OpReboot(GCGOperationReboot),
        #[prost(message, tag = "5")]
        OpChangeCharacterIndex(GCGOperationChangeCharacterIndex),
        #[prost(message, tag = "6")]
        OpVehicle(GCGOperationVehicle),
        #[prost(message, tag = "9")]
        OpDiscoverRefresh(GCGOperationDiscoverRefresh),
        #[prost(message, tag = "10")]
        OpReroll(GCGOperationReroll),
        #[prost(message, tag = "11")]
        OpPlayCard(GCGOperationPlayCard),
        #[prost(message, tag = "12")]
        OpDiscover(GCGOperationDiscover),
        #[prost(message, tag = "13")]
        OpPass(GCGOperationPass),
        #[prost(message, tag = "14")]
        OpSelectOnStage(GCGOperationOnStageSelect),
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperation {
        #[prost(
            oneof = "GCGOperationKind",
            tags = "1, 2, 3, 4, 5, 6, 9, 10, 11, 12, 13, 14"
        )]
        pub op: Option<GCGOperationKind>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperationReq {
        #[prost(message, optional, tag = "3")]
        pub op: Option<GCGOperation>,
        #[prost(uint32, tag = "4")]
        pub gcg_id: u32,
        #[prost(uint32, tag = "10")]
        pub gcg_operation_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGOperationRsp {
        #[prost(uint32, tag = "4")]
        pub gcg_id: u32,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    pub const GCG_LEVEL_CHALLENGE_NOTIFY: u16 = 383;
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGBossChallengeData {
        #[prost(uint32, repeated, tag = "5")]
        pub unlock_level_id_list: Vec<u32>,
        #[prost(uint32, tag = "13")]
        pub id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGLevelData {
        #[prost(uint32, repeated, tag = "5")]
        pub finished_challenge_id_list: Vec<u32>,
        #[prost(uint32, tag = "7")]
        pub level_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGLevelChallengeNotify {
        #[prost(uint32, repeated, tag = "6")]
        pub unlock_world_challenge_list: Vec<u32>,
        #[prost(message, repeated, tag = "11")]
        pub unlock_boss_challenge_list: Vec<GCGBossChallengeData>,
        #[prost(message, repeated, tag = "15")]
        pub level_list: Vec<GCGLevelData>,
    }

    pub const GCG_WEEK_CHALLENGE_INFO_NOTIFY: u16 = 1037;
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGWeekChallengeInfo {
        #[prost(uint32, tag = "5")]
        pub npc_id: u32,
        #[prost(uint32, tag = "13")]
        pub unlock_time: u32,
        #[prost(bool, tag = "14")]
        pub is_finished: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGWeekChallengeInfoNotify {
        #[prost(bool, tag = "2")]
        pub is_notify_npc_change: bool,
        #[prost(message, repeated, tag = "4")]
        pub challenge_info_list: Vec<GCGWeekChallengeInfo>,
        #[prost(uint32, tag = "7")]
        pub next_refresh_time: u32,
        #[prost(uint32, tag = "8")]
        pub gcg_week_reward_id: u32,
        #[prost(message, repeated, tag = "9")]
        pub item_param_list: Vec<super::basic_features::ItemParam>,
    }

    pub const GCG_INVITE_LEVEL_TYPE_REQ: u16 = 388;
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGInviteLevelTypeReq {
        #[prost(int32, tag = "1")]
        pub level_type: i32,
        #[prost(uint32, tag = "9")]
        pub level_id: u32,
        #[prost(uint32, tag = "12")]
        pub config_id: u32,
    }

    pub const GCG_GAME_BRIEF_SYNC_NOTIFY: u16 = 3085;
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGPlayerBriefData {
        #[prost(string, tag = "1")]
        pub online_id: String,
        #[prost(message, optional, tag = "3")]
        pub profile_picture: Option<super::basic_features::ProfilePicture>,
        #[prost(string, tag = "6")]
        pub psn_id: String,
        #[prost(uint32, tag = "7")]
        pub controller_id: u32,
        #[prost(string, tag = "8")]
        pub nick_name: String,
        #[prost(uint32, tag = "9")]
        pub uid: u32,
        #[prost(string, tag = "11")]
        pub xbox_gamertag: String,
        #[prost(uint32, repeated, tag = "13")]
        pub card_id_list: Vec<u32>,
        #[prost(map = "uint32, uint32", tag = "14")]
        pub card_face_map: std::collections::HashMap<u32, u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGGameBriefData {
        #[prost(uint32, tag = "1")]
        pub game_id: u32,
        #[prost(int32, tag = "4")]
        pub business_type: i32,
        #[prost(uint32, tag = "8")]
        pub verify_code: u32,
        #[prost(uint32, tag = "9")]
        pub platform_type: u32,
        #[prost(uint32, tag = "13")]
        pub game_uid: u32,
        #[prost(message, repeated, tag = "15")]
        pub player_brief_list: Vec<GCGPlayerBriefData>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGGameBriefSyncNotify {
        #[prost(bool, tag = "9")]
        pub gcg_game_flag: bool,
        #[prost(message, optional, tag = "15")]
        pub gcg_game_brief_data: Option<GCGGameBriefData>,
    }

    pub const GCG_MESSAGE_PACK_NOTIFY: u16 = 23138;
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgPass {
        #[prost(uint32, tag = "2")]
        pub controller_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgAddDice {
        #[prost(int32, tag = "3")]
        pub change_count: i32,
        #[prost(int32, tag = "6")]
        pub reason: i32,
        #[prost(uint32, tag = "11")]
        pub controller_id: u32,
        #[prost(map = "uint32, int32", tag = "13")]
        pub dice_updates: std::collections::HashMap<u32, i32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgCharDie {
        #[prost(uint32, tag = "4")]
        pub controller_id: u32,
        #[prost(uint32, tag = "7")]
        pub card_guid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgTokenChange {
        #[prost(uint32, tag = "1")]
        pub old_value: u32,
        #[prost(uint32, tag = "4")]
        pub card_guid: u32,
        #[prost(int32, tag = "7")]
        pub reason: i32,
        #[prost(uint32, tag = "9")]
        pub token_type: u32,
        #[prost(uint32, tag = "11")]
        pub new_value: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgAddCards {
        #[prost(int32, tag = "1")]
        pub reason: i32,
        #[prost(uint32, tag = "2")]
        pub controller_id: u32,
        #[prost(uint32, tag = "5")]
        pub pos: u32,
        #[prost(uint32, repeated, tag = "13")]
        pub card_guid_list: Vec<u32>,
        #[prost(int32, tag = "15")]
        pub zone: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgRemoveCards {
        #[prost(uint32, repeated, tag = "6")]
        pub card_guid_list: Vec<u32>,
        #[prost(uint32, tag = "8")]
        pub controller_id: u32,
        #[prost(int32, tag = "10")]
        pub zone: i32,
        #[prost(int32, tag = "12")]
        pub reason: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgMoveCard {
        #[prost(uint32, repeated, tag = "5")]
        pub card_guid_list: Vec<u32>,
        #[prost(int32, tag = "6")]
        pub reason: i32,
        #[prost(int32, tag = "7")]
        pub destination_zone: i32,
        #[prost(int32, tag = "10")]
        pub source_zone: i32,
        #[prost(uint32, tag = "14")]
        pub controller_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgDiceRoll {
        #[prost(uint32, tag = "8")]
        pub dice_num: u32,
        #[prost(uint32, tag = "13")]
        pub controller_id: u32,
        #[prost(int32, repeated, tag = "14")]
        pub dice_side_list: Vec<i32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgDiceReroll {
        #[prost(uint32, tag = "1")]
        pub controller_id: u32,
        #[prost(int32, repeated, tag = "14")]
        pub dice_side_list: Vec<i32>,
        #[prost(uint32, repeated, tag = "15")]
        pub select_dice_index_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgDiscover {
        #[prost(uint32, tag = "2")]
        pub discover_id: u32,
        #[prost(uint32, tag = "7")]
        pub extra_info: u32,
        #[prost(uint32, tag = "9")]
        pub config_id: u32,
        #[prost(bool, tag = "11")]
        pub discover_flag: bool,
        #[prost(bool, tag = "12")]
        pub flag: bool,
        #[prost(uint32, repeated, tag = "13")]
        pub guid_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgDiscoverDetail {
        #[prost(message, optional, tag = "5")]
        pub discover: Option<GcgDiscover>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgDiscoverEnd {
        #[prost(uint32, tag = "9")]
        pub discover_id: u32,
        #[prost(uint32, tag = "12")]
        pub controller_id: u32,
        #[prost(uint32, tag = "14")]
        pub card_guid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgDiscoverRefresh {
        #[prost(uint32, tag = "2")]
        pub controller_id: u32,
        #[prost(uint32, tag = "6")]
        pub gcg_id: u32,
        #[prost(uint32, repeated, tag = "13")]
        pub guid_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgDiscoverRefreshCount {
        #[prost(uint32, tag = "3")]
        pub gcg_id: u32,
        #[prost(uint32, tag = "6")]
        pub controller_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgPhaseChange {
        #[prost(message, optional, tag = "1")]
        pub discover_detail: Option<GcgDiscoverDetail>,
        #[prost(int32, tag = "3")]
        pub phase_group: i32,
        #[prost(message, repeated, tag = "6")]
        pub allow_controller_list: Vec<super::basic_features::Uint32Pair>,
        #[prost(int32, tag = "12")]
        pub phase_type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgSelectOnStage {
        #[prost(int32, tag = "3")]
        pub reason: i32,
        #[prost(uint32, tag = "6")]
        pub controller_id: u32,
        #[prost(uint32, tag = "8")]
        pub card_guid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgSkillResult {
        #[prost(uint32, tag = "1")]
        pub config_id: u32,
        #[prost(uint32, tag = "2")]
        pub damage: u32,
        #[prost(uint32, tag = "3")]
        pub entry_id: u32,
        #[prost(uint32, tag = "5")]
        pub gcg_group_id: u32,
        #[prost(uint32, tag = "6")]
        pub gcg_level: u32,
        #[prost(message, repeated, tag = "9")]
        pub detail_list: Vec<GcgDamageDetail>,
        #[prost(uint32, tag = "10")]
        pub gcg_entry_id: u32,
        #[prost(uint32, tag = "11")]
        pub target_card_guid: u32,
        #[prost(uint32, tag = "13")]
        pub damage_element: u32,
        #[prost(uint32, tag = "14")]
        pub gcg_config_id: u32,
        #[prost(uint32, tag = "15")]
        pub skill_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgDamageDetail {
        #[prost(uint32, tag = "7")]
        pub card_guid: u32,
        #[prost(uint32, tag = "9")]
        pub skill_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgNoDamageSkillResult {
        #[prost(uint32, tag = "4")]
        pub skill_id: u32,
        #[prost(message, repeated, tag = "6")]
        pub detail_list: Vec<GcgDamageDetail>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgReactionBegin {
        #[prost(uint32, tag = "2")]
        pub skill_id: u32,
        #[prost(uint32, tag = "9")]
        pub card_guid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgReactionEnd {
        #[prost(uint32, tag = "12")]
        pub skill_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgSelectOnStageByEffect {
        #[prost(uint32, tag = "3")]
        pub skill_id: u32,
        #[prost(uint32, tag = "10")]
        pub card_guid: u32,
        #[prost(uint32, tag = "14")]
        pub controller_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgUseSkill {
        #[prost(uint32, tag = "10")]
        pub card_guid: u32,
        #[prost(uint32, tag = "14")]
        pub skill_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgUseSkillEnd {
        #[prost(uint32, tag = "6")]
        pub skill_id: u32,
        #[prost(uint32, tag = "8")]
        pub card_guid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgCostDice {
        #[prost(uint32, repeated, tag = "2")]
        pub select_dice_index_list: Vec<u32>,
        #[prost(int32, tag = "5")]
        pub reason: i32,
        #[prost(uint32, tag = "13")]
        pub controller_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgGameOver {
        #[prost(uint32, tag = "2")]
        pub win_controller_id: u32,
        #[prost(int32, tag = "11")]
        pub end_reason: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgDuelDataChange {
        #[prost(uint32, tag = "11")]
        pub round: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgUpdateController {
        #[prost(message, repeated, tag = "13")]
        pub allow_controller_list: Vec<super::basic_features::Uint32Pair>,
    }
    #[derive(Clone, PartialEq, ::prost::Oneof)]
    pub enum GCGMessagePayload {
        #[prost(message, tag = "1")]
        AddDice(GcgMsgAddDice),
        #[prost(message, tag = "5")]
        CostDice(GCGMsgCostDice),
        #[prost(message, tag = "9")]
        DiceReroll(GCGMsgDiceReroll),
        #[prost(message, tag = "4")]
        Pass(GCGMsgPass),
        #[prost(message, tag = "6")]
        CharDie(GCGMsgCharDie),
        #[prost(message, tag = "7")]
        TokenChange(GCGMsgTokenChange),
        #[prost(message, tag = "8")]
        AddCards(GCGMsgAddCards),
        #[prost(message, tag = "12")]
        RemoveCards(GCGMsgRemoveCards),
        #[prost(message, tag = "10")]
        DiceRoll(GCGMsgDiceRoll),
        #[prost(message, tag = "11")]
        PhaseChange(GCGMsgPhaseChange),
        #[prost(message, tag = "3")]
        MoveCard(GCGMsgMoveCard),
        #[prost(message, tag = "13")]
        SelectOnStage(GCGMsgSelectOnStage),
        #[prost(message, tag = "14")]
        SkillResult(GCGMsgSkillResult),
        #[prost(message, tag = "15")]
        UseSkill(GCGMsgUseSkill),
        #[prost(message, tag = "1775")]
        UseSkillEnd(GCGMsgUseSkillEnd),
        #[prost(message, tag = "280")]
        FieldUpdate(GCGMsgFieldUpdate),
        #[prost(message, tag = "382")]
        NoDamageSkillResult(GcgMsgNoDamageSkillResult),
        #[prost(message, tag = "1135")]
        ReactionBegin(GcgMsgReactionBegin),
        #[prost(message, tag = "1138")]
        ReactionEnd(GcgMsgReactionEnd),
        #[prost(message, tag = "1857")]
        SelectOnStageByEffect(GcgMsgSelectOnStageByEffect),
        #[prost(message, tag = "411")]
        ModifyAdd(GcgMsgModifyAdd),
        #[prost(message, tag = "1023")]
        NewCard(GcgMsgNewCard),
        #[prost(message, tag = "1092")]
        ModifyRemove(GcgMsgModifyRemove),
        #[prost(message, tag = "1154")]
        CardHenshin(GcgMsgCardHenshin),
        #[prost(message, tag = "1278")]
        ZoneShuffle(GcgMsgZoneShuffle),
        #[prost(message, tag = "1364")]
        UseLegend(GcgMsgUseLegend),
        #[prost(message, tag = "1768")]
        CardUpdate(GcgMsgCardUpdate),
        #[prost(message, tag = "441")]
        DiscoverEnd(GcgMsgDiscoverEnd),
        #[prost(message, tag = "1122")]
        DiscoverRefreshCount(GcgMsgDiscoverRefreshCount),
        #[prost(message, tag = "1792")]
        DiscoverRefresh(GcgMsgDiscoverRefresh),
        #[prost(message, tag = "814")]
        CostRevise(GCGMsgCostRevise),
        #[prost(message, tag = "840")]
        GameOver(GCGMsgGameOver),
        #[prost(message, tag = "1085")]
        DuelDataChange(GCGMsgDuelDataChange),
        #[prost(message, tag = "1417")]
        ClientPerform(GCGMsgClientPerform),
        #[prost(message, tag = "1839")]
        UpdateController(GCGMsgUpdateController),
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMessage {
        #[prost(
            oneof = "GCGMessagePayload",
            tags = "1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 280, 382, 411, 441, 814, 840, 1023, 1085, 1092, 1122, 1135, 1138, 1154, 1278, 1364, 1417, 1768, 1775, 1792, 1839, 1857"
        )]
        pub message: Option<GCGMessagePayload>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgUseLegend {
        #[prost(uint32, tag = "3")]
        pub controller_id: u32,
        #[prost(bool, tag = "5")]
        pub is_use: bool,
        #[prost(uint32, tag = "11")]
        pub card_guid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgCardUpdate {
        #[prost(message, optional, tag = "2")]
        pub card: Option<GcgCard>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgZoneShuffle {
        #[prost(uint32, tag = "5")]
        pub controller_id: u32,
        #[prost(int32, tag = "14")]
        pub zone_type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgNewCard {
        #[prost(message, optional, tag = "10")]
        pub card: Option<GcgCard>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgCardHenshin {
        #[prost(message, optional, tag = "11")]
        pub card: Option<GcgCard>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgModifyAdd {
        #[prost(uint32, tag = "5")]
        pub owner_card_guid: u32,
        #[prost(uint32, tag = "7")]
        pub pos: u32,
        #[prost(uint32, repeated, tag = "8")]
        pub card_guid_list: Vec<u32>,
        #[prost(uint32, tag = "12")]
        pub controller_id: u32,
        #[prost(int32, tag = "13")]
        pub reason: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMsgModifyRemove {
        #[prost(uint32, tag = "6")]
        pub controller_id: u32,
        #[prost(uint32, tag = "10")]
        pub owner_card_guid: u32,
        #[prost(uint32, repeated, tag = "11")]
        pub card_guid_list: Vec<u32>,
        #[prost(int32, tag = "13")]
        pub reason: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgCostRevise {
        #[prost(message, optional, tag = "9")]
        pub cost_revise: Option<GcgCostReviseInfo>,
        #[prost(uint32, tag = "11")]
        pub controller_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgFieldUpdate {
        #[prost(uint32, tag = "1")]
        pub deck_card_num: u32,
        #[prost(message, optional, tag = "3")]
        pub assist_zone: Option<GcgZone>,
        #[prost(uint32, tag = "4")]
        pub controller_id: u32,
        #[prost(message, optional, tag = "6")]
        pub character_zone: Option<GcgZone>,
        #[prost(message, optional, tag = "8")]
        pub summon_zone: Option<GcgZone>,
        #[prost(message, optional, tag = "9")]
        pub on_stage_zone: Option<GcgZone>,
        #[prost(message, repeated, tag = "10")]
        pub card_list: Vec<GcgCard>,
        #[prost(map = "uint32, message", tag = "11")]
        pub modify_zone_map: std::collections::HashMap<u32, GcgZone>,
        #[prost(message, optional, tag = "13")]
        pub hand_zone: Option<GcgZone>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMsgClientPerform {
        #[prost(uint32, repeated, tag = "14")]
        pub param_list: Vec<u32>,
        #[prost(int32, tag = "15")]
        pub perform_type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMessagePack {
        #[prost(int32, tag = "5")]
        pub action_type: i32,
        #[prost(message, repeated, tag = "6")]
        pub msg_list: Vec<GCGMessage>,
        #[prost(uint32, tag = "13")]
        pub action_trans_id: u32,
        #[prost(uint32, tag = "14")]
        pub controller_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGMessagePackNotify {
        #[prost(message, repeated, tag = "9")]
        pub msg_pack_list: Vec<GCGMessagePack>,
        #[prost(uint32, tag = "10")]
        pub server_seq: u32,
    }

    pub const GCG_SETTLE_NOTIFY: u16 = 7336;
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGSettleNotify {
        #[prost(message, repeated, tag = "1")]
        pub reward_item_list: Vec<super::basic_features::ItemParam>,
        #[prost(uint32, repeated, tag = "4")]
        pub forbid_finish_challenge_list: Vec<u32>,
        #[prost(int32, tag = "7")]
        pub business_type: i32,
        #[prost(uint32, repeated, tag = "8")]
        pub finished_challenge_id_list: Vec<u32>,
        #[prost(uint32, tag = "10")]
        pub win_controller_id: u32,
        #[prost(bool, tag = "11")]
        pub is_win: bool,
        #[prost(uint32, tag = "13")]
        pub game_id: u32,
        #[prost(int32, tag = "15")]
        pub reason: i32,
    }

    pub const GCG_GAME_CREATE_FAIL_REASON_NOTIFY: u16 = 28360;
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGGameCreateFailReasonNotify {
        #[prost(int32, tag = "14")]
        pub reason: i32,
    }

    pub const GCG_PICK_DETAIL_REQ: u16 = 28708;
    pub const GCG_PICK_DETAIL_RSP: u16 = 23377;
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGPickDetailReq {
        #[prost(uint32, repeated, tag = "1")]
        pub gcg_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGPickDetailRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "10")]
        pub gcg_id_list: Vec<u32>,
    }

    pub const GCG_SETTLE_OPTION_REQ: u16 = 28044;
    pub const GCG_SETTLE_OPTION_RSP: u16 = 23030;
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGSettleOptionReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGSettleOptionRsp {
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const GET_RECOMMENDED_MUSIC_GAME_BOOK_REQ: u16 = 328;
    pub const GET_RECOMMENDED_MUSIC_GAME_BOOK_RSP: u16 = 24385;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetRecommendedMusicGameBookReq {
        #[prost(uint32, tag = "7")]
        pub language_type: u32,
        #[prost(bool, tag = "12")]
        pub game_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetRecommendedMusicGameBookRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const MUSIC_GAME_BOOK_SAVE_SETTINGS_REQ: u16 = 21474;
    pub const MUSIC_GAME_BOOK_SAVE_SETTINGS_RSP: u16 = 28500;
    pub const MUSIC_GAME_BOOK_ALL_DATA_NOTIFY: u16 = 5174;

    #[derive(Clone, PartialEq, Message)]
    pub struct MusicGameBookSettings {
        #[prost(uint32, tag = "6")]
        pub game_entry_id: u32,
        #[prost(uint32, tag = "7")]
        pub game_group_id: u32,
        #[prost(bool, tag = "8")]
        pub game_opt_flag: bool,
        #[prost(bool, tag = "9")]
        pub game_state_flag: bool,
        #[prost(uint32, tag = "12")]
        pub game_config_id: u32,
        #[prost(bool, tag = "13")]
        pub game_flag: bool,
        #[prost(bool, tag = "14")]
        pub game_status_flag: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MusicGameBookAllDataNotify {
        #[prost(message, optional, tag = "1")]
        pub setting: Option<MusicGameBookSettings>,
        #[prost(uint32, repeated, tag = "5")]
        pub game_id_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MusicGameBookSaveSettingsReq {
        #[prost(message, optional, tag = "5")]
        pub setting: Option<MusicGameBookSettings>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MusicGameBookSaveSettingsRsp {
        #[prost(message, optional, tag = "1")]
        pub setting: Option<MusicGameBookSettings>,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const MUSIC_GAME_BOOK_SETTLE_REQ: u16 = 26878;
    pub const MUSIC_GAME_BOOK_SETTLE_RSP: u16 = 3118;
    #[derive(Clone, PartialEq, Message)]
    pub struct MusicGameBookSettleReq {
        #[prost(uint32, tag = "4")]
        pub music_basic_id: u32,
        #[prost(uint32, tag = "6")]
        pub score: u32,
        #[prost(uint32, repeated, tag = "7")]
        pub game_id_list: Vec<u32>,
        #[prost(bool, tag = "8")]
        pub is_save_score: bool,
        #[prost(uint64, tag = "9")]
        pub ugc_guid: u64,
        #[prost(uint32, tag = "10")]
        pub val2: u32,
        #[prost(float, tag = "11")]
        pub game_val: f32,
        #[prost(uint32, tag = "14")]
        pub max_combo: u32,
        #[prost(uint32, tag = "15")]
        pub restart_times: u32,
        #[prost(bool, tag = "430")]
        pub has_set_beat_map_delay: bool,
        #[prost(float, tag = "490")]
        pub speed: f32,
        #[prost(uint32, tag = "506")]
        pub game_book_id: u32,
        #[prost(bool, tag = "702")]
        pub has_set_drop_speed: bool,
        #[prost(uint32, repeated, tag = "821")]
        pub book_settle_id_list: Vec<u32>,
        #[prost(uint32, tag = "905")]
        pub key_audio_volume: u32,
        #[prost(uint32, tag = "1708")]
        pub finish_type: u32,
        #[prost(uint32, tag = "1822")]
        pub game_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MusicGameBookSettleRsp {
        #[prost(uint32, tag = "1")]
        pub music_basic_id: u32,
        #[prost(uint32, repeated, tag = "4")]
        pub book_settle_id_list: Vec<u32>,
        #[prost(uint64, tag = "5")]
        pub ugc_guid: u64,
        #[prost(bool, tag = "6")]
        pub is_liked: bool,
        #[prost(bool, tag = "8")]
        pub is_new_record: bool,
        #[prost(bool, tag = "9")]
        pub is_stored: bool,
        #[prost(uint32, tag = "12")]
        pub star: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const MUSIC_GAME_UGC_REPORT_REQ: u16 = 21066;
    pub const MUSIC_GAME_UGC_REPORT_RSP: u16 = 4437;
    #[derive(Clone, PartialEq, Message)]
    pub struct MusicGameUgcReportReq {
        #[prost(string, tag = "5")]
        pub content: String,
        #[prost(uint64, tag = "7")]
        pub target_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MusicGameUgcReportRsp {
        #[prost(uint64, tag = "2")]
        pub target_guid: u64,
        #[prost(uint32, tag = "5")]
        pub cd_time: u32,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }

    pub const CHECK_UGC_UPDATE_REQ: u16 = 7503;
    pub const CHECK_UGC_UPDATE_RSP: u16 = 23213;
    #[derive(Clone, PartialEq, Message)]
    pub struct CheckUgcUpdateReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct CheckUgcUpdateRsp {
        #[prost(uint64, repeated, tag = "2")]
        pub update_ugc_guid_list: Vec<u64>,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    pub const GET_STORE_UGC_INFO_REQ: u16 = 24103;
    pub const GET_STORE_UGC_INFO_RSP: u16 = 24954;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetStoreUgcInfoReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct GetStoreUgcInfoRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    pub const GET_UGC_BRIEF_INFO_REQ: u16 = 5390;
    pub const GET_UGC_BRIEF_INFO_RSP: u16 = 9962;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetUgcBriefInfoReq {
        #[prost(uint64, tag = "1")]
        pub ugc_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetUgcBriefInfoRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
        #[prost(uint64, tag = "14")]
        pub ugc_guid: u64,
    }

    pub const GET_UGC_REQ: u16 = 25880;
    pub const GET_UGC_RSP: u16 = 26501;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetUgcReq {
        #[prost(bool, tag = "6")]
        pub is_require_brief: bool,
        #[prost(uint32, tag = "7")]
        pub schedule_id: u32,
        #[prost(uint64, tag = "9")]
        pub ugc_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetUgcRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint64, tag = "10")]
        pub ugc_guid: u64,
    }

    pub const SAVE_UGC_REQ: u16 = 26197;
    pub const SAVE_UGC_RSP: u16 = 577;
    #[derive(Clone, PartialEq, Message)]
    pub struct SaveUgcReq {
        #[prost(uint32, tag = "5")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SaveUgcRsp {
        #[prost(bool, tag = "2")]
        pub save_ugc_flag: bool,
        #[prost(uint64, tag = "3")]
        pub ugc_guid: u64,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    pub const UGC_DEL_REQ: u16 = 1451;
    pub const UGC_DEL_RSP: u16 = 2011;
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDelReq {
        #[prost(uint64, tag = "13")]
        pub ugc_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDelRsp {
        #[prost(uint64, tag = "10")]
        pub ugc_guid: u64,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const UGC_VOTE_REQ: u16 = 21627;
    pub const UGC_VOTE_RSP: u16 = 26793;
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcVoteReq {
        #[prost(uint64, tag = "9")]
        pub ugc_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcVoteRsp {
        #[prost(uint64, tag = "4")]
        pub ugc_guid: u64,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    pub const UGC_DUNGEON_CANDIDATE_TEAM_CREATE_REQ: u16 = 5542;
    pub const UGC_DUNGEON_CANDIDATE_TEAM_CREATE_RSP: u16 = 3258;
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDungeonCandidateTeamCreateReq {
        #[prost(uint32, tag = "5")]
        pub dungeon_id: u32,
        #[prost(uint64, tag = "15")]
        pub dungeon_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDungeonCandidateTeamCreateRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    pub const UGC_DUNGEON_CHANGE_EDIT_ROOM_REQ: u16 = 25930;
    pub const UGC_DUNGEON_CHANGE_EDIT_ROOM_RSP: u16 = 20990;
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDungeonChangeEditRoomReq {
        #[prost(uint64, tag = "1")]
        pub guid: u64,
        #[prost(uint32, tag = "9")]
        pub room_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDungeonChangeEditRoomRsp {
        #[prost(uint64, tag = "4")]
        pub guid: u64,
        #[prost(uint32, tag = "13")]
        pub room_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const UGC_DUNGEON_CHANGE_PUBLISHED_SETTING_REQ: u16 = 27499;
    pub const UGC_DUNGEON_CHANGE_PUBLISHED_SETTING_RSP: u16 = 22882;
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDungeonChangePublishedSettingReq {
        #[prost(bool, tag = "7")]
        pub is_allow_import: bool,
        #[prost(uint64, tag = "9")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDungeonChangePublishedSettingRsp {
        #[prost(uint64, tag = "1")]
        pub guid: u64,
        #[prost(bool, tag = "7")]
        pub is_allow_import: bool,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const UGC_ENTER_DUNGEON_REQ: u16 = 3556;
    pub const UGC_ENTER_DUNGEON_RSP: u16 = 20432;
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcEnterDungeonReq {
        #[prost(uint32, tag = "2")]
        pub dungeon_id: u32,
        #[prost(uint32, tag = "7")]
        pub room_id: u32,
        #[prost(uint64, tag = "9")]
        pub dungeon_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcEnterDungeonRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
    }

    pub const SHORT_VIDEO_UPDATE_BRIEF_REQ: u16 = 3518;
    pub const SHORT_VIDEO_UPDATE_BRIEF_RSP: u16 = 20493;
    #[derive(Clone, PartialEq, Message)]
    pub struct ShortVideoUpdateBriefReq {
        #[prost(uint64, tag = "6")]
        pub target_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ShortVideoUpdateBriefRsp {
        #[prost(uint64, tag = "4")]
        pub target_guid: u64,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const GET_STREAMING_VIDEO_URL_REQ: u16 = 3774;
    pub const GET_STREAMING_VIDEO_URL_RSP: u16 = 595;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetStreamingVideoUrlReq {
        #[prost(uint32, tag = "13")]
        pub streaming_video_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetStreamingVideoUrlRsp {
        #[prost(string, tag = "2")]
        pub url: String,
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "10")]
        pub streaming_video_id: u32,
    }

    pub const REQUEST_LIVE_INFO_REQ: u16 = 20904;
    pub const REQUEST_LIVE_INFO_RSP: u16 = 22990;
    #[derive(Clone, PartialEq, Message)]
    pub struct RequestLiveInfoReq {
        #[prost(uint32, tag = "4")]
        pub live_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RequestLiveInfoRsp {
        #[prost(uint32, tag = "8")]
        pub live_id: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(string, tag = "13")]
        pub live_name: String,
        #[prost(string, tag = "15")]
        pub live_title: String,
    }

    pub const ROLE_COMBAT_BACK_TRACK_PREVIEW_REQ: u16 = 25593;
    pub const ROLE_COMBAT_BACK_TRACK_PREVIEW_RSP: u16 = 24593;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatBackTrackPreviewReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatBackTrackPreviewRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    pub const ROLE_COMBAT_GET_FRIEND_RENT_INFO_REQ: u16 = 8217;
    pub const ROLE_COMBAT_GET_FRIEND_RENT_INFO_RSP: u16 = 24387;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatGetFriendRentInfoReq {
        #[prost(bool, tag = "6")]
        pub combat_friend_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatGetFriendRentInfoRsp {
        #[prost(bool, tag = "10")]
        pub combat_friend_flag: bool,
        #[prost(uint32, repeated, tag = "11")]
        pub config_id_list: Vec<u32>,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const ROLE_COMBAT_GET_RENT_COUNT_REQ: u16 = 3224;
    pub const ROLE_COMBAT_GET_RENT_COUNT_RSP: u16 = 28854;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatGetRentCountReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatGetRentCountRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub role_combat_id: u32,
    }

    pub const ROLE_COMBAT_PERSONAL_SETTING_UPDATE_REQ: u16 = 2994;
    pub const ROLE_COMBAT_PERSONAL_SETTING_UPDATE_RSP: u16 = 3992;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatPersonalSettingUpdateReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatPersonalSettingUpdateRsp {
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    pub const DEAL_ADD_FRIEND_REQ: u16 = 28651;
    pub const DEAL_ADD_FRIEND_RSP: u16 = 5439;
    #[derive(Clone, PartialEq, Message)]
    pub struct DealAddFriendReq {
        #[prost(uint32, tag = "13")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DealAddFriendRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub target_uid: u32,
    }

    pub const DRAFT_OWNER_START_INVITE_REQ: u16 = 7901;
    pub const DRAFT_OWNER_START_INVITE_RSP: u16 = 9397;
    #[derive(Clone, PartialEq, Message)]
    pub struct DraftOwnerStartInviteReq {
        #[prost(uint32, tag = "15")]
        pub draft_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DraftOwnerStartInviteRsp {
        #[prost(uint32, tag = "9")]
        pub wrong_uid: u32,
        #[prost(uint32, tag = "10")]
        pub draft_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const PLAYER_REPORT_REQ: u16 = 8591;
    pub const PLAYER_REPORT_RSP: u16 = 25379;
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerReportReq {
        #[prost(uint32, tag = "5")]
        pub target_home_module_id: u32,
        #[prost(string, tag = "8")]
        pub target_home_module_name: String,
        #[prost(string, tag = "14")]
        pub content: String,
        #[prost(uint32, tag = "15")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerReportRsp {
        #[prost(uint32, tag = "2")]
        pub target_uid: u32,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub cd_time: u32,
    }

    pub const REFUSE_RECV_GIFT_SET_REQ: u16 = 25343;
    pub const REFUSE_RECV_GIFT_SET_RSP: u16 = 21895;
    #[derive(Clone, PartialEq, Message)]
    pub struct RefuseRecvGiftSetReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct RefuseRecvGiftSetRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    pub const GLOBAL_RANK_RECORD_UPDATE_REQ: u16 = 31057;
    pub const GLOBAL_RANK_RECORD_UPDATE_RSP: u16 = 39772;
    #[derive(Clone, PartialEq, Message)]
    pub struct GlobalRankRecordUpdateReq {
        #[prost(uint32, tag = "2")]
        pub rank_id: u32,
        #[prost(bool, tag = "5")]
        pub rank_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GlobalRankRecordUpdateRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub rank_id: u32,
        #[prost(bool, tag = "10")]
        pub rank_flag: bool,
    }

    pub const ACTIVITY_BANNER_CLEAR_REQ: u16 = 5775;
    pub const ACTIVITY_BANNER_CLEAR_RSP: u16 = 6007;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityBannerClearReq {
        #[prost(uint32, tag = "7")]
        pub activity_id: u32,
        #[prost(uint32, tag = "8")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityBannerClearRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "5")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "7")]
        pub activity_id: u32,
    }

    pub const ACTIVITY_CLIENT_PLAY_START_REQ: u16 = 22611;
    pub const ACTIVITY_CLIENT_PLAY_START_RSP: u16 = 2441;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityClientPlayStartReq {
        #[prost(uint32, tag = "4")]
        pub activity_id: u32,
        #[prost(uint32, tag = "8")]
        pub level_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityClientPlayStartRsp {
        #[prost(string, tag = "3")]
        pub activity_play_str: String,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub activity_id: u32,
        #[prost(uint32, tag = "15")]
        pub level_id: u32,
    }

    pub const ACTIVITY_CLIENT_PLAY_FINISH_REQ: u16 = 194;
    pub const ACTIVITY_CLIENT_PLAY_FINISH_RSP: u16 = 1662;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityClientPlayFinishReq {
        #[prost(uint32, tag = "6")]
        pub activity_id: u32,
        #[prost(uint32, tag = "7")]
        pub cost_time: u32,
        #[prost(bool, tag = "12")]
        pub is_interrupt: bool,
        #[prost(uint32, tag = "15")]
        pub level_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityClientPlayFinishRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub level_id: u32,
        #[prost(uint32, tag = "9")]
        pub activity_id: u32,
        #[prost(bool, tag = "10")]
        pub is_interrupt: bool,
        #[prost(uint32, tag = "14")]
        pub cost_time: u32,
    }

    pub const ACTIVITY_CLIENT_PLAY_ENTER_DUNGEON_REQ: u16 = 1424;
    pub const ACTIVITY_CLIENT_PLAY_ENTER_DUNGEON_RSP: u16 = 7341;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityClientPlayEnterDungeonReq {
        #[prost(uint32, tag = "7")]
        pub level_id: u32,
        #[prost(uint32, tag = "8")]
        pub play_type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityClientPlayEnterDungeonRsp {
        #[prost(uint32, tag = "2")]
        pub level_id: u32,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub play_type: u32,
    }

    pub const ACTIVITY_CLIENT_PLAY_GET_FRIEND_RECORD_LIST_REQ: u16 = 6333;
    pub const ACTIVITY_CLIENT_PLAY_GET_FRIEND_RECORD_LIST_RSP: u16 = 20492;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityClientPlayGetFriendRecordListReq {
        #[prost(uint32, tag = "2")]
        pub uid: u32,
        #[prost(uint32, tag = "7")]
        pub level_id: u32,
        #[prost(uint32, tag = "8")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "11")]
        pub play_type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityClientPlayGetFriendRecordListRsp {
        #[prost(uint32, tag = "2")]
        pub play_type: u32,
        #[prost(uint32, tag = "7")]
        pub level_id: u32,
        #[prost(uint32, tag = "8")]
        pub schedule_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const ACTIVITY_GET_FRIEND_GIFT_WISH_LIST_REQ: u16 = 23467;
    pub const ACTIVITY_GET_FRIEND_GIFT_WISH_LIST_RSP: u16 = 27968;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityGetFriendGiftWishListReq {
        #[prost(uint32, tag = "8")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityGetFriendGiftWishListRsp {
        #[prost(uint32, tag = "5")]
        pub schedule_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const ACTIVITY_GIVE_FRIEND_GIFT_REQ: u16 = 21042;
    pub const ACTIVITY_GIVE_FRIEND_GIFT_RSP: u16 = 2877;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityGiveFriendGiftReq {
        #[prost(uint32, tag = "3")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "10")]
        pub uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityGiveFriendGiftRsp {
        #[prost(uint32, repeated, tag = "8")]
        pub friend_gift_id_list: Vec<u32>,
        #[prost(uint32, tag = "9")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "10")]
        pub uid: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const ACTIVITY_SELECT_AVATAR_CARD_REQ: u16 = 25718;
    pub const ACTIVITY_SELECT_AVATAR_CARD_RSP: u16 = 28371;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivitySelectAvatarCardReq {
        #[prost(uint32, tag = "8")]
        pub reward_id: u32,
        #[prost(uint32, tag = "14")]
        pub activity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivitySelectAvatarCardRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "2")]
        pub activity_id: u32,
        #[prost(uint32, tag = "6")]
        pub reward_id: u32,
    }

    pub const ACTIVITY_TAKE_WATCHER_REWARD_REQ: u16 = 22324;
    pub const ACTIVITY_TAKE_WATCHER_REWARD_RSP: u16 = 99;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityTakeWatcherRewardReq {
        #[prost(uint32, tag = "5")]
        pub activity_id: u32,
        #[prost(uint32, tag = "11")]
        pub watcher_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityTakeWatcherRewardRsp {
        #[prost(uint32, tag = "6")]
        pub watcher_id: u32,
        #[prost(uint32, tag = "7")]
        pub activity_id: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    pub const ACTIVITY_TAKE_BATCH_WATCHER_REWARD_REQ: u16 = 5034;
    pub const ACTIVITY_TAKE_BATCH_WATCHER_REWARD_RSP: u16 = 22343;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityTakeBatchWatcherRewardReq {
        #[prost(uint32, tag = "4")]
        pub activity_id: u32,
        #[prost(uint32, repeated, tag = "9")]
        pub watcher_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityTakeBatchWatcherRewardRsp {
        #[prost(uint32, tag = "1")]
        pub activity_id: u32,
        #[prost(uint32, repeated, tag = "4")]
        pub watcher_id_list: Vec<u32>,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const ACTIVITY_TAKE_SCORE_REWARD_REQ: u16 = 24041;
    pub const ACTIVITY_TAKE_SCORE_REWARD_RSP: u16 = 26478;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityTakeScoreRewardReq {
        #[prost(uint32, tag = "3")]
        pub reward_config_id: u32,
        #[prost(uint32, tag = "8")]
        pub activity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityTakeScoreRewardRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub reward_config_id: u32,
        #[prost(uint32, tag = "10")]
        pub activity_id: u32,
    }

    pub const FOUNDATION_REQ: u16 = 27911;
    pub const FOUNDATION_RSP: u16 = 23894;
    #[derive(Clone, PartialEq, Message)]
    pub struct FoundationReq {
        #[prost(uint32, tag = "2")]
        pub point_config_id: u32,
        #[prost(uint32, tag = "8")]
        pub gadget_entity_id: u32,
        #[prost(uint32, tag = "14")]
        pub building_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FoundationRsp {
        #[prost(uint32, tag = "7")]
        pub gadget_entity_id: u32,
        #[prost(uint32, tag = "9")]
        pub building_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub point_config_id: u32,
    }

    pub const MULTISTAGE_PLAY_FINISH_STAGE_REQ: u16 = 21530;
    pub const MULTISTAGE_PLAY_FINISH_STAGE_RSP: u16 = 1445;
    #[derive(Clone, PartialEq, Message)]
    pub struct MultistagePlayFinishStageReq {
        #[prost(uint32, tag = "7")]
        pub group_id: u32,
        #[prost(uint32, tag = "11")]
        pub play_index: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MultistagePlayFinishStageRsp {
        #[prost(uint32, tag = "5")]
        pub group_id: u32,
        #[prost(uint32, tag = "8")]
        pub play_index: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const START_ARENA_CHALLENGE_LEVEL_REQ: u16 = 6429;
    pub const START_ARENA_CHALLENGE_LEVEL_RSP: u16 = 29090;
    #[derive(Clone, PartialEq, Message)]
    pub struct StartArenaChallengeLevelReq {
        #[prost(uint32, tag = "1")]
        pub gadget_entity_id: u32,
        #[prost(uint32, tag = "14")]
        pub challenge_level_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct StartArenaChallengeLevelRsp {
        #[prost(uint32, tag = "2")]
        pub stage_id: u32,
        #[prost(uint32, tag = "7")]
        pub challenge_type: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    pub const GET_EFFIGY_CHALLENGE_REQ: u16 = 29352;
    pub const GET_EFFIGY_CHALLENGE_RSP: u16 = 26073;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetEffigyChallengeReq {
        #[prost(bool, tag = "2")]
        pub effigy_challenge_flag: bool,
        #[prost(uint32, tag = "4")]
        pub difficulty_id: u32,
        #[prost(bool, tag = "11")]
        pub effigy_flag: bool,
        #[prost(uint32, repeated, tag = "14")]
        pub challenge_v5_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetEffigyChallengeRsp {
        #[prost(bool, tag = "6")]
        pub effigy_challenge_flag: bool,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const SEA_LAMP_FLY_LAMP_REQ: u16 = 1922;
    pub const SEA_LAMP_FLY_LAMP_RSP: u16 = 7064;
    #[derive(Clone, PartialEq, Message)]
    pub struct SeaLampFlyLampReq {
        #[prost(uint32, tag = "10")]
        pub item_id: u32,
        #[prost(uint32, tag = "12")]
        pub item_num: u32,
        #[prost(int32, tag = "15")]
        pub param: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SeaLampFlyLampRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "9")]
        pub item_num: u32,
        #[prost(uint32, tag = "14")]
        pub item_id: u32,
    }

    pub const ADVENTURER_STATUE_GET_DRIFT_BOTTLE_RECORD_REQ: u16 = 22127;
    pub const ADVENTURER_STATUE_GET_DRIFT_BOTTLE_RECORD_RSP: u16 = 29705;
    #[derive(Clone, PartialEq, Message)]
    pub struct AdventurerStatueGetDriftBottleRecordReq {
        #[prost(int32, tag = "5")]
        pub config_id: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AdventurerStatueGetDriftBottleRecordRsp {
        #[prost(int32, tag = "7")]
        pub config_id: i32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const ADVENTURER_STATUE_PICK_DRIFT_BOTTLE_REQ: u16 = 3387;
    pub const ADVENTURER_STATUE_PICK_DRIFT_BOTTLE_RSP: u16 = 24486;
    #[derive(Clone, PartialEq, Message)]
    pub struct AdventurerStatuePickDriftBottleReq {
        #[prost(uint32, tag = "2")]
        pub drift_bottle_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AdventurerStatuePickDriftBottleRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    pub const GET_BEYOND_ACTIVITY_INFO_REQ: u16 = 37544;
    pub const GET_BEYOND_ACTIVITY_INFO_RSP: u16 = 35657;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetBeyondActivityInfoReq {
        #[prost(uint32, repeated, tag = "4")]
        pub activity_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetBeyondActivityInfoRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
    }

    pub const BEYOND_ACTIVITY_TAKE_WATCHER_REWARD_REQ: u16 = 37425;
    pub const BEYOND_ACTIVITY_TAKE_WATCHER_REWARD_RSP: u16 = 35060;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondActivityTakeWatcherRewardReq {
        #[prost(uint32, tag = "3")]
        pub watcher_id: u32,
        #[prost(uint32, tag = "10")]
        pub activity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondActivityTakeWatcherRewardRsp {
        #[prost(uint32, tag = "2")]
        pub watcher_id: u32,
        #[prost(uint32, tag = "10")]
        pub activity_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const BEYOND_ACTIVITY_TAKE_WATCHER_REWARD_BATCH_REQ: u16 = 34337;
    pub const BEYOND_ACTIVITY_TAKE_WATCHER_REWARD_BATCH_RSP: u16 = 33195;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondActivityTakeWatcherRewardBatchReq {
        #[prost(uint32, tag = "5")]
        pub activity_id: u32,
        #[prost(uint32, repeated, tag = "11")]
        pub watcher_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondActivityTakeWatcherRewardBatchRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub activity_id: u32,
        #[prost(uint32, repeated, tag = "13")]
        pub watcher_id_list: Vec<u32>,
    }

    pub const BEYOND_HANDBOOK_REWARD_REQ: u16 = 26529;
    pub const BEYOND_HANDBOOK_REWARD_RSP: u16 = 27471;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHandbookRewardReq {
        #[prost(uint32, tag = "8")]
        pub beyond_handbook_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHandbookRewardRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, tag = "6")]
        pub beyond_handbook_id: u32,
    }

    pub const BEYOND_CLASSIC_MODE_TEAM_CHANGE_REQ: u16 = 6571;
    pub const BEYOND_CLASSIC_MODE_TEAM_CHANGE_RSP: u16 = 25214;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondClassicModeTeamChangeReq {
        #[prost(uint64, repeated, tag = "14")]
        pub avatar_guid_list: Vec<u64>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondClassicModeTeamChangeRsp {
        #[prost(uint64, repeated, tag = "4")]
        pub avatar_guid_list: Vec<u64>,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    pub const BEYOND_COSTUME_SET_SAVE_REQ: u16 = 895;
    pub const BEYOND_COSTUME_SET_SAVE_RSP: u16 = 2091;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCostumeSetSaveReq {
        #[prost(uint32, tag = "1")]
        pub operation: u32,
        #[prost(uint32, tag = "2")]
        pub target_costume_set_index: u32,
        #[prost(uint32, tag = "3")]
        pub beyond_costume_id: u32,
        #[prost(message, optional, tag = "9")]
        pub costume_set_detail: Option<super::BeyondCostumeSetInfo>,
        #[prost(uint64, tag = "10")]
        pub avatar_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCostumeSetSaveRsp {
        #[prost(uint32, tag = "4")]
        pub target_costume_set_index: u32,
        #[prost(uint64, tag = "5")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "7")]
        pub operation: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub beyond_costume_id: u32,
    }

    pub const BEYOND_RENAME_COSTUME_SET_REQ: u16 = 28823;
    pub const BEYOND_RENAME_COSTUME_SET_RSP: u16 = 20651;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondRenameCostumeSetReq {
        #[prost(uint32, tag = "1")]
        pub target_costume_set_index: u32,
        #[prost(uint64, tag = "9")]
        pub avatar_guid: u64,
        #[prost(string, tag = "15")]
        pub new_costume_set_name: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondRenameCostumeSetRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint64, tag = "5")]
        pub avatar_guid: u64,
        #[prost(string, tag = "10")]
        pub new_costume_set_name: String,
        #[prost(uint32, tag = "13")]
        pub target_costume_set_index: u32,
    }

    pub const BEYOND_DEL_COSTUME_SET_REQ: u16 = 5874;
    pub const BEYOND_DEL_COSTUME_SET_RSP: u16 = 26867;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondDelCostumeSetReq {
        #[prost(uint64, tag = "1")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "5")]
        pub target_costume_set_index: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondDelCostumeSetRsp {
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub target_costume_set_index: u32,
        #[prost(uint64, tag = "15")]
        pub avatar_guid: u64,
    }

    pub const BEYOND_HALL_CHANGE_BGM_REQ: u16 = 24786;
    pub const BEYOND_HALL_CHANGE_BGM_RSP: u16 = 26707;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallChangeBgmReq {
        #[prost(uint32, tag = "14")]
        pub bgm_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallChangeBgmRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub bgm_id: u32,
    }

    pub const BEYOND_HALL_CHANGE_TAGS_REQ: u16 = 852;
    pub const BEYOND_HALL_CHANGE_TAGS_RSP: u16 = 27644;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallChangeTagsReq {
        #[prost(uint32, repeated, tag = "6")]
        pub tag_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallChangeTagsRsp {
        #[prost(uint32, repeated, tag = "8")]
        pub tag_list: Vec<u32>,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const ICE_CREATURE_BUILD_REQ: u16 = 7875;
    pub const ICE_CREATURE_BUILD_RSP: u16 = 9970;
    pub const ICE_CREATURE_GADGET_INFO_UPDATE_NOTIFY: u16 = 23520;
    pub const ICE_CREATURE_GADGET_DISAPPEAR_NOTIFY: u16 = 4409;
    pub const ICE_CREATURE_ALL_GADGET_INFO_NOTIFY: u16 = 26851;
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureGadgetDetail {
        #[prost(bytes = "vec", optional, tag = "7")]
        pub build_detail: Option<Vec<u8>>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureGadgetInfo {
        #[prost(uint32, tag = "1")]
        pub creator_uid: u32,
        #[prost(message, optional, tag = "2")]
        pub pos: Option<super::SceneVector>,
        #[prost(uint32, tag = "3")]
        pub map_layer_id: u32,
        #[prost(string, tag = "4")]
        pub creator_nickname: String,
        #[prost(uint32, tag = "5")]
        pub gadget_id: u32,
        #[prost(uint32, tag = "6")]
        pub entity_id: u32,
        #[prost(uint32, tag = "7")]
        pub area_id: u32,
        #[prost(uint32, tag = "8")]
        pub creator_like_num: u32,
        #[prost(message, optional, tag = "9")]
        pub detail: Option<IceCreatureGadgetDetail>,
        #[prost(uint32, tag = "13")]
        pub like_num: u32,
        #[prost(fixed32, tag = "14")]
        pub create_time: u32,
        #[prost(uint64, tag = "15")]
        pub guid: u64,
        #[prost(bool, tag = "336")]
        pub ice_creature_flag: bool,
        #[prost(uint32, tag = "1260")]
        pub scene_id: u32,
        #[prost(bool, tag = "1747")]
        pub is_hidden: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureBuildReq {
        #[prost(uint32, tag = "1")]
        pub gadget_id: u32,
        #[prost(uint32, tag = "2")]
        pub map_layer_id: u32,
        #[prost(int32, tag = "5")]
        pub limit_type: i32,
        #[prost(bool, tag = "6")]
        pub ice_creature_flag: bool,
        #[prost(message, optional, tag = "9")]
        pub rot: Option<super::SceneVector>,
        #[prost(fixed64, repeated, tag = "10")]
        pub replace_guid_list: Vec<u64>,
        #[prost(bytes = "vec", optional, tag = "12")]
        pub build_detail: Option<Vec<u8>>,
        #[prost(message, optional, tag = "15")]
        pub pos: Option<super::SceneVector>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureBuildRsp {
        #[prost(message, optional, tag = "3")]
        pub ice_creature_gadget_info: Option<IceCreatureGadgetInfo>,
        #[prost(int32, tag = "6")]
        pub limit_type: i32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureGadgetInfoUpdateNotify {
        #[prost(message, repeated, tag = "8")]
        pub ice_creature_gadget_info_list: Vec<IceCreatureGadgetInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureGadgetDisappearNotify {
        #[prost(message, repeated, tag = "1")]
        pub ice_creature_gadget_info_list: Vec<IceCreatureGadgetInfo>,
        #[prost(int32, tag = "8")]
        pub reason: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureAllGadgetInfoNotify {
        #[prost(message, repeated, tag = "6")]
        pub ice_creature_gadget_info_list: Vec<IceCreatureGadgetInfo>,
        #[prost(uint32, tag = "9")]
        pub uid: u32,
    }

    pub const ICE_CREATURE_GADGET_REMOVE_REQ: u16 = 20482;
    pub const ICE_CREATURE_GADGET_REMOVE_RSP: u16 = 7600;
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureGadgetRemoveReq {
        #[prost(uint32, tag = "3")]
        pub scene_id: u32,
        #[prost(uint32, repeated, tag = "8")]
        pub entity_id_list: Vec<u32>,
        #[prost(bool, tag = "15")]
        pub creature_gadget_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureGadgetRemoveRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "6")]
        pub entity_id: u32,
    }

    pub const ICE_CREATURE_LIKE_REQ: u16 = 24411;
    pub const ICE_CREATURE_LIKE_RSP: u16 = 508;
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureLikeReq {
        #[prost(fixed64, tag = "7")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureLikeRsp {
        #[prost(uint32, tag = "2")]
        pub like_num: u32,
        #[prost(fixed64, tag = "8")]
        pub guid: u64,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const NEFER_SCAN_REQ: u16 = 9840;
    pub const NEFER_SCAN_RSP: u16 = 24122;
    #[derive(Clone, PartialEq, Message)]
    pub struct NeferScanReq {
        #[prost(uint32, tag = "1")]
        pub config_id: u32,
        #[prost(uint32, tag = "3")]
        pub quest_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct NeferScanRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
    }

    pub const MOON_REQ: u16 = 6122;
    #[derive(Clone, PartialEq, Message)]
    pub struct MoonReq {}

    pub const PLAYER_SET_LANGUAGE_REQ: u16 = 27819;
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerSetLanguageReq {
        #[prost(uint32, tag = "8")]
        pub language_type: u32,
    }

    pub const REGION_FLAG_REQ: u16 = 9631;
    #[derive(Clone, PartialEq, Message)]
    pub struct RegionFlagReq {
        #[prost(bool, tag = "5")]
        pub region_flag: bool,
    }

    pub const GADGET_REQ: u16 = 21037;
    pub const GADGET_RSP: u16 = 29238;
    #[derive(Clone, PartialEq, Message)]
    pub struct GadgetReq {
        #[prost(uint32, tag = "10")]
        pub entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GadgetRsp {
        #[prost(uint32, tag = "4")]
        pub entity_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const SCENE_ENTITIES_MOVES_REQ: u16 = 4141;
    pub const SCENE_ENTITIES_MOVES_RSP: u16 = 5526;
    #[derive(Clone, PartialEq, Message)]
    pub struct SceneEntitiesMovesReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct SceneEntitiesMovesRsp {}

    pub const HOME_REQ: u16 = 26467;
    pub const HOME_RSP: u16 = 5811;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    pub const HOME_RESOURCE_TAKE_HOME_COIN_REQ: u16 = 7359;
    pub const HOME_RESOURCE_TAKE_FETTER_EXP_RSP: u16 = 9816;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeResourceTakeHomeCoinReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeResourceTakeFetterExpRsp {
        #[prost(message, optional, tag = "1")]
        pub fetter_exp: Option<HomeResource>,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const AVATAR_BRIEF_REQ: u16 = 20574;
    pub const AVATAR_BRIEF_RSP: u16 = 21536;
    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarBriefReq {
        #[prost(uint32, tag = "14")]
        pub avatar_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarBriefRsp {
        #[prost(uint32, tag = "10")]
        pub avatar_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const AVATAR_ID_REQ: u16 = 4862;
    pub const AVATAR_ID_RSP: u16 = 26202;
    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarIdReq {
        #[prost(uint32, tag = "4")]
        pub avatar_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarIdRsp {
        #[prost(uint32, tag = "6")]
        pub avatar_id: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    pub const AVATAR_INFO_REQ: u16 = 23755;
    pub const AVATAR_INFO_RSP: u16 = 3731;
    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarInfoReq {
        #[prost(uint32, repeated, tag = "3")]
        pub avatar_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarInfoRsp {
        #[prost(uint32, tag = "1")]
        pub avatar_id: u32,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }

    pub const AVATAR_REQ: u16 = 29513;
    pub const AVATAR_RSP: u16 = 2562;
    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarReq {
        #[prost(uint32, tag = "8")]
        pub avatar_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "15")]
        pub avatar_id_list: Vec<u32>,
    }

    pub const BEYOND_CHANGE_HALL_AVATAR_REQ: u16 = 8126;
    pub const BEYOND_CHANGE_HALL_AVATAR_RSP: u16 = 23877;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondChangeHallAvatarReq {
        #[prost(uint64, tag = "14")]
        pub beyond_hall_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondChangeHallAvatarRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint64, tag = "5")]
        pub beyond_hall_guid: u64,
    }

    pub const BEYOND_COSTUME_SHARE_CODE_GEN_REQ: u16 = 25077;
    pub const BEYOND_COSTUME_SHARE_CODE_GEN_RSP: u16 = 5250;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCostumeShareCodeGenReq {
        #[prost(string, tag = "9")]
        pub beyond_costume_str: String,
        #[prost(bool, tag = "14")]
        pub beyond_costume_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCostumeShareCodeGenRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(string, tag = "4")]
        pub beyond_costume_str: String,
        #[prost(bool, tag = "12")]
        pub beyond_costume_flag: bool,
    }

    pub const BEYOND_COSTUME_SYNTHESIS_REQ: u16 = 21320;
    pub const BEYOND_COSTUME_SYNTHESIS_RSP: u16 = 1149;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCostumeSynthesisReq {
        #[prost(uint32, tag = "3")]
        pub beyond_config_id: u32,
        #[prost(uint32, tag = "11")]
        pub costume_synthesis_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCostumeSynthesisRsp {
        #[prost(uint32, tag = "8")]
        pub beyond_config_id: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "13")]
        pub costume_synthesis_id: u32,
    }

    pub const BEYOND_FASHION_LIKE_TOTAL_CNT_UPDATE_REQ: u16 = 24048;
    pub const BEYOND_FASHION_LIKE_TOTAL_CNT_UPDATE_RSP: u16 = 23972;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondFashionLikeTotalCntUpdateReq {
        #[prost(uint32, tag = "9")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondFashionLikeTotalCntUpdateRsp {
        #[prost(uint32, tag = "8")]
        pub target_uid: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(int64, tag = "15")]
        pub total_cnt_timestamp: i64,
    }

    pub const BYD_COSTUME_LOCAL_SET_INFO_I_UPDATE_REQ: u16 = 4147;
    pub const BYD_COSTUME_LOCAL_SET_INFO_I_UPDATE_RSP: u16 = 20803;
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCostumeLocalSetInfoIUpdateReq {
        #[prost(uint64, tag = "1")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "9")]
        pub byd_costume_id: u32,
        #[prost(uint32, tag = "11")]
        pub config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCostumeLocalSetInfoIUpdateRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "5")]
        pub config_id: u32,
        #[prost(uint64, tag = "8")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "13")]
        pub byd_costume_id: u32,
    }

    pub const BYD_COSTUME_MARK_INFO_UPDATE_REQ: u16 = 21422;
    pub const BYD_COSTUME_MARK_INFO_UPDATE_RSP: u16 = 29672;
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCostumeMarkInfoUpdateReq {
        #[prost(uint32, tag = "1")]
        pub byd_config_id: u32,
        #[prost(bool, tag = "9")]
        pub costume_mark_flag: bool,
        #[prost(uint32, tag = "11")]
        pub costume_id: u32,
        #[prost(uint32, tag = "14")]
        pub byd_entry_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCostumeMarkInfoUpdateRsp {
        #[prost(uint32, tag = "2")]
        pub byd_config_id: u32,
        #[prost(uint32, tag = "4")]
        pub costume_id: u32,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(bool, tag = "11")]
        pub costume_mark_flag: bool,
        #[prost(uint32, tag = "15")]
        pub byd_entry_id: u32,
    }

    pub const BYD_COSTUME_TRANSFER_EFFECT_INFO_UPDATE_REQ: u16 = 3042;
    pub const BYD_COSTUME_TRANSFER_EFFECT_INFO_UPDATE_RSP: u16 = 9878;
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCostumeTransferEffectInfoUpdateReq {
        #[prost(uint32, tag = "8")]
        pub transfer_effect_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCostumeTransferEffectInfoUpdateRsp {
        #[prost(uint32, tag = "14")]
        pub transfer_effect_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const BYD_COSTUME_UES_TRIAL_CARD_REQ: u16 = 6849;
    pub const BYD_COSTUME_UES_TRIAL_CARD_RSP: u16 = 27987;
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCostumeUesTrialCardReq {
        #[prost(uint32, tag = "6")]
        pub byd_costume_id: u32,
        #[prost(uint32, tag = "15")]
        pub group_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCostumeUesTrialCardRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub byd_costume_id: u32,
        #[prost(uint32, tag = "9")]
        pub group_id: u32,
    }

    pub const BYD_CREATE_AVATAR_ON_SERVER_CREATE_AVATAR_REQ: u16 = 8972;
    pub const BYD_CREATE_AVATAR_ON_SERVER_CREATE_AVATAR_RSP: u16 = 5926;
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCreateAvatarOnServerCreateAvatarReq {
        #[prost(uint32, tag = "7")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "14")]
        pub server_avatar_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCreateAvatarOnServerCreateAvatarRsp {
        #[prost(bool, tag = "7")]
        pub server_avatar_flag: bool,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub avatar_id: u32,
        #[prost(string, tag = "15")]
        pub avatar_name: String,
    }

    pub const COSTUME_AVATAR_GUID_REQ: u16 = 27599;
    pub const COSTUME_AVATAR_GUID_RSP: u16 = 3664;
    #[derive(Clone, PartialEq, Message)]
    pub struct CostumeAvatarGuidReq {
        #[prost(uint64, tag = "13")]
        pub avatar_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CostumeAvatarGuidRsp {
        #[prost(uint64, tag = "4")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "5")]
        pub avatar_guid_id: u32,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "10")]
        pub costume_id: u32,
    }

    pub const COSTUME_REQ: u16 = 22100;
    pub const COSTUME_RSP: u16 = 2831;
    #[derive(Clone, PartialEq, Message)]
    pub struct CostumeReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct CostumeRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint64, tag = "9")]
        pub costume_guid: u64,
    }

    pub const FASHION_WELFARE_SELECT_TARGET_REWARD_REQ: u16 = 38646;
    pub const FASHION_WELFARE_SELECT_TARGET_REWARD_RSP: u16 = 31456;
    #[derive(Clone, PartialEq, Message)]
    pub struct FashionWelfareSelectTargetRewardReq {
        #[prost(uint32, tag = "5")]
        pub target_reward: u32,
        #[prost(uint32, tag = "15")]
        pub activity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FashionWelfareSelectTargetRewardRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub target_reward: u32,
        #[prost(uint32, tag = "14")]
        pub activity_id: u32,
    }

    pub const FASHION_WELFARE_TAKE_DAILY_REWARD_REQ: u16 = 30105;
    pub const FASHION_WELFARE_TAKE_DAILY_REWARD_RSP: u16 = 31084;
    #[derive(Clone, PartialEq, Message)]
    pub struct FashionWelfareTakeDailyRewardReq {
        #[prost(uint32, tag = "6")]
        pub activity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FashionWelfareTakeDailyRewardRsp {
        #[prost(uint32, tag = "2")]
        pub activity_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const GET_RELIQUARY_SET_SCHEME_REQ: u16 = 26599;
    pub const GET_RELIQUARY_SET_SCHEME_RSP: u16 = 20972;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquarySetSchemeReq {
        #[prost(uint32, repeated, tag = "15")]
        pub reliquary_set_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetReliquarySetSchemeRsp {
        #[prost(message, repeated, tag = "5")]
        pub set_scheme_list: Vec<ReliquarySetSchemeData>,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    pub const THEME_PARK_SIM_AVATAR_QUEST_ACCEPT_REQ: u16 = 8080;
    pub const THEME_PARK_SIM_AVATAR_QUEST_ACCEPT_RSP: u16 = 3966;
    #[derive(Clone, PartialEq, Message)]
    pub struct ThemeParkSimAvatarQuestAcceptReq {
        #[prost(uint32, tag = "8")]
        pub quest_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ThemeParkSimAvatarQuestAcceptRsp {
        #[prost(uint32, tag = "8")]
        pub quest_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const BEYOND_ARCHIVE_PUBLISH_REQ: u16 = 1128;
    pub const BEYOND_ARCHIVE_PUBLISH_RSP: u16 = 8377;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondArchivePublishReq {
        #[prost(uint32, tag = "3")]
        pub timestamp: u32,
        #[prost(uint64, tag = "5")]
        pub guid: u64,
        #[prost(bool, tag = "11")]
        pub archive_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondArchivePublishRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "4")]
        pub timestamp: u32,
        #[prost(uint64, tag = "8")]
        pub guid: u64,
        #[prost(bool, tag = "11")]
        pub archive_flag: bool,
    }

    pub const BEYOND_ARCHIVE_UPLOAD_FINISH_REQ: u16 = 28896;
    pub const BEYOND_ARCHIVE_UPLOAD_FINISH_RSP: u16 = 8284;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondArchiveUploadFinishReq {
        #[prost(bool, tag = "2")]
        pub beyond_flag: bool,
        #[prost(bool, tag = "5")]
        pub flag: bool,
        #[prost(bool, tag = "6")]
        pub beyond_state_flag: bool,
        #[prost(string, tag = "7")]
        pub beyond_name: String,
        #[prost(uint32, tag = "11")]
        pub timestamp: u32,
        #[prost(uint64, tag = "13")]
        pub guid: u64,
        #[prost(uint32, tag = "14")]
        pub beyond_config_id: u32,
        #[prost(string, tag = "15")]
        pub name: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondArchiveUploadFinishRsp {
        #[prost(uint32, tag = "7")]
        pub beyond_config_id: u32,
        #[prost(uint64, tag = "11")]
        pub guid: u64,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const BEYOND_ARCHIVE_UPLOAD_REQ: u16 = 4561;
    pub const BEYOND_ARCHIVE_UPLOAD_RSP: u16 = 6566;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondArchiveUploadReq {
        #[prost(uint64, tag = "1")]
        pub guid: u64,
        #[prost(uint32, tag = "2")]
        pub level: u32,
        #[prost(string, tag = "5")]
        pub beyond_str: String,
        #[prost(uint32, tag = "6")]
        pub beyond_entry_id: u32,
        #[prost(uint32, tag = "9")]
        pub beyond_config_id: u32,
        #[prost(uint32, tag = "14")]
        pub beyond_group_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondArchiveUploadRsp {
        #[prost(uint64, tag = "3")]
        pub guid: u64,
        #[prost(string, tag = "5")]
        pub beyond_name: String,
        #[prost(uint32, tag = "8")]
        pub timestamp: u32,
        #[prost(string, tag = "12")]
        pub str1: String,
        #[prost(uint32, tag = "13")]
        pub beyond_config_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
        #[prost(string, tag = "15")]
        pub beyond_title: String,
    }

    pub const BEYOND_SHOP_GIFT_SEND_REQ: u16 = 24311;
    pub const BEYOND_SHOP_GIFT_SEND_RSP: u16 = 28992;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondShopGiftSendReq {
        #[prost(uint32, tag = "1")]
        pub shop_type: u32,
        #[prost(uint32, tag = "11")]
        pub hcoin: u32,
        #[prost(uint32, tag = "13")]
        pub mcoin_cost: u32,
        #[prost(uint32, tag = "14")]
        pub buy_count: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondShopGiftSendRsp {
        #[prost(uint32, tag = "1")]
        pub buy_count: u32,
        #[prost(uint32, tag = "2")]
        pub template_id: u32,
        #[prost(uint32, tag = "3")]
        pub shop_gift_id: u32,
        #[prost(uint32, tag = "6")]
        pub beyond_id: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub shop_type: u32,
        #[prost(string, tag = "14")]
        pub name: String,
    }

    pub const BEYOND_SHOP_SELL_FINISHED_REQ: u16 = 4661;
    pub const BEYOND_SHOP_SELL_FINISHED_RSP: u16 = 2448;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondShopSellFinishedReq {
        #[prost(uint32, tag = "9")]
        pub beyond_config_id: u32,
        #[prost(uint32, tag = "14")]
        pub beyond_shop_id: u32,
        #[prost(int32, tag = "15")]
        pub shop_num: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondShopSellFinishedRsp {
        #[prost(uint32, tag = "2")]
        pub beyond_config_id: u32,
        #[prost(int32, tag = "10")]
        pub shop_num: i32,
        #[prost(uint32, tag = "13")]
        pub beyond_shop_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const BEYOND_SHOP_SELL_REQ: u16 = 3058;
    pub const BEYOND_SHOP_SELL_RSP: u16 = 26681;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondShopSellReq {
        #[prost(uint32, tag = "7")]
        pub beyond_shop_id: u32,
        #[prost(uint32, tag = "11")]
        pub beyond_config_id: u32,
        #[prost(int32, tag = "14")]
        pub shop_num: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondShopSellRsp {
        #[prost(int32, tag = "1")]
        pub shop_num: i32,
        #[prost(uint32, tag = "12")]
        pub beyond_shop_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const COOP_REQ: u16 = 25030;
    pub const COOP_RSP: u16 = 21978;
    #[derive(Clone, PartialEq, Message)]
    pub struct CoopReq {
        #[prost(uint32, tag = "7")]
        pub chapter_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CoopRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub chapter_id: u32,
        #[prost(uint32, tag = "10")]
        pub schedule_id: u32,
    }

    pub const PARENT_QUEST_ID_REQ: u16 = 27883;
    pub const PARENT_QUEST_ID_RSP: u16 = 20645;
    #[derive(Clone, PartialEq, Message)]
    pub struct ParentQuestIdReq {
        #[prost(uint32, tag = "2")]
        pub parent_quest_id: u32,
        #[prost(uint32, tag = "3")]
        pub talk_id: u32,
        #[prost(float, tag = "10")]
        pub quest_id_val: f32,
        #[prost(string, tag = "11")]
        pub quest_id_str: String,
        #[prost(uint32, tag = "12")]
        pub scene_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ParentQuestIdRsp {
        #[prost(uint32, tag = "4")]
        pub parent_quest_id: u32,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub quest_id: u32,
    }

    pub const POST_SET_BEYOND_WISH_ITEM_REQ: u16 = 4177;
    pub const POST_SET_BEYOND_WISH_ITEM_RSP: u16 = 2792;
    #[derive(Clone, PartialEq, Message)]
    pub struct PostSetBeyondWishItemReq {
        #[prost(uint32, tag = "6")]
        pub change_type: u32,
        #[prost(uint32, repeated, tag = "8")]
        pub post_entry_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "15")]
        pub post_config_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PostSetBeyondWishItemRsp {
        #[prost(uint32, tag = "4")]
        pub change_type: u32,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const QUEST_BRIEF_REQ: u16 = 22982;
    pub const QUEST_BRIEF_RSP: u16 = 27515;
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestBriefReq {
        #[prost(uint32, tag = "13")]
        pub config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestBriefRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const QUEST_REQ: u16 = 27306;
    pub const QUEST_RSP: u16 = 2936;
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestReq {
        #[prost(uint32, tag = "9")]
        pub quest_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
    }

    pub const REPUTATION_ACTIVITY_ID_REQ: u16 = 25627;
    pub const REPUTATION_ACTIVITY_ID_RSP: u16 = 25721;
    #[derive(Clone, PartialEq, Message)]
    pub struct ReputationActivityIdReq {
        #[prost(uint32, tag = "9")]
        pub activity_id: u32,
        #[prost(uint32, tag = "15")]
        pub level: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ReputationActivityIdRsp {
        #[prost(uint32, tag = "5")]
        pub activity_id: u32,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub city_id: u32,
        #[prost(uint32, tag = "15")]
        pub reputation_config_id: u32,
    }

    pub const VINTAGE_MARKET_DELIVER_ITEM_REQ: u16 = 6341;
    pub const VINTAGE_MARKET_DELIVER_ITEM_RSP: u16 = 7484;
    #[derive(Clone, PartialEq, Message)]
    pub struct VintageMarketDeliverItemReq {
        #[prost(uint32, tag = "11")]
        pub trader_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct VintageMarketDeliverItemRsp {
        #[prost(uint32, tag = "2")]
        pub trader_id: u32,
        #[prost(int32, tag = "3")]
        pub retcode: i32,
    }

    pub const BEYOND_CHAT_REQ: u16 = 5461;
    pub const BEYOND_CHAT_RSP: u16 = 24474;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondChatReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondChatRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub chat_id: u32,
        #[prost(uint64, tag = "13")]
        pub entity_guid: u64,
    }

    pub const CHALLENGE_FRIEND_REQ: u16 = 21775;
    pub const CHALLENGE_FRIEND_RSP: u16 = 22689;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChallengeFriendReq {
        #[prost(uint32, tag = "14")]
        pub uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ChallengeFriendRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
        #[prost(bool, tag = "14")]
        pub is_on: bool,
    }

    pub const CHAT_CHANNEL_INVITE_REQ: u16 = 2645;
    pub const CHAT_CHANNEL_INVITE_RSP: u16 = 5564;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChatChannelInviteReq {
        #[prost(uint32, tag = "1")]
        pub entry_id: u32,
        #[prost(string, tag = "4")]
        pub name: String,
        #[prost(uint64, tag = "5")]
        pub dungeon_guid: u64,
        #[prost(int32, tag = "6")]
        pub chat_channel: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ChatChannelInviteRsp {
        #[prost(uint64, tag = "1")]
        pub dungeon_guid: u64,
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(int32, tag = "4")]
        pub chat_channel: i32,
        #[prost(string, tag = "11")]
        pub name: String,
        #[prost(uint32, tag = "14")]
        pub entry_id: u32,
    }

    pub const CHAT_PLAYER_REQ: u16 = 7006;
    pub const CHAT_PLAYER_RSP: u16 = 29886;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChatPlayerReq {
        #[prost(uint32, tag = "10")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ChatPlayerRsp {
        #[prost(uint32, tag = "9")]
        pub target_uid: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    pub const CHAT_REQ: u16 = 4190;
    pub const CHAT_RSP: u16 = 24898;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChatReq {
        #[prost(uint32, tag = "2")]
        pub chat_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ChatRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "9")]
        pub target_uid: u32,
    }

    pub const FRIEND_JOIN_RSP: u16 = 4902;
    #[derive(Clone, PartialEq, Message)]
    pub struct FriendJoinReq {
        #[prost(uint32, tag = "7")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FriendJoinRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const FRIEND_RANK_UPDATE_REQ: u16 = 38378;
    pub const FRIEND_RANK_UPDATE_RSP: u16 = 35355;
    #[derive(Clone, PartialEq, Message)]
    pub struct FriendRankUpdateReq {
        #[prost(uint32, repeated, tag = "3")]
        pub friend_rank_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FriendRankUpdateRsp {
        #[prost(uint32, repeated, tag = "5")]
        pub friend_rank_id_list: Vec<u32>,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    pub const FRIEND_REQ: u16 = 24093;
    pub const FRIEND_RSP: u16 = 24004;
    #[derive(Clone, PartialEq, Message)]
    pub struct FriendReq {
        #[prost(string, repeated, tag = "12")]
        pub friend_str_list: Vec<String>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FriendRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    pub const GAMBLING_CHESS_GET_SOCIAL_BRIEF_REQ: u16 = 10;
    pub const GAMBLING_CHESS_GET_SOCIAL_BRIEF_RSP: u16 = 4449;
    #[derive(Clone, PartialEq, Message)]
    pub struct GamblingChessGetSocialBriefReq {
        #[prost(uint32, tag = "2")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "13")]
        pub play_type: u32,
        #[prost(uint32, repeated, tag = "14")]
        pub config_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GamblingChessGetSocialBriefRsp {
        #[prost(uint32, tag = "4")]
        pub play_type: u32,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "9")]
        pub config_id_list: Vec<u32>,
        #[prost(uint32, tag = "11")]
        pub schedule_id: u32,
    }

    pub const REFRESH_BEYOND_RECOMMEND_FRIEND_REQ: u16 = 22374;
    pub const REFRESH_BEYOND_RECOMMEND_FRIEND_RSP: u16 = 7307;
    #[derive(Clone, PartialEq, Message)]
    pub struct RefreshBeyondRecommendFriendReq {
        #[prost(uint32, repeated, tag = "12")]
        pub tag_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RefreshBeyondRecommendFriendRsp {
        #[prost(uint32, repeated, tag = "6")]
        pub tag_list: Vec<u32>,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    pub const BEYOND_LEVEL_DATA_SAVE_REFRESH_REQ: u16 = 8718;
    pub const BEYOND_LEVEL_DATA_SAVE_REFRESH_RSP: u16 = 25390;

    #[derive(Clone, PartialEq, prost::Message)]
    pub struct BeyondLevelDataSaveRefreshReq {
        #[prost(bool, tag = "1")]
        pub editor: bool,
        #[prost(uint32, tag = "2")]
        pub entry_id: u32,
        #[prost(uint32, tag = "6")]
        pub use_time: u32,
        #[prost(uint32, tag = "7")]
        pub reason: u32,
        #[prost(uint64, tag = "9")]
        pub guid: u64,
        #[prost(uint32, tag = "12")]
        pub timestamp: u32,
    }

    #[derive(Clone, PartialEq, prost::Message)]
    pub struct BeyondLevelDataSaveRefreshRsp {
        #[prost(uint64, tag = "3")]
        pub guid: u64,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    pub const BEYOND_SAVE_REQ: u16 = 23027;
    pub const BEYOND_ENTERING_SYNC_RSP: u16 = 27675;

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondEnteringSyncRsp {
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const BEYOND_DUNGEON_DOWNLOAD_EDIT_REQ: u16 = 28571;
    pub const BEYOND_DUNGEON_DOWNLOAD_EDIT_RSP: u16 = 24037;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondDungeonDownloadEditReq {
        #[prost(bool, tag = "14")]
        pub dungeon_download_flag: bool,
        #[prost(uint64, tag = "15")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondDungeonDownloadEditRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(string, tag = "5")]
        pub url: String,
        #[prost(uint32, tag = "8")]
        pub timestamp: u32,
        #[prost(uint64, tag = "9")]
        pub guid: u64,
        #[prost(uint32, tag = "14")]
        pub beyond_config_id: u32,
    }

    pub const BEYOND_DUNGEON_DOWNLOAD_REQ: u16 = 3747;
    pub const BEYOND_DUNGEON_DOWNLOAD_RSP: u16 = 26495;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondDungeonDownloadReq {
        #[prost(uint64, tag = "5")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondDungeonDownloadRsp {
        #[prost(string, tag = "1")]
        pub beyond_name: String,
        #[prost(uint32, tag = "3")]
        pub timestamp: u32,
        #[prost(string, tag = "4")]
        pub name: String,
        #[prost(string, tag = "5")]
        pub beyond_str: String,
        #[prost(uint32, tag = "6")]
        pub entry_id: u32,
        #[prost(string, tag = "7")]
        pub title: String,
        #[prost(uint32, tag = "8")]
        pub beyond_config_id: u32,
        #[prost(uint64, tag = "10")]
        pub guid: u64,
        #[prost(string, tag = "13")]
        pub url: String,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const CHALLENGE_BRIEF_REQ: u16 = 28007;
    pub const CHALLENGE_BRIEF_RSP: u16 = 1078;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChallengeBriefReq {
        #[prost(uint32, tag = "15")]
        pub config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ChallengeBriefRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    pub const CHALLENGE_REQ: u16 = 20755;
    pub const CHALLENGE_RSP: u16 = 22649;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChallengeReq {
        #[prost(uint32, tag = "9")]
        pub difficulty: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ChallengeRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
    }

    pub const COOPERATE_CHALLENGE_V2_CHANGE_DIFFICULTY_REQ: u16 = 29675;
    pub const COOPERATE_CHALLENGE_V2_CHANGE_DIFFICULTY_RSP: u16 = 7781;
    #[derive(Clone, PartialEq, Message)]
    pub struct CooperateChallengeV2ChangeDifficultyReq {
        #[prost(uint32, tag = "3")]
        pub difficulty_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CooperateChallengeV2ChangeDifficultyRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "5")]
        pub difficulty_id: u32,
    }

    pub const COOPERATE_CHALLENGE_V2_IS_READY_REQ: u16 = 25860;
    pub const COOPERATE_CHALLENGE_V2_IS_READY_RSP: u16 = 28606;
    #[derive(Clone, PartialEq, Message)]
    pub struct CooperateChallengeV2IsReadyReq {
        #[prost(uint32, tag = "6")]
        pub config_id: u32,
        #[prost(bool, tag = "11")]
        pub is_ready: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CooperateChallengeV2IsReadyRsp {
        #[prost(uint32, tag = "4")]
        pub config_id: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(bool, tag = "12")]
        pub is_ready: bool,
    }

    pub const COOPERATE_CHALLENGE_V2_REQ: u16 = 1296;
    pub const COOPERATE_CHALLENGE_V2_RSP: u16 = 27234;
    #[derive(Clone, PartialEq, Message)]
    pub struct CooperateChallengeV2Req {
        #[prost(bool, tag = "1")]
        pub is_ready: bool,
        #[prost(uint32, tag = "10")]
        pub avatar_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CooperateChallengeV2Rsp {
        #[prost(bool, tag = "4")]
        pub is_ready: bool,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub avatar_id: u32,
    }

    pub const DUNGEON_BRIEF_REQ: u16 = 24154;
    pub const DUNGEON_BRIEF_RSP: u16 = 398;
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonBriefReq {
        #[prost(uint32, tag = "3")]
        pub group_id: u32,
        #[prost(uint32, tag = "10")]
        pub dungeon_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonBriefRsp {
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    pub const DUNGEON_GROUP_ID_REQ: u16 = 16;
    pub const DUNGEON_GROUP_ID_RSP: u16 = 23653;
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonGroupIdReq {
        #[prost(uint32, tag = "4")]
        pub config_id: u32,
        #[prost(uint32, tag = "7")]
        pub group_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonGroupIdRsp {
        #[prost(uint32, tag = "5")]
        pub entry_id: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub group_id: u32,
        #[prost(uint32, tag = "13")]
        pub config_id: u32,
        #[prost(uint32, tag = "14")]
        pub type_id: u32,
    }

    pub const DUNGEON_GUID_REQ: u16 = 9803;
    pub const DUNGEON_GUID_RSP: u16 = 20989;
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonGuidReq {
        #[prost(uint64, tag = "3")]
        pub dungeon_guid: u64,
        #[prost(bool, tag = "13")]
        pub is_add: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonGuidRsp {
        #[prost(uint64, tag = "5")]
        pub dungeon_guid: u64,
        #[prost(bool, tag = "9")]
        pub is_add: bool,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const DUNGEON_ID_REQ: u16 = 4721;
    pub const DUNGEON_ID_RSP: u16 = 2438;
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonIdReq {
        #[prost(uint32, tag = "1")]
        pub dungeon_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonIdRsp {
        #[prost(uint32, tag = "7")]
        pub dungeon_id: u32,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const DUNGEON_REQ: u16 = 27707;
    pub const DUNGEON_RSP: u16 = 8399;
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonReq {
        #[prost(uint32, repeated, tag = "1")]
        pub dungeon_id_list: Vec<u32>,
        #[prost(uint64, tag = "13")]
        pub dungeon_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const EFFIGY_CHALLENGE_V5_REQ: u16 = 3873;
    pub const EFFIGY_CHALLENGE_V5_RSP: u16 = 24025;
    #[derive(Clone, PartialEq, Message)]
    pub struct EffigyChallengeV5Req {
        #[prost(bool, tag = "6")]
        pub challenge_v5_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct EffigyChallengeV5Rsp {
        #[prost(bool, tag = "1")]
        pub challenge_v5_flag: bool,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    pub const GALLERY_BRIEF_REQ: u16 = 7896;
    pub const GALLERY_BRIEF_RSP: u16 = 8682;
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryBriefReq {
        #[prost(uint32, tag = "6")]
        pub gallery_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryBriefRsp {
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const GALLERY_ID_REQ: u16 = 20688;
    pub const GALLERY_ID_RSP: u16 = 9934;
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryIdReq {
        #[prost(uint32, tag = "11")]
        pub gallery_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryIdRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "4")]
        pub gallery_id: u32,
    }

    pub const GALLERY_REQ: u16 = 2014;
    pub const GALLERY_RSP: u16 = 9791;
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryReq {
        #[prost(uint32, tag = "3")]
        pub gallery_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const MICHIAE_MATSURI_START_BOSS_CHALLENGE_REQ: u16 = 29363;
    pub const MICHIAE_MATSURI_START_BOSS_CHALLENGE_RSP: u16 = 24230;
    #[derive(Clone, PartialEq, Message)]
    pub struct MichiaeMatsuriStartBossChallengeReq {
        #[prost(uint32, tag = "3")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "10")]
        pub michiae_matsuri_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MichiaeMatsuriStartBossChallengeRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "10")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "12")]
        pub michiae_matsuri_id: u32,
    }

    pub const ROLE_COMBAT_BRIEF_REQ: u16 = 1869;
    pub const ROLE_COMBAT_BRIEF_RSP: u16 = 2575;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatBriefReq {
        #[prost(uint32, repeated, tag = "10")]
        pub role_config_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "14")]
        pub role_combat_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatBriefRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const ROLE_COMBAT_CHANGE_REQ: u16 = 4025;
    pub const ROLE_COMBAT_CHANGE_RSP: u16 = 27427;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatChangeReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatChangeRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    pub const ROLE_COMBAT_DATA_REQ: u16 = 26132;
    pub const ROLE_COMBAT_DATA_RSP: u16 = 22017;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatDataReq {
        #[prost(uint32, tag = "11")]
        pub role_combat_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatDataRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const ROLE_COMBAT_ENTER_REQ: u16 = 1702;
    pub const ROLE_COMBAT_REVIEW_REQ: u16 = 20447;
    pub const ROLE_COMBAT_ENTER_RSP: u16 = 3751;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatEnterReq {
        #[prost(bool, tag = "4")]
        pub is_reconfigure_party: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatEnterRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const ROLE_COMBAT_INFO_REQ: u16 = 24623;
    pub const ROLE_COMBAT_INFO_RSP: u16 = 8996;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatInfoReq {
        #[prost(uint32, repeated, tag = "4")]
        pub role_combat_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatInfoRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
    }

    pub const ROLE_COMBAT_RECORD_REQ: u16 = 9115;
    pub const ROLE_COMBAT_RECORD_RSP: u16 = 5320;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatRecordReq {
        #[prost(uint32, repeated, tag = "6")]
        pub role_config_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "10")]
        pub role_combat_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatRecordRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    pub const ROLE_COMBAT_REQ: u16 = 29688;
    pub const ROLE_COMBAT_RSP: u16 = 20996;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    pub const ROLE_COMBAT_TEAM_SELECT_REQ: u16 = 27288;
    pub const ROLE_COMBAT_TEAM_SELECT_RSP: u16 = 1524;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatTeamSelectReq {
        #[prost(uint32, tag = "3")]
        pub difficulty_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatTeamSelectRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const TOWER_DEFENSE_ENTER_DUNGEON_REQ: u16 = 22249;
    pub const TOWER_DEFENSE_ENTER_DUNGEON_RSP: u16 = 1195;
    #[derive(Clone, PartialEq, Message)]
    pub struct TowerDefenseEnterDungeonReq {
        #[prost(bool, tag = "1")]
        pub is_restart: bool,
        #[prost(uint32, tag = "3")]
        pub level_id: u32,
        #[prost(uint32, repeated, tag = "11")]
        pub skill_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TowerDefenseEnterDungeonRsp {
        #[prost(uint32, tag = "2")]
        pub level_id: u32,
        #[prost(bool, tag = "5")]
        pub is_restart: bool,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "11")]
        pub skill_id_list: Vec<u32>,
    }

    pub const TOWER_DEFENSE_OPERATION_REQ: u16 = 20913;
    pub const TOWER_DEFENSE_OPERATION_RSP: u16 = 28441;
    #[derive(Clone, PartialEq, Message)]
    pub struct TowerDefenseOperationReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct TowerDefenseOperationRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
    }

    pub const GCG_BRIEF_REQ: u16 = 25274;
    pub const GCG_BRIEF_RSP: u16 = 21297;
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGBriefReq {
        #[prost(uint32, tag = "9")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGBriefRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    pub const GCG_REQ: u16 = 4400;
    pub const GCG_RSP: u16 = 9591;
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGRsp {
        #[prost(uint32, tag = "10")]
        pub target_uid: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const GCG_TARGET_UID_REQ: u16 = 22949;
    pub const GCG_TARGET_UID_RSP: u16 = 24794;
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGTargetUidReq {
        #[prost(uint32, tag = "10")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GCGTargetUidRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub target_uid: u32,
    }

    pub const ACTIVITY_GET_RECV_GIFT_LIST_REQ: u16 = 26063;
    pub const ACTIVITY_GET_RECV_GIFT_LIST_RSP: u16 = 25800;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityGetRecvGiftListReq {
        #[prost(uint32, tag = "10")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityGetRecvGiftListRsp {
        #[prost(uint32, tag = "6")]
        pub schedule_id: u32,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    pub const ACTIVITY_REQ: u16 = 2918;
    pub const ACTIVITY_RSP: u16 = 34940;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityReq {
        #[prost(uint32, tag = "3")]
        pub activity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityRsp {
        #[prost(uint32, tag = "2")]
        pub activity_id: u32,
        #[prost(bool, tag = "5")]
        pub activity_flag: bool,
        #[prost(uint64, tag = "6")]
        pub level_guid: u64,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const ACTIVITY_SET_GIFT_WISH_REQ: u16 = 5788;
    pub const ACTIVITY_SET_GIFT_WISH_RSP: u16 = 20838;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivitySetGiftWishReq {
        #[prost(uint32, tag = "2")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivitySetGiftWishRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "2")]
        pub schedule_id: u32,
    }

    pub const ACTIVITY_STORY_REQ: u16 = 26997;
    pub const ACTIVITY_STORY_RSP: u16 = 4915;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityStoryReq {
        #[prost(int32, tag = "1")]
        pub play_type: i32,
        #[prost(uint32, tag = "14")]
        pub activity_story_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityStoryRsp {
        #[prost(int32, tag = "3")]
        pub play_type: i32,
        #[prost(uint32, tag = "5")]
        pub activity_story_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const ACTIVITY_TAKE_WATCHER_REWARD_BATCH_REQ: u16 = 24253;
    pub const ACTIVITY_TAKE_WATCHER_REWARD_BATCH_RSP: u16 = 22598;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityTakeWatcherRewardBatchReq {
        #[prost(uint32, repeated, tag = "2")]
        pub parent_quest_list: Vec<u32>,
        #[prost(uint32, tag = "5")]
        pub activity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityTakeWatcherRewardBatchRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "6")]
        pub watcher_id_list: Vec<u32>,
        #[prost(uint32, tag = "10")]
        pub city_id: u32,
    }

    pub const ACTOR_CHANGE_REQ: u16 = 20472;
    pub const ACTOR_CHANGE_RSP: u16 = 23781;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActorChangeReq {
        #[prost(uint32, tag = "7")]
        pub npc_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActorChangeRsp {
        #[prost(uint32, tag = "9")]
        pub actor_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const AGREE_REQ: u16 = 20214;
    pub const AGREE_RSP: u16 = 6425;
    #[derive(Clone, PartialEq, Message)]
    pub struct AgreeReq {
        #[prost(uint32, tag = "2")]
        pub draft_id: u32,
        #[prost(bool, tag = "13")]
        pub is_agree: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AgreeRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub config_id: u32,
        #[prost(bool, tag = "13")]
        pub is_agree: bool,
    }

    pub const AQUARIUM_DETECT_FISH_REQ: u16 = 28761;
    pub const AQUARIUM_DETECT_FISH_RSP: u16 = 26245;
    #[derive(Clone, PartialEq, Message)]
    pub struct AquariumDetectFishReq {
        #[prost(uint32, tag = "6")]
        pub item_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AquariumDetectFishRsp {
        #[prost(uint32, tag = "1")]
        pub item_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const AQUARIUM_SELL_REQ: u16 = 1092;
    pub const AQUARIUM_SELL_RSP: u16 = 24986;
    #[derive(Clone, PartialEq, Message)]
    pub struct AquariumSellReq {
        #[prost(bool, tag = "2")]
        pub is_add: bool,
        #[prost(uint32, tag = "9")]
        pub item_id: u32,
        #[prost(uint32, tag = "15")]
        pub pos_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AquariumSellRsp {
        #[prost(uint32, tag = "5")]
        pub pos_id: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const CAGE_REQ: u16 = 28077;
    pub const CAGE_RSP: u16 = 3113;
    #[derive(Clone, PartialEq, Message)]
    pub struct CageReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct CageRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
    }

    pub const CHANGING_READY_REQ: u16 = 22924;
    pub const CHANGING_READY_RSP: u16 = 25508;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChangingReadyReq {
        #[prost(int32, tag = "5")]
        pub changing_ready_type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ChangingReadyRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(int32, tag = "12")]
        pub changing_ready_type: i32,
    }

    pub const CHAR_MASTER_REQ: u16 = 21998;
    pub const CHAR_MASTER_RSP: u16 = 22623;
    #[derive(Clone, PartialEq, Message)]
    pub struct CharMasterReq {
        #[prost(uint32, tag = "3")]
        pub level_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CharMasterRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const CHESS_DRAW_REQ: u16 = 26165;
    pub const CHESS_DRAW_RSP: u16 = 7082;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChessDrawReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct ChessDrawRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    pub const CLIENT_SCRIPT_EVENT_REQ: u16 = 29301;
    pub const CLIENT_SCRIPT_EVENT_RSP: u16 = 4987;
    #[derive(Clone, PartialEq, Message)]
    pub struct ClientScriptEventReq {
        #[prost(int32, tag = "1")]
        pub param2: i32,
        #[prost(uint32, tag = "3")]
        pub group_id: u32,
        #[prost(uint32, tag = "4")]
        pub token: u32,
        #[prost(int32, tag = "5")]
        pub param4: i32,
        #[prost(uint32, tag = "6")]
        pub target_entity_id: u32,
        #[prost(string, tag = "7")]
        pub source_name: String,
        #[prost(int32, tag = "8")]
        pub param1: i32,
        #[prost(uint32, tag = "11")]
        pub source_entity_id: u32,
        #[prost(uint32, tag = "12")]
        pub event_type: u32,
        #[prost(string, tag = "13")]
        pub script_event_str: String,
        #[prost(int32, tag = "15")]
        pub param3: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ClientScriptEventRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "13")]
        pub token: u32,
    }

    pub const EDITOR_ROOM_REQ: u16 = 1061;
    pub const EDITOR_ROOM_RSP: u16 = 29613;
    #[derive(Clone, PartialEq, Message)]
    pub struct EditorRoomReq {
        #[prost(uint32, tag = "7")]
        pub room_id: u32,
        #[prost(uint32, tag = "11")]
        pub editor_room_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct EditorRoomRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    pub const ENTITY_ID_REQ: u16 = 29903;
    pub const ENTITY_ID_RSP: u16 = 3105;
    #[derive(Clone, PartialEq, Message)]
    pub struct EntityIdReq {
        #[prost(uint32, tag = "8")]
        pub entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct EntityIdRsp {
        #[prost(uint32, tag = "5")]
        pub entity_id: u32,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const ENTITY_REQ: u16 = 25239;
    pub const ENTITY_RSP: u16 = 22680;
    #[derive(Clone, PartialEq, Message)]
    pub struct EntityReq {
        #[prost(uint32, tag = "2")]
        pub entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct EntityRsp {
        #[prost(uint32, tag = "1")]
        pub entity_id: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub anim_hash: u32,
    }

    pub const EXTERNAL_RESOURCE_REQ: u16 = 399;
    pub const EXTERNAL_RESOURCE_RSP: u16 = 1916;
    #[derive(Clone, PartialEq, Message)]
    pub struct ExternalResourceReq {
        #[prost(uint32, tag = "2")]
        pub external_resource_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ExternalResourceRsp {
        #[prost(uint32, tag = "11")]
        pub external_resource_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const GAMBLING_CHESS_SETTLE_SCORE_REQ: u16 = 22212;
    pub const GAMBLING_CHESS_SETTLE_SCORE_RSP: u16 = 8778;
    #[derive(Clone, PartialEq, Message)]
    pub struct GamblingChessSettleScoreReq {
        #[prost(uint32, tag = "12")]
        pub stage_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GamblingChessSettleScoreRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub total_score: u32,
        #[prost(uint32, tag = "9")]
        pub stage_id: u32,
    }

    pub const GAMBLING_CHESS_SUPPORT_RATE_UPDATE_REQ: u16 = 2122;
    pub const GAMBLING_CHESS_SUPPORT_RATE_UPDATE_RSP: u16 = 3173;
    #[derive(Clone, PartialEq, Message)]
    pub struct GamblingChessSupportRateUpdateReq {
        #[prost(uint32, tag = "5")]
        pub stage_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GamblingChessSupportRateUpdateRsp {
        #[prost(uint32, tag = "2")]
        pub stage_id: u32,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    pub const GAME_REQ: u16 = 420;
    pub const GAME_RSP: u16 = 21897;
    #[derive(Clone, PartialEq, Message)]
    pub struct GameReq {
        #[prost(bool, tag = "3")]
        pub flag: bool,
        #[prost(uint32, tag = "10")]
        pub game_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const GCG_ABC_PICK_REQ: u16 = 20793;
    pub const GCG_ABC_PICK_RSP: u16 = 8353;
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgAbcPickReq {
        #[prost(uint32, repeated, tag = "3")]
        pub gcg_config_id_list: Vec<u32>,
        #[prost(bool, tag = "12")]
        pub flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgAbcPickRsp {
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const GCG_ARENA_START_REQ: u16 = 27157;
    pub const GCG_ARENA_START_RSP: u16 = 7515;
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgArenaStartReq {
        #[prost(uint32, tag = "11")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgArenaStartRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const HALL_REQ: u16 = 6917;
    pub const HALL_RSP: u16 = 4715;
    #[derive(Clone, PartialEq, Message)]
    pub struct HallReq {
        #[prost(uint32, tag = "3")]
        pub hall_id: u32,
        #[prost(uint64, tag = "4")]
        pub hall_guid: u64,
        #[prost(uint64, tag = "10")]
        pub entity_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HallRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }

    pub const HIDE_AND_SEEK_V4_PLAYER_CHOSEN_MAP_UPDATE_REQ: u16 = 4994;
    pub const HIDE_AND_SEEK_V4_PLAYER_CHOSEN_MAP_UPDATE_RSP: u16 = 6307;
    #[derive(Clone, PartialEq, Message)]
    pub struct HideAndSeekV4PlayerChosenMapUpdateReq {
        #[prost(uint32, repeated, tag = "12")]
        pub uid_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HideAndSeekV4PlayerChosenMapUpdateRsp {
        #[prost(uint32, repeated, tag = "7")]
        pub uid_list: Vec<u32>,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const HIDE_AND_SEEK_V4_SELECT_SKILL_REQ: u16 = 2843;
    pub const HIDE_AND_SEEK_V4_SELECT_SKILL_RSP: u16 = 23341;
    #[derive(Clone, PartialEq, Message)]
    pub struct HideAndSeekV4SelectSkillReq {
        #[prost(uint32, repeated, tag = "11")]
        pub skill_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HideAndSeekV4SelectSkillRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "3")]
        pub skill_list: Vec<u32>,
    }

    pub const ICE_CREATURE_REQ: u16 = 29001;
    pub const ICE_CREATURE_RSP: u16 = 872;
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const IDX_REQ: u16 = 1039;
    pub const IDX_RSP: u16 = 7334;
    #[derive(Clone, PartialEq, Message)]
    pub struct IdxReq {
        #[prost(uint32, tag = "2")]
        pub option_idx: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IdxRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "13")]
        pub option_idx: u32,
    }

    pub const INSIDE_PREPARE_READY_MENTION_REQ: u16 = 27778;
    pub const INSIDE_PREPARE_READY_MENTION_RSP: u16 = 20285;
    #[derive(Clone, PartialEq, Message)]
    pub struct InsidePrepareReadyMentionReq {
        #[prost(uint32, tag = "10")]
        pub inside_prepare_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct InsidePrepareReadyMentionRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, tag = "13")]
        pub inside_prepare_id: u32,
    }

    pub const INSIDE_PREPARE_REQ: u16 = 28778;
    pub const INSIDE_PREPARE_RSP: u16 = 20533;
    #[derive(Clone, PartialEq, Message)]
    pub struct InsidePrepareReq {
        #[prost(uint32, tag = "3")]
        pub inside_prepare_id: u32,
        #[prost(uint32, tag = "8")]
        pub inside_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct InsidePrepareRsp {
        #[prost(uint32, tag = "11")]
        pub inside_prepare_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const UNLOCK_COOP_CHAPTER_REQ: u16 = 29853;
    pub const UNLOCK_COOP_CHAPTER_RSP: u16 = 3431;
    #[derive(Clone, PartialEq, Message)]
    pub struct UnlockCoopChapterReq {
        #[prost(uint32, tag = "5")]
        pub chapter_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UnlockCoopChapterRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub chapter_id: u32,
    }

    pub const PLAYER_GUEST_CONFIRM_MATCH_REQ: u16 = 20183;
    pub const PLAYER_GUEST_CONFIRM_MATCH_RSP: u16 = 4009;
    #[derive(Clone, PartialEq, Message)]
    pub struct MatchEntry {
        #[prost(string, tag = "6")]
        pub name: String,
        #[prost(uint32, tag = "7")]
        pub rename_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerGuestConfirmMatchReq {
        #[prost(bool, tag = "1")]
        pub is_open: bool,
        #[prost(message, optional, tag = "2")]
        pub match_type: Option<MatchEntry>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerGuestConfirmMatchRsp {
        #[prost(uint32, tag = "6")]
        pub match_id: u32,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(bool, tag = "8")]
        pub is_agreed: bool,
        #[prost(int32, tag = "15")]
        pub match_type: i32,
    }

    pub const HIT_CLIENT_TRIVIAL_NOTIFY: u16 = 25551;
    #[derive(Clone, PartialEq, Message)]
    pub struct HitClientTrivialNotify {
        #[prost(uint32, tag = "1")]
        pub owner_entity_id: u32,
        #[prost(message, optional, tag = "9")]
        pub position: Option<super::basic_features::Vector>,
    }

    pub const LINK_EXPLANATION_AVATAR_ID_LIST_REQ: u16 = 20038;
    #[derive(Clone, PartialEq, Message)]
    pub struct LinkExplanationAvatarIdListReq {
        #[prost(uint32, repeated, tag = "10")]
        pub avatar_id_list: Vec<u32>,
    }

    pub const MONSTER_CHESS_V2_ARTIFACT_SELECT_REQ: u16 = 7377;
    pub const MONSTER_CHESS_V2_ARTIFACT_SELECT_RSP: u16 = 9822;
    #[derive(Clone, PartialEq, Message)]
    pub struct MonsterChessV2ArtifactSelectReq {
        #[prost(uint32, tag = "4")]
        pub artifact_id: u32,
        #[prost(uint32, tag = "5")]
        pub card_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MonsterChessV2ArtifactSelectRsp {
        #[prost(uint32, tag = "5")]
        pub artifact_id: u32,
        #[prost(uint32, tag = "9")]
        pub card_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const MONSTER_CHESS_V2_CARD_SELECT_REQ: u16 = 28745;
    pub const MONSTER_CHESS_V2_CARD_SELECT_RSP: u16 = 6807;
    #[derive(Clone, PartialEq, Message)]
    pub struct MonsterChessV2CardSelectReq {
        #[prost(uint32, tag = "7")]
        pub card_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MonsterChessV2CardSelectRsp {
        #[prost(uint32, tag = "11")]
        pub card_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const MONSTER_CHESS_V2_FLAG_SELECT_REQ: u16 = 512;
    pub const MONSTER_CHESS_V2_FLAG_SELECT_RSP: u16 = 27045;
    #[derive(Clone, PartialEq, Message)]
    pub struct MonsterChessV2FlagSelectReq {
        #[prost(uint32, tag = "12")]
        pub flag_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MonsterChessV2FlagSelectRsp {
        #[prost(uint32, tag = "7")]
        pub flag_id: u32,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    pub const MONSTER_CHESS_V2_FLAG_UPGRADE_REQ: u16 = 889;
    pub const MONSTER_CHESS_V2_FLAG_UPGRADE_RSP: u16 = 23475;
    #[derive(Clone, PartialEq, Message)]
    pub struct MonsterChessV2FlagUpgradeReq {
        #[prost(uint32, tag = "10")]
        pub flag_guid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MonsterChessV2FlagUpgradeRsp {
        #[prost(uint32, tag = "1")]
        pub flag_guid: u32,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const MONSTER_SNAP_SETTLE_REQ: u16 = 6478;
    #[derive(Clone, PartialEq, Message)]
    pub struct MonsterSnapSettleReq {
        #[prost(uint32, tag = "1")]
        pub grid_index: u32,
        #[prost(uint32, tag = "14")]
        pub config_id: u32,
    }

    pub const ODETTE_CHOOSE_SCHEDULE_RESULT_REQ: u16 = 7088;
    pub const ODETTE_CHOOSE_SCHEDULE_RESULT_RSP: u16 = 6900;
    #[derive(Clone, PartialEq, Message)]
    pub struct OdetteChooseScheduleResultReq {
        #[prost(uint32, tag = "10")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct OdetteChooseScheduleResultRsp {
        #[prost(uint32, tag = "6")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "9")]
        pub odette_id: u32,
        #[prost(uint32, tag = "11")]
        pub event_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const ODETTE_RESET_PLAYTHROUGH_RESULT_REQ: u16 = 826;
    pub const ODETTE_RESET_PLAYTHROUGH_RESULT_RSP: u16 = 657;
    #[derive(Clone, PartialEq, Message)]
    pub struct OdetteResetPlaythroughResultReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct OdetteResetPlaythroughResultRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const ODETTE_SUBMIT_EVENT_RESULT_REQ: u16 = 5296;
    pub const ODETTE_SUBMIT_EVENT_RESULT_RSP: u16 = 4612;
    #[derive(Clone, PartialEq, Message)]
    pub struct OdetteSubmitEventResultReq {
        #[prost(uint32, tag = "13")]
        pub odette_id: u32,
        #[prost(uint32, tag = "15")]
        pub event_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct OdetteSubmitEventResultRsp {
        #[prost(uint32, tag = "2")]
        pub odette_event_id: u32,
        #[prost(uint32, tag = "10")]
        pub odette_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const LAN_V6_CARD_SET_FAVORITE_REQ: u16 = 27033;
    pub const LAN_V6_CARD_SET_FAVORITE_RSP: u16 = 144;
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV6CardSetFavoriteReq {
        #[prost(bool, tag = "11")]
        pub is_favorite: bool,
        #[prost(fixed64, tag = "13")]
        pub card_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV6CardSetFavoriteRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(bool, tag = "7")]
        pub is_favorite: bool,
        #[prost(fixed64, tag = "12")]
        pub card_guid: u64,
    }

    pub const LAN_V6_CARD_DELETE_REQ: u16 = 20898;
    pub const LAN_V6_CARD_DELETE_RSP: u16 = 27095;
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV6CardDeleteReq {
        #[prost(fixed64, repeated, tag = "9")]
        pub card_guid_list: Vec<u64>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV6CardDeleteRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(fixed64, repeated, tag = "10")]
        pub card_guid_list: Vec<u64>,
    }

    pub const LAN_V6_DANMAKU_TECH_UPGRADE_REQ: u16 = 26199;
    pub const LAN_V6_DANMAKU_TECH_UPGRADE_RSP: u16 = 3519;
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV6DanmakuTechUpgradeReq {
        #[prost(uint32, tag = "14")]
        pub id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV6DanmakuTechUpgradeRsp {
        #[prost(uint32, tag = "1")]
        pub id: u32,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const LAN_V6_DANMAKU_TECH_GROUP_UPGRADE_REQ: u16 = 20026;
    pub const LAN_V6_DANMAKU_TECH_GROUP_UPGRADE_RSP: u16 = 25429;
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV6DanmakuTechGroupUpgradeReq {
        #[prost(uint32, tag = "12")]
        pub v6_danmaku_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV6DanmakuTechGroupUpgradeRsp {
        #[prost(uint32, tag = "8")]
        pub v6_danmaku_id: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const LAN_V6_TAKE_LANTERN_GIFT_REQ: u16 = 5680;
    pub const LAN_V6_TAKE_LANTERN_GIFT_RSP: u16 = 4802;
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV6TakeLanternGiftReq {
        #[prost(fixed64, tag = "13")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV6TakeLanternGiftRsp {
        #[prost(fixed64, tag = "8")]
        pub guid: u64,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const TEYVAT_DISPATCH_FINISH_TASK_REQ: u16 = 6702;
    pub const TEYVAT_DISPATCH_FINISH_TASK_RSP: u16 = 9638;
    #[derive(Clone, PartialEq, Message)]
    pub struct TeyvatDispatchFinishTaskReq {
        #[prost(uint32, tag = "2")]
        pub level_id: u32,
        #[prost(uint32, repeated, tag = "3")]
        pub member_list: Vec<u32>,
        #[prost(uint32, tag = "5")]
        pub aquarium_diving_task_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TeyvatDispatchFinishTaskRsp {
        #[prost(uint32, tag = "1")]
        pub level_id: u32,
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "4")]
        pub dispatch_task_id_list: Vec<u32>,
        #[prost(uint32, tag = "8")]
        pub aquarium_diving_task_id: u32,
    }

    pub const THEME_PARK_SIM_FIRE_EMPLOYEE_REQ: u16 = 6434;
    pub const THEME_PARK_SIM_FIRE_EMPLOYEE_RSP: u16 = 23722;
    #[derive(Clone, PartialEq, Message)]
    pub struct ThemeParkSimFireEmployeeReq {
        #[prost(uint32, repeated, tag = "2")]
        pub unlocked_theme_park_sim_employee_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ThemeParkSimFireEmployeeRsp {
        #[prost(uint32, repeated, tag = "1")]
        pub unlocked_theme_park_sim_employee_id_list: Vec<u32>,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    pub const ROGUE_BALL_RESET_LEVEL_REQ: u16 = 23957;
    pub const ROGUE_BALL_RESET_LEVEL_RSP: u16 = 24652;
    #[derive(Clone, PartialEq, Message)]
    pub struct RogueBallResetLevelReq {
        #[prost(uint32, tag = "15")]
        pub level_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RogueBallResetLevelRsp {
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const TAKE_REUNION_VIDEO_REWARD_REQ: u16 = 7796;
    pub const TAKE_REUNION_VIDEO_REWARD_RSP: u16 = 23428;
    #[derive(Clone, PartialEq, Message)]
    pub struct TakeReunionVideoRewardReq {
        #[prost(uint32, tag = "15")]
        pub city_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TakeReunionVideoRewardRsp {
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    pub const TPS_ACCESSORY_UNLOCKED_REQ: u16 = 21251;
    pub const TPS_ACCESSORY_UNLOCKED_RSP: u16 = 4453;
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsAccessoryUnlockedReq {
        #[prost(uint64, tag = "5")]
        pub accessory_guid: u64,
        #[prost(uint32, tag = "15")]
        pub accessory_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsAccessoryUnlockedRsp {
        #[prost(uint32, tag = "2")]
        pub accessory_id: u32,
        #[prost(uint64, tag = "6")]
        pub avatar_guid: u64,
        #[prost(uint64, tag = "10")]
        pub accessory_guid: u64,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const STORE_UGC_REQ: u16 = 47;
    pub const STORE_UGC_RSP: u16 = 20794;
    #[derive(Clone, PartialEq, Message)]
    pub struct StoreUgcReq {
        #[prost(uint64, tag = "7")]
        pub ugc_guid: u64,
        #[prost(bool, tag = "8")]
        pub is_open: bool,
        #[prost(int32, tag = "9")]
        pub ugc_type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct StoreUgcRsp {
        #[prost(bool, tag = "2")]
        pub is_open: bool,
        #[prost(uint64, tag = "6")]
        pub ugc_guid: u64,
        #[prost(int32, tag = "10")]
        pub ugc_type: i32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }
    pub const GET_UGC_RECORD_BRIEF_INFO_REQ: u16 = 23746;
    pub const GET_UGC_RECORD_BRIEF_INFO_RSP: u16 = 755;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetUgcRecordBriefInfoReq {
        #[prost(bool, tag = "2")]
        pub is_open: bool,
        #[prost(int32, tag = "10")]
        pub ugc_type: i32,
        #[prost(uint32, tag = "14")]
        pub level_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetUgcRecordBriefInfoRsp {
        #[prost(int32, tag = "3")]
        pub ugc_type: i32,
        #[prost(message, optional, tag = "4")]
        pub music_info: Option<MusicInfoConfig>,
        #[prost(uint32, tag = "5")]
        pub level_id: u32,
        #[prost(bool, tag = "11")]
        pub is_open: bool,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct MusicInfoConfig {
        #[prost(bool, tag = "9")]
        pub is_allow_import: bool,
    }

    pub const BEYOND_CREATE_HALL_REQ: u16 = 8029;
    pub const BEYOND_CREATE_HALL_RSP: u16 = 3638;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCreateHallReq {
        #[prost(uint32, repeated, tag = "4")]
        pub hall_tag_id_list: Vec<u32>,
        #[prost(int32, tag = "5")]
        pub auth_mode: i32,
        #[prost(uint32, tag = "7")]
        pub version: u32,
        #[prost(string, tag = "8")]
        pub hall_desc: String,
        #[prost(uint64, tag = "10")]
        pub beyond_hall_guid: u64,
        #[prost(uint32, tag = "15")]
        pub beyond_hall_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCreateHallRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint64, tag = "9")]
        pub created_hall_guid: u64,
        #[prost(bool, tag = "15")]
        pub beyond_hall_flag: bool,
    }
    pub const BEYOND_HALL_CHANGE_AUTH_MODE_REQ: u16 = 25123;
    pub const BEYOND_HALL_CHANGE_AUTH_MODE_RSP: u16 = 9665;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallChangeAuthModeReq {
        #[prost(int32, tag = "6")]
        pub auth_mode: i32,
        #[prost(uint64, tag = "10")]
        pub hall_passcode: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallChangeAuthModeRsp {
        #[prost(uint64, tag = "1")]
        pub hall_passcode: u64,
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(int32, tag = "10")]
        pub auth_mode: i32,
    }

    pub const BEYOND_MCOIN_EXCHANGE_FREE_MCOIN_REQ: u16 = 28242;
    pub const BEYOND_MCOIN_EXCHANGE_FREE_MCOIN_RSP: u16 = 25673;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondMcoinExchangeFreeMcoinReq {
        #[prost(uint32, tag = "1")]
        pub id: u32,
        #[prost(uint32, tag = "2")]
        pub config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondMcoinExchangeFreeMcoinRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub id: u32,
    }
    pub const BEYOND_GACHA_GIFT_BLESS_TEXT_CHECK_RESULT_REQ: u16 = 8383;
    pub const BEYOND_GACHA_GIFT_BLESS_TEXT_CHECK_RESULT_RSP: u16 = 1129;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGachaGiftBlessTextCheckResultReq {
        #[prost(string, tag = "4")]
        pub name: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGachaGiftBlessTextCheckResultRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(string, tag = "14")]
        pub name: String,
    }

    pub const NAV_LINK_CREATE_REQ: u16 = 2393;
    #[derive(Clone, PartialEq, Message)]
    pub struct NavLinkCreateReq {}

    pub const MARK_BATCH_DELETE_REQ: u16 = 26632;
    pub const MARK_BATCH_DELETE_RSP: u16 = 5299;
    #[derive(Clone, PartialEq, Message)]
    pub struct MarkBatchDeleteReq {
        #[prost(message, repeated, tag = "15")]
        pub mark_list: Vec<super::basic_features::MapMarkPoint>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MarkBatchDeleteRsp {
        #[prost(message, repeated, tag = "2")]
        pub mark_list: Vec<super::basic_features::MapMarkPoint>,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    pub const INVESTIGATION_MONSTER_REQ: u16 = 25152;
    pub const INVESTIGATION_MONSTER_RSP: u16 = 396;
    #[derive(Clone, PartialEq, Message)]
    pub struct InvestigationMonsterReq {
        #[prost(uint32, tag = "5")]
        pub investigation_monster_id: u32,
        #[prost(string, tag = "7")]
        pub client_params: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct InvestigationMonsterRsp {
        #[prost(bool, tag = "4")]
        pub monster_flag: bool,
        #[prost(uint32, tag = "10")]
        pub investigation_monster_id: u32,
        #[prost(string, tag = "14")]
        pub client_params: String,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const LEGEND_REQ: u16 = 27999;
    pub const LEGEND_RSP: u16 = 29493;
    #[derive(Clone, PartialEq, Message)]
    pub struct LegendReq {
        #[prost(uint32, repeated, tag = "2")]
        pub legend_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "6")]
        pub local_legend_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LegendRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    pub const SNEZHNAYA_TRAIN_REQ: u16 = 801;
    pub const SNEZHNAYA_TRAIN_RSP: u16 = 20388;
    #[derive(Clone, PartialEq, Message)]
    pub struct SnezhnayaTrainReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct SnezhnayaTrainRsp {
        #[prost(uint32, tag = "2")]
        pub snezhnaya_train_ban_tips_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const ADD_MUTELIST_REQ: u16 = 26819;
    pub const ADD_MUTELIST_RSP: u16 = 25171;
    #[derive(Clone, PartialEq, Message)]
    pub struct AddMutelistReq {
        #[prost(uint32, tag = "8")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AddMutelistRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const CHAT_TARGET_UID_REQ: u16 = 6614;
    pub const CHAT_TARGET_UID_RSP: u16 = 25503;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChatTargetUidReq {
        #[prost(uint64, tag = "4")]
        pub entity_guid: u64,
        #[prost(uint32, tag = "5")]
        pub target_uid: u32,
        #[prost(uint32, tag = "14")]
        pub chat_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ChatTargetUidRsp {
        #[prost(uint32, tag = "2")]
        pub chat_id: u32,
        #[prost(uint64, tag = "4")]
        pub entity_guid: u64,
        #[prost(uint32, tag = "6")]
        pub target_uid: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ChatInfo {
        #[prost(bool, tag = "3")]
        pub is_read: bool,
        #[prost(uint32, tag = "4")]
        pub platform_type: u32,
        #[prost(uint32, tag = "6")]
        pub time: u32,
        #[prost(uint32, tag = "7")]
        pub to_uid: u32,
        #[prost(uint32, tag = "8")]
        pub uid: u32,
        #[prost(uint64, tag = "9")]
        pub entity_guid: u64,
        #[prost(uint32, tag = "12")]
        pub chat_id: u32,
        #[prost(string, tag = "664")]
        pub text: String,
        #[prost(uint32, tag = "1863")]
        pub icon: u32,
    }
    pub const PULL_PRIVATE_CHAT_REQ: u16 = 25206;
    pub const PULL_PRIVATE_CHAT_RSP: u16 = 28278;
    #[derive(Clone, PartialEq, Message)]
    pub struct PullPrivateChatReq {
        #[prost(uint32, tag = "5")]
        pub from_sequence: u32,
        #[prost(uint32, tag = "6")]
        pub pull_num: u32,
        #[prost(uint32, tag = "12")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PullPrivateChatRsp {
        #[prost(message, repeated, tag = "10")]
        pub chat_info: Vec<ChatInfo>,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }
    pub const STRANGER_CHAT_REQ: u16 = 26666;
    pub const STRANGER_CHAT_RSP: u16 = 27209;
    #[derive(Clone, PartialEq, Message)]
    pub struct StrangerChatReq {
        #[prost(uint32, tag = "1")]
        pub icon: u32,
        #[prost(uint32, tag = "4")]
        pub target_uid: u32,
        #[prost(string, tag = "11")]
        pub text: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct StrangerChatRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "3")]
        pub chat_forbidden_endtime: u32,
        #[prost(message, optional, tag = "4")]
        pub chat_info: Option<ChatInfo>,
        #[prost(uint32, tag = "14")]
        pub target_uid: u32,
    }

    pub const TAROT_EXCHANGE_REQ: u16 = 24054;
    pub const TAROT_EXCHANGE_RSP: u16 = 6248;
    #[derive(Clone, PartialEq, Message)]
    pub struct TarotExchangeReq {
        #[prost(uint32, tag = "13")]
        pub bgm_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TarotExchangeRsp {
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const WORKER_NOTEBOOK_REQ: u16 = 7776;
    pub const WORKER_NOTEBOOK_RSP: u16 = 23323;
    #[derive(Clone, PartialEq, Message)]
    pub struct WorkerNotebookReq {
        #[prost(uint32, tag = "9")]
        pub value: u32,
        #[prost(uint32, tag = "11")]
        pub worker_notebook_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WorkerNotebookRsp {
        #[prost(uint32, tag = "5")]
        pub value: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub worker_notebook_id: u32,
    }

    pub const NATLAN_DRILL_REQ: u16 = 7143;
    pub const NATLAN_DRILL_RSP: u16 = 8116;
    #[derive(Clone, PartialEq, Message)]
    pub struct NatlanDrillReq {
        #[prost(uint32, tag = "5")]
        pub point_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct NatlanDrillRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "13")]
        pub difficulty: u32,
        #[prost(uint32, tag = "14")]
        pub level_id: u32,
    }

    pub const REUNION_BRIEF_REQ: u16 = 20286;
    pub const REUNION_BRIEF_RSP: u16 = 28844;
    #[derive(Clone, PartialEq, Message)]
    pub struct ReunionBriefReq {
        #[prost(uint32, repeated, tag = "6")]
        pub reunion_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ReunionBriefRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }
    pub const REUNION_REQ: u16 = 21943;
    pub const REUNION_RSP: u16 = 24541;
    #[derive(Clone, PartialEq, Message)]
    pub struct ReunionReq {
        #[prost(uint32, repeated, tag = "6")]
        pub reward_day_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ReunionRsp {
        #[prost(uint32, repeated, tag = "6")]
        pub reunion_id_list: Vec<u32>,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const BIRD_PINBALL_REQ: u16 = 28211;
    pub const BIRD_PINBALL_RSP: u16 = 201;
    #[derive(Clone, PartialEq, Message)]
    pub struct BirdPinballReq {
        #[prost(uint32, tag = "1")]
        pub reason: u32,
        #[prost(uint32, tag = "3")]
        pub bird_entry_id: u32,
        #[prost(uint32, tag = "5")]
        pub bird_config_id: u32,
        #[prost(uint32, tag = "6")]
        pub max_combo: u32,
        #[prost(uint32, tag = "7")]
        pub score: u32,
        #[prost(bool, tag = "8")]
        pub is_succ: bool,
        #[prost(uint32, tag = "12")]
        pub cost_time: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BirdPinballRsp {
        #[prost(uint32, tag = "4")]
        pub score: u32,
        #[prost(bool, tag = "6")]
        pub is_succ: bool,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(bool, tag = "14")]
        pub is_new_record: bool,
    }

    pub const SHOOTING_REQ: u16 = 479;
    pub const SHOOTING_RSP: u16 = 1404;
    #[derive(Clone, PartialEq, Message)]
    pub struct ShootingReq {
        #[prost(message, repeated, tag = "10")]
        pub uint32_pair_list: Vec<super::basic_features::Uint32Pair>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ShootingRsp {
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const TREASURE_REQ: u16 = 24163;
    pub const TREASURE_RSP: u16 = 2583;
    #[derive(Clone, PartialEq, Message)]
    pub struct TreasureReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct TreasureRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }
    pub const LEY_EQUIP_REQ: u16 = 980;
    pub const LEY_EQUIP_RSP: u16 = 29834;
    #[derive(Clone, PartialEq, Message)]
    pub struct LeyEquipReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct LeyEquipRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }

    pub const TRAINING_GUIDE_CUSTOM_NETWORK_ACTION_REQ: u16 = 9552;
    pub const TRAINING_GUIDE_CUSTOM_NETWORK_ACTION_RSP: u16 = 4456;
    #[derive(Clone, PartialEq, Message)]
    pub struct TrainingGuideCustomNetworkActionReq {
        #[prost(uint32, tag = "2")]
        pub avatar_id: u32,
        #[prost(message, repeated, tag = "3")]
        pub get_gameplay_recommendation_req_list: Vec<GetGameplayRecommendationReq>,
        #[prost(uint32, tag = "7")]
        pub reason: u32,
        #[prost(uint32, tag = "13")]
        pub training_id: u32,
        #[prost(bool, tag = "14")]
        pub training_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TrainingGuideCustomNetworkActionRsp {
        #[prost(message, repeated, tag = "2")]
        pub get_gameplay_recommendation_rsp_list: Vec<GetGameplayRecommendationRsp>,
        #[prost(uint32, tag = "3")]
        pub training_id: u32,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, tag = "5")]
        pub reason: u32,
        #[prost(uint32, tag = "6")]
        pub avatar_id: u32,
        #[prost(bool, tag = "13")]
        pub training_flag: bool,
    }

    pub const CREATOR_SUBSCRIBE_REQ: u16 = 2967;
    pub const CREATOR_SUBSCRIBE_RSP: u16 = 27970;
    #[derive(Clone, PartialEq, Message)]
    pub struct CreatorSubscribeReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct CreatorSubscribeRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }
    pub const DETAILS_TEAM_CREATE_REQ: u16 = 29260;
    pub const DETAILS_TEAM_CREATE_RSP: u16 = 28493;
    #[derive(Clone, PartialEq, Message)]
    pub struct DetailsTeamCreateReq {
        #[prost(bool, tag = "3")]
        pub flag: bool,
        #[prost(uint32, tag = "5")]
        pub config_id: u32,
        #[prost(bool, tag = "13")]
        pub is_agree: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DetailsTeamCreateRsp {
        #[prost(uint32, tag = "3")]
        pub group_id: u32,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(string, tag = "8")]
        pub title: String,
        #[prost(uint32, tag = "11")]
        pub config_id: u32,
        #[prost(string, tag = "12")]
        pub key: String,
        #[prost(string, tag = "14")]
        pub url: String,
        #[prost(uint32, tag = "15")]
        pub entry_id: u32,
    }

    pub const TPS_RESTART_REQ: u16 = 35924;
    pub const TPS_RESTART_RSP: u16 = 35791;
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsRestartReq {
        #[prost(uint32, tag = "2")]
        pub level_id: u32,
        #[prost(uint32, repeated, tag = "4")]
        pub tps_mercenaries_debuff_id_list: Vec<u32>,
        #[prost(uint64, repeated, tag = "12")]
        pub tps_guid_list: Vec<u64>,
        #[prost(bool, tag = "15")]
        pub is_restart: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsRestartRsp {
        #[prost(bool, tag = "1")]
        pub is_restart: bool,
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "8")]
        pub tps_mercenaries_debuff_id_list: Vec<u32>,
        #[prost(uint32, tag = "13")]
        pub level_id: u32,
        #[prost(uint64, repeated, tag = "14")]
        pub tps_guid_list: Vec<u64>,
    }
    pub const TPS_REWARD_CONFIG_ID_REQ: u16 = 33033;
    pub const TPS_REWARD_CONFIG_ID_RSP: u16 = 35003;
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsRewardConfigIdReq {
        #[prost(uint32, tag = "3")]
        pub reward_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsRewardConfigIdRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub reward_config_id: u32,
    }

    pub const MV_MV2_PVP_DEFENSE_SET_REQ: u16 = 21266;
    pub const MV_MV2_PVP_DEFENSE_SET_RSP: u16 = 27219;
    #[derive(Clone, PartialEq, Message)]
    pub struct MvMv2PvpDefenseSetReq {
        #[prost(uint32, tag = "5")]
        pub use_time: u32,
        #[prost(uint32, tag = "12")]
        pub region_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MvMv2PvpDefenseSetRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const TPS_GLASSES_NOTIFY: u16 = 25940;
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsGlassesInfo {
        #[prost(uint32, tag = "1")]
        pub glasses_id: u32,
        #[prost(uint32, tag = "5")]
        pub progress: u32,
        #[prost(fixed32, tag = "7")]
        pub timestamp: u32,
        #[prost(uint32, repeated, tag = "13")]
        pub glasses_id_list: Vec<u32>,
        #[prost(uint32, tag = "14")]
        pub tps_glasses_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsGlassesEntry {
        #[prost(message, repeated, tag = "6")]
        pub tps_glasses_info_list: Vec<TpsGlassesInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsGlassesNotify {
        #[prost(message, optional, tag = "6")]
        pub tps_glasses_entry: Option<TpsGlassesEntry>,
    }

    pub const ICE_CREATURE_ALL_INFO_UPDATE_NOTIFY: u16 = 9495;
    pub const ICE_CREATURE_GADGET_UNLOCK_NOTIFY: u16 = 7320;
    pub const RET_ICE_CREATURE_SCENE_NOT_LEGAL: i32 = 14901;
    pub const RET_ICE_CREATURE_AREA_BUILD_LIMIT_EXCEEDED: i32 = 14905;
    pub const RET_ICE_CREATURE_GADGET_NOT_UNLOCKED: i32 = 14907;
    pub const RET_ICE_CREATURE_MATERIAL_NOT_ENOUGH: i32 = 14919;
    pub const RET_SNEZHNAYA_ENERGY_NOT_ENOUGH: i32 = 14920;
    pub const RET_ICE_CREATURE_REPLACE_MISMATCH: i32 = 14921;
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureTypeGadget {
        #[prost(int32, tag = "3")]
        pub auto_replace: i32,
        #[prost(uint32, tag = "9")]
        pub r#type: u32,
        #[prost(uint32, tag = "13")]
        pub gadget_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureSceneIdEntry {
        #[prost(uint32, repeated, tag = "6")]
        pub scene_id_list: Vec<u32>,
        #[prost(uint32, tag = "14")]
        pub scene_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureAllInfoUpdateNotify {
        #[prost(message, repeated, tag = "2")]
        pub type_gadget_list: Vec<IceCreatureTypeGadget>,
        #[prost(message, repeated, tag = "3")]
        pub scene_id_entry_list: Vec<IceCreatureSceneIdEntry>,
        #[prost(uint32, repeated, tag = "4")]
        pub creature_gadget_id_list: Vec<u32>,
        #[prost(bool, tag = "5")]
        pub flag: bool,
        #[prost(uint32, repeated, tag = "11")]
        pub ice_creature_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "13")]
        pub unread_id_list: Vec<u32>,
        #[prost(bool, tag = "179")]
        pub is_ice_creature_all_info: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureGadgetUnlockNotify {
        #[prost(uint32, repeated, tag = "14")]
        pub creature_gadget_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "15")]
        pub ice_creature_id_list: Vec<u32>,
    }

    pub const TPS_EQUIP_CHANGE_NOTIFY: u16 = 8165;
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsEquipChangeNotify {
        #[prost(uint64, tag = "10")]
        pub avatar_guid: u64,
        #[prost(message, repeated, tag = "11")]
        pub tps_weapon_list: Vec<super::SceneWeaponProbe>,
    }

    pub const TPS_AMMUNITION_CHANGE_NOTIFY: u16 = 6532;
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsAmmunitionChangeNotifyEntry {
        #[prost(uint32, tag = "5")]
        pub ammunition_config_id: u32,
        #[prost(int32, tag = "15")]
        pub change_count: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsAmmunitionChangeNotify {
        #[prost(message, repeated, tag = "5")]
        pub ammunition_list: Vec<TpsAmmunitionChangeNotifyEntry>,
    }

    pub const TPS_REGIONAL_PLAY_SUPPLY_INFO_NOTIFY: u16 = 21168;
    #[derive(Clone, PartialEq, Message)]
    pub struct RegionalSupplyEntry {
        #[prost(uint32, tag = "8")]
        pub ammunition_config_id: u32,
        #[prost(uint32, tag = "13")]
        pub regional_supply_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsRegionalPlaySupplyInfoNotify {
        #[prost(message, repeated, tag = "6")]
        pub regional_supply_entry_list: Vec<RegionalSupplyEntry>,
    }

    pub const TPS_MERCENARIES_INFO_UPDATE_NOTIFY: u16 = 31404;
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsMercenariesInfo {
        #[prost(uint32, repeated, tag = "2")]
        pub tps_mercenaries_level_id_list: Vec<u32>,
        #[prost(message, repeated, tag = "4")]
        pub level_list: Vec<TpsMercenariesLevelInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsMercenariesLevelInfo {
        #[prost(uint32, tag = "9")]
        pub level_id: u32,
        #[prost(bool, tag = "1")]
        pub is_open: bool,
        #[prost(bool, tag = "5")]
        pub is_finished: bool,
    }
    impl TpsMercenariesInfo {
        pub fn open_levels(ids: Vec<u32>) -> Self {
            let level_list = ids
                .iter()
                .map(|&level_id| TpsMercenariesLevelInfo {
                    level_id,
                    is_open: true,
                    is_finished: true,
                })
                .collect();
            Self {
                tps_mercenaries_level_id_list: ids,
                level_list,
            }
        }
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsMercenariesInfoUpdateNotify {
        #[prost(message, optional, tag = "7")]
        pub tps_mercenaries_info: Option<TpsMercenariesInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TpsDungeonContext {
        #[prost(message, optional, tag = "1")]
        pub detail: Option<TpsDungeonDetail>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TpsDungeonDetail {
        #[prost(uint32, tag = "1")]
        pub level_id: u32,
        #[prost(uint32, tag = "2")]
        pub dungeon_id: u32,
        #[prost(uint32, repeated, tag = "3")]
        pub debuffs: Vec<u32>,
    }

    pub const SNEZHNAYA_TRAIN_STATE_NOTIFY: u16 = 6615;
    pub const SNEZHNAYA_TRAIN_NOTIFY: u16 = 26237;
    pub const SNEZHNAYA_TRAIN_CALL_REQ: u16 = 28403;
    #[derive(Clone, PartialEq, Message)]
    pub struct SnezhnayaTrainStateNotify {
        #[prost(uint32, repeated, tag = "1")]
        pub reached_station_list: Vec<u32>,
        #[prost(uint32, tag = "3")]
        pub curve_id: u32,
        #[prost(uint32, repeated, tag = "4")]
        pub station_list: Vec<u32>,
        #[prost(int32, tag = "6")]
        pub state: i32,
        #[prost(uint32, tag = "7")]
        pub source_id: u32,
        #[prost(uint32, tag = "10")]
        pub dest_station_id: u32,
        #[prost(uint32, tag = "11")]
        pub segment: u32,
        #[prost(message, optional, tag = "12")]
        pub pos: Option<super::SceneVector>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SnezhnayaTrainNotify {
        #[prost(uint32, tag = "9")]
        pub config_id: u32,
        #[prost(uint32, tag = "14")]
        pub snezhnaya_train_ban_tips_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SnezhnayaTrainCurveInfo {
        #[prost(uint64, tag = "1")]
        pub start_time: u64,
        #[prost(uint32, tag = "2")]
        pub humanoid_config_id: u32,
        #[prost(uint32, tag = "3")]
        pub segment: u32,
        #[prost(float, tag = "4")]
        pub curve_val: f32,
        #[prost(float, tag = "5")]
        pub speed: f32,
        #[prost(bool, tag = "6")]
        pub is_started: bool,
        #[prost(message, repeated, tag = "7")]
        pub route_list: Vec<SnezhnayaTrainRoute>,
        #[prost(bool, tag = "8")]
        pub is_open: bool,
        #[prost(uint32, tag = "9")]
        pub config_id: u32,
        #[prost(uint32, tag = "10")]
        pub curve_config_id: u32,
        #[prost(uint32, tag = "11")]
        pub start_index: u32,
    }
    pub const SNEZHNAYA_TRAIN_CURVE_INFO_NOTIFY: u16 = 5689;
    #[derive(Clone, PartialEq, Message)]
    pub struct SnezhnayaTrainCurveInfoNotify {
        #[prost(message, optional, tag = "4")]
        pub curve_info: Option<SnezhnayaTrainCurveInfo>,
        #[prost(uint32, tag = "13")]
        pub entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SnezhnayaTrainCallReq {
        #[prost(message, optional, tag = "1")]
        pub curve_info: Option<SnezhnayaTrainCurveInfo>,
    }

    pub const GET_GACHA_INFO_REQ: u16 = 7843;
    pub const GET_GACHA_INFO_RSP: u16 = 6506;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetGachaInfoReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct GetGachaInfoRsp {
        #[prost(uint32, tag = "6")]
        pub gacha_random: u32,
        #[prost(bool, tag = "7")]
        pub gacha_state_flag: bool,
        #[prost(uint32, tag = "8")]
        pub daily_gacha_times: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(bool, tag = "12")]
        pub gacha_flag: bool,
    }

    pub const DO_GACHA_REQ: u16 = 24752;
    pub const DO_GACHA_RSP: u16 = 1599;
    #[derive(Clone, PartialEq, Message)]
    pub struct DoGachaReq {
        #[prost(uint32, tag = "1")]
        pub gacha_type: u32,
        #[prost(uint32, tag = "7")]
        pub gacha_schedule_id: u32,
        #[prost(string, tag = "9")]
        pub gacha_tag: String,
        #[prost(uint32, tag = "12")]
        pub gacha_times: u32,
        #[prost(uint32, tag = "15")]
        pub gacha_random: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DoGachaRsp {
        #[prost(uint32, tag = "6")]
        pub gacha_schedule_id: u32,
        #[prost(uint32, tag = "10")]
        pub new_gacha_random: u32,
        #[prost(uint32, tag = "11")]
        pub gacha_type: u32,
        #[prost(uint32, tag = "13")]
        pub gacha_times: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
        #[prost(uint32, tag = "384")]
        pub daily_gacha_times: u32,
    }

    pub const GET_MAIL_ITEM_REQ: u16 = 3131;
    pub const GET_MAIL_ITEM_RSP: u16 = 8624;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetMailItemReq {
        #[prost(uint32, repeated, tag = "5")]
        pub mail_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetMailItemRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "6")]
        pub mail_id_list: Vec<u32>,
    }

    pub const DEL_MAIL_REQ: u16 = 29142;
    pub const DEL_MAIL_RSP: u16 = 7146;
    #[derive(Clone, PartialEq, Message)]
    pub struct DelMailReq {
        #[prost(uint32, repeated, tag = "8")]
        pub mail_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DelMailRsp {
        #[prost(uint32, repeated, tag = "5")]
        pub mail_id_list: Vec<u32>,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const CLIENT_SET_GAME_TIME_REQ: u16 = 25750;
    pub const CLIENT_SET_GAME_TIME_RSP: u16 = 22067;
    #[derive(Clone, PartialEq, Message)]
    pub struct ClientSetGameTimeReq {
        #[prost(bool, tag = "6")]
        pub is_force_set: bool,
        #[prost(uint32, tag = "8")]
        pub client_game_time: u32,
        #[prost(uint32, tag = "10")]
        pub game_time: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ClientSetGameTimeRsp {
        #[prost(uint32, repeated, tag = "1")]
        pub game_time_locked_quest_list: Vec<u32>,
        #[prost(uint32, tag = "12")]
        pub game_time: u32,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub client_game_time: u32,
    }

    pub const TPS_REQ: u16 = 39937;
    pub const TPS_RSP: u16 = 30564;
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsReq {
        #[prost(uint32, tag = "10")]
        pub reward_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint64, repeated, tag = "2")]
        pub tps_guid_list: Vec<u64>,
        #[prost(uint32, tag = "5")]
        pub level_id: u32,
    }

    pub const ARCHIVE_PUBLISH_REQ: u16 = 302;
    pub const ARCHIVE_PUBLISH_RSP: u16 = 1731;
    #[derive(Clone, PartialEq, Message)]
    pub struct ArchivePublishReq {
        #[prost(uint32, tag = "11")]
        pub send_beyond_archive_publish_req: u32,
        #[prost(uint64, tag = "15")]
        pub dungeon_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ArchivePublishRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint64, tag = "9")]
        pub dungeon_guid: u64,
        #[prost(uint32, tag = "11")]
        pub send_beyond_archive_publish_req: u32,
        #[prost(bool, tag = "14")]
        pub is_interrupt: bool,
    }

    pub const ROOM_MINIMIZE_INVITE_REQ: u16 = 26496;
    pub const ROOM_MINIMIZE_INVITE_RSP: u16 = 7496;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoomMinimizeInviteReq {
        #[prost(string, tag = "2")]
        pub name: String,
        #[prost(int32, tag = "7")]
        pub chat_channel: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoomMinimizeInviteRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
    }

    pub const GET_BEYOND_GACHA_INFO_REQ: u16 = 6848;
    pub const GET_BEYOND_GACHA_INFO_RSP: u16 = 2758;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetBeyondGachaInfoReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct GetBeyondGachaInfoRsp {
        #[prost(bool, tag = "2")]
        pub gacha_flag: bool,
        #[prost(uint32, tag = "8")]
        pub verify_code: u32,
        #[prost(bool, tag = "9")]
        pub beyond_gacha_flag: bool,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const BEYOND_DO_GACHA_REQ: u16 = 24070;
    pub const BEYOND_DO_GACHA_RSP: u16 = 23635;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondDoGachaReq {
        #[prost(uint32, tag = "2")]
        pub verify_code: u32,
        #[prost(uint32, tag = "3")]
        pub beyond_entry_id: u32,
        #[prost(uint32, tag = "4")]
        pub beyond_config_id: u32,
        #[prost(uint32, tag = "8")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "11")]
        pub gacha_times: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondDoGachaRsp {
        #[prost(bool, tag = "2")]
        pub beyond_flag: bool,
        #[prost(uint32, tag = "3")]
        pub beyond_config_id: u32,
        #[prost(uint32, tag = "5")]
        pub gacha_times: u32,
        #[prost(uint32, tag = "7")]
        pub schedule_id: u32,
        #[prost(bool, tag = "8")]
        pub gacha_flag: bool,
        #[prost(uint32, tag = "10")]
        pub beyond_entry_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub daily_gacha_times: u32,
    }

    pub const GET_BEYOND_PLAYER_DETAIL_REQ: u16 = 3505;
    pub const GET_BEYOND_PLAYER_DETAIL_RSP: u16 = 27780;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetBeyondPlayerDetailReq {
        #[prost(uint32, tag = "1")]
        pub param: u32,
        #[prost(uint32, repeated, tag = "7")]
        pub player_uid_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetBeyondPlayerDetailRsp {
        #[prost(uint32, tag = "4")]
        pub param: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "14")]
        pub invalid_player_uid_list: Vec<u32>,
    }

    pub const GET_BEYOND_PLAYER_INFO_REQ: u16 = 7951;
    pub const GET_BEYOND_PLAYER_INFO_RSP: u16 = 5081;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetBeyondPlayerInfoReq {
        #[prost(uint32, tag = "7")]
        pub reason: u32,
        #[prost(uint32, repeated, tag = "12")]
        pub player_uid_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetBeyondPlayerInfoRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub reason: u32,
    }

    pub const TAKE_BEYOND_BATTLE_PASS_REWARD_REQ: u16 = 3371;
    pub const TAKE_BEYOND_BATTLE_PASS_REWARD_RSP: u16 = 291;
    #[derive(Clone, PartialEq, Message)]
    pub struct TakeBeyondBattlePassRewardReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct TakeBeyondBattlePassRewardRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const BEYOND_HALL_RETURN_TO_TEYVAT_REQ: u16 = 1573;
    pub const BEYOND_HALL_BASIC_INFO_RSP: u16 = 4739;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallReturnToTeyvatReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }

    pub const BEYOND_HALL_MESSAGE_GET_REQ: u16 = 26691;
    pub const BEYOND_HALL_MESSAGE_GET_RSP: u16 = 3028;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallMessageGetReq {
        #[prost(uint32, tag = "2")]
        pub beyond_id: u32,
        #[prost(uint64, tag = "3")]
        pub hall_message_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallMessageGetRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
    }

    pub const BEYOND_HALL_DATA_BATCH_UPDATE_REQ: u16 = 3213;
    pub const BEYOND_HALL_DATA_BATCH_UPDATE_RSP: u16 = 25104;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallDataBatchUpdateReq {
        #[prost(uint64, repeated, tag = "9")]
        pub beyond_hall_guid_list: Vec<u64>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallDataBatchUpdateRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint64, repeated, tag = "12")]
        pub beyond_hall_guid_list: Vec<u64>,
    }

    pub const BEYOND_BRIEF_REQ: u16 = 23667;
    pub const BEYOND_BRIEF_RSP: u16 = 5786;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondBriefReq {
        #[prost(uint64, repeated, tag = "7")]
        pub beyond_guid_list: Vec<u64>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondBriefRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const BEYOND_INFO_REQ: u16 = 29213;
    pub const BEYOND_INFO_RSP: u16 = 23744;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondInfoReq {
        #[prost(bool, tag = "13")]
        pub beyond_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondInfoRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub entry_id: u32,
    }

    pub const BEYOND_NOTICE_REQ: u16 = 25013;
    pub const BEYOND_NOTICE_RSP: u16 = 8222;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondNoticeReq {
        #[prost(bool, tag = "6")]
        pub beyond_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondNoticeRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(bool, tag = "13")]
        pub beyond_flag: bool,
    }

    pub const BEYOND_WINDOW_REQ: u16 = 8593;
    pub const BEYOND_WINDOW_RSP: u16 = 5474;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondWindowReq {
        #[prost(int32, tag = "11")]
        pub beyond_delta: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondWindowRsp {
        #[prost(int32, tag = "6")]
        pub beyond_delta: i32,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const BEYOND_LEVEL_CHIP_CHANGE_REQ: u16 = 592;
    pub const BEYOND_LEVEL_CHIP_CHANGE_RSP: u16 = 7811;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondLevelChipChangeReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondLevelChipChangeRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const BEYOND_LEVEL_OBJECTIVE_REWARD_FETCHED_REQ: u16 = 26016;
    pub const BEYOND_LEVEL_OBJECTIVE_REWARD_FETCHED_RSP: u16 = 26601;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondLevelObjectiveRewardFetchedReq {
        #[prost(uint64, tag = "11")]
        pub dungeon_guid: u64,
        #[prost(uint32, tag = "13")]
        pub beyond_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondLevelObjectiveRewardFetchedRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint64, tag = "8")]
        pub dungeon_guid: u64,
        #[prost(uint32, tag = "12")]
        pub beyond_config_id: u32,
    }

    pub const BEYOND_PROFILE_TAG_LIST_UPDATE_REQ: u16 = 25144;
    pub const BEYOND_PROFILE_TAG_LIST_UPDATE_RSP: u16 = 26704;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondProfileTagListUpdateReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondProfileTagListUpdateRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    pub const BEYOND_RECOMMEND_SHOW_LEVEL_CHANGE_REQ: u16 = 26879;
    pub const BEYOND_RECOMMEND_SHOW_LEVEL_CHANGE_RSP: u16 = 22587;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondRecommendShowLevelChangeReq {
        #[prost(uint32, tag = "4")]
        pub player_uid: u32,
        #[prost(uint32, tag = "6")]
        pub param: u32,
        #[prost(uint64, repeated, tag = "15")]
        pub guid_list: Vec<u64>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondRecommendShowLevelChangeRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(uint64, repeated, tag = "12")]
        pub guid_list: Vec<u64>,
    }

    pub const BEYOND_RECOMMEND_SHOW_LEVEL_PREFERRED_RANKING_ID_CHANGE_REQ: u16 = 26967;
    pub const BEYOND_RECOMMEND_SHOW_LEVEL_PREFERRED_RANKING_ID_CHANGE_RSP: u16 = 1958;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondRecommendShowLevelPreferredRankingIdChangeReq {
        #[prost(uint64, tag = "14")]
        pub dungeon_guid: u64,
        #[prost(uint32, tag = "15")]
        pub beyond_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondRecommendShowLevelPreferredRankingIdChangeRsp {
        #[prost(uint64, tag = "5")]
        pub dungeon_guid: u64,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub beyond_config_id: u32,
    }

    pub const BEYOND_REFRESH_SETTLE_LIKE_CNT_REQ: u16 = 23335;
    pub const BEYOND_REFRESH_SETTLE_LIKE_CNT_RSP: u16 = 26988;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondRefreshSettleLikeCntReq {
        #[prost(int32, tag = "7")]
        pub beyond_level_settle_quick_like_type: i32,
        #[prost(uint32, repeated, tag = "11")]
        pub beyond_settle_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondRefreshSettleLikeCntRsp {
        #[prost(int32, tag = "2")]
        pub beyond_level_settle_quick_like_type: i32,
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "12")]
        pub like_cnt_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "14")]
        pub beyond_settle_id_list: Vec<u32>,
    }

    pub const BEYOND_INITIAL_ACTIVE_INFO_CHANGE_REQ: u16 = 8329;
    pub const BEYOND_INITIAL_ACTIVE_INFO_CHANGE_RSP: u16 = 22855;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondInitialActiveInfoChangeReq {
        #[prost(uint32, tag = "1")]
        pub beyond_initial_id: u32,
        #[prost(uint32, tag = "8")]
        pub option_idx: u32,
        #[prost(uint32, tag = "13")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondInitialActiveInfoChangeRsp {
        #[prost(uint32, tag = "2")]
        pub beyond_initial_id: u32,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }

    pub const BEYOND_MATERIAL_DELETE_TRANSFER_REQ: u16 = 23659;
    pub const BEYOND_MATERIAL_DELETE_TRANSFER_RSP: u16 = 22519;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondMaterialDeleteTransferReq {
        #[prost(uint32, repeated, tag = "13")]
        pub material_transfer_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondMaterialDeleteTransferRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const BEYOND_GIFT_HISTORY_REQ: u16 = 25787;
    pub const BEYOND_GIFT_HISTORY_RSP: u16 = 25904;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGiftHistoryReq {
        #[prost(bool, tag = "1")]
        pub is_open: bool,
        #[prost(uint32, tag = "4")]
        pub param: u32,
        #[prost(string, tag = "12")]
        pub transaction: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGiftHistoryRsp {
        #[prost(uint32, tag = "5")]
        pub param: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const BEYOND_GACHA_GIFT_REQ: u16 = 6450;
    pub const BEYOND_GACHA_GIFT_RSP: u16 = 21017;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGachaGiftReq {
        #[prost(uint32, tag = "4")]
        pub config_id: u32,
        #[prost(int32, tag = "8")]
        pub beyond_gift_type: i32,
        #[prost(uint32, tag = "11")]
        pub goods_id: u32,
        #[prost(uint32, tag = "13")]
        pub uid: u32,
        #[prost(uint32, tag = "14")]
        pub beyond_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGachaGiftRsp {
        #[prost(uint32, tag = "1")]
        pub beyond_config_id: u32,
        #[prost(uint32, tag = "2")]
        pub uid: u32,
        #[prost(bool, tag = "5")]
        pub gacha_gift_flag: bool,
        #[prost(int32, tag = "6")]
        pub beyond_gift_type: i32,
        #[prost(uint32, tag = "9")]
        pub goods_id: u32,
        #[prost(uint32, tag = "10")]
        pub config_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const BEYOND_BUY_PAID_DLC_REQ: u16 = 28062;
    pub const BEYOND_BUY_PAID_DLC_RSP: u16 = 4736;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondBuyPaidDlcReq {
        #[prost(uint32, tag = "7")]
        pub beyond_config_id: u32,
        #[prost(uint64, tag = "11")]
        pub dungeon_guid: u64,
        #[prost(uint32, tag = "13")]
        pub beyond_icon_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondBuyPaidDlcRsp {
        #[prost(uint32, tag = "2")]
        pub beyond_config_id: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub beyond_icon_id: u32,
        #[prost(bool, tag = "13")]
        pub paid_dlc_flag: bool,
        #[prost(uint64, tag = "14")]
        pub dungeon_guid: u64,
    }

    pub const PUZZLE_FIGHTER_BRIEF_REQ: u16 = 2851;
    pub const PUZZLE_FIGHTER_BRIEF_RSP: u16 = 27851;
    #[derive(Clone, PartialEq, Message)]
    pub struct PuzzleFighterBriefReq {
        #[prost(uint32, tag = "11")]
        pub puzzle_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PuzzleFighterBriefRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
    }
    pub const PUZZLE_FIGHTER_DATA_REQ: u16 = 22747;
    pub const PUZZLE_FIGHTER_DATA_RSP: u16 = 282;
    #[derive(Clone, PartialEq, Message)]
    pub struct PuzzleFighterDataReq {
        #[prost(uint32, tag = "14")]
        pub puzzle_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PuzzleFighterDataRsp {
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }
    pub const PUZZLE_FIGHTER_INFO_REQ: u16 = 24620;
    pub const PUZZLE_FIGHTER_INFO_RSP: u16 = 22202;
    #[derive(Clone, PartialEq, Message)]
    pub struct PuzzleFighterInfoReq {
        #[prost(uint32, tag = "9")]
        pub puzzle_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PuzzleFighterInfoRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }
    pub const PUZZLE_FIGHTER_SKILL_ID_REQ: u16 = 27028;
    pub const PUZZLE_FIGHTER_SKILL_ID_RSP: u16 = 27921;
    #[derive(Clone, PartialEq, Message)]
    pub struct PuzzleFighterSkillIdReq {
        #[prost(uint32, tag = "9")]
        pub skill_id: u32,
        #[prost(uint32, tag = "12")]
        pub puzzle_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PuzzleFighterSkillIdRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "2")]
        pub puzzle_config_id: u32,
        #[prost(uint32, tag = "5")]
        pub skill_id: u32,
    }

    pub const VECTOR_QUERY_REQ: u16 = 6163;
    pub const VECTOR_QUERY_RSP: u16 = 2376;
    #[derive(Clone, PartialEq, Message)]
    pub struct VectorQueryReq {
        #[prost(int32, tag = "3")]
        pub uid: i32,
        #[prost(message, optional, tag = "5")]
        pub destination_pos: Option<super::SceneVector>,
        #[prost(int32, repeated, tag = "10")]
        pub query_num_list: Vec<i32>,
        #[prost(message, optional, tag = "12")]
        pub source_pos: Option<super::SceneVector>,
        #[prost(uint32, tag = "13")]
        pub scene_id: u32,
        #[prost(int32, tag = "14")]
        pub query_id: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct VectorQueryRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(int32, tag = "4")]
        pub query_id: i32,
        #[prost(int32, tag = "5")]
        pub query_status: i32,
        #[prost(message, repeated, tag = "7")]
        pub corners: Vec<super::SceneVector>,
    }

    pub const MODULE_FLAG_REQ: u16 = 22640;
    pub const MODULE_FLAG_RSP: u16 = 29267;
    #[derive(Clone, PartialEq, Message)]
    pub struct ModuleFlagReq {
        #[prost(bool, tag = "8")]
        pub flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ModuleFlagRsp {
        #[prost(bool, tag = "4")]
        pub flag: bool,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const GLASSES_CHAT_CRAFT_REQ: u16 = 22735;
    #[derive(Clone, PartialEq, Message)]
    pub struct GlassesChatCraftReq {
        #[prost(uint32, tag = "2")]
        pub chat_craft_id: u32,
        #[prost(uint32, tag = "10")]
        pub glasses_id: u32,
        #[prost(uint32, repeated, tag = "11")]
        pub glasses_id_list: Vec<u32>,
        #[prost(uint32, tag = "15")]
        pub progress: u32,
    }

    pub const RELIC_SIDE_FILTER_REQ: u16 = 5520;
    pub const RELIC_SIDE_FILTER_NOTIFY: u16 = 23675;
    #[derive(Clone, PartialEq, Message)]
    pub struct RelicSideFilterReq {
        #[prost(message, repeated, tag = "8")]
        pub uint32_pair_list: Vec<super::basic_features::Uint32Pair>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RelicSideFilterNotify {
        #[prost(message, repeated, tag = "6")]
        pub uint32_pair_list: Vec<super::basic_features::Uint32Pair>,
    }

    pub const DELETE_RELIQUARY_WEAR_CUSTOM_DATA_RSP: u16 = 1041;
    pub const DELETE_RELIQUARY_WEAR_CUSTOM_DATA_ALT_REQ: u16 = 6567;
    #[derive(Clone, PartialEq, Message)]
    pub struct DeleteReliquaryWearCustomDataRsp {
        #[prost(uint32, tag = "1")]
        pub avatar_element_type: u32,
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub index: u32,
        #[prost(uint32, tag = "13")]
        pub avatar_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DeleteReliquaryWearCustomDataAltReq {
        #[prost(uint32, tag = "3")]
        pub avatar_element_type: u32,
        #[prost(uint32, tag = "5")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "14")]
        pub index: u32,
    }

    pub const RELIC_QUICK_EQUIP_REQ: u16 = 3231;
    pub const RELIC_FILTER_RSP: u16 = 29611;
    #[derive(Clone, PartialEq, Message)]
    pub struct RelicEquipTypeInfo {
        #[prost(uint32, tag = "2")]
        pub equip_type_id: u32,
        #[prost(uint32, tag = "3")]
        pub equip_type: u32,
        #[prost(uint32, repeated, tag = "5")]
        pub affix_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RelicInfo {
        #[prost(message, repeated, tag = "5")]
        pub equip_type_info_list: Vec<RelicEquipTypeInfo>,
        #[prost(uint32, repeated, tag = "7")]
        pub main_prop_type_list: Vec<u32>,
        #[prost(uint32, tag = "9")]
        pub avatar_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RelicQuickEquipReq {
        #[prost(message, optional, tag = "2")]
        pub relic_info: Option<RelicInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RelicFilterRsp {
        #[prost(message, repeated, tag = "3")]
        pub param_list: Vec<RelicInfo>,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    pub const SET_RELIQUARY_DEFAULT_SCHEME_REQ: u16 = 7741;
    #[derive(Clone, PartialEq, Message)]
    pub struct SetReliquaryDefaultSchemeReq {
        #[prost(bool, tag = "5")]
        pub is_open: bool,
        #[prost(uint32, tag = "10")]
        pub reliquary_set_id: u32,
    }

    pub const SET_RELIQUARY_LOCK_GENERAL_OPTION_REQ: u16 = 24445;
    #[derive(Clone, PartialEq, Message)]
    pub struct SetReliquaryLockGeneralOptionReq {
        #[prost(bool, tag = "11")]
        pub is_open: bool,
        #[prost(uint32, tag = "15")]
        pub option_id: u32,
    }

    pub const RELIC_LOCK_UNLOCK_REQ: u16 = 8526;
    #[derive(Clone, PartialEq, Message)]
    pub struct RelicLockEntry {
        #[prost(uint32, tag = "8")]
        pub scheme_id: u32,
        #[prost(uint32, tag = "9")]
        pub reliquary_set_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RelicLockUnlockReq {
        #[prost(message, repeated, tag = "8")]
        pub relic_lock_entry_list: Vec<RelicLockEntry>,
    }

    pub const BYD_COSTUME_INFO_INITIALIZED_NOTIFY: u16 = 29245;
    pub const BYD_COSTUME_LOCAL_SET_INFO_INITIALIZED_NOTIFY: u16 = 4846;
    pub const BYD_COSTUME_SET_INDEX_UPDATE_NOTIFY: u16 = 7964;
    pub const BEYOND_SHOW_AVATAR_CHANGE_NOTIFY: u16 = 5380;
    pub const BEYOND_COSTUME_SET_NOTIFY: u16 = 5301;
    pub const BYD_COSTUME_NOTIFY: u16 = 25292;
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCostumeNotify {
        #[prost(uint64, tag = "1")]
        pub avatar_guid: u64,
        #[prost(message, optional, tag = "8")]
        pub beyond_costume_set_info: Option<super::BeyondCostumeSetInfo>,
        #[prost(uint32, tag = "9")]
        pub costume_id: u32,
        #[prost(uint32, tag = "13")]
        pub byd_costume_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCostumeSetNotify {
        #[prost(message, repeated, tag = "5")]
        pub costume_set_list: Vec<super::BeyondCostumeSetInfo>,
        #[prost(uint64, tag = "12")]
        pub avatar_guid: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondShowAvatarChangeNotify {
        #[prost(uint64, tag = "1")]
        pub costume_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondOwnedCostume {
        #[prost(uint32, tag = "1")]
        pub expire_time: u32,
        #[prost(uint32, tag = "4")]
        pub costume_id: u32,
        #[prost(uint32, tag = "8")]
        pub owned_costume_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCostumeEntry {
        #[prost(uint32, tag = "4")]
        pub byd_costume_id: u32,
        #[prost(uint32, tag = "8")]
        pub costume_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CostumePoseIdEntry {
        #[prost(uint32, tag = "2")]
        pub pose_id: u32,
        #[prost(uint32, tag = "13")]
        pub costume_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CostumeInitializedEntry {
        #[prost(uint32, tag = "9")]
        pub initialized_id: u32,
        #[prost(uint32, tag = "14")]
        pub costume_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCostumeInfoInitializedNotify {
        #[prost(uint32, tag = "2")]
        pub byd_entry_id: u32,
        #[prost(uint32, tag = "3")]
        pub byd_config_id: u32,
        #[prost(message, repeated, tag = "4")]
        pub byd_costume_entry_list: Vec<BydCostumeEntry>,
        #[prost(message, repeated, tag = "11")]
        pub beyond_owned_costume_list: Vec<BeyondOwnedCostume>,
        #[prost(bool, tag = "12")]
        pub beyond_flag: bool,
        #[prost(uint32, tag = "13")]
        pub costume_id: u32,
        #[prost(message, repeated, tag = "878")]
        pub costume_pose_id_entry_list: Vec<CostumePoseIdEntry>,
        #[prost(message, repeated, tag = "1460")]
        pub costume_initialized_entry_list: Vec<CostumeInitializedEntry>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CostumeBeyondExpressionInfo {
        #[prost(uint64, tag = "3")]
        pub avatar_guid: u64,
        #[prost(message, repeated, tag = "5")]
        pub beyond_costume_set_info_list: Vec<super::BeyondCostumeSetInfo>,
        #[prost(uint32, tag = "7")]
        pub byd_costume_id: u32,
        #[prost(uint32, tag = "9")]
        pub costume_id: u32,
        #[prost(message, repeated, tag = "10")]
        pub beyond_expression_info_list: Vec<BeyondExpressionInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCostumeLocalSetInfoInitializedNotify {
        #[prost(message, repeated, tag = "14")]
        pub costume_beyond_expression_info_list: Vec<CostumeBeyondExpressionInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BydCostumeSetIndexUpdateNotify {
        #[prost(message, repeated, tag = "8")]
        pub uint32_pair_list: Vec<super::basic_features::Uint32Pair>,
        #[prost(uint64, tag = "9")]
        pub avatar_guid: u64,
    }

    pub const HOME_GET_ARRANGEMENT_INFO_REQ: u16 = 4935;
    pub const HOME_GET_ARRANGEMENT_INFO_RSP: u16 = 160;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeSceneArrangementInfo {
        #[prost(uint32, tag = "1")]
        pub tmp_version: u32,
        #[prost(message, repeated, tag = "2")]
        pub blocks: Vec<HomeBlockArrangementInfo>,
        #[prost(message, repeated, tag = "4")]
        pub main_furniture: Vec<HomeMainHouse>,
        #[prost(uint32, tag = "6")]
        pub comfort_value: u32,
        #[prost(uint32, tag = "8")]
        pub scene_id: u32,
        #[prost(message, optional, tag = "9")]
        pub born_pos: Option<super::SceneVector>,
        #[prost(message, optional, tag = "10")]
        pub main_house: Option<HomeMainHouse>,
        #[prost(message, repeated, tag = "11")]
        pub furniture: Vec<HomeMainHouse>,
        #[prost(uint32, tag = "12")]
        pub bgm_id: u32,
        #[prost(bool, tag = "13")]
        pub home_state_flag: bool,
        #[prost(bool, tag = "14")]
        pub home_flag: bool,
        #[prost(message, optional, tag = "15")]
        pub born_rot: Option<super::SceneVector>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeBlockArrangementInfo {
        #[prost(bool, tag = "1")]
        pub unlocked: bool,
        #[prost(uint32, tag = "3")]
        pub id: u32,
        #[prost(message, repeated, tag = "14")]
        pub main_furniture: Vec<HomeMainHouse>,
        #[prost(message, repeated, tag = "15")]
        pub furniture: Vec<HomeMainHouse>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeMainHouse {
        #[prost(message, optional, tag = "1")]
        pub position: Option<super::SceneVector>,
        #[prost(uint32, tag = "3")]
        pub version: u32,
        #[prost(int32, tag = "4")]
        pub parent_index: i32,
        #[prost(uint32, tag = "5")]
        pub id: u32,
        #[prost(message, optional, tag = "6")]
        pub rotation: Option<super::SceneVector>,
        #[prost(uint32, tag = "7")]
        pub guid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeGetArrangementInfoReq {
        #[prost(uint32, repeated, tag = "10")]
        pub scene_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeGetArrangementInfoRsp {
        #[prost(message, repeated, tag = "1")]
        pub scene_arrangement_info_list: Vec<HomeSceneArrangementInfo>,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const HOME_UPDATE_ARRANGEMENT_INFO_REQ: u16 = 6239;
    pub const HOME_UPDATE_ARRANGEMENT_INFO_RSP: u16 = 26628;
    pub const HOME_CUSTOM_FURNITURE_INFO_NOTIFY: u16 = 29859;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeUpdateArrangementInfoReq {
        #[prost(message, optional, tag = "15")]
        pub scene_arrangement_info: Option<HomeSceneArrangementInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeUpdateArrangementInfoRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeCustomFurnitureInfoNotify {
        #[prost(uint32, repeated, tag = "6")]
        pub delete_custom_furniture_list: Vec<u32>,
        #[prost(map = "uint32, uint32", tag = "7")]
        pub used_sub_furniture_count_map: std::collections::HashMap<u32, u32>,
    }

    pub const HOME_CHANGE_BGM_REQ: u16 = 24186;
    pub const HOME_CHANGE_BGM_NOTIFY: u16 = 6791;
    pub const HOME_WORLD_BGM_SYNC_NOTIFY: u16 = 28049;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeWorldBgmSyncNotify {
        #[prost(uint32, repeated, tag = "15")]
        pub home_world_bgm_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeChangeBgmReq {
        #[prost(uint32, tag = "12")]
        pub bgm_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeChangeBgmNotify {
        #[prost(uint32, tag = "10")]
        pub bgm_id: u32,
    }

    pub const HOME_PLANT_WEED_REQ: u16 = 8406;
    pub const HOME_PLANT_INFO_NOTIFY: u16 = 24039;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomePlantWeedReq {
        #[prost(uint32, tag = "4")]
        pub index: u32,
        #[prost(uint32, tag = "15")]
        pub field_guid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomePlantInfoNotify {}

    pub const HOME_UPDATE_SCENE_POINT_FISH_FARMING_INFO_REQ: u16 = 23329;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeScenePointFishFarmingInfo {
        #[prost(uint32, tag = "3")]
        pub local_entity_id: u32,
        #[prost(uint32, repeated, tag = "4")]
        pub fish_id_list: Vec<u32>,
        #[prost(uint32, tag = "5")]
        pub scene_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeUpdateScenePointFishFarmingInfoReq {
        #[prost(message, optional, tag = "15")]
        pub fish_farming_info: Option<HomeScenePointFishFarmingInfo>,
    }

    pub const FURNITURE_MAKE_START_REQ: u16 = 2253;
    pub const UNLOCKED_FURNITURE_FORMULA_DATA_NOTIFY: u16 = 20522;
    pub const UNLOCKED_FURNITURE_SUITE_DATA_NOTIFY: u16 = 9069;
    pub const HOME_BLUEPRINT_INFO_NOTIFY: u16 = 1596;
    #[derive(Clone, PartialEq, Message)]
    pub struct FurnitureMakeStartReq {
        #[prost(uint32, tag = "5")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "13")]
        pub make_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UnlockedFurnitureFormulaDataNotify {
        #[prost(uint32, repeated, tag = "10")]
        pub furniture_id_list: Vec<u32>,
        #[prost(bool, tag = "11")]
        pub is_all: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UnlockedFurnitureSuiteDataNotify {
        #[prost(uint32, repeated, tag = "5")]
        pub furniture_suite_id_list: Vec<u32>,
        #[prost(bool, tag = "13")]
        pub is_all: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeBlueprintInfoNotify {
        #[prost(bool, tag = "10")]
        pub home_state_flag: bool,
        #[prost(bool, tag = "13")]
        pub home_flag: bool,
    }

    pub const EXIT_FISHING_REQ: u16 = 24268;
    pub const EXIT_FISHING_RSP: u16 = 20263;
    pub const FISH_BITE_REQ: u16 = 6724;
    pub const FISH_BITE_RSP: u16 = 29246;
    pub const FISH_ATTRACT_NOTIFY: u16 = 9492;
    #[derive(Clone, PartialEq, Message)]
    pub struct ExitFishingReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct ExitFishingRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FishBiteReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct FishBiteRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FishAttractNotify {
        #[prost(message, optional, tag = "6")]
        pub pos: Option<super::SceneVector>,
        #[prost(uint32, tag = "9")]
        pub uid: u32,
        #[prost(uint32, repeated, tag = "12")]
        pub fish_id_list: Vec<u32>,
    }

    pub const PLAYER_RANDOM_COOK_REQ: u16 = 8258;
    pub const COOK_GRADE_DATA_NOTIFY: u16 = 22257;
    pub const COOK_RECIPE_DATA_NOTIFY: u16 = 1727;
    pub const COMPOUND_UNLOCK_NOTIFY: u16 = 22951;
    pub const AVATAR_ESCOFFIER_SKILL_COOK_DATA_NOTIFY: u16 = 28214;
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerRandomCookReq {
        #[prost(message, repeated, tag = "2")]
        pub material_list: Vec<super::basic_features::ItemParam>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CookGradeDataNotify {
        #[prost(uint32, tag = "8")]
        pub grade: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CookRecipeData {
        #[prost(uint32, tag = "7")]
        pub recipe_id: u32,
        #[prost(uint32, tag = "14")]
        pub proficiency: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CookRecipeDataNotify {
        #[prost(message, optional, tag = "3")]
        pub recipe_data: Option<CookRecipeData>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CompoundUnlockNotify {
        #[prost(uint32, tag = "3")]
        pub compound_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarEscoffierSkillCookDataNotify {
        #[prost(uint32, tag = "1")]
        pub avatar_escoffier_id: u32,
        #[prost(uint32, tag = "9")]
        pub skill_cook_id: u32,
    }

    pub const BIG_TALENT_POINT_CONVERT_REQ: u16 = 5583;
    #[derive(Clone, PartialEq, Message)]
    pub struct BigTalentPointConvertReq {
        #[prost(uint64, tag = "4")]
        pub avatar_guid: u64,
        #[prost(uint64, repeated, tag = "9")]
        pub item_guid_list: Vec<u64>,
    }

    pub const PLAYER_CHAT_REQ: u16 = 23400;
    pub const PLAYER_CHAT_NOTIFY: u16 = 9995;
    pub const PULL_STRANGER_CHAT_REQ: u16 = 1860;
    pub const PULL_STRANGER_CHAT_RSP: u16 = 84;
    pub const READ_STRANGER_CHAT_REQ: u16 = 25706;
    pub const RECENT_STRANGER_CHAT_NOTIFY: u16 = 23712;
    pub const JOIN_PLAYER_SCENE_REQ: u16 = 6616;
    pub const JOIN_PLAYER_SCENE_RSP: u16 = 24771;
    pub const HOST_PLAYER_NOTIFY: u16 = 23720;
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerChatInfo {
        #[prost(bool, tag = "3")]
        pub is_read: bool,
        #[prost(uint32, tag = "4")]
        pub platform_type: u32,
        #[prost(uint32, tag = "6")]
        pub time: u32,
        #[prost(uint32, tag = "7")]
        pub to_uid: u32,
        #[prost(uint32, tag = "8")]
        pub uid: u32,
        #[prost(string, tag = "664")]
        pub text: String,
        #[prost(uint32, tag = "1863")]
        pub icon: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerChatReq {
        #[prost(message, optional, tag = "8")]
        pub chat_info: Option<PlayerChatInfo>,
        #[prost(uint32, tag = "10")]
        pub channel_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerChatNotify {
        #[prost(message, optional, tag = "11")]
        pub chat_info: Option<PlayerChatInfo>,
        #[prost(uint32, tag = "15")]
        pub channel_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PullStrangerChatReq {
        #[prost(uint32, tag = "1")]
        pub pull_num: u32,
        #[prost(uint32, tag = "5")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PullStrangerChatRsp {
        #[prost(message, repeated, tag = "2")]
        pub chat_info_list: Vec<PlayerChatInfo>,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ReadStrangerChatReq {
        #[prost(bool, tag = "8")]
        pub stranger_chat_flag: bool,
        #[prost(uint32, tag = "10")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RecentStrangerChatNotify {}
    #[derive(Clone, PartialEq, Message)]
    pub struct JoinPlayerSceneReq {
        #[prost(uint32, tag = "9")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct JoinPlayerSceneRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HostPlayerNotify {
        #[prost(uint32, tag = "1")]
        pub host_peer_id: u32,
        #[prost(uint32, tag = "7")]
        pub host_uid: u32,
    }

    pub const DUNGEON_CANDIDATE_TEAM_CREATE_REQ: u16 = 25083;
    pub const DUNGEON_CANDIDATE_TEAM_INFO_NOTIFY: u16 = 28840;
    pub const DUNGEON_CANDIDATE_TEAM_SET_READY_REQ: u16 = 27245;
    pub const DUNGEON_CANDIDATE_TEAM_SET_READY_RSP: u16 = 8399;
    pub const READ_MAIL_NOTIFY: u16 = 5023;
    pub const MAIL_CHANGE_NOTIFY: u16 = 20981;
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonCandidateTeamCreateReq {
        #[prost(uint32, tag = "6")]
        pub dungeon_id: u32,
        #[prost(uint32, tag = "9")]
        pub point_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonCandidateTeamInfoNotify {
        #[prost(uint32, tag = "1")]
        pub dungeon_id: u32,
        #[prost(uint32, tag = "6")]
        pub match_type: u32,
        #[prost(uint32, repeated, tag = "11")]
        pub ready_player_uid: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonCandidateTeamSetReadyReq {
        #[prost(bool, tag = "2")]
        pub is_ready: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonCandidateTeamSetReadyRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ReadMailNotify {
        #[prost(uint32, repeated, tag = "2")]
        pub mail_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MailChangeNotify {
        #[prost(uint32, repeated, tag = "6")]
        pub del_mail_id_list: Vec<u32>,
    }

    pub const MUSIC_GAME_START_REQ: u16 = 8791;
    pub const MUSIC_GAME_BOOK_START_RSP: u16 = 22381;
    pub const LAUNCH_FIREWORKS_REQ: u16 = 22102;
    pub const REFORM_FIREWORKS_REQ: u16 = 29764;
    #[derive(Clone, PartialEq, Message)]
    pub struct MusicGameStartReq {
        #[prost(bool, tag = "5")]
        pub is_save_score: bool,
        #[prost(uint32, tag = "8")]
        pub music_basic_id: u32,
        #[prost(uint64, tag = "10")]
        pub ugc_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MusicGameBookStartRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub beatmap_id: u32,
        #[prost(uint64, tag = "15")]
        pub ugc_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FireworksLaunchParam {
        #[prost(int32, tag = "7")]
        pub value: i32,
        #[prost(int32, tag = "8")]
        pub r#type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FireworksLaunchSchemeData {
        #[prost(uint32, tag = "5")]
        pub scheme_id: u32,
        #[prost(message, repeated, tag = "7")]
        pub launch_param_list: Vec<FireworksLaunchParam>,
        #[prost(uint32, repeated, tag = "13")]
        pub fireworks_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LaunchFireworksReq {
        #[prost(message, optional, tag = "9")]
        pub scheme_data: Option<FireworksLaunchSchemeData>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FireworksReformParam {
        #[prost(int32, tag = "5")]
        pub value: i32,
        #[prost(int32, tag = "7")]
        pub r#type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FireworksReformData {
        #[prost(uint32, tag = "4")]
        pub id: u32,
        #[prost(message, repeated, tag = "14")]
        pub reform_param_list: Vec<FireworksReformParam>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ReformFireworksReq {
        #[prost(message, optional, tag = "7")]
        pub fireworks_reform_data: Option<FireworksReformData>,
    }

    pub const SET_SCENE_WEATHER_AREA_REQ: u16 = 3250;
    pub const WIDGET_WEATHER_WIZARD_DATA_NOTIFY: u16 = 4243;
    pub const GADGET_CHANGE_LEVEL_TAG_REQ: u16 = 6094;
    pub const SCENE_CHANGE_TAG_REQ: u16 = 20047;
    pub const WIDGET_REPORT_REQ: u16 = 7866;
    #[derive(Clone, PartialEq, Message)]
    pub struct SetSceneWeatherAreaReq {
        #[prost(uint32, tag = "3")]
        pub weather_gadget_id: u32,
        #[prost(map = "uint32, string", tag = "12")]
        pub weather_value_map: std::collections::HashMap<u32, String>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetWeatherWizardDataNotify {
        #[prost(uint32, tag = "7")]
        pub shield_value: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GadgetChangeLevelTagReq {
        #[prost(uint32, tag = "1")]
        pub gadget_entity_id: u32,
        #[prost(uint32, tag = "15")]
        pub level_tag_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SceneChangeTagReq {
        #[prost(uint32, tag = "1")]
        pub quest_id: u32,
        #[prost(uint32, tag = "4")]
        pub scene_config_id: u32,
        #[prost(uint32, tag = "5")]
        pub scene_entry_id: u32,
        #[prost(uint32, tag = "8")]
        pub talk_id: u32,
        #[prost(bool, tag = "15")]
        pub is_add: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetReportReq {
        #[prost(uint32, tag = "8")]
        pub weather_wizard_shield_value: u32,
        #[prost(uint32, tag = "9")]
        pub material_id: u32,
        #[prost(bool, tag = "13")]
        pub report_flag: bool,
        #[prost(bool, tag = "14")]
        pub report_opt_flag: bool,
        #[prost(bool, tag = "15")]
        pub report_state_flag: bool,
    }

    pub const ENTER_TRIAL_AVATAR_ACTIVITY_DUNGEON_REQ: u16 = 21885;
    pub const RECEIVED_TRIAL_AVATAR_ACTIVITY_REWARD_REQ: u16 = 4693;
    pub const TRIAL_AVATAR_FIRST_PASS_DUNGEON_NOTIFY: u16 = 7001;
    pub const MIST_TRIAL_SELECT_AVATAR_AND_ENTER_DUNGEON_REQ: u16 = 25362;
    pub const MIST_TRIAL_SETTLE_NOTIFY: u16 = 26587;
    #[derive(Clone, PartialEq, Message)]
    pub struct EnterTrialAvatarActivityDungeonReq {
        #[prost(uint32, tag = "3")]
        pub trial_avatar_index_id: u32,
        #[prost(uint32, tag = "4")]
        pub enter_point_id: u32,
        #[prost(uint32, tag = "7")]
        pub activity_id: u32,
        #[prost(uint32, tag = "9")]
        pub enter_training_step: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ReceivedTrialAvatarActivityRewardReq {
        #[prost(uint32, tag = "12")]
        pub trial_avatar_index_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TrialAvatarFirstPassDungeonNotify {
        #[prost(uint32, tag = "11")]
        pub trial_avatar_index_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MistTrialSelectAvatarAndEnterDungeonReq {
        #[prost(uint32, tag = "5")]
        pub trial_id: u32,
        #[prost(uint32, tag = "8")]
        pub enter_point_id: u32,
        #[prost(uint32, repeated, tag = "13")]
        pub select_trial_avatar_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MistTrialSettleNotify {
        #[prost(uint32, tag = "8")]
        pub first_pass_time: u32,
        #[prost(uint32, tag = "12")]
        pub dungeon_scene_id: u32,
    }

    pub const UGC_DUNGEON_ADD_REQ: u16 = 22428;
    pub const UGC_DUNGEON_SAVE_DATA_REQ: u16 = 21107;
    pub const UGC_DUNGEON_PUBLISH_DUNGEON_REQ: u16 = 22929;
    pub const EDIT_UGC_DUNGEON_NOTIFY: u16 = 7015;
    pub const UGC_DUNGEON_PUBLISH_RESULT_NOTIFY: u16 = 24728;
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDungeonAddReq {
        #[prost(uint32, tag = "4")]
        pub dungeon_id: u32,
        #[prost(uint32, tag = "10")]
        pub room_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDungeonSaveDataReq {
        #[prost(bool, tag = "6")]
        pub ugc_flag: bool,
        #[prost(bool, tag = "9")]
        pub ugc_state_flag: bool,
        #[prost(uint64, tag = "12")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDungeonPublishDungeonReq {
        #[prost(bool, tag = "8")]
        pub is_allow_import: bool,
        #[prost(uint64, tag = "11")]
        pub guid: u64,
        #[prost(uint32, repeated, tag = "15")]
        pub tag_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct EditUgcDungeonNotify {
        #[prost(uint32, tag = "8")]
        pub config_id: u32,
        #[prost(uint32, repeated, tag = "9")]
        pub ugc_dungeon_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDungeonPublishResultNotify {
        #[prost(uint32, tag = "5")]
        pub result: u32,
        #[prost(bool, tag = "11")]
        pub is_pass_audit: bool,
        #[prost(uint64, tag = "15")]
        pub guid: u64,
    }

    pub const BEYOND_PLAY_ACTIVITY_ON_GET_RANKING_LIST_RANK_REQ: u16 = 2454;
    pub const BEYOND_PLAY_ACTIVITY_ON_GET_RANKING_LIST_RANK_RSP: u16 = 4844;
    pub const BEYOND_PLAYER_REPORT_REQ: u16 = 1275;
    pub const BEYOND_PLAYER_REPORT_RSP: u16 = 27027;
    pub const TOWER_BRIEF_DATA_NOTIFY: u16 = 29526;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondPlayActivityOnGetRankingListRankReq {
        #[prost(uint32, tag = "6")]
        pub config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondPlayActivityOnGetRankingListRankRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint64, tag = "10")]
        pub ranking_rank_guid: u64,
        #[prost(uint32, tag = "14")]
        pub config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondPlayerReportReq {
        #[prost(string, tag = "7")]
        pub report_detail: String,
        #[prost(int32, tag = "10")]
        pub report_type: i32,
        #[prost(int32, tag = "15")]
        pub report_subtype: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondPlayerReportRsp {
        #[prost(uint32, tag = "1")]
        pub beyond_player_id: u32,
        #[prost(int32, tag = "5")]
        pub report_subtype: i32,
        #[prost(int32, tag = "8")]
        pub report_type: i32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TowerBriefDataNotify {
        #[prost(uint32, tag = "1")]
        pub next_schedule_change_time: u32,
        #[prost(uint32, tag = "3")]
        pub tower_config_id: u32,
        #[prost(uint32, tag = "7")]
        pub config_id: u32,
        #[prost(uint32, tag = "10")]
        pub tower_group_id: u32,
        #[prost(uint32, tag = "11")]
        pub schedule_start_time: u32,
        #[prost(uint32, tag = "12")]
        pub tower_entry_id: u32,
        #[prost(uint32, tag = "14")]
        pub tower_schedule_id: u32,
        #[prost(bool, tag = "15")]
        pub is_finished_entrance_floor: bool,
    }

    pub const SET_PLAYER_BORN_DATA_REQ: u16 = 6499;
    pub const PLAYER_NICKNAME_NOTIFY: u16 = 6667;
    pub const WORLD_OWNER_BLOSSOM_SCHEDULE_INFO_NOTIFY: u16 = 24756;
    pub const BLOSSOM_CHEST_CREATE_NOTIFY: u16 = 21336;
    pub const HIT_TREE_NOTIFY: u16 = 6385;
    pub const ITEM_ADD_HINT_NOTIFY: u16 = 3811;
    pub const WATCHER_EVENT_NOTIFY: u16 = 25338;
    pub const WATCHER_EVENT_TYPE_NOTIFY: u16 = 467;
    pub const WATCHER_EVENT_STAGE_NOTIFY: u16 = 4697;
    pub const UPDATE_WORLD_WATCHER_NOTIFY: u16 = 6507;
    pub const ACTIVITY_UPDATE_WATCHER_NOTIFY: u16 = 23166;
    pub const UPDATE_REUNION_WATCHER_NOTIFY: u16 = 1208;
    pub const CUT_SCENE_FINISH_NOTIFY: u16 = 22380;
    pub const CUT_SCENE_END_NOTIFY: u16 = 392;
    pub const CLIENT_TRIGGER_EVENT_NOTIFY: u16 = 22046;
    pub const QUEST_UPDATE_QUEST_VAR_NOTIFY: u16 = 4278;
    pub const CLIENT_SCRIPT_EVENT_NOTIFY: u16 = 26388;
    pub const SERVER_COND_MEET_QUEST_LIST_UPDATE_NOTIFY: u16 = 23930;
    pub const REGION_SEARCH_CHANGE_REGION_NOTIFY: u16 = 2599;
    pub const ONEOFF_GATHER_POINT_DETECTOR_DATA_NOTIFY: u16 = 9220;
    pub const GACHA_OPEN_WISH_NOTIFY: u16 = 594;
    pub const GACHA_SIMPLE_INFO_NOTIFY: u16 = 23230;
    pub const AVATAR_ENTER_ELEMENT_VIEW_NOTIFY: u16 = 261;
    pub const MARK_ENTITY_IN_MIN_MAP_NOTIFY: u16 = 760;
    pub const DEATH_ZONE_OBSERVE_NOTIFY: u16 = 127;
    pub const PLAYER_DEATH_ZONE_NOTIFY: u16 = 5797;
    pub const SCENE_PLAY_OUTOF_REGION_NOTIFY: u16 = 24795;
    pub const SCENE_PLAY_INFO_LIST_NOTIFY: u16 = 7118;
    pub const NIGHT_CROW_GADGET_OBSERVATION_MATCH_REQ: u16 = 8086;
    pub const GADGET_PLAY_DATA_NOTIFY: u16 = 27926;
    pub const WISP_CAGE_DELIVER_ITEM_REQ: u16 = 3275;
    pub const WIDGET_WISP_CAGE_DISCARD_RSP: u16 = 617;
    pub const SCENE_PLAYER_SOUND_NOTIFY: u16 = 2250;
    pub const COOP_DATA_NOTIFY: u16 = 5037;
    pub const COOP_POINT_UPDATE_NOTIFY: u16 = 22058;
    pub const HOME_RESOURCE_NOTIFY: u16 = 29534;
    pub const HOME_COMFORT_INFO_NOTIFY: u16 = 26087;
    pub const HOME_AVATAR_TALK_FINISH_INFO_NOTIFY: u16 = 5524;
    pub const HOME_MODULE_UNLOCK_NOTIFY: u16 = 27112;
    pub const TOWER_FLOOR_RECORD_CHANGE_NOTIFY: u16 = 4119;
    pub const ROLE_COMBAT_COIN_REFRESH_NOTIFY: u16 = 22352;
    pub const DUNGEON_WAY_POINT_NOTIFY: u16 = 6454;
    pub const HUNTING_START_NOTIFY: u16 = 531;
    pub const WORLD_OWNER_DAILY_TASK_NOTIFY: u16 = 21441;
    pub const DAILY_MARK_NOTIFY: u16 = 23714;
    pub const WORLD_ALL_ROUTINE_TYPE_NOTIFY: u16 = 25998;
    pub const QUEST_DEL_NOTIFY: u16 = 26424;
    pub const WORLD_CHEST_OPEN_NOTIFY: u16 = 23248;
    pub const AVATAR_SKILL_MAX_CHARGE_COUNT_NOTIFY: u16 = 25938;
    pub const AVATAR_SATIATION_DATA_NOTIFY: u16 = 961;
    pub const PROUD_SKILL_CHANGE_NOTIFY: u16 = 4116;
    pub const FISH_ESCAPE_NOTIFY: u16 = 28287;
    pub const GCG_BASIC_DATA_NOTIFY: u16 = 6687;
    pub const GCG_GROWTH_LEVEL_NOTIFY: u16 = 23734;
    pub const REUNION_ACTIVATE_NOTIFY: u16 = 264;
    pub const MIRACLE_RING_DATA_NOTIFY: u16 = 7040;
    pub const CITY_REPUTATION_LEVELUP_NOTIFY: u16 = 1171;
    pub const SCENE_AREA_WEATHER_NOTIFY: u16 = 3340;

    #[derive(Clone, PartialEq, Message)]
    pub struct ForgeFormulaDataNotify {
        #[prost(bool, tag = "9")]
        pub is_locked: bool,
        #[prost(uint32, tag = "15")]
        pub forge_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SetPlayerBornDataReq {
        #[prost(string, tag = "8")]
        pub nick_name: String,
        #[prost(uint32, tag = "14")]
        pub avatar_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerNicknameNotify {
        #[prost(string, tag = "15")]
        pub nickname: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct OpenBlossomCircleCampGuideNotify {
        #[prost(uint32, repeated, tag = "10")]
        pub circle_camp_id_list: Vec<u32>,
        #[prost(uint32, tag = "11")]
        pub refresh_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BlossomScheduleInfo {
        #[prost(uint32, tag = "2")]
        pub round: u32,
        #[prost(uint32, tag = "3")]
        pub finish_progress: u32,
        #[prost(uint32, tag = "4")]
        pub circle_camp_id: u32,
        #[prost(uint32, tag = "7")]
        pub progress: u32,
        #[prost(uint32, tag = "14")]
        pub state: u32,
        #[prost(uint32, tag = "15")]
        pub refresh_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WorldOwnerBlossomScheduleInfoNotify {
        #[prost(message, optional, tag = "12")]
        pub schedule_info: Option<BlossomScheduleInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BlossomChestCreateNotify {
        #[prost(uint32, tag = "1")]
        pub circle_camp_id: u32,
        #[prost(uint32, tag = "9")]
        pub refresh_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HitTreeNotify {
        #[prost(message, optional, tag = "2")]
        pub drop_pos: Option<super::SceneVector>,
        #[prost(message, optional, tag = "5")]
        pub tree_pos: Option<super::SceneVector>,
        #[prost(uint32, tag = "6")]
        pub tree_type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ItemHint {
        #[prost(uint32, tag = "1")]
        pub item_id: u32,
        #[prost(uint32, tag = "2")]
        pub count: u32,
        #[prost(bool, tag = "3")]
        pub is_new: bool,
        #[prost(uint64, tag = "4")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ItemAddHintNotify {
        #[prost(uint32, tag = "3")]
        pub reason: u32,
        #[prost(uint32, tag = "4")]
        pub quest_id: u32,
        #[prost(bool, tag = "5")]
        pub item_opt_flag: bool,
        #[prost(bool, tag = "7")]
        pub is_open: bool,
        #[prost(bool, tag = "8")]
        pub item_flag: bool,
        #[prost(message, repeated, tag = "10")]
        pub item_list: Vec<ItemHint>,
        #[prost(bool, tag = "13")]
        pub is_position_valid: bool,
        #[prost(message, optional, tag = "15")]
        pub position: Option<super::SceneVector>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WatcherEventNotify {
        #[prost(uint32, tag = "5")]
        pub add_progress: u32,
        #[prost(uint32, tag = "8")]
        pub watcher_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WatcherEventTypeNotify {
        #[prost(uint32, tag = "5")]
        pub watcher_trigger_type: u32,
        #[prost(uint32, tag = "6")]
        pub add_progress: u32,
        #[prost(uint32, repeated, tag = "10")]
        pub param_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WatcherEventStageNotify {
        #[prost(uint32, tag = "3")]
        pub add_progress: u32,
        #[prost(uint32, tag = "4")]
        pub watcher_id: u32,
        #[prost(uint32, tag = "10")]
        pub stage: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CutSceneFinishNotify {
        #[prost(uint32, tag = "15")]
        pub cutscene_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CutSceneEndNotify {
        #[prost(uint32, tag = "2")]
        pub cutscene_id: u32,
        #[prost(int32, tag = "3")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ClientTriggerEventNotify {
        #[prost(uint32, tag = "3")]
        pub force_id: u32,
        #[prost(int32, tag = "7")]
        pub event_type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestUpdateQuestVarNotify {
        #[prost(int32, repeated, tag = "1")]
        pub quest_var: Vec<i32>,
        #[prost(uint32, tag = "5")]
        pub parent_quest_var_seq: u32,
        #[prost(uint32, tag = "8")]
        pub parent_quest_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ClientScriptEventNotify {
        #[prost(int32, repeated, tag = "10")]
        pub param_list: Vec<i32>,
        #[prost(uint32, tag = "11")]
        pub source_entity_id: u32,
        #[prost(uint32, tag = "13")]
        pub event_type: u32,
        #[prost(uint32, tag = "14")]
        pub target_entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ServerCondMeetQuestListUpdateNotify {
        #[prost(uint32, repeated, tag = "9")]
        pub meet_entry_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "13")]
        pub meet_config_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RegionSearchChangeRegionNotify {
        #[prost(uint32, tag = "7")]
        pub region_id: u32,
        #[prost(int32, tag = "15")]
        pub event: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct OneoffGatherPointDetectorDataNotify {
        #[prost(bytes = "vec", repeated, tag = "7")]
        pub raw_entries: Vec<Vec<u8>>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GachaOpenWishNotify {
        #[prost(uint32, tag = "3")]
        pub gacha_type: u32,
        #[prost(uint32, tag = "14")]
        pub gacha_schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GachaSimpleInfoNotify {
        #[prost(bool, tag = "6")]
        pub is_new: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarEnterElementViewNotify {
        #[prost(bool, tag = "6")]
        pub is_triggerd: bool,
        #[prost(uint32, tag = "10")]
        pub avatar_entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MarkEntityInMinMapNotify {
        #[prost(message, optional, tag = "3")]
        pub position: Option<super::SceneVector>,
        #[prost(uint32, tag = "4")]
        pub monster_id: u32,
        #[prost(uint32, tag = "7")]
        pub entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DeathZoneObserveNotify {
        #[prost(uint32, tag = "6")]
        pub source_entity_id: u32,
        #[prost(uint32, tag = "8")]
        pub target_entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerDeathZoneNotify {
        #[prost(uint32, tag = "11")]
        pub cur_death_zone_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ScenePlayOutofRegionNotify {
        #[prost(uint32, tag = "6")]
        pub play_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct NightCrowGadgetObservationMatchReq {
        #[prost(uint32, tag = "14")]
        pub entry_id: u32,
        #[prost(uint32, tag = "15")]
        pub config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GadgetPlayDataNotify {
        #[prost(uint32, tag = "2")]
        pub progress: u32,
        #[prost(uint32, tag = "3")]
        pub entity_id: u32,
        #[prost(uint32, tag = "8")]
        pub play_type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WispCageDeliverItemReq {
        #[prost(message, repeated, tag = "8")]
        pub item_param_list: Vec<super::basic_features::ItemParam>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WidgetWispCageDiscardRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SceneAudioNotify {
        #[prost(int32, tag = "3")]
        pub business_type: i32,
        #[prost(int32, tag = "4")]
        pub r#type: i32,
        #[prost(float, repeated, tag = "5")]
        pub param2: Vec<f32>,
        #[prost(uint32, tag = "12")]
        pub source_uid: u32,
        #[prost(string, repeated, tag = "14")]
        pub param3: Vec<String>,
        #[prost(uint32, repeated, tag = "15")]
        pub param1: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ScenePlayerSoundNotify {
        #[prost(string, tag = "8")]
        pub sound_name: String,
        #[prost(message, optional, tag = "10")]
        pub play_pos: Option<super::SceneVector>,
        #[prost(int32, tag = "12")]
        pub play_type: i32,
    }
    pub const PERSONAL_LINE_ALL_DATA_RSP: u16 = 20609;
    pub const QUEST_EVENT_ARCHIVE_INFO_UPDATE_NOTIFY: u16 = 29524;

    #[derive(Clone, PartialEq, Message)]
    pub struct PersonalLineAllDataRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "7")]
        pub personal_entry_id_list: Vec<u32>,
        #[prost(uint32, tag = "9")]
        pub personal_config_id: u32,
        #[prost(uint32, repeated, tag = "10")]
        pub personal_config_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "11")]
        pub can_be_unlocked_personal_line_list: Vec<u32>,
        #[prost(uint32, tag = "12")]
        pub config_id: u32,
    }

    pub const QUEST_EVENT_ARCHIVE_FINISH: i32 = 3;

    #[derive(Clone, PartialEq, Message)]
    pub struct QuestEventArchive {
        #[prost(int32, tag = "2")]
        pub state: i32,
        #[prost(uint32, tag = "6")]
        pub quest_event_archive_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QuestEventArchiveInfo {
        #[prost(message, repeated, tag = "6")]
        pub quest_event_archive: Vec<QuestEventArchive>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct QuestEventArchiveInfoUpdateNotify {
        #[prost(message, optional, tag = "5")]
        pub quest_event_archive_info: Option<QuestEventArchiveInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CoopCg {
        #[prost(uint32, tag = "3")]
        pub id: u32,
        #[prost(bool, tag = "7")]
        pub is_unlock: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CoopPoint {
        #[prost(int32, tag = "2")]
        pub state: i32,
        #[prost(uint32, tag = "3")]
        pub id: u32,
        #[prost(uint32, tag = "5")]
        pub self_confidence: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CoopReward {
        #[prost(uint32, tag = "2")]
        pub id: u32,
        #[prost(int32, tag = "6")]
        pub state: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CoopChapter {
        #[prost(map = "uint32, uint32", tag = "1")]
        pub seen_ending_map: std::collections::HashMap<u32, u32>,
        #[prost(message, repeated, tag = "4")]
        pub coop_reward_list: Vec<CoopReward>,
        #[prost(uint32, repeated, tag = "6")]
        pub coop_entry_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "8")]
        pub coop_group_id_list: Vec<u32>,
        #[prost(int32, tag = "9")]
        pub state: i32,
        #[prost(message, repeated, tag = "10")]
        pub coop_point_list: Vec<CoopPoint>,
        #[prost(uint32, repeated, tag = "11")]
        pub coop_config_id_list: Vec<u32>,
        #[prost(uint32, tag = "12")]
        pub id: u32,
        #[prost(message, repeated, tag = "13")]
        pub coop_cg_list: Vec<CoopCg>,
        #[prost(uint32, tag = "14")]
        pub coop_entry_id: u32,
        #[prost(uint32, tag = "15")]
        pub coop_config_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct CoopDataNotify {
        #[prost(uint32, tag = "2")]
        pub cur_coop_point: u32,
        #[prost(uint32, repeated, tag = "3")]
        pub viewed_chapter_list: Vec<u32>,
        #[prost(bool, tag = "4")]
        pub is_have_progress: bool,
        #[prost(message, repeated, tag = "10")]
        pub chapter_list: Vec<CoopChapter>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeResource {
        #[prost(fixed32, tag = "1")]
        pub next_refresh_time: u32,
        #[prost(uint32, tag = "5")]
        pub store_value: u32,
        #[prost(uint32, tag = "6")]
        pub store_limit: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeResourceNotify {
        #[prost(message, optional, tag = "1")]
        pub home_coin: Option<HomeResource>,
        #[prost(message, optional, tag = "8")]
        pub fetter_exp: Option<HomeResource>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeModuleComfortInfo {
        #[prost(uint32, tag = "4")]
        pub module_id: u32,
        #[prost(uint32, tag = "6")]
        pub room_scene_comfort_value: u32,
        #[prost(uint32, repeated, tag = "13")]
        pub world_scene_block_comfort_value_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeComfortInfoNotify {
        #[prost(message, repeated, tag = "14")]
        pub module_info_list: Vec<HomeModuleComfortInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeModuleUnlockNotify {
        #[prost(uint32, tag = "1")]
        pub module_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatCoinRefreshNotify {
        #[prost(uint32, tag = "8")]
        pub coin_num: u32,
        #[prost(int32, tag = "14")]
        pub init_type: i32,
        #[prost(uint32, tag = "15")]
        pub combat_coin_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonWayPointNotify {
        #[prost(uint32, repeated, tag = "8")]
        pub active_way_point_list: Vec<u32>,
        #[prost(bool, tag = "14")]
        pub is_add: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DailyTaskInfo {
        #[prost(uint32, tag = "4")]
        pub daily_task_id: u32,
        #[prost(uint32, tag = "7")]
        pub finish_progress: u32,
        #[prost(bool, tag = "8")]
        pub is_finished: bool,
        #[prost(uint32, tag = "10")]
        pub progress: u32,
        #[prost(uint32, tag = "14")]
        pub reward_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DailyMarkNotify {
        #[prost(uint32, repeated, tag = "12")]
        pub city_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WorldOwnerDailyTaskNotify {
        #[prost(message, repeated, tag = "5")]
        pub task_list: Vec<DailyTaskInfo>,
        #[prost(uint32, tag = "6")]
        pub filter_city_id: u32,
        #[prost(uint32, tag = "7")]
        pub finished_daily_task_num: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WorldRoutineTypeInfo {
        #[prost(uint32, tag = "2")]
        pub routine_type: u32,
        #[prost(uint32, tag = "14")]
        pub next_refresh_time: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WorldAllRoutineTypeNotify {
        #[prost(message, repeated, tag = "4")]
        pub world_routine_type_list: Vec<WorldRoutineTypeInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestDelNotify {
        #[prost(uint32, tag = "11")]
        pub quest_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WorldChestOpenNotify {
        #[prost(uint32, tag = "6")]
        pub config_id: u32,
        #[prost(uint32, tag = "9")]
        pub group_id: u32,
        #[prost(uint32, tag = "12")]
        pub scene_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarSkillMaxChargeCountNotify {
        #[prost(uint64, tag = "6")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "10")]
        pub skill_id: u32,
        #[prost(uint32, tag = "14")]
        pub max_charge_count: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ProudSkillChangeNotify {
        #[prost(uint32, tag = "1")]
        pub skill_depot_id: u32,
        #[prost(uint64, tag = "2")]
        pub avatar_guid: u64,
        #[prost(uint32, repeated, tag = "9")]
        pub proud_skill_list: Vec<u32>,
        #[prost(uint32, tag = "15")]
        pub entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FishEscapeNotify {
        #[prost(message, optional, tag = "7")]
        pub pos: Option<super::SceneVector>,
        #[prost(uint32, tag = "9")]
        pub uid: u32,
        #[prost(int32, tag = "13")]
        pub reason: i32,
        #[prost(uint32, repeated, tag = "15")]
        pub fish_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgBasicDataNotify {
        #[prost(uint32, tag = "1")]
        pub exp: u32,
        #[prost(uint32, repeated, tag = "7")]
        pub level_reward_taken_list: Vec<u32>,
        #[prost(uint32, tag = "13")]
        pub level: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgGrowthLevelNotify {
        #[prost(uint32, tag = "5")]
        pub exp: u32,
        #[prost(uint32, tag = "9")]
        pub level: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MiracleRingDataNotify {
        #[prost(uint32, tag = "2")]
        pub miracle_config_id: u32,
        #[prost(bool, tag = "4")]
        pub is_gadget_created: bool,
        #[prost(uint32, tag = "7")]
        pub last_take_reward_time: u32,
        #[prost(uint32, tag = "8")]
        pub miracle_entry_id: u32,
        #[prost(uint32, tag = "10")]
        pub gadget_entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CityReputationLevelupNotify {
        #[prost(uint32, tag = "1")]
        pub level: u32,
        #[prost(uint32, tag = "2")]
        pub city_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SceneAreaWeatherNotify {
        #[prost(uint32, tag = "1")]
        pub weather_gadget_id: u32,
        #[prost(map = "uint32, string", tag = "6")]
        pub weather_value_map: std::collections::HashMap<u32, String>,
        #[prost(uint32, tag = "7")]
        pub weather_area_id: u32,
        #[prost(float, tag = "12")]
        pub trans_duration: f32,
        #[prost(uint32, tag = "13")]
        pub climate_type: u32,
    }

    pub const TAKE_WORLD_WATCHER_REWARD_REQ: u16 = 24901;
    pub const TAKE_WORLD_WATCHER_REWARD_RSP: u16 = 28856;
    pub const TEYVAT_DISPATCH_RESET_EVENT_REQ: u16 = 7468;
    pub const TEYVAT_DISPATCH_RESET_EVENT_RSP: u16 = 25563;
    pub const BEYOND_GET_FREE_DLC_REQ: u16 = 519;
    pub const BEYOND_GET_FREE_DLC_RSP: u16 = 5031;
    pub const BEYOND_LEVEL_MATCH_GET_BRIEF_INFO_REQ: u16 = 26281;
    pub const BEYOND_LEVEL_MATCH_GET_BRIEF_INFO_RSP: u16 = 7460;
    pub const BEYOND_FLAG_REQ: u16 = 28731;
    pub const BEYOND_FLAG_RSP: u16 = 22125;
    pub const BEYOND_FREQUENT_REQ: u16 = 25212;
    pub const BEYOND_FREQUENT_RSP: u16 = 22605;
    pub const HALL_SAVE_ARCHIVE_REQ: u16 = 22322;
    pub const ACTIVITY_SPEED_REQ: u16 = 28722;
    pub const GCG_DIRECT_REQ: u16 = 8559;
    pub const GAMBLING_CHESS_GET_SETTLE_PREVIEW_REQ: u16 = 2236;
    pub const GAMBLING_CHESS_GET_SETTLE_PREVIEW_RSP: u16 = 975;
    pub const EDITOR_ROOM_CREATE_REQ: u16 = 25373;
    pub const GAME_SAVE_REQ: u16 = 25156;
    pub const GAME_SAVE_RSP: u16 = 9535;
    pub const STORE_UGC_DIRECT_REQ: u16 = 8297;
    pub const GET_GLOBAL_RANK_RECORD_REQ: u16 = 30168;
    pub const GET_GLOBAL_RANK_RECORD_RSP: u16 = 32909;
    pub const PUZZLE_FIGHTER_REQ: u16 = 4309;
    pub const PUZZLE_FIGHTER_RSP: u16 = 1444;
    pub const PUZZLE_FIGHTER_RESTART_REQ: u16 = 23697;
    pub const PUZZLE_FIGHTER_RESTART_RSP: u16 = 8968;
    pub const TIER_SWITCH_REQ: u16 = 7389;
    pub const TIER_SWITCH_RSP: u16 = 5145;
    pub const CART_REQ: u16 = 27494;
    pub const CART_RSP: u16 = 23194;
    pub const SHOOTING_DIRECT_REQ: u16 = 8727;
    pub const SCORE_REQ: u16 = 20233;
    pub const SCORE_RSP: u16 = 22183;
    pub const SUBSCRIBE_REQ: u16 = 24307;
    pub const SUBSCRIBE_RSP: u16 = 26229;
    pub const IS_AGREE_REQ: u16 = 27833;
    pub const IS_AGREE_RSP: u16 = 4515;
    pub const LEVEL_DIRECT_REQ: u16 = 23907;
    pub const LEVEL_DIRECT_RSP: u16 = 7269;
    pub const PERSONAL_DIRECT_REQ: u16 = 25417;
    pub const PERSONAL_DIRECT_RSP: u16 = 2841;
    pub const PLAYER_DIRECT_REQ: u16 = 24649;
    pub const PLAYER_DIRECT_RSP: u16 = 8089;
    pub const TO_THE_MOON_QUERY_REQ: u16 = 2304;
    pub const TOWER_ALL_DATA_RSP: u16 = 21339;
    pub const FIREWORKS_LAUNCH_DATA_NOTIFY: u16 = 6817;
    pub const FIREWORKS_REFORM_DATA_NOTIFY: u16 = 4109;
    pub const SHOW_CLIENT_TUTORIAL_NOTIFY: u16 = 24588;

    #[derive(Clone, PartialEq, Message)]
    pub struct WorldWatcherInfo {
        #[prost(uint32, tag = "6")]
        pub watcher_id: u32,
        #[prost(uint32, tag = "8")]
        pub total_progress: u32,
        #[prost(uint32, tag = "12")]
        pub cur_progress: u32,
        #[prost(bool, tag = "15")]
        pub is_taken_reward: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UpdateWorldWatcherNotify {
        #[prost(message, optional, tag = "2")]
        pub watcher_info: Option<WorldWatcherInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TakeWorldWatcherRewardReq {
        #[prost(uint32, tag = "7")]
        pub watcher_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TakeWorldWatcherRewardRsp {
        #[prost(uint32, tag = "8")]
        pub watcher_id: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TeyvatDispatchResetEventReq {
        #[prost(uint32, tag = "10")]
        pub level_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TeyvatDispatchResetEventRsp {
        #[prost(uint32, tag = "6")]
        pub level_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGetFreeDlcReq {
        #[prost(uint64, tag = "7")]
        pub dungeon_guid: u64,
        #[prost(uint32, tag = "15")]
        pub beyond_icon_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGetFreeDlcRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint64, tag = "14")]
        pub dungeon_guid: u64,
        #[prost(uint32, tag = "15")]
        pub beyond_icon_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondLevelMatchGetBriefInfoReq {
        #[prost(uint32, tag = "8")]
        pub reason: u32,
        #[prost(uint64, tag = "14")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondLevelMatchGetBriefInfoRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub beyond_config_id: u32,
        #[prost(uint64, tag = "10")]
        pub guid: u64,
        #[prost(uint32, tag = "11")]
        pub reason: u32,
        #[prost(message, optional, tag = "14")]
        pub archive_upload_level_details_info: Option<ArchiveUploadLevelDetailsInfo>,
        #[prost(fixed32, tag = "15")]
        pub publish_time: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondFlagReq {
        #[prost(bool, tag = "5")]
        pub beyond_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondFlagRsp {
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(bool, tag = "11")]
        pub beyond_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondFrequentReq {
        #[prost(uint64, tag = "9")]
        pub dungeon_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondFrequentRsp {
        #[prost(uint32, tag = "2")]
        pub beyond_id: u32,
        #[prost(uint32, tag = "3")]
        pub entry_id: u32,
        #[prost(uint32, tag = "6")]
        pub group_id: u32,
        #[prost(bool, tag = "9")]
        pub flag: bool,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LimitRegionReq {
        #[prost(uint32, tag = "2")]
        pub limit_config_id: u32,
        #[prost(uint32, tag = "8")]
        pub limit_entry_id: u32,
        #[prost(uint32, tag = "10")]
        pub limit_group_id: u32,
        #[prost(bytes = "vec", optional, tag = "11")]
        pub hall_context: Option<Vec<u8>>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LimitRegionRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(bytes = "vec", optional, tag = "10")]
        pub hall_context: Option<Vec<u8>>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivitySpeedReq {
        #[prost(uint32, tag = "10")]
        pub speed: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgDirectReq {
        #[prost(uint32, tag = "1")]
        pub id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GamblingChessGetSettlePreviewReq {
        #[prost(uint32, tag = "4")]
        pub stage_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GamblingChessGetSettlePreviewRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub stage_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct EditorRoomCreateReq {
        #[prost(int32, tag = "9")]
        pub option: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameSaveReq {
        #[prost(uint64, tag = "14")]
        pub ugc_guid: u64,
        #[prost(int32, tag = "15")]
        pub ugc_type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameSaveRsp {
        #[prost(uint64, tag = "3")]
        pub ugc_guid: u64,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
        #[prost(int32, tag = "15")]
        pub ugc_type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct StoreUgcDirectReq {
        #[prost(int32, tag = "11")]
        pub ugc_type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetGlobalRankRecordReq {
        #[prost(uint32, tag = "9")]
        pub config_id: u32,
        #[prost(uint32, repeated, tag = "11")]
        pub uid_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetGlobalRankRecordRsp {
        #[prost(uint32, tag = "6")]
        pub config_id: u32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "15")]
        pub uid_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PuzzleFighterReq {
        #[prost(uint32, tag = "15")]
        pub puzzle_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PuzzleFighterRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PuzzleFighterRestartReq {
        #[prost(uint32, tag = "3")]
        pub level_id: u32,
        #[prost(bool, tag = "12")]
        pub is_restart: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PuzzleFighterRestartRsp {
        #[prost(bool, tag = "1")]
        pub is_restart: bool,
        #[prost(uint32, tag = "10")]
        pub level_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TierSwitchReq {
        #[prost(int64, tag = "4")]
        pub score: i64,
        #[prost(uint32, repeated, tag = "5")]
        pub uid_list: Vec<u32>,
        #[prost(uint32, tag = "7")]
        pub config_id: u32,
        #[prost(uint64, tag = "8")]
        pub dungeon_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TierSwitchRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint64, tag = "8")]
        pub guid: u64,
        #[prost(bool, tag = "12")]
        pub flag: bool,
        #[prost(uint64, tag = "15")]
        pub dungeon_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CartReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct CartRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ShootingDirectReq {
        #[prost(uint32, tag = "10")]
        pub shooting_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ScoreReq {
        #[prost(uint32, tag = "14")]
        pub score: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ScoreRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SubscribeReq {
        #[prost(bool, tag = "10")]
        pub subscribe_flag: bool,
        #[prost(uint32, tag = "14")]
        pub level: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SubscribeRsp {
        #[prost(bool, tag = "6")]
        pub subscribe_flag: bool,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "11")]
        pub level: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IsAgreeReq {
        #[prost(bool, tag = "1")]
        pub is_agree: bool,
        #[prost(uint32, tag = "9")]
        pub draft_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IsAgreeRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(bool, tag = "8")]
        pub is_agree: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LevelDirectReq {
        #[prost(bool, tag = "2")]
        pub level_flag: bool,
        #[prost(uint32, tag = "13")]
        pub level_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LevelDirectRsp {
        #[prost(uint32, tag = "8")]
        pub level_id: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PersonalDirectReq {
        #[prost(uint32, tag = "11")]
        pub personal_line_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PersonalDirectRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "10")]
        pub personal_line_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerDirectReq {
        #[prost(uint32, tag = "7")]
        pub param: u32,
        #[prost(uint32, repeated, tag = "11")]
        pub player_uid_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerDirectRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ToTheMoonQueryReq {
        #[prost(message, optional, tag = "5")]
        pub destination_pos: Option<super::SceneVector>,
        #[prost(int32, tag = "10")]
        pub uid: i32,
        #[prost(int32, tag = "11")]
        pub query_id: i32,
        #[prost(uint32, tag = "13")]
        pub scene_id: u32,
        #[prost(message, optional, tag = "14")]
        pub source_pos: Option<super::SceneVector>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ToTheMoonQueryRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(int32, tag = "4")]
        pub query_id: i32,
        #[prost(int32, tag = "5")]
        pub query_status: i32,
        #[prost(message, repeated, tag = "7")]
        pub corners: Vec<super::SceneVector>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TowerFloorRecord {
        #[prost(uint32, tag = "9")]
        pub floor_star_reward_progress: u32,
        #[prost(uint32, tag = "10")]
        pub floor_id: u32,
        #[prost(map = "uint32, uint32", tag = "14")]
        pub passed_level_map: std::collections::HashMap<u32, u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TowerAllDataRsp {
        #[prost(uint32, tag = "1")]
        pub tower_type_id: u32,
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(bool, tag = "3")]
        pub is_first_interact: bool,
        #[prost(message, repeated, tag = "5")]
        pub tower_floor_record_list: Vec<TowerFloorRecord>,
        #[prost(uint32, tag = "7")]
        pub tower_schedule_id: u32,
        #[prost(bool, tag = "8")]
        pub is_finished_entrance_floor: bool,
        #[prost(uint32, tag = "9")]
        pub tower_config_id: u32,
        #[prost(uint32, tag = "11")]
        pub next_schedule_change_time: u32,
        #[prost(uint32, tag = "12")]
        pub tower_group_id: u32,
        #[prost(uint32, tag = "13")]
        pub tower_id: u32,
        #[prost(uint32, tag = "14")]
        pub tower_entry_id: u32,
        #[prost(uint32, tag = "16")]
        pub schedule_start_time: u32,
        #[prost(int32, tag = "1560")]
        pub tower_skip_floor_state: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FireworksLaunchDataNotify {
        #[prost(uint32, tag = "11")]
        pub last_use_scheme_id: u32,
        #[prost(message, repeated, tag = "13")]
        pub scheme_data_list: Vec<FireworksLaunchSchemeData>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FireworksReformDataNotify {
        #[prost(message, repeated, tag = "13")]
        pub fireworks_reform_data_list: Vec<FireworksReformData>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ShowClientTutorialNotify {
        #[prost(uint32, tag = "1")]
        pub tutorial_id: u32,
    }

    pub const PERSONAL_LINE_ALL_DATA_REQ: u16 = 23684;

    pub const SNEZHNAYA_TRAIN_CALL_RSP: u16 = 20388;
    pub const SNEZHNAYA_TRAIN_CALL_NOTIFY: u16 = 8780;
    #[derive(Clone, PartialEq, Message)]
    pub struct SnezhnayaTrainCallRsp {
        #[prost(uint32, tag = "2")]
        pub snezhnaya_train_ban_tips_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SnezhnayaTrainCallNotify {
        #[prost(uint32, tag = "11")]
        pub station_id: u32,
    }

    pub const ICE_CREATURE_SET_TYPE_GADGET_REQ: u16 = 2589;
    pub const ICE_CREATURE_UPDATE_RSP: u16 = 20566;
    pub const ICE_CREATURE_CHANGE_REQ: u16 = 7698;
    pub const ICE_CREATURE_SYNC_RSP: u16 = 28260;
    pub const ICE_CREATURE_SELECT_REQ: u16 = 23197;
    pub const ICE_CREATURE_INFO_RSP: u16 = 29405;
    pub const ICE_CREATURE_CLEAR_REQ: u16 = 23550;
    pub const ICE_CREATURE_DATA_RSP: u16 = 29914;
    pub const ICE_CREATURE_LIKE_BATCH_REQ: u16 = 28232;
    pub const ICE_CREATURE_ENTRY_RSP: u16 = 7494;
    pub const ICE_CREATURE_LIKE_STORAGE_REQ: u16 = 796;
    pub const ICE_CREATURE_PUT_STORAGE_RSP: u16 = 23133;
    pub const ICE_CREATURE_FUNCTIONFAST_REQ: u16 = 27829;
    pub const ICE_CREATURE_RECORD_RSP: u16 = 5719;

    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureSetTypeGadgetReq {
        #[prost(uint32, tag = "1")]
        pub gadget_id: u32,
        #[prost(int32, tag = "6")]
        pub auto_replace: i32,
        #[prost(uint32, tag = "10")]
        pub r#type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureUpdateRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureChangeReq {
        #[prost(uint32, repeated, tag = "5")]
        pub npc_id_list: Vec<u32>,
        #[prost(fixed64, tag = "9")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureSyncRsp {
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureSelectReq {
        #[prost(uint32, repeated, tag = "9")]
        pub ice_creature_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureInfoRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureClearReq {
        #[prost(uint32, repeated, tag = "7")]
        pub entity_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureDataRsp {
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureLikeBatchReq {
        #[prost(uint64, tag = "6")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureEntryRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureLikeStorageReq {
        #[prost(uint64, tag = "8")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreaturePutStorageRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureFunctionfastReq {
        #[prost(fixed64, tag = "12")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IceCreatureRecordRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const CANCEL_COOP_TASK_REQ: u16 = 3470;
    pub const CANCEL_COOP_TASK_RSP: u16 = 5562;
    #[derive(Clone, PartialEq, Message)]
    pub struct CancelCoopTaskReq {
        #[prost(uint32, tag = "7")]
        pub chapter_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CancelCoopTaskRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(uint32, tag = "14")]
        pub chapter_id: u32,
    }

    pub const TAKE_HUNTING_OFFER_REQ: u16 = 4442;
    pub const TAKE_HUNTING_OFFER_RSP: u16 = 28006;
    #[derive(Clone, PartialEq, Message)]
    pub struct TakeHuntingOfferReq {
        #[prost(message, optional, tag = "2")]
        pub hunting_pair: Option<super::basic_features::HuntingPair>,
        #[prost(uint32, tag = "14")]
        pub city_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TakeHuntingOfferRsp {
        #[prost(uint32, tag = "5")]
        pub city_id: u32,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(message, optional, tag = "14")]
        pub hunting_pair: Option<super::basic_features::HuntingPair>,
    }

    pub const HOME_CLEAR_GROUP_RECORD_REQ: u16 = 9153;
    pub const HOME_CLEAR_GROUP_RECORD_RSP: u16 = 3690;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeClearGroupRecordReq {
        #[prost(uint32, tag = "1")]
        pub group_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeClearGroupRecordRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
        #[prost(uint32, tag = "13")]
        pub group_id: u32,
    }

    pub const QUEST_DESTROY_ENTITY_REQ: u16 = 7113;
    pub const QUEST_DESTROY_ENTITY_RSP: u16 = 1820;
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestDestroyEntityReq {
        #[prost(uint32, tag = "7")]
        pub scene_id: u32,
        #[prost(uint32, tag = "8")]
        pub quest_id: u32,
        #[prost(uint32, tag = "15")]
        pub entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestDestroyEntityRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub quest_id: u32,
        #[prost(uint32, tag = "9")]
        pub scene_id: u32,
        #[prost(uint32, tag = "13")]
        pub entity_id: u32,
    }

    pub const QUEST_DESTROY_NPC_REQ: u16 = 22631;
    pub const QUEST_DESTROY_NPC_RSP: u16 = 22385;
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestDestroyNpcReq {
        #[prost(uint32, tag = "7")]
        pub parent_quest_id: u32,
        #[prost(uint32, tag = "12")]
        pub npc_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestDestroyNpcRsp {
        #[prost(uint32, tag = "3")]
        pub parent_quest_id: u32,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub npc_id: u32,
    }

    pub const ADD_QUEST_CONTENT_PROGRESS_REQ: u16 = 21990;
    pub const ADD_QUEST_CONTENT_PROGRESS_RSP: u16 = 8744;
    #[derive(Clone, PartialEq, Message)]
    pub struct AddQuestContentProgressReq {
        #[prost(uint32, tag = "7")]
        pub add_progress: u32,
        #[prost(uint32, tag = "8")]
        pub param: u32,
        #[prost(uint32, tag = "10")]
        pub content_type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AddQuestContentProgressRsp {
        #[prost(uint32, tag = "6")]
        pub content_type: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const ADD_QUEST_CONTENT_PROGRESS_BATCH_REQ: u16 = 22170;
    pub const ADD_QUEST_CONTENT_PROGRESS_BATCH_RSP: u16 = 6067;
    #[derive(Clone, PartialEq, Message)]
    pub struct AddQuestContentProgressBatchRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const GET_REUNION_SIGN_IN_INFO_REQ: u16 = 29368;
    pub const GET_REUNION_SIGN_IN_INFO_RSP: u16 = 9167;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetReunionSignInInfoReq {
        #[prost(uint32, tag = "3")]
        pub sign_in_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ReunionSignInInfo {
        #[prost(uint32, tag = "2")]
        pub sign_id: u32,
        #[prost(uint32, tag = "3")]
        pub config_id: u32,
        #[prost(uint32, tag = "6")]
        pub sign_in_id: u32,
        #[prost(uint32, repeated, tag = "14")]
        pub reward_day_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetReunionSignInInfoRsp {
        #[prost(message, optional, tag = "4")]
        pub sign_in_info: Option<ReunionSignInInfo>,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    pub const FASHION_WELFARE_TAKE_REWARDS_REQ: u16 = 36054;
    pub const FASHION_WELFARE_TAKE_REWARDS_RSP: u16 = 38995;
    #[derive(Clone, PartialEq, Message)]
    pub struct FashionWelfareTakeRewardsReq {
        #[prost(uint32, tag = "13")]
        pub activity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FashionWelfareTakeRewardsRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "9")]
        pub activity_id: u32,
    }

    pub const ACTIVITY_GET_CAN_GIVE_FRIEND_GIFT_REQ: u16 = 24892;
    pub const ACTIVITY_GET_CAN_GIVE_FRIEND_GIFT_RSP: u16 = 8424;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityGetCanGiveFriendGiftReq {
        #[prost(uint32, tag = "14")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityGetCanGiveFriendGiftRsp {
        #[prost(map = "uint32, uint32", tag = "5")]
        pub gift_num_map: std::collections::HashMap<u32, u32>,
        #[prost(uint32, tag = "6")]
        pub schedule_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const CITY_REPUTATION_DETAIL_REQ: u16 = 25225;
    pub const CITY_REPUTATION_DETAIL_RSP: u16 = 21519;
    #[derive(Clone, PartialEq, Message)]
    pub struct CityReputationDetailReq {
        #[prost(uint32, tag = "6")]
        pub city_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CityReputationDetailRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "4")]
        pub city_id: u32,
        #[prost(uint32, tag = "5")]
        pub request_id: u32,
    }

    pub const LEY_CHALLENGE_REQ: u16 = 3809;
    pub const LEY_CHALLENGE_RSP: u16 = 8647;
    #[derive(Clone, PartialEq, Message)]
    pub struct LeyChallengeReq {
        #[prost(uint32, tag = "3")]
        pub entry_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LeyChallengeRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const LEY_LINE_CHALLENGE_RECORD_COMMITED_REQ: u16 = 20827;
    pub const LEY_LINE_CHALLENGE_RECORD_COMMITED_RSP: u16 = 8273;
    #[derive(Clone, PartialEq, Message)]
    pub struct LeyLineChallengeRecordCommitedReq {
        #[prost(bool, tag = "1")]
        pub activity_flag: bool,
        #[prost(uint32, repeated, tag = "11")]
        pub config_id_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "14")]
        pub challenge_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LeyLineChallengeRecordCommitedRsp {
        #[prost(bool, tag = "3")]
        pub is_new_record: bool,
        #[prost(uint32, repeated, tag = "5")]
        pub challenge_id_list: Vec<u32>,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub cur_round_num: u32,
    }

    pub const MP_PLAY_HOST_CHECK_REQ: u16 = 29690;
    pub const MP_PLAY_HOST_CHECK_RSP: u16 = 9365;
    #[derive(Clone, PartialEq, Message)]
    pub struct MpPlayHostCheckReq {
        #[prost(uint32, tag = "10")]
        pub play_id: u32,
        #[prost(bool, tag = "15")]
        pub is_skip_match: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MpPlayHostCheckRsp {
        #[prost(bool, tag = "6")]
        pub is_skip_match: bool,
        #[prost(uint32, tag = "8")]
        pub wrong_uid: u32,
        #[prost(uint32, tag = "13")]
        pub mp_play_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const TOWER_CHALLENGE_LEVEL_ID_REQ: u16 = 459;
    pub const TOWER_RESET_REQ: u16 = 3257;
    pub const TOWER_CHALLENGE_SELECT_REQ: u16 = 3323;
    pub const ROLE_COMBAT_SELECT_REQ: u16 = 3242;
    pub const CHAR_MASTER_LEVEL_ID_REQ: u16 = 4964;
    pub const CHAR_MASTER_LEVEL_REQ: u16 = 5876;
    pub const TPS_TRIAL_ID_REQ: u16 = 3051;
    pub const ACTIVITY_PHOTO_SHARE_REQ: u16 = 966;
    pub const PHOTOGRAPH_REQ: u16 = 1065;
    pub const ACTIVITY_TUTORIAL_REQ: u16 = 4629;
    pub const RESIN_COST_REQ: u16 = 2672;
    pub const REVIVE_PROPS_REQ: u16 = 4197;
    pub const HOMEWORLD_QUICK_EDIT_REQ: u16 = 2581;
    pub const HOMEWORLD_CONSTRUCT_BUILD_REQ: u16 = 4017;
    pub const SEEKER_DETECTOR_LOAD_REQ: u16 = 2655;
    pub const CLUE_SHOP_EXCHANGE_REQ: u16 = 5266;
    pub const GCG_MATCH_LEVEL_ID_REQ: u16 = 1066;
    pub const GCG_ARENA_SCHEDULE_ID_REQ: u16 = 5199;

    #[derive(Clone, PartialEq, Message)]
    pub struct TowerChallengeLevelIdReq {
        #[prost(uint32, tag = "8")]
        pub level_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TowerResetReq {
        #[prost(uint32, optional, tag = "1484")]
        pub red_point: Option<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TowerChallengeSelectReq {
        #[prost(uint32, tag = "10")]
        pub level_id: u32,
        #[prost(uint32, tag = "12")]
        pub tower_challenge_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatSelectReq {
        #[prost(uint32, tag = "1")]
        pub role_combat_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CharMasterLevelIdReq {
        #[prost(uint32, tag = "4")]
        pub level_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CharMasterLevelReq {
        #[prost(uint64, tag = "2")]
        pub master_level_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsTrialIdReq {
        #[prost(uint32, tag = "10")]
        pub trial_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityPhotoShareReq {
        #[prost(bool, tag = "7")]
        pub flag: bool,
        #[prost(uint32, tag = "8")]
        pub gallery_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PhotographReq {
        #[prost(uint32, tag = "12")]
        pub pos_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityTutorialReq {
        #[prost(uint32, tag = "14")]
        pub activity_id: u32,
        #[prost(uint32, repeated, tag = "15")]
        pub activity_tutorial_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ResinCostReq {
        #[prost(uint32, tag = "4")]
        pub config_id: u32,
        #[prost(int32, tag = "13")]
        pub resin_cost_type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RevivePropsReq {
        #[prost(uint64, repeated, tag = "10")]
        pub revive_props_guid_list: Vec<u64>,
        #[prost(uint64, tag = "15")]
        pub cur_avatar_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeworldQuickEditReq {
        #[prost(uint32, repeated, tag = "3")]
        pub homeworld_guid_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeworldConstructBuildReq {
        #[prost(uint64, repeated, tag = "4")]
        pub homeworld_guid_list: Vec<u64>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SeekerDetectorLoadReq {
        #[prost(uint32, tag = "4")]
        pub material_id: u32,
        #[prost(bool, tag = "15")]
        pub flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ClueShopExchangeReq {
        #[prost(uint32, tag = "14")]
        pub id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgMatchLevelIdReq {
        #[prost(uint32, tag = "7")]
        pub level_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgArenaScheduleIdReq {
        #[prost(uint32, tag = "3")]
        pub schedule_id: u32,
    }

    pub const REFRESH_BACKGROUND_AVATAR_REQ: u16 = 28755;
    pub const REFRESH_BACKGROUND_AVATAR_RSP: u16 = 9239;
    pub const GET_SET_WEAPON_LOCK_STATE_BATCH_REQ: u16 = 968;
    pub const GET_SET_WEAPON_LOCK_STATE_BATCH_RSP: u16 = 26226;
    pub const FURNITURE_MAKE_QUERY_REQ: u16 = 6987;
    pub const FURNITURE_MAKE_QUERY_RSP: u16 = 20985;
    pub const HOMEWORLD_CHANGE_REQ: u16 = 20122;
    pub const HOMEWORLD_CHANGE_RSP: u16 = 20033;
    pub const HOME_RESOURCE_TAKE_FETTER_EXP_REQ: u16 = 3637;
    pub const HOME_RESOURCE_TAKE_HOME_COIN_RSP: u16 = 28495;
    pub const GCGDS_CHANGE_CARD_BACK_REQ: u16 = 21656;
    pub const GCGDS_CHANGE_CARD_BACK_RSP: u16 = 883;
    pub const GCGDS_CHANGE_FIELD_REQ: u16 = 29281;
    pub const GCGDS_CHANGE_FIELD_RSP: u16 = 5587;
    pub const ROLE_COMBAT_GET_RENT_INFO_REQ: u16 = 5494;
    pub const ROLE_COMBAT_GET_RENT_INFO_RSP: u16 = 3653;
    pub const ROLE_COMBAT_GET_FRIEND_BRIEF_RENT_INFO_REQ: u16 = 1181;
    pub const ROLE_COMBAT_GET_FRIEND_BRIEF_RENT_INFO_RSP: u16 = 28073;
    pub const FISHES_PREPARE_REQ: u16 = 7302;
    pub const FISHES_PREPARE_RSP: u16 = 832;
    pub const GAME_MUSIC_BASIC_ID_REQ: u16 = 21416;
    pub const GAME_MUSIC_BASIC_ID_RSP: u16 = 27542;
    pub const CHAR_MASTER_PREVIEW_TRIAL_AVATAR_REQ: u16 = 28962;
    pub const CHAR_MASTER_PREVIEW_TRIAL_AVATAR_RSP: u16 = 3810;
    pub const HUNTING_V2_OFFER_REQ: u16 = 26795;
    pub const HUNTING_V2_OFFER_RSP: u16 = 6846;
    pub const GET_OP_ACTIVITY_INFO_REQ: u16 = 21587;
    pub const GET_OP_ACTIVITY_INFO_RSP: u16 = 9527;
    pub const ACTIVITY_GET_MONSTER_ID_LIST_REQ: u16 = 1356;
    pub const ACTIVITY_GET_MONSTER_ID_LIST_RSP: u16 = 384;
    pub const COOPERATE_CHALLENGE_V2_SHOW_BUFF_BAR_REQ: u16 = 22848;
    pub const COOPERATE_CHALLENGE_V2_SHOW_BUFF_BAR_RSP: u16 = 6763;
    pub const REQUEST_UNLOCK_QUEST_EVENTS_ITEM_REQ: u16 = 21030;
    pub const REQUEST_UNLOCK_QUEST_EVENTS_ITEM_RSP: u16 = 27551;
    pub const PLAYER_APPLY_MP_JOIN_REQ: u16 = 8655;
    pub const PLAYER_APPLY_MP_JOIN_RSP: u16 = 456;
    pub const GET_RECENT_MP_PLAYER_LIST_REQ: u16 = 26460;
    pub const GET_RECENT_MP_PLAYER_LIST_RSP: u16 = 1202;
    pub const COOP_SYNC_REQ: u16 = 29455;
    pub const COOP_SYNC_RSP: u16 = 21978;
    pub const DUNGEON_CHANGE_REQ: u16 = 7032;
    pub const DUNGEON_CHANGE_RSP: u16 = 4631;
    pub const DUNGEON_ENTITY_REQ: u16 = 996;
    pub const DUNGEON_ENTITY_RSP: u16 = 20812;
    pub const DUNGEON_UGC_REQ: u16 = 6738;
    pub const DUNGEON_UGC_RSP: u16 = 20817;
    pub const UGC_DUNGEON_SEARCH_REQ: u16 = 24333;
    pub const UGC_DUNGEON_SEARCH_RSP: u16 = 1997;
    pub const THEME_PARK_ZOO_DO_GACHA_REQ: u16 = 9990;
    pub const THEME_PARK_ZOO_DO_GACHA_RSP: u16 = 2985;
    pub const BEYOND_GACHA_WISH_REQ: u16 = 850;
    pub const BEYOND_GACHA_WISH_RSP: u16 = 4048;
    pub const BEYOND_COSTUME_EMOJI_SAVE_REQ: u16 = 6835;
    pub const BEYOND_COSTUME_EMOJI_SAVE_RSP: u16 = 24258;
    pub const EXPRESSION_SAVE_NOTIFY: u16 = 7972;
    pub const BEYOND_SCENE_AVATAR_COSMETIC_UPDATE_NOTIFY: u16 = 20760;
    pub const BEYOND_CREATOR_SUBSCRIBE_REQ: u16 = 8894;
    pub const BEYOND_CREATOR_SUBSCRIBE_RSP: u16 = 497;
    pub const BEYOND_GET_FRIEND_CHIP_BRIEF_REQ: u16 = 25192;
    pub const BEYOND_GET_FRIEND_CHIP_BRIEF_RSP: u16 = 29383;
    pub const BEYOND_PLAYER_SOCIAL_LIKE_REQ: u16 = 29990;
    pub const BEYOND_PLAYER_SOCIAL_LIKE_RSP: u16 = 3852;
    pub const BEYOND_SOCIAL_LIKE_READED_REQ: u16 = 21898;
    pub const BEYOND_SOCIAL_LIKE_READED_RSP: u16 = 22826;
    pub const BEYOND_GIFT_DELETE_HISTORY_REQ: u16 = 23987;
    pub const BEYOND_GIFT_DELETE_HISTORY_RSP: u16 = 27951;
    pub const BEYOND_IS_READY_REQ: u16 = 6959;
    pub const BEYOND_IS_READY_RSP: u16 = 4326;
    pub const FRIEND_RANK_PUBLIC_UPDATE_REQ: u16 = 37232;
    pub const FRIEND_RANK_PUBLIC_UPDATE_RSP: u16 = 30821;

    #[derive(Clone, PartialEq, Message)]
    pub struct RefreshBackgroundAvatarRsp {
        #[prost(map = "uint64, uint32", tag = "2")]
        pub hp_full_time_map: std::collections::HashMap<u64, u32>,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetSetWeaponLockStateBatchReq {
        #[prost(uint64, repeated, tag = "1")]
        pub equip_guid_list: Vec<u64>,
        #[prost(bool, tag = "8")]
        pub is_locked: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetSetWeaponLockStateBatchRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
        #[prost(bool, tag = "14")]
        pub is_locked: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FurnitureMakeQueryRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub furniture_make_slot_num: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeworldChangeReq {
        #[prost(uint32, tag = "2")]
        pub bgm_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeworldChangeRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeResourceTakeHomeCoinRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(message, optional, tag = "14")]
        pub home_coin: Option<HomeResource>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgdsChangeCardBackReq {
        #[prost(uint32, tag = "2")]
        pub deck_id: u32,
        #[prost(uint32, tag = "6")]
        pub card_back_id: u32,
        #[prost(bool, tag = "13")]
        pub deck_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgdsChangeCardBackRsp {
        #[prost(bool, tag = "3")]
        pub deck_flag: bool,
        #[prost(uint32, tag = "5")]
        pub deck_id: u32,
        #[prost(uint32, tag = "9")]
        pub gcg_deck_back_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgdsChangeFieldReq {
        #[prost(uint32, tag = "6")]
        pub deck_id: u32,
        #[prost(bool, tag = "7")]
        pub deck_flag: bool,
        #[prost(uint32, tag = "14")]
        pub field_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgdsChangeFieldRsp {
        #[prost(uint32, tag = "9")]
        pub deck_id: u32,
        #[prost(uint32, tag = "11")]
        pub gcg_deck_field_id: u32,
        #[prost(bool, tag = "12")]
        pub deck_flag: bool,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatGetRentInfoRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatGetFriendBriefRentInfoRsp {
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FishesPrepareReq {
        #[prost(uint32, tag = "4")]
        pub fish_pool_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FishesPrepareRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "13")]
        pub fish_pool_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameMusicBasicIdReq {
        #[prost(uint64, tag = "8")]
        pub ugc_guid: u64,
        #[prost(uint32, tag = "14")]
        pub music_basic_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GameMusicBasicIdRsp {
        #[prost(uint32, tag = "4")]
        pub music_basic_id: u32,
        #[prost(uint32, repeated, tag = "6")]
        pub game_id_list: Vec<u32>,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
        #[prost(uint64, tag = "14")]
        pub ugc_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CharMasterPreviewTrialAvatarReq {
        #[prost(uint32, tag = "4")]
        pub level_id: u32,
        #[prost(bool, tag = "12")]
        pub flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CharMasterPreviewTrialAvatarRsp {
        #[prost(uint32, tag = "1")]
        pub level_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HuntingV2OfferReq {
        #[prost(uint32, tag = "2")]
        pub tribal_id: u32,
        #[prost(uint32, tag = "6")]
        pub city_id: u32,
        #[prost(uint32, tag = "15")]
        pub config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HuntingV2OfferRsp {
        #[prost(uint32, tag = "3")]
        pub config_id: u32,
        #[prost(uint32, tag = "4")]
        pub city_id: u32,
        #[prost(uint32, tag = "10")]
        pub tribal_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct OpActivityInfo {
        #[prost(uint32, tag = "1")]
        pub end_time: u32,
        #[prost(bool, tag = "4")]
        pub is_has_change: bool,
        #[prost(uint32, tag = "7")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "9")]
        pub activity_id: u32,
        #[prost(uint32, repeated, tag = "12")]
        pub op_activity_id_list: Vec<u32>,
        #[prost(uint32, tag = "15")]
        pub begin_time: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetOpActivityInfoReq {
        #[prost(uint32, tag = "11")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetOpActivityInfoRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "6")]
        pub op_activity_info_list: Vec<OpActivityInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityGetMonsterIdListReq {
        #[prost(uint32, tag = "6")]
        pub group_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityGetMonsterIdListRsp {
        #[prost(uint32, repeated, tag = "3")]
        pub monster_id_list: Vec<u32>,
        #[prost(uint32, tag = "7")]
        pub group_id: u32,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CooperateChallengeV2ShowBuffBarRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RequestUnlockQuestEventsItemReq {
        #[prost(uint32, tag = "9")]
        pub events_id: u32,
        #[prost(uint32, repeated, tag = "11")]
        pub events_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RequestUnlockQuestEventsItemRsp {
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerApplyMpJoinReq {
        #[prost(uint32, tag = "15")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PlayerApplyMpJoinRsp {
        #[prost(uint32, tag = "2")]
        pub target_uid: u32,
        #[prost(uint32, tag = "7")]
        pub param: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GetRecentMpPlayerListRsp {
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "8")]
        pub recent_beyond_player_uid_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonCandidateLeaveRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CoopSyncRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub chapter_id: u32,
        #[prost(uint32, tag = "10")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonChangeReq {
        #[prost(uint32, tag = "6")]
        pub config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonChangeRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonEntityReq {
        #[prost(uint32, tag = "4")]
        pub entity_id: u32,
        #[prost(uint32, tag = "11")]
        pub config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonEntityRsp {
        #[prost(uint32, tag = "3")]
        pub config_id: u32,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint32, tag = "10")]
        pub entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonUgcReq {
        #[prost(uint64, tag = "6")]
        pub dungeon_guid: u64,
        #[prost(bool, tag = "14")]
        pub is_add: bool,
        #[prost(uint32, tag = "15")]
        pub room_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonUgcRsp {
        #[prost(uint32, tag = "3")]
        pub room_id: u32,
        #[prost(bool, tag = "4")]
        pub is_add: bool,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint64, tag = "13")]
        pub dungeon_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDungeonSearchReq {
        #[prost(int32, tag = "5")]
        pub starred_dungeon_room_type: i32,
        #[prost(string, tag = "12")]
        pub share_code: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDungeonSearchRsp {
        #[prost(int32, tag = "3")]
        pub starred_dungeon_room_type: i32,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ThemeParkZooDoGachaReq {
        #[prost(uint32, tag = "6")]
        pub gacha_times: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ThemeParkZooDoGachaRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "11")]
        pub do_gacha_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct IsBeyondGachaWishInfo {
        #[prost(uint32, tag = "6")]
        pub gacha_wish_id: u32,
        #[prost(bool, tag = "8")]
        pub is_beyond_gacha_wish: bool,
        #[prost(uint32, tag = "9")]
        pub wish_item_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGachaWishReq {
        #[prost(uint32, tag = "7")]
        pub wish_item_id: u32,
        #[prost(uint32, tag = "11")]
        pub wish_id: u32,
        #[prost(uint32, tag = "13")]
        pub schedule_id: u32,
        #[prost(bool, tag = "15")]
        pub wish_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGachaWishRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, tag = "5")]
        pub gacha_wish_id: u32,
        #[prost(bool, tag = "6")]
        pub wish_flag: bool,
        #[prost(uint32, tag = "9")]
        pub wish_item_id: u32,
        #[prost(message, optional, tag = "12")]
        pub gacha_wish_info: Option<IsBeyondGachaWishInfo>,
        #[prost(uint32, tag = "14")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCostumeEmojiSaveReq {
        #[prost(uint64, tag = "4")]
        pub avatar_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCostumeEmojiSaveRsp {
        #[prost(message, repeated, tag = "7")]
        pub beyond_expression_info_list: Vec<BeyondExpressionInfo>,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
        #[prost(uint64, tag = "15")]
        pub avatar_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondExpressionInfo {
        #[prost(uint32, tag = "1")]
        pub index: u32,
        #[prost(int32, tag = "2")]
        pub expression_type: i32,
        #[prost(uint32, tag = "3")]
        pub id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondSceneAvatarCosmeticUpdateNotify {
        #[prost(uint64, tag = "13")]
        pub avatar_guid: u64,
        #[prost(message, repeated, tag = "14")]
        pub beyond_expression_info_list: Vec<BeyondExpressionInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ExpressionSaveNotify {
        #[prost(uint64, tag = "2")]
        pub avatar_guid: u64,
        #[prost(uint32, tag = "7")]
        pub player_uid: u32,
        #[prost(message, repeated, tag = "10")]
        pub beyond_expression_info_list: Vec<BeyondExpressionInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCreatorSubscribeReq {
        #[prost(uint32, tag = "15")]
        pub level: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCreatorSubscribeRsp {
        #[prost(bool, tag = "1")]
        pub creator_subscribe_flag: bool,
        #[prost(int32, tag = "7")]
        pub retcode: i32,
        #[prost(uint32, tag = "10")]
        pub level: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGetFriendChipBriefReq {
        #[prost(uint32, tag = "2")]
        pub param: u32,
        #[prost(uint64, tag = "9")]
        pub level_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGetFriendChipBriefRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint64, tag = "8")]
        pub level_guid: u64,
        #[prost(uint32, tag = "13")]
        pub param: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondPlayerSocialLikeReq {
        #[prost(uint32, tag = "14")]
        pub like_id: u32,
        #[prost(uint32, tag = "15")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondPlayerSocialLikeRsp {
        #[prost(uint32, tag = "9")]
        pub target_uid: u32,
        #[prost(int64, tag = "12")]
        pub social_like_timestamp: i64,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
        #[prost(uint32, tag = "15")]
        pub social_like_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondSocialInfo {
        #[prost(uint32, tag = "1")]
        pub to_uid: u32,
        #[prost(uint32, tag = "2")]
        pub beyond_group_id: u32,
        #[prost(uint32, tag = "3")]
        pub beyond_config_id: u32,
        #[prost(uint32, tag = "4")]
        pub beyond_entry_id: u32,
        #[prost(uint32, tag = "5")]
        pub beyond_type_id: u32,
        #[prost(uint32, tag = "6")]
        pub day_index: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondSocialLikeReadedReq {
        #[prost(message, repeated, tag = "3")]
        pub beyond_social_info_list: Vec<BeyondSocialInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondSocialLikeReadedRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGiftDeleteHistoryReq {
        #[prost(bool, tag = "1")]
        pub gift_history_flag: bool,
        #[prost(string, tag = "15")]
        pub transaction: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondGiftDeleteHistoryRsp {
        #[prost(string, tag = "3")]
        pub transaction: String,
        #[prost(bool, tag = "10")]
        pub gift_history_flag: bool,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondIsReadyReq {
        #[prost(uint32, tag = "3")]
        pub config_id: u32,
        #[prost(bool, tag = "9")]
        pub is_ready: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondIsReadyRsp {
        #[prost(uint32, tag = "5")]
        pub config_id: u32,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(bool, tag = "11")]
        pub is_ready: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FriendRankPublicUpdateReq {
        #[prost(uint32, tag = "2")]
        pub rank_id: u32,
        #[prost(bool, tag = "4")]
        pub is_on: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FriendRankPublicUpdateRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(bool, tag = "3")]
        pub is_on: bool,
        #[prost(uint32, tag = "15")]
        pub rank_id: u32,
    }

    pub const GET_COMPOUND_DATA_REQ: u16 = 22163;
    pub const GET_COMPOUND_DATA_RSP: u16 = 5825;
    #[derive(Clone, PartialEq, Message)]
    pub struct GetCompoundDataReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct GetCompoundDataRsp {
        #[prost(uint32, repeated, tag = "3")]
        pub unlock_compound_list: Vec<u32>,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "15")]
        pub compound_que_data_list: Vec<super::basic_features::CompoundQueueData>,
    }

    pub const FURNITURE_MAKE_START_BATCH_REQ: u16 = 6692;
    pub const FURNITURE_MAKE_REFRESH_SLOT_RSP: u16 = 6344;
    #[derive(Clone, PartialEq, Message)]
    pub struct FurnitureMakeStartInfo {
        #[prost(uint32, tag = "7")]
        pub make_id: u32,
        #[prost(uint32, tag = "12")]
        pub avatar_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FurnitureMakeStartBatchReq {
        #[prost(message, repeated, tag = "2")]
        pub info_list: Vec<FurnitureMakeStartInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FurnitureMakeDataEntry {
        #[prost(fixed32, tag = "1")]
        pub begin_time: u32,
        #[prost(fixed32, tag = "4")]
        pub accelerate_time: u32,
        #[prost(uint32, tag = "5")]
        pub index: u32,
        #[prost(uint32, tag = "8")]
        pub dur_time: u32,
        #[prost(uint32, tag = "10")]
        pub make_id: u32,
        #[prost(uint32, tag = "12")]
        pub avatar_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FurnitureMakeSlotInfo {
        #[prost(message, repeated, tag = "3")]
        pub furniture_make_data_list: Vec<FurnitureMakeDataEntry>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FurnitureMakeRefreshSlotRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(message, optional, tag = "5")]
        pub furniture_make_slot: Option<FurnitureMakeSlotInfo>,
    }

    pub const EDITMODE_SETUP_REQ: u16 = 24686;
    pub const EDITMODE_SETUP_RSP: u16 = 27764;
    #[derive(Clone, PartialEq, Message)]
    pub struct EditmodeSetupReq {
        #[prost(uint32, tag = "3")]
        pub config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct EditmodeSetupRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "5")]
        pub config_id: u32,
    }

    pub const GADGET_TREE_REQ: u16 = 7615;
    pub const CUSTOM_GADGET_SUBMIT_RSP: u16 = 8751;
    pub const GADGET_CUSTOM_TREE_INFO_NOTIFY: u16 = 25402;
    #[derive(Clone, PartialEq, Message)]
    pub struct CustomCommonNodeInfo {
        #[prost(int32, tag = "1")]
        pub parent_index: i32,
        #[prost(uint32, tag = "2")]
        pub config_id: u32,
        #[prost(string, tag = "3")]
        pub slot_identifier: String,
        #[prost(int32, repeated, tag = "4")]
        pub param_list: Vec<i32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CustomGadgetTreeInfo {
        #[prost(message, repeated, tag = "1")]
        pub node_list: Vec<CustomCommonNodeInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GadgetTreeReq {
        #[prost(message, optional, tag = "2")]
        pub custom_gadget_tree_info: Option<CustomGadgetTreeInfo>,
        #[prost(uint32, tag = "11")]
        pub entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CustomGadgetSubmitRsp {
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GadgetCustomTreeInfoNotify {
        #[prost(uint32, tag = "5")]
        pub gadget_entity_id: u32,
        #[prost(message, optional, tag = "10")]
        pub custom_gadget_tree_info: Option<CustomGadgetTreeInfo>,
    }

    pub const SEEKER_MARK_REQ: u16 = 3515;
    pub const SEEKER_MARK_RSP: u16 = 9193;
    pub const SEEKER_MARK_NOTIFY: u16 = 2714;
    #[derive(Clone, PartialEq, Message)]
    pub struct SeekerMarkReq {
        #[prost(uint32, tag = "4")]
        pub material_id: u32,
        #[prost(uint32, tag = "10")]
        pub entity_id: u32,
        #[prost(bool, tag = "11")]
        pub flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SeekerMarkRsp {
        #[prost(uint32, tag = "3")]
        pub material_id: u32,
        #[prost(bool, tag = "6")]
        pub flag: bool,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SeekerMarkNotify {
        #[prost(uint32, tag = "15")]
        pub material_id: u32,
    }

    pub const STAGE_RESULT_CASE_REQ: u16 = 726;
    pub const STAGE_RESULT_CASE_RSP: u16 = 22025;
    #[derive(Clone, PartialEq, Message)]
    pub struct StageResultCaseReq {
        #[prost(bool, tag = "4")]
        pub flag: bool,
        #[prost(message, optional, tag = "6")]
        pub mark_pos: Option<super::SceneVector>,
        #[prost(uint32, tag = "8")]
        pub material_id: u32,
        #[prost(bool, tag = "9")]
        pub is_succ: bool,
        #[prost(uint32, tag = "10")]
        pub detector_mark_id: u32,
        #[prost(uint32, tag = "12")]
        pub gadget_entity_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct StageResultCaseRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
    }

    pub const ADVENTURER_STATUE_THROW_DRIFT_BOTTLE_REQ: u16 = 21307;
    pub const GET_ADVENTURER_STATUE_THROW_DRIFT_BOTTLE_RSP: u16 = 1131;
    #[derive(Clone, PartialEq, Message)]
    pub struct AdventurerStatueThrowDriftBottleReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct GetAdventurerStatueThrowDriftBottleRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const ADVENTURER_STATUE_DRIFT_BOTTLE_REPLY_REQ: u16 = 5297;
    pub const ADVSTATUE_REPLYSUC_RSP: u16 = 5929;
    #[derive(Clone, PartialEq, Message)]
    pub struct AdventurerStatueDriftBottleReplyReq {
        #[prost(fixed64, tag = "5")]
        pub guid: u64,
        #[prost(uint32, tag = "6")]
        pub sticker_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AdvstatueReplysucRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const CURATORIUM_STAFF_PICK_REQ: u16 = 7362;
    pub const CURATORIUM_STAFF_PICK_RSP: u16 = 6517;
    #[derive(Clone, PartialEq, Message)]
    pub struct CuratoriumStaffPickReq {
        #[prost(uint64, tag = "2")]
        pub target_weapon_guid: u64,
        #[prost(uint32, tag = "5")]
        pub staff_pick_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CuratoriumStaffPickRsp {
        #[prost(uint32, repeated, tag = "7")]
        pub awaken_point_id_list: Vec<u32>,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(uint64, tag = "12")]
        pub target_weapon_guid: u64,
        #[prost(map = "uint32, uint32", tag = "15")]
        pub awaken_point_equip_value_map: std::collections::HashMap<u32, u32>,
    }

    pub const TEAM_SELECT_AVATAR_GUID_REQ: u16 = 9629;
    pub const TEAM_REFRESH_AVATAR_GUID_RSP: u16 = 23260;
    #[derive(Clone, PartialEq, Message)]
    pub struct TeamSelectAvatarGuidReq {
        #[prost(uint64, repeated, tag = "10")]
        pub avatar_guid_list: Vec<u64>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TeamRefreshAvatarGuidRsp {
        #[prost(uint64, repeated, tag = "3")]
        pub avatar_team_guid_list: Vec<u64>,
        #[prost(uint64, tag = "5")]
        pub cur_avatar_guid: u64,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const COSTUME_CREATE_REQ: u16 = 22123;
    pub const BEYOND_COSTUME_POST_INFO_UPDATE_RSP: u16 = 7150;
    #[derive(Clone, PartialEq, Message)]
    pub struct CostumeCreateReq {
        #[prost(uint32, tag = "2")]
        pub costume_entry_id: u32,
        #[prost(uint32, tag = "3")]
        pub avatar_id: u32,
        #[prost(string, tag = "5")]
        pub avatar_name: String,
        #[prost(uint32, tag = "8")]
        pub config_id: u32,
        #[prost(uint32, tag = "9")]
        pub costume_id: u32,
        #[prost(uint32, tag = "15")]
        pub costume_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCostumePostInfoUpdateRsp {
        #[prost(uint32, tag = "9")]
        pub costume_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const COSTUME_WALL_REQ: u16 = 21923;
    pub const BEYOND_COSTUME_SET_DISPLAY_RSP: u16 = 206;
    #[derive(Clone, PartialEq, Message)]
    pub struct CostumeWallReq {
        #[prost(bool, tag = "2")]
        pub costume_flag: bool,
        #[prost(bool, tag = "6")]
        pub opt_flag: bool,
        #[prost(bool, tag = "8")]
        pub flag: bool,
        #[prost(bool, tag = "14")]
        pub state_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCostumeSetDisplayRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
    }

    pub const LOCKED_UNLOCK_REQ: u16 = 20994;
    pub const LOCKED_UNLOCK_RSP: u16 = 8146;
    #[derive(Clone, PartialEq, Message)]
    pub struct LockedUnlockReq {
        #[prost(uint32, tag = "7")]
        pub config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LockedUnlockRsp {
        #[prost(uint32, tag = "3")]
        pub config_id: u32,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }

    pub const REMOVE_MUTELIST_REQ: u16 = 26551;
    pub const REMOVE_MUTELIST_RSP: u16 = 4430;
    #[derive(Clone, PartialEq, Message)]
    pub struct RemoveMutelistReq {
        #[prost(uint32, tag = "3")]
        pub target_uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RemoveMutelistRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "6")]
        pub target_uid: u32,
    }

    pub const LAN_V5_GREETING_CARD_SET_COMMUNITY_CARD_LIKED_REQ: u16 = 3089;
    pub const LAN_V5_GREETING_CARD_SET_COMMUNITY_CARD_LIKED_RSP: u16 = 15;
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV5GreetingCardSetCommunityCardLikedReq {
        #[prost(uint64, tag = "1")]
        pub ugc_guid: u64,
        #[prost(uint32, tag = "3")]
        pub ugc_type: u32,
        #[prost(bool, tag = "5")]
        pub greeting_community_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV5GreetingCardSetCommunityCardLikedRsp {
        #[prost(uint32, tag = "1")]
        pub ugc_type: u32,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(bool, tag = "6")]
        pub greeting_community_flag: bool,
        #[prost(uint64, tag = "11")]
        pub ugc_guid: u64,
    }

    pub const LAN_V5_GREETING_CARD_GET_RECEIVED_BRIEF_REQ: u16 = 22773;
    pub const LAN_V5_GREETING_CARD_GET_RECEIVED_CARD_BRIEF_RSP: u16 = 7557;
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV5GreetingCardGetReceivedBriefReq {
        #[prost(uint64, repeated, tag = "7")]
        pub greeting_id_list: Vec<u64>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV5GreetingCardGetReceivedCardBriefRsp {
        #[prost(uint64, repeated, tag = "5")]
        pub greeting_id_list: Vec<u64>,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const LAN_V5_GREETING_CARD_GET_STAMP_VALUE_REQ: u16 = 27434;
    pub const LAN_V5_GREETING_CARD_GET_STAMP_VALUE_RSP: u16 = 22798;
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV5GreetingCardGetStampValueReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV5GreetingCardGetStampValueRsp {
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const LAN_V6_CARD_LIKE_REQ: u16 = 29537;
    pub const LAN_V6_SELECT_RSP: u16 = 4115;
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV6CardLikeReq {
        #[prost(fixed64, tag = "2")]
        pub lan_v6_card_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV6SelectRsp {
        #[prost(fixed64, tag = "1")]
        pub lan_v6_card_guid: u64,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    pub const LAN_V6_CARD_CREATE_REQ: u16 = 22230;
    pub const LAN_V6_RSP: u16 = 2474;
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV6CardCreateReq {
        #[prost(message, optional, tag = "1")]
        pub rot: Option<super::SceneVector>,
        #[prost(message, optional, tag = "9")]
        pub pos: Option<super::SceneVector>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LanV6Rsp {
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const IS_GCG_SERVER_SETTING_REQ: u16 = 28725;
    pub const GCG_SERVER_SETTING_UPDATE_RSP: u16 = 28882;
    pub const GCG_SERVER_SETTING_UPDATE_NOTIFY: u16 = 1114;
    #[derive(Clone, PartialEq, Message)]
    pub struct IsGcgServerSettingReq {
        #[prost(bool, tag = "15")]
        pub is_gcg_server_setting: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgServerSettingUpdateRsp {
        #[prost(bool, tag = "2")]
        pub is_gcg_server_setting: bool,
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgServerSettingUpdateNotify {
        #[prost(bool, tag = "5")]
        pub is_gcg_server_setting: bool,
    }

    pub const GCG_CLEAR_REQ: u16 = 29456;
    pub const GCG_START_CHALLENGE_RSP: u16 = 29759;
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgClearReq {
        #[prost(uint32, tag = "4")]
        pub level_id: u32,
        #[prost(uint32, tag = "10")]
        pub config_id: u32,
        #[prost(int32, tag = "13")]
        pub level_type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgStartChallengeRsp {
        #[prost(uint32, tag = "2")]
        pub config_id: u32,
        #[prost(uint32, tag = "4")]
        pub level_id: u32,
        #[prost(int32, tag = "7")]
        pub level_type: i32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const GCG_SCHEDULE_ID_REQ: u16 = 29937;
    pub const GCG_SCHEDULE_ID_RSP: u16 = 952;
    #[derive(Clone, PartialEq, Message)]
    pub struct ArenaCharacterCardInfo {
        #[prost(bool, tag = "5")]
        pub character_card_flag: bool,
        #[prost(uint32, repeated, tag = "6")]
        pub character_card_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "7")]
        pub card_list: Vec<u32>,
        #[prost(string, tag = "8")]
        pub name: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgScheduleIdReq {
        #[prost(uint32, tag = "15")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgScheduleIdRsp {
        #[prost(message, optional, tag = "2")]
        pub arena_character_card_info: Option<ArenaCharacterCardInfo>,
        #[prost(uint32, tag = "11")]
        pub schedule_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const GCG_EDIT_DECK_ID_REQ: u16 = 7095;
    pub const DECK_REFRESH_GCG_ID_RSP: u16 = 4258;
    pub const GCG_CURRENT_DECK_CHANGE_NOTIFY: u16 = 5679;
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgEditDeckIdReq {
        #[prost(uint32, tag = "15")]
        pub deck_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DeckRefreshGcgIdRsp {
        #[prost(uint32, tag = "3")]
        pub deck_id: u32,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgCurrentDeckChangeNotify {
        #[prost(uint32, tag = "10")]
        pub deck_id: u32,
    }

    pub const GCG_SHARE_CODE_PRE_CHECK_REQ: u16 = 2678;
    pub const GCG_SHARE_CODE_PRE_CHECK_RSP: u16 = 234;
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgShareCodePreCheckReq {
        #[prost(string, tag = "2")]
        pub code: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgShareCodePreCheckRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(string, tag = "12")]
        pub code: String,
    }

    pub const INSTRUMENTAL_ENSEMBLE_REQ: u16 = 23788;
    pub const INSTRUMENTAL_ENSEMBLE_RSP: u16 = 4085;
    pub const INSTRUMENTAL_ENSEMBLE_NOTIFY: u16 = 7144;
    #[derive(Clone, PartialEq, Message)]
    pub struct InstrumentalEnsembleReq {
        #[prost(uint32, tag = "3")]
        pub instrumental_ensemble_type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct InstrumentalEnsembleRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub instrumental_ensemble_type: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct InstrumentalEnsembleNotify {
        #[prost(uint32, tag = "4")]
        pub bgm_id: u32,
        #[prost(uint32, tag = "8")]
        pub instrumental_ensemble_type: u32,
    }

    pub const CODEX_QUEST_REQ: u16 = 27976;
    pub const QUESTFOCUS_RSP: u16 = 22569;
    pub const QUEST_FOCUS_MODE_NOTIFY: u16 = 29329;
    #[derive(Clone, PartialEq, Message)]
    pub struct CodexQuestReq {
        #[prost(uint32, tag = "15")]
        pub parent_quest_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestfocusRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub parent_quest_id: u32,
        #[prost(uint32, repeated, tag = "12")]
        pub quest_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestFocusModeNotify {
        #[prost(bool, tag = "6")]
        pub is_focus_mode: bool,
        #[prost(uint32, repeated, tag = "8")]
        pub focus_mode_id_list: Vec<u32>,
        #[prost(uint32, tag = "9")]
        pub focus_mode_id: u32,
        #[prost(uint32, repeated, tag = "14")]
        pub focused_parent_quest_id_list: Vec<u32>,
    }

    pub const TRIAL_REQ: u16 = 27537;
    pub const MIST_TRIAL_GET_CHALLENGE_MISSION_RSP: u16 = 9509;
    #[derive(Clone, PartialEq, Message)]
    pub struct MistTrialMissionInfo {
        #[prost(uint32, tag = "1")]
        pub param: u32,
        #[prost(uint32, tag = "6")]
        pub watcher_list_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TrialReq {
        #[prost(uint32, tag = "5")]
        pub trial_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MistTrialGetChallengeMissionRsp {
        #[prost(uint32, tag = "8")]
        pub trial_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "12")]
        pub mission_info_list: Vec<MistTrialMissionInfo>,
    }

    pub const ACTIVITY_LEYLINE_QUIT_LLC_REQ: u16 = 6059;
    pub const ACTIVITY_LEYLINE_QUIT_RSP: u16 = 5453;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityLeylinecQuitLlcReq {
        #[prost(uint32, repeated, tag = "4")]
        pub config_id_list: Vec<u32>,
        #[prost(bool, tag = "7")]
        pub activity_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityLeylinecQuitRsp {
        #[prost(uint32, tag = "5")]
        pub leylinec_entry_id: u32,
        #[prost(uint32, tag = "8")]
        pub leylinec_config_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const EFFIGY_V6_CHALLENGE_REQ: u16 = 25842;
    pub const EFFIGY_V6_CHALLENGE_BUFF_SELECT_RSP: u16 = 23519;
    #[derive(Clone, PartialEq, Message)]
    pub struct EffigyV6ChallengeReq {
        #[prost(bool, tag = "4")]
        pub v6_challenge_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct EffigyV6ChallengeBuffSelectRsp {
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(bool, tag = "9")]
        pub v6_challenge_flag: bool,
    }

    pub const ACTIVITY_AQUARIUM_UPGRADE_REQ: u16 = 7833;
    pub const AQUARIUM_TECH_UNLOCKED_RSP: u16 = 101;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityAquariumUpgradeReq {
        #[prost(uint32, tag = "8")]
        pub aquarium_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AquariumTechUnlockedRsp {
        #[prost(uint32, tag = "1")]
        pub aquarium_id: u32,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    pub const AQUARIUM_REQ: u16 = 24339;
    pub const AQUARIUM_TASK_FINISHED_RSP: u16 = 2751;
    #[derive(Clone, PartialEq, Message)]
    pub struct AquariumReq {
        #[prost(uint32, tag = "11")]
        pub aquarium_diving_task_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AquariumTaskFinishedRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub aquarium_diving_task_id: u32,
    }

    pub const ACTIVITY_THEMEPARK_DEPLOY_REQ: u16 = 3007;
    pub const THEME_PARK_SIM_DEPLOY_EMPLOYEE_RSP: u16 = 4797;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActivityThemeparkDeployReq {
        #[prost(uint32, tag = "12")]
        pub theme_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ThemeParkSimDeployEmployeeRsp {
        #[prost(uint32, tag = "7")]
        pub theme_id: u32,
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    pub const AUTO_CHESS_EQUIP_REQ: u16 = 6613;
    pub const AUTO_CHESS_IN_LEVEL_WEAR_EQUIP_RSP: u16 = 3709;
    #[derive(Clone, PartialEq, Message)]
    pub struct AutoChessEquipReq {
        #[prost(uint64, tag = "3")]
        pub equip_guid: u64,
        #[prost(uint64, tag = "6")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AutoChessInLevelWearEquipRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint64, tag = "4")]
        pub equip_guid: u64,
        #[prost(uint32, tag = "13")]
        pub auto_chess_chess_id: u32,
    }

    pub const UGC_DUNGEON_DEPLOY_REQ: u16 = 25849;
    pub const SAVE_UGC_DUNGEON_DEPLOYMENT_RSP: u16 = 4741;
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcDungeonDeployReq {
        #[prost(uint64, tag = "6")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SaveUgcDungeonDeploymentRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
    }

    pub const DROP_HINT_NOTIFY: u16 = 2473;
    #[derive(Clone, PartialEq, Message)]
    pub struct DropHintNotify {
        #[prost(uint32, tag = "4")]
        pub entity_id: u32,
        #[prost(bool, tag = "7")]
        pub suppress_visual: bool,
        #[prost(uint32, repeated, tag = "8")]
        pub item_id_list: Vec<u32>,
        #[prost(message, optional, tag = "11")]
        pub rotation: Option<super::SceneVector>,
        #[prost(message, optional, tag = "12")]
        pub position: Option<super::SceneVector>,
    }

    pub const ENTER_TPS_SHOOTING_RANGE_REQ: u16 = 30986;
    pub const SNEZHNAYA_BOOK_DATA_UPDATE_NOTIFY: u16 = 26192;
    #[derive(Clone, PartialEq, Message)]
    pub struct EnterTpsShootingRangeReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct SnezhnayaBookData {
        #[prost(bool, tag = "1")]
        pub flag: bool,
        #[prost(uint32, tag = "4")]
        pub snezhnaya_entry_id: u32,
        #[prost(uint32, tag = "7")]
        pub snezhnaya_group_id: u32,
        #[prost(uint32, tag = "15")]
        pub snezhnaya_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SnezhnayaBookDataUpdateNotify {
        #[prost(message, repeated, tag = "11")]
        pub snezhnaya_book_data_list: Vec<SnezhnayaBookData>,
    }

    pub const TPS_DEFENSE_SELECT_REQ: u16 = 6251;
    pub const RET_TPS_DEFENSE_PARAM_INVALID: i32 = 14951;
    pub const RET_TPS_DEFENSE_LEVEL_NOT_FOUND: i32 = 14952;
    pub const RET_TPS_DEFENSE_NOT_IN_DUNGEON: i32 = 14954;
    pub const RET_TPS_DEFENSE_TRAP_NOT_ALLOWED: i32 = 14957;
    pub const RET_TPS_DEFENSE_GRID_OCCUPIED: i32 = 14958;
    pub const RET_TPS_DEFENSE_GRID_EMPTY: i32 = 14959;
    pub const TPS_DEFENSE_DUNGEON_INFO_UPDATE_NOTIFY: u16 = 20585;
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsDefenseSelectReq {
        #[prost(uint32, repeated, tag = "1")]
        pub tps_defense_id_list: Vec<u32>,
        #[prost(uint32, tag = "7")]
        pub level_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsDefenseDungeonInfoUpdateNotify {
        #[prost(uint32, repeated, tag = "10")]
        pub tps_defense_id_list: Vec<u32>,
    }

    pub const TPS_DEFENSE_PLACE_REQ: u16 = 9888;
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsDefensePlaceReq {
        #[prost(message, optional, tag = "2")]
        pub rot: Option<super::SceneVector>,
        #[prost(uint32, tag = "3")]
        pub defense_id: u32,
        #[prost(uint32, tag = "11")]
        pub grid_index: u32,
    }

    pub const TPS_DEFENSE_BUILD_REQ: u16 = 27504;
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsDefenseBuildReq {
        #[prost(uint32, tag = "6")]
        pub grid_index: u32,
    }

    pub const TPS_LEVEL_ID_REQ: u16 = 36691;
    #[derive(Clone, PartialEq, Message)]
    pub struct TpsLevelIdReq {
        #[prost(uint32, tag = "7")]
        pub level_id: u32,
        #[prost(uint64, repeated, tag = "8")]
        pub tps_guid_list: Vec<u64>,
    }

    pub const MERCENARIES_RANK_REQ: u16 = 36455;
    #[derive(Clone, PartialEq, Message)]
    pub struct MercenariesRankReq {
        #[prost(uint32, tag = "5")]
        pub rank_id: u32,
        #[prost(uint32, tag = "7")]
        pub uid: u32,
    }

    pub const ACTOR_TPS_MOVE_REQ: u16 = 23405;
    pub const ACTOR_TPS_MOVE_AIMING_STANCE_REQ: u16 = 29752;
    #[derive(Clone, PartialEq, Message)]
    pub struct ActorTpsMoveReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct ActorTpsMoveAimingStanceReq {}

    pub const COVER_POINT_TELEPORT_REQ: u16 = 1012;
    #[derive(Clone, PartialEq, Message)]
    pub struct CoverPointTeleportReq {}

    pub const SHOOTING_LEVEL_ID_REQ: u16 = 23898;
    pub const SHOOTING_SETTLE_REQ: u16 = 2497;
    pub const SHOOTING_BRIEF_RSP: u16 = 26741;
    #[derive(Clone, PartialEq, Message)]
    pub struct ShootingLevelIdReq {
        #[prost(bool, tag = "3")]
        pub shooting_level_flag: bool,
        #[prost(uint32, tag = "8")]
        pub level_id: u32,
        #[prost(uint32, tag = "14")]
        pub shooting_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ShootingSettleReq {
        #[prost(uint32, tag = "3")]
        pub uid: u32,
        #[prost(uint32, tag = "5")]
        pub level_id: u32,
        #[prost(uint32, tag = "13")]
        pub shooting_config_id: u32,
        #[prost(int32, tag = "14")]
        pub r#type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ShootingBriefRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const ROLE_COMBAT_SELECT_TEAM_REQ: u16 = 21327;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatSelectTeamReq {
        #[prost(uint32, repeated, tag = "12")]
        pub combat_team_id_list: Vec<u32>,
    }

    pub const ROLE_COMBAT_INDEX_REQ: u16 = 6946;
    pub const ROLE_COMBAT_OPTION_RSP: u16 = 9910;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatIndexReq {
        #[prost(uint32, tag = "5")]
        pub combat_index_id: u32,
        #[prost(uint32, tag = "9")]
        pub index: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatOptionRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
    }

    pub const ROLE_COMBAT_SELECT_TAROT_REQ: u16 = 20063;
    pub const ROLE_COMBAT_SET_TAROT_WISH_RSP: u16 = 9592;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatSelectTarotReq {
        #[prost(uint32, tag = "6")]
        pub combat_tarot_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatSetTarotWishRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }

    pub const ROLE_COMBAT_EXCHANGE_TAROT_REQ: u16 = 8684;
    pub const ROLE_COMBAT_TAROT_EXCHANGE_INVITE_REPLY_RSP: u16 = 2874;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatExchangeTarotReq {
        #[prost(uint32, tag = "1")]
        pub exchange_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatTarotExchangeInviteReplyRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }

    pub const ROLE_COMBAT_TAROT_CODEX_REQ: u16 = 8812;
    pub const ROLE_COMBAT_GET_TAROT_EXCHANGE_RECORD_RSP: u16 = 8668;
    pub const ROLE_COMBAT_RESTART_STAGE_REQ: u16 = 5784;
    pub const ROLE_COMBAT_RESET_RSP: u16 = 8625;
    pub const ROLE_COMBAT_SETTLE_REQ: u16 = 2101;
    pub const ROLE_COMBAT_STATUS_RSP: u16 = 28572;
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatSettleReq {}
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatGetTarotExchangeRecordRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatResetRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "4")]
        pub role_combat_id_list: Vec<u32>,
        #[prost(uint32, tag = "6")]
        pub difficulty_id: u32,
        #[prost(uint32, tag = "8")]
        pub role_combat_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoleCombatStatusRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const TOWER_CHALLENGE_REQ: u16 = 22012;
    pub const TOWER_CHALLENGE_START_FLOOR_UPDATE_RSP: u16 = 3784;
    #[derive(Clone, PartialEq, Message)]
    pub struct TowerChallengeStartFloorUpdateRsp {
        #[prost(uint32, tag = "8")]
        pub level_id: u32,
        #[prost(int32, tag = "15")]
        pub retcode: i32,
    }

    pub const TOWER_CHALLENGE_REMAKE_REQ: u16 = 9903;
    pub const TOWER_FINISH_LEVEL_SETTLE_RSP: u16 = 1055;
    pub const TOWER_EXIT_REQ: u16 = 23881;
    pub const TOWER_RESET_RSP: u16 = 8170;
    #[derive(Clone, PartialEq, Message)]
    pub struct TowerFinishLevelSettleRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "12")]
        pub level_settle_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TowerExitReq {
        #[prost(bool, tag = "8")]
        pub tower_exit_flag: bool,
        #[prost(bool, tag = "14")]
        pub is_restart_floor: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TowerResetRsp {
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const LEY_LINE_CHALLENGE_QUIT_REQ: u16 = 22358;
    pub const LEY_LINE_CHALLENGE_RSP: u16 = 8647;
    #[derive(Clone, PartialEq, Message)]
    pub struct LeyLineChallengeRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }

    pub const GCG_SHARE_CODE_REQ: u16 = 21200;
    pub const GCG_SHARE_CODE_RSP: u16 = 22911;
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgShareCodeReq {
        #[prost(string, tag = "14")]
        pub code: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgShareCodeRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(string, tag = "12")]
        pub code: String,
    }

    pub const GCG_START_REQ: u16 = 26002;
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgStartReq {
        #[prost(uint32, tag = "10")]
        pub schedule_id: u32,
        #[prost(uint32, tag = "15")]
        pub deck_id: u32,
    }

    pub const GCG_ARENA_REQ: u16 = 7627;
    pub const GCG_ARENA_CHALLENGE_START_RSP: u16 = 25634;
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgArenaChallengeStartRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }

    pub const GCG_SETTLE_REQ: u16 = 22297;
    pub const GCG_SETTLE_RSP: u16 = 29984;
    #[derive(Clone, PartialEq, Message)]
    pub struct GcgSettleRsp {
        #[prost(uint32, tag = "6")]
        pub close_time: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const WATCH_PERMIT_REQ: u16 = 24841;
    pub const WATCH_PERMIT_RSP: u16 = 20660;
    #[derive(Clone, PartialEq, Message)]
    pub struct WatchPermitReq {
        #[prost(bool, tag = "9")]
        pub gcg_flag: bool,
        #[prost(bool, tag = "13")]
        pub gcg_state_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WatchPermitRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(bool, tag = "10")]
        pub gcg_state_flag: bool,
        #[prost(bool, tag = "11")]
        pub gcg_flag: bool,
    }

    pub const HOME_SCENE_LOADED_REQ: u16 = 26685;
    pub const HOMEWORLD_DIRTY_REQ: u16 = 1536;
    pub const HOMEWORLD_UNLOCK_RSP: u16 = 26717;
    #[derive(Clone, PartialEq, Message)]
    pub struct HomeworldUnlockRsp {
        #[prost(uint32, repeated, tag = "10")]
        pub home_world_bgm_id_list: Vec<u32>,
    }

    pub const CAMERA_SCENE_REQ: u16 = 8001;
    pub const PHOTO_SETTLE_REQ: u16 = 21153;
    pub const EXPLOREPHOTO_RSP: u16 = 1544;
    #[derive(Clone, PartialEq, Message)]
    pub struct CameraSceneReq {
        #[prost(bool, tag = "12")]
        pub camera_scene_flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PhotoSettleReq {
        #[prost(bool, tag = "1")]
        pub is_success: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ExplorephotoRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const INTEE_VEHICLESUMMON_UNLOCK_REQ: u16 = 6794;
    #[derive(Clone, PartialEq, Message)]
    pub struct InteeVehiclesummonUnlockReq {
        #[prost(uint32, tag = "10")]
        pub point_id: u32,
        #[prost(uint32, tag = "11")]
        pub scene_id: u32,
    }

    pub const CHEST_INTERACT_REQ: u16 = 9916;
    pub const APPLY_OPEN_CHEST_REWARD_FROM_SUCCESSFUL_RSP: u16 = 24377;
    pub const GADGET_CREATE_REQ: u16 = 28311;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChestInteractReq {
        #[prost(fixed64, tag = "5")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ApplyOpenChestRewardFromSuccessfulRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GadgetCreateReq {
        #[prost(uint32, tag = "5")]
        pub param: u32,
    }

    pub const TO_THE_MOON_ADD_OBSTACLE_REQ: u16 = 6150;
    pub const TO_THE_MOON_REMOVE_OBSTACLE_REQ: u16 = 6160;
    pub const TO_THE_MOON_OBSTACLES_MODIFY_NOTIFY: u16 = 6169;
    #[derive(Clone, PartialEq, Message)]
    pub struct ToTheMoonAddObstacleReq {
        #[prost(int32, tag = "7")]
        pub query_id: i32,
        #[prost(uint32, tag = "9")]
        pub scene_id: u32,
        #[prost(bool, tag = "11")]
        pub use_edge: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ToTheMoonRemoveObstacleReq {
        #[prost(uint32, tag = "2")]
        pub scene_id: u32,
        #[prost(int32, tag = "5")]
        pub query_id: i32,
        #[prost(int32, tag = "11")]
        pub handle: i32,
    }

    pub const BEYOND_AVATAR_CREATE_REQ: u16 = 5411;
    pub const BEYOND_CREATE_AVATAR_COMMON_CHECK_RSP: u16 = 2646;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondAvatarCreateReq {
        #[prost(uint32, tag = "5")]
        pub trader_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondCreateAvatarCommonCheckRsp {
        #[prost(uint32, tag = "1")]
        pub trader_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }

    pub const COSTUME_SELECT_REQ: u16 = 27965;
    pub const BEYOND_CHANGE_RSP: u16 = 3729;
    #[derive(Clone, PartialEq, Message)]
    pub struct CostumeSelectReq {
        #[prost(uint32, tag = "3")]
        pub costume_config_id: u32,
        #[prost(uint32, tag = "11")]
        pub costume_id: u32,
        #[prost(uint64, tag = "15")]
        pub avatar_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondChangeRsp {
        #[prost(uint64, tag = "10")]
        pub guid: u64,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const BEYOND_HALL_DEPLOY_REQ: u16 = 26134;
    pub const BEYOND_HALL_DEPLOY_NOTIFY: u16 = 27513;
    pub const BEYOND_BGM_ID_REQ: u16 = 913;
    pub const BEYOND_HALL_CHANGE_BGM_ALT_RSP: u16 = 1416;
    pub const BEYOND_PROFILE_SELECT_REQ: u16 = 670;
    pub const BEYOND_SYNC_RSP: u16 = 2042;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallDeployNotify {
        #[prost(uint32, tag = "13")]
        pub scene_id: u32,
        #[prost(bool, tag = "14")]
        pub is_open: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondBgmIdReq {
        #[prost(uint32, tag = "13")]
        pub bgm_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondHallChangeBgmAltRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
        #[prost(uint32, tag = "12")]
        pub bgm_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondProfileSelectReq {
        #[prost(uint32, tag = "5")]
        pub beyond_entry_id: u32,
        #[prost(string, tag = "6")]
        pub beyond_title: String,
        #[prost(uint32, tag = "8")]
        pub beyond_config_id: u32,
        #[prost(uint32, tag = "10")]
        pub index: u32,
        #[prost(string, tag = "13")]
        pub beyond_name: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondSyncRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }

    pub const BEYOND_SHOP_SELL_UGC_INVENTORY_REQ: u16 = 1372;
    pub const BEYOND_SHOP_SELL_UGC_INVENTORY_RSP: u16 = 26681;
    pub const UGC_BUFF_REQ: u16 = 28367;
    pub const UGC_BUFF_RSP: u16 = 3284;
    pub const DOWNLOAD_BEYOND_CHECK_REQ: u16 = 2713;
    pub const DOWNLOAD_BEYOND_CHECK_RSP: u16 = 1731;
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondShopSellUgcInventoryReq {
        #[prost(uint32, tag = "2")]
        pub shop_id: u32,
        #[prost(int32, tag = "10")]
        pub shop_num: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BeyondShopSellUgcInventoryRsp {
        #[prost(int32, tag = "1")]
        pub shop_num: i32,
        #[prost(uint32, tag = "12")]
        pub shop_id: u32,
        #[prost(int32, tag = "14")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcBuffReq {
        #[prost(uint32, repeated, tag = "14")]
        pub buff_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct UgcBuffRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "8")]
        pub buff_id_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DownloadBeyondCheckReq {
        #[prost(uint32, tag = "4")]
        pub timestamp: u32,
        #[prost(uint64, tag = "10")]
        pub dungeon_guid: u64,
        #[prost(bool, tag = "11")]
        pub is_interrupt: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DownloadBeyondCheckRsp {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint64, tag = "9")]
        pub dungeon_guid: u64,
        #[prost(uint32, tag = "11")]
        pub timestamp: u32,
        #[prost(bool, tag = "14")]
        pub is_interrupt: bool,
    }

    pub const LEADERBOARD_UPGRADE_REQ: u16 = 21586;
    pub const LEADERBOARD_UPGRADE_RSP: u16 = 21763;
    pub const LEVEL_EXHIBITION_REQ: u16 = 24818;
    pub const LEVEL_EXHIBITION_RSP: u16 = 8844;
    pub const LIBRARY_PLAYUPDATES_COLLECT_REQ: u16 = 2755;
    pub const LIBRARY_PLAYUPDATES_COLLECT_RSP: u16 = 27606;
    #[derive(Clone, PartialEq, Message)]
    pub struct LeaderboardUpgradeReq {
        #[prost(uint64, tag = "6")]
        pub dungeon_guid: u64,
        #[prost(bool, tag = "8")]
        pub flag: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LeaderboardUpgradeRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(uint64, tag = "7")]
        pub dungeon_guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LevelExhibitionReq {
        #[prost(uint64, repeated, tag = "12")]
        pub guid_list: Vec<u64>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LevelExhibitionRsp {
        #[prost(uint32, tag = "10")]
        pub player_uid: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(uint64, repeated, tag = "12")]
        pub guid_list: Vec<u64>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LibraryPlayupdatesCollectReq {
        #[prost(uint64, tag = "3")]
        pub dungeon_guid: u64,
        #[prost(uint32, tag = "8")]
        pub player_uid: u32,
        #[prost(uint32, tag = "14")]
        pub config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LibraryPlayupdatesCollectRsp {
        #[prost(uint32, tag = "1")]
        pub player_uid: u32,
        #[prost(int32, tag = "2")]
        pub retcode: i32,
        #[prost(fixed32, tag = "4")]
        pub publish_time: u32,
        #[prost(message, optional, tag = "5")]
        pub shop_purchase_info: Option<ShopPurchaseInfo>,
        #[prost(message, optional, tag = "6")]
        pub archive_upload_level_details_info: Option<ArchiveUploadLevelDetailsInfo>,
        #[prost(uint64, tag = "8")]
        pub dungeon_guid: u64,
        #[prost(uint32, tag = "9")]
        pub config_id: u32,
        #[prost(enumeration = "BeyondArchiveType", tag = "10")]
        pub beyond_archive_type: i32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ShopPurchaseInfo {
        #[prost(message, optional, tag = "5")]
        pub img_score_info: Option<ImgScoreInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ImgScoreInfo {}

    #[derive(Clone, PartialEq, Message)]
    pub struct ArchiveUploadLevelDetailsInfo {
        #[prost(uint32, tag = "2")]
        pub archive_entry_id: u32,
        #[prost(uint32, tag = "3")]
        pub config_id: u32,
        #[prost(uint32, tag = "6")]
        pub timestamp: u32,
        #[prost(message, optional, tag = "10")]
        pub ugc_level_match_entry: Option<UGCLevelMatchEntry>,
        #[prost(message, optional, tag = "12")]
        pub level_details_entry: Option<LevelDetailsEntry>,
        #[prost(enumeration = "super::beyond_hall::PrepareAvatarType", tag = "13")]
        pub post_beyond_world_prepare_show_data_avatar_type: i32,
        #[prost(message, optional, tag = "14")]
        pub panoramic_single_world_prepare_info: Option<PanoramicSingleWorldPrepareInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PanoramicSingleWorldPrepareInfo {
        #[prost(message, repeated, tag = "1")]
        pub values: Vec<PanoramicSingleValueEntry>,
        #[prost(bool, tag = "2")]
        pub restricted: bool,
        #[prost(uint32, repeated, tag = "3")]
        pub avatar_ids: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PanoramicSingleValueEntry {
        #[prost(uint32, tag = "1")]
        pub key: u32,
        #[prost(uint32, tag = "2")]
        pub value: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UGCLevelMatchEntry {}

    #[derive(Clone, PartialEq, Message)]
    pub struct LevelDetailsEntry {}

    #[derive(Clone, Copy, Debug, PartialEq, Eq, prost::Enumeration)]
    pub enum BeyondArchiveType {
        None = 0,
        Published = 3,
    }

    pub const CHAR_MASTER_KEY_ID_REQ: u16 = 8368;
    pub const CHAR_MASTER_SYNC_RSP: u16 = 4053;
    pub const CHAR_MASTER_SHOW_BANNER_NOTIFY: u16 = 2593;
    #[derive(Clone, PartialEq, Message)]
    pub struct CharMasterKeyIdReq {
        #[prost(uint32, tag = "15")]
        pub key_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CharMasterSyncRsp {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }

    pub const MUSIC_V3_SHARE_REQ: u16 = 651;
    pub const MUSIC_GAME_UGC_UPDATE_CLIENT_SETTING_RSP: u16 = 29955;
    pub const WEAR_HEADPHONES_NOTIFY: u16 = 25455;
    #[derive(Clone, PartialEq, Message)]
    pub struct MusicGameUgcUpdateClientSettingRsp {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(int32, tag = "15")]
        pub ugc_type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct WearHeadphonesNotify {}

    pub const MATCH_CONFIRM_REQ: u16 = 6034;
    pub const MATCH_CONFIRM_RSP: u16 = 6491;
    pub const INVITATION_SEARCH_REQ: u16 = 11;
    pub const INVITATION_SEARCH_RSP: u16 = 5683;
    pub const ROOM_TEAM_ENTER_IS_AGREE_REQ: u16 = 29555;
    pub const ROOM_TEAM_ENTER_IS_AGREE_RSP: u16 = 450;
    pub const TEAM_FEEDBACK_INVITE_REQ: u16 = 5799;
    pub const TEAM_FEEDBACK_INVITE_RSP: u16 = 846;
    pub const CHAT_CHANNEL_SHIELD_NOTIFY: u16 = 5138;
    #[derive(Clone, PartialEq, Message)]
    pub struct MatchConfirmRsp {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct InvitationSearchReq {
        #[prost(bool, tag = "1")]
        pub is_agree: bool,
        #[prost(bool, tag = "6")]
        pub invitation_search_flag: bool,
        #[prost(uint64, tag = "14")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct InvitationSearchRsp {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint64, tag = "4")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoomTeamEnterIsAgreeReq {
        #[prost(bool, tag = "1")]
        pub flag: bool,
        #[prost(uint64, tag = "3")]
        pub guid: u64,
        #[prost(bool, tag = "5")]
        pub is_agree: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoomTeamEnterIsAgreeRsp {
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint64, tag = "12")]
        pub guid: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TeamFeedbackInviteReq {
        #[prost(uint32, tag = "5")]
        pub bgm_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct TeamFeedbackInviteRsp {
        #[prost(uint32, tag = "5")]
        pub bgm_id: u32,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ChatChannelShieldNotify {
        #[prost(bool, tag = "4")]
        pub is_shield: bool,
        #[prost(uint32, tag = "6")]
        pub channel_id: u32,
    }

    pub const AQUARIUM_SELL_TRIGGER_REQ: u16 = 29887;
    pub const AQUARIUM_SELL_EDITOR_DECO_UPDATE_RSP: u16 = 28819;
    pub const AUTO_CHESS_BUY_REQ: u16 = 24595;
    pub const AUTO_CHESS_EQUIP_SHOP_BUY_RSP: u16 = 20367;
    pub const AUTO_CHESS_SELL_REQ: u16 = 24465;
    pub const AUTO_CHESS_EQUIP_SHOP_SELL_RSP: u16 = 5766;
    pub const PUZZLE_FIGHTER_CHANGE_REQ: u16 = 2068;
    pub const PUZZLE_FIGHTER_CHANGE_RSP: u16 = 27348;
    pub const BALL_SNAPSHOT_SYNC_REQ: u16 = 7826;
    pub const BALL_SNAPSHOT_SYNC_RSP: u16 = 26294;
    pub const DIVERSITY_BATTLE_CHOOSE_REQ: u16 = 2085;
    pub const DIVERSITY_BATTLE_CHOOSE_RSP: u16 = 24863;
    pub const PREFS_APPLY_REQ: u16 = 21036;
    pub const PREFS_APPLY_RSP: u16 = 8062;
    #[derive(Clone, PartialEq, Message)]
    pub struct AquariumSellTriggerReq {
        #[prost(uint32, tag = "3")]
        pub pos_id: u32,
        #[prost(uint32, tag = "9")]
        pub item_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AquariumSellEditorDecoUpdateRsp {
        #[prost(uint32, tag = "10")]
        pub pos_id: u32,
        #[prost(int32, tag = "11")]
        pub retcode: i32,
        #[prost(bool, tag = "12")]
        pub is_add: bool,
        #[prost(uint32, tag = "15")]
        pub item_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AutoChessBuyReq {
        #[prost(uint32, tag = "2")]
        pub param: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AutoChessEquipShopBuyRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AutoChessSellReq {
        #[prost(uint32, tag = "10")]
        pub equip_guid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AutoChessEquipShopSellRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "5")]
        pub equip_guid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PuzzleFighterChangeReq {
        #[prost(uint32, tag = "3")]
        pub puzzle_config_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PuzzleFighterChangeRsp {
        #[prost(uint32, tag = "3")]
        pub puzzle_config_id: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BallSnapshotSyncRsp {
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DiversityBattleChooseReq {
        #[prost(uint32, tag = "6")]
        pub level_id: u32,
        #[prost(uint32, tag = "7")]
        pub play_type: u32,
        #[prost(uint32, tag = "12")]
        pub schedule_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DiversityBattleChooseRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(int32, tag = "7")]
        pub ugc_type: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct PrefsApplyRsp {
        #[prost(map = "uint32, int32", tag = "6")]
        pub past_inprocess_type_map: std::collections::HashMap<u32, i32>,
        #[prost(map = "uint32, bool", tag = "15")]
        pub optional_resource_apply_value_map: std::collections::HashMap<u32, bool>,
    }

    pub const WORKTOP_OPTION_NOTIFY: u16 = 20992;
    pub const PLATFORM_START_ROUTE_NOTIFY: u16 = 23633;
    pub const PLATFORM_STOP_ROUTE_NOTIFY: u16 = 2178;
    pub const PLATFORM_CHANGE_ROUTE_NOTIFY: u16 = 7303;
    pub const DUNGEON_CHALLENGE_BEGIN_NOTIFY: u16 = 24440;
    pub const CHALLENGE_DATA_NOTIFY: u16 = 5611;
    pub const DUNGEON_CHALLENGE_FINISH_NOTIFY: u16 = 20439;

    #[derive(Clone, PartialEq, Message)]
    pub struct WorktopOptionNotify {
        #[prost(uint32, tag = "7")]
        pub gadget_entity_id: u32,
        #[prost(uint32, repeated, tag = "10")]
        pub option_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlatformStartRouteNotify {
        #[prost(uint32, tag = "1")]
        pub scene_time: u32,
        #[prost(uint32, tag = "8")]
        pub entity_id: u32,
        #[prost(message, optional, tag = "11")]
        pub platform: Option<super::world::PlatformInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlatformStopRouteNotify {
        #[prost(uint32, tag = "1")]
        pub entity_id: u32,
        #[prost(message, optional, tag = "6")]
        pub platform: Option<super::world::PlatformInfo>,
        #[prost(uint32, tag = "7")]
        pub scene_time: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PlatformChangeRouteNotify {
        #[prost(uint32, tag = "1")]
        pub entity_id: u32,
        #[prost(uint32, tag = "3")]
        pub scene_time: u32,
        #[prost(message, optional, tag = "15")]
        pub platform: Option<super::world::PlatformInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonChallengeBeginNotify {
        #[prost(uint32, tag = "6")]
        pub group_id: u32,
        #[prost(uint32, repeated, tag = "7")]
        pub param_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "8")]
        pub uid_list: Vec<u32>,
        #[prost(uint32, tag = "9")]
        pub challenge_id: u32,
        #[prost(uint32, tag = "11")]
        pub challenge_index: u32,
        #[prost(uint32, tag = "14")]
        pub father_index: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ChallengeDataNotify {
        #[prost(uint32, tag = "9")]
        pub param_index: u32,
        #[prost(uint32, tag = "11")]
        pub challenge_index: u32,
        #[prost(uint32, tag = "13")]
        pub value: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonChallengeFinishNotify {
        #[prost(uint32, tag = "3")]
        pub time_cost: u32,
        #[prost(bool, tag = "4")]
        pub is_success: bool,
        #[prost(uint32, tag = "7")]
        pub challenge_index: u32,
        #[prost(bool, tag = "8")]
        pub is_new_record: bool,
        #[prost(int32, tag = "11")]
        pub finish_type: i32,
        #[prost(uint32, tag = "14")]
        pub challenge_record_type: u32,
        #[prost(uint32, tag = "15")]
        pub current_value: u32,
    }

    pub const GCG_START_CHALLENGE_BY_CHECK_REWARD_RSP: u16 = 25414;
    pub const GCG_GAME_BRIEF_SYNC_LOAD_ACK_REQ: u16 = 1281;
    pub const GCG_GAME_SYNC_NOTIFY: u16 = 3916;
    pub const GCG_GAME_SYNC_LOAD_ACK_REQ: u16 = 1053;
    pub const GCG_INIT_FINISH_REQ: u16 = 20420;
    pub const GCG_INIT_FINISH_RSP: u16 = 20554;
    pub const GCG_SKILL_PREVIEW_ASK_REQ: u16 = 9743;
    pub const GCG_SKILL_PREVIEW_ASK_RSP: u16 = 28337;

    #[derive(Clone, PartialEq, Message)]
    pub struct GCGSkillPreviewAskRsp {
        #[prost(int32, tag = "5")]
        pub retcode: i32,
    }
    pub const GCG_ASK_DUEL_REQ: u16 = 7209;
    pub const GCG_REJECT_RSP: u16 = 22546;
    pub const DUNGEON_SHOW_REMINDER_NOTIFY: u16 = 26244;
    pub const SCENE_AUDIO_NOTIFY: u16 = 4073;

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgToken {
        #[prost(uint32, tag = "1")]
        pub key: u32,
        #[prost(uint32, tag = "2")]
        pub value: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgZone {
        #[prost(uint32, repeated, tag = "1")]
        pub card_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgCard {
        #[prost(uint32, tag = "1")]
        pub gcg_config_id: u32,
        #[prost(uint32, repeated, tag = "2")]
        pub tag_list: Vec<u32>,
        #[prost(message, repeated, tag = "3")]
        pub token_list: Vec<GcgToken>,
        #[prost(uint32, tag = "5")]
        pub face_type: u32,
        #[prost(uint32, repeated, tag = "6")]
        pub skill_id_list: Vec<u32>,
        #[prost(uint32, tag = "8")]
        pub controller_id: u32,
        #[prost(uint32, tag = "11")]
        pub guid: u32,
        #[prost(bool, tag = "13")]
        pub is_show: bool,
        #[prost(uint32, tag = "14")]
        pub id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgPhase {
        #[prost(message, optional, tag = "3")]
        pub discover_detail: Option<GcgDiscoverDetail>,
        #[prost(int32, tag = "10")]
        pub phase_type: i32,
        #[prost(map = "uint32, uint32", tag = "15")]
        pub allow_controller_map: std::collections::HashMap<u32, u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgControllerShowInfo {
        #[prost(string, tag = "1")]
        pub xbox_gamertag: String,
        #[prost(string, tag = "2")]
        pub psn_id: String,
        #[prost(uint32, tag = "5")]
        pub controller_id: u32,
        #[prost(string, tag = "7")]
        pub nick_name: String,
        #[prost(string, tag = "8")]
        pub online_id: String,
        #[prost(message, optional, tag = "10")]
        pub profile_picture: Option<super::basic_features::ProfilePicture>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgCostReviseInfo {
        #[prost(bool, tag = "4")]
        pub is_can_attack: bool,
        #[prost(message, repeated, tag = "5")]
        pub play_card_cost_list: Vec<GcgPlayCardCostInfo>,
        #[prost(uint32, repeated, tag = "8")]
        pub enabled_skill_ids: Vec<u32>,
        #[prost(message, repeated, tag = "11")]
        pub skill_cost_list: Vec<GcgSkillCostInfo>,
        #[prost(uint32, repeated, tag = "12")]
        pub enabled_hand_card_ids: Vec<u32>,
        #[prost(message, repeated, tag = "13")]
        pub switch_cost_list: Vec<GcgSwitchCostInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgSwitchCostInfo {
        #[prost(message, repeated, tag = "10")]
        pub cost_list: Vec<super::basic_features::Uint32Pair>,
        #[prost(uint32, tag = "13")]
        pub card_guid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgPlayCardCostInfo {
        #[prost(uint32, tag = "2")]
        pub card_id: u32,
        #[prost(message, repeated, tag = "10")]
        pub cost_list: Vec<super::basic_features::Uint32Pair>,
        #[prost(uint32, tag = "14")]
        pub card_guid: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgSkillCostInfo {
        #[prost(uint32, tag = "10")]
        pub skill_id: u32,
        #[prost(message, repeated, tag = "13")]
        pub cost_list: Vec<super::basic_features::Uint32Pair>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgPlayerField {
        #[prost(message, optional, tag = "1")]
        pub sub_gcg_zone: Option<GcgZone>,
        #[prost(uint32, tag = "2")]
        pub controller_id: u32,
        #[prost(map = "uint32, message", tag = "4")]
        pub modify_zone_map: std::collections::HashMap<u32, GcgZone>,
        #[prost(message, optional, tag = "5")]
        pub hand_zone: Option<GcgZone>,
        #[prost(bool, tag = "6")]
        pub is_passed: bool,
        #[prost(int32, repeated, tag = "7")]
        pub dice_side_list: Vec<i32>,
        #[prost(message, optional, tag = "8")]
        pub main_gcg_zone: Option<GcgZone>,
        #[prost(uint32, tag = "9")]
        pub gcg_stage_id: u32,
        #[prost(message, optional, tag = "10")]
        pub summon_zone: Option<GcgZone>,
        #[prost(uint32, tag = "11")]
        pub gcg_level: u32,
        #[prost(message, optional, tag = "12")]
        pub gcg_data: Option<GcgZone>,
        #[prost(uint32, tag = "13")]
        pub gcg_config_id: u32,
        #[prost(uint32, tag = "14")]
        pub config_id: u32,
        #[prost(uint32, tag = "15")]
        pub deck_card_num: u32,
        #[prost(bool, tag = "403")]
        pub is_legend_used: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgDuel {
        #[prost(uint32, tag = "1")]
        pub game_id: u32,
        #[prost(uint32, repeated, tag = "2")]
        pub card_id_list: Vec<u32>,
        #[prost(uint32, tag = "3")]
        pub server_seq: u32,
        #[prost(message, repeated, tag = "4")]
        pub card_list: Vec<GcgCard>,
        #[prost(uint32, tag = "5")]
        pub controller_id: u32,
        #[prost(message, optional, tag = "6")]
        pub cost_revise: Option<GcgCostReviseInfo>,
        #[prost(message, repeated, tag = "7")]
        pub show_info_list: Vec<GcgControllerShowInfo>,
        #[prost(uint32, tag = "9")]
        pub first_controller_id: u32,
        #[prost(uint32, tag = "10")]
        pub round: u32,
        #[prost(message, optional, tag = "12")]
        pub phase: Option<GcgPhase>,
        #[prost(int32, tag = "14")]
        pub business_type: i32,
        #[prost(message, repeated, tag = "15")]
        pub field_list: Vec<GcgPlayerField>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DuelInfo {
        #[prost(message, optional, tag = "8")]
        pub gcg_cost_revise_info: Option<GcgCostReviseInfo>,
        #[prost(bool, tag = "9")]
        pub gcg_flag: bool,
        #[prost(bool, tag = "10")]
        pub duel_flag: bool,
        #[prost(message, optional, tag = "15")]
        pub duel: Option<GcgDuel>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgRejectRsp {
        #[prost(int32, tag = "6")]
        pub retcode: i32,
        #[prost(message, optional, tag = "8")]
        pub duel: Option<DuelInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonShowReminderNotify {
        #[prost(uint32, tag = "2")]
        pub reminder_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgStartChallengeByCheckRewardRsp {
        #[prost(uint32, tag = "1")]
        pub config_id: u32,
        #[prost(int32, tag = "3")]
        pub level_type: i32,
        #[prost(int32, tag = "4")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "10")]
        pub exceeded_item_type_list: Vec<u32>,
        #[prost(uint32, tag = "13")]
        pub level_id: u32,
        #[prost(uint32, repeated, tag = "14")]
        pub exceeded_item_list: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgGameSyncNotify {
        #[prost(message, optional, tag = "1")]
        pub gcg_game_brief_data: Option<GCGGameBriefData>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct GcgInitFinishRsp {
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }

    pub const ENTITY_AI_KILL_SELF_NOTIFY: u16 = 2071;
    pub const ENTITY_FIGHT_PROP_CHANGE_REASON_NOTIFY: u16 = 28157;
    pub const BLOSSOM_BRIEF_INFO_NOTIFY: u16 = 26832;
    pub const WORLD_OWNER_BLOSSOM_BRIEF_INFO_NOTIFY: u16 = 4122;
    pub const OPEN_BLOSSOM_CIRCLE_CAMP_GUIDE_NOTIFY: u16 = 27597;

    #[derive(Clone, PartialEq, Message)]
    pub struct EntityAiKillSelfNotify {
        #[prost(uint32, tag = "11")]
        pub entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct EntityFightPropChangeReasonNotify {
        #[prost(int32, tag = "1")]
        pub change_hp_reason: i32,
        #[prost(float, tag = "3")]
        pub prop_delta: f32,
        #[prost(uint32, repeated, tag = "4")]
        pub param_list: Vec<u32>,
        #[prost(int32, tag = "8")]
        pub reason: i32,
        #[prost(uint32, tag = "9")]
        pub prop_type: u32,
        #[prost(uint32, tag = "13")]
        pub entity_id: u32,
    }

    impl EntityFightPropChangeReasonNotify {
        pub fn statue(entity_id: u32, prop_delta: f32, change_hp_reason: i32, reason: i32) -> Self {
            Self {
                change_hp_reason,
                prop_delta,
                param_list: Vec::new(),
                reason,
                prop_type: crate::values::FIGHT_CURRENT_HP,
                entity_id,
            }
        }
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BlossomBriefInfo {
        #[prost(uint32, tag = "1")]
        pub scene_id: u32,
        #[prost(uint32, tag = "2")]
        pub circle_camp_id: u32,
        #[prost(uint32, tag = "3")]
        pub monster_level: u32,
        #[prost(uint32, tag = "5")]
        pub map_layer_id: u32,
        #[prost(bool, tag = "7")]
        pub is_guide_opened: bool,
        #[prost(uint32, tag = "9")]
        pub city_id: u32,
        #[prost(uint32, tag = "10")]
        pub state: u32,
        #[prost(uint32, tag = "11")]
        pub resin: u32,
        #[prost(uint32, tag = "12")]
        pub reward_id: u32,
        #[prost(message, optional, tag = "13")]
        pub pos: Option<super::basic_features::Vector>,
        #[prost(uint32, tag = "14")]
        pub refresh_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct BlossomBriefInfoNotify {
        #[prost(message, repeated, tag = "2")]
        pub brief_info_list: Vec<BlossomBriefInfo>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WorldOwnerBlossomBriefInfoNotify {
        #[prost(message, repeated, tag = "10")]
        pub brief_info_list: Vec<BlossomBriefInfo>,
    }
}

pub mod combat_notifications {
    use crate::ProtocolError;
    use prost::Message;
    use std::collections::HashMap;
    #[derive(Clone, PartialEq, Message)]
    pub struct ConfigHashes {
        #[prost(map = "uint32,message", tag = "4")]
        pub entities: HashMap<u32, HashPair>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct HashPair {
        #[prost(map = "uint32,uint32", tag = "2")]
        pub first: HashMap<u32, u32>,
        #[prost(map = "uint32,uint32", tag = "10")]
        pub second: HashMap<u32, u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct NestedHashes {
        #[prost(map = "uint32,message", tag = "1")]
        pub entities: HashMap<u32, Hashes>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct Hashes {
        #[prost(map = "uint32,uint32", tag = "11")]
        pub values: HashMap<u32, u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct EntityStates {
        #[prost(uint32, repeated, tag = "5")]
        pub entities: Vec<u32>,
        #[prost(message, repeated, tag = "14")]
        pub states: Vec<EntityState>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct EntityState {
        #[prost(uint32, tag = "12")]
        pub entity: u32,
        #[prost(bool, tag = "13")]
        pub first: bool,
        #[prost(bool, tag = "15")]
        pub second: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct Parameters {
        #[prost(uint32, tag = "15")]
        pub entity: u32,
        #[prost(message, repeated, tag = "13")]
        pub parameters: Vec<Parameter>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct Parameter {
        #[prost(int32, tag = "1")]
        pub kind: i32,
        #[prost(message, optional, tag = "2")]
        pub value: Option<ParameterValue>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ParameterValue {
        #[prost(uint32, tag = "1")]
        pub name: u32,
        #[prost(oneof = "Value", tags = "2,3,4")]
        pub value: Option<Value>,
    }
    #[derive(Clone, PartialEq, prost::Oneof)]
    pub enum Value {
        #[prost(int32, tag = "2")]
        Integer(i32),
        #[prost(float, tag = "3")]
        Float(f32),
        #[prost(bool, tag = "4")]
        Boolean(bool),
    }
    #[derive(Clone, PartialEq, Message)]
    struct EntityRenderersChanged {
        #[prost(message, optional, tag = "6")]
        renderers: Option<RendererState>,
        #[prost(bool, tag = "9")]
        active: bool,
        #[prost(uint32, tag = "10")]
        entity: u32,
        #[prost(uint32, tag = "12")]
        forward: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    struct RendererState {
        #[prost(map = "string,uint32", tag = "1")]
        values: HashMap<String, u32>,
        #[prost(uint32, tag = "2")]
        mask: u32,
        #[prost(bool, tag = "3")]
        enabled: bool,
    }
    #[derive(Debug, PartialEq)]
    pub struct Receipt {
        pub entities: Vec<u32>,
        pub forward: Option<u32>,
    }
    pub fn supports(cmd: u16) -> bool {
        matches!(
            cmd,
            638 | 29666 | 2501 | 2560 | 20537 | 6322 | 8876 | 8689 | 23814 | 29102
        )
    }
    pub fn receive(cmd: u16, body: &[u8]) -> Result<Option<Receipt>, ProtocolError> {
        if !supports(cmd) {
            return Ok(None);
        }
        if body.len() > 16384 {
            return Err(ProtocolError::Budget);
        }
        crate::wire_budget::validate(body, 256)?;
        let mut receipt = Receipt {
            entities: Vec::new(),
            forward: None,
        };
        match cmd {
            638 => {
                let r = ConfigHashes::decode(body)?;
                if r.entities.len() > 128
                    || r.entities
                        .values()
                        .any(|v| v.first.len() + v.second.len() > 256)
                {
                    return Err(ProtocolError::Budget);
                }
                receipt.entities = r.entities.keys().copied().collect();
            }
            29666 => {
                let r = NestedHashes::decode(body)?;
                if r.entities.len() > 128 || r.entities.values().any(|v| v.values.len() > 256) {
                    return Err(ProtocolError::Budget);
                }
                receipt.entities = r.entities.keys().copied().collect();
            }
            2501 => {
                let r = EntityStates::decode(body)?;
                if r.entities.len() + r.states.len() > 256 {
                    return Err(ProtocolError::Budget);
                }
                receipt.entities = r.entities;
                receipt.entities.extend(r.states.iter().map(|v| v.entity));
            }
            6322 => {
                let r = Parameters::decode(body)?;
                if r.parameters.len()>128||r.parameters.iter().any(|p|matches!(p.value.as_ref().and_then(|v|v.value.as_ref()),Some(Value::Float(v)) if !v.is_finite())){return Err(ProtocolError::InvalidInput);}
                receipt.entities.push(r.entity);
            }
            29102 => {
                let r = EntityRenderersChanged::decode(body)?;
                if r.forward > 8 || r.entity == 0 {
                    return Err(ProtocolError::InvalidInput);
                }
                if r.renderers
                    .as_ref()
                    .is_some_and(|state| state.values.len() > 128)
                {
                    return Err(ProtocolError::Budget);
                }
                receipt.entities.push(r.entity);
                receipt.forward = Some(r.forward);
            }
            _ => {
                let (entity_tag, forward_tag) = match cmd {
                    2560 => (7, None),
                    20537 => (11, Some(15)),
                    8876 => (4, Some(12)),
                    8689 => (13, Some(2)),
                    23814 => (15, Some(5)),
                    _ => return Err(ProtocolError::InvalidInput),
                };
                for (tag, kind, value) in crate::wire_budget::bootstrap_fields(body)? {
                    if kind == 0 {
                        if tag == entity_tag {
                            receipt.entities.push(
                                u32::try_from(value).map_err(|_| ProtocolError::InvalidInput)?,
                            );
                        }
                        if Some(tag) == forward_tag {
                            receipt.forward = Some(
                                u32::try_from(value).map_err(|_| ProtocolError::InvalidInput)?,
                            );
                        }
                    }
                }
                if forward_tag.is_some() && receipt.forward.is_none() {
                    receipt.forward = Some(0);
                }
                if receipt.forward.is_some_and(|v| v > 8) {
                    return Err(ProtocolError::InvalidInput);
                }
            }
        }
        receipt.entities.retain(|id| *id != 0);
        receipt.entities.sort_unstable();
        receipt.entities.dedup();
        Ok(Some(receipt))
    }
}

pub mod profile_resources {

    use std::collections::{BTreeMap, BTreeSet, HashMap};
    use std::path::Path;
    use std::sync::{Arc, RwLock};

    use serde::Deserialize;

    const MAX_RESOURCE_JSON_BYTES: u64 = 64 * 1024 * 1024;

    fn positive_enum_member(
        descriptor: &prost_types::FileDescriptorSet,
        enum_name: &str,
        member: &str,
    ) -> Result<i32, String> {
        let scoped = format!("{enum_name}_{member}");
        let mut matches = descriptor
            .file
            .iter()
            .flat_map(|file| &file.enum_type)
            .filter(|entry| entry.name() == enum_name)
            .flat_map(|entry| &entry.value)
            .filter(|value| value.name() == member || value.name() == scoped);
        match (
            matches.next().and_then(|value| value.number),
            matches.next(),
        ) {
            (Some(number), None) if number > 0 => Ok(number),
            _ => Err(String::new()),
        }
    }

    #[derive(Debug, Clone, Copy)]
    pub struct AvatarProgressProperties {
        pub level: u32,
        pub promotion: u32,
        pub experience: u32,
    }

    impl AvatarProgressProperties {
        fn resolve(descriptor: &prost_types::FileDescriptorSet) -> Result<Self, String> {
            let member =
                |name| positive_enum_member(descriptor, "MiscsPropType", name).map(|id| id as u32);
            let properties = Self {
                level: member("PROP_LEVEL")?,
                promotion: member("PROP_BREAK_LEVEL")?,
                experience: member("PROP_EXP")?,
            };
            if properties.level == properties.promotion
                || properties.level == properties.experience
                || properties.promotion == properties.experience
            {
                return Err("".into());
            }
            Ok(properties)
        }
    }

    #[derive(Debug, Clone, Copy)]
    pub struct WorldLevelProperties {
        pub current: u32,
        pub limit: u32,
        pub cooldown: u32,
        pub manual_change: i32,
    }

    impl WorldLevelProperties {
        pub fn from_descriptor(bytes: &[u8]) -> Result<Self, String> {
            use prost::Message;
            let descriptor =
                prost_types::FileDescriptorSet::decode(bytes).map_err(|_| String::new())?;
            Self::resolve(&descriptor)
        }

        fn resolve(descriptor: &prost_types::FileDescriptorSet) -> Result<Self, String> {
            let value = |enum_name, member| positive_enum_member(descriptor, enum_name, member);
            let property = |member| value("MiscsPropType", member).map(|number| number as u32);
            let properties = Self {
                current: property("PROP_PLAYER_WORLD_LEVEL")?,
                limit: property("PROP_PLAYER_WORLD_LEVEL_LIMIT")?,
                cooldown: property("PROP_PLAYER_WORLD_LEVEL_ADJUST_CD")?,
                manual_change: value("PropChangeReason", "PropChangeManualAdjustWorldLevel")?,
            };
            if properties.current == properties.limit
                || properties.current == properties.cooldown
                || properties.limit == properties.cooldown
            {
                return Err("".into());
            }
            Ok(properties)
        }
    }

    pub fn world_level_properties() -> Option<WorldLevelProperties> {
        loaded()?.world_level_properties
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct WorldMapScene {
        pub scene_id: u32,
        #[serde(default)]
        pub tags: Vec<u32>,
        #[serde(default)]
        pub layer_ids: Vec<u32>,
        #[serde(default)]
        pub map_layer_groups: Vec<u32>,
        #[serde(default)]
        pub map_layer_configs: Vec<u32>,
        #[serde(default)]
        pub map_layer_floors: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct WorldDungeonEntry {
        pub scene_id: u32,
        pub point_id: u32,
        #[serde(default)]
        pub dungeon_ids: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct WorldDailyDungeonEntry {
        pub scene_id: u32,
        pub point_id: u32,
        pub config_id: u32,
        pub dungeon_ids: Vec<u32>,
        pub is_daily: Option<bool>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct HomeMapFurniture {
        pub id: u32,
        pub position: [f32; 3],
        pub rotation: [f32; 3],
        pub parent_index: i32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct HomeMap {
        pub module: u32,
        pub version: u32,
        pub blocks: Vec<u32>,
        pub born_pos: [f32; 3],
        pub born_rot: [f32; 3],
        pub house: HomeMapFurniture,
        #[serde(default)]
        pub house_block: Option<u32>,
        #[serde(default)]
        pub house_placement: Option<HomeMapFurniture>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct StygianEntrance {
        pub scene: u32,
        pub point: u32,
        pub gadget: u32,
        pub state: u32,
        pub group: u32,
        pub config: u32,
        pub position: [f32; 3],
        pub rotation: [f32; 3],
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct RoleCombatLobby {
        pub scene: u32,
        pub point: u32,
        pub dungeon: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct WorldMapResources {
        #[serde(default)]
        pub all_scenes: Vec<u32>,
        #[serde(default)]
        pub hall_scenes: Vec<u32>,
        #[serde(default)]
        pub home_scenes: Vec<u32>,
        #[serde(default)]
        pub home_maps: BTreeMap<u32, HomeMap>,
        #[serde(default)]
        pub home_enter_type: i32,
        #[serde(default)]
        pub home_world_type: u32,
        #[serde(default)]
        pub home_level: u32,
        #[serde(default)]
        pub scene_creator_uid_verified: bool,
        #[serde(default)]
        pub world_scenes: Vec<WorldMapScene>,
        #[serde(default)]
        pub local_scene_tags: HashMap<String, Vec<u32>>,
        #[serde(default)]
        pub scene_points: HashMap<String, Vec<u32>>,
        #[serde(default)]
        pub point_areas: BTreeMap<u32, BTreeMap<u32, u32>>,
        #[serde(default)]
        pub scene_unhide_points: HashMap<String, Vec<u32>>,
        #[serde(default)]
        pub scene_unlock_points: HashMap<String, Vec<u32>>,
        #[serde(default)]
        pub stygian_entrance: Option<StygianEntrance>,
        #[serde(default)]
        pub role_combat_lobby: Option<RoleCombatLobby>,
        #[serde(default)]
        pub scene_areas: HashMap<String, Vec<u32>>,
        #[serde(default)]
        pub parent_areas: Vec<u32>,
        #[serde(default)]
        pub cities: Vec<u32>,
        #[serde(default)]
        pub dungeons: Vec<WorldDungeonEntry>,
        #[serde(default)]
        pub daily_dungeons: Vec<WorldDailyDungeonEntry>,
        #[serde(default)]
        pub map_areas: Vec<u32>,
        #[serde(default)]
        pub map_area_states: Vec<(u32, bool)>,
        #[serde(default)]
        pub warps: Vec<(u32, u32, f32, f32, f32)>,
        #[serde(default)]
        pub warp_rotations: Vec<(u32, u32, f32, f32, f32)>,
        #[serde(default)]
        pub scene_jumps: Vec<(u32, u32, u32, f32, f32, f32, f32)>,
        #[serde(default)]
        pub dungeon_entries: Vec<(u32, u32, f32, f32, f32, f32)>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct EmojisResources {
        #[serde(default)]
        pub ids: Vec<u32>,
        #[serde(default)]
        pub set_ids: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GraeaeTopicEntry {
        pub id: u32,
        pub cursor: u32,
        #[serde(default)]
        pub options: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct IceCreatureTypeEntry {
        pub id: u32,
        #[serde(default)]
        pub gadgets: Vec<u32>,
        #[serde(default)]
        pub build_cost: Option<u32>,
        #[serde(default)]
        pub energy_cost: Option<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct IceCreatureAreaLimitEntry {
        pub area_id: u32,
        pub type_id: u32,
        pub max_num: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct IceCreatureEnergyOverrideEntry {
        pub avatar_id: u32,
        pub type_id: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct SnezhnayaAreaBounds {
        pub scene: u32,
        pub area: u32,
        pub min: [f32; 2],
        pub max: [f32; 2],
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    pub struct SnezhnayaGaugesResources {
        #[serde(default)]
        pub coagulation_activation: Option<SnezhnayaGaugeActivation>,
        #[serde(default)]
        pub frigid_hud_ability: String,
        #[serde(default)]
        pub frigid_hud_owner: String,
        #[serde(default)]
        pub glasses_ability: String,
        #[serde(default)]
        pub local_trigger_ability: String,
        #[serde(default)]
        pub warm_area_ability: String,
        #[serde(default)]
        pub frigid_hud_modifier: Option<i32>,
        #[serde(default)]
        pub frigid_gv: String,
        #[serde(default)]
        pub frigid_limit: f32,
        #[serde(default)]
        pub cold_rates: SnezhnayaColdRates,
        #[serde(default)]
        pub pickups: BTreeMap<u32, SnezhnayaGaugePickup>,
        #[serde(default)]
        pub energy_gv: String,
        #[serde(default)]
        pub energy_limit: f32,
        #[serde(default)]
        pub energy_init_ratio: f32,
        #[serde(default)]
        pub build_material_gv: String,
        #[serde(default)]
        pub build_material_limit: f32,
        #[serde(default)]
        pub glasses_item_id: u32,
        #[serde(default)]
        pub tps_stamina_limit: u32,
        #[serde(default)]
        pub snezhnaya_areas: Vec<u32>,
        #[serde(default)]
        pub world_scenes: Vec<u32>,
        #[serde(default)]
        pub area_bounds: Vec<SnezhnayaAreaBounds>,
        #[serde(default)]
        pub other_area_bounds: Vec<SnezhnayaAreaBounds>,
        #[serde(default)]
        pub ice_creature_scenes: Vec<u32>,
        #[serde(default)]
        pub warm_indoor_scenes: Vec<u32>,
        #[serde(default)]
        pub region_bounds: Vec<f32>,
        #[serde(default)]
        pub true_ice_refunds: BTreeMap<String, u32>,
        #[serde(default)]
        pub ice_avatar_skills: Vec<String>,
        #[serde(default)]
        pub ice_type_gv: String,
        #[serde(default)]
        pub reclaim_bindings: Vec<(String, u32, String)>,
        #[serde(default)]
        pub ice_area_limits: Vec<IceCreatureAreaLimitEntry>,
        #[serde(default)]
        pub ice_energy_overrides: Vec<IceCreatureEnergyOverrideEntry>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct SnezhnayaGaugeActivation {
        pub ability: String,
        pub key: String,
        pub active: f32,
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    pub struct SnezhnayaGaugePickup {
        #[serde(default)]
        pub energy: u32,
        #[serde(default)]
        pub material: u32,
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    pub struct SnezhnayaColdRates {
        #[serde(default)]
        pub cold_per_second: f32,
        #[serde(default)]
        pub warm_per_second: f32,
        #[serde(default)]
        pub crystal_energy_per_second: f32,
        #[serde(default)]
        pub crystal_energy_threshold: f32,
        #[serde(default)]
        pub weather_rates: BTreeMap<u32, f32>,
        #[serde(default)]
        pub weather_modifiers: Vec<(String, u32, u32)>,
        #[serde(default)]
        pub environment_modifiers: Vec<(String, u32, String)>,
        #[serde(default)]
        pub weather_selectors: Vec<(String, u32, u32, i32)>,
        #[serde(default)]
        pub weather_key: String,
        #[serde(default)]
        pub heat_key: String,
        #[serde(default)]
        pub crystal_key: String,
        #[serde(default, deserialize_with = "deserialize_weather_id")]
        pub default_weather: u32,
        #[serde(default)]
        pub damage_interval: f32,
        #[serde(default)]
        pub damage_by_weather: BTreeMap<u32, SnezhnayaColdDamage>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct SnezhnayaColdDamage {
        pub flat: f32,
        pub ratio: f32,
    }

    fn deserialize_weather_id<'de, D: serde::Deserializer<'de>>(
        decoder: D,
    ) -> Result<u32, D::Error> {
        let id = f64::deserialize(decoder)?;
        if !(0.0..=f64::from(u32::MAX)).contains(&id) || id.fract() != 0.0 {
            return Err(serde::de::Error::custom(""));
        }
        Ok(id as u32)
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct RegionalStaminaResources {
        pub dive: DiveStaminaResources,
        pub tps: RegionalStaminaProperties,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct RegionalStaminaProperties {
        pub maximum: u32,
        pub max_property: u32,
        pub current_property: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct DiveStaminaResources {
        #[serde(flatten)]
        pub properties: RegionalStaminaProperties,
        pub enabled_property: u32,
        pub areas: BTreeMap<u32, BTreeSet<u32>>,
        pub bounds: Vec<SnezhnayaAreaBounds>,
        pub dash_motion: i32,
        pub swim_dash_motion: i32,
        pub dash_cost: u32,
        pub dash_start_cost: u32,
        pub swim_dash_cost: u32,
        pub swim_dash_start_cost: u32,
        pub recovery: u32,
        pub recovery_delay: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct IceCreatureSkinEntry {
        pub creature: u32,
        pub gadget: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct TpsWeaponResourceEntry {
        pub id: u32,
        #[serde(default)]
        pub gadget_id: u32,
        #[serde(default)]
        pub ammo_slots: Vec<u32>,
        #[serde(default)]
        pub base_affixes: Vec<u32>,
        #[serde(default)]
        pub accessories: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct TpsAmmoPoolEntry {
        pub id: u32,
        #[serde(default)]
        pub slots: Vec<u32>,
        #[serde(default)]
        pub limit: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct SnezhnayaJournalVisibility {
        pub key: String,
        pub active: f32,
        pub inactive: f32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct SnezhnayaContentResources {
        #[serde(default)]
        pub topics: Vec<GraeaeTopicEntry>,
        #[serde(default)]
        pub ice_types: Vec<IceCreatureTypeEntry>,
        #[serde(default)]
        pub ice_creature_ids: Vec<u32>,
        #[serde(default)]
        pub ice_gadgets: Vec<u32>,
        #[serde(default)]
        pub ice_skins: Vec<IceCreatureSkinEntry>,
        #[serde(default)]
        pub ice_skin_gadgets: Vec<u32>,
        #[serde(default)]
        pub tps_weapons: Vec<TpsWeaponResourceEntry>,
        #[serde(default)]
        pub tps_accessories: Vec<u32>,
        #[serde(default)]
        pub tps_ammo_pools: Vec<TpsAmmoPoolEntry>,
        #[serde(default)]
        pub train_tracks: Vec<u32>,
        #[serde(default)]
        pub train_stations: Vec<u32>,
        #[serde(default)]
        pub train_unlock_vars: Vec<u32>,
        #[serde(default)]
        pub train_clear_vars: Vec<u32>,
        #[serde(default)]
        pub train_unlock_quests: Vec<u32>,
        #[serde(default)]
        pub train_ban_parent_quests: Vec<u32>,
        #[serde(default)]
        pub mercenaries: Vec<u32>,
        #[serde(default)]
        pub gauges: SnezhnayaGaugesResources,
        #[serde(default)]
        pub snez_book_areas: Vec<u32>,
        #[serde(default)]
        pub snez_book_unlock_quests: Vec<u32>,
        #[serde(default)]
        pub snez_book_open_states: Vec<u32>,
        #[serde(default)]
        pub snez_book_team_ability: String,
        #[serde(default)]
        pub snez_book_visibility: Option<SnezhnayaJournalVisibility>,
        #[serde(default)]
        pub journal: Option<super::journal::JournalCatalog>,
        #[serde(default)]
        pub tps_defense_levels: Vec<u32>,
        #[serde(default)]
        pub tps_defense_traps: Vec<u32>,
        #[serde(default)]
        pub char_master_keys: Vec<u32>,
    }

    impl SnezhnayaContentResources {
        pub fn ice_type(&self, gadget: u32) -> Option<&IceCreatureTypeEntry> {
            let skin = self.ice_skins.iter().find(|skin| skin.gadget == gadget);
            self.ice_types.iter().find(|entry| {
                entry.gadgets.contains(&gadget)
                    || skin.is_some_and(|skin| skin.creature == entry.id)
            })
        }

        pub fn reclaim_amount(&self, gadget: u32) -> Option<u32> {
            if let Some(amount) = self.gauges.true_ice_refunds.get(&gadget.to_string()) {
                return Some(*amount);
            }
            let ty = self.ice_type(gadget)?;
            let mut amounts = ty
                .gadgets
                .iter()
                .filter_map(|id| self.gauges.true_ice_refunds.get(&id.to_string()));
            let first = *amounts.next()?;
            (amounts.all(|&n| n == first) && Some(first) == ty.build_cost).then_some(first)
        }
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ProfileTrialEntry {
        pub index: u32,
        pub reward: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ProfileWeekActive {
        pub avatars: Vec<u32>,
        pub duration_days: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ProfileEventEntry {
        #[serde(default)]
        pub start_advance_days: u32,
        pub activity_id: u32,
        pub schedule_id: u32,
        pub kind: u32,
        #[serde(default)]
        pub is_stygian: bool,
        #[serde(default)]
        pub trial_roster: Vec<ProfileTrialEntry>,
        #[serde(default)]
        pub week_active: Option<ProfileWeekActive>,
        #[serde(default)]
        pub conditions: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct EventsResources {
        #[serde(default)]
        pub events: Vec<ProfileEventEntry>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct RegionJournal {
        pub scene: u32,
        pub areas: Vec<u32>,
        #[serde(default)]
        pub bounds: Vec<(u32, f32, f32, f32, f32)>,
        pub ability: String,
        pub key: String,
        pub active: f32,
        pub inactive: f32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct OpenStatesResources {
        #[serde(default)]
        pub region_journals: Vec<RegionJournal>,
        #[serde(default)]
        pub ids: Vec<u32>,
        #[serde(default)]
        pub disabled_ids: Vec<u32>,
        #[serde(default)]
        pub feature_ids: Vec<u32>,
        #[serde(default)]
        pub feature_unlock_quests: Vec<u32>,
        #[serde(default)]
        pub feature_unlock_quest_links: Vec<(u32, u32)>,
        #[serde(default)]
        pub feature_unlock_finished_parents: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct AchievementsResources {
        #[serde(default)]
        pub achievements: Vec<(u32, u32)>,
        #[serde(default)]
        pub goal_ids: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct CodexResources {
        #[serde(default)]
        pub quest: Vec<u32>,
        #[serde(default)]
        pub weapon: Vec<u32>,
        #[serde(default)]
        pub weapon_promote_ids: Vec<u32>,
        #[serde(default)]
        pub animal: Vec<u32>,
        #[serde(default)]
        pub material: Vec<u32>,
        #[serde(default)]
        pub books: Vec<u32>,
        #[serde(default)]
        pub pushtips: Vec<u32>,
        #[serde(default)]
        pub view: Vec<u32>,
        #[serde(default)]
        pub reliquary: Vec<u32>,
        #[serde(default)]
        pub push_tip_ids: Vec<u32>,
        #[serde(default)]
        pub codex_push_tip_ids: BTreeMap<u32, u32>,
        #[serde(default)]
        pub auto_finish_push_tips: Vec<u32>,
        #[serde(default)]
        pub unread_tutorial_codex_ids: BTreeSet<u32>,
        #[serde(default)]
        pub tutorial_red_point_words: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct StygianLevelEntry {
        pub difficulty: u32,
        pub level_id: u32,
        #[serde(default)]
        pub level_configs: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct StygianArena {
        pub scene: u32,
        pub dungeon: u32,
        pub preparation_gallery: u32,
        pub battle_gallery: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct StygianResources {
        #[serde(default)]
        pub replay_option: Option<i32>,
        #[serde(default)]
        pub cancel_option: Option<i32>,
        #[serde(default)]
        pub arenas: Vec<StygianArena>,
        pub schedule: u32,
        #[serde(default)]
        pub levels: Vec<StygianLevelEntry>,
        #[serde(default)]
        pub reliquaries: Vec<u32>,
        #[serde(default)]
        pub scenes: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct CosmeticsExtraResources {
        #[serde(default)]
        pub ornaments: Vec<u32>,
        #[serde(default)]
        pub ornament_slots: std::collections::BTreeMap<u32, (u32, u32)>,
        #[serde(default)]
        pub ornament_defaults: std::collections::BTreeMap<u32, u32>,
        #[serde(default)]
        pub default_flycloak: u32,
        #[serde(default)]
        pub flycloaks: Vec<u32>,
        #[serde(default)]
        pub costumes: Vec<u32>,
        #[serde(default)]
        pub costume_avatars: Vec<(u32, u32)>,
        #[serde(default)]
        pub weapon_skins: Vec<u32>,
        #[serde(default)]
        pub traces: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct QuestAcceptanceTrigger {
        pub parent: u32,
        pub sub: u32,
        pub intro: u32,
        pub scene: u32,
        pub position: [f32; 3],
        pub npc: u32,
        pub gate: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct AllQuestsResources {
        #[serde(default)]
        pub acceptance_triggers: Vec<QuestAcceptanceTrigger>,
        #[serde(default)]
        pub quest_titles: Vec<(u32, String)>,
        #[serde(default)]
        pub parents: Vec<u32>,
        #[serde(default)]
        pub subs: Vec<u32>,
        #[serde(default)]
        pub priority_subs: Vec<u32>,
        #[serde(default)]
        pub gameplay_quests: Vec<(u32, u32)>,
        #[serde(default)]
        pub parent_by_sub: Vec<(u32, u32)>,
        #[serde(default)]
        pub history_child_radix: Option<std::num::NonZeroU32>,
        #[serde(default)]
        pub completion_gates: Vec<u32>,
        #[serde(default)]
        pub story_gates: Vec<u32>,
        #[serde(default)]
        pub handbook_gates: Vec<u32>,
        #[serde(default)]
        pub ornament_quests: Vec<(u32, u32)>,
        #[serde(default)]
        pub gallant_dialogue_quests: HashMap<u32, Vec<(u32, u32)>>,
        #[serde(default)]
        pub traveler_resonance_quests: Vec<(u32, u32)>,
        #[serde(default)]
        pub traveler_resonance_quest_globals: Vec<(u32, i32)>,
        #[serde(default)]
        pub world_unlock_parents: Vec<u32>,
        #[serde(default)]
        pub world_unlock_subs: Vec<u32>,
        #[serde(default)]
        pub personal_line_parents: Vec<u32>,
        #[serde(default)]
        pub personal_line_subs: Vec<u32>,
        #[serde(default)]
        pub event_archive_parents: Vec<u32>,
        #[serde(default)]
        pub event_archive_subs: Vec<u32>,
        #[serde(default)]
        pub special_talent_unlock_parents: Vec<u32>,
        #[serde(default)]
        pub special_talent_unlock_subs: Vec<u32>,
        #[serde(default)]
        pub progress: HashMap<String, usize>,
        #[serde(default)]
        pub aq_chains: serde_json::Value,
    }

    impl AllQuestsResources {
        pub fn parent_of(&self, sub: u32) -> Option<u32> {
            if self.parent_by_sub.is_empty() {
                return self
                    .gameplay_quests
                    .iter()
                    .find(|pair| pair.0 == sub)
                    .map(|pair| pair.1)
                    .or_else(|| {
                        self.parents
                            .binary_search(&(sub / 100))
                            .ok()
                            .map(|i| self.parents[i])
                    });
            }
            self.parent_by_sub
                .binary_search_by_key(&sub, |pair| pair.0)
                .ok()
                .map(|index| self.parent_by_sub[index].1)
        }
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ForgeRecipeEntry {
        pub id: u32,
        #[serde(default)]
        pub result_id: u32,
        #[serde(default)]
        pub result_count: u32,
        #[serde(default)]
        pub forge_time: u32,
        #[serde(default)]
        pub scoin_cost: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct CookTalentOutput {
        pub duplicate: bool,
        pub item: Option<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct CookingEntry {
        #[serde(default)]
        pub talent_outputs: BTreeMap<u32, CookTalentOutput>,
        pub inputs: Vec<(u32, u32)>,
        pub amounts: Vec<u32>,
        pub auto_weights: Vec<u32>,
        pub replacements: BTreeMap<u32, (u32, Vec<u32>)>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct RecipesResources {
        #[serde(default)]
        pub cooking: BTreeMap<u32, CookingEntry>,
        #[serde(default)]
        pub cook_recipes: Vec<(u32, u32)>,
        #[serde(default)]
        pub cook_outputs: BTreeMap<String, Vec<u32>>,
        #[serde(default)]
        pub forge_ids: Vec<u32>,
        #[serde(default)]
        pub forge_entries: Vec<ForgeRecipeEntry>,
        #[serde(default)]
        pub forge_blueprints: BTreeMap<u32, u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct WidgetResourceEntry {
        pub material_id: u32,
        #[serde(default)]
        pub gadget_id: u32,
        #[serde(default)]
        pub follow_gadget_id: u32,
        #[serde(default)]
        pub retract_and_create: bool,
        #[serde(default)]
        pub action_panel: bool,
        #[serde(default)]
        pub fly_attach: bool,
        #[serde(default)]
        pub is_team: bool,
        #[serde(default)]
        pub is_resident: bool,
        #[serde(default)]
        pub is_anchor_point: bool,
        #[serde(default)]
        pub lasting_time: u32,
        #[serde(default)]
        pub cool_down: u32,
        #[serde(default)]
        pub ability_hash: u32,
        #[serde(default)]
        pub ability_name: String,
        #[serde(default)]
        pub ability_group: String,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct WidgetsResources {
        #[serde(default)]
        pub widgets: Vec<WidgetResourceEntry>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct CombineResourceEntry {
        pub id: u32,
        pub result_id: u32,
        #[serde(default)]
        pub result_count: u32,
        #[serde(default)]
        pub mora: u32,
        #[serde(default = "default_true")]
        pub is_default_show: bool,
        #[serde(default)]
        pub cost_items: Vec<(u32, u32)>,
    }

    fn default_true() -> bool {
        true
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct CombinesResources {
        #[serde(default)]
        pub combines: Vec<CombineResourceEntry>,
        #[serde(default)]
        pub synthesis_manuals: BTreeSet<u32>,
        #[serde(default)]
        pub mora_item_id: u32,
        #[serde(default)]
        pub compound_ids: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct StellaFortunaResources {
        #[serde(default)]
        pub item_ids: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct InvestigationMonsterEntry {
        pub id: u32,
        #[serde(default)]
        pub city_id: u32,
        #[serde(default)]
        pub monster_id: u32,
        #[serde(default)]
        pub group_id: u32,
        #[serde(default)]
        pub scene_id: u32,
        #[serde(default)]
        pub resin: u32,
        #[serde(default)]
        pub level: u32,
        #[serde(default)]
        pub x: f32,
        #[serde(default)]
        pub y: f32,
        #[serde(default)]
        pub z: f32,
        #[serde(default)]
        pub locations: Option<Vec<InvestigationMonsterLocation>>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct InvestigationMonsterLocation {
        pub scene_id: u32,
        pub group_id: u32,
        pub monster_id: u32,
        pub level: u32,
        pub position: [f32; 3],
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct InvestigationEntry {
        pub id: u32,
        #[serde(default)]
        pub city_id: u32,
        #[serde(default)]
        pub total_progress: u32,
        #[serde(default)]
        pub investigation_type: String,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct InvestigationTargetEntry {
        pub quest_id: u32,
        #[serde(default)]
        pub investigation_id: u32,
        #[serde(default)]
        pub total_progress: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct InvestigationsResources {
        #[serde(default)]
        pub monsters: Vec<InvestigationMonsterEntry>,
        #[serde(default)]
        pub investigations: Vec<InvestigationEntry>,
        #[serde(default)]
        pub targets: Vec<InvestigationTargetEntry>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct SceneGadgetEntry {
        pub scene_id: u32,
        pub point_id: u32,
        pub gadget_id: u32,
        #[serde(default)]
        pub kind: String,
        #[serde(default)]
        pub gadget_state: u32,
        #[serde(default)]
        pub abilities: Vec<String>,
        #[serde(default)]
        pub offering_id: u32,
        #[serde(default)]
        pub group_id: u32,
        #[serde(default)]
        pub config_id: u32,
        #[serde(default)]
        pub suite_id: u32,
        #[serde(default)]
        pub area_id: u32,
        #[serde(default)]
        pub npc_id: u32,
        #[serde(default)]
        pub spring_volume: u32,
        pub spring_region: Option<SpringRegion>,
        pub protagonist_element: Option<String>,
        pub x: f32,
        pub y: f32,
        pub z: f32,
        #[serde(default)]
        pub tran_scene_id: u32,
        #[serde(default)]
        pub tran_x: f32,
        #[serde(default)]
        pub tran_y: f32,
        #[serde(default)]
        pub tran_z: f32,
        #[serde(default)]
        pub tran_rot_y: f32,
        #[serde(default)]
        pub rot_x: f32,
        #[serde(default)]
        pub rot_y: f32,
        #[serde(default)]
        pub rot_z: f32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct SpringRegion {
        pub radius: f32,
        pub height: f32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct SceneGadgetsResources {
        pub statue_recover_delay_ms: Option<u64>,
        #[serde(default)]
        pub cook_gadget_id: u32,
        #[serde(default)]
        pub synthesis_gadget_id: u32,
        #[serde(default)]
        pub forge_gadget_id: u32,
        #[serde(default)]
        pub chair_gadget_id: u32,
        #[serde(default)]
        pub fish_pool_gadget_id: u32,
        #[serde(default)]
        pub offering_group_suites: HashMap<String, Vec<[u32; 2]>>,
        #[serde(default)]
        pub gadgets: Vec<SceneGadgetEntry>,
    }

    impl SceneGadgetsResources {
        pub fn offering_suite(
            &self,
            row: &SceneGadgetEntry,
            suites: &BTreeMap<u32, u32>,
        ) -> Option<u32> {
            if row.kind != "offering" || row.group_id == 0 {
                return None;
            }
            suites
                .get(&row.group_id)
                .copied()
                .filter(|&suite| suite != 0)
                .or_else(|| {
                    self.offering_group_suites
                        .get(&row.scene_id.to_string())?
                        .iter()
                        .find_map(|&[group, suite]| {
                            (group == row.group_id && suite != 0).then_some(suite)
                        })
                })
        }

        pub fn server_owns_offering_group(&self, group: u32) -> bool {
            group != 0
                && self
                    .gadgets
                    .iter()
                    .any(|row| row.kind == "offering" && row.group_id == group)
        }

        pub fn is_primary_gadget(&self, row: &SceneGadgetEntry) -> bool {
            if row.kind != "offering" || row.offering_id == 0 {
                return true;
            }
            let priority = |entry: &SceneGadgetEntry| {
                (entry.group_id == 0, entry.config_id == 0, entry.point_id)
            };
            !self.gadgets.iter().any(|other| {
                other.kind == "offering"
                    && other.scene_id == row.scene_id
                    && other.offering_id == row.offering_id
                    && priority(other) < priority(row)
            })
        }

        pub fn statue_points(&self, scene: u32) -> impl Iterator<Item = u32> + '_ {
            self.gadgets
                .iter()
                .filter(move |g| g.scene_id == scene && g.kind == "statue")
                .map(|g| g.point_id)
        }

        pub fn spring_point(&self, scene: u32, pos: &super::SceneVector) -> Option<u32> {
            self.gadgets
                .iter()
                .filter_map(|gadget| {
                    if gadget.scene_id != scene
                        || gadget.kind != "statue"
                        || gadget.spring_volume == 0
                    {
                        return None;
                    }
                    let region = gadget.spring_region.as_ref()?;
                    if !region.radius.is_finite()
                        || region.radius <= 0.
                        || !region.height.is_finite()
                        || region.height <= 0.
                    {
                        return None;
                    }
                    let within = |x: f32, y: f32, z: f32| {
                        let d = (x - pos.axis_a).powi(2) + (z - pos.axis_c).powi(2);
                        ((y - pos.axis_b).abs() <= region.height && d <= region.radius.powi(2))
                            .then_some((d, gadget.point_id))
                    };
                    let base = within(gadget.x, gadget.y, gadget.z);
                    let landing = (gadget.tran_scene_id == 0 || gadget.tran_scene_id == scene)
                        && [gadget.tran_x, gadget.tran_y, gadget.tran_z]
                            .iter()
                            .any(|&v| v != 0.);
                    base.into_iter()
                        .chain(
                            landing
                                .then(|| within(gadget.tran_x, gadget.tran_y, gadget.tran_z))
                                .flatten(),
                        )
                        .min_by(|a, b| a.0.total_cmp(&b.0))
                })
                .min_by(|left, right| left.0.total_cmp(&right.0).then(left.1.cmp(&right.1)))
                .map(|(_, point)| point)
        }

        pub fn protagonist_element(
            &self,
            scene: u32,
            area: u32,
        ) -> Option<astralia_core::domain::ProtagonistElement> {
            if area == 0 {
                return None;
            }
            let mut statues = self.gadgets.iter().filter(|gadget| {
                gadget.scene_id == scene && gadget.area_id == area && gadget.kind == "statue"
            });
            let element = statues.next()?.protagonist_element.as_deref()?;
            if statues.any(|gadget| gadget.protagonist_element.as_deref() != Some(element)) {
                return None;
            }
            astralia_core::domain::ProtagonistElement::from_resource_key(element)
        }
    }

    #[derive(Debug, Clone, Copy, Deserialize)]
    pub struct ShopRefresh {
        pub kind: ShopRefreshKind,
        pub param: u32,
    }

    #[derive(Debug, Clone, Copy, Deserialize)]
    #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
    pub enum ShopRefreshKind {
        #[serde(rename = "SHOP_REFRESH_DAILY")]
        Daily,
        #[serde(rename = "SHOP_REFRESH_WEEKLY")]
        Weekly,
        #[serde(rename = "SHOP_REFRESH_MONTHLY")]
        Monthly,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ShopSale {
        pub id: u32,
        pub mcoin: u32,
        pub begin_time: u32,
        pub end_time: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ShopGoodsEntry {
        pub goods_id: u32,
        pub item_id: u32,
        pub item_count: u32,
        pub scoin: u32,
        pub hcoin: u32,
        pub mcoin: u32,
        #[serde(default)]
        pub beyond_mcoin: u32,
        #[serde(default)]
        pub price_unresolved: bool,
        pub buy_limit: u32,
        pub min_level: u32,
        pub max_level: u32,
        pub begin_time: u32,
        pub end_time: u32,
        pub refresh: Option<ShopRefresh>,
        pub sub_tab_id: u32,
        pub secondary_sheet_id: u32,
        pub precondition: String,
        pub precondition_hidden: bool,
        pub precondition_param: u32,
        pub precondition_params: Vec<String>,
        pub rotate_id: u32,
        pub rotation_items: Vec<u32>,
        pub sales: Vec<ShopSale>,
        pub cost_items: Vec<(u32, u32)>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ShopEntry {
        pub shop_type: u32,
        #[serde(default)]
        pub local_mora_goods: bool,
        #[serde(default)]
        pub shop_id: u32,
        #[serde(default)]
        pub city_id: u32,
        #[serde(default)]
        pub city_discount_level: u32,
        #[serde(default)]
        pub scoin_discount_rate: u32,
        #[serde(default)]
        pub open_state: String,
        #[serde(default)]
        pub begin_time: u32,
        #[serde(default)]
        pub end_time: u32,
        pub refresh: Option<ShopRefresh>,
        pub goods: Vec<ShopGoodsEntry>,
        #[serde(default)]
        pub mcoin_products: Vec<super::basic_features::ShopMcoinProduct>,
        #[serde(default)]
        pub card_products: Vec<super::basic_features::ShopCardProduct>,
        #[serde(default)]
        pub recommended_card_sources: BTreeMap<String, u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ShopMallEntrance {
        pub shop_type: u32,
        pub id: u32,
    }

    #[derive(Debug, Clone, Copy, Deserialize)]
    pub struct ShopCurrency {
        pub item_id: u32,
        pub property: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ShopErrors {
        pub unknown_shop: i32,
        pub unknown_goods: i32,
        pub insufficient: i32,
        pub unavailable: i32,
        pub limit: i32,
        pub invalid_count: i32,
        pub conditions: i32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ShopsResources {
        pub schema: String,
        #[serde(default)]
        pub checkout_configs: BTreeMap<String, u32>,
        pub shops: Vec<ShopEntry>,
        pub entrances: Vec<ShopMallEntrance>,
        pub currencies: BTreeMap<String, ShopCurrency>,
        pub errors: ShopErrors,
        pub action_reason: u32,
        pub reset_hour: u8,
        pub utc_offset_hours: i8,
        #[serde(default)]
        pub activity_shops: Vec<ActivityShop>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ActivityShop {
        pub shop_type: u32,
        pub schedule_id: u32,
        pub sheets: Vec<ActivityShopSheet>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ActivityShopSheet {
        pub id: u32,
        pub unconditional: bool,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct OfferingEntry {
        pub offering_id: u32,
        #[serde(default)]
        pub max_level: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct OfferingGroupSuiteEntry {
        pub group_id: u32,
        pub suite_id: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct OfferingQuestGlobalVarEntry {
        pub key: u32,
        pub value: i32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct OfferingGadgetChainEntry {
        pub chain_id: u32,
        pub level: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct PrerequisiteQuestEntry {
        pub parent: u32,
        #[serde(default)]
        pub children: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct OfferingsResources {
        #[serde(default)]
        pub offerings: Vec<OfferingEntry>,
        #[serde(default)]
        pub group_suites: Vec<OfferingGroupSuiteEntry>,
        #[serde(default)]
        pub quest_global_vars: Vec<OfferingQuestGlobalVarEntry>,
        #[serde(default)]
        pub gadget_chain_levels: Vec<OfferingGadgetChainEntry>,
        #[serde(default)]
        pub prerequisite_quests: Vec<PrerequisiteQuestEntry>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct FetterRewardEntry {
        pub avatar_id: u32,
        #[serde(default)]
        pub fetter_level: u32,
        pub reward_id: u32,
        #[serde(default)]
        pub item_id: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct FetterRewardsResources {
        #[serde(default)]
        pub rewards: Vec<FetterRewardEntry>,
        #[serde(default)]
        pub avatar_fetters: BTreeMap<String, Vec<u32>>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ArtifactRecommendEntry {
        pub avatar_id: u32,
        #[serde(default)]
        pub skill_depot_id: u32,
        #[serde(default)]
        pub sets: Vec<u32>,
        #[serde(default)]
        pub set_plans: Vec<Vec<u32>>,
        #[serde(default)]
        pub sands: Vec<u32>,
        #[serde(default)]
        pub goblet: Vec<u32>,
        #[serde(default)]
        pub circlet: Vec<u32>,
        #[serde(default)]
        pub substats: Vec<u32>,
        #[serde(default)]
        pub talents: Vec<u32>,
        #[serde(default)]
        pub weapons: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ArtifactRecommendsResources {
        #[serde(default)]
        pub rows: Vec<ArtifactRecommendEntry>,
        #[serde(default)]
        pub set_relics: BTreeMap<String, [u32; 5]>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BeyondDollResources {
        #[serde(default)]
        pub doll_boy_ids: Vec<u32>,
        #[serde(default)]
        pub doll_girl_ids: Vec<u32>,
        #[serde(default)]
        pub doll_ids_by_traveler: BTreeMap<u32, Vec<u32>>,
        #[serde(default)]
        pub boy_voices: Vec<u32>,
        #[serde(default)]
        pub girl_voices: Vec<u32>,
        #[serde(default)]
        pub costume_ids: Vec<u32>,
        #[serde(default)]
        pub suit_ids: Vec<u32>,
        #[serde(default)]
        pub slots_by_costume: BTreeMap<u32, Vec<BeyondCostumeSlot>>,
        #[serde(default)]
        pub active_wardrobe_slot: u32,
        #[serde(default)]
        pub wardrobe_operations: Option<BeyondWardrobeOperations>,
        #[serde(default)]
        pub emojis: BTreeMap<u32, u32>,
        #[serde(default)]
        pub poses: BTreeMap<u32, u32>,
        #[serde(default)]
        pub transfer_effects: BTreeMap<u32, u32>,
        #[serde(default)]
        pub expression_types: Option<BeyondExpressionTypes>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BeyondExpressionTypes {
        pub emoji: i32,
        pub pose: i32,
        pub suit_pose: i32,
        pub golden_pose: i32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BeyondWardrobeOperations {
        pub operation_shift: u32,
        pub save: u32,
        pub add: u32,
        pub change: u32,
        pub pre_import: u32,
        pub import: u32,
        pub save_trial: u32,
        pub change_to_trial: u32,
        pub change_to_normal: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BeyondCostumeSlot {
        pub slot_index: u32,
        pub appearance: bool,
        #[serde(default)]
        pub part_index: Option<u32>,
    }

    impl BeyondDollResources {
        pub fn is_doll_avatar(&self, avatar_id: u32) -> bool {
            self.doll_boy_ids.contains(&avatar_id) || self.doll_girl_ids.contains(&avatar_id)
        }

        pub fn outfit_pieces(
            &self,
            ids: impl IntoIterator<Item = u32>,
        ) -> Result<
            (
                Vec<super::BeyondCostumePieceInfo>,
                Vec<super::BeyondCostumePieceInfo>,
            ),
            u32,
        > {
            self.slot_outfit_pieces(ids.into_iter().map(|costume_id| {
                super::BeyondCostumePieceInfo {
                    costume_id,
                    costume_slot_index: 0,
                }
            }))
        }

        fn slot_outfit_pieces(
            &self,
            pieces: impl IntoIterator<Item = super::BeyondCostumePieceInfo>,
        ) -> Result<
            (
                Vec<super::BeyondCostumePieceInfo>,
                Vec<super::BeyondCostumePieceInfo>,
            ),
            u32,
        > {
            let mut equipped =
                BTreeMap::<u32, (bool, super::BeyondCostumePieceInfo, Vec<(bool, u32)>)>::new();
            for piece in pieces {
                let costume_id = piece.costume_id;
                let slots = self.slots_by_costume.get(&costume_id).ok_or(costume_id)?;
                let part_index = piece.costume_slot_index;
                let coverage: Vec<_> = slots
                    .iter()
                    .filter(|slot| slot.part_index == Some(part_index))
                    .map(|slot| (slot.appearance, slot.slot_index))
                    .collect();
                let appearance = coverage.first().ok_or(costume_id)?.0;
                if coverage.iter().any(|slot| slot.0 != appearance) {
                    return Err(costume_id);
                }
                equipped.retain(|&id, (_, _, current)| {
                    id != costume_id && !current.iter().any(|slot| coverage.contains(slot))
                });
                equipped.insert(costume_id, (appearance, piece, coverage));
            }
            let mut ordered: Vec<_> = equipped.into_values().collect();
            ordered.sort_by_key(|(_, _, coverage)| coverage[0]);
            let mut costume = Vec::new();
            let mut appearance = Vec::new();
            for (is_appearance, piece, _) in ordered {
                if is_appearance {
                    appearance.push(piece);
                } else {
                    costume.push(piece);
                }
            }
            Ok((costume, appearance))
        }

        pub fn normalize_wardrobe_outfit(
            &self,
            outfit: &mut super::BeyondCostumeSetInfo,
        ) -> Result<(), u32> {
            let pieces = outfit
                .costume_set
                .iter()
                .chain(&outfit.makeup_set)
                .flat_map(|set| set.piece_info.iter().cloned());
            let (costume, appearance) = self.slot_outfit_pieces(pieces)?;
            if !costume.is_empty() || outfit.costume_set.is_some() {
                outfit
                    .costume_set
                    .get_or_insert_with(Default::default)
                    .piece_info = costume;
            }
            if !appearance.is_empty() || outfit.makeup_set.is_some() {
                outfit
                    .makeup_set
                    .get_or_insert_with(Default::default)
                    .piece_info = appearance;
            }
            Ok(())
        }

        pub fn wardrobe_snapshot(
            &self,
        ) -> Option<super::extended_features::BydCostumeInfoInitializedNotify> {
            use super::extended_features::{
                BeyondOwnedCostume, BydCostumeEntry, BydCostumeInfoInitializedNotify,
                CostumeInitializedEntry, CostumePoseIdEntry,
            };
            let ids: BTreeSet<_> = self
                .costume_ids
                .iter()
                .chain(&self.suit_ids)
                .copied()
                .filter(|&id| id != 0)
                .collect();
            if ids.is_empty() {
                return None;
            }
            Some(BydCostumeInfoInitializedNotify {
                beyond_owned_costume_list: ids
                    .into_iter()
                    .map(|costume_id| BeyondOwnedCostume {
                        costume_id,
                        owned_costume_id: costume_id,
                        expire_time: 0,
                    })
                    .collect(),
                byd_costume_entry_list: self
                    .emojis
                    .iter()
                    .map(|(&config, &item)| BydCostumeEntry {
                        byd_costume_id: config,
                        costume_id: item,
                    })
                    .collect(),
                costume_pose_id_entry_list: self
                    .poses
                    .iter()
                    .map(|(&config, &item)| CostumePoseIdEntry {
                        pose_id: config,
                        costume_id: item,
                    })
                    .collect(),
                costume_initialized_entry_list: self
                    .transfer_effects
                    .iter()
                    .map(|(&config, &item)| CostumeInitializedEntry {
                        initialized_id: config,
                        costume_id: item,
                    })
                    .collect(),
                beyond_flag: true,
                ..Default::default()
            })
        }
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BeyondHallEntry {
        pub hall_id: u32,
        #[serde(default)]
        pub config_hall_id: u32,
        #[serde(default)]
        pub is_public: bool,
        #[serde(default)]
        pub has_scene_group: bool,
        pub main_scene_id: u32,
        #[serde(default)]
        pub edit_scene_id: u32,
        #[serde(default)]
        pub default_time: u32,
        #[serde(default)]
        pub default_bgm_id: u32,
        #[serde(default)]
        pub archive_name: String,
        #[serde(default)]
        pub born_pos: [f32; 3],
        #[serde(default)]
        pub born_rot: [f32; 3],
        #[serde(default)]
        pub crystal_pos: [f32; 3],
        #[serde(default)]
        pub crystal_rot: [f32; 3],
        #[serde(default)]
        pub crystal_gadget_id: u32,
    }

    impl BeyondHallEntry {
        pub fn client_config_id(&self) -> u32 {
            if self.config_hall_id != 0 {
                self.config_hall_id
            } else {
                self.hall_id
            }
        }
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BeyondSceneSpawnEntry {
        pub scene_id: u32,
        #[serde(default)]
        pub is_edit: bool,
        #[serde(default)]
        pub pos: [f32; 3],
        #[serde(default)]
        pub rot: [f32; 3],
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct PublishedBeyondPlay {
        pub scene_id: u32,
        pub dungeon_id: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BeyondActivityScheduleEntry {
        pub activity_id: u32,
        pub schedule_id: u32,
        #[serde(default)]
        pub watcher_ids: Vec<u32>,
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    pub struct BeyondStarterPresets {
        #[serde(default)]
        pub boy: Vec<u32>,
        #[serde(default)]
        pub girl: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BeyondProtocolConstants {
        #[serde(default = "default_private_hall_key_prop")]
        pub prop_private_hall_key: u32,
        #[serde(default = "default_enter_type_hall")]
        pub enter_type_hall: u32,
        #[serde(default = "default_enter_type_beyond")]
        pub enter_type_beyond: u32,
        #[serde(default = "default_hall_type_public")]
        pub hall_type_public: u32,
        #[serde(default = "default_hall_type_private")]
        pub hall_type_private: u32,
        #[serde(default = "default_auth_mode_freedom")]
        pub auth_mode_freedom: u32,
        #[serde(default = "default_auth_mode_passcode")]
        pub auth_mode_passcode: u32,
        #[serde(default = "default_auth_mode_invite")]
        pub auth_mode_invite: u32,
        #[serde(default = "default_chat_channel_hall")]
        pub chat_channel_hall: u32,
        #[serde(default = "default_world_type_player")]
        pub world_type_player: u32,
        #[serde(default = "default_world_type_beyond")]
        pub world_type_beyond: u32,
        #[serde(default = "default_world_type_hall")]
        pub world_type_hall: u32,
    }

    fn default_private_hall_key_prop() -> u32 {
        10060
    }
    fn default_enter_type_hall() -> u32 {
        14
    }
    fn default_enter_type_beyond() -> u32 {
        13
    }
    fn default_hall_type_public() -> u32 {
        1
    }
    fn default_hall_type_private() -> u32 {
        2
    }
    fn default_auth_mode_freedom() -> u32 {
        3
    }
    fn default_auth_mode_passcode() -> u32 {
        2
    }
    fn default_auth_mode_invite() -> u32 {
        1
    }
    fn default_chat_channel_hall() -> u32 {
        16
    }
    fn default_world_type_player() -> u32 {
        1
    }
    fn default_world_type_beyond() -> u32 {
        3
    }
    fn default_world_type_hall() -> u32 {
        4
    }

    impl Default for BeyondProtocolConstants {
        fn default() -> Self {
            Self {
                prop_private_hall_key: default_private_hall_key_prop(),
                enter_type_hall: default_enter_type_hall(),
                enter_type_beyond: default_enter_type_beyond(),
                hall_type_public: default_hall_type_public(),
                hall_type_private: default_hall_type_private(),
                auth_mode_freedom: default_auth_mode_freedom(),
                auth_mode_passcode: default_auth_mode_passcode(),
                auth_mode_invite: default_auth_mode_invite(),
                chat_channel_hall: default_chat_channel_hall(),
                world_type_player: default_world_type_player(),
                world_type_beyond: default_world_type_beyond(),
                world_type_hall: default_world_type_hall(),
            }
        }
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    pub struct BeyondHallResources {
        #[serde(default)]
        pub halls: Vec<BeyondHallEntry>,
        #[serde(default)]
        pub scene_spawns: Vec<BeyondSceneSpawnEntry>,
        #[serde(default)]
        pub published_play: Option<PublishedBeyondPlay>,
        #[serde(default)]
        pub tag_ids: Vec<u32>,
        #[serde(default)]
        pub playable_bgm_ids: Vec<u32>,
        #[serde(default)]
        pub facility_ids: Vec<u32>,
        #[serde(default)]
        pub theme_unlock_items: Vec<BeyondHallThemeUnlock>,
        #[serde(default)]
        pub widget_ids: Vec<u32>,
        #[serde(default)]
        pub profile_tag_ids: Vec<u32>,
        #[serde(default)]
        pub latest_season_id: u32,
        #[serde(default)]
        pub max_player_level: u32,
        #[serde(default)]
        pub latest_bp_schedule_id: u32,
        #[serde(default)]
        pub bp_schedule_ids: Vec<u32>,
        #[serde(default)]
        pub activity_schedules: Vec<BeyondActivityScheduleEntry>,
        #[serde(default)]
        pub starter_presets: BeyondStarterPresets,
        #[serde(default)]
        pub protocol_constants: BeyondProtocolConstants,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BeyondHallThemeUnlock {
        pub theme_id: u32,
        pub item_id: u32,
    }

    impl BeyondHallResources {
        pub fn default_public_hall(&self) -> Option<&BeyondHallEntry> {
            self.halls
                .iter()
                .filter(|h| h.is_public && h.has_scene_group && h.client_config_id() == h.hall_id)
                .max_by_key(|h| (h.main_scene_id, h.hall_id))
                .or_else(|| {
                    self.halls
                        .iter()
                        .filter(|h| h.is_public && h.has_scene_group)
                        .max_by_key(|h| (h.main_scene_id, h.hall_id))
                })
                .or_else(|| {
                    self.halls
                        .iter()
                        .filter(|h| h.is_public)
                        .max_by_key(|h| (h.main_scene_id, h.hall_id))
                })
        }

        pub fn default_private_hall(&self) -> Option<&BeyondHallEntry> {
            self.halls
                .iter()
                .filter(|h| !h.is_public && h.has_scene_group && h.client_config_id() == h.hall_id)
                .max_by_key(|h| (h.main_scene_id, h.hall_id))
                .or_else(|| {
                    self.halls
                        .iter()
                        .filter(|h| !h.is_public && h.has_scene_group)
                        .max_by_key(|h| (h.main_scene_id, h.hall_id))
                })
                .or_else(|| {
                    self.halls
                        .iter()
                        .filter(|h| !h.is_public)
                        .max_by_key(|h| (h.main_scene_id, h.hall_id))
                })
        }

        pub fn find_hall(&self, hall_id: u32) -> Option<&BeyondHallEntry> {
            self.halls.iter().find(|h| h.hall_id == hall_id)
        }

        pub fn find_hall_by_scene(&self, scene_id: u32) -> Option<&BeyondHallEntry> {
            self.halls.iter().find(|h| {
                h.main_scene_id == scene_id || (h.edit_scene_id != 0 && h.edit_scene_id == scene_id)
            })
        }

        pub fn is_hall_scene(&self, scene_id: u32) -> bool {
            self.scene_spawns
                .iter()
                .any(|s| s.scene_id == scene_id && !s.is_edit)
                || self.find_hall_by_scene(scene_id).is_some()
        }

        pub fn spawn_for_scene(&self, scene_id: u32) -> Option<([f32; 3], [f32; 3])> {
            if let Some(s) = self.scene_spawns.iter().find(|s| s.scene_id == scene_id) {
                if s.pos != [0.0, 0.0, 0.0] {
                    return Some((s.pos, s.rot));
                }
            }
            if let Some(h) = self.find_hall_by_scene(scene_id) {
                if h.born_pos != [0.0, 0.0, 0.0] {
                    return Some((h.born_pos, h.born_rot));
                }
                if h.crystal_pos != [0.0, 0.0, 0.0] {
                    return Some((h.crystal_pos, h.crystal_rot));
                }
            }
            None
        }

        pub fn default_tags(&self) -> Vec<u32> {
            self.tag_ids.iter().copied().take(3).collect()
        }
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct SalvageMaterialEntry {
        pub item_id: u32,
        #[serde(default)]
        pub exp: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ReliquaryDecomposeEntry {
        pub id: u32,
        #[serde(default)]
        pub need_count: u32,
        #[serde(default)]
        pub need_rank: u32,
        #[serde(default)]
        pub reward_preview_id: u32,
        #[serde(default)]
        pub max_inputs: u32,
        #[serde(default)]
        pub outputs: Vec<ReliquaryDecomposeOutput>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ReliquaryDecomposeOutput {
        pub item_id: u32,
        pub set_id: u32,
        pub rank: u32,
        pub weight: u32,
        pub initial_level: u32,
        pub initial_affix_count: usize,
        pub main_depot: u32,
        pub affix_depot: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct HuntingOfferEntry {
        pub refresh_id: u32,
        #[serde(default)]
        pub city_id: u32,
        #[serde(default)]
        pub region_id: u32,
        #[serde(default)]
        pub difficulty: u32,
        #[serde(default)]
        pub reward_id: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct DailyTaskEntry {
        pub task_id: u32,
        #[serde(default)]
        pub city_id: u32,
        #[serde(default)]
        pub reward_id: u32,
        #[serde(default)]
        pub finish_progress: u32,
        #[serde(default)]
        pub task_type: String,
        #[serde(default)]
        pub finish_type: String,
        #[serde(default)]
        pub finish_param1: u32,
        #[serde(default)]
        pub finish_param2: u32,
        #[serde(default)]
        pub quest_id: u32,
        #[serde(default)]
        pub rarity: u32,
        #[serde(default)]
        pub pool_id: u32,
        #[serde(default)]
        pub scene_id: u32,
        #[serde(default)]
        pub position: Option<[f32; 3]>,
        #[serde(default)]
        pub new_groups: Vec<u32>,
        #[serde(default)]
        pub old_groups: Vec<u32>,
        #[serde(default)]
        pub enter_distance: f32,
        #[serde(default)]
        pub exit_distance: f32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct DailyRewardTier {
        pub min_player_level: u32,
        pub max_player_level: u32,
        #[serde(default)]
        pub score_preview: u32,
        pub task_previews: BTreeMap<u32, u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct DailyRewardItem {
        #[serde(default)]
        pub id: u32,
        #[serde(default)]
        pub count: String,
    }
    #[derive(Debug, Clone, Deserialize)]
    pub struct WishPresentation {
        pub kind: String,
        #[serde(default)]
        pub tab: String,
        #[serde(default)]
        pub element: String,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GachaBannerTemplateEntry {
        #[serde(default)]
        pub avatar_cards: std::collections::BTreeMap<u32, u32>,
        #[serde(default)]
        pub presentation: Option<WishPresentation>,
        #[serde(default)]
        pub artwork: Vec<String>,
        pub schedule_id: u32,
        pub gacha_type: u32,
        pub panel: String,
        #[serde(default)]
        pub prefab: String,
        #[serde(default)]
        pub preview: String,
        #[serde(default)]
        pub title_id: String,
        #[serde(default)]
        pub history_url: String,
        #[serde(default)]
        pub regional_history_url: String,
        #[serde(default)]
        pub details_url: String,
        #[serde(default)]
        pub regional_details_url: String,
        #[serde(default)]
        pub cost_item: u32,
        #[serde(default)]
        pub five_stars: Vec<u32>,
        #[serde(default)]
        pub four_stars: Vec<u32>,
        #[serde(default)]
        pub chronicle_five_stars: Vec<u32>,
        #[serde(default)]
        pub gacha_flag: bool,
        #[serde(default)]
        pub wish_max_progress: u32,
        #[serde(default)]
        pub sort: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct CoopChapterFullEntry {
        pub id: u32,
        #[serde(default)]
        pub point_ids: Vec<u32>,
        #[serde(default)]
        pub ending_ids: Vec<u32>,
        #[serde(default)]
        pub reward_ids: Vec<u32>,
        #[serde(default)]
        pub cg_ids: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct PersonalLinePresentation {
        pub accepted_rows: Option<bool>,
        pub reason: Option<String>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ExtendedGameplayResources {
        #[serde(default)]
        pub home_bgm_ids: Vec<u32>,
        #[serde(default)]
        pub furniture_formulas: Vec<u32>,
        #[serde(default)]
        pub furniture_suites: Vec<u32>,
        #[serde(default)]
        pub home_limit_goods: Vec<u32>,
        #[serde(default)]
        pub personal_lines: Vec<u32>,
        #[serde(default)]
        pub personal_line_presentation: Option<PersonalLinePresentation>,
        #[serde(default)]
        pub personal_key_limit: u32,
        #[serde(default)]
        pub personal_daily_per_key: u32,
        #[serde(default)]
        pub personal_line_chapters: Vec<u32>,
        #[serde(default)]
        pub personal_line_parent_quests: Vec<u32>,
        #[serde(default)]
        pub adventure_glossary_quests: Vec<u32>,
        #[serde(default)]
        pub adventure_glossary_parent_quests: Vec<u32>,
        #[serde(default)]
        pub coop_chapters: Vec<u32>,
        #[serde(default)]
        pub coop_points: Vec<u32>,
        #[serde(default)]
        pub music_albums: Vec<u32>,
        #[serde(default)]
        pub fireworks_ids: Vec<u32>,
        #[serde(default)]
        pub weather_areas: Vec<u32>,
        #[serde(default)]
        pub game_day_duration_ms: u64,
        #[serde(default)]
        pub trial_dungeons: Vec<u32>,
        #[serde(default)]
        pub reunion_signins: Vec<u32>,
        #[serde(default)]
        pub beyond_halls: Vec<u32>,
        #[serde(default)]
        pub tower_floors: Vec<u32>,
        #[serde(default)]
        pub latest_tower_schedule: u32,
        #[serde(default)]
        pub home_modules: Vec<u32>,
        #[serde(default)]
        pub blossom_refreshes: Vec<u32>,
        #[serde(default)]
        pub tutorial_ids: Vec<u32>,
        #[serde(default)]
        pub wood_item_ids: Vec<u32>,
        #[serde(default)]
        pub salvage_materials: Vec<SalvageMaterialEntry>,
        #[serde(default)]
        pub reliquary_decomposes: Vec<ReliquaryDecomposeEntry>,
        #[serde(default)]
        pub reliquary_ranks: BTreeMap<u32, u32>,
        #[serde(default)]
        pub reliquary_drop_outputs: BTreeMap<u32, ReliquaryDecomposeOutput>,
        #[serde(default)]
        pub reliquary_main_pools: BTreeMap<u32, Vec<(u32, u32, u32)>>,
        #[serde(default)]
        pub reliquary_affix_pools: BTreeMap<u32, Vec<(u32, u32, u32)>>,
        #[serde(default)]
        pub hunting_offers: Vec<HuntingOfferEntry>,
        #[serde(default)]
        pub daily_tasks: Vec<DailyTaskEntry>,
        #[serde(default)]
        pub daily_attendance: Option<DailyAttendanceRules>,
        #[serde(default)]
        pub daily_rewards: Vec<DailyRewardTier>,
        #[serde(default)]
        pub daily_reward_previews: BTreeMap<u32, Vec<DailyRewardItem>>,
        #[serde(default)]
        pub gacha_banners: Vec<GachaBannerTemplateEntry>,
        #[serde(default)]
        pub tree_type_to_wood: BTreeMap<String, u32>,
        #[serde(default)]
        pub tree_drop_reason: Option<u32>,
        #[serde(default)]
        pub wood_attract_delay_ms: BTreeMap<u32, u64>,
        #[serde(default)]
        pub wood_drop_gadgets: BTreeMap<u32, u32>,
        #[serde(default)]
        pub coop_chapters_full: Vec<CoopChapterFullEntry>,
        #[serde(default)]
        pub quest_event_archives: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct DailyAttendanceRules {
        pub resin_per_slot: u32,
        pub points_per_slot: u32,
        pub slots: u32,
    }

    impl DailyAttendanceRules {
        pub fn max_points(&self) -> u32 {
            self.points_per_slot.saturating_mul(self.slots)
        }
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BattlePassPlanDetailEntry {
        pub plan_id: u32,
        pub option_id: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BattlePassRewardSlotEntry {
        pub reward_id: u32,
        #[serde(default)]
        pub items: Vec<[u32; 2]>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BattlePassLevelRewardEntry {
        pub index_id: u32,
        pub level: u32,
        #[serde(default)]
        pub free_rewards: Vec<BattlePassRewardSlotEntry>,
        #[serde(default)]
        pub paid_rewards: Vec<BattlePassRewardSlotEntry>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BattlePassMissionEntry {
        pub mission_id: u32,
        #[serde(default)]
        pub schedule_id: u32,
        #[serde(default)]
        pub total_progress: u32,
        #[serde(default)]
        pub add_point: u32,
        #[serde(default = "default_mission_type")]
        pub mission_type: u32,
    }

    fn default_mission_type() -> u32 {
        1
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BattlePassResources {
        #[serde(default)]
        pub schedule_id: u32,
        #[serde(default)]
        pub buy_level_cost: u32,
        #[serde(default)]
        pub extra_paid_reward_id: u32,
        #[serde(default)]
        pub cycle_count: u32,
        #[serde(default)]
        pub plan_options: Vec<u32>,
        #[serde(default)]
        pub plan_details: Vec<BattlePassPlanDetailEntry>,
        #[serde(default)]
        pub rewards: Vec<BattlePassLevelRewardEntry>,
        #[serde(default)]
        pub missions: Vec<BattlePassMissionEntry>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct AnecdoteEntry {
        pub id: u32,
        #[serde(default)]
        pub npc_id: u32,
        #[serde(default)]
        pub scene_id: u32,
        #[serde(default)]
        pub quest_id: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct AnecdotesResources {
        #[serde(default)]
        pub area_ids: Vec<u32>,
        #[serde(default)]
        pub anecdotes: Vec<AnecdoteEntry>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ReputationRequestEntry {
        pub request_id: u32,
        #[serde(default)]
        pub quest_id: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ReputationCityEntry {
        pub city_id: u32,
        #[serde(default)]
        pub max_level: u32,
        #[serde(default)]
        pub virtual_item_id: u32,
        #[serde(default)]
        pub explore_ids: Vec<u32>,
        #[serde(default)]
        pub parent_quest_ids: Vec<u32>,
        #[serde(default)]
        pub requests: Vec<ReputationRequestEntry>,
        #[serde(default)]
        pub level_rewards: BTreeMap<u32, Vec<[u32; 2]>>,
        #[serde(default)]
        pub explore_rewards: BTreeMap<u32, Vec<[u32; 2]>>,
        #[serde(default)]
        pub quest_rewards: BTreeMap<u32, Vec<[u32; 2]>>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ReputationResources {
        #[serde(default)]
        pub cities: Vec<ReputationCityEntry>,
        #[serde(default)]
        pub tribal_ids: Vec<u32>,
        #[serde(default)]
        pub snez_stages: Vec<u32>,
        #[serde(default)]
        pub talk_cities: BTreeMap<u32, u32>,
        #[serde(default)]
        pub forge_talk_ids: std::collections::BTreeSet<u32>,
        #[serde(default)]
        pub gallant_path_talk_ids: std::collections::BTreeSet<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ExpeditionEntry {
        pub id: u32,
        #[serde(default)]
        pub city_id: u32,
        #[serde(default)]
        pub rewards_by_hour: BTreeMap<u32, Vec<[u32; 3]>>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ExpeditionsResources {
        #[serde(default)]
        pub open_ids: Vec<u32>,
        #[serde(default)]
        pub expeditions: Vec<ExpeditionEntry>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ConsumablesResources {
        #[serde(default)]
        pub revive_ids: Vec<u32>,
        #[serde(default)]
        pub heal_ids: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct PhlogistonWaypointEntry {
        pub scene_id: u32,
        pub point_id: u32,
        #[serde(default)]
        pub area_id: u32,
        #[serde(default)]
        pub is_statue: bool,
        pub x: f32,
        pub y: f32,
        pub z: f32,
        #[serde(default)]
        pub landing: Option<[f32; 3]>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct PhlogistonMixinCostEntry {
        pub ability_hash: u32,
        #[serde(default = "default_neg_one")]
        pub modifier_config: i32,
        pub cost_per_tick: f32,
        #[serde(default)]
        pub rate_per_sec: f32,
        #[serde(default)]
        pub interval: f32,
    }

    fn default_neg_one() -> i32 {
        -1
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct PhlogistonRecovery {
        pub amount: f32,
        pub interval: f32,
        pub radius: f32,
        pub height: f32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct PhlogistonResources {
        #[serde(default)]
        pub area_ability: String,
        #[serde(default)]
        pub recharge_gadget_id: Option<u32>,
        #[serde(default)]
        pub recharge_ability: String,
        #[serde(default)]
        pub recharge_state: Option<u32>,
        #[serde(default)]
        pub recovery: Option<PhlogistonRecovery>,
        #[serde(default)]
        pub team_key: String,
        #[serde(default)]
        pub team_limit: f32,
        #[serde(default)]
        pub vehicle_limit: f32,
        #[serde(default)]
        pub scenes: Vec<u32>,
        #[serde(default)]
        pub area_ids: Vec<u32>,
        #[serde(default)]
        pub area2_ids: Vec<u32>,
        #[serde(default)]
        pub waypoints: Vec<PhlogistonWaypointEntry>,
        #[serde(default)]
        pub region_anchors: Vec<(u32, u32, f32, f32)>,
        #[serde(default)]
        pub mixin_costs: Vec<PhlogistonMixinCostEntry>,
    }

    impl PhlogistonResources {
        pub fn mixin_cost(&self, ability_hash: u32, modifier_config: i32) -> Option<f32> {
            self.mixin_costs
                .iter()
                .find(|e| e.ability_hash == ability_hash && e.modifier_config == modifier_config)
                .map(|e| e.cost_per_tick)
        }
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct LocalLegendGroupEntry {
        pub id: u32,
        #[serde(default)]
        pub order: u32,
        #[serde(default)]
        pub is_end: bool,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct LocalLegendRewardEntry {
        pub id: u32,
        #[serde(default)]
        pub reward_id: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct LocalLegendEntry {
        pub id: u32,
        #[serde(default)]
        pub monster_id: u32,
        #[serde(default)]
        pub monster_ids: Vec<u32>,
        #[serde(default)]
        pub watcher_ids: Vec<u32>,
        #[serde(default)]
        pub scene_id: u32,
        #[serde(default)]
        pub x: f32,
        #[serde(default)]
        pub y: f32,
        #[serde(default)]
        pub z: f32,
    }

    impl LocalLegendEntry {
        pub fn models(&self) -> impl Iterator<Item = u32> + '_ {
            std::iter::once(self.monster_id)
                .filter(|&id| id != 0)
                .chain(
                    self.monster_ids
                        .iter()
                        .copied()
                        .filter(|&id| id != 0 && id != self.monster_id),
                )
        }
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct LegendLocation {
        pub scene: u32,
        pub position: [f32; 3],
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct LocalLegendsResources {
        #[serde(default)]
        pub marker_globals: std::collections::BTreeMap<String, f32>,
        #[serde(default)]
        pub locations: std::collections::BTreeMap<u32, LegendLocation>,
        #[serde(default)]
        pub watcher_rewards: std::collections::BTreeMap<u32, Vec<(u32, u32)>>,
        #[serde(default)]
        pub groups: Vec<LocalLegendGroupEntry>,
        #[serde(default)]
        pub group_rewards: Vec<LocalLegendRewardEntry>,
        #[serde(default)]
        pub legends: Vec<LocalLegendEntry>,
        #[serde(default)]
        pub watcher_ids: Vec<u32>,
        #[serde(default)]
        pub prerequisite_quests: Vec<PrerequisiteQuestEntry>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct NpcBornResources {
        #[serde(default)]
        pub statue_groups: HashMap<String, Vec<(u32, u32)>>,
        #[serde(default)]
        pub scene_groups: HashMap<String, Vec<(u32, u32, f32, f32, f32)>>,
        #[serde(default)]
        pub npc_positions: HashMap<u32, BTreeMap<u32, [f32; 3]>>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct MonsterResources {
        #[serde(default)]
        pub definitions: Vec<(u32, f32, f32, f32, bool, Vec<u32>)>,
        #[serde(default)]
        pub combat: Vec<(u32, Vec<(u32, f32)>)>,
        #[serde(default)]
        pub display: Vec<(u32, u32, Vec<u32>)>,
        #[serde(default)]
        pub titles: std::collections::BTreeMap<u32, String>,
        #[serde(default)]
        pub equipment: Vec<(u32, Vec<u32>)>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GcgInvitationLocation {
        pub scene: u32,
        pub seat: u32,
        pub player_position: [f32; 3],
        pub player_rotation: [f32; 3],
    }

    #[derive(Debug, Clone, Copy, Deserialize)]
    #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
    pub enum GcgInitiative {
        #[serde(rename = "SELF")]
        SelfPlayer,
        Random,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GcgInvitationDuel {
        pub rule_id: u32,
        #[serde(default)]
        pub round_draw_count: Option<usize>,
        #[serde(default)]
        pub separate_reroll_phase: bool,
        pub opponent_deck_id: u32,
        pub opponent_characters: Vec<u32>,
        pub opponent_cards: Vec<u32>,
        pub initiative: Option<GcgInitiative>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GcgDuelLocation {
        pub dungeon: u32,
        pub scene: u32,
        pub position: [f32; 3],
        pub rotation: [f32; 3],
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GcgDeckResources {
        #[serde(skip)]
        pub source_fingerprint: Option<u64>,
        pub collectible_ids: std::collections::BTreeSet<u32>,
        pub character_ids: std::collections::BTreeSet<u32>,
        pub slot_ids: std::collections::BTreeSet<u32>,
        #[serde(default)]
        pub card_back_ids: std::collections::BTreeSet<u32>,
        #[serde(default)]
        pub field_ids: std::collections::BTreeSet<u32>,
        #[serde(default)]
        pub invitation_levels: BTreeMap<u32, Vec<u32>>,
        #[serde(default)]
        pub invitation_duels: BTreeMap<u32, GcgInvitationDuel>,
        #[serde(default)]
        pub world_challenge_levels: BTreeMap<u32, u32>,
        #[serde(default)]
        pub duel_location: Option<GcgDuelLocation>,
        #[serde(default)]
        pub invitation_avatars: BTreeMap<u32, u32>,
        #[serde(default)]
        pub invitation_elements: BTreeMap<u32, u32>,
        #[serde(default)]
        pub invitation_location: Option<GcgInvitationLocation>,
        pub starter_cards: Vec<u32>,
        pub starter_characters: Vec<u32>,
        #[serde(default)]
        pub card_faces: BTreeMap<u32, std::collections::BTreeSet<u32>>,
        #[serde(default)]
        pub growth_levels: std::collections::BTreeSet<u32>,
        #[serde(default)]
        pub levels_with_rewards: std::collections::BTreeSet<u32>,
        #[serde(default)]
        pub max_proficiency: BTreeMap<u32, u32>,
        #[serde(default)]
        pub proficiency_reward_indices: BTreeMap<u32, std::collections::BTreeSet<u32>>,
        #[serde(default)]
        pub world_challenge_ids: Vec<u32>,
        #[serde(default)]
        pub boss_challenges: BTreeMap<u32, Vec<u32>>,
        #[serde(default)]
        pub character_stats: BTreeMap<u32, GcgCharacterCardStats>,
        #[serde(default)]
        pub combat_skills: BTreeMap<u32, GcgCombatSkill>,
        #[serde(default)]
        pub elemental_rule_sets: BTreeMap<u32, GcgElementalRules>,
        #[serde(default)]
        pub cost_type_ids: BTreeMap<String, u32>,
        #[serde(default)]
        pub action_card_costs: BTreeMap<u32, BTreeMap<String, u32>>,
        #[serde(default)]
        pub action_card_skills: BTreeMap<u32, Vec<u32>>,
        #[serde(default)]
        pub support_card_ids: std::collections::BTreeSet<u32>,
        #[serde(default)]
        pub equipment_card_slots: BTreeMap<u32, String>,
        #[serde(default)]
        pub direct_food_heals: BTreeMap<u32, u32>,
        #[serde(default)]
        pub end_phase_food_heals: BTreeMap<u32, GcgEndPhaseFoodHeal>,
        #[serde(default)]
        pub damage_food_effects: BTreeMap<u32, GcgDamageFoodEffect>,
        #[serde(default)]
        pub active_shield_cards: BTreeMap<u32, GcgActiveShield>,
        #[serde(default)]
        pub summon_events: BTreeMap<u32, GcgSummonEvent>,
        #[serde(default)]
        pub targeted_damage_events: BTreeMap<u32, GcgTargetedDamageEvent>,
        #[serde(default)]
        pub next_switch_effects: BTreeMap<u32, GcgNextSwitchEffect>,
        #[serde(default)]
        pub satiety_status_id: u32,
        #[serde(default)]
        pub satiety_tokens: BTreeMap<u32, u32>,
        #[serde(default)]
        pub week_guests: Vec<GcgWeekGuestEntry>,
        #[serde(default)]
        pub tavern_sit_points: Vec<u32>,
        #[serde(default)]
        pub tavern_stand_points: Vec<u32>,
        #[serde(default)]
        pub token_ids: GcgTokenIds,
        #[serde(default)]
        pub card_catalog: BTreeMap<u32, GcgCardMeta>,
        #[serde(default)]
        pub passive_skills: BTreeMap<u32, GcgPassiveSkill>,
    }

    impl GcgDeckResources {
        pub fn with_source_fingerprint(mut self, bytes: &[u8]) -> Self {
            self.source_fingerprint =
                Some(bytes.iter().fold(0xcbf29ce484222325u64, |hash, byte| {
                    (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
                }));
            self
        }
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    pub struct GcgTokenIds {
        #[serde(default)]
        pub hp: u32,
        #[serde(default)]
        pub max_hp: u32,
        #[serde(default)]
        pub energy: u32,
        #[serde(default)]
        pub max_energy: u32,
        #[serde(default)]
        pub life: u32,
        #[serde(default)]
        pub round_count: u32,
        #[serde(default)]
        pub counter: u32,
        #[serde(default)]
        pub henshin: u32,
        #[serde(default)]
        pub shield: u32,
        #[serde(default)]
        pub cost_decrease: u32,
        #[serde(default)]
        pub cost_increase: u32,
        #[serde(default)]
        pub special_energy: u32,
        #[serde(default)]
        pub max_special_energy: u32,
        #[serde(default)]
        pub skirk_special_energy: u32,
        #[serde(default)]
        pub max_skirk_special_energy: u32,
        #[serde(default)]
        pub frozen_status_id: u32,
        #[serde(default)]
        pub crystallize_shield_id: u32,
        #[serde(default)]
        pub dendro_core_id: u32,
        #[serde(default)]
        pub catalyzing_field_id: u32,
        #[serde(default)]
        pub burning_flame_id: u32,
        #[serde(default)]
        pub nyx_value: u32,
        #[serde(default)]
        pub bond_of_life_id: u32,
        #[serde(default)]
        pub lunar_charged_skill_id: u32,
        #[serde(default)]
        pub lunar_bloom_skill_id: u32,
        #[serde(default)]
        pub lunar_crystallize_skill_id: u32,
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    pub struct GcgChooseRule {
        #[serde(default)]
        pub camp: String,
        #[serde(default)]
        pub card_type: String,
        #[serde(default)]
        pub required_tags: Vec<String>,
        #[serde(default)]
        pub alive: bool,
        #[serde(default)]
        pub dead: bool,
        #[serde(default)]
        pub onstage: bool,
        #[serde(default)]
        pub standby: bool,
        #[serde(default)]
        pub injured: bool,
        #[serde(default)]
        pub specific_card_id: u32,
        #[serde(default)]
        pub not_has_state: u32,
        #[serde(default)]
        pub has_modify_tag: u32,
        #[serde(default)]
        pub not_has_modify_tag: u32,
        #[serde(default)]
        pub alive_char_count: u32,
        #[serde(default)]
        pub same_weapon_type_char_count: u32,
        #[serde(default)]
        pub same_weapon_type_with: u32,
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    pub struct GcgCardMeta {
        #[serde(default)]
        pub card_type: String,
        #[serde(default)]
        pub tags: Vec<String>,
        #[serde(default)]
        pub skills: Vec<u32>,
        #[serde(default)]
        pub tokens: BTreeMap<u32, u32>,
        #[serde(default)]
        pub choose_targets: Vec<GcgChooseRule>,
        #[serde(default)]
        pub related_char_id: u32,
        #[serde(default)]
        pub trigger_skill_id: u32,
        #[serde(default)]
        pub combat_action: bool,
        #[serde(default)]
        pub is_legend: bool,
        #[serde(default)]
        pub is_food: bool,
        #[serde(default)]
        pub expires_at_round_end: bool,
        #[serde(default)]
        pub play_condition: String,
        #[serde(default)]
        pub prepared_skill_id: u32,
        #[serde(default)]
        pub prepared_normal_attack: bool,
        #[serde(default)]
        pub is_nightsoul_blessing: bool,
        #[serde(default)]
        pub cooldown_card_id: u32,
        #[serde(default)]
        pub stackable: bool,
        #[serde(default)]
        pub max_stacks: u32,
        #[serde(default)]
        pub stack_field: String,
        #[serde(default)]
        pub effects: Vec<GcgSkillEffect>,
        #[serde(default)]
        pub triggers: Vec<GcgTriggeredEffect>,
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    pub struct GcgPassiveSkill {
        #[serde(default)]
        pub triggers: Vec<GcgTriggeredEffect>,
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    pub struct GcgTriggeredEffect {
        #[serde(default)]
        pub timing: String,
        #[serde(default)]
        pub once_per_round: bool,
        #[serde(default)]
        pub max_uses_per_round: u32,
        #[serde(default)]
        pub consumes_usage: bool,
        #[serde(default)]
        pub max_stacks: u32,
        #[serde(default)]
        pub damage_delta: i32,
        #[serde(default)]
        pub double_damage: bool,
        #[serde(default)]
        pub shield_points: u32,
        #[serde(default)]
        pub infusion_element: Option<u32>,
        #[serde(default)]
        pub cost_reduction: u32,
        #[serde(default)]
        pub cost_scope: String,
        #[serde(default)]
        pub unaligned_only: bool,
        #[serde(default)]
        pub stack_for_free_cost: bool,
        #[serde(default)]
        pub fast_switch: bool,
        #[serde(default)]
        pub skill_filter: String,
        #[serde(default)]
        pub element_filter: Option<u32>,
        #[serde(default)]
        pub requires_status_id: u32,
        #[serde(default)]
        pub requires_hp_max: u32,
        #[serde(default)]
        pub requires_hp_min: u32,
        #[serde(default)]
        pub requires_enemy_shield: bool,
        #[serde(default)]
        pub requires_damage_element: Option<u32>,
        #[serde(default)]
        pub requires_min_stacks: u32,
        #[serde(default)]
        pub requires_zero_dice: bool,
        #[serde(default)]
        pub requires_empty_hand: bool,
        #[serde(default)]
        pub requires_hand_le: u32,
        #[serde(default)]
        pub per_stack_damage: bool,
        #[serde(default)]
        pub consume_all_stacks: bool,
        #[serde(default)]
        pub discard_self_on_trigger: bool,
        #[serde(default)]
        pub immune_all_damage: bool,
        #[serde(default)]
        pub permanent_aura_element: Option<u32>,
        #[serde(default)]
        pub ward_element: Option<u32>,
        #[serde(default)]
        pub rebirth_heal_hp: u32,
        #[serde(default)]
        pub rebirth_infusion: Option<u32>,
        #[serde(default)]
        pub rebirth_dmg_bonus: u32,
        #[serde(default)]
        pub roll_guarantee_elements: Vec<i32>,
        #[serde(default)]
        pub collect_unused_dice_max: u32,
        #[serde(default)]
        pub replaces_card_ids: Vec<u32>,
        #[serde(default)]
        pub requires_min_damage: u32,
        #[serde(default)]
        pub requires_action_card_count: u32,
        #[serde(default)]
        pub requires_non_initial_card: bool,
        #[serde(default)]
        pub extra_switch_cost: u32,
        #[serde(default)]
        pub cancel_next_event: bool,
        #[serde(default)]
        pub transform_bloom_to_summon_id: u32,
        #[serde(default)]
        pub on_remove_or_refresh: bool,
        #[serde(default)]
        pub immune_control_and_force_switch: bool,
        #[serde(default)]
        pub requires_min_cost: u32,
        #[serde(default)]
        pub requires_card_id: u32,
        #[serde(default)]
        pub requires_skill_id: u32,
        #[serde(default)]
        pub requires_card_tags: Vec<String>,
        #[serde(default)]
        pub requires_opponent_play: bool,
        #[serde(default)]
        pub requires_even_dice: bool,
        #[serde(default)]
        pub requires_dice_le_hand: bool,
        #[serde(default)]
        pub requires_skill_already_used: bool,
        #[serde(default)]
        pub cost_element_filter: Option<u32>,
        #[serde(default)]
        pub reaction_filter: Vec<String>,
        #[serde(default)]
        pub trigger_on_either_side: bool,
        #[serde(default)]
        pub requires_active_owner: bool,
        #[serde(default)]
        pub moonsign_conversions: Vec<String>,
        #[serde(default)]
        pub actions: Vec<GcgSkillEffect>,
    }

    #[derive(Debug, Clone, Copy, Deserialize)]
    pub struct GcgNextSwitchEffect {
        pub status_id: u32,
        pub skill_id: u32,
        pub amount: u32,
        #[serde(default)]
        pub fast: bool,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GcgEndPhaseFoodHeal {
        pub status_id: u32,
        pub heal: u32,
        pub rounds: u32,
        pub token_id: u32,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum GcgDamageFoodKind {
        ReduceDamage,
        HealAfterDamage,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GcgDamageFoodEffect {
        pub status_id: u32,
        pub kind: GcgDamageFoodKind,
        pub amount: u32,
        pub uses: u32,
        pub usage_token_id: u32,
        #[serde(default)]
        pub round_token_id: Option<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GcgActiveShield {
        pub status_id: u32,
        pub points: u32,
        pub token_id: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GcgSummonEvent {
        pub summon_id: u32,
        pub excluded_summons: Vec<u32>,
        pub usage_token_id: u32,
        pub usages: u32,
        pub damage_element: u32,
        pub end_damage: u32,
        pub summon_skill_id: u32,
        pub event_skill_id: u32,
        pub initial_damage: u32,
    }

    #[derive(Debug, Clone, Copy, Deserialize)]
    pub struct GcgTargetedDamageEvent {
        pub skill_id: u32,
        pub damage: u32,
        pub element: u32,
        #[serde(default)]
        pub combat_action: bool,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GcgWeekGuestEntry {
        pub id: u32,
        pub npc_id: u32,
        pub level_id: u32,
        #[serde(default)]
        pub is_character: bool,
        #[serde(default)]
        pub use_stand_point: bool,
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    pub struct GcgCombatSkill {
        pub damage: u32,
        #[serde(default)]
        pub not_active: bool,
        #[serde(default)]
        pub damage_element: Option<u32>,
        #[serde(default)]
        pub effects: Option<Vec<GcgSkillEffect>>,
        #[serde(default)]
        pub heal_allies: u32,
        #[serde(default)]
        pub create_damage_bonus: Option<GcgElementDamageBonus>,
        #[serde(default)]
        pub create_hand_card: Option<u32>,
        #[serde(default)]
        pub upgrade_existing_hand_card: Option<u32>,
        #[serde(default)]
        pub hand_transform_token_id: Option<u32>,
        #[serde(default)]
        pub targets_own_active: bool,
        #[serde(default)]
        pub skill_tag: String,
        #[serde(default)]
        pub choose_targets: Vec<GcgChooseRule>,
        #[serde(default)]
        pub piercing_standby: u32,
        pub costs: BTreeMap<String, u32>,
        pub energy_gain: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    #[serde(tag = "type", rename_all = "snake_case")]
    pub enum GcgSkillEffect {
        HealAllies {
            amount: u32,
        },
        HealSelf {
            amount: u32,
        },
        HealActive {
            amount: u32,
        },
        HealStandby {
            amount: u32,
        },
        HealMostInjured {
            amount: u32,
        },
        HealTarget {
            amount: u32,
        },
        DealDamage {
            amount: u32,
            element: u32,
            #[serde(default)]
            target_selected: bool,
            #[serde(default)]
            target_self_side: bool,
        },
        PiercingStandby {
            amount: u32,
        },
        PiercingAll {
            amount: u32,
        },
        CreateHandCard {
            card_id: u32,
            #[serde(default)]
            upgrade: Option<GcgHandCardUpgrade>,
        },
        ApplyElementDamageBonus {
            status: GcgElementDamageBonus,
        },
        Summon {
            card_id: u32,
            #[serde(default)]
            max_usages: u32,
        },
        AddCombatStatus {
            card_id: u32,
            #[serde(default)]
            usages: u32,
            #[serde(default)]
            max_usages: u32,
        },
        AddCharacterStatus {
            card_id: u32,
            #[serde(default)]
            target_enemy: bool,
            #[serde(default)]
            target_selected: bool,
            #[serde(default)]
            usages: u32,
        },
        GrantShield {
            status_id: u32,
            points: u32,
            #[serde(default)]
            max_points: u32,
        },
        AddElementalAuraSelf {
            element: u32,
        },
        SwitchNext {
            #[serde(default)]
            target_enemy: bool,
        },
        SwitchPrev {
            #[serde(default)]
            target_enemy: bool,
        },
        DrawCards {
            count: u32,
        },
        CreateDice {
            element: i32,
            count: u32,
        },
        ConvertDice {
            count: u32,
            to_element: i32,
        },
        GainEnergy {
            scope: String,
            amount: u32,
        },
        ModifySummonUsage {
            #[serde(default)]
            target_enemy: bool,
            delta: i32,
        },
        ReviveTarget {
            hp: u32,
        },
        BalanceHpAndHeal {
            heal: u32,
        },
        RerollDice {
            rolls: u32,
        },
        PrepareSkill {
            skill_id: u32,
            turns: u32,
        },
        InsertDeckCard {
            card_id: u32,
            #[serde(default)]
            to_opponent: bool,
            #[serde(default)]
            count: u32,
        },
        TransferEquipment {
            slot: String,
        },
        Discover {
            pool: Vec<u32>,
            #[serde(default)]
            count: u32,
            #[serde(default)]
            mode: String,
        },
        GainMaxHp {
            amount: u32,
            #[serde(default)]
            scope: String,
        },
        AddStacks {
            amount: u32,
            #[serde(default)]
            max_stacks: u32,
        },
        ReturnEquipment {
            slot: String,
        },
        DiscardHand {
            count: u32,
            #[serde(default)]
            highest_cost: bool,
            #[serde(default)]
            target_enemy: bool,
        },
        DrawToCount {
            count: u32,
        },
        ReplaceHandWithDraw {
            #[serde(default)]
            extra: u32,
        },
        RemoveStatus {
            card_ids: Vec<u32>,
        },
        ApplyHandCostReduction {
            amount: u32,
            #[serde(default)]
            count: u32,
        },
        PiercingActive {
            amount: u32,
        },
        DrainEnemyEnergy {
            amount: u32,
        },
        DestroyAllSummons,
        ModifyAllSummonsUsage {
            delta: i32,
        },
        SummonRandom {
            pool: Vec<u32>,
        },
        AddEnemyCombatStatusRandom {
            pool: Vec<u32>,
        },
        SwitchToTargetAndNormalAttack,
        ApplyActiveElementToAffectedAllies,
        DrawByRound,
        DrawFilteredCard {
            #[serde(default)]
            tag: String,
            #[serde(default)]
            card_id: u32,
            #[serde(default)]
            count: u32,
        },
        CreateRandomHandCard {
            pool: Vec<u32>,
            #[serde(default)]
            count: u32,
        },
        CopyFromOpponentDeck {
            count: u32,
        },
        StealHighestCostOpponentCard,
        SwapHandsAndEqualize,
        TriggerRandomSummonEndPhase {
            #[serde(default)]
            include_enemy: bool,
        },
        SacrificeSummonForDice,
        MulliganLowestCost {
            count: u32,
        },
        ModifyEquipmentUsage {
            delta: i32,
        },
        CreateSupportCard {
            card_id: u32,
        },
        ApplyEnemyHandDebuff {
            count: u32,
            #[serde(default)]
            cost_increase: u32,
        },
        SelfPiercingDamage {
            amount: u32,
            #[serde(default)]
            all_allies: bool,
        },
        ApplyEnemyAura {
            element: u32,
        },
        ResetLegendUsage,
        RecordPlayedCard {
            #[serde(default)]
            transform_status_id: u32,
        },
        CreateRecordedCard,
        GrantExtraAction,
        ReturnDiscardedToHand {
            count: u32,
            #[serde(default)]
            cost_reduction: u32,
        },
        SetActiveHp {
            hp: u32,
            #[serde(default)]
            both_sides: bool,
        },
        SwitchOwnerToActive,
        ModifyNightsoul {
            delta: i32,
            #[serde(default)]
            trigger_at: u32,
            #[serde(default)]
            on_reach_status_id: u32,
            #[serde(default)]
            on_reach_dmg: u32,
            #[serde(default)]
            on_reach_element: u32,
        },
        ConsumeCoreAndDiscardDeckDmg {
            core_ids: Vec<u32>,
            element: u32,
        },
        TransferStatusToActive {
            card_id: u32,
        },
        RandomHealOrSelfPiercing {
            heal: u32,
            piercing: u32,
        },
        StackThresholdDamage {
            threshold: u32,
            damage: u32,
            element: u32,
        },
        StackChanceCreateStatus {
            per_stack_pct: u32,
            card_id: u32,
        },
        RemoveDice {
            count: u32,
        },
        DrawOtherSide {
            count: u32,
        },
        AddUsage {
            amount: u32,
            #[serde(default)]
            max_usages: u32,
            #[serde(default)]
            card_id: u32,
        },
        EquipModifyCard {
            card_id: u32,
        },
        TransformCard {
            new_card_id: u32,
        },
        ConsumeBondOfLife {
            #[serde(default)]
            target_enemy: bool,
            #[serde(default)]
            max_stacks: u32,
            #[serde(default)]
            dmg_per_stack: u32,
            #[serde(default)]
            dmg_element: u32,
            #[serde(default)]
            heal_per_stack: u32,
        },
        ConsumeStatusForBonus {
            card_id: u32,
            #[serde(default)]
            dmg_bonus: u32,
            #[serde(default)]
            dmg_element: u32,
            #[serde(default)]
            spawn_combat_status: u32,
        },
        DiscardDeckTop {
            count: u32,
            #[serde(default)]
            both_sides: bool,
        },
        DiscardSpecificHandCard {
            card_id: u32,
            max_count: u32,
            #[serde(default)]
            heal_most_injured_per: u32,
            #[serde(default)]
            bonus_dmg_per: u32,
            #[serde(default)]
            dmg_element: u32,
            #[serde(default)]
            spawn_enemy_status: u32,
            #[serde(default)]
            prepare_skill_id: u32,
        },
        ReturnHandToDeckBottom {
            count: u32,
            #[serde(default)]
            highest_cost: bool,
            #[serde(default)]
            target_enemy: bool,
        },
        GainSpecialEnergy {
            amount: u32,
            #[serde(default)]
            target_char_id: u32,
        },
        ConsumeAllEnergyForDamage {
            element: u32,
            #[serde(default)]
            bonus_status_id: u32,
            #[serde(default)]
            bonus_threshold: u32,
            #[serde(default)]
            base_piercing_standby: u32,
            #[serde(default)]
            bonus_piercing_standby: u32,
            #[serde(default)]
            bonus_piercing_threshold: u32,
        },
    }

    #[derive(Debug, Clone, Copy, Deserialize)]
    pub struct GcgHandCardUpgrade {
        pub card_id: u32,
        pub token_id: u32,
    }

    impl GcgCombatSkill {
        pub fn followup_effects(&self) -> std::borrow::Cow<'_, [GcgSkillEffect]> {
            if let Some(effects) = &self.effects {
                return std::borrow::Cow::Borrowed(effects);
            }
            let mut effects = Vec::new();
            if self.heal_allies != 0 {
                effects.push(GcgSkillEffect::HealAllies {
                    amount: self.heal_allies,
                });
            }
            if let Some(card_id) = self.create_hand_card {
                let upgrade = self
                    .upgrade_existing_hand_card
                    .zip(self.hand_transform_token_id)
                    .map(|(card_id, token_id)| GcgHandCardUpgrade { card_id, token_id });
                effects.push(GcgSkillEffect::CreateHandCard { card_id, upgrade });
            }
            if let Some(status) = self.create_damage_bonus.clone() {
                effects.push(GcgSkillEffect::ApplyElementDamageBonus { status });
            }
            std::borrow::Cow::Owned(effects)
        }
    }

    impl GcgSkillEffect {
        pub fn referenced_hand_cards(&self) -> impl Iterator<Item = u32> {
            match self {
                Self::CreateHandCard { card_id, upgrade } => {
                    [Some(*card_id), upgrade.map(|entry| entry.card_id)]
                }
                _ => [None, None],
            }
            .into_iter()
            .flatten()
        }
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GcgElementDamageBonus {
        pub card_id: u32,
        pub skill_ids: Vec<u32>,
        pub element: u32,
        pub token_id: u32,
        pub damage_bonus: u32,
        pub gain_on_summon: u32,
        pub usages: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GcgElementalRules {
        pub aura_tokens: BTreeMap<u32, u32>,
        pub priority_aura: u32,
        pub reactions: Vec<GcgReactionRule>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GcgReactionRule {
        pub elements: [u32; 2],
        pub skill_id: u32,
        pub damage_bonus: Option<u32>,
        #[serde(default)]
        pub force_switch: bool,
        #[serde(default)]
        pub kind: String,
        #[serde(default)]
        pub piercing_standby: u32,
        #[serde(default)]
        pub swirl_standby_dmg: u32,
        #[serde(default)]
        pub freeze_status_id: u32,
        #[serde(default)]
        pub shield_status_id: u32,
        #[serde(default)]
        pub shield_points: u32,
        #[serde(default)]
        pub shield_max: u32,
        #[serde(default)]
        pub spawn_onstage_id: u32,
        #[serde(default)]
        pub spawn_onstage_usages: u32,
        #[serde(default)]
        pub spawn_onstage_max: u32,
        #[serde(default)]
        pub spawn_summon_id: u32,
        #[serde(default)]
        pub spawn_summon_usages: u32,
        #[serde(default)]
        pub spawn_summon_max: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GcgCharacterCardStats {
        #[serde(default)]
        pub fast_switch_uses: u32,
        #[serde(default)]
        pub element: Option<String>,
        #[serde(default)]
        pub wire_element_tag: Option<u32>,
        #[serde(default)]
        pub hp: u32,
        #[serde(default)]
        pub max_energy: u32,
        #[serde(default)]
        pub energy_token_id: u32,
        #[serde(default)]
        pub max_energy_token_id: u32,
        #[serde(default)]
        pub is_special_energy: bool,
        #[serde(default)]
        pub skills: Vec<u32>,
        #[serde(default)]
        pub tags: Vec<String>,
        #[serde(default)]
        pub passives: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BlossomCampResources {
        #[serde(default)]
        pub boss_reward_policy: BossRewardPolicy,
        #[serde(default)]
        pub field_boss_main_items: BTreeMap<u32, BTreeSet<u32>>,
        #[serde(default)]
        pub boss_chests: Vec<WorldBossChest>,
        #[serde(default)]
        pub world_bosses: BTreeMap<u32, WorldBossReward>,
        #[serde(default)]
        pub dungeon_bosses: Vec<DungeonBossReward>,
        #[serde(default)]
        pub ready_state: u32,
        #[serde(default)]
        pub active_state: u32,
        #[serde(default)]
        pub resin_recharge_seconds: u64,
        #[serde(default)]
        pub reward_reason: u32,
        #[serde(default)]
        pub reward_open_state: u32,
        #[serde(default)]
        pub reward_cleanup_ms: BTreeMap<u32, u64>,
        #[serde(default)]
        pub resin_exchange: Option<ResinExchangeResources>,
        #[serde(default)]
        pub virtual_reward_items: BTreeSet<u32>,
        #[serde(default)]
        pub refreshes: Vec<BlossomRefreshEntry>,
        #[serde(default)]
        pub camps: Vec<BlossomCampEntry>,
        #[serde(default)]
        pub reward_previews: BTreeMap<u32, Vec<DailyRewardItem>>,
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    pub struct BossRewardPolicy {
        #[serde(default)]
        pub flower_clearance: f32,
        #[serde(default)]
        pub reward_level_by_world_rank: Vec<u16>,
        #[serde(default)]
        pub minimum_main_drop_by_world_rank: BTreeMap<u32, u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct WorldBossReward {
        pub preview: u32,
        pub resin: u32,
        pub gadget: u32,
        pub lifetime: u64,
        pub reason: u32,
        pub interact_type: i32,
        #[serde(default)]
        pub weekly_group: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct DungeonBossReward {
        pub scene: u32,
        pub level: u16,
        pub dungeon: u32,
        pub models: BTreeSet<u32>,
        #[serde(flatten)]
        pub reward: WorldBossReward,
    }

    impl BlossomCampResources {
        pub fn boss_reward(
            &self,
            scene: u32,
            dungeon: Option<u32>,
            model: u32,
            level: u16,
        ) -> Option<(&WorldBossReward, u16)> {
            let levels = self.dungeon_bosses.iter().filter(|row| row.scene == scene);
            if levels.clone().next().is_some() {
                return levels
                    .filter(|row| row.models.contains(&model))
                    .min_by_key(|row| {
                        (
                            Some(row.dungeon) != dungeon,
                            row.level.abs_diff(level),
                            row.level,
                        )
                    })
                    .map(|row| (&row.reward, row.level));
            }
            self.world_bosses.get(&model).map(|reward| (reward, level))
        }
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct WorldBossChest {
        pub scene: u32,
        pub group: u32,
        pub config: u32,
        pub monster_config: u32,
        pub gadget: u32,
        pub position: [f32; 3],
        pub rotation: [f32; 3],
        pub resin: u32,
        pub lifetime: u64,
        pub reason: u32,
        pub interact_type: i32,
        #[serde(default)]
        pub weekly_group: u32,
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    pub struct ResinExchangeResources {
        pub original_resin_item: u32,
        pub condensed_resin_item: u32,
        pub condensed_resin_value: u32,
        pub purchase_amount: u32,
        pub purchase_prices: Vec<u32>,
        #[serde(default)]
        pub purchase_reason: u32,
        #[serde(default)]
        pub item_use_reason: u32,
        pub refill_items: BTreeMap<u32, ResinRefillItem>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct ResinRefillItem {
        pub amount: u32,
        pub max_use_count: u32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BlossomRefreshEntry {
        pub refresh_id: u32,
        pub city_id: u32,
        pub kind: String,
        #[serde(default)]
        pub refresh_type: u32,
        #[serde(default)]
        pub chest_gadget_id: u32,
        #[serde(default)]
        pub resin: u32,
        #[serde(default)]
        pub revise_level: u32,
        #[serde(default)]
        pub preview_rewards: Vec<u32>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BlossomCampEntry {
        pub circle_camp_id: u32,
        pub city_id: u32,
        #[serde(default)]
        pub scene_id: u32,
        #[serde(default)]
        pub section_id: u32,
        pub group_id: u32,
        #[serde(default)]
        pub finish_progress: u32,
        pub position: [f32; 3],
        #[serde(default)]
        pub rotation: [f32; 3],
        #[serde(default)]
        pub operator_config_id: u32,
        #[serde(default)]
        pub start_option: u32,
        #[serde(default)]
        pub scoin_gadget_id: u32,
        #[serde(default)]
        pub exp_gadget_id: u32,
        #[serde(default)]
        pub scoin_operator: Option<BlossomOperatorEntry>,
        #[serde(default)]
        pub exp_operator: Option<BlossomOperatorEntry>,
        #[serde(default)]
        pub monsters: Vec<BlossomMonsterEntry>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BlossomOperatorEntry {
        pub config_id: u32,
        pub position: [f32; 3],
        pub rotation: [f32; 3],
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct BlossomMonsterEntry {
        pub config_id: u32,
        pub monster_id: u32,
        #[serde(default)]
        pub level: u32,
        pub position: [f32; 3],
        #[serde(default)]
        pub rotation: [f32; 3],
    }

    #[derive(Debug, Deserialize)]
    pub struct WeatherCycle {
        #[serde(default)]
        pub climates: BTreeMap<String, u32>,
        pub interval_ms: u64,
        pub scenes: BTreeMap<u32, Vec<WeatherRegion>>,
        pub transitions: BTreeMap<String, BTreeMap<u32, Vec<(u32, f64)>>>,
    }

    #[derive(Debug, Deserialize)]
    pub struct WeatherRegion {
        pub weather_area: u32,
        pub initial_climate: u32,
        pub priority: i32,
        pub scene_default: bool,
        pub template: String,
        pub polygons: Vec<Vec<WeatherPoint>>,
    }

    #[derive(Debug, Deserialize)]
    pub struct WeatherPoint {
        pub x: f32,
        pub y: f32,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct OreGadgetProfile {
        pub durability: f32,
        #[serde(default)]
        pub element: String,
        #[serde(default)]
        pub drop_min: u16,
        #[serde(default)]
        pub drop_max: u16,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct AttackMiningProfile {
        pub en_break: f32,
        #[serde(default)]
        pub strike_type: u8,
        #[serde(default)]
        pub element_type: u8,
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    pub struct OreMiningResources {
        #[serde(default)]
        pub ores: BTreeMap<String, OreGadgetProfile>,
        #[serde(default)]
        pub by_anim_event: HashMap<String, AttackMiningProfile>,
        #[serde(default)]
        pub by_avatar_anim: HashMap<String, AttackMiningProfile>,
        #[serde(default)]
        pub by_ability_hash: HashMap<String, AttackMiningProfile>,
        #[serde(default)]
        pub by_ability_elem: HashMap<String, AttackMiningProfile>,
        #[serde(default)]
        pub by_avatar_default: HashMap<String, AttackMiningProfile>,
        #[serde(default)]
        pub by_avatar_elem: HashMap<String, AttackMiningProfile>,
    }

    #[derive(Debug, Default)]
    pub struct LoadedProtocolResources {
        pub world_level_properties: Option<WorldLevelProperties>,
        pub avatar_progress_properties: Option<AvatarProgressProperties>,
        pub weather_cycle: Option<WeatherCycle>,
        pub world_map: Option<WorldMapResources>,
        pub warp_index: BTreeMap<(u32, u32), [f32; 3]>,
        pub warp_rotation_index: BTreeMap<(u32, u32), [f32; 3]>,
        pub scene_default_warp: BTreeMap<u32, [f32; 3]>,
        pub scene_jump_index: BTreeMap<(u32, u32), (u32, [f32; 4])>,
        pub dungeon_entry_index: BTreeMap<u32, (u32, [f32; 4])>,
        pub emojis: Option<EmojisResources>,
        pub snezhnaya_content: Option<SnezhnayaContentResources>,
        pub regional_stamina: Option<RegionalStaminaResources>,
        pub events: Option<EventsResources>,
        pub open_states: Option<OpenStatesResources>,
        pub achievements: Option<AchievementsResources>,
        pub codex: Option<CodexResources>,
        pub stygian: Option<StygianResources>,
        pub cosmetics_extra: Option<CosmeticsExtraResources>,
        pub all_quests: Option<AllQuestsResources>,
        pub recipes: Option<RecipesResources>,
        pub cook_outputs: BTreeMap<u32, Vec<u32>>,
        pub forge_entries: BTreeMap<u32, ForgeRecipeEntry>,
        pub widgets: BTreeMap<u32, WidgetResourceEntry>,
        pub combines: BTreeMap<u32, CombineResourceEntry>,
        pub synthesis_manuals: BTreeSet<u32>,
        pub compound_ids: Vec<u32>,
        pub mora_item_id: u32,
        pub stella_fortuna: Vec<u32>,
        pub investigations: Option<InvestigationsResources>,
        pub scene_gadgets: Option<SceneGadgetsResources>,
        pub shops: Option<ShopsResources>,
        pub offerings: BTreeMap<u32, u32>,
        pub offering_group_suites: BTreeMap<u32, u32>,
        pub offering_quest_global_vars: Vec<(u32, i32)>,
        pub offering_gadget_chain_levels: HashMap<u32, u32>,
        pub offering_prerequisite_quests: Vec<PrerequisiteQuestEntry>,
        pub fetter_rewards: BTreeMap<u32, FetterRewardEntry>,
        pub avatar_fetters: BTreeMap<u32, Vec<u32>>,
        pub artifact_recommends: BTreeMap<u32, ArtifactRecommendEntry>,
        pub artifact_recommends_by_depot: BTreeMap<(u32, u32), ArtifactRecommendEntry>,
        pub artifact_set_relics: BTreeMap<u32, [u32; 5]>,
        pub beyond_doll: Option<BeyondDollResources>,
        pub beyond_hall: Option<BeyondHallResources>,
        pub extended_gameplay: Option<ExtendedGameplayResources>,
        pub battle_pass: Option<BattlePassResources>,
        pub anecdotes: Option<AnecdotesResources>,
        pub reputation: Option<ReputationResources>,
        pub expeditions: Option<ExpeditionsResources>,
        pub consumables: Option<ConsumablesResources>,
        pub phlogiston: Option<PhlogistonResources>,
        pub local_legends: Option<LocalLegendsResources>,
        pub npc_born: Option<NpcBornResources>,
        pub gcg_decks: Option<GcgDeckResources>,
        pub blossom_camps: Option<BlossomCampResources>,
        pub ore_mining: Option<OreMiningResources>,
        pub monsters: Option<MonsterResources>,
    }

    static OVERRIDE: RwLock<Option<Arc<LoadedProtocolResources>>> = RwLock::new(None);

    fn load_optional_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
        load_optional_json_with_source(path, |value, _| value)
    }

    fn load_optional_json_with_source<T: for<'de> Deserialize<'de>>(
        path: &Path,
        with_source: impl FnOnce(T, &[u8]) -> T,
    ) -> Option<T> {
        let bytes = astralia_core::distribution::read_scoped(path, MAX_RESOURCE_JSON_BYTES).ok()?;
        serde_json::from_slice(&bytes)
            .ok()
            .map(|value| with_source(value, &bytes))
    }

    pub fn install_profile_protocol_resources(profile_path: &Path) -> bool {
        let dir = if astralia_core::distribution::is_dir(profile_path) {
            profile_path
        } else {
            match profile_path.parent() {
                Some(parent) => parent,
                None => return false,
            }
        };
        let res_dir = dir.join("resources");
        if !astralia_core::distribution::is_dir(&res_dir) {
            return false;
        }
        let descriptor = dir.join("deobf.desc");
        let descriptor_set =
            astralia_core::distribution::read_scoped(&descriptor, MAX_RESOURCE_JSON_BYTES)
                .ok()
                .and_then(|bytes| {
                    use prost::Message;
                    prost_types::FileDescriptorSet::decode(bytes.as_slice()).ok()
                });
        let world_level_properties = descriptor_set
            .as_ref()
            .and_then(|set| WorldLevelProperties::resolve(set).ok());
        let avatar_progress_properties = descriptor_set
            .as_ref()
            .and_then(|set| AvatarProgressProperties::resolve(set).ok());

        let world_map: Option<WorldMapResources> =
            load_optional_json(&res_dir.join("world-map.json"));
        let mut warp_index = BTreeMap::new();
        let mut warp_rotation_index = BTreeMap::new();
        let mut scene_default_warp = BTreeMap::new();
        let mut scene_jump_index = BTreeMap::new();
        let mut dungeon_entry_index = BTreeMap::new();
        if let Some(wm) = &world_map {
            for &(scene_id, point_id, x, y, z) in &wm.warps {
                if x.is_finite() && y.is_finite() && z.is_finite() {
                    warp_index.insert((scene_id, point_id), [x, y, z]);
                    scene_default_warp.entry(scene_id).or_insert([x, y, z]);
                }
            }
            for &(scene_id, point_id, rx, ry, rz) in &wm.warp_rotations {
                if rx.is_finite() && ry.is_finite() && rz.is_finite() {
                    warp_rotation_index.insert((scene_id, point_id), [rx, ry, rz]);
                }
            }
            for &(from_scene, point_id, target_scene, x, y, z, rot_y) in &wm.scene_jumps {
                if target_scene != 0 && x.is_finite() && y.is_finite() && z.is_finite() {
                    scene_jump_index.insert(
                        (from_scene, point_id),
                        (
                            target_scene,
                            [x, y, z, if rot_y.is_finite() { rot_y } else { 0.0 }],
                        ),
                    );
                }
            }
            for &(dungeon_id, target_scene, x, y, z, rot_y) in &wm.dungeon_entries {
                if dungeon_id != 0
                    && target_scene != 0
                    && x.is_finite()
                    && y.is_finite()
                    && z.is_finite()
                {
                    dungeon_entry_index.insert(
                        dungeon_id,
                        (
                            target_scene,
                            [x, y, z, if rot_y.is_finite() { rot_y } else { 0.0 }],
                        ),
                    );
                    scene_default_warp.entry(target_scene).or_insert([x, y, z]);
                }
            }
        }
        let emojis: Option<EmojisResources> = load_optional_json(&res_dir.join("emojis.json"));
        let snezhnaya_content: Option<SnezhnayaContentResources> =
            load_optional_json(&res_dir.join("snezhnaya-content.json"));
        let events: Option<EventsResources> = load_optional_json(&res_dir.join("events.json"));
        let open_states: Option<OpenStatesResources> =
            load_optional_json(&res_dir.join("open-states.json"));
        let achievements: Option<AchievementsResources> =
            load_optional_json(&res_dir.join("achievements.json"));
        let codex: Option<CodexResources> = load_optional_json(&res_dir.join("codex.json"));
        let stygian: Option<StygianResources> = load_optional_json(&res_dir.join("stygian.json"));
        let cosmetics_extra: Option<CosmeticsExtraResources> =
            load_optional_json(&res_dir.join("cosmetics-extra.json"));
        let all_quests: Option<AllQuestsResources> =
            load_optional_json(&res_dir.join("all-quests.json"));
        if let Some(quests) = &all_quests
            && let Some(radix) = quests.history_child_radix
            && quests
                .parent_by_sub
                .iter()
                .any(|&(sub, parent)| sub / radix.get() != parent)
        {
            return false;
        }
        let recipes: Option<RecipesResources> = load_optional_json(&res_dir.join("recipes.json"));
        let widgets_res: Option<WidgetsResources> =
            load_optional_json(&res_dir.join("widgets.json"));
        let combines_res: Option<CombinesResources> =
            load_optional_json(&res_dir.join("combines.json"));
        let stella_res: Option<StellaFortunaResources> =
            load_optional_json(&res_dir.join("stella-fortuna.json"));
        let investigations: Option<InvestigationsResources> =
            load_optional_json(&res_dir.join("investigations.json"));
        let scene_gadgets: Option<SceneGadgetsResources> =
            load_optional_json(&res_dir.join("scene-gadgets.json"));
        let shops_res: Option<ShopsResources> = load_optional_json(&res_dir.join("shops.json"));
        let offerings_res: Option<OfferingsResources> =
            load_optional_json(&res_dir.join("offerings.json"));

        let cook_outputs: BTreeMap<u32, Vec<u32>> = recipes
            .as_ref()
            .map(|r| {
                r.cook_outputs
                    .iter()
                    .filter_map(|(k, v)| k.parse::<u32>().ok().map(|id| (id, v.clone())))
                    .collect()
            })
            .unwrap_or_default();
        let forge_entries: BTreeMap<u32, ForgeRecipeEntry> = recipes
            .as_ref()
            .map(|r| r.forge_entries.iter().cloned().map(|e| (e.id, e)).collect())
            .unwrap_or_default();
        let widgets: BTreeMap<u32, WidgetResourceEntry> = widgets_res
            .map(|w| {
                w.widgets
                    .into_iter()
                    .map(|entry| (entry.material_id, entry))
                    .collect()
            })
            .unwrap_or_default();
        let mora_item_id = combines_res
            .as_ref()
            .map_or(0, |resources| resources.mora_item_id);
        let compound_ids = combines_res
            .as_ref()
            .map(|c| c.compound_ids.clone())
            .unwrap_or_default();
        let synthesis_manuals = combines_res
            .as_ref()
            .map(|c| c.synthesis_manuals.clone())
            .unwrap_or_default();
        let combines: BTreeMap<u32, CombineResourceEntry> = combines_res
            .map(|c| {
                c.combines
                    .into_iter()
                    .map(|entry| (entry.id, entry))
                    .collect()
            })
            .unwrap_or_default();
        let stella_fortuna: Vec<u32> = stella_res.map(|s| s.item_ids).unwrap_or_default();
        let shops = shops_res
            .filter(|catalog| matches!(catalog.schema.as_str(), "astralia.profile-shops/2"));
        let (
            offerings,
            offering_group_suites,
            offering_quest_global_vars,
            offering_gadget_chain_levels,
            offering_prerequisite_quests,
        ) = match offerings_res {
            Some(o) => (
                o.offerings
                    .into_iter()
                    .map(|entry| (entry.offering_id, entry.max_level))
                    .collect(),
                o.group_suites
                    .into_iter()
                    .map(|s| (s.group_id, s.suite_id))
                    .collect(),
                o.quest_global_vars
                    .into_iter()
                    .map(|v| (v.key, v.value))
                    .collect(),
                o.gadget_chain_levels
                    .into_iter()
                    .map(|c| (c.chain_id, c.level))
                    .collect(),
                o.prerequisite_quests,
            ),
            None => (
                BTreeMap::new(),
                BTreeMap::new(),
                Vec::new(),
                HashMap::new(),
                Vec::new(),
            ),
        };
        let (fetter_rewards, avatar_fetters): (
            BTreeMap<u32, FetterRewardEntry>,
            BTreeMap<u32, Vec<u32>>,
        ) = match load_optional_json::<FetterRewardsResources>(&res_dir.join("fetter-rewards.json"))
        {
            Some(f) => (
                f.rewards
                    .into_iter()
                    .map(|entry| (entry.avatar_id, entry))
                    .collect(),
                f.avatar_fetters
                    .into_iter()
                    .filter_map(|(k, v)| k.parse::<u32>().ok().map(|id| (id, v)))
                    .collect(),
            ),
            None => (BTreeMap::new(), BTreeMap::new()),
        };
        let (artifact_recommends, artifact_recommends_by_depot, artifact_set_relics): (
            BTreeMap<u32, ArtifactRecommendEntry>,
            BTreeMap<(u32, u32), ArtifactRecommendEntry>,
            BTreeMap<u32, [u32; 5]>,
        ) = match load_optional_json::<ArtifactRecommendsResources>(
            &res_dir.join("artifact-recommends.json"),
        ) {
            Some(r) => {
                let mut by_avatar = BTreeMap::new();
                let mut by_depot = BTreeMap::new();
                for entry in r.rows {
                    if entry.skill_depot_id != 0 {
                        by_depot.insert((entry.avatar_id, entry.skill_depot_id), entry.clone());
                    }
                    by_avatar.entry(entry.avatar_id).or_insert(entry);
                }
                let set_relics: BTreeMap<u32, [u32; 5]> = r
                    .set_relics
                    .into_iter()
                    .filter_map(|(k, v)| k.parse::<u32>().ok().map(|sid| (sid, v)))
                    .collect();
                (by_avatar, by_depot, set_relics)
            }
            None => (BTreeMap::new(), BTreeMap::new(), BTreeMap::new()),
        };
        let beyond_doll: Option<BeyondDollResources> =
            load_optional_json(&res_dir.join("beyond-doll.json"));
        let beyond_hall: Option<BeyondHallResources> =
            load_optional_json(&res_dir.join("beyond-hall.json"));
        let extended_gameplay: Option<ExtendedGameplayResources> =
            load_optional_json(&res_dir.join("extended-gameplay.json"));
        let weather_cycle = load_optional_json(&res_dir.join("weather-cycle.json"));

        let battle_pass: Option<BattlePassResources> =
            load_optional_json(&res_dir.join("battle-pass.json"));
        let anecdotes: Option<AnecdotesResources> =
            load_optional_json(&res_dir.join("anecdotes.json"));
        let reputation: Option<ReputationResources> =
            load_optional_json(&res_dir.join("reputation.json"));
        let expeditions: Option<ExpeditionsResources> =
            load_optional_json(&res_dir.join("expeditions.json"));
        let consumables: Option<ConsumablesResources> =
            load_optional_json(&res_dir.join("consumables.json"));
        let phlogiston: Option<PhlogistonResources> =
            load_optional_json(&res_dir.join("phlogiston.json"));
        let regional_stamina =
            load_optional_json::<RegionalStaminaResources>(&res_dir.join("regional-stamina.json"));
        let mut local_legends: Option<LocalLegendsResources> =
            load_optional_json(&res_dir.join("local-legends.json"));
        if let Some(data) = &mut local_legends {
            for row in &data.legends {
                if row.scene_id != 0 {
                    data.locations
                        .entry(row.monster_id)
                        .or_insert(LegendLocation {
                            scene: row.scene_id,
                            position: [row.x, row.y, row.z],
                        });
                }
            }
        }
        let npc_born: Option<NpcBornResources> = load_optional_json(&res_dir.join("npc-born.json"));
        let gcg_decks = load_optional_json_with_source(
            &res_dir.join("gcg-decks.json"),
            GcgDeckResources::with_source_fingerprint,
        );
        let blossom_camps: Option<BlossomCampResources> =
            load_optional_json(&res_dir.join("blossom-camps.json"));
        let ore_mining: Option<OreMiningResources> =
            load_optional_json(&res_dir.join("ore-mining.json"));
        let monsters: Option<MonsterResources> = load_optional_json(&res_dir.join("monsters.json"));

        let any = world_map.is_some()
            || events.is_some()
            || gcg_decks.is_some()
            || blossom_camps.is_some()
            || regional_stamina.is_some()
            || open_states.is_some()
            || achievements.is_some()
            || codex.is_some()
            || stygian.is_some()
            || cosmetics_extra.is_some()
            || all_quests.is_some()
            || recipes.is_some()
            || !widgets.is_empty()
            || !combines.is_empty()
            || !stella_fortuna.is_empty()
            || investigations.is_some()
            || scene_gadgets.is_some()
            || shops.is_some()
            || !offerings.is_empty()
            || !fetter_rewards.is_empty()
            || battle_pass.is_some()
            || anecdotes.is_some()
            || reputation.is_some()
            || expeditions.is_some()
            || consumables.is_some()
            || phlogiston.is_some()
            || local_legends.is_some();

        if !any {
            return false;
        }

        let loaded = Arc::new(LoadedProtocolResources {
            world_level_properties,
            avatar_progress_properties,
            world_map,
            warp_index,
            warp_rotation_index,
            scene_default_warp,
            scene_jump_index,
            dungeon_entry_index,
            emojis,
            snezhnaya_content,
            regional_stamina,
            events,
            open_states,
            achievements,
            codex,
            stygian,
            cosmetics_extra,
            all_quests,
            recipes,
            cook_outputs,
            forge_entries,
            widgets,
            combines,
            synthesis_manuals,
            compound_ids,
            mora_item_id,
            stella_fortuna,
            investigations,
            scene_gadgets,
            shops,
            offerings,
            offering_group_suites,
            offering_quest_global_vars,
            offering_gadget_chain_levels,
            offering_prerequisite_quests,
            fetter_rewards,
            avatar_fetters,
            artifact_recommends,
            artifact_recommends_by_depot,
            artifact_set_relics,
            beyond_doll,
            beyond_hall,
            extended_gameplay,
            weather_cycle,
            battle_pass,
            anecdotes,
            reputation,
            expeditions,
            consumables,
            phlogiston,
            local_legends,
            npc_born,
            gcg_decks,
            blossom_camps,
            ore_mining,
            monsters,
        });
        if let Ok(mut guard) = OVERRIDE.write() {
            *guard = Some(loaded);
        }
        true
    }

    pub fn loaded() -> Option<Arc<LoadedProtocolResources>> {
        if let Some(res) = OVERRIDE.read().ok().and_then(|g| g.clone()) {
            return Some(res);
        }
        static AUTO: std::sync::OnceLock<Option<Arc<LoadedProtocolResources>>> =
            std::sync::OnceLock::new();
        AUTO.get_or_init(|| {
            let dir = crate::resource::catalogs::discover_generated_profile_dir()?;
            install_profile_protocol_resources(&dir);
            OVERRIDE.read().ok().and_then(|g| g.clone())
        })
        .clone()
    }
}

pub mod quests {
    use prost::Message;
    pub const QUEST_LIST_UPDATE_NOTIFY: u16 = 2136;
    pub const QUEST_LIST_NOTIFY: u16 = 27264;
    pub const SNEZHNAYA_BOOK_UNLOCK_QUEST: u32 = 701219;
    pub const FINISHED_PARENT_QUEST_NOTIFY: u16 = 2724;
    pub const DESTROY_ENTITY_REQ: u16 = 7113;
    pub const DESTROY_ENTITY_RSP: u16 = 1820;
    pub const DESTROY_NPC_REQ: u16 = 22631;
    pub const DESTROY_NPC_RSP: u16 = 22385;
    pub const FORCE_SYNC_REQ: u16 = 26606;
    pub const FORCE_SYNC_RSP: u16 = 25549;

    #[derive(Clone, PartialEq, Message)]
    pub struct DestroyEntityRequest {
        #[prost(uint32, tag = "7")]
        pub scene_id: u32,
        #[prost(uint32, tag = "8")]
        pub quest_id: u32,
        #[prost(uint32, tag = "15")]
        pub entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DestroyEntityResponse {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "8")]
        pub quest_id: u32,
        #[prost(uint32, tag = "9")]
        pub scene_id: u32,
        #[prost(uint32, tag = "13")]
        pub entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DestroyNpcRequest {
        #[prost(uint32, tag = "7")]
        pub parent_quest_id: u32,
        #[prost(uint32, tag = "12")]
        pub npc_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DestroyNpcResponse {
        #[prost(uint32, tag = "3")]
        pub parent_quest_id: u32,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, tag = "7")]
        pub npc_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ForceSyncRequest {
        #[prost(uint32, tag = "2")]
        pub room_id: u32,
        #[prost(uint32, tag = "3")]
        pub scene_time: u32,
        #[prost(uint32, tag = "6")]
        pub parent_quest_id: u32,
        #[prost(uint32, tag = "7")]
        pub entity_id: u32,
        #[prost(message, optional, tag = "8")]
        pub motion: Option<super::MotionProbe>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ForceSyncResponse {
        #[prost(int32, tag = "3")]
        pub retcode: i32,
        #[prost(uint32, tag = "6")]
        pub scene_time: u32,
        #[prost(message, optional, tag = "9")]
        pub fail_motion: Option<super::MotionProbe>,
        #[prost(uint32, tag = "15")]
        pub entity_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Quest {
        #[prost(uint32, tag = "1")]
        pub quest_id: u32,
        #[prost(uint32, tag = "2")]
        pub state: u32,
        #[prost(uint32, tag = "4")]
        pub start_time: u32,
        #[prost(uint32, tag = "6")]
        pub parent_quest_id: u32,
        #[prost(uint32, tag = "7")]
        pub quest_config_id: u32,
        #[prost(uint32, tag = "8")]
        pub start_game_time: u32,
        #[prost(uint32, tag = "9")]
        pub accept_time: u32,
        #[prost(uint32, repeated, tag = "10")]
        pub finish_progress_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "11")]
        pub fail_progress_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestListUpdate {
        #[prost(message, repeated, tag = "13")]
        pub quests: Vec<Quest>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestList {
        #[prost(message, repeated, tag = "5")]
        pub quests: Vec<Quest>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestLite {
        #[prost(uint32, tag = "1")]
        pub quest_id: u32,
        #[prost(uint32, tag = "2")]
        pub state: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestListLite {
        #[prost(message, repeated, tag = "5")]
        pub quests: Vec<QuestLite>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ChildQuest {
        #[prost(uint32, tag = "6")]
        pub quest_id: u32,
        #[prost(uint32, tag = "11")]
        pub state: u32,
        #[prost(uint32, tag = "15")]
        pub quest_config_id: u32,
    }
    impl ChildQuest {
        pub fn finished(
            sub: u32,
            catalog: Option<&super::profile_resources::AllQuestsResources>,
        ) -> Self {
            let quest_id = catalog
                .and_then(|q| q.history_child_radix)
                .map_or(sub, |radix| sub % radix.get());
            Self {
                quest_id,
                state: 3,
                quest_config_id: sub,
            }
        }
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ParentQuest {
        #[prost(uint32, tag = "3")]
        pub accept_time: u32,
        #[prost(uint32, tag = "6")]
        pub parent_quest_id: u32,
        #[prost(message, repeated, tag = "8")]
        pub children: Vec<ChildQuest>,
        #[prost(uint32, tag = "14")]
        pub parent_quest_state: u32,
        #[prost(bool, tag = "12")]
        pub is_finished: bool,
        #[prost(int32, repeated, tag = "11")]
        pub quest_var: Vec<i32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct FinishedParentQuests {
        #[prost(message, repeated, tag = "3")]
        pub parents: Vec<ParentQuest>,
    }
    pub const FINISHED_PARENT_QUEST_UPDATE_NOTIFY: u16 = 1708;
    #[derive(Clone, PartialEq, Message)]
    pub struct FinishedParentQuestUpdates {
        #[prost(message, repeated, tag = "1")]
        pub parents: Vec<ParentQuest>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GroupSuiteNotify {
        #[prost(btree_map = "uint32,uint32", tag = "1")]
        pub groups: std::collections::BTreeMap<u32, u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AddQuestContentProgressRequest {
        #[prost(uint32, tag = "7")]
        pub add_progress: u32,
        #[prost(uint32, tag = "10")]
        pub content_type: u32,
        #[prost(uint32, tag = "8")]
        pub param: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AddQuestContentProgressResponse {
        #[prost(uint32, tag = "6")]
        pub content_type: u32,
        #[prost(int32, tag = "12")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AddQuestContentProgressBatchRequest {
        #[prost(message, repeated, tag = "4")]
        pub entries: Vec<QuestProgressInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestProgressInfo {
        #[prost(uint32, tag = "9")]
        pub add_progress: u32,
        #[prost(uint32, tag = "14")]
        pub content_type: u32,
        #[prost(uint32, tag = "5")]
        pub param: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AddQuestContentProgressBatchResponse {
        #[prost(int32, tag = "11")]
        pub retcode: i32,
    }
    pub const ACT7_PARENTS: &[u32] = &[7033, 7034];
    pub const ACT8_PARENTS: &[u32] = &[7035, 7036, 7037];
    pub const ACT7_AND_8_PARENTS: &[u32] = &[7033, 7034, 7035, 7036, 7037];
    pub const ACT7_BEGIN: u32 = 703314;
    pub const ACT7_BEGIN_VISIBLE: u32 = 703301;
    pub const ACT8_BEGIN: u32 = 703520;
    pub const QUEST_STATE_UNFINISHED: u32 = 2;
    pub const QUEST_CONTENT_COMPLETE_TALK: u32 = 2;
    pub const QUEST_CONTENT_FINISH_PLOT: u32 = 4;
    pub const AQ_DUNGEON_ARRIVAL: u32 = u32::MAX;
    pub const AQ_ENCOUNTER_COMPLETE: u32 = u32::MAX - 1;
    pub const AQ_ENCOUNTER_DEFEAT: u32 = AQ_ENCOUNTER_COMPLETE;
    pub const AQ_SURFACE_ARRIVAL: u32 = u32::MAX - 2;
    pub const AQ_SCENE_ARRIVAL: u32 = u32::MAX - 3;
    pub const AQ_TIME_WINDOW: u32 = u32::MAX - 4;
    pub const QUEST_CONTENT_LUA_NOTIFY: u32 = 20;
    pub const AQ_FALLBACK_MONSTER: u32 = 21010101;
    pub fn metatron_arena() -> u32 {
        astralia_core::profile::current().arena.scene
    }
    pub fn metatron_entrance_quest() -> u32 {
        astralia_core::profile::current().arena.entry_quest
    }

    pub fn encounter_scene(sub: u32) -> Option<u32> {
        match sub {
            703310 => Some(20400),
            703316 => Some(20399),
            703420 => Some(20404),
            703704 | 703707 => Some(metatron_arena()),
            _ => None,
        }
    }

    pub fn encounter_monster(sub: u32) -> (u32, u16) {
        let dungeon_level = || {
            crate::resource::legend_actions::catalog()
                .mirror_teams
                .get(&sub.to_string())
                .map(|row| row.level)
                .unwrap_or(105)
        };
        match sub {
            703704 => (29170101, dungeon_level()),
            703707 => (29170102, dungeon_level()),
            _ => (AQ_FALLBACK_MONSTER, 45),
        }
    }

    pub fn metatron_phase_arrival(sub: u32) -> Option<astralia_core::domain::TransferPoint> {
        let arena = &astralia_core::profile::current().arena;
        let [[x, y, z], [rx, ry, rz]] = match sub {
            703704 => arena.opening,
            703705 => [arena.rip, arena.opening[1]],
            703706 | 703780 | 703707 | 703713 => arena.final_phase,
            _ => return None,
        };
        Some(astralia_core::domain::TransferPoint {
            scene: metatron_arena(),
            point: 0,
            position: astralia_core::Vec3 { x, y, z },
            rotation: astralia_core::Vec3 {
                x: rx,
                y: ry,
                z: rz,
            },
        })
    }

    pub fn metatron_stage_center() -> Option<astralia_core::Vec3> {
        let stage = crate::resource::legend_actions::catalog()
            .abilities
            .get("Monster_Metatron_S03_StageControl")?;
        let mut anchors = stage.get("onAdded")?.as_array()?.iter().filter(|action| {
            action["$type"] == "SetGlobalPos"
                && action["key"] == "_MONSTER_METATRON_S03_CENTER_POS_"
                && action["born"]["$type"] == "ConfigBornByWorld"
        });
        let center = &anchors.next()?["born"]["offset"];
        let position = astralia_core::Vec3 {
            x: center["x"].as_f64()? as f32,
            y: center["y"].as_f64()? as f32,
            z: center["z"].as_f64()? as f32,
        };
        (anchors.next().is_none()
            && [position.x, position.y, position.z]
                .into_iter()
                .all(f32::is_finite))
        .then_some(position)
    }

    pub fn encounter_position(sub: u32) -> Option<astralia_core::Vec3> {
        match sub {
            703704 => {
                let [x, y, z] = astralia_core::profile::current().arena.zones[4].1;
                Some(astralia_core::Vec3 { x, y, z })
            }
            703707 => {
                let center = metatron_stage_center()?;
                Some(astralia_core::Vec3 {
                    z: center.z + 220.,
                    ..center
                })
            }
            703316 | 703420 => {
                quest_guide(sub).map(|(_, [x, y, z])| astralia_core::Vec3 { x: x - 3.0, y, z })
            }
            _ => None,
        }
    }
    pub const ACT7_FIRST_DUNGEON_QUEST: u32 = 703335;
    pub const ACT7_DUNGEON_INTRO: u32 = 703310;
    pub const GROUP_SUITE_NOTIFY: u16 = 28139;
    pub const ADD_QUEST_CONTENT_PROGRESS_REQ: u16 = 21990;
    pub const ADD_QUEST_CONTENT_PROGRESS_RSP: u16 = 8744;
    pub const ADD_QUEST_CONTENT_PROGRESS_BATCH_REQ: u16 = 22170;
    pub const ADD_QUEST_CONTENT_PROGRESS_BATCH_RSP: u16 = 6067;
    pub const QUEST_PROGRESS_UPDATE_NOTIFY: u16 = 5881;
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestProgressUpdateNotify {
        #[prost(uint32, tag = "10")]
        pub quest_id: u32,
        #[prost(uint32, repeated, tag = "5")]
        pub fail_progress_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "14")]
        pub finish_progress_list: Vec<u32>,
    }
    pub const CHAPTER_STATE_NOTIFY: u16 = 21191;
    pub const CHAPTER_STATE_BEGIN: u32 = 2;
    pub const CHAPTER_STATE_END: u32 = 3;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChapterStateNotify {
        #[prost(uint32, tag = "7")]
        pub chapter_id: u32,
        #[prost(uint32, tag = "3")]
        pub chapter_state: u32,
    }
    pub const QUEST_GLOBAL_VAR_NOTIFY: u16 = 21956;
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestGlobalVar {
        #[prost(uint32, tag = "8")]
        pub key: u32,
        #[prost(int32, tag = "6")]
        pub value: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuestGlobalVarNotify {
        #[prost(message, repeated, tag = "12")]
        pub var_list: Vec<QuestGlobalVar>,
    }

    const METATRON_PHASE_TRANSITIONS: [(u32, i32); 3] = [(703713, 4), (703780, 3), (703705, 2)];

    pub fn metatron_story_phase(finished: &[u32]) -> Option<QuestGlobalVar> {
        METATRON_PHASE_TRANSITIONS
            .into_iter()
            .find_map(|(sub, value)| {
                finished
                    .contains(&sub)
                    .then_some(QuestGlobalVar { key: 703703, value })
            })
    }

    pub fn quest_globals(finished: &[u32]) -> QuestGlobalVarNotify {
        let mut keys = std::collections::BTreeMap::new();
        if let Some(res) = super::profile_resources::loaded()
            && let Some(snez) = res.snezhnaya_content.as_ref()
        {
            keys.extend(snez.train_clear_vars.iter().map(|&id| (id, 0)));
            for &v in &snez.train_unlock_vars {
                if v > 0 {
                    keys.insert(v, 1);
                }
            }
        }
        QuestGlobalVarNotify {
            var_list: keys
                .into_iter()
                .map(|(key, value)| QuestGlobalVar { key, value })
                .chain(metatron_story_phase(finished))
                .collect(),
        }
    }

    pub fn chapter_event(sub: u32) -> Option<(u32, u32)> {
        match sub {
            703314 => Some((1706, CHAPTER_STATE_BEGIN)),
            703520 => Some((1707, CHAPTER_STATE_BEGIN)),
            703418 => Some((1706, CHAPTER_STATE_END)),
            703722 => Some((1707, CHAPTER_STATE_END)),
            _ => None,
        }
    }
    pub const MAP_AREA_CHANGE_NOTIFY: u16 = 1465;
    #[derive(Clone, PartialEq, Message)]
    pub struct MapAreaInfo {
        #[prost(uint32, tag = "1")]
        pub map_area_id: u32,
        #[prost(bool, tag = "2")]
        pub is_open: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct MapAreaChangeNotify {
        #[prost(message, repeated, tag = "8")]
        pub map_area_info_list: Vec<MapAreaInfo>,
    }
    impl super::profile_resources::WorldMapResources {
        pub fn area_snapshot(&self) -> Vec<MapAreaInfo> {
            if self.map_area_states.is_empty() {
                return self
                    .map_areas
                    .iter()
                    .map(|&map_area_id| MapAreaInfo {
                        map_area_id,
                        is_open: true,
                    })
                    .collect();
            }
            self.map_area_states
                .iter()
                .map(|&(map_area_id, is_open)| MapAreaInfo {
                    map_area_id,
                    is_open,
                })
                .collect()
        }
    }
    pub fn act_start_point(stage: AqStage) -> Option<(f32, f32, f32)> {
        match stage {
            AqStage::Act7 => Some((9613.543, 395.007, 6642.259)),
            AqStage::Act8 => Some((9955.828, 419.306, 6708.830)),
            AqStage::AllClear | AqStage::Parent(_) => None,
        }
    }
    pub fn near_act_start(stage: AqStage, position: (f32, f32, f32)) -> bool {
        near_act_point(stage, position, 120.0)
    }

    pub fn inside_act7_opening_trigger(position: (f32, f32, f32)) -> bool {
        near_act_point(AqStage::Act7, position, 10.0)
    }

    fn near_act_point(stage: AqStage, position: (f32, f32, f32), radius: f32) -> bool {
        match act_start_point(stage) {
            Some((x, y, z)) => {
                let dx = position.0 - x;
                let dy = position.1 - y;
                let dz = position.2 - z;
                dx * dx + dy * dy + dz * dz <= radius * radius
            }
            None => false,
        }
    }

    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
    pub enum AqStage {
        Parent(u32),
        Act7,
        Act8,
        #[default]
        AllClear,
    }

    impl AqStage {
        pub fn from_env() -> Self {
            Self::parse(std::env::var("GAME_SERVER_AQ_STAGE").ok().as_deref())
        }
        pub fn parse(value: Option<&str>) -> Self {
            match value {
                Some("7") => Self::Act7,
                Some("8") => Self::Act8,
                _ => Self::AllClear,
            }
        }
        fn pending_parents(&self) -> &[u32] {
            match self {
                Self::Parent(parent) => std::slice::from_ref(parent),
                Self::Act7 => ACT7_AND_8_PARENTS,
                Self::Act8 => ACT8_PARENTS,
                Self::AllClear => &[],
            }
        }
        pub fn chain_parents(&self) -> &[u32] {
            match self {
                Self::Parent(parent) => std::slice::from_ref(parent),
                Self::Act7 => &[7033, 7034, 7035, 7036, 7037],
                Self::Act8 => ACT8_PARENTS,
                Self::AllClear => &[],
            }
        }
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct AqSub {
        pub rules: QuestRules,
        pub sub: u32,
        pub order: u32,
        pub content: u32,
        pub param: u32,
        pub groups: Vec<u32>,
        pub hidden: bool,
        pub finish_parent: bool,
        pub guide_scene: u32,
        pub guide_position: Option<[f32; 3]>,
        pub transfers: Vec<astralia_core::domain::TransferPoint>,
        pub npcs: Vec<AqNpc>,
        pub gadgets: Vec<AqGadget>,
    }

    #[derive(Debug, Clone, PartialEq, Default, serde::Deserialize)]
    #[serde(default, rename_all = "camelCase")]
    pub struct QuestRules {
        #[serde(skip)]
        pub device_base: u32,
        pub enemy_levels: Vec<u32>,
        pub bound_group: Option<u32>,
        pub continuation: Option<QuestContinuation>,
        pub next_chapter: u32,
        pub party_locked: bool,
        pub quest_title: String,
        pub objective_text: String,
        pub quest_lock: Option<QuestLock>,
        pub inferred_guard: bool,
        pub transition_cutscene: u32,
        pub dialogue_owns_cut: bool,
        pub skip_usm: bool,
        pub plot_signal: Option<(usize, usize)>,
        pub exit_boundary: Option<QuestExitBoundary>,
        pub interaction_points: Vec<(usize, u32, bool)>,
        pub talk_anchor: Option<TalkAnchor>,
        pub actor_script: String,
        pub guide_range: u32,
        pub approach_talk: u32,
        pub set_globals: Vec<(u32, i32)>,
        pub secondary: Vec<u32>,
        pub fail_leave: u32,
        pub rollback: u32,
        pub conditions: Vec<QuestCondition>,
        pub any: bool,
        pub guide_rotation: Option<[f32; 3]>,
        pub suites: Vec<(u32, u32, u32)>,
        pub notify: Vec<(u32, u32)>,
        pub enemies: Vec<QuestObject>,
        pub devices: Vec<QuestObject>,
        pub state_devices: Vec<StateDevice>,
        pub regional_abilities: Option<(u32, u32, Vec<String>, Vec<String>)>,
        pub target_affix: Option<(u32, String, f32)>,
        pub combat_device: Option<QuestCombatDevice>,
        pub sky_dial: Option<QuestDial>,
        pub regional_helpers: Vec<u32>,
        pub end_fade_ms: u64,
        pub arrival_cut: u32,
        pub plot_cut: u32,
    }
    #[derive(Debug, Clone, PartialEq, serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct QuestDial {
        pub group: u32,
        pub config: u32,
        pub target: i32,
        pub close: i32,
        pub parts: Vec<DialPart>,
    }
    #[derive(Debug, Clone, PartialEq, serde::Deserialize)]
    pub struct DialPart {
        pub model: u32,
        pub state: u32,
        pub finish: u32,
        pub globals: std::collections::BTreeMap<String, f32>,
    }
    #[derive(Debug, Clone, PartialEq, serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct QuestCombatDevice {
        pub approach: Option<[f32; 3]>,
        pub model: u32,
        pub ability: String,
        pub state: u32,
        pub globals: std::collections::BTreeMap<String, f32>,
        pub death_modifier: u32,
        pub bullets: Vec<u32>,
    }
    #[derive(Debug, Clone, PartialEq, serde::Deserialize)]
    pub struct StateDevice {
        pub index: usize,
        pub group: u32,
        pub config: u32,
        pub initial: u32,
        pub interactive: bool,
        #[serde(default)]
        pub options: Vec<(u32, u32, u32)>,
    }
    #[derive(Debug, Clone, PartialEq, serde::Deserialize)]

    pub struct QuestExitBoundary {
        pub center: [f32; 3],
        pub outer: f32,
    }
    #[derive(Debug, Clone, PartialEq, serde::Deserialize)]
    pub struct QuestContinuation {
        pub parent: u32,
        pub sub: u32,
        pub scene: u32,
        pub point: u32,
        pub position: [f32; 3],
        pub rotation: [f32; 3],
    }
    #[derive(Debug, Clone, PartialEq, serde::Deserialize)]
    pub struct QuestLock {
        pub item: u32,
        pub action: u32,
        pub opened: u32,
        pub door: u32,
        pub scene: u32,
        pub position: [f32; 3],
        pub rotation: [f32; 3],
        pub pickup: u32,
        pub unlock: u32,
    }
    #[derive(Debug, Clone, PartialEq, serde::Deserialize)]
    pub struct TalkAnchor {
        #[serde(default)]
        pub automatic: bool,
        pub id: u32,
        pub scene: u32,
        pub npc: u32,
        pub alias: String,
        pub readable: bool,
        pub fsm: bool,
        pub position: [f32; 3],
        pub rotation: [f32; 3],
        pub stand: [f32; 3],
    }
    #[derive(Debug, Clone, PartialEq, serde::Deserialize)]
    pub struct QuestCondition(pub String, pub u32, pub u32, pub u32, pub String);
    #[derive(Debug, Clone, PartialEq, serde::Deserialize)]
    pub struct QuestObject(
        pub u32,
        pub u32,
        pub f32,
        pub f32,
        pub f32,
        pub f32,
        pub f32,
        pub f32,
    );

    pub fn parent_of(sub: u32) -> Option<u32> {
        super::profile_resources::loaded()?
            .all_quests
            .as_ref()?
            .parent_of(sub)
    }
    pub fn step(sub: u32) -> Option<&'static AqSub> {
        chains()?
            .get(&parent_of(sub)?)?
            .iter()
            .find(|q| q.sub == sub)
    }
    pub fn replay_start(id: u32) -> Option<(AqStage, usize)> {
        let map = chains()?;
        if map.get(&id).is_some_and(|rows| !rows.is_empty()) {
            return Some((AqStage::Parent(id), 1));
        }
        replay_sub(id)
    }
    pub fn replay_sub(id: u32) -> Option<(AqStage, usize)> {
        let parent = parent_of(id)?;
        Some((
            AqStage::Parent(parent),
            chains()?.get(&parent)?.iter().position(|q| q.sub == id)? + 1,
        ))
    }

    pub fn scene_objective(scene: u32) -> Option<(u32, u32)> {
        let mut result = None;
        for rows in chains()?.values() {
            for row in rows.iter().filter(|r| r.guide_scene == scene) {
                for cond in &row.rules.conditions {
                    if cond.0 != "QUEST_CONTENT_LUA_NOTIFY" {
                        continue;
                    }
                    let Some(source) = cond.4.strip_prefix('Q').and_then(|s| s.parse::<u32>().ok())
                    else {
                        continue;
                    };
                    if let Some((_, group)) = rows
                        .iter()
                        .find(|r| r.sub == source)
                        .and_then(|r| r.rules.notify.iter().find(|&&(s, g)| s == scene && g != 0))
                    {
                        if result.is_some() {
                            return None;
                        }
                        result = Some((row.sub, *group));
                    }
                }
            }
        }
        result
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct AqGadget {
        pub alias: String,
        pub id: u32,
        pub scene: u32,
        pub room: u32,
        pub position: [f32; 3],
        pub rotation: [f32; 3],
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct AqNpc {
        pub id: u32,
        pub alias: String,
        pub fsm: bool,
        pub scene: u32,
        pub room: u32,
        pub position: [f32; 3],
        pub rotation: [f32; 3],
    }

    fn chains() -> Option<&'static std::collections::BTreeMap<u32, Vec<AqSub>>> {
        static DATA: std::sync::OnceLock<Option<std::collections::BTreeMap<u32, Vec<AqSub>>>> =
            std::sync::OnceLock::new();
        DATA.get_or_init(|| {
            let res = super::profile_resources::loaded()?;
            let v = &res.all_quests.as_ref()?.aq_chains;
            let mut map = std::collections::BTreeMap::new();
            let mut device_base = 0u32;
            for (key, subs) in v.as_object()? {
                let parent: u32 = key.parse().ok()?;
                let mut rows: Vec<AqSub> = subs
                    .as_array()?
                    .iter()
                    .filter_map(|row| {
                        Some(AqSub {
                            rules: serde_json::from_value(row.clone()).ok()?,
                            sub: row.get("sub")?.as_u64()? as u32,
                            order: row.get("order")?.as_u64()? as u32,
                            content: row.get("content")?.as_u64()? as u32,
                            param: row.get("param")?.as_u64()? as u32,
                            groups: row
                                .get("groups")?
                                .as_array()?
                                .iter()
                                .filter_map(|g| g.as_u64().map(|n| n as u32))
                                .collect(),
                            hidden: row.get("hidden")?.as_bool()?,
                            finish_parent: row
                                .get("finishParent")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false),
                            guide_scene: row.get("guideScene").and_then(|v| v.as_u64()).unwrap_or(0)
                                as u32,
                            guide_position: row
                                .get("guidePosition")
                                .and_then(|position| serde_json::from_value(position.clone()).ok()),
                            transfers: row
                                .get("transfers")
                                .and_then(|v| v.as_array())
                                .into_iter()
                                .flatten()
                                .filter_map(|row| {
                                    let (point, scene, x, y, z, rx, ry, rz) =
                                        serde_json::from_value(row.clone()).ok()?;
                                    Some(astralia_core::domain::TransferPoint {
                                        scene,
                                        point,
                                        position: astralia_core::Vec3 { x, y, z },
                                        rotation: astralia_core::Vec3 {
                                            x: rx,
                                            y: ry,
                                            z: rz,
                                        },
                                    })
                                })
                                .collect(),
                            npcs: row
                                .get("npcs")
                                .and_then(|rows| rows.as_array())
                                .into_iter()
                                .flatten()
                                .filter_map(|row| {
                                    let (id, scene, room, x, y, z, rx, ry, rz, alias, fsm) =
                                        serde_json::from_value(row.clone()).ok()?;
                                    Some(AqNpc {
                                        id,
                                        alias,
                                        fsm,
                                        scene,
                                        room,
                                        position: [x, y, z],
                                        rotation: [rx, ry, rz],
                                    })
                                })
                                .collect(),
                            gadgets: row
                                .get("gadgets")
                                .and_then(|rows| rows.as_array())
                                .into_iter()
                                .flatten()
                                .filter_map(|row| {
                                    let (alias, id, scene, room, x, y, z, rx, ry, rz) =
                                        serde_json::from_value(row.clone()).ok()?;
                                    Some(AqGadget {
                                        alias,
                                        id,
                                        scene,
                                        room,
                                        position: [x, y, z],
                                        rotation: [rx, ry, rz],
                                    })
                                })
                                .collect(),
                        })
                    })
                    .collect();
                for step in &mut rows {
                    step.rules.device_base = device_base;
                    device_base =
                        device_base.checked_add(step.rules.devices.len().try_into().ok()?)?;
                }
                map.insert(parent, rows);
            }
            Some(map)
        })
        .as_ref()
    }

    pub fn quest_gadgets(sub: u32) -> &'static [AqGadget] {
        step(sub).map_or(&[], |row| row.gadgets.as_slice())
    }

    pub fn quest_npcs(sub: u32) -> &'static [AqNpc] {
        step(sub).map_or(&[], |row| row.npcs.as_slice())
    }

    pub fn readable_npc(id: u32) -> bool {
        matches!(id, 17386..=17391 | 17394)
    }

    pub fn quest_guide(sub: u32) -> Option<(u32, [f32; 3])> {
        if sub == 703780 {
            let point = metatron_phase_arrival(sub)?;
            return Some((
                point.scene,
                [point.position.x, point.position.y, point.position.z],
            ));
        }
        if sub == 703513 {
            return quest_guide(703505);
        }
        let row = step(sub)?;
        if sub == 703306 {
            let npc = row.npcs.first()?;
            return Some((npc.scene, npc.position));
        }
        if let Some(position) = row.guide_position {
            return Some((row.guide_scene, position));
        }
        let first = row
            .npcs
            .iter()
            .find(|npc| row.guide_scene == 0 || npc.scene == row.guide_scene)?;
        if row.guide_scene == 0 && row.npcs.iter().any(|npc| npc.scene != first.scene) {
            return None;
        }
        Some((first.scene, first.position))
    }

    pub fn quest_story(sub: u32) -> Option<(u32, u32)> {
        Some(match sub {
            703328 => (20402, 110703310),
            703330 => (20402, 110703311),
            703417 => (20404, 110703401),
            703420 | 703418 => (20404, 110703400),
            703604 => (20398, 110703600),
            703706 => (metatron_arena(), 110703700),
            _ => return None,
        })
    }

    pub fn quest_transmit(sub: u32, point: u32) -> Option<astralia_core::domain::TransferPoint> {
        quest_transmits(sub)
            .iter()
            .find(|row| row.point == point)
            .copied()
    }

    pub fn quest_transmits(sub: u32) -> &'static [astralia_core::domain::TransferPoint] {
        step(sub).map_or(&[], |row| row.transfers.as_slice())
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct AqChainStep {
        pub parent: u32,
        pub sub: u32,
        pub content: u32,
        pub param: u32,
        pub groups: Vec<u32>,
        pub hidden: bool,
    }

    pub fn chain_walk(stage: AqStage) -> Vec<AqChainStep> {
        let Some(map) = chains() else {
            return Vec::new();
        };
        let mut steps = Vec::new();
        for &parent in stage.chain_parents() {
            let Some(rows) = map.get(&parent) else {
                continue;
            };
            for row in rows {
                let (content, param) = if matches!(stage, AqStage::Parent(_)) {
                    row.rules
                        .conditions
                        .first()
                        .map_or((0, row.sub), |c| (c.1, c.2))
                } else if let Some(dungeon) = super::world::quest_dungeon(row.sub) {
                    (AQ_DUNGEON_ARRIVAL, dungeon.id)
                } else if matches!(row.sub, 703316 | 703704 | 703707) {
                    (AQ_ENCOUNTER_COMPLETE, row.sub)
                } else if row.sub == 703723 {
                    (AQ_SURFACE_ARRIVAL, 3)
                } else if row.sub == 703513 {
                    (AQ_SCENE_ARRIVAL, 1162)
                } else if row.sub == 703701 && row.content == 0 {
                    (AQ_TIME_WINDOW, row.sub)
                } else if matches!(row.sub, 703330 | 703332 | 703604 | 703705 | 703706) {
                    (QUEST_CONTENT_LUA_NOTIFY, row.sub)
                } else if matches!(
                    row.content,
                    QUEST_CONTENT_COMPLETE_TALK | QUEST_CONTENT_FINISH_PLOT
                ) {
                    (row.content, row.param)
                } else {
                    continue;
                };
                steps.push(AqChainStep {
                    parent,
                    sub: row.sub,
                    content,
                    param,
                    groups: row.groups.clone(),
                    hidden: row.hidden,
                });
                if row.finish_parent && !matches!(stage, AqStage::Parent(_)) {
                    break;
                }
            }
        }
        steps
    }

    const MISSING_TALKS_7252: &[u32] = &[
        703301, 703302, 703303, 703304, 703305, 703306, 703307, 703308, 703309, 703310, 703311,
        703312, 703313, 703315, 703316, 703317, 703318, 703319, 703320, 703323, 703324, 703326,
        703327, 703329, 703331, 703333, 703352, 703356, 703401, 703402, 703403, 703404, 703405,
        703406, 703407, 703408, 703409, 703410, 703411, 703412, 703413, 703415, 703417, 703418,
        703501, 703502, 703503, 703504, 703505, 703506, 703507, 703508, 703509, 703510, 703511,
        703512, 703601, 703602, 703603, 703605, 703606, 703607, 703608, 703641, 703642, 703703,
        703708, 703709, 703710, 703711, 703720, 703721, 703722, 703730, 703780,
    ];

    pub fn advance_blank_talk(
        walk: &[AqChainStep],
        pos: usize,
        active: &[u32],
        closed: usize,
    ) -> Option<AqAdvance> {
        let current = walk.get(pos.checked_sub(1)?)?;
        let eligible = match current.content {
            QUEST_CONTENT_FINISH_PLOT | QUEST_CONTENT_LUA_NOTIFY => {
                current.param == current.sub && plot_fallback(current.sub).is_some()
            }
            QUEST_CONTENT_COMPLETE_TALK => MISSING_TALKS_7252.binary_search(&current.param).is_ok(),
            _ => false,
        };
        if !eligible || !active.contains(&current.sub) {
            return None;
        }
        advance_chain(walk, pos, active, closed, current.content, current.param)
    }

    pub fn plot_fallback(sub: u32) -> Option<(u32, [f32; 3], f32)> {
        let target = match sub {
            703310 => (20400, quest_guide(sub)?.1, 15.0),
            703311 => (20400, quest_guide(sub)?.1, 30.0),
            703312 => (20400, quest_guide(sub)?.1, 50.0),
            703319 | 703321 | 703322 => (20394, [7684.387, 221.458, 7737.930], 30.0),
            703325 => (20401, [9247.467, 412.438, 2426.632], 30.0),
            703328 => (20402, [9735.748, 246.798, 4094.861], 200.0),
            703330 => (20402, quest_guide(703331)?.1, 60.0),
            703332 => (20402, quest_guide(703333)?.1, 60.0),
            703334 => (20402, [9734.095, 218.219, 3455.429], 50.0),
            703415 => (20395, [9508.408, 381.772, 6731.168], 20.0),
            703416 => (3, [9487.697, 380.304, 6748.961], 30.0),
            703417 => (20404, quest_guide(703417)?.1, 20.0),
            703604 => (20398, quest_guide(703604)?.1, 40.0),
            703705 | 703706 => {
                let position = metatron_phase_arrival(sub)?.position;
                (metatron_arena(), [position.x, position.y, position.z], 55.0)
            }
            703702 => (1162, [-12.422, -0.791, 27.657], 15.0),
            703403 | 703414 | 703420 | 703426 | 703712 | 703713 | 703717 | 703719 => {
                let gadget = quest_gadgets(sub).first()?;
                (gadget.scene, gadget.position, 20.0)
            }
            _ => return None,
        };
        Some(target)
    }

    pub fn in_plot_fallback_area(sub: u32, scene: u32, position: [f32; 3]) -> bool {
        let Some((target_scene, center, radius)) = plot_fallback(sub) else {
            return false;
        };
        let near = |target: [f32; 3]| {
            std::iter::zip(position, target)
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f32>()
                <= radius.powi(2)
        };
        (scene == target_scene && near(center))
            || quest_gadgets(sub)
                .iter()
                .any(|gadget| gadget.scene == scene && near(gadget.position))
    }

    pub fn subs_groups(subs: &[u32]) -> Vec<u32> {
        let Some(map) = chains() else {
            return Vec::new();
        };
        let mut groups = Vec::new();
        for subs in subs {
            for row in map.values().flatten() {
                if row.sub == *subs {
                    groups.extend(row.groups.iter().copied());
                }
            }
        }
        groups.sort_unstable();
        groups.dedup();
        groups
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct AqAdvance {
        pub finished: Vec<u32>,
        pub activated: Vec<u32>,
        pub groups: Vec<u32>,
        pub closed_parents: Vec<u32>,
        pub closed_subs: Vec<u32>,
        pub chapter_notifies: Vec<(u32, u32)>,
        pub pos: usize,
        pub active: Vec<u32>,
        pub closed: usize,
    }

    pub fn advance_chain(
        walk: &[AqChainStep],
        pos: usize,
        active: &[u32],
        closed: usize,
        content: u32,
        param: u32,
    ) -> Option<AqAdvance> {
        let matched_step = walk.iter().take(pos).enumerate().find(|(_, step)| {
            active.contains(&step.sub)
                && step.param == param
                && (step.content == content
                    || (content == 0
                        && matches!(
                            step.content,
                            QUEST_CONTENT_COMPLETE_TALK | QUEST_CONTENT_FINISH_PLOT
                        )))
        })?;
        let finished_sub = matched_step.1.sub;
        let mut new_active: Vec<u32> = active
            .iter()
            .copied()
            .filter(|&sub| sub != finished_sub)
            .collect();
        let mut new_pos = pos;
        let mut activated = Vec::new();
        let mut groups = Vec::new();
        let mut chapter_notifies = Vec::new();
        if let Some((chapter, state)) = chapter_event(finished_sub)
            && state == CHAPTER_STATE_END
        {
            chapter_notifies.push((chapter, state));
        }
        if matched_step.0 + 1 == pos && new_pos < walk.len() {
            let step = &walk[new_pos];
            activated.push(step.sub);
            groups.extend(step.groups.iter().copied());
            new_active.push(step.sub);
            new_pos += 1;
        }
        for &sub in &activated {
            if let Some((chapter, state)) = chapter_event(sub) {
                if state == CHAPTER_STATE_BEGIN {
                    chapter_notifies.push((chapter, state));
                }
            }
        }
        let mut parent_order: Vec<u32> = Vec::new();
        let mut last_idx: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
        for (index, step) in walk.iter().enumerate() {
            if !parent_order.contains(&step.parent) {
                parent_order.push(step.parent);
            }
            last_idx.insert(step.parent, index);
        }
        let mut closed_parents = Vec::new();
        let mut closed_subs = Vec::new();
        let mut new_closed = closed;
        for (index, &parent) in parent_order.iter().enumerate().skip(closed) {
            let last = last_idx[&parent];
            if last >= new_pos || new_active.contains(&walk[last].sub) {
                break;
            }
            closed_parents.push(parent);
            if let Some(rows) = chains().and_then(|map| map.get(&parent)) {
                closed_subs.extend(rows.iter().map(|row| row.sub));
            }
            new_closed = index + 1;
        }
        new_active.retain(|sub| !closed_subs.contains(sub));
        Some(AqAdvance {
            finished: vec![finished_sub],
            chapter_notifies,
            activated,
            groups,
            closed_parents,
            closed_subs,
            pos: new_pos,
            active: new_active,
            closed: new_closed,
        })
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct AqPresentation {
        pub finished_parents: Vec<u32>,
        pub finished_subs: Vec<u32>,
        pub active: Vec<(u32, Vec<u32>)>,
        pub active_groups: Vec<u32>,
        pub walk_pos: usize,
    }

    pub fn presentation(stage: AqStage) -> AqPresentation {
        let pending = stage.pending_parents();
        let walk = chain_walk(stage);
        let mut active: Vec<(u32, Vec<u32>)> = Vec::new();
        let mut active_groups: Vec<u32> = Vec::new();
        let mut walk_pos: usize = 0;
        if let Some(first) = walk.first() {
            active.push((first.sub, finish_progress_partial(first.sub)));
            walk_pos += 1;
            active_groups.extend(first.groups.iter().copied());
        }
        active_groups.sort_unstable();
        active_groups.dedup();
        let Some((parents, subs)) = all_quests() else {
            return AqPresentation {
                finished_parents: Vec::new(),
                finished_subs: Vec::new(),
                active,
                active_groups,
                walk_pos,
            };
        };
        let profile = super::profile_resources::loaded();
        let links = profile
            .as_deref()
            .and_then(|profile| profile.all_quests.as_ref());
        AqPresentation {
            finished_parents: parents
                .iter()
                .copied()
                .filter(|parent| !pending.contains(parent))
                .collect(),
            finished_subs: subs
                .iter()
                .copied()
                .filter(|&sub| {
                    !pending.contains(&sub)
                        && !links
                            .and_then(|quests| quests.parent_of(sub))
                            .is_some_and(|parent| pending.contains(&parent))
                })
                .collect(),
            walk_pos,
            active,
            active_groups,
        }
    }

    pub fn presentation_at(
        stage: AqStage,
        next: u32,
    ) -> Option<(AqPresentation, usize, Option<u32>)> {
        let walk = chain_walk(stage);
        if walk.is_empty() {
            return None;
        }
        let completed = if next == 0 {
            walk.len()
        } else {
            walk.iter().position(|step| step.sub == next)?
        };
        let active = walk.get(completed);
        let mut staged = presentation(stage);
        let mut closed = 0;
        for step in &walk[..completed] {
            staged.finished_subs.push(step.sub);
            if active.is_none_or(|pending| pending.parent != step.parent)
                && !staged.finished_parents.contains(&step.parent)
            {
                staged.finished_parents.push(step.parent);
                closed += 1;
                staged
                    .finished_subs
                    .extend(chains()?.get(&step.parent)?.iter().map(|row| row.sub));
            }
        }
        staged.finished_subs.sort_unstable();
        staged.finished_subs.dedup();
        staged.active = active
            .into_iter()
            .map(|step| (step.sub, finish_progress_partial(step.sub)))
            .collect();
        staged.active_groups = active.map_or_else(Vec::new, |step| step.groups.clone());
        staged.walk_pos = completed + usize::from(active.is_some());
        Some((
            staged,
            closed,
            completed.checked_sub(1).map(|index| walk[index].sub),
        ))
    }

    pub fn all_quests() -> Option<(&'static [u32], &'static [u32])> {
        static DATA: std::sync::OnceLock<Option<(Vec<u32>, Vec<u32>)>> = std::sync::OnceLock::new();
        let data = DATA.get_or_init(|| {
            let res = super::profile_resources::loaded()?;
            let aq = res.all_quests.as_ref()?;
            (!aq.parents.is_empty()).then(|| (aq.parents.clone(), aq.subs.clone()))
        });
        data.as_ref().map(|(p, s)| (p.as_slice(), s.as_slice()))
    }
    fn progress_map() -> &'static std::collections::HashMap<String, usize> {
        static DATA: std::sync::OnceLock<std::collections::HashMap<String, usize>> =
            std::sync::OnceLock::new();
        DATA.get_or_init(|| {
            super::profile_resources::loaded()
                .and_then(|res| res.all_quests.as_ref().map(|aq| aq.progress.clone()))
                .unwrap_or_default()
        })
    }
    pub fn finish_progress(sub: u32) -> Vec<u32> {
        if let Some(row) = step(sub)
            && !row.rules.conditions.is_empty()
        {
            return row.rules.conditions.iter().map(|c| c.3).collect();
        }
        finish_progress_with(sub, 1)
    }
    pub fn finish_progress_partial(sub: u32) -> Vec<u32> {
        finish_progress_with(sub, 0)
    }
    fn finish_progress_with(sub: u32, fill: u32) -> Vec<u32> {
        let count = progress_map().get(&sub.to_string()).copied().unwrap_or(1);
        vec![fill; count]
    }
}

pub mod shop {
    use prost::Message;
    pub const BROWSE_REQ: u16 = 26176;
    pub const BROWSE_RSP: u16 = 20067;
    #[derive(Clone, PartialEq, Message)]
    pub struct BrowseRequest {
        #[prost(uint32, tag = "13")]
        pub kind: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct Catalogue {
        #[prost(uint32, tag = "7")]
        pub kind: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct BrowseResponse {
        #[prost(message, optional, tag = "13")]
        pub catalogue: Option<Catalogue>,
        #[prost(uint32, tag = "6")]
        pub kind: u32,
        #[prost(int32, tag = "2")]
        pub retcode: i32,
    }
    pub fn browse(request: BrowseRequest) -> BrowseResponse {
        BrowseResponse {
            catalogue: Some(Catalogue { kind: request.kind }),
            kind: request.kind,
            retcode: 0,
        }
    }
}

pub mod stygian {

    pub fn active_schedule() -> u32 {
        super::profile_resources::loaded()
            .and_then(|r| r.stygian.as_ref().map(|s| s.schedule))
            .unwrap_or(0)
    }

    pub fn arena_for(round: u32) -> Option<super::profile_resources::StygianArena> {
        super::profile_resources::loaded()?
            .stygian
            .as_ref()?
            .arenas
            .get(round.checked_sub(1)? as usize)
            .cloned()
    }

    pub fn arena_by_scene(scene: u32) -> Option<super::profile_resources::StygianArena> {
        super::profile_resources::loaded()?
            .stygian
            .as_ref()?
            .arenas
            .iter()
            .find(|arena| arena.scene == scene)
            .cloned()
    }

    pub fn is_stygian_scene(scene: u32) -> bool {
        arena_by_scene(scene).is_some()
    }

    pub fn dungeon_operation(
        scene: u32,
        option: i32,
        quit: bool,
    ) -> Option<TimedChallengeOperation> {
        let resources = super::profile_resources::loaded()?;
        let profile = resources.stygian.as_ref()?;
        if !profile.scenes.contains(&scene) {
            return None;
        }
        if profile.replay_option == Some(option) {
            Some(TimedChallengeOperation::Retry)
        } else if profile.cancel_option == Some(option) {
            Some(if quit {
                TimedChallengeOperation::Leave
            } else {
                TimedChallengeOperation::Abort
            })
        } else {
            None
        }
    }

    pub fn active_reliquary_valid(id: u32) -> bool {
        super::profile_resources::loaded()
            .and_then(|res| res.stygian.as_ref().map(|st| st.reliquaries.contains(&id)))
            .unwrap_or(false)
    }

    pub fn active_reliquaries_len() -> usize {
        super::profile_resources::loaded()
            .and_then(|res| res.stygian.as_ref().map(|st| st.reliquaries.len()))
            .unwrap_or(0)
    }

    fn active_difficulties() -> Vec<u32> {
        super::profile_resources::loaded()
            .and_then(|res| {
                let st = res.stygian.as_ref()?;
                (!st.levels.is_empty()).then(|| st.levels.iter().map(|l| l.difficulty).collect())
            })
            .unwrap_or_else(|| (1..=6).collect())
    }

    use crate::{ProtocolError, wire_budget};
    use astralia_core::domain::{Command, TimedChallengeOperation};
    use prost::Message;

    pub const CREATE_REQUEST: u16 = 26102;
    pub const RECORD_RESULT_REQUEST: u16 = 28315;
    pub const RETRY_REQUEST: u16 = 3599;
    pub const RETRY_RESPONSE: u16 = 3600;
    pub const SAVE_TEAMS_REQUEST: u16 = 20827;
    pub const SELECT_ROUND_REQUEST: u16 = 4121;
    pub const RETURN_TO_PREPARATION_REQUEST: u16 = 8764;
    pub const QUIT_DUNGEON_REQUEST: u16 = 20187;
    pub const QUIT_DUNGEON_RESPONSE: u16 = 9622;
    pub const DUNGEON_FIRST_PASS_REQUEST: u16 = 9487;
    pub const DUNGEON_FIRST_PASS_RESPONSE: u16 = 7199;
    #[derive(Clone, PartialEq, Message)]
    pub struct QuitDungeonRequest {
        #[prost(bool, tag = "6")]
        pub flag: bool,
        #[prost(uint32, tag = "13")]
        pub point: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct QuitDungeonResponse {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(uint32, tag = "4")]
        pub point: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonFirstPassResponse {
        #[prost(uint32, repeated, tag = "1")]
        pub done: Vec<u32>,
        #[prost(int32, tag = "5")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "8")]
        pub open: Vec<u32>,
    }
    pub const DIFFICULTY_REQUEST: u16 = 3809;
    pub const DIFFICULTY_RESPONSE: u16 = 25932;
    #[derive(Clone, PartialEq, Message)]
    pub struct DifficultyRequest {
        #[prost(uint32, tag = "3")]
        pub difficulty: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DifficultyResponse {
        #[prost(int32, tag = "13")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "14")]
        pub schedules: Vec<u32>,
    }
    pub fn decode_difficulty(body: &[u8]) -> Result<Command, ProtocolError> {
        wire_budget::validate(body, 8)?;
        wire_budget::check_u32(body, &[3])?;
        let request = DifficultyRequest::decode(body)?;
        if !(1..=6).contains(&request.difficulty) {
            return Err(ProtocolError::InvalidInput);
        }
        Ok(Command::TimedChallenge {
            operation: TimedChallengeOperation::Difficulty,
            difficulty: request.difficulty,
            round: 0,
            teams: [[0; 4]; 3],
        })
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RetryRequest {
        #[prost(bool, tag = "2")]
        pub confirm: bool,
        #[prost(uint32, repeated, tag = "9")]
        pub avatars: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RetryResponse {
        #[prost(int32, tag = "10")]
        pub retcode: i32,
    }
    pub fn decode_retry(body: &[u8]) -> Result<Command, ProtocolError> {
        if body.len() > 4096 {
            return Err(ProtocolError::Budget);
        }
        wire_budget::validate(body, 64)?;
        let request = RetryRequest::decode(body)?;
        if request.avatars.len() > 12 {
            return Err(ProtocolError::InvalidInput);
        }
        Ok(Command::TimedChallenge {
            operation: TimedChallengeOperation::Retry,
            difficulty: 0,
            round: 0,
            teams: [[0; 4]; 3],
        })
    }
    pub const ASSET_READY_REQUEST: u16 = 638;
    #[derive(Clone, PartialEq, Message)]
    pub struct AssetReadyRequest {
        #[prost(map = "uint32,bytes", tag = "4")]
        pub entities: std::collections::HashMap<u32, bytes::Bytes>,
    }
    pub fn decode_asset_ready(body: &[u8]) -> Result<Command, ProtocolError> {
        if body.len() > 65536 {
            return Err(ProtocolError::Budget);
        }
        wire_budget::validate(body, 4096)?;
        let message = AssetReadyRequest::decode(body)?;
        if message.entities.len() > 64 {
            return Err(ProtocolError::Budget);
        }
        Ok(Command::TimedChallengeAssetReady {
            entities: message.entities.into_keys().collect(),
        })
    }
    pub fn dungeon_for(_difficulty: u32, round: u32) -> Option<u32> {
        Some(arena_for(round)?.dungeon)
    }
    pub fn scene_dungeon(difficulty: u32, round: u32) -> Option<u32> {
        if !(1..=6).contains(&difficulty) || !(1..=3).contains(&round) {
            return None;
        }
        dungeon_for(difficulty, round)
    }
    pub const CREATE_RESPONSE: u16 = 8647;
    pub const CONTEXT_NOTIFY: u16 = 26308;
    pub const DUNGEON_INFO_NOTIFY: u16 = 9418;
    pub const DUNGEON_TEAM_NOTIFY: u16 = 2627;
    pub const DUNGEON_CONTEXT_NOTIFY: u16 = 21746;
    pub const AUXILIARY_TEAM_NOTIFY: u16 = 921;
    pub const SELECTION_NOTIFY: u16 = 470;
    #[derive(Clone, PartialEq, Message)]
    pub struct SelectionNotify {
        #[prost(message, optional, tag = "3")]
        pub context: Option<SelectionContext>,
        #[prost(uint32, tag = "6")]
        pub owner: u32,
        #[prost(int32, tag = "10")]
        pub purpose: i32,
        #[prost(fixed64, tag = "13")]
        pub instance: u64,
        #[prost(message, repeated, tag = "14")]
        pub players: Vec<DungeonPlayer>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SelectionContext {
        #[prost(message, optional, tag = "17139")]
        pub detail: Option<SelectionDetail>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SelectionDetail {
        #[prost(uint32, tag = "1")]
        pub round: u32,
        #[prost(uint32, tag = "5")]
        pub difficulty: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AuxiliaryTeamNotify {
        #[prost(uint32, tag = "1")]
        pub entity: u32,
        #[prost(message, repeated, tag = "6")]
        pub avatars: Vec<super::SceneTeamAvatarProbe>,
        #[prost(int32, tag = "7")]
        pub change: i32,
        #[prost(bool, tag = "9")]
        pub multiplayer: bool,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonContextNotify {
        #[prost(message, optional, tag = "15")]
        pub context: Option<DungeonContext>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonContext {
        #[prost(uint64, tag = "1")]
        pub token: u64,
        #[prost(uint32, tag = "7")]
        pub difficulty: u32,
        #[prost(uint32, tag = "2")]
        pub schedule: u32,
        #[prost(uint32, tag = "8")]
        pub unlocked_difficulty: u32,
        #[prost(uint32, tag = "9")]
        pub owner: u32,
        #[prost(bool, tag = "12")]
        pub multiplayer: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonInfo {
        #[prost(message, repeated, tag = "3")]
        pub rounds: Vec<Round>,
        #[prost(int32, tag = "1")]
        pub phase: i32,
        #[prost(uint32, tag = "2")]
        pub owner: u32,
        #[prost(uint32, tag = "4")]
        pub dungeon: u32,
        #[prost(message, repeated, tag = "11")]
        pub players: Vec<DungeonPlayer>,
        #[prost(uint32, tag = "12")]
        pub difficulty: u32,
        #[prost(message, optional, tag = "13")]
        pub gallery: Option<Gallery>,
        #[prost(fixed64, tag = "14")]
        pub instance: u64,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct Gallery {
        #[prost(message, repeated, tag = "1")]
        pub progress_info_list: Vec<SceneGalleryProgressInfo>,
        #[prost(message, optional, tag = "1716")]
        pub ability_groups: Option<GalleryAbilityGroups>,
        #[prost(message, optional, tag = "7")]
        pub custom_gallery_info: Option<CustomGalleryInfo>,
        #[prost(uint32, tag = "11")]
        pub pre_start_end_time: u32,
        #[prost(uint32, tag = "2")]
        pub id: u32,
        #[prost(uint32, tag = "13")]
        pub start_time: u32,
        #[prost(int32, tag = "14")]
        pub stage: i32,
        #[prost(uint32, tag = "15")]
        pub owner: u32,
        #[prost(uint64, tag = "1578")]
        pub start_time_ms: u64,
        #[prost(uint32, tag = "5")]
        pub player_count: u32,
        #[prost(uint32, tag = "6")]
        pub end_time: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CustomGalleryInfo {
        #[prost(bool, tag = "4")]
        pub is_need_update: bool,
        #[prost(message, repeated, tag = "5")]
        pub score_board_list: Vec<CustomGalleryScoreBoard>,
        #[prost(uint32, repeated, tag = "8")]
        pub modified_progress_id_list: Vec<u32>,
        #[prost(message, repeated, tag = "15")]
        pub progress_list: Vec<CustomGalleryProgressInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SceneGalleryProgressInfo {
        #[prost(string, tag = "4")]
        pub key: String,
        #[prost(uint32, tag = "5")]
        pub ui_form: u32,
        #[prost(uint32, tag = "9")]
        pub progress: u32,
        #[prost(uint32, repeated, tag = "14")]
        pub progress_stage_list: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryAbilityGroups {
        #[prost(message, repeated, tag = "4")]
        pub groups: Vec<GalleryAbilityGroup>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryAbilityGroup {
        #[prost(message, repeated, tag = "3")]
        pub overrides: Vec<super::EmptyMessage>,
        #[prost(string, tag = "8")]
        pub name: String,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryParticipants {
        #[prost(uint32, repeated, tag = "8")]
        pub uids: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CustomGalleryScoreBoard {
        #[prost(uint32, tag = "3")]
        pub target_score: u32,
        #[prost(uint32, tag = "8")]
        pub current_score: u32,
        #[prost(uint32, repeated, tag = "12")]
        pub progress_id_list: Vec<u32>,
        #[prost(enumeration = "i32", tag = "13")]
        pub type_: i32,
        #[prost(string, tag = "14")]
        pub name: String,
        #[prost(oneof = "custom_gallery_score_board::Detail", tags = "21,775,134")]
        pub detail: Option<custom_gallery_score_board::Detail>,
    }
    pub mod custom_gallery_score_board {
        #[derive(Clone, PartialEq, prost::Message)]
        pub struct Timer {
            #[prost(bool, tag = "2")]
            pub is_paused: bool,
            #[prost(int32, tag = "13")]
            pub passed_time: i32,
            #[prost(uint32, tag = "15")]
            pub start_time: u32,
        }
        #[derive(Clone, PartialEq, prost::Message)]
        pub struct Countdown {
            #[prost(int32, tag = "6")]
            pub passed_time: i32,
            #[prost(uint32, tag = "11")]
            pub start_time: u32,
            #[prost(bool, tag = "13")]
            pub is_paused: bool,
        }
        #[derive(Clone, PartialEq, prost::Message)]
        pub struct Normal {}
        #[derive(Clone, PartialEq, prost::Oneof)]
        pub enum Detail {
            #[prost(message, tag = "21")]
            Timer(Timer),
            #[prost(message, tag = "775")]
            Countdown(Countdown),
            #[prost(message, tag = "134")]
            Normal(Normal),
        }
    }
    pub const CUSTOM_GALLERY_SCORE_BOARD_TIMER: i32 = 2;
    pub const CUSTOM_GALLERY_SCORE_BOARD_UPDATE: u16 = 22900;
    #[derive(Clone, PartialEq, Message)]
    pub struct CustomGalleryScoreBoardUpdate {
        #[prost(uint32, tag = "13")]
        pub gallery_id: u32,
        #[prost(message, optional, tag = "14")]
        pub score_board: Option<CustomGalleryScoreBoard>,
    }
    pub const GALLERY_INFO_NOTIFY: u16 = 26107;
    pub const GALLERY_LIST_RESPONSE: u16 = 29362;
    pub const GALLERY_LIST_REQUEST: u16 = 25383;
    pub const GALLERY_PRE_START_NOTIFY: u16 = 4712;
    pub const GALLERY_WILL_START_COUNTDOWN_NOTIFY: u16 = 4412;
    pub const CHALLENGE_TIMER_NOTIFY: u16 = 3217;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChallengeTimerNotify {
        #[prost(uint32, tag = "2")]
        pub value: u32,
        #[prost(uint32, tag = "12")]
        pub seconds: u32,
    }
    pub const COMMON_TIPS_NOTIFY: u16 = 23101;
    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarDieAnimationEndRequest {
        #[prost(uint64, tag = "2")]
        pub die_guid: u64,
        #[prost(message, optional, tag = "11")]
        pub reborn_pos: Option<super::SceneVector>,
        #[prost(uint32, tag = "15")]
        pub value: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct AvatarDieAnimationEndResponse {
        #[prost(int32, tag = "12")]
        pub retcode: i32,
        #[prost(uint64, tag = "2")]
        pub die_guid: u64,
        #[prost(uint32, tag = "5")]
        pub value: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ClientAiState {
        #[prost(uint32, tag = "9")]
        pub tactic: u32,
        #[prost(uint32, tag = "11")]
        pub entity: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CommonTips {
        #[prost(string, tag = "11")]
        pub content: String,
        #[prost(string, tag = "12")]
        pub title: String,
        #[prost(uint32, tag = "9")]
        pub close_time: u32,
    }
    pub const GALLERY_START_NOTIFY: u16 = 28181;
    pub const GALLERY_STOP_NOTIFY: u16 = 24922;
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryStop {
        #[prost(int32, tag = "8")]
        pub reason: i32,
        #[prost(uint32, tag = "12")]
        pub id: u32,
    }
    pub const CUSTOM_GALLERY_PROGRESS_UPDATE: u16 = 21053;
    pub const CUSTOM_GALLERY_TARGET_NOTIFY: u16 = 24895;
    pub const LEYLINE_START_TARGET: u32 = 50701001;
    #[derive(Clone, PartialEq, Message)]
    pub struct CustomGalleryTargetNotify {
        #[prost(uint32, repeated, tag = "9")]
        pub uid_list: Vec<u32>,
        #[prost(uint32, tag = "11")]
        pub target_id: u32,
        #[prost(uint32, tag = "15")]
        pub gallery_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CustomGalleryProgressUpdate {
        #[prost(uint32, tag = "2")]
        pub gallery_id: u32,
        #[prost(message, optional, tag = "12")]
        pub progress: Option<CustomGalleryProgressInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CustomGalleryProgressInfo {
        #[prost(uint32, repeated, tag = "6")]
        pub uid_list: Vec<u32>,
        #[prost(uint32, tag = "7")]
        pub status: u32,
        #[prost(uint32, tag = "8")]
        pub theme_id: u32,
        #[prost(uint32, tag = "11")]
        pub progress_id: u32,
        #[prost(string, repeated, tag = "12")]
        pub score_board_list: Vec<String>,
    }
    pub const LEYLINE_PROGRESS_MAIN: u32 = 50702007;
    pub const LEYLINE_PROGRESS_BEST: u32 = 50702008;

    pub fn leyline_preparation_hud(
        state: &astralia_core::domain::TimedChallengeState,
        uid: u32,
    ) -> CustomGalleryInfo {
        let difficulty = state.difficulty.clamp(1, 6) as usize - 1;
        let times = state.best_times[difficulty];
        let completed =
            std::array::from_fn::<_, 3, _>(|i| state.completed[difficulty][i] && times[i] > 0);
        let cleared = completed.iter().filter(|&&done| done).count() as u32;
        let total = times.into_iter().fold(0u32, u32::saturating_add);
        let rows = [
            (50702001, "LeyLineCleared", Some(cleared), 3),
            (
                if cleared == 3 { 50702002 } else { 50702009 },
                "LeyLineTotal",
                (cleared == 3).then_some(total),
                0,
            ),
            (
                if completed[0] { 50702003 } else { 50702010 },
                "LeyLineField1",
                completed[0].then_some(times[0]),
                0,
            ),
            (
                if completed[1] { 50702004 } else { 50702011 },
                "LeyLineField2",
                completed[1].then_some(times[1]),
                0,
            ),
            (
                if completed[2] { 50702005 } else { 50702012 },
                "LeyLineField3",
                completed[2].then_some(times[2]),
                0,
            ),
        ];
        let mut progress_list = Vec::new();
        let mut score_board_list = Vec::new();
        for (index, (id, name, score, target_score)) in rows.into_iter().enumerate() {
            let mut entry = CustomGalleryProgressInfo {
                uid_list: vec![uid],
                status: u32::from(if index == 0 {
                    cleared == 3
                } else {
                    score.is_some()
                }),
                theme_id: 0,
                progress_id: id,
                score_board_list: Vec::new(),
            };
            if let Some(current_score) = score {
                entry.score_board_list.push(name.into());
                score_board_list.push(CustomGalleryScoreBoard {
                    current_score,
                    target_score,
                    progress_id_list: vec![id],
                    type_: 0,
                    name: name.into(),
                    detail: Some(custom_gallery_score_board::Detail::Normal(
                        custom_gallery_score_board::Normal {},
                    )),
                });
            }
            progress_list.push(entry);
        }
        let modified_progress_id_list = progress_list
            .iter()
            .map(|entry| entry.progress_id)
            .collect();
        CustomGalleryInfo {
            is_need_update: true,
            score_board_list,
            modified_progress_id_list,
            progress_list,
        }
    }
    pub const LEYLINE_BOARD_MAIN: &str = "LeyLineBattleTime";
    pub const LEYLINE_BOARD_BEST: &str = "LeyLineBestTime";
    pub const CUSTOM_GALLERY_PROGRESS_ACTIVE: u32 = 1;
    pub const CHALLENGE_BEGIN_NOTIFY: u16 = 24440;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChallengeBegin {
        #[prost(uint32, tag = "6")]
        pub group_id: u32,
        #[prost(uint32, repeated, tag = "7")]
        pub param_list: Vec<u32>,
        #[prost(uint32, repeated, tag = "8")]
        pub uid_list: Vec<u32>,
        #[prost(uint32, tag = "9")]
        pub challenge_id: u32,
        #[prost(uint32, tag = "11")]
        pub challenge_index: u32,
        #[prost(uint32, tag = "14")]
        pub father_index: u32,
    }
    pub const CHALLENGE_FINISH_NOTIFY: u16 = 20439;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChallengeFinish {
        #[prost(uint32, tag = "3")]
        pub time_cost: u32,
        #[prost(bool, tag = "4")]
        pub is_success: bool,
        #[prost(uint32, tag = "7")]
        pub challenge_index: u32,
        #[prost(bool, tag = "8")]
        pub is_new_record: bool,
        #[prost(uint32, tag = "11")]
        pub finish_type: u32,
        #[prost(uint32, tag = "14")]
        pub challenge_record_type: u32,
        #[prost(uint32, tag = "15")]
        pub current_value: u32,
    }
    pub const CHALLENGE_FINISH_TYPE_FAIL: u32 = 1;
    pub const CHALLENGE_FINISH_TYPE_SUCC: u32 = 2;
    pub const CHALLENGE_INDEX: u32 = 1;
    pub const CHALLENGE_DATA_NOTIFY: u16 = 5611;
    #[derive(Clone, PartialEq, Message)]
    pub struct ChallengeData {
        #[prost(uint32, tag = "9")]
        pub param_index: u32,
        #[prost(uint32, tag = "11")]
        pub challenge_index: u32,
        #[prost(uint32, tag = "13")]
        pub value: u32,
    }
    pub const LEYLINE_SETTLE_NOTIFY: u16 = 6518;
    pub const RECORD_RESULT_RESPONSE: u16 = 8273;
    #[derive(Clone, PartialEq, Message)]
    pub struct RecordResult {
        #[prost(message, repeated, tag = "4")]
        pub rounds: Vec<Round>,
        #[prost(uint32, tag = "8")]
        pub round: u32,
        #[prost(bool, tag = "3")]
        pub is_new_record: bool,
        #[prost(int32, tag = "6")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LeylineSettle {
        #[prost(bool, tag = "1")]
        pub flag1: bool,
        #[prost(bool, tag = "2")]
        pub flag2: bool,
        #[prost(bool, tag = "4")]
        pub flag4: bool,
        #[prost(uint32, repeated, tag = "5")]
        pub param5: Vec<u32>,
        #[prost(bool, tag = "6")]
        pub flag6: bool,
        #[prost(uint32, tag = "8")]
        pub difficulty: u32,
        #[prost(bool, tag = "9")]
        pub is_succ: bool,
        #[prost(message, optional, tag = "10")]
        pub current: Option<Round>,
        #[prost(bool, tag = "12")]
        pub is_new_record: bool,
        #[prost(message, repeated, tag = "13")]
        pub rounds: Vec<Round>,
        #[prost(uint32, tag = "14")]
        pub cur_round: u32,
    }
    pub const SAVE_TEAMS_RESPONSE: u16 = 2737;
    #[derive(Clone, PartialEq, Message)]
    pub struct SaveTeamsResponse {
        #[prost(uint32, repeated, tag = "15")]
        pub trial: Vec<u32>,
        #[prost(uint32, repeated, tag = "14")]
        pub reliquaries: Vec<u32>,
        #[prost(int32, tag = "13")]
        pub retcode: i32,
    }
    pub const LOCAL_LEGEND_INFO_RESPONSE: u16 = 28216;
    pub const MARE_RESPAWN_SECONDS: u64 = 60;
    pub const MARE_MAX_WAIT_SECONDS: u64 = 300;
    pub const MARE_LEGENDS: [(u32, u32, [f32; 3]); 2] = [
        (207, 25100501, [-30.013, 260.360, 390.923]),
        (208, 25502501, [-41.477, 358.991, 1272.524]),
    ];

    pub fn mare_position(model: u32) -> Option<[f32; 3]> {
        MARE_LEGENDS
            .iter()
            .find(|row| row.1 == model)
            .map(|row| row.2)
    }

    pub fn local_legend_id(monster_id: u32) -> Option<u32> {
        let resources = super::profile_resources::loaded()?;
        let legends = resources.local_legends.as_ref()?;
        legends
            .legends
            .iter()
            .find(|row| row.models().any(|model| model == monster_id))
            .map(|row| row.id)
    }

    pub fn legend_ids() -> Vec<u32> {
        super::profile_resources::loaded()
            .and_then(|r| {
                r.local_legends
                    .as_ref()
                    .map(|data| data.legends.iter().map(|row| row.id).collect())
            })
            .unwrap_or_default()
    }

    pub fn local_legend_infos(scene_id: u32) -> Vec<LocalLegendMonsterInfo> {
        let Some(resources) = super::profile_resources::loaded() else {
            return Vec::new();
        };
        let Some(data) = &resources.local_legends else {
            return Vec::new();
        };
        data.legends
            .iter()
            .flat_map(|row| row.models().map(move |m| (row.id, m)))
            .filter_map(|(local_legend_id, monster_id)| {
                let loc = data.locations.get(&monster_id)?;
                let [axis_a, axis_b, axis_c] = loc.position;
                (loc.scene == scene_id).then_some(LocalLegendMonsterInfo {
                    monster_id,
                    local_legend_id,
                    is_alive: true,
                    scene_id,
                    pos: Some(super::SceneVector {
                        axis_a,
                        axis_b,
                        axis_c,
                    }),
                    ..Default::default()
                })
            })
            .collect()
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LocalLegendMonsterInfo {
        #[prost(uint32, tag = "2")]
        pub next_refresh_time: u32,
        #[prost(uint32, tag = "4")]
        pub scene_id: u32,
        #[prost(message, optional, tag = "5")]
        pub pos: Option<super::SceneVector>,
        #[prost(uint32, tag = "6")]
        pub local_legend_id: u32,
        #[prost(bool, tag = "7")]
        pub is_alive: bool,
        #[prost(uint32, tag = "13")]
        pub monster_id: u32,
        #[prost(uint32, tag = "14")]
        pub map_layer_id: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct LocalLegendInfoResponse {
        #[prost(int32, tag = "8")]
        pub retcode: i32,
        #[prost(uint32, repeated, tag = "9")]
        pub legend_id_list: Vec<u32>,
        #[prost(message, repeated, tag = "13")]
        pub monster_info_list: Vec<LocalLegendMonsterInfo>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryInfoNotify {
        #[prost(message, optional, tag = "11")]
        pub info: Option<Gallery>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryList {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "3")]
        pub galleries: Vec<Gallery>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryPreStart {
        #[prost(uint32, tag = "15")]
        pub id: u32,
        #[prost(uint32, tag = "8")]
        pub end_time: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryWillStartCountdown {
        #[prost(uint32, tag = "6")]
        pub id: u32,
        #[prost(bool, tag = "9")]
        pub cancel: bool,
        #[prost(uint32, tag = "2")]
        pub source: u32,
        #[prost(uint32, tag = "10")]
        pub end_time: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct GalleryStart {
        #[prost(uint32, tag = "15")]
        pub id: u32,
        #[prost(uint32, tag = "1")]
        pub start_time: u32,
        #[prost(uint32, tag = "4")]
        pub player_count: u32,
        #[prost(uint32, tag = "6")]
        pub owner: u32,
        #[prost(uint32, tag = "9")]
        pub end_time: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonPlayer {
        #[prost(uint32, tag = "1")]
        pub uid: u32,
        #[prost(message, repeated, tag = "2")]
        pub teams: Vec<DungeonTeam>,
        #[prost(int32, tag = "3")]
        pub status: i32,
        #[prost(uint32, tag = "4")]
        pub slots: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonTeam {
        #[prost(message, repeated, tag = "1")]
        pub avatars: Vec<DungeonAvatar>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonAvatar {
        #[prost(uint64, tag = "1")]
        pub guid: u64,
        #[prost(uint32, tag = "2")]
        pub avatar: u32,
        #[prost(message, optional, tag = "3")]
        pub info: Option<super::AvatarProbe>,
        #[prost(uint32, tag = "4")]
        pub level: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct DungeonTeamsNotify {
        #[prost(uint32, tag = "4")]
        pub round: u32,
        #[prost(fixed64, tag = "11")]
        pub instance: u64,
        #[prost(message, repeated, tag = "15")]
        pub players: Vec<DungeonPlayer>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Context {
        #[prost(uint64, tag = "1")]
        pub token: u64,
        #[prost(uint32, tag = "4")]
        pub unlocked_difficulty: u32,
        #[prost(uint32, tag = "8")]
        pub difficulty: u32,
        #[prost(uint32, tag = "5")]
        pub schedule: u32,
        #[prost(uint32, tag = "11")]
        pub owner: u32,
        #[prost(message, repeated, tag = "14")]
        pub stages: Vec<Stage>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CreateResponse {
        #[prost(message, optional, tag = "8")]
        pub context: Option<Context>,
        #[prost(int32, tag = "9")]
        pub retcode: i32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct ContextNotify {
        #[prost(message, optional, tag = "12")]
        pub context: Option<Context>,
    }
    pub fn context(
        state: &astralia_core::domain::TimedChallengeState,
        owner: u32,
        token: u32,
    ) -> Context {
        let mut available = stages();
        if let Some(stage) = available
            .iter_mut()
            .find(|stage| stage.difficulty == state.difficulty)
        {
            *stage = stage_for(state, owner);
        }
        Context {
            token: u64::from(token),
            owner,
            difficulty: state.difficulty,
            schedule: active_schedule(),
            unlocked_difficulty: 6,
            stages: available,
        }
    }
    fn stages() -> Vec<Stage> {
        let schedule = active_schedule();
        active_difficulties()
            .into_iter()
            .map(|difficulty| Stage {
                difficulty,
                schedule,
                rounds: (1..=3)
                    .map(|round| Round {
                        round,
                        ..Default::default()
                    })
                    .collect(),
            })
            .collect()
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct CreateRequest {
        #[prost(uint32, tag = "1")]
        pub difficulty: u32,
        #[prost(message, repeated, tag = "5")]
        pub teams: Vec<Team>,
        #[prost(bool, tag = "13")]
        pub use_reliquaries: bool,
        #[prost(uint32, repeated, tag = "14")]
        pub reliquaries: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct Team {
        #[prost(message, repeated, tag = "15")]
        pub avatars: Vec<Avatar>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct Avatar {
        #[prost(bool, tag = "2")]
        pub trial: bool,
        #[prost(uint32, tag = "7")]
        pub avatar: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SaveTeamsRequest {
        #[prost(bool, tag = "1")]
        pub use_reliquaries: bool,
        #[prost(message, repeated, tag = "3")]
        pub teams: Vec<Team>,
        #[prost(uint32, repeated, tag = "11")]
        pub reliquaries: Vec<u32>,
        #[prost(uint32, repeated, tag = "14")]
        pub trial_avatars: Vec<u32>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct SelectRoundRequest {
        #[prost(uint32, repeated, tag = "4")]
        pub reliquaries: Vec<u32>,
        #[prost(message, optional, tag = "10")]
        pub team: Option<Team>,
        #[prost(bool, tag = "13")]
        pub use_reliquaries: bool,
        #[prost(uint32, tag = "15")]
        pub round: u32,
    }
    pub fn decode_save_teams(body: &[u8]) -> Result<Command, ProtocolError> {
        if body.len() > 4096 {
            return Err(ProtocolError::Budget);
        }
        wire_budget::validate(body, 128)?;
        let request = SaveTeamsRequest::decode(body)?;
        if request.teams.len() != 3 || request.trial_avatars.iter().any(|v| !(1..=3).contains(v)) {
            return Err(ProtocolError::InvalidInput);
        }
        let command = decode_create(
            &CreateRequest {
                difficulty: 1,
                teams: request.teams,
                use_reliquaries: request.use_reliquaries,
                reliquaries: request.reliquaries,
            }
            .encode_to_vec(),
        )?;
        let Command::TimedChallenge { teams, .. } = command else {
            return Err(ProtocolError::InvalidInput);
        };
        Ok(Command::TimedChallenge {
            operation: TimedChallengeOperation::SaveTeams,
            difficulty: 0,
            round: request
                .trial_avatars
                .iter()
                .fold(0, |mask, v| mask | (1 << (v - 1))),
            teams,
        })
    }
    pub fn decode_select_round(body: &[u8]) -> Result<Command, ProtocolError> {
        if body.len() > 4096 {
            return Err(ProtocolError::Budget);
        }
        wire_budget::validate(body, 128)?;
        wire_budget::check_u32(body, &[15])?;
        let request = SelectRoundRequest::decode(body)?;
        if !(1..=3).contains(&request.round) {
            return Err(ProtocolError::InvalidInput);
        }
        let command = decode_create(
            &CreateRequest {
                difficulty: 1,
                teams: vec![request.team.unwrap_or_default()],
                use_reliquaries: request.use_reliquaries,
                reliquaries: request.reliquaries,
            }
            .encode_to_vec(),
        )?;
        let Command::TimedChallenge { teams: decoded, .. } = command else {
            return Err(ProtocolError::InvalidInput);
        };
        let mut teams = [[0; 4]; 3];
        teams[(request.round - 1) as usize] = decoded[0];
        Ok(Command::TimedChallenge {
            operation: TimedChallengeOperation::SelectRound,
            difficulty: 0,
            round: request.round,
            teams,
        })
    }
    pub fn decode_create(body: &[u8]) -> Result<Command, ProtocolError> {
        if body.len() > 4096 {
            return Err(ProtocolError::Budget);
        }
        wire_budget::validate(body, 128)?;
        wire_budget::check_u32(body, &[1])?;
        let request = CreateRequest::decode(body)?;
        if !(1..=6).contains(&request.difficulty)
            || request.teams.len() > 3
            || request.reliquaries.len() > active_reliquaries_len()
            || request
                .reliquaries
                .iter()
                .any(|&id| !active_reliquary_valid(id))
        {
            return Err(ProtocolError::InvalidInput);
        }
        let mut teams = [[0; 4]; 3];
        for (i, team) in request.teams.iter().enumerate() {
            if team.avatars.len() > 4 || team.avatars.iter().any(|a| a.trial) {
                return Err(ProtocolError::InvalidInput);
            }
            for (j, avatar) in team.avatars.iter().enumerate() {
                teams[i][j] = avatar.avatar;
            }
        }
        Ok(Command::TimedChallenge {
            operation: TimedChallengeOperation::Create,
            difficulty: request.difficulty,
            round: 1,
            teams,
        })
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Detail {
        #[prost(message, optional, tag = "2")]
        pub selected_stage_a: Option<Stage>,
        #[prost(message, optional, tag = "6")]
        pub selected_stage_b: Option<Stage>,
        #[prost(bool, tag = "8")]
        pub available: bool,
        #[prost(uint32, tag = "9")]
        pub selected_difficulty: u32,
        #[prost(uint32, tag = "13")]
        pub selected_level: u32,
        #[prost(message, optional, tag = "10")]
        pub context: Option<Context>,
        #[prost(message, repeated, tag = "4")]
        pub difficulties: Vec<Difficulty>,
        #[prost(message, repeated, tag = "12")]
        pub stages: Vec<Stage>,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct Difficulty {
        #[prost(uint32, tag = "15")]
        pub difficulty: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct Stage {
        #[prost(uint32, tag = "3")]
        pub difficulty: u32,
        #[prost(message, repeated, tag = "7")]
        pub rounds: Vec<Round>,
        #[prost(uint32, tag = "14")]
        pub schedule: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct Round {
        #[prost(message, repeated, tag = "2")]
        pub teams: Vec<RoundPlayer>,
        #[prost(bool, tag = "7")]
        pub completed: bool,
        #[prost(uint32, tag = "10")]
        pub best_time: u32,
        #[prost(uint64, repeated, tag = "12")]
        pub avatar_guids: Vec<u64>,
        #[prost(uint32, tag = "13")]
        pub round: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoundPlayer {
        #[prost(message, repeated, tag = "5")]
        pub avatars: Vec<RoundAvatar>,
        #[prost(uint32, tag = "7")]
        pub uid: u32,
    }
    #[derive(Clone, PartialEq, Message)]
    pub struct RoundAvatar {
        #[prost(uint32, tag = "1")]
        pub avatar: u32,
    }
    pub fn stage_for(state: &astralia_core::domain::TimedChallengeState, owner: u32) -> Stage {
        let records = state
            .difficulty
            .checked_sub(1)
            .map_or(0, |d| d as usize)
            .min(5);
        Stage {
            difficulty: state.difficulty,
            schedule: active_schedule(),
            rounds: state
                .teams
                .iter()
                .enumerate()
                .map(|(i, team)| Round {
                    round: i as u32 + 1,
                    completed: state.completed[records][i] && state.best_times[records][i] > 0,
                    best_time: state.best_times[records][i],
                    teams: vec![RoundPlayer {
                        uid: owner,
                        avatars: team
                            .iter()
                            .copied()
                            .filter(|id| *id != 0)
                            .map(|avatar| RoundAvatar { avatar })
                            .collect(),
                    }],
                    avatar_guids: Vec::new(),
                })
                .collect(),
        }
    }
    pub fn detail_for(
        state: &astralia_core::domain::TimedChallengeState,
        owner: u32,
        token: u32,
    ) -> Detail {
        let mut detail = detail();
        if !(1..=6).contains(&state.difficulty) {
            return detail;
        }
        let stage = stage_for(state, owner);
        detail
            .stages
            .retain(|entry| entry.difficulty != state.difficulty);
        detail.stages.push(stage.clone());
        if state.active {
            detail.context = Some(context(state, owner, token));
            detail.selected_stage_a = Some(stage.clone());
            detail.selected_stage_b = Some(stage);
            detail.selected_difficulty = state.difficulty;
            detail.selected_level = state.difficulty;
        }
        detail
    }
    pub fn detail() -> Detail {
        Detail {
            selected_stage_a: stages().pop(),
            selected_stage_b: stages().pop(),
            available: true,
            selected_difficulty: 6,
            selected_level: 6,
            context: Some(context(
                &astralia_core::domain::TimedChallengeState::default(),
                0,
                0,
            )),
            difficulties: active_difficulties()
                .into_iter()
                .map(|difficulty| Difficulty { difficulty })
                .collect(),
            stages: stages(),
        }
    }
}
