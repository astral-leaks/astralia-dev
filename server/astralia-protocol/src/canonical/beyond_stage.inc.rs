pub const PLAYER_IN_BEYOND: i32 = 1;
pub const PLAYER_IN_DUNGEON: i32 = 2;
pub const BEYOND_DUNGEON_SETTLE_NOTIFY: u16 = 2674;
pub const POST_BEYOND_WORLD_PREPARE_SHOW_DATA_NOTIFY: u16 = 29092;
pub const BEYOND_STAGE_QUIT_REQ: u16 = 28697;

#[derive(Clone, PartialEq, Message)]
pub struct BeyondDungeonInfo {
    #[prost(uint32, tag = "5")]
    pub beyond_config_id: u32,
    #[prost(uint32, tag = "10")]
    pub beyond_entry_id: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct BeyondDungeonSettleNotify {
    #[prost(message, optional, tag = "8")]
    pub beyond_dungeon_info: Option<BeyondDungeonInfo>,
    #[prost(message, repeated, tag = "14")]
    pub beyond_level_name_info_list: Vec<BeyondLevelNameInfo>,
    #[prost(message, repeated, tag = "13")]
    pub beyond_player_social_info_list: Vec<FullBeyondPlayerSocialInfo>,
    #[prost(bool, tag = "11")]
    pub is_trial: bool,
}

#[derive(Clone, PartialEq, Message)]
pub struct BeyondLevelNameInfo {
    #[prost(uint32, tag = "7")]
    pub uid: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct CostumeBeyondPlayerSocialEntry {
    #[prost(message, optional, tag = "1")]
    pub beyond_player_social_info: Option<FullBeyondPlayerSocialInfo>,
    #[prost(message, optional, tag = "2")]
    pub costume_info: Option<CostumeInfo>,
}

#[derive(Clone, PartialEq, Message)]
pub struct PostBeyondWorldPrepareShowDataNotify {
    #[prost(message, repeated, tag = "2")]
    pub costume_beyond_player_social_entry_list: Vec<CostumeBeyondPlayerSocialEntry>,
    #[prost(bool, tag = "12")]
    pub is_show: bool,
    #[prost(message, optional, tag = "11")]
    pub panoramic_single_world_prepare_info: Option<super::extended_features::PanoramicSingleWorldPrepareInfo>,
    #[prost(message, optional, tag = "14")]
    pub post_beyond_info: Option<super::PostBeyondInfo>,
    #[prost(enumeration = "PrepareAvatarType", tag = "13")]
    pub post_beyond_world_prepare_show_data_avatar_type: i32,
    #[prost(uint64, tag = "6")]
    pub prepare_show_guid: u64,
}
