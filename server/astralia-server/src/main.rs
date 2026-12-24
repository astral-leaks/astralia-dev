use astralia_server::game::{Config, Error};
use std::{path::Path, process::ExitCode};

#[cfg(not(feature = "protected-distribution"))]
mod settings;

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    if run().await.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

async fn run() -> Result<(), Error> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [flag, path] = args.as_slice() else {
        return Err("".into());
    };
    if flag != "--config" && (cfg!(feature = "protected-distribution") || flag != "--setup") {
        return Err("".into());
    }
    let path = Path::new(path);
    #[cfg(feature = "protected-distribution")]
    astralia_core::distribution::install_resource_key(include_bytes!(env!("ASTRALIA_RESOURCE_KEY_FILE")))?;
    let config = Config::load(path)?;
    #[cfg(feature = "protected-distribution")]
    let config = {
        let mut config = config;
        config.protocol_profile = Some(path.parent().ok_or("")?.join("../protocol-profile"));
        config
    };
    #[cfg(not(feature = "protected-distribution"))]
    let config = {
        let mut config = config;
        let root = path.parent().ok_or("")?;
        if flag == "--setup" {
            select_keys(&mut config, root)?;
            std::fs::create_dir_all(root.join("../unique/client-keys"))?;
            std::fs::create_dir_all(root.join("../profiles/generated"))?;
            return Ok(());
        }
        config.protocol_profile = Some(settings::resolve_profile(root, config.protocol_profile.as_deref())?);
        if config.client_keys.iter().any(|key| !key.path.is_file()) {
            return Err("".into());
        }
        select_keys(&mut config, root)?;
        if config.database == root.join("../unique/fresh.sqlite") {
            std::fs::create_dir_all(root.join("../unique"))?;
        }
        config
    };
    let (shutdown, receiver) = tokio::sync::watch::channel(false);
    let signal = tokio::spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        let _ = shutdown.send(true);
    });
    let result = astralia_server::game::run(config, receiver).await;
    signal.abort();
    result
}

#[cfg(not(feature = "protected-distribution"))]
fn select_keys(config: &mut Config, root: &Path) -> Result<(), Error> {
    let personal = root.join("../unique/keys");
    let legacy = root.join("keys");
    let previous = root.join("../data/keys");
    let matches = |dir: &Path| {
        config.signing_key == dir.join("SigningKey.der")
            && config.dispatch_key == dir.join("dispatchKey.bin")
            && config.dispatch_seed == dir.join("dispatchSeed.bin")
            && config.credential_key == dir.join("sdk-private.der")
    };
    if !matches(&personal) && !matches(&legacy) && !matches(&previous) {
        return Ok(());
    }
    let exists = |dir: &Path| -> std::io::Result<bool> {
        match std::fs::symlink_metadata(dir) {
            Ok(meta) if meta.is_dir() => Ok(true),
            Ok(_) => Err(std::io::ErrorKind::InvalidData.into()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(err) => Err(err),
        }
    };
    let dir = if exists(&personal)? {
        personal
    } else if exists(&legacy)? {
        legacy
    } else if exists(&previous)? {
        previous
    } else {
        astralia_infra::keys::ensure(&personal)?;
        personal
    };
    astralia_infra::keys::verify(&dir, true)?;
    config.signing_key = dir.join("SigningKey.der");
    config.dispatch_key = dir.join("dispatchKey.bin");
    config.dispatch_seed = dir.join("dispatchSeed.bin");
    config.credential_key = dir.join("sdk-private.der");
    Ok(())
}
