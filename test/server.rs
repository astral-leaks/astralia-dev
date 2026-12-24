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
    assert!(settings::resolve_profile(&base, None).is_err());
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
    assert_eq!(settings::resolve_profile(&base, None)?, generated.join("1"));
    fs::write(generated.join("2/resources/bootstrap.json"), b"{}")?;
    assert_eq!(settings::profile(&base, &active)?, generated.join("2"));
    assert_eq!(settings::profile(&base, &generated.join("2"))?, generated.join("2"));
    for (older, newer) in [
        ("6.6", "6.7"),
        ("7.2.52", "7.2.54"),
        ("Z7.9.100", "A7.10.1"),
        ("7.2.9", "7.2.10"),
        ("9.10.20", "10.1"),
    ] {
        for (name, build) in [("1", newer), ("2", older)] {
            let manifest = serde_json::json!({"client_build": build});
            fs::write(
                generated.join(name).join("manifest.json"),
                serde_json::to_vec(&manifest)?,
            )?;
        }
        let expected = generated.join("1");
        assert_eq!(settings::resolve_profile(&base, None)?, expected);
        assert_eq!(settings::profile(&base, &active)?, expected);
        assert_eq!(settings::profile(&base, &generated.join("2"))?, expected);
        assert_eq!(
            settings::profile(&base, &fs::canonicalize(generated.join("2"))?)?,
            expected
        );
        assert_eq!(
            astralia_protocol::latest_generated_profile(&generated),
            Some((expected, newer.to_owned()))
        );
    }
    let explicit = generated.join("2/wire-profile.json");
    assert_eq!(settings::profile(&base, &explicit)?, explicit);
    fs::remove_file(generated.join("1/wire-profile.json"))?;
    assert_eq!(settings::profile(&base, &active)?, generated.join("2"));
    fs::write(generated.join("1/wire-profile.json"), b"{}")?;
    fs::write(generated.join("1/manifest.json"), br#"{"client_build":"999..0"}"#)?;
    assert_eq!(settings::profile(&base, &active)?, generated.join("2"));
    fs::create_dir(&active)?;
    assert_eq!(settings::resolve_profile(&base, None)?, generated.join("2"));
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

#[test]
fn chat_commands() -> Result {
    use astralia_core::replies::{HELP, Language::*, chunks};
    let mut chat = Chat::new();
    let at = Vec3 { x: 0., y: 0., z: 0. };
    let mut seq = 0;
    let mut run = |text: &str| {
        seq += 1;
        chat.prepare(seq, text, at)
    };
    for text in [
        "/give 10 x2",
        "/give alli max",
        "/give alla max",
        "/give 10 r1 lv2 x1",
        "/give allw max",
        "/give allc max",
        "/give team c2",
        "/give active c1",
        "/give c6",
        "/god on",
        "/spawn god off",
        "/kill",
        "/kill all",
        "/er full",
        "/energy on",
        "/st full",
        "/st off",
        "/skc on",
        "/sk con off",
        "/dps on",
        "/status",
        "/status cl",
        "/status ccc",
        "/pos",
        "/tp 1 2 3",
        "/teleport 1 2 3",
        "/help",
    ] {
        assert!(run(text).is_ok_and(|action| action.is_some()), "{text}");
    }
    for text in [
        "/ornament on",
        "/ornament 1",
        "/open 1",
        "/stygian start 1",
        "/video",
        "/cutscene 1",
        "/rel",
        "/aq 8",
        "/aq 4",
        "/hall",
        "/lobby",
        "/player 1",
        "/dps enemy on",
        "/dps enemy off",
    ] {
        assert!(run(text).is_err(), "{text}");
    }
    assert_eq!(En.select("/lan jp"), (Jp, Jp.msg("current")));
    assert_eq!(Jp.select("/lan cn"), (Cn, Cn.msg("current")));
    assert_eq!(Cn.select("/lan en"), (En, En.msg("current")));
    assert_eq!(Cn.select("/lan cn"), (Cn, Cn.msg("same")));
    assert_eq!(Jp.select("/lan zz").0, Jp);
    assert_eq!(Jp.error("/spawn set 6", ""), Jp.range(1, 5));
    assert!(HELP.len() <= astralia_core::command::MAX_TEXT_BYTES);
    let data = "あ".repeat(1000);
    assert_eq!(chunks(&data).collect::<String>(), data);
    for lang in [En, Jp, Cn] {
        for key in ["energy", "stamina", "cooldown", "god", "hud"] {
            assert_ne!(lang.toggle(key, true), lang.toggle(key, false));
            assert!(!lang.toggle(key, true).contains('{'));
        }
    }
    Ok(())
}

#[test]
fn chat_slots() -> Result {
    use astralia_core::{domain::Event, replies::Language};
    use astralia_infra::persistence::PlayerRepository;
    use astralia_world::world::World;
    if astralia_combat::profile::discover_generated_profile_dir().is_none() {
        return Ok(());
    }
    let dir = Directory::new()?;
    let path = dir.0.join("slots.db");
    let player = PlayerId(1);
    let catalog = std::sync::Arc::new(astralia_protocol::resource::catalogs::monster_catalog()?);
    let mut world = World::new(player).ok_or("")?;
    let at = world.position().ok_or("")?;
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
    world.chat.catalog = Some(catalog.clone());
    world.chat.language = Language::Jp;
    let Event::ChatReply { monsters, messages, .. } = world.command_chat(1, "/spawn random x2") else {
        panic!()
    };
    assert_eq!(monsters.len(), 2);
    assert_eq!(
        messages.last().unwrap().text,
        Language::Jp.render("random", &[("lv", "1".into()), ("count", "2".into())])
    );
    for slot in 1..=5 {
        assert!(matches!(
            world.command_chat(slot + 1, &format!("/spawn set {slot}")),
            Event::ChatReply {
                roster_changed: true,
                ..
            }
        ));
    }
    store.checkpoint(world.snapshot().ok_or("")?)?;
    drop(store);
    drop(world);
    let mut store = SqliteStore::open(&path)?;
    let mut world = World::restore(store.load_player(player)?.ok_or("")?).ok_or("")?;
    world.chat.catalog = Some(catalog);
    for slot in 1..=5 {
        let Event::ChatReply { monsters: rows, .. } = world.command_chat(slot, &format!("/spawn {slot} x2")) else {
            panic!()
        };
        assert_eq!(rows.len(), 4);
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row.monster_id, monsters[i % 2].monster_id)
        }
    }
    world.command_chat(6, "/spawn 3 cl");
    store.checkpoint(world.snapshot().ok_or("")?)?;
    drop(store);
    let saved = SqliteStore::open(&path)?.load_player(player)?.ok_or("")?;
    assert!(saved.roster.spawn_slots[2].is_empty());
    assert_eq!(saved.roster.spawn_slots[1].len(), 2);
    Ok(())
}

#[test]
fn chat_effects() -> Result {
    use astralia_core::{domain::Event, replies::Language};
    use astralia_protocol::resource::catalogs;
    use astralia_world::world::World;
    if astralia_combat::profile::discover_generated_profile_dir().is_none() {
        return Ok(());
    }
    let mut world = World::new(PlayerId(1)).ok_or("")?;
    let avatar = astralia_world::settings::current().traveler_girl;
    world.set_team([avatar, 0, 0, 0], avatar).map_err(|_| "")?;
    world.chat.language = Language::Cn;
    world.chat.weapons = catalogs::cached_weapons().cloned();
    world.chat.avatar_catalog = catalogs::cached_avatars().cloned();
    world.chat.artifacts = Some(catalogs::artifacts_catalog());
    let weapon = world.chat.weapons.as_ref().ok_or("")?.rows.as_slice()[0].id;
    let mut seq = 0;
    let mut send = |world: &mut World, text: &str| {
        seq += 1;
        let mut events = Vec::new();
        let reply = world.command_chat_with_events(seq, text, &mut events);
        let messages = match reply {
            Event::ChatReply { messages, .. } | Event::ChatTeleport { messages, .. } => messages,
            _ => panic!("{text}"),
        };
        let bot = messages
            .iter()
            .filter(|m| !m.from_player)
            .map(|m| m.text.as_str())
            .collect::<String>();
        assert!(
            !bot.is_empty()
                && !bot.contains('{')
                && bot != Language::Cn.msg("unavailable")
                && !bot.starts_with(&Language::Cn.msg("syntax").replace("{usage}", "")),
            "{text} {bot}"
        );
        bot
    };
    assert_eq!(send(&mut world, "/help"), astralia_core::replies::HELP);
    assert_eq!(send(&mut world, "/spam").matches('.').count(), 30);
    assert_eq!(send(&mut world, "/god on"), Language::Cn.toggle("god", true));
    assert!(world.chat.godmode);
    send(&mut world, "/god off");
    assert!(!world.chat.godmode);
    send(&mut world, "/give allc max");
    assert!(world.roster.all_owned && world.roster.maximum);
    send(&mut world, "/give team c3");
    assert_eq!(world.roster.constellation_for(avatar, avatar), 3);
    send(&mut world, "/give c1");
    assert_eq!(world.roster.constellation_for(avatar, avatar), 1);
    send(&mut world, "/er on");
    assert!(world.roster.energy_full);
    send(&mut world, "/skc off");
    assert!(!world.roster.skill_cooldown);
    send(&mut world, "/status hp30000 cr80");
    assert_eq!(world.roster.status_overrides(avatar).count(), 2);
    assert!(send(&mut world, "/status").contains("30000"));
    send(&mut world, "/status ccc");
    send(&mut world, "/status cl");
    assert_eq!(world.roster.status_overrides(avatar).count(), 0);
    send(&mut world, &format!("/give {weapon} r1 x2"));
    assert_eq!(world.roster.weapons.iter().filter(|w| w.id == weapon).count(), 2);
    send(&mut world, "/give allw max");
    send(&mut world, "/give alli max");
    assert!(!world.roster.materials.is_empty());
    send(&mut world, "/give alla max");
    assert!(world.roster.all_artifacts_max);
    send(&mut world, "/pos");
    send(&mut world, "/tp 4 5 6");
    assert_eq!(world.position().ok_or("")?, Vec3 { x: 4., y: 5., z: 6. });
    assert!(world.roster.valid());
    Ok(())
}
