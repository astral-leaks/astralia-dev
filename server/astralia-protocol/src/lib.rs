pub mod canonical;
pub mod resource;
mod wire;
use thiserror::Error;
pub use wire::{catalog, combat, core_types, frame, ugc_search, values, wire_budget, wire_profile};
#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("")]
    Unsupported(u16),
    #[error("")]
    Budget,
    #[error("")]
    Decode(#[from] prost::DecodeError),
    #[error("")]
    InvalidInput,
}

pub use astralia_combat::profile::discover_generated_profiles;

pub fn latest_generated_profile(root: &std::path::Path) -> Option<(std::path::PathBuf, String)> {
    discover_generated_profiles(root).pop()
}
