use super::{BasicFeatureState, SavedBasicFeatures};
use astralia_core::{PlayerId, Vec3, replies::Language};
use astralia_infra::persistence::{AccountRecord, SqliteStore};
use prost::Message;

#[test]
fn language_restart() -> Result<(), Box<dyn std::error::Error>> {
    if astralia_combat::profile::discover_generated_profile_dir().is_none() {
        return Ok(());
    }
    let path = std::env::temp_dir().join(format!("astralia-{}.db", rand::random::<u64>()));
    let player = PlayerId(1);
    let at = Vec3 { x: 0., y: 0., z: 0. };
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
    let mut state = BasicFeatureState::default();
    assert_eq!(state.chat_language, Language::En);
    for code in ["jp", "cn", "en"] {
        let command = format!("/lan {code}");
        let (next, reply) = state.chat_language.select(&command);
        state.chat_language = next;
        state.record_chat(1, 2, 1000, command);
        state.record_chat(2, 1, 1001, reply);
        store.save_basic_features(player, &state.saved().encode_to_vec())?;
        drop(store);
        store = SqliteStore::open(&path)?;
        let raw = store.load_basic_features(player)?.ok_or("")?;
        state = BasicFeatureState::default();
        state.restore(SavedBasicFeatures::decode(&*raw)?);
        assert_eq!(state.chat_language.code(), code);
        assert!(state.chat_history.windows(2).all(|w| w[0].sequence < w[1].sequence));
        assert!(store.load_basic_features(PlayerId(2))?.is_none());
    }
    state.restore(SavedBasicFeatures::default());
    assert_eq!(state.chat_language, Language::En);
    drop(store);
    std::fs::remove_file(path)?;
    Ok(())
}
