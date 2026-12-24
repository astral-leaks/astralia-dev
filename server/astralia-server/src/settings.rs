use std::fs;
use std::io::{ErrorKind, Result};
use std::path::{Path, PathBuf};

#[path = "../../astralia-combat/src/generated.rs"]
mod generated;

pub fn resolve_profile(base: &Path, configured: Option<&Path>) -> Result<PathBuf> {
    match configured {
        Some(path) => profile(base, path),
        None => generated::latest(&base.join("../profiles/generated")),
    }
}

pub fn profile(base: &Path, configured: &Path) -> Result<PathBuf> {
    let profiles = base.join("../profiles");
    let generated = profiles.join("generated");
    let same_parent = |dir: &Path| {
        configured.parent().is_some_and(|parent| {
            parent == dir || matches!((fs::canonicalize(parent), fs::canonicalize(dir)), (Ok(a), Ok(b)) if a == b)
        })
    };
    if configured.file_name().is_some_and(|name| name == "active") && same_parent(&profiles) {
        match fs::symlink_metadata(configured) {
            Ok(_) => return Ok(configured.to_owned()),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    } else if !same_parent(&generated) || configured.is_file() {
        return Ok(configured.to_owned());
    }
    generated::latest(&generated)
}
