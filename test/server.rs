use astralia_core::{Limits, PlayerId, Vec3};
use astralia_infra::persistence::{AccountRecord, AccountRepository, SqliteStore};
use astralia_protocol::frame::{Frames, encode_into};
use astralia_protocol::resource::ResourcePack;
use astralia_world::world::chat::{Action, Chat};
use bytes::BytesMut;
use std::{fs, path::PathBuf};

#[path = "../server/astralia-server/src/settings.rs"]
mod settings;

type Result = std::result::Result<(), Box<dyn std::error::Error>>;

struct Directory(PathBuf);

impl Directory {
    fn new() -> std::io::Result<Self> {
        let path = std::env::temp_dir().join(format!("{:032x}", rand::random::<u128>()));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn dispatch() -> Result {
    let mut data = BytesMut::new();
    let limits = Limits::default();
    for n in [1u32, 1, 2] {
        encode_into(&mut data, 1, &n.to_be_bytes(), b"/scr 2", limits)?;
    }
    let data = data.freeze();
    assert!(Frames::new(data.slice(..data.len() - 1), limits).is_err());
    let mut chat = Chat::new();
    let mut frames = Frames::new(data, limits)?;
    let at = Vec3 { x: 0., y: 0., z: 0. };
    for accepted in [true, false, true] {
        let frame = frames.next().ok_or("")?;
        assert_eq!(frame.cmd_id, 1);
        let seq = u32::from_be_bytes(frame.header.as_ref().try_into()?);
        let action = chat.prepare(seq, std::str::from_utf8(&frame.body)?, at)?;
        if accepted {
            assert!(matches!(action, Some(Action::ScreenPreset(2))));
        } else {
            assert!(action.is_none());
        }
    }
    assert!(frames.next().is_none());
    assert!(chat.prepare(3, "/scr 0", at).is_err());
    Ok(())
}

#[test]
fn persistence() -> Result {
    let dir = Directory::new()?;
    let path = dir.0.join("1.db");
    let player = PlayerId(1);
    let at = Vec3 { x: 0., y: 1., z: 2. };
    let mut store = SqliteStore::open(&path)?;
    store.create_account(
        "1",
        AccountRecord {
            player,
            token_digest: [0; 32],
            expires_at: 1,
        },
        at,
        at,
    )?;
    assert!(store.load_basic_features(player)?.is_none());
    store.save_basic_features(player, &[1])?;
    store.save_basic_features(player, &[2, 0, 3])?;
    store.record_gacha_pull(player, 1, 1, &[1, 2], 3)?;
    assert!(store.record_gacha_pull(player, 1, 1, &[3, 0], 4).is_err());
    drop(store);
    let store = SqliteStore::open(&path)?;
    assert_eq!(store.account("1")?.ok_or("")?.player, player);
    assert_eq!(store.load_basic_features(player)?.ok_or("")?, [2, 0, 3]);
    assert!(store.load_basic_features(PlayerId(2))?.is_none());
    let history = |id, before| SqliteStore::read_gacha_history(&path, id, 1, before, 0, 1);
    let first = history(player, 0)?.pop().ok_or("")?;
    assert_eq!(first.item, 2);
    assert_eq!(history(player, first.id)?.pop().ok_or("")?.item, 1);
    assert!(history(PlayerId(2), 0)?.is_empty());
    Ok(())
}

#[test]
fn profile_selection() -> Result {
    let dir = Directory::new()?;
    let base = dir.0.join("config");
    fs::create_dir(&base)?;
    let profiles = base.join("../profiles");
    let active = profiles.join("active");
    let generated = profiles.join("generated");
    fs::create_dir_all(&generated)?;
    assert!(settings::profile(&base, &active).is_err());
    for (build, deployable) in [("1", true), ("2", true), ("3", false)] {
        let path = generated.join(build);
        fs::create_dir_all(path.join("resources"))?;
        let manifest = serde_json::json!({"client_build": build, "deployable": deployable});
        fs::write(path.join("manifest.json"), serde_json::to_vec(&manifest)?)?;
        fs::write(path.join("wire-profile.json"), b"{}")?;
        if build != "2" {
            fs::write(path.join("resources/bootstrap.json"), b"{}")?;
        }
    }
    assert_eq!(settings::profile(&base, &active)?, generated.join("1"));
    fs::write(generated.join("2/resources/bootstrap.json"), b"{}")?;
    assert!(matches!(settings::profile(&base, &active), Err(e) if e.kind() == std::io::ErrorKind::InvalidInput));
    assert_eq!(settings::profile(&base, &generated.join("2"))?, generated.join("2"));
    fs::create_dir(&active)?;
    assert_eq!(settings::profile(&base, &active)?, active);
    Ok(())
}

#[test]
fn profile() -> Result {
    let dir = Directory::new()?;
    for (build, deployable) in [("1", true), ("2", true), ("3", false)] {
        let root = dir.0.join(build);
        fs::create_dir(&root)?;
        let manifest = serde_json::json!({"client_build": build, "deployable": deployable});
        fs::write(root.join("manifest.json"), serde_json::to_vec(&manifest)?)?;
    }
    let (root, build) = astralia_protocol::latest_generated_profile(&dir.0).ok_or("")?;
    assert_eq!(root, dir.0.join("2"));
    assert_eq!(build, "2");
    let mut pack: ResourcePack = serde_json::from_value(serde_json::json!({
        "client_build": build, "scene_id": 1, "position": [0,0,0], "rotation": [0,0,0],
        "team_ability_hashes": [], "sources": [],
        "avatar": {
            "model_hashes": [1,2,3,4,5], "energy_max": 10, "id": 1, "skill_depot": 1,
            "weapon_id": 1, "weapon_gadget": 1, "hp": 10, "attack": 1, "defense": 1,
            "critical": 0, "critical_hurt": 0, "skill_ids": [1,2], "ability_hashes": [1]
        }
    }))?;
    let file = root.join("1.bin");
    fs::write(&file, pack.encode()?)?;
    let bytes = fs::read(file)?;
    assert_eq!(ResourcePack::decode(&bytes)?, pack);
    assert!(ResourcePack::decode(&bytes[..bytes.len() - 1]).is_err());
    pack.avatar.hp = 0.;
    assert!(pack.encode().is_err());
    Ok(())
}
