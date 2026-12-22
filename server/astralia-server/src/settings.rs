use std::fs;
use std::io::{ErrorKind, Result};
use std::path::{Path, PathBuf};

pub fn profile(base: &Path, configured: &Path) -> Result<PathBuf> {
    let profiles = base.join("../profiles");
    if configured != profiles.join("active") {
        return Ok(configured.to_owned());
    }
    match fs::symlink_metadata(configured) {
        Ok(_) => return Ok(configured.to_owned()),
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let mut selected = None;
    for entry in fs::read_dir(profiles.join("generated"))? {
        let dir = entry?.path();
        if !dir.join("wire-profile.json").is_file() || !dir.join("resources/bootstrap.json").is_file() {
            continue;
        }
        let Ok(bytes) = fs::read(dir.join("manifest.json")) else {
            continue;
        };
        let Ok(manifest) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            continue;
        };
        if manifest.get("deployable").is_some_and(|v| v.as_bool() != Some(true))
            || manifest["client_build"].as_str().is_none_or(|v| v.trim().is_empty())
        {
            continue;
        }
        if selected.replace(dir).is_some() {
            return Err(ErrorKind::InvalidInput.into());
        }
    }
    selected.ok_or_else(|| ErrorKind::NotFound.into())
}
