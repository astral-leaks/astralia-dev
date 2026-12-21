use astralia_core::MAX_TRANSFORM_COMPONENT;
use astralia_core::{PlayerId, Vec3};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use std::{path::Path, time::Duration};
use thiserror::Error;

const SCHEMA_VERSION: i64 = 6;
const MAX_BASIC_FEATURES_BYTES: usize = 256 * 1024;
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("")]
    Database(#[from] rusqlite::Error),
    #[error("")]
    Schema,
    #[error("")]
    Conflict,
    #[error("")]
    Invalid,
}
pub struct AccountRecord {
    pub player: PlayerId,
    pub token_digest: [u8; 32],
    pub expires_at: u64,
}
pub use astralia_core::domain::PlayerSnapshot;
pub trait AccountRepository {
    fn account(&self, account: &str) -> Result<Option<AccountRecord>, StoreError>;
}
pub trait PlayerRepository {
    fn load_player(&self, player: PlayerId) -> Result<Option<PlayerSnapshot>, StoreError>;
    fn checkpoint(&mut self, snapshot: PlayerSnapshot) -> Result<u64, StoreError>;
}
pub struct SqliteStore {
    connection: Connection,
}

#[derive(Debug, PartialEq, Eq)]
pub struct GachaHistoryRow {
    pub id: i64,
    pub item: u32,
    pub pulled_at_ms: i64,
}

impl SqliteStore {
    fn connect(path: &Path, flags: OpenFlags) -> Result<Connection, StoreError> {
        let connection = Connection::open_with_flags(path, flags)?;
        #[cfg(feature = "protected-distribution")]
        {
            use std::io::Read;
            use zeroize::Zeroizing;
            connection
                .execute_batch("PRAGMA cipher_memory_security=ON; PRAGMA temp_store=MEMORY;")?;
            let enabled: String =
                connection.pragma_query_value(None, "cipher_memory_security", |row| row.get(0))?;
            if enabled != "1" {
                return Err(StoreError::Invalid);
            }
            let mut header = [0_u8; 16];
            let mut f = std::fs::File::open(path).map_err(|_| StoreError::Invalid)?;
            let size = f.metadata().map_err(|_| StoreError::Invalid)?.len();
            if size != 0 {
                f.read_exact(&mut header).map_err(|_| StoreError::Invalid)?;
            }
            if &header != b"SQLite format 3\0" {
                let key = astralia_core::distribution::database_key((size != 0).then_some(&header))
                    .map_err(|_| StoreError::Invalid)?;
                let mut sql = Zeroizing::new(String::with_capacity(key.len() + 16));
                sql.push_str("PRAGMA key=\"");
                sql.push_str(&key);
                sql.push_str("\";");
                connection.execute_batch(&sql)?;
                drop(sql);
                drop(key);
                let _: String =
                    connection.pragma_query_value(None, "cipher_version", |r| r.get(0))?;
            }
        }
        Ok(connection)
    }
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        Self::initialize(Self::connect(path, OpenFlags::default())?, true)
    }
    pub fn read_gacha_history(
        path: &Path,
        player: PlayerId,
        banner_type: u32,
        before: i64,
        after: i64,
        limit: u32,
    ) -> Result<Vec<GachaHistoryRow>, StoreError> {
        let connection = Self::connect(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        connection.busy_timeout(Duration::from_millis(250))?;
        if !Self::initialized(&connection)? {
            return Err(StoreError::Schema);
        }
        let limit = limit.clamp(1, 50);
        let sql = if after > 0 {
            "SELECT id, item, pulled_at_ms FROM gacha_history
             WHERE player = ?1 AND banner_type = ?2 AND id > ?3 ORDER BY id ASC LIMIT ?4"
        } else {
            "SELECT id, item, pulled_at_ms FROM gacha_history
             WHERE player = ?1 AND banner_type = ?2 AND id < ?3 ORDER BY id DESC LIMIT ?4"
        };
        let cursor = if after > 0 {
            after
        } else if before > 0 {
            before
        } else {
            i64::MAX
        };
        let mut query = connection.prepare(sql)?;
        let mut rows = query
            .query_map(params![player.0, banner_type, cursor, limit], |row| {
                Ok(GachaHistoryRow {
                    id: row.get(0)?,
                    item: row.get(1)?,
                    pulled_at_ms: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        if after > 0 {
            rows.reverse();
        }
        Ok(rows)
    }
    pub fn in_memory() -> Result<Self, StoreError> {
        Self::initialize(Connection::open_in_memory()?, false)
    }
    fn initialized(connection: &Connection) -> Result<bool, StoreError> {
        let app: i64 = connection.pragma_query_value(None, "application_id", |r| r.get(0))?;
        let version: i64 = connection.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if app == 0
            && version == 0
            && !connection.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name NOT LIKE 'sqlite_%')",
                [],
                |row| row.get::<_, bool>(0),
            )?
        {
            return Ok(false);
        }
        if app <= 0 || version != SCHEMA_VERSION
            || !connection.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='store_identity')",
                [], |row| row.get::<_, bool>(0),
            )?
            || connection.query_row(
                "SELECT application_id FROM store_identity WHERE singleton=1",
                [], |row| row.get::<_, i64>(0),
            ).optional()? != Some(app)
        {
            return Err(StoreError::Schema);
        }
        Ok(true)
    }
    fn initialize(mut connection: Connection, file: bool) -> Result<Self, StoreError> {
        connection.busy_timeout(Duration::from_millis(250))?;
        let initialized = Self::initialized(&connection)?;
        if file {
            let journal: String =
                connection.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))?;
            if !journal.eq_ignore_ascii_case("wal") {
                return Err(StoreError::Schema);
            }
        }
        connection.pragma_update(None, "synchronous", "FULL")?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        if !initialized {
            let tx =
                connection.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            if !Self::initialized(&tx)? {
                let id = rand::random_range(1..=i32::MAX);
                tx.execute_batch("
                CREATE TABLE store_identity(singleton INTEGER PRIMARY KEY CHECK(singleton=1), application_id INTEGER NOT NULL CHECK(application_id>0));
                CREATE TABLE accounts(account TEXT PRIMARY KEY CHECK(length(account) BETWEEN 1 AND 128), player INTEGER UNIQUE NOT NULL CHECK(player > 0 AND player <= 4294967295), token_digest BLOB NOT NULL CHECK(length(token_digest)=32), expires INTEGER NOT NULL CHECK(expires>=0));
                CREATE TABLE players(player INTEGER PRIMARY KEY REFERENCES accounts(player), revision INTEGER NOT NULL CHECK(revision>=0), scene INTEGER NOT NULL CHECK(scene>0), px REAL NOT NULL, py REAL NOT NULL, pz REAL NOT NULL, rx REAL NOT NULL, ry REAL NOT NULL, rz REAL NOT NULL, roster BLOB);
                CREATE TABLE credentials(player INTEGER PRIMARY KEY REFERENCES accounts(player), username TEXT UNIQUE NOT NULL CHECK(length(username) BETWEEN 1 AND 64), algorithm INTEGER NOT NULL CHECK(algorithm=1), salt BLOB NOT NULL CHECK(length(salt)=16), password_hash BLOB NOT NULL CHECK(length(password_hash)=32), sdk_digest BLOB NOT NULL CHECK(length(sdk_digest)=32), sdk_expires INTEGER NOT NULL CHECK(sdk_expires>=0), combo_id INTEGER UNIQUE NOT NULL CHECK(combo_id BETWEEN 100000000 AND 999999999));
                CREATE TABLE player_basic_features (
                    player INTEGER PRIMARY KEY REFERENCES players(player),
                    data BLOB NOT NULL
                );
                CREATE TABLE gacha_history (
                    id INTEGER PRIMARY KEY,
                    player INTEGER NOT NULL REFERENCES players(player),
                    banner_type INTEGER NOT NULL,
                    schedule INTEGER NOT NULL,
                    item INTEGER NOT NULL,
                    pulled_at_ms INTEGER NOT NULL
                );
                CREATE INDEX gacha_history_by_player
                    ON gacha_history(player, banner_type, id DESC);")?;
                tx.execute("INSERT INTO store_identity VALUES(1, ?1)", [id])?;
                tx.pragma_update(None, "application_id", id)?;
                tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
            }
            tx.commit()?;
        }
        Ok(Self { connection })
    }

    pub fn record_gacha_pull(
        &mut self,
        player: PlayerId,
        banner_type: u32,
        schedule: u32,
        items: &[u32],
        pulled_at_ms: u64,
    ) -> Result<(), StoreError> {
        if items.is_empty() || items.len() > 10 || items.contains(&0) {
            return Err(StoreError::Invalid);
        }
        let pulled_at_ms = i64::try_from(pulled_at_ms).map_err(|_| StoreError::Invalid)?;
        let tx = self.connection.transaction()?;
        {
            let mut insert = tx.prepare(
                "INSERT INTO gacha_history(player, banner_type, schedule, item, pulled_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )?;
            for item in items {
                insert.execute(params![player.0, banner_type, schedule, item, pulled_at_ms])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn load_basic_features(&self, player: PlayerId) -> Result<Option<Vec<u8>>, StoreError> {
        let value: Option<Vec<u8>> = self
            .connection
            .query_row(
                "SELECT data FROM player_basic_features WHERE player=?1",
                [player.0],
                |row| row.get(0),
            )
            .optional()?;
        if value
            .as_ref()
            .is_some_and(|bytes| bytes.len() > MAX_BASIC_FEATURES_BYTES)
        {
            return Err(StoreError::Invalid);
        }
        Ok(value)
    }

    pub fn save_basic_features(&self, player: PlayerId, data: &[u8]) -> Result<(), StoreError> {
        if data.len() > MAX_BASIC_FEATURES_BYTES {
            return Err(StoreError::Invalid);
        }
        self.connection.execute(
            "INSERT INTO player_basic_features(player, data) VALUES(?1, ?2)
             ON CONFLICT(player) DO UPDATE SET data=excluded.data",
            params![player.0, data],
        )?;
        Ok(())
    }
    pub fn create_account(
        &mut self,
        account: &str,
        record: AccountRecord,
        position: Vec3,
        rotation: Vec3,
    ) -> Result<(), StoreError> {
        if account.is_empty()
            || account.len() > 128
            || record.player.0 == 0
            || record.expires_at > i64::MAX as u64
            || !position.within_bounds(MAX_TRANSFORM_COMPONENT)
            || !rotation.within_bounds(MAX_TRANSFORM_COMPONENT)
        {
            return Err(StoreError::Invalid);
        }
        let transaction = self.connection.transaction()?;
        transaction.execute(
            "INSERT INTO accounts VALUES(?1,?2,?3,?4)",
            params![
                account,
                record.player.0,
                record.token_digest.as_slice(),
                record.expires_at as i64
            ],
        )?;
        transaction.execute(
            "INSERT INTO players(player,revision,scene,px,py,pz,rx,ry,rz) VALUES(?1,0,3,?2,?3,?4,?5,?6,?7)",
            params![
                record.player.0,
                position.x,
                position.y,
                position.z,
                rotation.x,
                rotation.y,
                rotation.z
            ],
        )?;
        transaction.commit()?;
        Ok(())
    }
}
impl AccountRepository for SqliteStore {
    fn account(&self, account: &str) -> Result<Option<AccountRecord>, StoreError> {
        Ok(self
            .connection
            .query_row(
                "SELECT player,token_digest,expires FROM accounts WHERE account=?1",
                [account],
                |r| {
                    Ok(AccountRecord {
                        player: PlayerId(r.get(0)?),
                        token_digest: r.get(1)?,
                        expires_at: nonnegative(r, 2)?,
                    })
                },
            )
            .optional()?)
    }
}
impl PlayerRepository for SqliteStore {
    fn load_player(&self, player: PlayerId) -> Result<Option<PlayerSnapshot>, StoreError> {
        let snapshot = self
            .connection
            .query_row(
                "SELECT revision,scene,px,py,pz,rx,ry,rz,roster FROM players WHERE player=?1",
                [player.0],
                |r| {
                    Ok(PlayerSnapshot {
                        roster: decode_roster(r.get(8)?)?,
                        player,
                        revision: nonnegative(r, 0)?,
                        scene_id: r.get(1)?,
                        position: Vec3 {
                            x: r.get(2)?,
                            y: r.get(3)?,
                            z: r.get(4)?,
                        },
                        rotation: Vec3 {
                            x: r.get(5)?,
                            y: r.get(6)?,
                            z: r.get(7)?,
                        },
                    })
                },
            )
            .optional()?;
        if snapshot.as_ref().is_some_and(|s| !s.roster.valid()) {
            return Err(StoreError::Invalid);
        }
        Ok(snapshot)
    }
    fn checkpoint(&mut self, s: PlayerSnapshot) -> Result<u64, StoreError> {
        let next = s
            .revision
            .checked_add(1)
            .filter(|v| *v <= i64::MAX as u64)
            .ok_or(StoreError::Invalid)?;
        if !s.roster.valid()
            || s.scene_id == 0
            || !s.position.within_bounds(MAX_TRANSFORM_COMPONENT)
            || !s.rotation.within_bounds(MAX_TRANSFORM_COMPONENT)
        {
            return Err(StoreError::Invalid);
        }
        let n = self.connection.execute("UPDATE players SET revision=?1,scene=?2,px=?3,py=?4,pz=?5,rx=?6,ry=?7,rz=?8,roster=?11 WHERE player=?9 AND revision=?10",params![next as i64,s.scene_id,s.position.x,s.position.y,s.position.z,s.rotation.x,s.rotation.y,s.rotation.z,s.player.0,i64::try_from(s.revision).map_err(|_|StoreError::Invalid)?,encode_roster(s.roster)])?;
        if n != 1 {
            return Err(StoreError::Conflict);
        }
        Ok(next)
    }
}
fn nonnegative(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<u64> {
    let value: i64 = row.get(index)?;
    u64::try_from(value).map_err(|_| rusqlite::Error::IntegralValueOutOfRange(index, value))
}

const STYGIAN_RECORD_BYTES: usize = (6 * 3 + 3 * 4) * 4;

fn encode_roster(p: astralia_core::domain::RosterPolicy) -> Vec<u8> {
    let mut b = vec![
        9,
        u8::from(p.all_owned),
        u8::from(p.maximum),
        p.constellation,
    ];
    for id in p.team {
        b.extend_from_slice(&id.to_le_bytes());
    }
    b.extend_from_slice(&p.team_constellation);
    b.extend_from_slice(&p.selected.to_le_bytes());
    b.extend_from_slice(&(p.overrides.len() as u16).to_le_bytes());
    for (id, c) in p.overrides.iter() {
        b.extend_from_slice(&id.to_le_bytes());
        b.push(*c);
    }
    b.push(u8::from(p.energy_full));
    b.extend_from_slice(&p.costume_id.to_le_bytes());
    b.extend_from_slice(&p.flycloak_id.to_le_bytes());
    b.extend_from_slice(&p.trace_id.to_le_bytes());
    b.extend_from_slice(&p.weapon_id.to_le_bytes());
    b.extend_from_slice(&(p.weapons.len() as u16).to_le_bytes());
    for w in p.weapons.iter() {
        b.extend_from_slice(&w.serial.to_le_bytes());
        b.extend_from_slice(&w.id.to_le_bytes());
        b.push(w.refinement);
        b.push(u8::from(w.maximum));
    }
    b.extend_from_slice(&p.current_team.to_le_bytes());
    for team in p.saved_teams {
        for id in team {
            b.extend_from_slice(&id.to_le_bytes());
        }
    }
    b.push(u8::from(p.all_artifacts_max));
    b.extend_from_slice(&(p.equipment.len() as u16).to_le_bytes());
    for item in p.equipment.iter() {
        for value in [item.avatar, item.slot, item.item] {
            b.extend_from_slice(&value.to_le_bytes());
        }
    }
    for count in p.ore_materials {
        b.extend_from_slice(&count.to_le_bytes());
    }
    {
        let start = b.len();
        b.extend_from_slice(&(p.materials.len() as u16).to_le_bytes());
        for (id, count) in p.materials.iter() {
            b.extend_from_slice(&id.to_le_bytes());
            b.extend_from_slice(&count.to_le_bytes());
        }
        b.extend_from_slice(&(p.shop_purchases.len() as u16).to_le_bytes());
        for (id, count) in p.shop_purchases.iter() {
            b.extend_from_slice(&id.to_le_bytes());
            b.extend_from_slice(&count.to_le_bytes());
        }
        b.extend_from_slice(&((b.len() - start) as u32).to_le_bytes());
        b[0] = 10;
    }
    b.extend_from_slice(&p.selected_ornament.to_le_bytes());
    b.push(u8::from(p.skill_cooldown));
    b.push(match p.protagonist_element {
        None => 0,
        Some(astralia_core::domain::ProtagonistElement::Wind) => 1,
        Some(astralia_core::domain::ProtagonistElement::Rock) => 2,
        Some(astralia_core::domain::ProtagonistElement::Electric) => 3,
        Some(astralia_core::domain::ProtagonistElement::Grass) => 4,
        Some(astralia_core::domain::ProtagonistElement::Water) => 5,
        Some(astralia_core::domain::ProtagonistElement::Fire) => 6,
        Some(astralia_core::domain::ProtagonistElement::Ice) => 7,
    });
    b.extend_from_slice(&p.profile_picture_id.to_le_bytes());
    b.extend_from_slice(&p.profile_frame_id.to_le_bytes());
    b.extend_from_slice(&p.name_card_id.to_le_bytes());
    let start = b.len();
    for rows in [
        &p.avatar_costumes,
        &p.avatar_flycloaks,
        &p.avatar_traces,
        &p.avatar_weapon_skins,
    ] {
        b.extend_from_slice(&(rows.len() as u16).to_le_bytes());
        for (guid, id) in rows.iter() {
            b.extend_from_slice(&guid.to_le_bytes());
            b.extend_from_slice(&id.to_le_bytes());
        }
    }
    b.extend_from_slice(&((b.len() - start) as u32).to_le_bytes());
    b.extend_from_slice(&p.retained_avatar.to_le_bytes());
    b.push(u8::from(p.weapons_cleared));
    b.push(u8::from(p.artifacts_cleared));
    b.push(u8::from(p.all_default_weapons));
    b[0] = 17;
    let start = b.len();
    for n in p.gacha_state {
        b.extend_from_slice(&n.to_le_bytes());
    }
    b.extend_from_slice(&(p.owned_avatars.len() as u16).to_le_bytes());
    for id in p.owned_avatars.iter() {
        b.extend_from_slice(&id.to_le_bytes());
    }
    b.extend_from_slice(&((b.len() - start) as u32).to_le_bytes());
    b[0] = 18;
    let start = b.len();
    for ids in &p.spawn_slots {
        b.extend_from_slice(&(ids.len() as u16).to_le_bytes());
        for id in ids.iter() {
            b.extend_from_slice(&id.to_le_bytes());
        }
    }
    b.extend_from_slice(&((b.len() - start) as u32).to_le_bytes());
    b[0] = 19;
    b.push(u8::from(p.glasses_equipped));
    b[0] = 20;
    b.extend_from_slice(&[p.aq.stage, p.aq.holy_soil, u8::from(p.aq.cleanup)]);
    b[0] = 21;
    for weapon in p.weapons.iter() {
        b.extend_from_slice(&weapon.level.to_le_bytes());
    }
    b.extend_from_slice(&((p.weapons.len() * 2) as u32).to_le_bytes());
    b[0] = 22;
    let start = b.len();
    b.extend_from_slice(&(p.artifact_edits.len() as u32).to_le_bytes());
    for edit in p.artifact_edits.iter() {
        for value in [edit.item, edit.main, edit.rolls.len() as u32] {
            b.extend_from_slice(&value.to_le_bytes());
        }
        for id in &edit.rolls {
            b.extend_from_slice(&id.to_le_bytes());
        }
    }
    b.extend_from_slice(&((b.len() - start) as u32).to_le_bytes());
    b[0] = 22;
    for bits in p.timed_challenge_completed {
        b.extend_from_slice(&bits.to_le_bytes());
    }
    b.extend_from_slice(&8u32.to_le_bytes());
    b[0] = 23;
    let start = b.len();
    b.extend_from_slice(&(p.status_overrides.len() as u32).to_le_bytes());
    for &(avatar, key, bits) in p.status_overrides.iter() {
        b.extend_from_slice(&avatar.to_le_bytes());
        b.extend_from_slice(&key.to_le_bytes());
        b.extend_from_slice(&bits.to_le_bytes());
    }
    b.extend_from_slice(&((b.len() - start) as u32).to_le_bytes());
    b[0] = 24;
    for value in p
        .timed_challenge_best_times
        .into_iter()
        .flatten()
        .chain(p.timed_challenge_teams.into_iter().flatten())
    {
        b.extend_from_slice(&value.to_le_bytes());
    }
    b[0] = 25;
    let start = b.len();
    for edit in p
        .artifact_edits
        .iter()
        .filter(|edit| !edit.exact_subs.is_empty())
    {
        b.extend_from_slice(&edit.item.to_le_bytes());
        b.extend_from_slice(&(edit.exact_subs.len() as u32).to_le_bytes());
        for &(prop, bits) in &edit.exact_subs {
            b.extend_from_slice(&prop.to_le_bytes());
            b.extend_from_slice(&bits.to_le_bytes());
        }
    }
    if b.len() != start {
        b.extend_from_slice(&((b.len() - start) as u32).to_le_bytes());
        b[0] = 26;
    }
    if !p.opened_field_chests.is_empty() {
        let previous = b[0];
        b[0] = 27;
        for &key in &p.opened_field_chests[..] {
            b.extend_from_slice(&key.to_le_bytes());
        }
        b.extend_from_slice(&(p.opened_field_chests.len() as u32).to_le_bytes());
        b.push(previous);
    }
    if !p.field_drops.is_empty() {
        let previous = b[0];
        b[0] = 28;
        for row in p.field_drops.iter() {
            for value in [row.instance, row.scene, row.item, row.count]
                .into_iter()
                .chain(row.position_bits)
            {
                b.extend_from_slice(&value.to_le_bytes());
            }
        }
        b.extend_from_slice(&(p.field_drops.len() as u32).to_le_bytes());
        b.push(previous);
    }
    b
}
fn rows<const N: usize>(bytes: &[u8]) -> impl Iterator<Item = [u32; N]> + '_ {
    let (words, _) = bytes.as_chunks::<4>();
    let (rows, _) = words.as_chunks::<N>();
    rows.iter().map(|row| row.map(u32::from_le_bytes))
}

fn decode_roster(b: Option<Vec<u8>>) -> rusqlite::Result<astralia_core::domain::RosterPolicy> {
    let Some(b) = b else {
        return Ok(Default::default());
    };
    let invalid = || rusqlite::Error::InvalidQuery;
    if b.first() == Some(&28) {
        let end = b.len().checked_sub(5).ok_or_else(invalid)?;
        let count = u32::from_le_bytes(b[end..end + 4].try_into().map_err(|_| invalid())?) as usize;
        let prior = b[end + 4];
        if count == 0 || count > astralia_core::domain::MAX_FIELD_DROPS || !matches!(prior, 25..=27)
        {
            return Err(invalid());
        }
        const DROP_BYTES: usize = 7 * 4;
        let start = end
            .checked_sub(count * DROP_BYTES)
            .filter(|&n| n > 0)
            .ok_or_else(invalid)?;
        let mut base = b[..start].to_vec();
        base[0] = prior;
        let mut roster = decode_roster(Some(base))?;
        roster.field_drops = rows(&b[start..end])
            .map(
                |[instance, scene, item, count, x, y, z]| astralia_core::domain::FieldDrop {
                    instance,
                    scene,
                    item,
                    count,
                    position_bits: [x, y, z],
                },
            )
            .collect::<Vec<_>>()
            .into();
        return if roster.valid() {
            Ok(roster)
        } else {
            Err(invalid())
        };
    }
    if b.first() == Some(&27) {
        let end = b.len().checked_sub(5).ok_or_else(invalid)?;
        let count = u32::from_le_bytes(b[end..end + 4].try_into().map_err(|_| invalid())?) as usize;
        let prior = b[end + 4];
        if count == 0
            || count > astralia_core::domain::MAX_OPENED_FIELD_CHESTS
            || !matches!(prior, 25 | 26)
        {
            return Err(invalid());
        }
        let start = end
            .checked_sub(count * 8)
            .filter(|&n| n > 0)
            .ok_or_else(invalid)?;
        let mut base = b[..start].to_vec();
        base[0] = prior;
        let mut roster = decode_roster(Some(base))?;
        roster.opened_field_chests = b[start..end]
            .chunks_exact(8)
            .map(|row| {
                row.try_into()
                    .map(u64::from_le_bytes)
                    .map_err(|_| invalid())
            })
            .collect::<rusqlite::Result<Vec<_>>>()?
            .into();
        return if roster.valid() {
            Ok(roster)
        } else {
            Err(invalid())
        };
    }
    if b.first() == Some(&26) {
        let size_at = b.len().checked_sub(4).ok_or_else(invalid)?;
        let size = u32::from_le_bytes(b[size_at..].try_into().map_err(|_| invalid())?) as usize;
        let start = size_at
            .checked_sub(size)
            .filter(|&n| n > 0)
            .ok_or_else(invalid)?;
        let mut base = b[..start].to_vec();
        base[0] = 25;
        let mut roster = decode_roster(Some(base))?;
        let mut edits = roster.artifact_edits.to_vec();
        let mut bytes = &b[start..size_at];
        let take = |bytes: &mut &[u8]| {
            let (word, rest) = bytes.split_at_checked(4).ok_or_else(invalid)?;
            *bytes = rest;
            Ok::<_, rusqlite::Error>(u32::from_le_bytes(word.try_into().map_err(|_| invalid())?))
        };
        while !bytes.is_empty() {
            let item = take(&mut bytes)?;
            let count = take(&mut bytes)?;
            let index = edits
                .binary_search_by_key(&item, |edit| edit.item)
                .map_err(|_| invalid())?;
            let edit = &mut edits[index];
            if !(1..=4).contains(&count) || !edit.exact_subs.is_empty() {
                return Err(invalid());
            }
            for _ in 0..count {
                edit.exact_subs.push((take(&mut bytes)?, take(&mut bytes)?));
            }
        }
        roster.artifact_edits = edits.into();
        if !roster.valid() {
            return Err(invalid());
        }
        return Ok(roster);
    }
    if b.first() == Some(&25) {
        let start = b
            .len()
            .checked_sub(STYGIAN_RECORD_BYTES)
            .filter(|&n| n > 0)
            .ok_or_else(invalid)?;
        let mut base = b[..start].to_vec();
        base[0] = 24;
        let mut roster = decode_roster(Some(base))?;
        let values = roster
            .timed_challenge_best_times
            .iter_mut()
            .flatten()
            .chain(roster.timed_challenge_teams.iter_mut().flatten());
        for (value, bytes) in values.zip(b[start..].chunks_exact(4)) {
            *value = u32::from_le_bytes(bytes.try_into().map_err(|_| invalid())?);
        }
        return Ok(roster);
    }
    if b.first() == Some(&24) {
        if b.len() < 9 {
            return Err(invalid());
        }
        let size = u32::from_le_bytes(b[b.len() - 4..].try_into().map_err(|_| invalid())?) as usize;
        let start = b
            .len()
            .checked_sub(size + 4)
            .filter(|n| *n > 0)
            .ok_or_else(invalid)?;
        let mut base = b[..start].to_vec();
        base[0] = 23;
        let mut roster = decode_roster(Some(base))?;
        let mut bytes = &b[start..b.len() - 4];
        if bytes.len() < 4 {
            return Err(invalid());
        }
        let count = u32::from_le_bytes(bytes[..4].try_into().map_err(|_| invalid())?) as usize;
        bytes = &bytes[4..];
        if count > 512 || bytes.len() != count * 12 {
            return Err(invalid());
        }
        let rows: Vec<(u32, u32, u32)> = {
            let mut rows = Vec::with_capacity(count);
            for row in bytes.chunks_exact(12) {
                rows.push((
                    u32::from_le_bytes(row[0..4].try_into().map_err(|_| invalid())?),
                    u32::from_le_bytes(row[4..8].try_into().map_err(|_| invalid())?),
                    u32::from_le_bytes(row[8..12].try_into().map_err(|_| invalid())?),
                ));
            }
            rows
        };
        roster.status_overrides = rows.into();
        if !roster.valid() {
            return Err(invalid());
        }
        return Ok(roster);
    }
    if b.first() == Some(&23) {
        if b.len() < 9 {
            return Err(invalid());
        }
        let size = u32::from_le_bytes(b[b.len() - 4..].try_into().map_err(|_| invalid())?) as usize;
        let start = b
            .len()
            .checked_sub(size + 4)
            .filter(|n| *n > 0)
            .ok_or_else(invalid)?;
        if size != 8 {
            return Err(invalid());
        }
        let timed_challenge_completed: [u32; 2] = [
            u32::from_le_bytes(
                b[start..b.len() - 4][..4]
                    .try_into()
                    .map_err(|_| invalid())?,
            ),
            u32::from_le_bytes(
                b[start..b.len() - 4][4..]
                    .try_into()
                    .map_err(|_| invalid())?,
            ),
        ];
        let mut base = b[..start].to_vec();
        base[0] = 22;
        let mut roster = decode_roster(Some(base))?;
        roster.timed_challenge_completed = timed_challenge_completed;
        if !roster.valid() {
            return Err(invalid());
        }
        return Ok(roster);
    }
    if b.first() == Some(&22) {
        if b.len() < 9 {
            return Err(invalid());
        }
        let size = u32::from_le_bytes(b[b.len() - 4..].try_into().map_err(|_| invalid())?) as usize;
        let start = b
            .len()
            .checked_sub(size + 4)
            .filter(|n| *n > 0)
            .ok_or_else(invalid)?;
        let mut base = b[..start].to_vec();
        base[0] = 21;
        let mut roster = decode_roster(Some(base))?;
        let mut bytes = &b[start..b.len() - 4];
        fn take(bytes: &mut &[u8]) -> rusqlite::Result<u32> {
            if bytes.len() < 4 {
                return Err(rusqlite::Error::InvalidQuery);
            }
            let n = u32::from_le_bytes(
                bytes[..4]
                    .try_into()
                    .map_err(|_| rusqlite::Error::InvalidQuery)?,
            );
            *bytes = &bytes[4..];
            Ok(n)
        }
        let count = take(&mut bytes)? as usize;
        if count > 4352 {
            return Err(invalid());
        }
        let mut edits = Vec::new();
        for _ in 0..count {
            let item = take(&mut bytes)?;
            let main = take(&mut bytes)?;
            let n = take(&mut bytes)? as usize;
            if n > 512 {
                return Err(invalid());
            }
            let mut rolls = Vec::new();
            for _ in 0..n {
                rolls.push(take(&mut bytes)?);
            }
            edits.push(astralia_core::domain::ArtifactEdit {
                item,
                main,
                rolls,
                exact_subs: Vec::new(),
            });
        }
        roster.artifact_edits = edits.into();
        if !bytes.is_empty() || !roster.valid() {
            return Err(invalid());
        }
        return Ok(roster);
    }
    if b.first() == Some(&21) {
        if b.len() < 5 {
            return Err(invalid());
        }
        let size = u32::from_le_bytes(b[b.len() - 4..].try_into().map_err(|_| invalid())?) as usize;
        let start = b
            .len()
            .checked_sub(size + 4)
            .filter(|n| *n > 0)
            .ok_or_else(invalid)?;
        let mut base = b[..start].to_vec();
        base[0] = 20;
        let mut roster = decode_roster(Some(base))?;
        if size != roster.weapons.len() * 2 {
            return Err(invalid());
        }
        let mut weapons = roster.weapons.to_vec();
        for (weapon, raw) in weapons
            .iter_mut()
            .zip(b[start..b.len() - 4].chunks_exact(2))
        {
            weapon.level = u16::from_le_bytes(raw.try_into().map_err(|_| invalid())?);
        }
        roster.weapons = weapons.into();
        if !roster.valid() {
            return Err(invalid());
        }
        return Ok(roster);
    }
    if b.first() == Some(&20) {
        if b.len() < 4 {
            return Err(invalid());
        }
        let tail = &b[b.len() - 3..];
        let aq = astralia_core::domain::aq::AqState {
            stage: tail[0],
            holy_soil: tail[1],
            cleanup: tail[2] == 1,
        };
        if tail[2] > 1 || !aq.valid() {
            return Err(invalid());
        }
        let mut base = b[..b.len() - 3].to_vec();
        base[0] = 19;
        let mut roster = decode_roster(Some(base))?;
        roster.aq = aq;
        return Ok(roster);
    }
    if b.first() == Some(&19) {
        if b.len() < 2 || b[b.len() - 1] > 1 {
            return Err(invalid());
        }
        let equipped = b[b.len() - 1] == 1;
        let mut base = b[..b.len() - 1].to_vec();
        base[0] = 18;
        let mut roster = decode_roster(Some(base))?;
        roster.glasses_equipped = equipped;
        return Ok(roster);
    }
    if b.first() == Some(&18) {
        if b.len() < 15 {
            return Err(invalid());
        }
        let size = u32::from_le_bytes(b[b.len() - 4..].try_into().map_err(|_| invalid())?) as usize;
        let start = b
            .len()
            .checked_sub(size + 4)
            .filter(|n| *n > 0)
            .ok_or_else(invalid)?;
        let mut base = b[..start].to_vec();
        base[0] = 17;
        let mut roster = decode_roster(Some(base))?;
        let mut bytes = &b[start..b.len() - 4];
        for slot in &mut roster.spawn_slots {
            if bytes.len() < 2 {
                return Err(invalid());
            }
            let count = u16::from_le_bytes(bytes[..2].try_into().map_err(|_| invalid())?) as usize;
            bytes = &bytes[2..];
            if count > astralia_core::domain::MAX_WORLD_ENEMIES || bytes.len() < count * 4 {
                return Err(invalid());
            }
            *slot = rows::<1>(&bytes[..count * 4])
                .flatten()
                .collect::<Vec<_>>()
                .into();
            bytes = &bytes[count * 4..];
        }
        if !bytes.is_empty() || !roster.valid() {
            return Err(invalid());
        }
        return Ok(roster);
    }
    if b.first() == Some(&17) {
        if b.len() < 23 {
            return Err(invalid());
        }
        let size = u32::from_le_bytes(b[b.len() - 4..].try_into().map_err(|_| invalid())?) as usize;
        let start = b
            .len()
            .checked_sub(size + 4)
            .filter(|n| *n > 0)
            .ok_or_else(invalid)?;
        if size < 18 {
            return Err(invalid());
        }
        let count = u16::from_le_bytes(
            b[start + 16..start + 18]
                .try_into()
                .map_err(|_| invalid())?,
        ) as usize;
        if count > 256 || size != 18 + 4 * count {
            return Err(invalid());
        }
        let mut base = b[..start].to_vec();
        base[0] = 16;
        let mut roster = decode_roster(Some(base))?;
        for (i, n) in roster.gacha_state.iter_mut().enumerate() {
            *n = u32::from_le_bytes(
                b[start + i * 4..start + i * 4 + 4]
                    .try_into()
                    .map_err(|_| invalid())?,
            );
        }
        roster.owned_avatars = rows::<1>(&b[start + 18..b.len() - 4])
            .flatten()
            .collect::<Vec<_>>()
            .into();
        if !roster.valid() {
            return Err(invalid());
        }
        return Ok(roster);
    }
    if b.first() == Some(&16) {
        if b.len() < 53 || b[b.len() - 3] > 1 || b[b.len() - 2] > 1 || b[b.len() - 1] > 1 {
            return Err(invalid());
        }
        let end = b.len() - 7;
        let retained = u32::from_le_bytes(b[end..end + 4].try_into().map_err(|_| invalid())?);
        let mut base = b[..end].to_vec();
        base[0] = 15;
        let all_owned = base[1];
        if retained != 0 {
            base[1] = 1;
        }
        let mut roster = decode_roster(Some(base))?;
        roster.all_owned = all_owned == 1;
        roster.retained_avatar = retained;
        roster.weapons_cleared = b[end + 4] == 1;
        roster.artifacts_cleared = b[end + 5] == 1;
        roster.all_default_weapons = b[end + 6] == 1;
        if !roster.valid() {
            return Err(invalid());
        }
        return Ok(roster);
    }
    if b.first() == Some(&15) {
        if b.len() < 46 || b.len() > 512 * 1024 {
            return Err(invalid());
        }
        let size = u32::from_le_bytes(b[b.len() - 4..].try_into().map_err(|_| invalid())?) as usize;
        let start = b
            .len()
            .checked_sub(size + 4)
            .filter(|s| *s >= 42)
            .ok_or_else(invalid)?;
        let mut base = b[..start].to_vec();
        base[0] = 14;
        let mut roster = decode_roster(Some(base))?;
        let mut extension = &b[start..b.len() - 4];
        for target in [
            &mut roster.avatar_costumes,
            &mut roster.avatar_flycloaks,
            &mut roster.avatar_traces,
            &mut roster.avatar_weapon_skins,
        ] {
            if extension.len() < 2 {
                return Err(invalid());
            }
            let count =
                u16::from_le_bytes(extension[..2].try_into().map_err(|_| invalid())?) as usize;
            extension = &extension[2..];
            if count > 4096 || extension.len() < count * 12 {
                return Err(invalid());
            }
            *target = extension[..count * 12]
                .chunks_exact(12)
                .map(|row| {
                    (
                        u64::from_le_bytes([
                            row[0], row[1], row[2], row[3], row[4], row[5], row[6], row[7],
                        ]),
                        u32::from_le_bytes([row[8], row[9], row[10], row[11]]),
                    )
                })
                .collect::<Vec<_>>()
                .into();
            extension = &extension[count * 12..];
        }
        if !extension.is_empty() || !roster.valid() {
            return Err(invalid());
        }
        return Ok(roster);
    }
    if b.first() == Some(&14) {
        if b.len() < 42 {
            return Err(invalid());
        }
        let end = b.len();
        let picture = u32::from_le_bytes(b[end - 12..end - 8].try_into().map_err(|_| invalid())?);
        let frame = u32::from_le_bytes(b[end - 8..end - 4].try_into().map_err(|_| invalid())?);
        let namecard = u32::from_le_bytes(b[end - 4..end].try_into().map_err(|_| invalid())?);
        let mut base = b[..end - 12].to_vec();
        base[0] = 13;
        let mut roster = decode_roster(Some(base))?;
        roster.profile_picture_id = picture;
        roster.profile_frame_id = frame;
        roster.name_card_id = namecard;
        if !roster.valid() {
            return Err(invalid());
        }
        return Ok(roster);
    }
    if b.first() == Some(&13) {
        if b.len() < 30 || b[b.len() - 1] > 7 {
            return Err(invalid());
        }
        let element = match b[b.len() - 1] {
            0 => None,
            1 => Some(astralia_core::domain::ProtagonistElement::Wind),
            2 => Some(astralia_core::domain::ProtagonistElement::Rock),
            3 => Some(astralia_core::domain::ProtagonistElement::Electric),
            4 => Some(astralia_core::domain::ProtagonistElement::Grass),
            5 => Some(astralia_core::domain::ProtagonistElement::Water),
            6 => Some(astralia_core::domain::ProtagonistElement::Fire),
            7 => Some(astralia_core::domain::ProtagonistElement::Ice),
            _ => return Err(invalid()),
        };
        let mut base = b[..b.len() - 1].to_vec();
        base[0] = 12;
        let mut roster = decode_roster(Some(base))?;
        roster.protagonist_element = element;
        if !roster.valid() {
            return Err(invalid());
        }
        return Ok(roster);
    }
    if b.first() == Some(&12) {
        if b.len() < 29 || b[b.len() - 1] > 1 {
            return Err(invalid());
        }
        let enabled = b[b.len() - 1] != 0;
        let mut base = b[..b.len() - 1].to_vec();
        base[0] = 11;
        let mut roster = decode_roster(Some(base))?;
        roster.skill_cooldown = enabled;
        if !roster.valid() {
            return Err(invalid());
        }
        return Ok(roster);
    }
    if b.first() == Some(&11) {
        if b.len() < 28 {
            return Err(invalid());
        }
        let end = b.len() - 4;
        let ornament = u32::from_le_bytes(b[end..].try_into().map_err(|_| invalid())?);
        let mut base = b[..end].to_vec();
        base[0] = 10;
        let mut roster = decode_roster(Some(base))?;
        roster.selected_ornament = ornament;
        if !roster.valid() {
            return Err(invalid());
        }
        return Ok(roster);
    }
    if b.first() == Some(&10) {
        if b.len() < 28 || b.len() > 256 * 1024 {
            return Err(invalid());
        }
        let size = u32::from_le_bytes(b[b.len() - 4..].try_into().map_err(|_| invalid())?) as usize;
        let start = b
            .len()
            .checked_sub(size + 4)
            .filter(|s| *s >= 24)
            .ok_or_else(invalid)?;
        let mut base = b[..start].to_vec();
        base[0] = 9;
        let mut roster = decode_roster(Some(base))?;
        let mut extension = &b[start..b.len() - 4];
        let mut read_rows = |limit: usize| -> rusqlite::Result<std::sync::Arc<[(u32, u32)]>> {
            if extension.len() < 2 {
                return Err(invalid());
            }
            let count =
                u16::from_le_bytes(extension[..2].try_into().map_err(|_| invalid())?) as usize;
            extension = &extension[2..];
            if count > limit || extension.len() < count * 8 {
                return Err(invalid());
            }
            let rows: Vec<_> = rows(&extension[..count * 8])
                .map(|[id, count]| (id, count))
                .collect();
            extension = &extension[count * 8..];
            Ok(rows.into())
        };
        roster.materials = read_rows(16384)?;
        roster.shop_purchases = read_rows(8192)?;
        if roster
            .materials
            .iter()
            .any(|(id, n)| *id == astralia_core::profile::current().ornament.item && *n > 0)
        {
            roster.selected_ornament = astralia_core::profile::current().ornament.special;
        }
        if !extension.is_empty() || !roster.valid() {
            return Err(invalid());
        }
        return Ok(roster);
    }
    if b.len() < 24
        || b.len() > 64 * 1024
        || ![1, 2, 3, 4, 5, 6, 7, 8, 9].contains(&b[0])
        || b[1] > 1
        || b[2] > 1
    {
        return Err(invalid());
    }
    let mut p = astralia_core::domain::RosterPolicy {
        all_owned: b[1] == 1,
        maximum: b[2] == 1,
        constellation: b[3],
        ..Default::default()
    };
    for i in 0..4 {
        p.team[i] = u32::from_le_bytes(b[4 + i * 4..8 + i * 4].try_into().map_err(|_| invalid())?);
        p.team_constellation[i] = b[20 + i];
    }
    let mut offset = 24;
    if b[0] >= 2 {
        if b.len() < 30 {
            return Err(invalid());
        }
        p.selected = u32::from_le_bytes(b[24..28].try_into().map_err(|_| invalid())?);
        let count = usize::from(u16::from_le_bytes(
            b[28..30].try_into().map_err(|_| invalid())?,
        ));
        if count > 256 || b.len() < 30 + count * 5 {
            return Err(invalid());
        }
        p.overrides = b[30..30 + count * 5]
            .chunks_exact(5)
            .map(|r| {
                Ok((
                    u32::from_le_bytes(r[..4].try_into().map_err(|_| invalid())?),
                    r[4],
                ))
            })
            .collect::<rusqlite::Result<Vec<_>>>()?
            .into();
        offset = 30 + count * 5;
        if b[0] == 2 && b.len() != offset {
            return Err(invalid());
        }
    } else if b.len() != 24 {
        return Err(invalid());
    }
    if b[0] >= 3 {
        if b.len() < offset + 17 || (b[0] == 3 && b.len() != offset + 17) || b[offset] > 1 {
            return Err(invalid());
        }
        p.energy_full = b[offset] == 1;
        p.costume_id = u32::from_le_bytes(
            b[offset + 1..offset + 5]
                .try_into()
                .map_err(|_| invalid())?,
        );
        p.flycloak_id = u32::from_le_bytes(
            b[offset + 5..offset + 9]
                .try_into()
                .map_err(|_| invalid())?,
        );
        p.trace_id = u32::from_le_bytes(
            b[offset + 9..offset + 13]
                .try_into()
                .map_err(|_| invalid())?,
        );
        p.weapon_id = u32::from_le_bytes(
            b[offset + 13..offset + 17]
                .try_into()
                .map_err(|_| invalid())?,
        );
        offset += 17;
    }
    if b[0] >= 4 {
        if b.len() < offset + 2 {
            return Err(invalid());
        }
        let count = usize::from(u16::from_le_bytes(
            b[offset..offset + 2].try_into().map_err(|_| invalid())?,
        ));
        offset += 2;
        if count > astralia_core::domain::MAX_GRANTED_WEAPONS
            || (if b[0] >= 7 {
                b.len() < offset + count * 10 + 71
            } else {
                b.len()
                    != offset
                        + count * 10
                        + if b[0] >= 5 {
                            68 + usize::from(b[0] >= 6)
                        } else {
                            0
                        }
            })
        {
            return Err(invalid());
        }
        p.weapons = b[offset..offset + count * 10]
            .chunks_exact(10)
            .map(|r| {
                if r[9] > 1 {
                    return Err(invalid());
                }
                Ok(astralia_core::domain::WeaponInstance {
                    level: 0,
                    serial: u32::from_le_bytes(r[..4].try_into().map_err(|_| invalid())?),
                    id: u32::from_le_bytes(r[4..8].try_into().map_err(|_| invalid())?),
                    refinement: r[8],
                    maximum: r[9] == 1,
                })
            })
            .collect::<rusqlite::Result<Vec<_>>>()?
            .into();
        offset += count * 10;
    }
    if b[0] >= 5 {
        p.current_team =
            u32::from_le_bytes(b[offset..offset + 4].try_into().map_err(|_| invalid())?);
        offset += 4;
        for team in &mut p.saved_teams {
            for id in team {
                *id = u32::from_le_bytes(b[offset..offset + 4].try_into().map_err(|_| invalid())?);
                offset += 4;
            }
        }
    } else {
        p.saved_teams[0] = p.team;
    }
    if b[0] >= 6 {
        if b.get(offset).is_none_or(|v| *v > 1) {
            return Err(invalid());
        }
        p.all_artifacts_max = b[offset] == 1;
        offset += 1;
    }
    if b[0] >= 7 {
        let count = usize::from(u16::from_le_bytes(
            b.get(offset..offset + 2)
                .ok_or_else(invalid)?
                .try_into()
                .map_err(|_| invalid())?,
        ));
        offset += 2;
        if count > 1536
            || b.len()
                != offset
                    + count * 12
                    + if b[0] >= 9 {
                        20
                    } else if b[0] >= 8 {
                        16
                    } else {
                        0
                    }
        {
            return Err(invalid());
        }
        p.equipment = rows(&b[offset..offset + count * 12])
            .map(|[avatar, slot, item]| astralia_core::domain::EquippedItem { avatar, slot, item })
            .collect::<Vec<_>>()
            .into();
    }
    if b[0] >= 8 {
        let slots = if b[0] >= 9 { 5 } else { 4 };
        let start = b.len() - slots * 4;
        for (i, value) in p.ore_materials.iter_mut().take(slots).enumerate() {
            *value = u32::from_le_bytes(
                b[start + i * 4..start + i * 4 + 4]
                    .try_into()
                    .map_err(|_| invalid())?,
            );
        }
    }
    if !p.valid() {
        return Err(invalid());
    }
    Ok(p)
}

pub mod identity {
    use crate::persistence::{SqliteStore, StoreError, nonnegative};
    use astralia_core::MAX_TRANSFORM_COMPONENT;
    use astralia_core::{PlayerId, Vec3};
    use rusqlite::{OptionalExtension, TransactionBehavior, params};

    pub struct PasswordRecord {
        pub algorithm: u8,
        pub salt: [u8; 16],
        pub hash: [u8; 32],
    }
    pub struct Identity {
        pub player: PlayerId,
        pub combo_id: u32,
        pub username: String,
        pub password: PasswordRecord,
        pub sdk_digest: [u8; 32],
        pub sdk_expires: u64,
    }
    pub struct InitialPlayer {
        pub scene_id: u32,
        pub position: Vec3,
        pub rotation: Vec3,
    }
    pub trait IdentityRepository {
        fn identity_by_name(&self, username: &str) -> Result<Option<Identity>, StoreError>;
        fn identity_by_player(&self, player: PlayerId) -> Result<Option<Identity>, StoreError>;
        fn register_identity(
            &mut self,
            username: &str,
            password: PasswordRecord,
            initial: InitialPlayer,
        ) -> Result<PlayerId, StoreError>;
        fn issue_sdk_token(
            &mut self,
            player: PlayerId,
            digest: [u8; 32],
            expires: u64,
        ) -> Result<(), StoreError>;
        fn issue_game_token(
            &mut self,
            player: PlayerId,
            digest: [u8; 32],
            expires: u64,
        ) -> Result<(), StoreError>;
    }
    fn identity(row: &rusqlite::Row<'_>) -> rusqlite::Result<Identity> {
        Ok(Identity {
            player: PlayerId(row.get(0)?),
            username: row.get(1)?,
            password: PasswordRecord {
                algorithm: row.get(2)?,
                salt: row.get(3)?,
                hash: row.get(4)?,
            },
            sdk_digest: row.get(5)?,
            sdk_expires: nonnegative(row, 6)?,
            combo_id: row.get(7)?,
        })
    }
    const FIELDS: &str =
        "player,username,algorithm,salt,password_hash,sdk_digest,sdk_expires,combo_id";
    impl SqliteStore {
        pub fn renumber_identity(
            &mut self,
            username: &str,
            destination: PlayerId,
        ) -> Result<(), StoreError> {
            if destination.0 == 0 {
                return Err(StoreError::Invalid);
            }
            let transaction = self
                .connection
                .transaction_with_behavior(TransactionBehavior::Immediate)?;
            let source: u32 = transaction.query_row(
                "SELECT player FROM credentials WHERE username=?1",
                [username],
                |r| r.get(0),
            )?;
            if source == destination.0 {
                return Ok(());
            }
            transaction.execute_batch("PRAGMA defer_foreign_keys=ON;")?;
            transaction.execute("UPDATE accounts SET account=?1,player=?2,token_digest=zeroblob(32),expires=0 WHERE player=?3",params![destination.0.to_string(),destination.0,source])?;
            transaction.execute(
                "UPDATE players SET player=?1 WHERE player=?2",
                params![destination.0, source],
            )?;
            transaction.execute(
                "UPDATE player_basic_features SET player=?1 WHERE player=?2",
                params![destination.0, source],
            )?;
            transaction.execute("UPDATE credentials SET player=?1,sdk_digest=zeroblob(32),sdk_expires=0 WHERE player=?2",params![destination.0,source])?;
            transaction.commit()?;
            Ok(())
        }
        pub fn retain_identity(
            &mut self,
            player: PlayerId,
            username: &str,
            password: PasswordRecord,
        ) -> Result<(), StoreError> {
            if username.is_empty() || username.len() > 64 || password.algorithm != 1 {
                return Err(StoreError::Invalid);
            }
            let transaction = self
                .connection
                .transaction_with_behavior(TransactionBehavior::Immediate)?;
            let exists: bool = transaction.query_row(
                "SELECT EXISTS(SELECT 1 FROM credentials WHERE player=?1)",
                [player.0],
                |r| r.get(0),
            )?;
            if !exists {
                return Err(StoreError::Invalid);
            }
            transaction.execute("DELETE FROM credentials WHERE player<>?1", [player.0])?;
            transaction.execute(
                "DELETE FROM player_basic_features WHERE player<>?1",
                [player.0],
            )?;
            transaction.execute("DELETE FROM players WHERE player<>?1", [player.0])?;
            transaction.execute("DELETE FROM accounts WHERE player<>?1", [player.0])?;
            transaction.execute("UPDATE credentials SET username=?1,algorithm=?2,salt=?3,password_hash=?4,sdk_digest=zeroblob(32),sdk_expires=0 WHERE player=?5",params![username,password.algorithm,password.salt.as_slice(),password.hash.as_slice(),player.0])?;
            transaction.execute(
                "UPDATE accounts SET token_digest=zeroblob(32),expires=0 WHERE player=?1",
                [player.0],
            )?;
            transaction.commit()?;
            Ok(())
        }
    }
    impl IdentityRepository for SqliteStore {
        fn identity_by_name(&self, username: &str) -> Result<Option<Identity>, StoreError> {
            if username.is_empty() || username.len() > 64 {
                return Err(StoreError::Invalid);
            }
            Ok(self
                .connection
                .query_row(
                    &format!("SELECT {FIELDS} FROM credentials WHERE username=?1"),
                    [username],
                    identity,
                )
                .optional()?)
        }
        fn identity_by_player(&self, player: PlayerId) -> Result<Option<Identity>, StoreError> {
            Ok(self
                .connection
                .query_row(
                    &format!("SELECT {FIELDS} FROM credentials WHERE player=?1"),
                    [player.0],
                    identity,
                )
                .optional()?)
        }
        fn register_identity(
            &mut self,
            username: &str,
            password: PasswordRecord,
            initial: InitialPlayer,
        ) -> Result<PlayerId, StoreError> {
            if username.is_empty()
                || username.len() > 64
                || !username
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.@-".contains(&b))
                || password.algorithm != 1
                || initial.scene_id == 0
                || !initial.position.within_bounds(MAX_TRANSFORM_COMPONENT)
                || !initial.rotation.within_bounds(MAX_TRANSFORM_COMPONENT)
            {
                return Err(StoreError::Invalid);
            }
            let transaction = self
                .connection
                .transaction_with_behavior(TransactionBehavior::Immediate)?;
            let player = loop {
                let id = rand::random_range(10_001..=999_999_999u32);
                if !transaction.query_row(
                    "SELECT EXISTS(SELECT 1 FROM accounts WHERE player=?1)",
                    [id],
                    |row| row.get::<_, bool>(0),
                )? {
                    break PlayerId(id);
                }
            };
            transaction.execute(
                "INSERT INTO accounts VALUES(?1,?2,?3,0)",
                params![player.0.to_string(), player.0, [0u8; 32].as_slice()],
            )?;
            transaction.execute(
            "INSERT INTO players(player,revision,scene,px,py,pz,rx,ry,rz) VALUES(?1,0,?2,?3,?4,?5,?6,?7,?8)",
            params![
                player.0,
                initial.scene_id,
                initial.position.x,
                initial.position.y,
                initial.position.z,
                initial.rotation.x,
                initial.rotation.y,
                initial.rotation.z
            ],
        )?;
            let combo_id = loop {
                let id = rand::random_range(100_000_000..=999_999_999);
                if !transaction.query_row(
                    "SELECT EXISTS(SELECT 1 FROM credentials WHERE combo_id=?1)",
                    [id],
                    |r| r.get::<_, bool>(0),
                )? {
                    break id;
                }
            };
            transaction.execute(
                "INSERT INTO credentials VALUES(?1,?2,1,?3,?4,?5,0,?6)",
                params![
                    player.0,
                    username,
                    password.salt.as_slice(),
                    password.hash.as_slice(),
                    [0u8; 32].as_slice(),
                    combo_id
                ],
            )?;
            transaction.commit()?;
            Ok(player)
        }
        fn issue_sdk_token(
            &mut self,
            player: PlayerId,
            digest: [u8; 32],
            expires: u64,
        ) -> Result<(), StoreError> {
            let expires = i64::try_from(expires).map_err(|_| StoreError::Invalid)?;
            if expires <= 0 {
                return Err(StoreError::Invalid);
            }
            let count = self.connection.execute(
                "UPDATE credentials SET sdk_digest=?1,sdk_expires=?2 WHERE player=?3",
                params![digest.as_slice(), expires, player.0],
            )?;
            if count != 1 {
                return Err(StoreError::Invalid);
            }
            Ok(())
        }
        fn issue_game_token(
            &mut self,
            player: PlayerId,
            digest: [u8; 32],
            expires: u64,
        ) -> Result<(), StoreError> {
            let expires = i64::try_from(expires).map_err(|_| StoreError::Invalid)?;
            if expires <= 0 {
                return Err(StoreError::Invalid);
            }
            let count = self.connection.execute(
                "UPDATE accounts SET token_digest=?1,expires=?2 WHERE player=?3",
                params![digest.as_slice(), expires, player.0],
            )?;
            if count != 1 {
                return Err(StoreError::Invalid);
            }
            Ok(())
        }
    }
}
