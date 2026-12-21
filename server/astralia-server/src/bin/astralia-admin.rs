use astralia_core::Vec3;
use astralia_infra::auth::sdk;
use astralia_infra::persistence::{SqliteStore, identity::InitialPlayer};
use astralia_protocol::resource::{MAX_PACK_BYTES, ResourcePack};
use std::{
    fs::File,
    io::{IsTerminal, Read},
    path::PathBuf,
};
use zeroize::Zeroizing;
fn main() -> std::process::ExitCode {
    if run().is_ok() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let Some(command) = args.next() else {
        return Err("".into());
    };
    if !matches!(
        command.as_str(),
        "create-account" | "retain-account" | "renumber-account"
    ) {
        return Err("".into());
    }
    let (mut db, mut resources, mut username, mut password_stdin) = (None, None, None, false);
    let mut retained_player = None;
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--player" if retained_player.is_none() => {
                retained_player = Some(args.next().ok_or("")?.parse::<u32>()?)
            }
            "--db" if db.is_none() => db = Some(PathBuf::from(args.next().ok_or("")?)),
            "--resources" if resources.is_none() => resources = Some(PathBuf::from(args.next().ok_or("")?)),
            "--username" if username.is_none() => username = Some(args.next().ok_or("")?),
            "--password-stdin" if !password_stdin => password_stdin = true,
            _ => return Err("".into()),
        }
    }
    if command == "renumber-account" {
        let mut store = SqliteStore::open(&db.ok_or("")?)?;
        let player = retained_player.filter(|id| *id != 0).ok_or("")?;
        store.renumber_identity(&username.ok_or("")?, astralia_core::PlayerId(player))?;
        return Ok(());
    }
    if !password_stdin || std::io::stdin().is_terminal() {
        return Err("".into());
    }
    let db = db.ok_or("")?;
    let username = username.ok_or("")?;
    if command == "retain-account" {
        let mut password = Zeroizing::new(String::new());
        std::io::stdin().take(259).read_to_string(&mut password)?;
        let password = password.trim_end_matches(['\r', '\n']);
        let record = sdk::password_record(&username, password)?;
        let mut store = SqliteStore::open(&db)?;
        let player = retained_player.filter(|v| *v != 0).ok_or("")?;
        store.retain_identity(astralia_core::PlayerId(player), &username, record)?;
        return Ok(());
    }
    if retained_player.is_some() {
        return Err("".into());
    }
    let resources = resources.ok_or("")?;
    let mut bytes = Vec::new();
    File::open(resources)?
        .take(MAX_PACK_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    let resources = ResourcePack::decode(&bytes)?;
    let mut password = Zeroizing::new(Vec::new());
    std::io::stdin().take(259).read_to_end(&mut password)?;
    if password.len() > 258 {
        return Err("".into());
    }
    if password.last() == Some(&b'\n') {
        password.pop();
        if password.last() == Some(&b'\r') {
            password.pop();
        }
    }
    let password = std::str::from_utf8(&password)?;
    let [x, y, z] = resources.position;
    let [rx, ry, rz] = resources.rotation;
    sdk::validate_new_credentials(&username, password)?;
    let mut store = SqliteStore::open(&db)?;
    sdk::create(
        &mut store,
        &username,
        password,
        InitialPlayer {
            scene_id: resources.scene_id,
            position: Vec3 { x, y, z },
            rotation: Vec3 { x: rx, y: ry, z: rz },
        },
    )?;
    Ok(())
}
