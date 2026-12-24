use std::fs;
use std::io::Result;
use std::path::{Path, PathBuf};

fn version(build: &str) -> Option<Vec<u32>> {
    let start = build.find(|c: char| c.is_ascii_digit())?;
    build[start..].split('.').map(|part| part.parse().ok()).collect()
}

pub fn profiles(root: &Path) -> Result<Vec<(PathBuf, String)>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(root)? {
        let dir = entry?.path();
        let Ok(bytes) = fs::read(dir.join("manifest.json")) else {
            continue;
        };
        let Ok(manifest) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            continue;
        };
        if manifest.get("deployable").is_some_and(|v| v.as_bool() != Some(true)) {
            continue;
        }
        let Some(build) = manifest["client_build"].as_str() else {
            continue;
        };
        if let Some(key) = version(build.trim()) {
            found.push((key, dir, build.to_owned()));
        }
    }
    found.sort_unstable();
    Ok(found.into_iter().map(|(_, dir, build)| (dir, build)).collect())
}

pub fn ready(dir: &Path) -> bool {
    dir.join("wire-profile.json").is_file() && dir.join("resources/bootstrap.json").is_file()
}

pub fn latest(root: &Path) -> Result<PathBuf> {
    profiles(root)?
        .into_iter()
        .rev()
        .map(|(path, _)| path)
        .find(|path| ready(path))
        .ok_or_else(|| std::io::ErrorKind::NotFound.into())
}
