pub mod catalog {
    use serde::Deserialize;
    use std::collections::BTreeMap;
    use thiserror::Error;

    pub const MAX_CATALOG_BYTES: usize = 16 * 1024 * 1024;

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct PacketEntry {
        pub name: String,
        pub cmd_id: u16,
        pub original_name: Option<String>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct CatalogFile {
        schema: String,
        client_build: String,
        packets: Vec<PacketEntry>,
    }

    #[derive(Debug, Error)]
    pub enum CatalogError {
        #[error("")]
        TooLarge,
        #[error("")]
        Json(#[from] serde_json::Error),
        #[error("")]
        UnsupportedSchema(String),
        #[error("")]
        Empty,
        #[error("")]
        InvalidEntry(String),
        #[error("")]
        DuplicateName(String),
    }

    #[derive(Debug)]
    pub struct PacketCatalog {
        client_build: String,
        entries: Vec<PacketEntry>,
        names: BTreeMap<String, usize>,
    }

    fn identifier(name: &str) -> bool {
        let mut bytes = name.bytes();
        bytes
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic() || first == b'_')
            && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    }

    impl PacketCatalog {
        pub fn from_json(bytes: &[u8]) -> Result<Self, CatalogError> {
            if bytes.len() > MAX_CATALOG_BYTES {
                return Err(CatalogError::TooLarge);
            }
            let CatalogFile {
                schema,
                client_build,
                mut packets,
            } = serde_json::from_slice(bytes)?;
            if !matches!(schema.as_str(), "astralia.packet-catalog/1") {
                return Err(CatalogError::UnsupportedSchema(schema));
            }
            if client_build.trim().is_empty() || packets.is_empty() {
                return Err(CatalogError::Empty);
            }
            packets.sort_unstable_by(|a, b| (a.cmd_id, &a.name).cmp(&(b.cmd_id, &b.name)));
            let mut names = BTreeMap::new();
            for (index, packet) in packets.iter().enumerate() {
                if packet.cmd_id == 0
                    || !identifier(&packet.name)
                    || packet
                        .original_name
                        .as_deref()
                        .is_some_and(|name| !identifier(name))
                {
                    return Err(CatalogError::InvalidEntry(packet.name.clone()));
                }
                if names.insert(packet.name.clone(), index).is_some() {
                    return Err(CatalogError::DuplicateName(packet.name.clone()));
                }
            }
            Ok(Self {
                client_build,
                entries: packets,
                names,
            })
        }

        pub fn client_build(&self) -> &str {
            &self.client_build
        }

        pub fn entries(&self) -> &[PacketEntry] {
            &self.entries
        }

        pub fn by_name(&self, name: &str) -> Option<&PacketEntry> {
            self.names.get(name).map(|&index| &self.entries[index])
        }

        pub fn entries_for_id(&self, cmd_id: u16) -> &[PacketEntry] {
            let start = self
                .entries
                .partition_point(|packet| packet.cmd_id < cmd_id);
            let end = self
                .entries
                .partition_point(|packet| packet.cmd_id <= cmd_id);
            &self.entries[start..end]
        }

        pub fn unique_by_id(&self, cmd_id: u16) -> Option<&PacketEntry> {
            match self.entries_for_id(cmd_id) {
                [packet] => Some(packet),
                _ => None,
            }
        }
    }
}

pub mod combat {
    use astralia_combat::core::Element;
    use astralia_combat::elemental::energy::EnergyKind;
    use astralia_core::domain::{
        CombatAttackClass as Class, CombatDirectReaction as Direct, CombatElement as E,
    };
    use serde::Deserialize;
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::sync::OnceLock;
    #[derive(Deserialize, PartialEq)]
    pub struct Wire {
        pub lunar_carry: u32,
        pub lunar_support: u32,
        pub stack_start: u32,
        pub barbara_normal: u32,
        pub barbara_inherent: Vec<u32>,
        pub linked_owner: u32,
        pub energy: Vec<(Element, u32, u32)>,
        pub drops: BTreeMap<u32, (EnergyKind, Option<Element>)>,
        pub resonances: Vec<(Option<Element>, u32, u32, String)>,
        pub handlers: BTreeMap<u32, i32>,
    }
    impl Wire {
        pub fn is_energy(&self, key: u32) -> bool {
            self.energy
                .iter()
                .any(|&(_, max, cur)| key == max || key == cur)
        }
        pub fn element(&self, pair: [u32; 2]) -> Option<Element> {
            self.energy
                .iter()
                .find_map(|&(element, max, cur)| (pair == [max, cur]).then_some(element))
        }
    }
    pub fn wire() -> &'static Wire {
        &active().unwrap().wire
    }

    #[derive(Clone, Copy, Deserialize, PartialEq)]
    pub enum ConfiguredAbilityDamage {
        Talent(Class, Option<u8>),
        Reaction(Direct),
        StellarSwirl,
    }
    #[derive(Deserialize, PartialEq)]
    pub struct Attacks {
        pub avatars: Vec<(u32, u32, Class, Class, Option<E>, Option<u8>)>,
        pub gadgets: Vec<(u32, u32, u32)>,
        pub animations: Vec<(u32, u32, Class, Option<E>)>,
        pub abilities: Vec<(u32, u32, ConfiguredAbilityDamage, Option<E>)>,
    }
    #[derive(Deserialize, PartialEq)]
    pub struct Rules {
        pub source_version: String,
        pub attacks: Attacks,
        pub wire: Wire,
        #[serde(skip)]
        dir: PathBuf,
    }
    static ACTIVE: OnceLock<Rules> = OnceLock::new();
    const LIMIT: u64 = 64 * 1024 * 1024;
    fn ordered<T>(rows: &[T], key: impl Fn(&T) -> (u32, u32)) -> bool {
        !rows.is_empty() && rows.windows(2).all(|w| key(&w[0]) < key(&w[1]))
    }
    fn load(dir: PathBuf, version: &str) -> Option<Rules> {
        let bytes =
            astralia_core::distribution::read_scoped(&dir.join("rules.json"), LIMIT).ok()?;
        let mut result: Rules = serde_json::from_slice(&bytes).ok()?;
        let energy = astralia_core::distribution::read_scoped(
            &dir.parent()?.join("special-energy.json"),
            LIMIT,
        )
        .ok()?;
        let settings = astralia_combat::profile::Rules::decode(version, &bytes, &energy)?;
        let a = &result.attacks;
        result.wire.energy.sort_by_key(|e| e.1);
        if result.wire.barbara_inherent.len() < 2
            || result.wire.energy.is_empty()
            || result.wire.resonances.is_empty()
            || result
                .wire
                .stack_start
                .checked_add(settings.values.party_capacity as u32)
                .is_none()
        {
            return None;
        }
        if version.is_empty()
            || version != result.source_version
            || !ordered(&a.avatars, |r| (r.0, r.1))
            || !ordered(&a.abilities, |r| (r.0, r.1))
            || !ordered(&a.gadgets, |r| (r.0, r.1))
            || !ordered(&a.animations, |r| (r.0, r.1))
        {
            return None;
        }
        if !settings.install() {
            return None;
        }
        result.dir = dir;
        Some(result)
    }
    pub fn install(resources: &Path, version: &str) -> bool {
        let Some(data) = load(resources.join("combat"), version) else {
            return false;
        };
        match ACTIVE.set(data) {
            Ok(()) => true,
            Err(data) => ACTIVE.get() == Some(&data),
        }
    }
    fn active() -> Option<&'static Rules> {
        if let Some(data) = ACTIVE.get() {
            return Some(data);
        }
        let root = astralia_combat::profile::discover_generated_profile_dir()?;
        let manifest: serde_json::Value = serde_json::from_slice(
            &astralia_core::distribution::read_scoped(&root.join("manifest.json"), LIMIT).ok()?,
        )
        .ok()?;
        let data = load(
            root.join("resources/combat"),
            manifest["client_build"].as_str()?,
        )?;
        Some(ACTIVE.get_or_init(|| data))
    }
    pub fn rules() -> Option<&'static Rules> {
        active()
    }
    pub fn read_combat_file(
        name: &str,
    ) -> Option<(astralia_core::distribution::ResourceBytes, &'static str)> {
        let rules = active()?;
        let bytes = astralia_core::distribution::read_scoped(&rules.dir.join(name), LIMIT).ok()?;
        (!bytes.is_empty()).then_some((bytes, &rules.source_version))
    }
}

pub mod core_types {
    use prost::Message;

    pub mod ability_string {
        #[derive(Clone, PartialEq, Eq, Hash, prost::Oneof)]
        pub enum Kind {
            #[prost(string, tag = "1")]
            Str(String),
            #[prost(uint32, tag = "2")]
            Hash(u32),
        }
    }

    #[derive(Clone, PartialEq, Eq, Hash, Message)]
    pub struct AbilityString {
        #[prost(oneof = "ability_string::Kind", tags = "1, 2")]
        pub kind: Option<ability_string::Kind>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AbilityScalar {
        #[prost(message, optional, tag = "1")]
        pub key: Option<AbilityString>,
        #[prost(float, tag = "3")]
        pub float_value: f32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct AppliedAbility {
        #[prost(message, optional, tag = "1")]
        pub name: Option<AbilityString>,
        #[prost(message, optional, tag = "2")]
        pub override_name: Option<AbilityString>,
        #[prost(uint32, tag = "4")]
        pub id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct SceneReliquary {
        #[prost(uint32, tag = "1")]
        pub item_id: u32,
        #[prost(uint64, tag = "2")]
        pub guid: u64,
        #[prost(uint32, tag = "3")]
        pub level: u32,
        #[prost(uint32, tag = "4")]
        pub promote: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct NativeProfilePicture {
        #[prost(uint32, tag = "1")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "2")]
        pub costume_id: u32,
        #[prost(uint32, tag = "3")]
        pub picture_id: u32,
        #[prost(uint32, tag = "4")]
        pub frame_id: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct OnlinePlayer {
        #[prost(uint32, tag = "1")]
        pub uid: u32,
        #[prost(string, tag = "2")]
        pub nickname: String,
        #[prost(uint32, tag = "3")]
        pub level: u32,
        #[prost(uint32, tag = "4")]
        pub avatar_id: u32,
        #[prost(uint32, tag = "5")]
        pub mp_setting: u32,
        #[prost(uint32, tag = "6")]
        pub player_count: u32,
        #[prost(uint32, tag = "7")]
        pub world_level: u32,
        #[prost(uint32, tag = "9")]
        pub name_card: u32,
        #[prost(string, tag = "11")]
        pub signature: String,
        #[prost(message, optional, tag = "12")]
        pub picture: Option<NativeProfilePicture>,
        #[prost(uint32, tag = "16")]
        pub platform: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct FloatEntry {
        #[prost(uint32, tag = "1")]
        pub key: u32,
        #[prost(float, tag = "2")]
        pub value: f32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct UIntEntry {
        #[prost(uint32, tag = "1")]
        pub key: u32,
        #[prost(uint32, tag = "2")]
        pub value: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ItemParam {
        #[prost(uint32, tag = "1")]
        pub item_id: u32,
        #[prost(uint32, tag = "2")]
        pub count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct PacketHead {
        #[prost(uint32, tag = "3")]
        pub client_sequence_id: u32,
        #[prost(uint64, tag = "6")]
        pub sent_ms: u64,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct RegionSimple {
        #[prost(string, tag = "1")]
        pub name: String,
        #[prost(string, tag = "2")]
        pub title: String,
        #[prost(string, tag = "3")]
        pub r#type: String,
        #[prost(string, tag = "4")]
        pub dispatch_url: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct RegionListRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(message, repeated, tag = "2")]
        pub regions: Vec<RegionSimple>,
        #[prost(bytes = "bytes", tag = "5")]
        pub client_secret_key: prost::bytes::Bytes,
        #[prost(bytes = "bytes", tag = "6")]
        pub config: prost::bytes::Bytes,
        #[prost(bool, tag = "7")]
        pub enable_login_pc: bool,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct RegionInfo {
        #[prost(string, tag = "1")]
        pub gateserver_ip: String,
        #[prost(uint32, tag = "2")]
        pub gateserver_port: u32,
        #[prost(string, tag = "8")]
        pub resource_url: String,
        #[prost(string, tag = "9")]
        pub data_url: String,
        #[prost(string, tag = "36")]
        pub game_biz: String,
        #[prost(string, tag = "42")]
        pub ugc_api_origin: String,
        #[prost(string, tag = "43")]
        pub ugc_static_api_origin: String,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct RegionRsp {
        #[prost(int32, tag = "1")]
        pub retcode: i32,
        #[prost(string, tag = "2")]
        pub msg: String,
        #[prost(message, optional, tag = "3")]
        pub region_info: Option<RegionInfo>,
        #[prost(bytes = "bytes", tag = "11")]
        pub client_secret_key: prost::bytes::Bytes,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Material {
        #[prost(uint32, tag = "1")]
        pub count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct ReliquaryItem {
        #[prost(uint32, tag = "1")]
        pub level: u32,
        #[prost(uint32, tag = "4")]
        pub main_prop: u32,
        #[prost(uint32, repeated, tag = "5")]
        pub append_props: Vec<u32>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct WeaponItem {
        #[prost(uint32, tag = "1")]
        pub level: u32,
        #[prost(uint32, tag = "3")]
        pub promote: u32,
        #[prost(message, repeated, tag = "4")]
        pub affixes: Vec<UIntEntry>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Equip {
        #[prost(message, optional, tag = "1")]
        pub reliquary: Option<ReliquaryItem>,
        #[prost(message, optional, tag = "2")]
        pub weapon: Option<WeaponItem>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct TpsWeaponItem {
        #[prost(uint32, repeated, tag = "2")]
        pub accessories: Vec<u32>,
        #[prost(message, repeated, tag = "3")]
        pub affixes: Vec<UIntEntry>,
    }

    #[derive(Clone, PartialEq, Message)]
    pub struct Item {
        #[prost(uint32, tag = "1")]
        pub item_id: u32,
        #[prost(uint64, tag = "2")]
        pub guid: u64,
        #[prost(message, optional, tag = "5")]
        pub material: Option<Material>,
        #[prost(message, optional, tag = "6")]
        pub equip: Option<Equip>,
        #[prost(message, optional, tag = "10")]
        pub tps_weapon: Option<TpsWeaponItem>,
    }
}

pub mod frame {
    use astralia_core::Limits;
    use bytes::{BufMut, Bytes, BytesMut};
    use thiserror::Error;
    pub const PREFIX: u16 = 0x4567;
    pub const SUFFIX: u16 = 0x89ab;
    pub const OVERHEAD: usize = 12;
    #[derive(Debug, Error, PartialEq, Eq)]
    pub enum FrameError {
        #[error("")]
        Marker,
        #[error("")]
        Truncated,
        #[error("")]
        Limit,
        #[error("")]
        Command,
    }
    #[derive(Debug)]
    pub struct Frame {
        pub cmd_id: u16,
        pub header: Bytes,
        pub body: Bytes,
    }
    fn lengths(data: &[u8], limits: Limits) -> Result<(usize, usize, usize), FrameError> {
        if data.len() < OVERHEAD {
            return Err(FrameError::Truncated);
        }
        if u16::from_be_bytes([data[0], data[1]]) != PREFIX {
            return Err(FrameError::Marker);
        }
        if data[2] == 0 && data[3] == 0 {
            return Err(FrameError::Command);
        }
        let h = usize::from(u16::from_be_bytes([data[4], data[5]]));
        let b = u32::from_be_bytes([data[6], data[7], data[8], data[9]]) as usize;
        let total = OVERHEAD
            .checked_add(h)
            .and_then(|n| n.checked_add(b))
            .ok_or(FrameError::Limit)?;
        if h > limits.max_header || total > limits.max_frame {
            return Err(FrameError::Limit);
        }
        if total > data.len() {
            return Err(FrameError::Truncated);
        }
        if u16::from_be_bytes([data[total - 2], data[total - 1]]) != SUFFIX {
            return Err(FrameError::Marker);
        }
        Ok((h, b, total))
    }
    pub struct Frames {
        remaining: Bytes,
        limits: Limits,
    }
    impl Frames {
        pub fn new(data: Bytes, limits: Limits) -> Result<Self, FrameError> {
            if data.is_empty() || data.len() > limits.max_frame {
                return Err(FrameError::Limit);
            }
            let mut rest = data.as_ref();
            let mut count = 0;
            while !rest.is_empty() {
                let (_, _, total) = lengths(rest, limits)?;
                rest = &rest[total..];
                count += 1;
                if count > 256 {
                    return Err(FrameError::Limit);
                }
            }
            Ok(Self {
                remaining: data,
                limits,
            })
        }
    }
    impl Iterator for Frames {
        type Item = Frame;
        fn next(&mut self) -> Option<Frame> {
            if self.remaining.is_empty() {
                return None;
            }
            let (h, b, total) = lengths(&self.remaining, self.limits).ok()?;
            let packet = self.remaining.split_to(total);
            Some(Frame {
                cmd_id: u16::from_be_bytes([packet[2], packet[3]]),
                header: packet.slice(10..10 + h),
                body: packet.slice(10 + h..10 + h + b),
            })
        }
    }
    pub fn encode_into(
        out: &mut BytesMut,
        cmd_id: u16,
        header: &[u8],
        body: &[u8],
        limits: Limits,
    ) -> Result<(), FrameError> {
        let h = u16::try_from(header.len()).map_err(|_| FrameError::Limit)?;
        let b = u32::try_from(body.len()).map_err(|_| FrameError::Limit)?;
        let total = OVERHEAD
            .checked_add(header.len())
            .and_then(|n| n.checked_add(body.len()))
            .ok_or(FrameError::Limit)?;
        if cmd_id == 0 {
            return Err(FrameError::Command);
        }
        if total > limits.max_frame || header.len() > limits.max_header {
            return Err(FrameError::Limit);
        }
        out.reserve(total);
        out.put_u16(PREFIX);
        out.put_u16(cmd_id);
        out.put_u16(h);
        out.put_u32(b);
        out.extend_from_slice(header);
        out.extend_from_slice(body);
        out.put_u16(SUFFIX);
        Ok(())
    }
    pub fn encode_messages<H: prost::Message, B: prost::Message>(
        out: &mut BytesMut,
        cmd_id: u16,
        header: &H,
        body: &B,
        limits: Limits,
    ) -> Result<(), FrameError> {
        let h = u16::try_from(header.encoded_len()).map_err(|_| FrameError::Limit)?;
        let b = u32::try_from(body.encoded_len()).map_err(|_| FrameError::Limit)?;
        let total = OVERHEAD
            .checked_add(h as usize)
            .and_then(|n| n.checked_add(b as usize))
            .ok_or(FrameError::Limit)?;
        if cmd_id == 0 {
            return Err(FrameError::Command);
        }
        if total > limits.max_frame || h as usize > limits.max_header {
            return Err(FrameError::Limit);
        }
        out.reserve(total);
        out.put_u16(PREFIX);
        out.put_u16(cmd_id);
        out.put_u16(h);
        out.put_u32(b);
        header.encode(&mut *out).map_err(|_| FrameError::Limit)?;
        body.encode(&mut *out).map_err(|_| FrameError::Limit)?;
        out.put_u16(SUFFIX);
        Ok(())
    }

    pub fn encode_cached_messages<H: prost::Message, B: prost::Message>(
        out: &mut BytesMut,
        cmd_id: u16,
        header: &H,
        cached: &[u8],
        tail: &B,
        limits: Limits,
    ) -> Result<(), FrameError> {
        let h = header.encoded_len();
        let b = cached
            .len()
            .checked_add(tail.encoded_len())
            .ok_or(FrameError::Limit)?;
        let total = OVERHEAD
            .checked_add(h)
            .and_then(|n| n.checked_add(b))
            .ok_or(FrameError::Limit)?;
        if cmd_id == 0 {
            return Err(FrameError::Command);
        }
        if total > limits.max_frame || h > limits.max_header {
            return Err(FrameError::Limit);
        }
        let h = u16::try_from(h).map_err(|_| FrameError::Limit)?;
        let b = u32::try_from(b).map_err(|_| FrameError::Limit)?;
        out.reserve(total);
        out.put_u16(PREFIX);
        out.put_u16(cmd_id);
        out.put_u16(h);
        out.put_u32(b);
        header.encode(&mut *out).map_err(|_| FrameError::Limit)?;
        out.extend_from_slice(cached);
        tail.encode(&mut *out).map_err(|_| FrameError::Limit)?;
        out.put_u16(SUFFIX);
        Ok(())
    }
}

pub mod ugc_search {

    use prost::{Message, encoding};
    use prost_types::{
        FileDescriptorSet,
        field_descriptor_proto::{Label, Type},
    };

    pub struct Level<'a> {
        pub id: u64,
        pub title: &'a str,
        pub description: &'a str,
        pub timestamp: u32,
        pub classic: bool,
    }

    pub struct SearchResponse {
        data: u32,
        levels: u32,
        id: u32,
        title: u32,
        description: u32,
        timestamp: u32,
        open: u32,
        level_entry: u32,
        index_data: u32,
        featured_levels: u32,
        featured_rows: u32,
        featured_level: u32,
        level_info_id: u32,
        level_info_title: u32,
        level_info_description: u32,
        level_info_mode: u32,
        search_mode: u32,
        tiny_mode: u32,
        classic_mode: i32,
        overdrive_mode: i32,
        collections_data: u32,
        redpoint_data: u32,
        detail_request_id: u32,
        language_request_ids: u32,
        detail_data: u32,
        detail_id: u32,
        detail_info: u32,
        detail_state: u32,
        detail_state_id: u32,
        detail_author: u32,
        detail_author_id: u32,
        detail_author_picture: u32,
        language_data: u32,
        language_rows: u32,
        language_id: u32,
        language_title: u32,
        tiny_request_id: u32,
        tiny_data: u32,
        tiny_level: u32,
        tiny_id: u32,
        tiny_title: u32,
        tiny_description: u32,
        tiny_open: u32,
        resources_request_id: u32,
        resources_data: u32,
    }

    struct WebContract<'a> {
        roles: std::collections::HashMap<String, prost_types::DescriptorProto>,
        actual: std::collections::HashMap<&'a str, &'a prost_types::DescriptorProto>,
    }
    impl<'a> WebContract<'a> {
        fn new(schema: &'a FileDescriptorSet) -> Result<Self, String> {
            let wire = FileDescriptorSet::decode(&include_bytes!("ugc_web_contract.desc")[..])
                .map_err(|_| String::new())?;
            Ok(Self {
                roles: wire
                    .file
                    .into_iter()
                    .flat_map(|f| f.message_type)
                    .map(|m| (m.name().to_owned(), m))
                    .collect(),
                actual: schema
                    .file
                    .iter()
                    .flat_map(|f| &f.message_type)
                    .map(|m| (m.name(), m))
                    .collect(),
            })
        }

        fn compatible(&self, role: &str, msg: &prost_types::DescriptorProto) -> bool {
            let Some(expected) = self.roles.get(role) else {
                return false;
            };
            expected.field.iter().all(|rule| {
                let Some(f) = msg.field.iter().find(|f| f.number == rule.number) else {
                    return false;
                };
                if (f.r#type, f.label) != (rule.r#type, rule.label) {
                    return false;
                }
                let nested = rule.type_name().rsplit('.').next().unwrap_or_default();
                !self.roles.contains_key(nested)
                    || self
                        .actual
                        .get(f.type_name().rsplit('.').next().unwrap_or_default())
                        .is_some_and(|child| self.compatible(nested, child))
            })
        }

        fn resolve(
            &self,
            role: &str,
            key: &str,
            kind: Type,
            label: Label,
            child: Option<&str>,
        ) -> Option<u32> {
            let rule = self
                .roles
                .get(role)?
                .field
                .iter()
                .find(|f| f.name() == key)?;
            if rule.r#type() != kind
                || rule.label() != label
                || child.is_some_and(|c| rule.type_name().rsplit('.').next() != Some(c))
            {
                return None;
            }
            self.actual
                .values()
                .any(|m| self.compatible(role, m))
                .then_some(rule.number?)
                .and_then(|tag| tag.try_into().ok())
        }
    }

    impl SearchResponse {
        pub fn resolve(bytes: &[u8]) -> Result<Self, String> {
            let schema = FileDescriptorSet::decode(bytes).map_err(|_| String::new())?;
            let web = WebContract::new(&schema)?;
            let field =
                |message: &str, name: &str, kind: Type, label: Label, child: Option<&str>| {
                    let mut matches = schema
                        .file
                        .iter()
                        .flat_map(|file| &file.message_type)
                        .filter(|descriptor| descriptor.name() == message)
                        .flat_map(|descriptor| &descriptor.field)
                        .filter(|field| field.name() == name);
                    let result = matches
                        .next()
                        .filter(|field| {
                            field.r#type() == kind
                                && field.label() == label
                                && child.is_none_or(|name| {
                                    field.type_name().rsplit('.').next() == Some(name)
                                })
                        })
                        .filter(|_| matches.next().is_none())
                        .map(|f| f.number());
                    let Some(number) = result.or_else(|| {
                        web.resolve(message, name, kind, label, child)
                            .map(|t| t as i32)
                    }) else {
                        return Err(String::new());
                    };
                    u32::try_from(number)
                        .ok()
                        .filter(|tag| (1..=0x1fff_ffff).contains(tag))
                        .ok_or_else(String::new)
                };
            let scalar = |name, kind| field("LevelHubInfo", name, kind, Label::Optional, None);
            let level_info_scalar = |name, kind| {
                field(
                    "ClassicOverdriveBeyondTagTextLongTypeInfo",
                    name,
                    kind,
                    Label::Optional,
                    None,
                )
            };
            let message = |parent, name, child| {
                field(parent, name, Type::Message, Label::Optional, Some(child))
            };
            let level_id = |parent| field(parent, "level_id", Type::Uint64, Label::Optional, None);
            let mode_field = |parent| {
                field(
                    parent,
                    "classic_overdrive_type",
                    Type::Enum,
                    Label::Optional,
                    Some("ClassicOverdriveType"),
                )
            };
            let mode_value = |name: &str| {
                let mut matches = schema
                    .file
                    .iter()
                    .flat_map(|file| &file.enum_type)
                    .filter(|descriptor| descriptor.name() == "ClassicOverdriveType")
                    .flat_map(|descriptor| &descriptor.value)
                    .filter(|value| value.name() == name);
                matches
                    .next()
                    .and_then(|value| value.number)
                    .filter(|number| *number > 0 && matches.next().is_none())
                    .ok_or_else(String::new)
            };
            Ok(Self {
                data: field(
                    "SearchRespInfo",
                    "data",
                    Type::Message,
                    Label::Optional,
                    Some("SearchRespLevelHubInfo"),
                )?,
                levels: field(
                    "SearchRespLevelHubInfo",
                    "level_hub_info_list",
                    Type::Message,
                    Label::Repeated,
                    Some("LevelHubInfo"),
                )?,
                id: scalar("level_id", Type::Uint64)?,
                title: scalar("level_name", Type::String)?,
                description: scalar("play_desc", Type::String)?,
                timestamp: scalar("timestamp", Type::Int64)?,
                open: scalar("is_open", Type::Bool)?,
                level_entry: field(
                    "LevelHubInfo",
                    "level_hub_entry",
                    Type::Message,
                    Label::Optional,
                    Some("LevelHubEntry"),
                )?,
                index_data: field(
                    "UGCRecommendCodeInfo",
                    "data",
                    Type::Message,
                    Label::Optional,
                    Some("LevelHubBatchInfo"),
                )?,
                featured_levels: field(
                    "LevelHubBatchInfo",
                    "hub_batch_ugc_monthly_entry",
                    Type::Message,
                    Label::Optional,
                    Some("HubBatchUGCMonthlyEntry"),
                )?,
                featured_rows: field(
                    "HubBatchUGCMonthlyEntry",
                    "ugc_monthly_info_list",
                    Type::Message,
                    Label::Repeated,
                    Some("UGCMonthlyInfo"),
                )?,
                featured_level: field(
                    "UGCMonthlyInfo",
                    "level_info",
                    Type::Message,
                    Label::Optional,
                    Some("ClassicOverdriveBeyondTagTextLongTypeInfo"),
                )?,
                level_info_id: level_info_scalar("level_id", Type::Uint64)?,
                level_info_title: level_info_scalar("level_name", Type::String)?,
                level_info_description: level_info_scalar("play_desc", Type::String)?,
                level_info_mode: mode_field("ClassicOverdriveBeyondTagTextLongTypeInfo")?,
                search_mode: mode_field("LevelHubInfo")?,
                tiny_mode: mode_field("ChatBeyondTagTextLongTypeInfo")?,
                classic_mode: mode_value("ClassicOverdriveType_Classic")?,
                overdrive_mode: mode_value("Overdrive")?,
                collections_data: field(
                    "BeyondLevelCodeInfo",
                    "data",
                    Type::Message,
                    Label::Optional,
                    Some("BeyondLevelMapInfo"),
                )?,
                redpoint_data: field(
                    "BeyondRecord",
                    "data",
                    Type::Message,
                    Label::Optional,
                    Some("BeyondGuidEntry"),
                )?,
                detail_request_id: level_id("LangDetail")?,
                tiny_request_id: level_id("LangChatInfo")?,
                tiny_data: message("BeyondInfo", "data", "BeyondLongEntry")?,
                tiny_level: message(
                    "BeyondLongEntry",
                    "chat_beyond_tag_text_long_type_info",
                    "ChatBeyondTagTextLongTypeInfo",
                )?,
                tiny_id: level_id("ChatBeyondTagTextLongTypeInfo")?,
                tiny_title: field(
                    "ChatBeyondTagTextLongTypeInfo",
                    "level_name",
                    Type::String,
                    Label::Optional,
                    None,
                )?,
                tiny_description: field(
                    "ChatBeyondTagTextLongTypeInfo",
                    "play_desc",
                    Type::String,
                    Label::Optional,
                    None,
                )?,
                tiny_open: field(
                    "ChatBeyondTagTextLongTypeInfo",
                    "is_open",
                    Type::Bool,
                    Label::Optional,
                    None,
                )?,
                resources_request_id: level_id("DlcInfo")?,
                resources_data: message("LevelPlatinumInfo", "data", "LoadingDlcInfo")?,
                language_request_ids: field(
                    "LangData",
                    "level_id",
                    Type::Uint64,
                    Label::Repeated,
                    None,
                )?,
                detail_data: message("UGCLevelShareInfo", "data", "UGCLevelIdInfo")?,
                detail_id: level_id("UGCLevelIdInfo")?,
                detail_info: message(
                    "UGCLevelIdInfo",
                    "classic_overdrive_beyond_tag_text_long_type_info",
                    "ClassicOverdriveBeyondTagTextLongTypeInfo",
                )?,
                detail_state: message("UGCLevelIdInfo", "level_info", "LevelInfo")?,
                detail_state_id: level_id("LevelInfo")?,
                detail_author: message(
                    "UGCLevelIdInfo",
                    "creator_profile_picture_id_info",
                    "CreatorProfilePictureIdInfo",
                )?,
                detail_author_id: field(
                    "CreatorProfilePictureIdInfo",
                    "creator_uid",
                    Type::Uint64,
                    Label::Optional,
                    None,
                )?,
                detail_author_picture: message(
                    "CreatorProfilePictureIdInfo",
                    "profile_picture_id_info",
                    "ProfilePictureIdInfo",
                )?,
                language_data: message("ChipCodeInfo", "data", "LoadingDlcEntry")?,
                language_rows: field(
                    "LoadingDlcEntry",
                    "ugc_level_beyond_loading_dlc_info_list",
                    Type::Message,
                    Label::Repeated,
                    Some("UGCLevelBeyondLoadingDlcInfo"),
                )?,
                language_id: level_id("UGCLevelBeyondLoadingDlcInfo")?,
                language_title: field(
                    "UGCLevelBeyondLoadingDlcInfo",
                    "level_name",
                    Type::String,
                    Label::Optional,
                    None,
                )?,
            })
        }

        pub fn encode<'a>(&self, levels: impl IntoIterator<Item = Level<'a>>) -> Vec<u8> {
            Self::wrap(self.data, self.encode_rows(self.levels, levels))
        }

        pub fn encode_index<'a>(&self, levels: impl IntoIterator<Item = Level<'a>>) -> Vec<u8> {
            let mut featured = Vec::new();
            for level in levels {
                let row = Self::wrap(self.featured_level, self.encode_level_info(&level));
                encoding::bytes::encode(self.featured_rows, &row, &mut featured);
            }
            Self::wrap(self.index_data, Self::wrap(self.featured_levels, featured))
        }

        pub fn detail_request(&self, body: &[u8]) -> Result<u64, prost::DecodeError> {
            Self::request_id(body, self.detail_request_id)
        }

        pub fn tiny_request(&self, body: &[u8]) -> Result<u64, prost::DecodeError> {
            Self::request_id(body, self.tiny_request_id)
        }

        pub fn resources_request(&self, body: &[u8]) -> Result<u64, prost::DecodeError> {
            Self::request_id(body, self.resources_request_id)
        }

        fn request_id(mut body: &[u8], id_tag: u32) -> Result<u64, prost::DecodeError> {
            let mut id = 0;
            while !body.is_empty() {
                let (tag, wire) = encoding::decode_key(&mut body)?;
                let ctx = encoding::DecodeContext::default();
                if tag == id_tag {
                    encoding::uint64::merge(wire, &mut id, &mut body, ctx)?;
                } else {
                    encoding::skip_field(wire, tag, &mut body, ctx)?;
                }
            }
            Ok(id)
        }

        pub fn language_request(&self, mut body: &[u8]) -> Result<Vec<u64>, prost::DecodeError> {
            let mut ids = Vec::new();
            while !body.is_empty() {
                let (tag, wire) = encoding::decode_key(&mut body)?;
                let ctx = encoding::DecodeContext::default();
                if tag == self.language_request_ids {
                    encoding::uint64::merge_repeated(wire, &mut ids, &mut body, ctx)?;
                } else {
                    encoding::skip_field(wire, tag, &mut body, ctx)?;
                }
            }
            Ok(ids)
        }

        pub fn encode_detail(&self, level: Level<'_>, owner: u32) -> Vec<u8> {
            let mut data = Vec::new();
            let mut state = Vec::new();
            let mut author = Vec::new();
            encoding::uint64::encode(self.detail_id, &level.id, &mut data);
            encoding::uint64::encode(self.detail_state_id, &level.id, &mut state);
            encoding::uint64::encode(self.detail_author_id, &u64::from(owner), &mut author);
            encoding::bytes::encode(self.detail_author_picture, &Vec::new(), &mut author);
            encoding::bytes::encode(self.detail_info, &self.encode_level_info(&level), &mut data);
            encoding::bytes::encode(self.detail_state, &state, &mut data);
            encoding::bytes::encode(self.detail_author, &author, &mut data);
            Self::wrap(self.detail_data, data)
        }

        pub fn encode_language<'a>(&self, levels: impl IntoIterator<Item = Level<'a>>) -> Vec<u8> {
            let mut rows = Vec::new();
            for level in levels {
                let mut row = Vec::new();
                encoding::uint64::encode(self.language_id, &level.id, &mut row);
                encoding::string::encode(self.language_title, &level.title.to_owned(), &mut row);
                encoding::bytes::encode(self.language_rows, &row, &mut rows);
            }
            Self::wrap(self.language_data, rows)
        }

        pub fn encode_tiny(&self, level: Level<'_>) -> Vec<u8> {
            let mut info = Vec::new();
            encoding::uint64::encode(self.tiny_id, &level.id, &mut info);
            encoding::string::encode(self.tiny_title, &level.title.to_owned(), &mut info);
            encoding::string::encode(
                self.tiny_description,
                &level.description.to_owned(),
                &mut info,
            );
            encoding::bool::encode(self.tiny_open, &true, &mut info);
            encoding::int32::encode(self.tiny_mode, &self.level_mode(&level), &mut info);
            Self::wrap(self.tiny_data, Self::wrap(self.tiny_level, info))
        }

        pub fn encode_no_loading_resources(&self) -> Vec<u8> {
            Self::wrap(self.resources_data, Vec::new())
        }

        fn encode_level_info(&self, level: &Level<'_>) -> Vec<u8> {
            let mut info = Vec::new();
            encoding::uint64::encode(self.level_info_id, &level.id, &mut info);
            encoding::string::encode(self.level_info_title, &level.title.to_owned(), &mut info);
            encoding::string::encode(
                self.level_info_description,
                &level.description.to_owned(),
                &mut info,
            );
            encoding::int32::encode(self.level_info_mode, &self.level_mode(level), &mut info);
            info
        }

        fn level_mode(&self, level: &Level<'_>) -> i32 {
            if level.classic {
                self.classic_mode
            } else {
                self.overdrive_mode
            }
        }

        pub fn encode_empty_collections(&self) -> Vec<u8> {
            Self::wrap(self.collections_data, Vec::new())
        }

        pub fn encode_no_pending_recommendation_alerts(&self) -> Vec<u8> {
            Self::wrap(self.redpoint_data, Vec::new())
        }

        fn wrap(field: u32, data: Vec<u8>) -> Vec<u8> {
            let mut response = Vec::new();
            encoding::bytes::encode(field, &data, &mut response);
            response
        }

        fn encode_rows<'a>(
            &self,
            rows_tag: u32,
            levels: impl IntoIterator<Item = Level<'a>>,
        ) -> Vec<u8> {
            let mut data = Vec::new();
            for level in levels {
                let mut row = Vec::new();
                encoding::uint64::encode(self.id, &level.id, &mut row);
                encoding::bytes::encode(self.title, &level.title.as_bytes().to_vec(), &mut row);
                encoding::bytes::encode(
                    self.description,
                    &level.description.as_bytes().to_vec(),
                    &mut row,
                );
                encoding::int64::encode(self.timestamp, &i64::from(level.timestamp), &mut row);
                encoding::bool::encode(self.open, &true, &mut row);
                encoding::int32::encode(self.search_mode, &self.level_mode(&level), &mut row);
                encoding::bytes::encode(self.level_entry, &Vec::new(), &mut row);
                encoding::bytes::encode(rows_tag, &row, &mut data);
            }
            data
        }
    }
}

pub mod values {

    pub const AVAILABILITY_WINDOW_BACK_SECONDS: u32 = 86400;
    pub const AVAILABILITY_WINDOW_FORWARD_SECONDS: u32 = 31536000;
    pub const AVATAR_ENTITY_TYPE: u32 = 1;
    pub const COMBAT_MOVE_ARGUMENT: i32 = 7;
    pub const COSTUME_CHANGE_CLIENT_REQUEST: u32 = 0;
    pub const ENTITY_TYPE_SHIFT: u32 = 27;
    pub const FIGHT_ATTACK: u32 = 2001;
    pub const FIGHT_BASE_ATTACK: u32 = 4;
    pub const FIGHT_BASE_DEFENSE: u32 = 7;
    pub const FIGHT_BASE_HP: u32 = 1;
    pub const FIGHT_CHARGE_EFFICIENCY: u32 = 23;
    pub const FIGHT_CRITICAL: u32 = 20;
    pub const FIGHT_CRITICAL_HURT: u32 = 22;
    pub const FIGHT_CURRENT_HP: u32 = 1010;
    pub const FIGHT_CUR_SPECIAL_ENERGY: u32 = 1007;
    pub const FIGHT_DEFENSE: u32 = 2002;
    pub const FIGHT_ELEMENT_MASTERY: u32 = 28;
    pub const FIGHT_PHYSICAL_ADD_HURT: u32 = 30;
    pub const FIGHT_FIRE_ADD_HURT: u32 = 40;
    pub const FIGHT_ELECTRIC_ADD_HURT: u32 = 41;
    pub const FIGHT_WATER_ADD_HURT: u32 = 42;
    pub const FIGHT_GRASS_ADD_HURT: u32 = 43;
    pub const FIGHT_WIND_ADD_HURT: u32 = 44;
    pub const FIGHT_ROCK_ADD_HURT: u32 = 45;
    pub const FIGHT_ICE_ADD_HURT: u32 = 46;
    pub const FIGHT_ELECTRIC_RESISTANCE: u32 = 51;
    pub const FIGHT_FIRE_RESISTANCE: u32 = 50;
    pub const FIGHT_GRASS_RESISTANCE: u32 = 53;
    pub const FIGHT_ICE_RESISTANCE: u32 = 56;
    pub const FIGHT_MAX_HP: u32 = 2000;
    pub const FIGHT_MAX_SPECIAL_ENERGY: u32 = 77;
    pub const FIGHT_MIN_SPECIAL_ENERGY: u32 = 78;
    pub const FIGHT_PHYSICAL_RESISTANCE: u32 = 29;
    pub const FIGHT_ROCK_RESISTANCE: u32 = 55;
    pub const FIGHT_SKILL_CD_MINUS_RATIO: u32 = 80;
    pub const FIGHT_WATER_RESISTANCE: u32 = 52;
    pub const FIGHT_WIND_RESISTANCE: u32 = 54;
    pub const FLYCLOAK_ID: u32 = 140001;
    pub const GADGET_ENTITY_TYPE: u32 = 4;
    pub const GADGET_STATE_STATUE_ACTIVE: u32 = 401;
    pub const INITIAL_ENERGY_CURRENT_PROPERTY: u32 = 1000;
    pub const INITIAL_ENERGY_MAX_PROPERTY: u32 = 70;
    pub const LEVEL_ENTITY_TYPE: u32 = 8;
    pub const MAP_CITY_INITIAL_LEVEL: u32 = 10;
    pub const MONSTER_ENTITY_TYPE: u32 = 2;
    pub const MONSTER_EQUIPMENT_INSTANCE_BASE: u32 = 67108864;
    pub const NAME_CARD_ID: u32 = 210001;
    pub const PASS_CYCLE_INDEX: u32 = 1;
    pub const PASS_FREE_UNLOCK: u32 = 1;
    pub const PASS_INITIAL_LEVEL: u32 = 50;
    pub const PASS_INITIAL_PLAN: u32 = 1;
    pub const PROP_AVATAR_EXP: u32 = 1001;
    pub const PROP_AVATAR_LEVEL: u32 = 4001;
    pub const PROP_AVATAR_PROMOTE: u32 = 1002;
    pub const PROP_CURRENT_STAMINA: u32 = 10011;
    pub const PROP_CUR_SPRING_VOLUME: u32 = 10022;
    pub const PROP_FLYABLE: u32 = 10007;
    pub const PROP_IS_SPRING_AUTO_USE: u32 = 10005;
    pub const PROP_MAX_SPRING_VOLUME: u32 = 10021;
    pub const PROP_MAX_STAMINA: u32 = 10010;
    pub const PROP_MP_AVAILABLE: u32 = 10018;
    pub const PROP_PLAYER_LEVEL: u32 = 10015;
    pub const PROP_SPRING_AUTO_USE_PERCENT: u32 = 10006;
    pub const PROP_TRANSFERABLE: u32 = 10009;
    pub const PROP_WORLD_LEVEL: u32 = 10019;
    pub const RET_FEATURE_UNKNOWN: i32 = 1;
    pub const SANDBOX_PLAYER_LEVEL: u32 = 60;
    pub const SANDBOX_WORLD_LEVEL: u32 = 9;
    pub const TEAM_ENTITY_TYPE: u32 = 5;
    pub const VISION_REPLACE: i32 = 3;
    pub const WEAPON_ENTITY_TYPE: u32 = 6;
    pub const WEAPON_SKIN_PERMANENT_EXPIRATION: u32 = 0;
    pub const WORLD_PROP_LEVEL: u32 = 1;
    pub const WORLD_PROP_MULTIPLAYER: u32 = 2;
}

pub mod wire_budget {
    use crate::ProtocolError;
    pub fn validate(mut data: &[u8], max_fields: usize) -> Result<(), ProtocolError> {
        let mut fields = 0;
        while !data.is_empty() {
            fields += 1;
            if fields > max_fields {
                return Err(ProtocolError::Budget);
            }
            let tag = varint(&mut data)?;
            if tag >> 3 == 0 || tag >> 3 > 0x1fff_ffff {
                return Err(ProtocolError::InvalidInput);
            }
            let size = match tag & 7 {
                0 => {
                    varint(&mut data)?;
                    continue;
                }
                1 => 8,
                2 => usize::try_from(varint(&mut data)?).map_err(|_| ProtocolError::Budget)?,
                5 => 4,
                _ => return Err(ProtocolError::InvalidInput),
            };
            if size > data.len() {
                return Err(ProtocolError::InvalidInput);
            }
            data = &data[size..];
        }
        Ok(())
    }
    pub(crate) fn varint(data: &mut &[u8]) -> Result<u64, ProtocolError> {
        let mut value = 0u64;
        for shift in (0..70).step_by(7) {
            let Some((&b, rest)) = data.split_first() else {
                return Err(ProtocolError::InvalidInput);
            };
            *data = rest;
            if shift == 63 && b > 1 {
                return Err(ProtocolError::InvalidInput);
            }
            value |= u64::from(b & 127) << shift;
            if b < 128 {
                return Ok(value);
            }
        }
        Err(ProtocolError::InvalidInput)
    }
    pub fn check_u32(mut data: &[u8], selected: &[u32]) -> Result<(), ProtocolError> {
        validate(data, 32)?;
        while !data.is_empty() {
            let tag = varint(&mut data)?;
            let field = (tag >> 3) as u32;
            if tag & 7 == 0 {
                let value = varint(&mut data)?;
                if selected.contains(&field) && value > u64::from(u32::MAX) {
                    return Err(ProtocolError::InvalidInput);
                }
                continue;
            }
            if selected.contains(&field) {
                return Err(ProtocolError::InvalidInput);
            }
            let size = match tag & 7 {
                1 => 8,
                2 => usize::try_from(varint(&mut data)?).map_err(|_| ProtocolError::Budget)?,
                5 => 4,
                _ => return Err(ProtocolError::InvalidInput),
            };
            data = data.get(size..).ok_or(ProtocolError::InvalidInput)?;
        }
        Ok(())
    }
    pub fn scalar_fields(mut data: &[u8]) -> Result<[(u32, u64); 8], ProtocolError> {
        let mut fields = [(0, 0); 8];
        let mut count = 0;
        while !data.is_empty() {
            if count == fields.len() {
                return Err(ProtocolError::Budget);
            }
            let tag = varint(&mut data)?;
            if tag & 7 != 0 || tag >> 3 == 0 || tag >> 3 > 0x1fff_ffff {
                return Err(ProtocolError::InvalidInput);
            }
            fields[count] = ((tag >> 3) as u32, varint(&mut data)?);
            count += 1;
        }
        Ok(fields)
    }

    pub fn bootstrap_fields(mut data: &[u8]) -> Result<Vec<(u32, u8, u64)>, ProtocolError> {
        validate(data, 32)?;
        let mut fields = Vec::new();
        while !data.is_empty() {
            let tag = varint(&mut data)?;
            let kind = (tag & 7) as u8;
            let size_or_value = match kind {
                0 | 2 => varint(&mut data)?,
                1 => 8,
                5 => 4,
                _ => return Err(ProtocolError::InvalidInput),
            };
            if kind != 0 {
                let size = usize::try_from(size_or_value).map_err(|_| ProtocolError::Budget)?;
                data = data.get(size..).ok_or(ProtocolError::InvalidInput)?;
            }
            fields.push(((tag >> 3) as u32, kind, size_or_value));
        }
        Ok(fields)
    }
}

pub mod wire_profile {

    use crate::{
        ProtocolError,
        frame::{Frame, Frames, encode_into},
        wire_budget,
    };
    use astralia_core::Limits;
    use bytes::{Bytes, BytesMut};
    use serde::Deserialize;
    use std::collections::{BTreeMap, BTreeSet};
    use thiserror::Error;

    pub const MAX_WIRE_PROFILE_BYTES: usize = 32 * 1024 * 1024;
    const MAX_TRANSCODE_DEPTH: usize = 32;
    const MAX_TRANSCODE_FIELDS: usize = 65_536;
    const MAX_UNION_DEPTH: usize = 4;
    const MAX_UNION_FRAMES: usize = 256;

    #[derive(Debug, Error)]
    pub enum WireProfileError {
        #[error("")]
        TooLarge,
        #[error("")]
        Json(#[from] serde_json::Error),
        #[error("")]
        UnsupportedSchema(String),
        #[error("")]
        EmptyBuild,
        #[error("")]
        InvalidCmdId(u16),
        #[error("")]
        InvalidTag(u32, String),
        #[error("")]
        UnknownMessage(String),
        #[error("")]
        UnknownEnum(String),
        #[error("")]
        DuplicateCanonicalCmd(u16),
        #[error("")]
        DuplicateTargetCmd(u16),
        #[error("")]
        InvalidScalarBitWidth(u8, String),
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RawWireProfile {
        schema: String,
        client_build: String,
        canonical_build: String,
        #[serde(default)]
        resources_enabled: bool,
        #[serde(default)]
        is_identity: bool,
        token_req_cmd_id: u16,
        #[serde(default = "default_packet_head_name")]
        packet_head_message: String,
        #[serde(default)]
        union_cmd: Option<RawUnionCmd>,
        packets: Vec<RawPacketMapping>,
        messages: BTreeMap<String, RawMessageRule>,
        #[serde(default)]
        enums: BTreeMap<String, RawEnumRule>,
    }

    fn default_packet_head_name() -> String {
        "PacketHead".to_string()
    }

    #[derive(Clone, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RawUnionCmd {
        canonical_cmd_id: u16,
        target_cmd_id: u16,
        canonical_entries_tag: u32,
        target_entries_tag: u32,
        canonical_entry_cmd_tag: u32,
        target_entry_cmd_tag: u32,
        canonical_entry_body_tag: u32,
        target_entry_body_tag: u32,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RawPacketMapping {
        canonical_cmd_id: u16,
        target_cmd_id: u16,
        canonical_name: String,
        target_name: String,
        #[serde(default)]
        direction: String,
        #[serde(default)]
        message: Option<String>,
        #[serde(default)]
        status: String,
        #[serde(default)]
        canonical_retcode_tag: Option<u32>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RawMessageRule {
        #[serde(default)]
        target_name: String,
        #[serde(default)]
        fields: Vec<RawFieldRule>,
        #[serde(default)]
        embedded_dispatches: Vec<RawEmbeddedDispatch>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RawFieldRule {
        canonical_tag: u32,
        target_tag: u32,
        wire_type: u8,
        kind: RawFieldKind,
        #[serde(default)]
        ref_name: Option<String>,
        #[serde(default)]
        canonical_transform: Option<RawScalarTransform>,
        #[serde(default)]
        target_transform: Option<RawScalarTransform>,
    }

    #[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
    #[serde(rename_all = "snake_case")]
    enum ScalarTransformOp {
        XorThenAdd,
        XorThenSub,
        AddThenXor,
        SubThenXor,
        XorOnly,
        AddOnly,
    }

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum HexOrU64 {
        Num(u64),
        Str(String),
    }

    fn deserialize_hex_or_u64<'de, D>(deserializer: D) -> Result<u64, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        match HexOrU64::deserialize(deserializer)? {
            HexOrU64::Num(v) => Ok(v),
            HexOrU64::Str(s) => {
                let trimmed = s.trim();
                if let Some(hex) = trimmed
                    .strip_prefix("0x")
                    .or_else(|| trimmed.strip_prefix("0X"))
                {
                    u64::from_str_radix(hex, 16).map_err(serde::de::Error::custom)
                } else {
                    trimmed.parse::<u64>().map_err(serde::de::Error::custom)
                }
            }
        }
    }

    fn default_bit_width() -> u8 {
        32
    }

    #[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
    #[serde(deny_unknown_fields)]
    struct RawScalarTransform {
        op: ScalarTransformOp,
        #[serde(default, deserialize_with = "deserialize_hex_or_u64")]
        xor_imm: u64,
        #[serde(default, deserialize_with = "deserialize_hex_or_u64")]
        add_imm: u64,
        #[serde(default = "default_bit_width")]
        bit_width: u8,
        #[serde(default)]
        signed: bool,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct ScalarTransform {
        op: ScalarTransformOp,
        xor_imm: u64,
        add_imm: u64,
        bit_width: u8,
        signed: bool,
    }

    impl ScalarTransform {
        fn from_raw(raw: RawScalarTransform, msg_name: &str) -> Result<Self, WireProfileError> {
            if raw.bit_width != 32 && raw.bit_width != 64 {
                return Err(WireProfileError::InvalidScalarBitWidth(
                    raw.bit_width,
                    msg_name.to_string(),
                ));
            }
            let mask = if raw.bit_width == 32 {
                u64::from(u32::MAX)
            } else {
                u64::MAX
            };
            Ok(Self {
                op: raw.op,
                xor_imm: raw.xor_imm & mask,
                add_imm: raw.add_imm & mask,
                bit_width: raw.bit_width,
                signed: raw.signed,
            })
        }

        fn is_noop(&self) -> bool {
            match self.op {
                ScalarTransformOp::XorOnly => self.xor_imm == 0,
                ScalarTransformOp::AddOnly => self.add_imm == 0,
                _ => self.xor_imm == 0 && self.add_imm == 0,
            }
        }

        fn decode_to_plain(&self, wire: u64) -> u64 {
            if self.bit_width == 32 {
                let w = wire as u32;
                let x = self.xor_imm as u32;
                let a = self.add_imm as u32;
                let plain = match self.op {
                    ScalarTransformOp::XorThenAdd => (w ^ x).wrapping_add(a),
                    ScalarTransformOp::XorThenSub => (w ^ x).wrapping_sub(a),
                    ScalarTransformOp::AddThenXor => w.wrapping_add(a) ^ x,
                    ScalarTransformOp::SubThenXor => w.wrapping_sub(a) ^ x,
                    ScalarTransformOp::XorOnly => w ^ x,
                    ScalarTransformOp::AddOnly => w.wrapping_add(a),
                };
                if self.signed {
                    (plain as i32) as i64 as u64
                } else {
                    u64::from(plain)
                }
            } else {
                let x = self.xor_imm;
                let a = self.add_imm;
                match self.op {
                    ScalarTransformOp::XorThenAdd => (wire ^ x).wrapping_add(a),
                    ScalarTransformOp::XorThenSub => (wire ^ x).wrapping_sub(a),
                    ScalarTransformOp::AddThenXor => wire.wrapping_add(a) ^ x,
                    ScalarTransformOp::SubThenXor => wire.wrapping_sub(a) ^ x,
                    ScalarTransformOp::XorOnly => wire ^ x,
                    ScalarTransformOp::AddOnly => wire.wrapping_add(a),
                }
            }
        }

        fn encode_from_plain(&self, plain: u64) -> u64 {
            if self.bit_width == 32 {
                let p = plain as u32;
                let x = self.xor_imm as u32;
                let a = self.add_imm as u32;
                let wire = match self.op {
                    ScalarTransformOp::XorThenAdd => p.wrapping_sub(a) ^ x,
                    ScalarTransformOp::XorThenSub => p.wrapping_add(a) ^ x,
                    ScalarTransformOp::AddThenXor => (p ^ x).wrapping_sub(a),
                    ScalarTransformOp::SubThenXor => (p ^ x).wrapping_add(a),
                    ScalarTransformOp::XorOnly => p ^ x,
                    ScalarTransformOp::AddOnly => p.wrapping_sub(a),
                };
                if self.signed {
                    (wire as i32) as i64 as u64
                } else {
                    u64::from(wire)
                }
            } else {
                let x = self.xor_imm;
                let a = self.add_imm;
                match self.op {
                    ScalarTransformOp::XorThenAdd => plain.wrapping_sub(a) ^ x,
                    ScalarTransformOp::XorThenSub => plain.wrapping_add(a) ^ x,
                    ScalarTransformOp::AddThenXor => (plain ^ x).wrapping_sub(a),
                    ScalarTransformOp::SubThenXor => (plain ^ x).wrapping_add(a),
                    ScalarTransformOp::XorOnly => plain ^ x,
                    ScalarTransformOp::AddOnly => plain.wrapping_sub(a),
                }
            }
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct CompiledTransformPair {
        canonical: Option<ScalarTransform>,
        target: Option<ScalarTransform>,
    }

    impl CompiledTransformPair {
        fn is_identity(&self) -> bool {
            let c = self.canonical.filter(|t| !t.is_noop());
            let t = self.target.filter(|t| !t.is_noop());
            c == t
        }

        fn apply(&self, raw: u64, direction: Direction) -> u64 {
            if self.is_identity() {
                return raw;
            }
            let (from, to) = match direction {
                Direction::CanonicalToTarget => (self.canonical, self.target),
                Direction::TargetToCanonical => (self.target, self.canonical),
            };
            let plain = match from {
                Some(tx) if !tx.is_noop() => tx.decode_to_plain(raw),
                _ => raw,
            };
            match to {
                Some(tx) if !tx.is_noop() => tx.encode_from_plain(plain),
                _ => plain,
            }
        }
    }

    #[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
    #[serde(rename_all = "snake_case")]
    enum RawFieldKind {
        Scalar,
        Bytes,
        Message,
        Enum,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RawEmbeddedDispatch {
        canonical_data_tag: u32,
        target_data_tag: u32,
        #[serde(default)]
        canonical_disc_tag: Option<u32>,
        #[serde(default)]
        target_disc_tag: Option<u32>,
        #[serde(default)]
        fixed_message: Option<String>,
        #[serde(default)]
        cases: Vec<RawEmbeddedCase>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RawEmbeddedCase {
        canonical_value: i32,
        target_value: i32,
        message: String,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RawEnumRule {
        #[serde(default)]
        canonical_to_target: BTreeMap<i32, i32>,
    }

    #[derive(Debug, Clone)]
    pub struct PacketRouteInfo {
        pub canonical_cmd_id: u16,
        pub target_cmd_id: u16,
        pub canonical_name: String,
        pub target_name: String,
        pub direction: String,
        pub status: String,
        pub message_index: Option<usize>,
        canonical_retcode_tag: Option<u32>,
    }

    #[derive(Debug, Clone)]
    struct UnionConfig {
        canonical_cmd_id: u16,
        target_cmd_id: u16,
        canonical_entries_tag: u32,
        target_entries_tag: u32,
        canonical_entry_cmd_tag: u32,
        target_entry_cmd_tag: u32,
        canonical_entry_body_tag: u32,
        target_entry_body_tag: u32,
    }

    #[derive(Debug, Clone, Copy)]
    enum CompiledFieldKind {
        Scalar,
        Bytes,
        Message(usize),
        Enum(usize),
    }

    #[derive(Debug, Clone)]
    struct CompiledField {
        canonical_tag: u32,
        target_tag: u32,
        kind: CompiledFieldKind,
        scalar_transform: Option<CompiledTransformPair>,
    }

    #[derive(Debug, Clone)]
    struct CompiledEmbeddedDispatch {
        canonical_data_tag: u32,
        target_data_tag: u32,
        canonical_disc_tag: Option<u32>,
        target_disc_tag: Option<u32>,
        fixed_message: Option<usize>,
        canonical_cases: BTreeMap<i32, usize>,
        target_cases: BTreeMap<i32, usize>,
    }

    #[derive(Debug, Clone)]
    struct CompiledMessage {
        by_canonical: BTreeMap<u32, usize>,
        by_target: BTreeMap<u32, usize>,
        canonical_tags: BTreeSet<u32>,
        target_tags: BTreeSet<u32>,
        fields: Vec<CompiledField>,
        dispatches: Vec<CompiledEmbeddedDispatch>,
        is_identity: bool,
    }

    #[derive(Debug, Clone)]
    struct CompiledEnum {
        canonical_to_target: BTreeMap<i32, i32>,
        target_to_canonical: BTreeMap<i32, i32>,
        is_identity: bool,
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Direction {
        TargetToCanonical,
        CanonicalToTarget,
    }

    #[derive(Debug)]
    pub struct WireProfile {
        client_build: String,
        canonical_build: String,
        resources_enabled: bool,
        is_identity: bool,
        force_transcode: bool,
        token_req_cmd_id: u16,
        packet_head_index: Option<usize>,
        union_cmd: Option<UnionConfig>,
        routes: Vec<PacketRouteInfo>,
        canonical_to_route: BTreeMap<u16, usize>,
        target_to_route: BTreeMap<u16, usize>,
        message_indices: BTreeMap<String, usize>,
        messages: Vec<CompiledMessage>,
        enums: Vec<CompiledEnum>,
    }

    fn valid_tag(tag: u32) -> bool {
        tag > 0 && tag <= 0x1fff_ffff
    }

    impl WireProfile {
        pub fn from_json(bytes: &[u8]) -> Result<Self, WireProfileError> {
            if bytes.len() > MAX_WIRE_PROFILE_BYTES {
                return Err(WireProfileError::TooLarge);
            }
            let raw: RawWireProfile = serde_json::from_slice(bytes)?;
            if raw.schema != "astralia.wire-profile/2" {
                return Err(WireProfileError::UnsupportedSchema(raw.schema));
            }
            if raw.client_build.trim().is_empty() || raw.canonical_build.trim().is_empty() {
                return Err(WireProfileError::EmptyBuild);
            }
            if raw.token_req_cmd_id == 0 {
                return Err(WireProfileError::InvalidCmdId(0));
            }

            let mut enum_indices = BTreeMap::new();
            let mut enums = Vec::with_capacity(raw.enums.len());
            for (name, rule) in raw.enums {
                let mut target_to_canonical = BTreeMap::new();
                let mut is_identity = true;
                for (&c, &t) in &rule.canonical_to_target {
                    if c != t {
                        is_identity = false;
                    }
                    target_to_canonical.entry(t).or_insert(c);
                }
                enum_indices.insert(name, enums.len());
                enums.push(CompiledEnum {
                    canonical_to_target: rule.canonical_to_target,
                    target_to_canonical,
                    is_identity,
                });
            }

            let mut message_indices = BTreeMap::new();
            for (index, name) in raw.messages.keys().enumerate() {
                message_indices.insert(name.clone(), index);
            }

            let mut messages = Vec::with_capacity(raw.messages.len());
            for (msg_name, rule) in &raw.messages {
                let _ = &rule.target_name;
                let mut by_canonical = BTreeMap::new();
                let mut by_target = BTreeMap::new();
                let mut canonical_tags = BTreeSet::new();
                let mut target_tags = BTreeSet::new();
                let mut fields = Vec::with_capacity(rule.fields.len());

                for f in &rule.fields {
                    if !valid_tag(f.canonical_tag) {
                        return Err(WireProfileError::InvalidTag(
                            f.canonical_tag,
                            msg_name.clone(),
                        ));
                    }
                    if !valid_tag(f.target_tag) {
                        return Err(WireProfileError::InvalidTag(f.target_tag, msg_name.clone()));
                    }
                    let _ = f.wire_type;
                    let kind = match f.kind {
                        RawFieldKind::Scalar => CompiledFieldKind::Scalar,
                        RawFieldKind::Bytes => CompiledFieldKind::Bytes,
                        RawFieldKind::Message => {
                            let ref_name = f
                                .ref_name
                                .as_deref()
                                .ok_or_else(|| WireProfileError::UnknownMessage(String::new()))?;
                            let &idx = message_indices
                                .get(ref_name)
                                .ok_or_else(|| WireProfileError::UnknownMessage(ref_name.into()))?;
                            CompiledFieldKind::Message(idx)
                        }
                        RawFieldKind::Enum => {
                            let ref_name = f
                                .ref_name
                                .as_deref()
                                .ok_or_else(|| WireProfileError::UnknownEnum(String::new()))?;
                            let &idx = enum_indices
                                .get(ref_name)
                                .ok_or_else(|| WireProfileError::UnknownEnum(ref_name.into()))?;
                            CompiledFieldKind::Enum(idx)
                        }
                    };
                    let scalar_transform = match (&f.canonical_transform, &f.target_transform) {
                        (None, None) => None,
                        (c_opt, t_opt) => {
                            let canonical = match c_opt {
                                Some(raw_tx) => {
                                    Some(ScalarTransform::from_raw(raw_tx.clone(), msg_name)?)
                                }
                                None => None,
                            };
                            let target = match t_opt {
                                Some(raw_tx) => {
                                    Some(ScalarTransform::from_raw(raw_tx.clone(), msg_name)?)
                                }
                                None => None,
                            };
                            let pair = CompiledTransformPair { canonical, target };
                            if pair.is_identity() { None } else { Some(pair) }
                        }
                    };
                    let idx = fields.len();
                    by_canonical.insert(f.canonical_tag, idx);
                    by_target.insert(f.target_tag, idx);
                    canonical_tags.insert(f.canonical_tag);
                    target_tags.insert(f.target_tag);
                    fields.push(CompiledField {
                        canonical_tag: f.canonical_tag,
                        target_tag: f.target_tag,
                        kind,
                        scalar_transform,
                    });
                }

                let mut dispatches = Vec::with_capacity(rule.embedded_dispatches.len());
                for d in &rule.embedded_dispatches {
                    if !valid_tag(d.canonical_data_tag) {
                        return Err(WireProfileError::InvalidTag(
                            d.canonical_data_tag,
                            msg_name.clone(),
                        ));
                    }
                    if !valid_tag(d.target_data_tag) {
                        return Err(WireProfileError::InvalidTag(
                            d.target_data_tag,
                            msg_name.clone(),
                        ));
                    }
                    let fixed_message = match d.fixed_message.as_deref() {
                        Some(name) => Some(
                            *message_indices
                                .get(name)
                                .ok_or_else(|| WireProfileError::UnknownMessage(name.into()))?,
                        ),
                        None => None,
                    };
                    let mut canonical_cases = BTreeMap::new();
                    let mut target_cases = BTreeMap::new();
                    for c in &d.cases {
                        let &idx = message_indices
                            .get(&c.message)
                            .ok_or_else(|| WireProfileError::UnknownMessage(c.message.clone()))?;
                        canonical_cases.insert(c.canonical_value, idx);
                        target_cases.insert(c.target_value, idx);
                    }
                    dispatches.push(CompiledEmbeddedDispatch {
                        canonical_data_tag: d.canonical_data_tag,
                        target_data_tag: d.target_data_tag,
                        canonical_disc_tag: d.canonical_disc_tag,
                        target_disc_tag: d.target_disc_tag,
                        fixed_message,
                        canonical_cases,
                        target_cases,
                    });
                }

                messages.push(CompiledMessage {
                    by_canonical,
                    by_target,
                    canonical_tags,
                    target_tags,
                    fields,
                    dispatches,
                    is_identity: false,
                });
            }

            let mut msg_identity = vec![true; messages.len()];
            for (i, msg) in messages.iter().enumerate() {
                for f in &msg.fields {
                    if f.canonical_tag != f.target_tag {
                        msg_identity[i] = false;
                    }
                    if f.scalar_transform.is_some() {
                        msg_identity[i] = false;
                    }
                    if let CompiledFieldKind::Enum(eidx) = f.kind
                        && !enums[eidx].is_identity
                    {
                        msg_identity[i] = false;
                    }
                }
                for d in &msg.dispatches {
                    if d.canonical_data_tag != d.target_data_tag
                        || d.canonical_disc_tag != d.target_disc_tag
                    {
                        msg_identity[i] = false;
                    }
                    if d.canonical_cases != d.target_cases {
                        msg_identity[i] = false;
                    }
                }
            }
            let mut changed = true;
            while changed {
                changed = false;
                for (i, msg) in messages.iter().enumerate() {
                    if !msg_identity[i] {
                        continue;
                    }
                    let mut still_id = true;
                    for f in &msg.fields {
                        if let CompiledFieldKind::Message(sub) = f.kind
                            && !msg_identity[sub]
                        {
                            still_id = false;
                            break;
                        }
                    }
                    if still_id {
                        for d in &msg.dispatches {
                            if let Some(sub) = d.fixed_message
                                && !msg_identity[sub]
                            {
                                still_id = false;
                                break;
                            }
                            if d.canonical_cases.values().any(|&sub| !msg_identity[sub]) {
                                still_id = false;
                                break;
                            }
                        }
                    }
                    if !still_id {
                        msg_identity[i] = false;
                        changed = true;
                    }
                }
            }
            for (msg, is_id) in messages.iter_mut().zip(msg_identity.iter().copied()) {
                msg.is_identity = is_id;
            }

            let mut routes = Vec::with_capacity(raw.packets.len());
            let mut canonical_to_route = BTreeMap::new();
            let mut target_to_route = BTreeMap::new();
            let mut all_identity = true;

            for p in raw.packets {
                if p.canonical_cmd_id == 0 {
                    return Err(WireProfileError::InvalidCmdId(0));
                }
                if p.target_cmd_id == 0 {
                    return Err(WireProfileError::InvalidCmdId(0));
                }
                let message_index = match p.message.as_deref() {
                    Some(name) if !name.is_empty() => Some(
                        *message_indices
                            .get(name)
                            .ok_or_else(|| WireProfileError::UnknownMessage(name.into()))?,
                    ),
                    _ => None,
                };
                if p.canonical_cmd_id != p.target_cmd_id {
                    all_identity = false;
                }
                if let Some(midx) = message_index
                    && !messages[midx].is_identity
                {
                    all_identity = false;
                }
                let ridx = routes.len();
                if canonical_to_route
                    .insert(p.canonical_cmd_id, ridx)
                    .is_some()
                {
                    return Err(WireProfileError::DuplicateCanonicalCmd(p.canonical_cmd_id));
                }
                if target_to_route.insert(p.target_cmd_id, ridx).is_some() {
                    return Err(WireProfileError::DuplicateTargetCmd(p.target_cmd_id));
                }
                routes.push(PacketRouteInfo {
                    canonical_cmd_id: p.canonical_cmd_id,
                    target_cmd_id: p.target_cmd_id,
                    canonical_name: p.canonical_name,
                    target_name: p.target_name,
                    direction: p.direction,
                    status: p.status,
                    message_index,
                    canonical_retcode_tag: p.canonical_retcode_tag,
                });
            }

            let packet_head_index = message_indices.get(&raw.packet_head_message).copied();
            if let Some(hidx) = packet_head_index
                && !messages[hidx].is_identity
            {
                all_identity = false;
            }

            let union_cmd = match raw.union_cmd {
                Some(u) => {
                    if u.canonical_cmd_id == 0 || u.target_cmd_id == 0 {
                        return Err(WireProfileError::InvalidCmdId(0));
                    }
                    if !valid_tag(u.canonical_entries_tag)
                        || !valid_tag(u.target_entries_tag)
                        || !valid_tag(u.canonical_entry_cmd_tag)
                        || !valid_tag(u.target_entry_cmd_tag)
                        || !valid_tag(u.canonical_entry_body_tag)
                        || !valid_tag(u.target_entry_body_tag)
                    {
                        return Err(WireProfileError::InvalidTag(0, "UnionCmdNotify".into()));
                    }
                    if u.canonical_cmd_id != u.target_cmd_id
                        || u.canonical_entries_tag != u.target_entries_tag
                        || u.canonical_entry_cmd_tag != u.target_entry_cmd_tag
                        || u.canonical_entry_body_tag != u.target_entry_body_tag
                    {
                        all_identity = false;
                    }
                    Some(UnionConfig {
                        canonical_cmd_id: u.canonical_cmd_id,
                        target_cmd_id: u.target_cmd_id,
                        canonical_entries_tag: u.canonical_entries_tag,
                        target_entries_tag: u.target_entries_tag,
                        canonical_entry_cmd_tag: u.canonical_entry_cmd_tag,
                        target_entry_cmd_tag: u.target_entry_cmd_tag,
                        canonical_entry_body_tag: u.canonical_entry_body_tag,
                        target_entry_body_tag: u.target_entry_body_tag,
                    })
                }
                None => None,
            };

            Ok(Self {
                client_build: raw.client_build,
                canonical_build: raw.canonical_build,
                resources_enabled: raw.resources_enabled,
                is_identity: raw.is_identity && all_identity,
                force_transcode: false,
                token_req_cmd_id: raw.token_req_cmd_id,
                packet_head_index,
                union_cmd,
                routes,
                canonical_to_route,
                target_to_route,
                message_indices,
                messages,
                enums,
            })
        }

        pub fn client_build(&self) -> &str {
            &self.client_build
        }

        pub fn canonical_case_for(&self, envelope: &str, payload: &str) -> Option<i32> {
            let parent = self.messages.get(*self.message_indices.get(envelope)?)?;
            let index = *self.message_indices.get(payload)?;
            let mut cases = parent
                .dispatches
                .iter()
                .flat_map(|d| d.canonical_cases.iter())
                .filter_map(|(&key, &id)| (id == index).then_some(key));
            let case = cases.next()?;
            cases.next().is_none().then_some(case)
        }

        pub fn sole_canonical_field(&self, message: &str) -> Option<u32> {
            let msg = self.messages.get(*self.message_indices.get(message)?)?;
            let [field] = msg.fields.as_slice() else {
                return None;
            };
            Some(field.canonical_tag)
        }

        pub fn canonical_build(&self) -> &str {
            &self.canonical_build
        }

        pub fn resources_enabled(&self) -> bool {
            self.resources_enabled
        }

        pub fn is_identity(&self) -> bool {
            self.is_identity && !self.force_transcode
        }

        pub fn is_structurally_identity(&self) -> bool {
            self.is_identity
        }

        pub fn force_transcode(&self) -> bool {
            self.force_transcode
        }

        pub fn with_force_transcode(mut self, enabled: bool) -> Self {
            self.force_transcode = enabled;
            self
        }

        pub fn token_req_cmd_id(&self) -> u16 {
            self.token_req_cmd_id
        }

        pub fn routes(&self) -> &[PacketRouteInfo] {
            &self.routes
        }

        pub fn target_to_canonical_cmd(&self, target_cmd_id: u16) -> Option<u16> {
            self.target_to_route
                .get(&target_cmd_id)
                .map(|&idx| self.routes[idx].canonical_cmd_id)
        }

        pub fn canonical_to_target_cmd(&self, canonical_cmd_id: u16) -> Option<u16> {
            self.canonical_to_route
                .get(&canonical_cmd_id)
                .map(|&idx| self.routes[idx].target_cmd_id)
        }

        pub fn route_by_target_cmd(&self, target_cmd_id: u16) -> Option<&PacketRouteInfo> {
            self.target_to_route
                .get(&target_cmd_id)
                .map(|&idx| &self.routes[idx])
        }

        pub fn route_by_canonical_cmd(&self, canonical_cmd_id: u16) -> Option<&PacketRouteInfo> {
            self.canonical_to_route
                .get(&canonical_cmd_id)
                .map(|&idx| &self.routes[idx])
        }

        pub fn has_fields(&self, name: &str, tags: &[u32]) -> bool {
            self.message_indices
                .get(name)
                .and_then(|&i| self.messages.get(i))
                .is_some_and(|message| {
                    tags.iter()
                        .all(|tag| message.by_canonical.contains_key(tag))
                })
        }

        pub fn has_message(&self, message_name: &str) -> bool {
            self.message_indices.contains_key(message_name)
        }

        pub fn outbound_retcode(&self, route: &PacketRouteInfo, mut body: &[u8]) -> Option<i32> {
            let message = self.messages.get(route.message_index?)?;
            let field =
                &message.fields[*message.by_canonical.get(&route.canonical_retcode_tag?)?];
            let mut status = None;
            for _ in 0..MAX_TRANSCODE_FIELDS {
                if body.is_empty() {
                    return status.or_else(|| field.scalar_transform.is_none().then_some(0));
                }
                let key = wire_budget::varint(&mut body).ok()?;
                let wire_type = (key & 7) as u8;
                if key >> 3 == u64::from(field.target_tag) && wire_type == 0 {
                    let raw = wire_budget::varint(&mut body).ok()?;
                    status = Some(
                        field
                            .scalar_transform
                            .and_then(|pair| pair.target)
                            .map_or(raw, |transform| transform.decode_to_plain(raw))
                            as i32,
                    );
                } else {
                    skip_wire_value(&mut body, wire_type).ok()?;
                }
            }
            None
        }

        pub fn transcode_message_outbound(
            &self,
            message_name: &str,
            bytes: Bytes,
        ) -> Result<Bytes, ProtocolError> {
            if self.is_identity() {
                return Ok(bytes);
            }
            let Some(&midx) = self.message_indices.get(message_name) else {
                return Err(ProtocolError::InvalidInput);
            };
            self.transcode_message_bytes(bytes, midx, Direction::CanonicalToTarget, 0)
        }

        pub fn transcode_message_inbound(
            &self,
            message_name: &str,
            bytes: Bytes,
        ) -> Result<Bytes, ProtocolError> {
            if self.is_identity() {
                return Ok(bytes);
            }
            let Some(&midx) = self.message_indices.get(message_name) else {
                return Err(ProtocolError::InvalidInput);
            };
            self.transcode_message_bytes(bytes, midx, Direction::TargetToCanonical, 0)
        }

        pub fn transcode_inbound_frames(
            &self,
            frames: impl Iterator<Item = Frame>,
        ) -> Result<Vec<Frame>, ProtocolError> {
            let mut expanded = Vec::new();
            let mut budget = MAX_UNION_FRAMES;
            for frame in frames {
                self.expand_target_union(frame, 0, &mut budget, &mut expanded)?;
            }
            use crate::canonical::native_abilities;
            let mut translated = Vec::with_capacity(expanded.len());
            for frame in expanded {
                if !self.is_identity() && !self.target_to_route.contains_key(&frame.cmd_id) {
                    continue;
                }
                let combined = self.target_to_canonical_cmd(frame.cmd_id)
                    == Some(native_abilities::INIT_FINISH_COMBINE);
                let canonical = self.transcode_single_inbound(frame)?;
                if combined {
                    native_abilities::expand_init_finish(canonical, &mut budget, &mut translated)?;
                } else {
                    translated.push(canonical);
                }
            }
            Ok(translated)
        }

        pub fn transcode_single_inbound(&self, frame: Frame) -> Result<Frame, ProtocolError> {
            if self.is_identity() {
                return Ok(frame);
            }
            let header = self.transcode_header(frame.header, Direction::TargetToCanonical)?;
            let Some(&ridx) = self.target_to_route.get(&frame.cmd_id) else {
                return Err(ProtocolError::InvalidInput);
            };
            let route = &self.routes[ridx];
            let body = match route.message_index {
                Some(midx) => {
                    self.transcode_message_bytes(frame.body, midx, Direction::TargetToCanonical, 0)?
                }
                None => frame.body,
            };
            Ok(Frame {
                cmd_id: route.canonical_cmd_id,
                header,
                body,
            })
        }

        pub fn transcode_outbound_datagram(
            &self,
            data: Bytes,
            limits: Limits,
        ) -> Result<Bytes, ProtocolError> {
            if self.is_identity() {
                return Ok(data);
            }
            let frames = Frames::new(data, limits).map_err(|_| ProtocolError::InvalidInput)?;
            let mut out = BytesMut::new();
            for frame in frames {
                let header = self.transcode_header(frame.header, Direction::CanonicalToTarget)?;
                let (target_cmd, body) =
                    if let Some(&ridx) = self.canonical_to_route.get(&frame.cmd_id) {
                        let route = &self.routes[ridx];
                        let body = match route.message_index {
                            Some(midx) => self.transcode_message_bytes(
                                frame.body,
                                midx,
                                Direction::CanonicalToTarget,
                                0,
                            )?,
                            None => frame.body,
                        };
                        (route.target_cmd_id, body)
                    } else if let Some(u) = &self.union_cmd
                        && frame.cmd_id == u.canonical_cmd_id
                    {
                        let body = self.transcode_outbound_union_body(frame.body, u)?;
                        (u.target_cmd_id, body)
                    } else {
                        continue;
                    };
                encode_into(&mut out, target_cmd, &header, &body, limits)
                    .map_err(|_| ProtocolError::Budget)?;
            }
            Ok(out.freeze())
        }

        fn transcode_outbound_union_body(
            &self,
            body: Bytes,
            cfg: &UnionConfig,
        ) -> Result<Bytes, ProtocolError> {
            wire_budget::validate(&body, 256)?;
            let mut cursor = body.as_ref();
            let mut out = Vec::with_capacity(body.len() + 16);
            while !cursor.is_empty() {
                let tag_key = wire_budget::varint(&mut cursor)?;
                let field_num =
                    u32::try_from(tag_key >> 3).map_err(|_| ProtocolError::InvalidInput)?;
                let wire_type = (tag_key & 7) as u8;
                if field_num == cfg.canonical_entries_tag && wire_type == 2 {
                    let len = usize::try_from(wire_budget::varint(&mut cursor)?)
                        .map_err(|_| ProtocolError::Budget)?;
                    let mut entry = cursor.get(..len).ok_or(ProtocolError::InvalidInput)?;
                    cursor = &cursor[len..];
                    let mut cmd_val: u32 = 0;
                    let mut payload: &[u8] = &[];
                    while !entry.is_empty() {
                        let ek = wire_budget::varint(&mut entry)?;
                        let ef = u32::try_from(ek >> 3).map_err(|_| ProtocolError::InvalidInput)?;
                        let ew = (ek & 7) as u8;
                        if ef == cfg.canonical_entry_cmd_tag && ew == 0 {
                            cmd_val = u32::try_from(wire_budget::varint(&mut entry)?)
                                .map_err(|_| ProtocolError::InvalidInput)?;
                        } else if ef == cfg.canonical_entry_body_tag && ew == 2 {
                            let plen = usize::try_from(wire_budget::varint(&mut entry)?)
                                .map_err(|_| ProtocolError::Budget)?;
                            payload = entry.get(..plen).ok_or(ProtocolError::InvalidInput)?;
                            entry = &entry[plen..];
                        } else {
                            skip_wire_value(&mut entry, ew)?;
                        }
                    }
                    let canon_cmd =
                        u16::try_from(cmd_val).map_err(|_| ProtocolError::InvalidInput)?;
                    let Some(&ridx) = self.canonical_to_route.get(&canon_cmd) else {
                        continue;
                    };
                    let route = &self.routes[ridx];
                    let target_payload = match route.message_index {
                        Some(midx) => self.transcode_message_bytes(
                            Bytes::copy_from_slice(payload),
                            midx,
                            Direction::CanonicalToTarget,
                            0,
                        )?,
                        None => Bytes::copy_from_slice(payload),
                    };
                    let mut enc_entry = Vec::with_capacity(target_payload.len() + 16);
                    write_varint(
                        (u64::from(cfg.target_entry_cmd_tag) << 3) | 0,
                        &mut enc_entry,
                    );
                    write_varint(u64::from(route.target_cmd_id), &mut enc_entry);
                    if !target_payload.is_empty() {
                        write_varint(
                            (u64::from(cfg.target_entry_body_tag) << 3) | 2,
                            &mut enc_entry,
                        );
                        write_varint(target_payload.len() as u64, &mut enc_entry);
                        enc_entry.extend_from_slice(&target_payload);
                    }
                    write_varint((u64::from(cfg.target_entries_tag) << 3) | 2, &mut out);
                    write_varint(enc_entry.len() as u64, &mut out);
                    out.extend_from_slice(&enc_entry);
                } else {
                    skip_wire_value(&mut cursor, wire_type)?;
                }
            }
            Ok(Bytes::from(out))
        }

        fn transcode_header(
            &self,
            header: Bytes,
            direction: Direction,
        ) -> Result<Bytes, ProtocolError> {
            if header.is_empty() {
                return Ok(header);
            }
            let Some(hidx) = self.packet_head_index else {
                if self.is_identity() {
                    return Ok(header);
                }
                return Err(ProtocolError::InvalidInput);
            };
            self.transcode_message_bytes(header, hidx, direction, 0)
        }

        fn expand_target_union(
            &self,
            frame: Frame,
            depth: usize,
            budget: &mut usize,
            output: &mut Vec<Frame>,
        ) -> Result<(), ProtocolError> {
            *budget = budget.checked_sub(1).ok_or(ProtocolError::Budget)?;
            let Some(union_cfg) = &self.union_cmd else {
                output.push(frame);
                return Ok(());
            };
            if frame.cmd_id != union_cfg.target_cmd_id {
                output.push(frame);
                return Ok(());
            }
            if depth >= MAX_UNION_DEPTH {
                return Err(ProtocolError::Budget);
            }
            wire_budget::validate(&frame.body, 256)?;
            let mut cursor = frame.body.as_ref();
            while !cursor.is_empty() {
                let tag_key = wire_budget::varint(&mut cursor)?;
                let field_num =
                    u32::try_from(tag_key >> 3).map_err(|_| ProtocolError::InvalidInput)?;
                let wire_type = (tag_key & 7) as u8;
                if field_num == union_cfg.target_entries_tag && wire_type == 2 {
                    let len = usize::try_from(wire_budget::varint(&mut cursor)?)
                        .map_err(|_| ProtocolError::Budget)?;
                    let entry_slice = cursor.get(..len).ok_or(ProtocolError::InvalidInput)?;
                    cursor = &cursor[len..];
                    let (entry_cmd, entry_body) =
                        self.decode_union_entry(entry_slice, union_cfg)?;
                    self.expand_target_union(
                        Frame {
                            cmd_id: entry_cmd,
                            header: frame.header.clone(),
                            body: entry_body,
                        },
                        depth + 1,
                        budget,
                        output,
                    )?;
                } else {
                    skip_wire_value(&mut cursor, wire_type)?;
                }
            }
            Ok(())
        }

        fn decode_union_entry(
            &self,
            mut slice: &[u8],
            cfg: &UnionConfig,
        ) -> Result<(u16, Bytes), ProtocolError> {
            let mut cmd_val: u32 = 0;
            let mut body_val: Option<&[u8]> = None;
            while !slice.is_empty() {
                let tag_key = wire_budget::varint(&mut slice)?;
                let field_num =
                    u32::try_from(tag_key >> 3).map_err(|_| ProtocolError::InvalidInput)?;
                let wire_type = (tag_key & 7) as u8;
                if field_num == cfg.target_entry_cmd_tag && wire_type == 0 {
                    let raw = wire_budget::varint(&mut slice)?;
                    cmd_val = u32::try_from(raw).map_err(|_| ProtocolError::InvalidInput)?;
                } else if field_num == cfg.target_entry_body_tag && wire_type == 2 {
                    let len = usize::try_from(wire_budget::varint(&mut slice)?)
                        .map_err(|_| ProtocolError::Budget)?;
                    let payload = slice.get(..len).ok_or(ProtocolError::InvalidInput)?;
                    slice = &slice[len..];
                    body_val = Some(payload);
                } else {
                    skip_wire_value(&mut slice, wire_type)?;
                }
            }
            let cmd = u16::try_from(cmd_val).map_err(|_| ProtocolError::InvalidInput)?;
            if cmd == 0 {
                return Err(ProtocolError::InvalidInput);
            }
            Ok((cmd, Bytes::copy_from_slice(body_val.unwrap_or_default())))
        }

        fn transcode_message_bytes(
            &self,
            input: Bytes,
            msg_idx: usize,
            direction: Direction,
            depth: usize,
        ) -> Result<Bytes, ProtocolError> {
            if depth > MAX_TRANSCODE_DEPTH {
                return Err(ProtocolError::Budget);
            }
            let msg = self
                .messages
                .get(msg_idx)
                .ok_or(ProtocolError::InvalidInput)?;
            if input.is_empty() || (!self.force_transcode && msg.is_identity) {
                return Ok(input);
            }

            let mut disc_values: BTreeMap<u32, i32> = BTreeMap::new();
            if !msg.dispatches.is_empty() {
                let mut scan = input.as_ref();
                let mut scanned = 0usize;
                while !scan.is_empty() {
                    scanned += 1;
                    if scanned > MAX_TRANSCODE_FIELDS {
                        return Err(ProtocolError::Budget);
                    }
                    let tag_key = wire_budget::varint(&mut scan)?;
                    let field_num =
                        u32::try_from(tag_key >> 3).map_err(|_| ProtocolError::InvalidInput)?;
                    let wire_type = (tag_key & 7) as u8;
                    if wire_type == 0 {
                        let val = wire_budget::varint(&mut scan)?;
                        let matches_disc = msg.dispatches.iter().any(|d| match direction {
                            Direction::TargetToCanonical => d.target_disc_tag == Some(field_num),
                            Direction::CanonicalToTarget => d.canonical_disc_tag == Some(field_num),
                        });
                        if matches_disc {
                            disc_values.insert(field_num, val as i32);
                        }
                    } else {
                        skip_wire_value(&mut scan, wire_type)?;
                    }
                }
            }

            let mut cursor = input.as_ref();
            let mut out = Vec::with_capacity(input.len());
            let mut count = 0usize;

            while !cursor.is_empty() {
                count += 1;
                if count > MAX_TRANSCODE_FIELDS {
                    return Err(ProtocolError::Budget);
                }
                let tag_key = wire_budget::varint(&mut cursor)?;
                let in_tag =
                    u32::try_from(tag_key >> 3).map_err(|_| ProtocolError::InvalidInput)?;
                let wire_type = (tag_key & 7) as u8;
                if !valid_tag(in_tag) {
                    return Err(ProtocolError::InvalidInput);
                }

                if wire_type == 2
                    && let Some(dispatch) = msg.dispatches.iter().find(|d| match direction {
                        Direction::TargetToCanonical => d.target_data_tag == in_tag,
                        Direction::CanonicalToTarget => d.canonical_data_tag == in_tag,
                    })
                {
                    let out_tag = match direction {
                        Direction::TargetToCanonical => dispatch.canonical_data_tag,
                        Direction::CanonicalToTarget => dispatch.target_data_tag,
                    };
                    let len = usize::try_from(wire_budget::varint(&mut cursor)?)
                        .map_err(|_| ProtocolError::Budget)?;
                    let payload = cursor.get(..len).ok_or(ProtocolError::InvalidInput)?;
                    cursor = &cursor[len..];

                    let sub_msg = if let Some(fixed) = dispatch.fixed_message {
                        Some(fixed)
                    } else {
                        let disc_tag = match direction {
                            Direction::TargetToCanonical => dispatch.target_disc_tag,
                            Direction::CanonicalToTarget => dispatch.canonical_disc_tag,
                        };
                        disc_tag.and_then(|dt| {
                            let dv = disc_values.get(&dt).copied().unwrap_or(0);
                            match direction {
                                Direction::TargetToCanonical => {
                                    dispatch.target_cases.get(&dv).copied()
                                }
                                Direction::CanonicalToTarget => {
                                    dispatch.canonical_cases.get(&dv).copied()
                                }
                            }
                        })
                    };

                    let rewritten = if let Some(sub_idx) = sub_msg
                        && !payload.is_empty()
                    {
                        self.transcode_message_bytes(
                            Bytes::copy_from_slice(payload),
                            sub_idx,
                            direction,
                            depth + 1,
                        )?
                    } else if payload.is_empty() || self.is_identity() {
                        Bytes::copy_from_slice(payload)
                    } else {
                        Bytes::new()
                    };
                    write_varint((u64::from(out_tag) << 3) | 2, &mut out);
                    write_varint(rewritten.len() as u64, &mut out);
                    out.extend_from_slice(&rewritten);
                    continue;
                }

                let rule = match direction {
                    Direction::TargetToCanonical => {
                        msg.by_target.get(&in_tag).map(|&i| &msg.fields[i])
                    }
                    Direction::CanonicalToTarget => {
                        msg.by_canonical.get(&in_tag).map(|&i| &msg.fields[i])
                    }
                };

                let Some(field_rule) = rule else {
                    let collides = match direction {
                        Direction::TargetToCanonical => msg.canonical_tags.contains(&in_tag),
                        Direction::CanonicalToTarget => msg.target_tags.contains(&in_tag),
                    };
                    let raw_val = take_wire_value(&mut cursor, wire_type)?;
                    if !collides {
                        write_varint(tag_key, &mut out);
                        out.extend_from_slice(raw_val);
                    }
                    continue;
                };

                let out_tag = match direction {
                    Direction::TargetToCanonical => field_rule.canonical_tag,
                    Direction::CanonicalToTarget => field_rule.target_tag,
                };

                match (field_rule.kind, wire_type) {
                    (CompiledFieldKind::Message(sub_idx), 2) => {
                        let len = usize::try_from(wire_budget::varint(&mut cursor)?)
                            .map_err(|_| ProtocolError::Budget)?;
                        let payload = cursor.get(..len).ok_or(ProtocolError::InvalidInput)?;
                        cursor = &cursor[len..];
                        let rewritten = self.transcode_message_bytes(
                            Bytes::copy_from_slice(payload),
                            sub_idx,
                            direction,
                            depth + 1,
                        )?;
                        write_varint((u64::from(out_tag) << 3) | 2, &mut out);
                        write_varint(rewritten.len() as u64, &mut out);
                        out.extend_from_slice(&rewritten);
                    }
                    (CompiledFieldKind::Enum(enum_idx), 0) => {
                        let raw = wire_budget::varint(&mut cursor)?;
                        let mapped = self.map_enum_value(enum_idx, raw as i32, direction);
                        write_varint(u64::from(out_tag) << 3, &mut out);
                        write_varint(mapped as i64 as u64, &mut out);
                    }
                    (CompiledFieldKind::Enum(enum_idx), 2) => {
                        let len = usize::try_from(wire_budget::varint(&mut cursor)?)
                            .map_err(|_| ProtocolError::Budget)?;
                        let mut packed = cursor.get(..len).ok_or(ProtocolError::InvalidInput)?;
                        cursor = &cursor[len..];
                        let mut rewritten = Vec::with_capacity(len);
                        while !packed.is_empty() {
                            let raw = wire_budget::varint(&mut packed)?;
                            let mapped = self.map_enum_value(enum_idx, raw as i32, direction);
                            write_varint(mapped as i64 as u64, &mut rewritten);
                        }
                        write_varint((u64::from(out_tag) << 3) | 2, &mut out);
                        write_varint(rewritten.len() as u64, &mut out);
                        out.extend_from_slice(&rewritten);
                    }
                    (CompiledFieldKind::Scalar, 0) if field_rule.scalar_transform.is_some() => {
                        let raw = wire_budget::varint(&mut cursor)?;
                        let mapped = match field_rule.scalar_transform {
                            Some(pair) => pair.apply(raw, direction),
                            None => raw,
                        };
                        write_varint(u64::from(out_tag) << 3, &mut out);
                        write_varint(mapped, &mut out);
                    }
                    (CompiledFieldKind::Scalar, 2) if field_rule.scalar_transform.is_some() => {
                        let len = usize::try_from(wire_budget::varint(&mut cursor)?)
                            .map_err(|_| ProtocolError::Budget)?;
                        let mut packed = cursor.get(..len).ok_or(ProtocolError::InvalidInput)?;
                        cursor = &cursor[len..];
                        let mut rewritten = Vec::with_capacity(len);
                        while !packed.is_empty() {
                            let raw = wire_budget::varint(&mut packed)?;
                            let mapped = match field_rule.scalar_transform {
                                Some(pair) => pair.apply(raw, direction),
                                None => raw,
                            };
                            write_varint(mapped, &mut rewritten);
                        }
                        write_varint((u64::from(out_tag) << 3) | 2, &mut out);
                        write_varint(rewritten.len() as u64, &mut out);
                        out.extend_from_slice(&rewritten);
                    }
                    _ => {
                        let raw_val = take_wire_value(&mut cursor, wire_type)?;
                        write_varint((u64::from(out_tag) << 3) | u64::from(wire_type), &mut out);
                        out.extend_from_slice(raw_val);
                    }
                }
            }
            Ok(Bytes::from(out))
        }

        fn map_enum_value(&self, enum_idx: usize, value: i32, direction: Direction) -> i32 {
            let Some(en) = self.enums.get(enum_idx) else {
                return value;
            };
            if en.is_identity {
                return value;
            }
            match direction {
                Direction::TargetToCanonical => {
                    en.target_to_canonical.get(&value).copied().unwrap_or(value)
                }
                Direction::CanonicalToTarget => {
                    en.canonical_to_target.get(&value).copied().unwrap_or(value)
                }
            }
        }
    }

    fn write_varint(mut value: u64, out: &mut Vec<u8>) {
        while value >= 0x80 {
            out.push((value as u8) | 0x80);
            value >>= 7;
        }
        out.push(value as u8);
    }

    fn skip_wire_value(data: &mut &[u8], wire_type: u8) -> Result<(), ProtocolError> {
        let _ = take_wire_value(data, wire_type)?;
        Ok(())
    }

    fn take_wire_value<'a>(data: &mut &'a [u8], wire_type: u8) -> Result<&'a [u8], ProtocolError> {
        let start = *data;
        match wire_type {
            0 => {
                let _ = wire_budget::varint(data)?;
                let consumed = start.len() - data.len();
                Ok(&start[..consumed])
            }
            1 => {
                if data.len() < 8 {
                    return Err(ProtocolError::InvalidInput);
                }
                let slice = &start[..8];
                *data = &start[8..];
                Ok(slice)
            }
            2 => {
                let len = usize::try_from(wire_budget::varint(data)?)
                    .map_err(|_| ProtocolError::Budget)?;
                if data.len() < len {
                    return Err(ProtocolError::InvalidInput);
                }
                *data = &data[len..];
                let consumed = start.len() - data.len();
                Ok(&start[..consumed])
            }
            5 => {
                if data.len() < 4 {
                    return Err(ProtocolError::InvalidInput);
                }
                let slice = &start[..4];
                *data = &start[4..];
                Ok(slice)
            }
            _ => Err(ProtocolError::InvalidInput),
        }
    }
}
