use crate::persistence::AccountRepository;
use astralia_core::PlayerId;
pub use astralia_core::crypto::WireKey;
use astralia_core::crypto::key_from_seed;
use base64::{Engine, engine::general_purpose::STANDARD};
use openssl::{
    encrypt::{Decrypter, Encrypter},
    hash::MessageDigest,
    pkey::{PKey, Private, Public},
    rsa::Padding,
    sign::Signer,
};
use std::collections::BTreeMap;
use thiserror::Error;
use zeroize::Zeroizing;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("")]
    Denied,
    #[error("")]
    SdkTokenExpired,
    #[error("")]
    Configuration,
    #[error("")]
    Storage,
}
pub struct Exchange {
    pub player: PlayerId,
    pub server_rand_key: String,
    pub signature: String,
    pub key_id: u32,
    pub wire_key: WireKey,
}
pub struct SignedRegion {
    pub content: String,
    pub sign: String,
}
pub const MAX_REGION_BODY: usize = 16 * 1024;
#[derive(Clone, Copy, Debug)]
pub enum RegionEncoding {
    RsaPkcs1,
    SignedPlaintext,
}
pub struct KeyExchange {
    signing: PKey<Private>,
    clients: BTreeMap<u32, PKey<Public>>,
}
impl KeyExchange {
    pub fn from_der(
        signing: &[u8],
        clients: impl IntoIterator<Item = (u32, Vec<u8>)>,
    ) -> Result<Self, AuthError> {
        if openssl::version::number() < 0x3020_0000 || signing.len() > 16_384 {
            return Err(AuthError::Configuration);
        }
        let signing = PKey::private_key_from_der(signing).map_err(|_| AuthError::Configuration)?;
        validate_bits(signing.bits())?;
        if !signing
            .rsa()
            .map_err(|_| AuthError::Configuration)?
            .check_key()
            .map_err(|_| AuthError::Configuration)?
        {
            return Err(AuthError::Configuration);
        }
        let mut keys = BTreeMap::new();
        for (id, der) in clients {
            if id == 0 || keys.len() >= 16 || der.len() > 8192 {
                return Err(AuthError::Configuration);
            }
            let key = PKey::public_key_from_der(&der).map_err(|_| AuthError::Configuration)?;
            validate_bits(key.bits())?;
            key.rsa().map_err(|_| AuthError::Configuration)?;
            if keys.insert(id, key).is_some() {
                return Err(AuthError::Configuration);
            }
        }
        if keys.is_empty() {
            return Err(AuthError::Configuration);
        }
        Ok(Self {
            signing,
            clients: keys,
        })
    }
    pub fn encrypt_region(&self, body: &[u8], key_id: u32) -> Result<SignedRegion, AuthError> {
        if body.is_empty() || body.len() > MAX_REGION_BODY {
            return Err(AuthError::Denied);
        }
        let client = self.clients.get(&key_id).ok_or(AuthError::Denied)?;
        let block = client.size();
        let chunk = block.checked_sub(11).ok_or(AuthError::Configuration)?;
        let mut encrypt = Encrypter::new(client).map_err(|_| AuthError::Configuration)?;
        encrypt
            .set_rsa_padding(Padding::PKCS1)
            .map_err(|_| AuthError::Configuration)?;
        let mut encrypted = Vec::with_capacity(body.len().div_ceil(chunk) * block);
        let mut buffer = vec![0; block];
        for plain in body.chunks(chunk) {
            let len = encrypt
                .encrypt(plain, &mut buffer)
                .map_err(|_| AuthError::Configuration)?;
            encrypted.extend_from_slice(&buffer[..len]);
        }
        let mut signer = Signer::new(MessageDigest::sha256(), &self.signing)
            .map_err(|_| AuthError::Configuration)?;
        signer
            .set_rsa_padding(Padding::PKCS1)
            .map_err(|_| AuthError::Configuration)?;
        let signature = signer
            .sign_oneshot_to_vec(body)
            .map_err(|_| AuthError::Configuration)?;
        Ok(SignedRegion {
            content: STANDARD.encode(encrypted),
            sign: STANDARD.encode(signature),
        })
    }
    pub fn signed_plain_region(&self, body: &[u8], key_id: u32) -> Result<SignedRegion, AuthError> {
        if body.is_empty() || body.len() > MAX_REGION_BODY || !self.clients.contains_key(&key_id) {
            return Err(AuthError::Denied);
        }
        let mut signer = Signer::new(MessageDigest::sha256(), &self.signing)
            .map_err(|_| AuthError::Configuration)?;
        signer
            .set_rsa_padding(Padding::PKCS1)
            .map_err(|_| AuthError::Configuration)?;
        Ok(SignedRegion {
            content: STANDARD.encode(body),
            sign: STANDARD.encode(
                signer
                    .sign_oneshot_to_vec(body)
                    .map_err(|_| AuthError::Configuration)?,
            ),
        })
    }
    pub fn exchange<R: AccountRepository>(
        &self,
        repository: &R,
        account: &str,
        token: &str,
        encrypted_seed: &str,
        key_id: u32,
        now_seconds: u64,
    ) -> Result<Exchange, AuthError> {
        if account.is_empty()
            || account.len() > 128
            || token.len() < 32
            || token.len() > 512
            || encrypted_seed.len() > 1024
        {
            return Err(AuthError::Denied);
        }
        let record = repository
            .account(account)
            .map_err(|_| AuthError::Storage)?;
        let digest = token_digest(token);
        let expected = record.as_ref().map_or([0; 32], |v| v.token_digest);
        let matches = openssl::memcmp::eq(&digest, &expected);
        let record = record
            .filter(|r| matches && r.expires_at > now_seconds)
            .ok_or(AuthError::Denied)?;
        let client = self.clients.get(&key_id).ok_or(AuthError::Denied)?;
        let encrypted = STANDARD
            .decode(encrypted_seed)
            .map_err(|_| AuthError::Denied)?;
        if encrypted.len() != self.signing.size() {
            return Err(AuthError::Denied);
        }
        let mut decrypt = Decrypter::new(&self.signing).map_err(|_| AuthError::Configuration)?;
        decrypt
            .set_rsa_padding(Padding::PKCS1)
            .map_err(|_| AuthError::Configuration)?;
        let mut plaintext = Zeroizing::new(vec![
            0;
            decrypt
                .decrypt_len(&encrypted)
                .map_err(|_| AuthError::Denied)?
        ]);
        let length = decrypt
            .decrypt(&encrypted, &mut plaintext)
            .map_err(|_| AuthError::Denied)?;
        if length != 8 {
            return Err(AuthError::Denied);
        }
        let client_seed =
            u64::from_be_bytes(plaintext[..8].try_into().map_err(|_| AuthError::Denied)?);
        let mut random = Zeroizing::new([0u8; 8]);
        openssl::rand::rand_bytes(random.as_mut()).map_err(|_| AuthError::Configuration)?;
        let server_seed = u64::from_be_bytes(*random);
        let combined = Zeroizing::new((server_seed ^ client_seed).to_be_bytes());
        let mut encrypt = Encrypter::new(client).map_err(|_| AuthError::Configuration)?;
        encrypt
            .set_rsa_padding(Padding::PKCS1)
            .map_err(|_| AuthError::Configuration)?;
        let mut response = vec![
            0;
            encrypt
                .encrypt_len(combined.as_ref())
                .map_err(|_| AuthError::Configuration)?
        ];
        let len = encrypt
            .encrypt(combined.as_ref(), &mut response)
            .map_err(|_| AuthError::Configuration)?;
        response.truncate(len);
        let mut signer = Signer::new(MessageDigest::sha256(), &self.signing)
            .map_err(|_| AuthError::Configuration)?;
        signer
            .set_rsa_padding(Padding::PKCS1)
            .map_err(|_| AuthError::Configuration)?;
        let signature = signer
            .sign_oneshot_to_vec(combined.as_ref())
            .map_err(|_| AuthError::Configuration)?;
        Ok(Exchange {
            player: record.player,
            server_rand_key: STANDARD.encode(response),
            signature: STANDARD.encode(signature),
            key_id,
            wire_key: WireKey::new(key_from_seed(server_seed)),
        })
    }
}
fn validate_bits(bits: u32) -> Result<(), AuthError> {
    if !(2048..=4096).contains(&bits) {
        return Err(AuthError::Configuration);
    }
    Ok(())
}
pub fn token_digest(token: &str) -> [u8; 32] {
    openssl::sha::sha256(token.as_bytes())
}
pub fn new_token() -> Result<String, AuthError> {
    let mut bytes = Zeroizing::new([0; 32]);
    openssl::rand::rand_bytes(bytes.as_mut()).map_err(|_| AuthError::Configuration)?;
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes.as_ref()))
}
pub struct Request {
    pub session: astralia_core::SessionKey,
    pub account: String,
    pub token: Zeroizing<String>,
    pub client_rand_key: String,
    pub key_id: u32,
    pub now_seconds: u64,
}

pub mod credential {
    use crate::auth::AuthError;
    use base64::{Engine, engine::general_purpose::STANDARD};
    use openssl::{
        encrypt::Decrypter,
        hash::MessageDigest,
        pkey::{PKey, Private},
        rsa::Padding,
    };
    use zeroize::Zeroizing;
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Encoding {
        Plain,
        Base64Utf8,
        RsaPkcs1,
        RsaOaepSha1,
    }
    pub struct CredentialKey {
        key: PKey<Private>,
    }
    impl CredentialKey {
        pub fn from_der(der: &[u8]) -> Result<Self, AuthError> {
            if openssl::version::number() < 0x3020_0000 || der.len() > 16384 {
                return Err(AuthError::Configuration);
            }
            let key = PKey::private_key_from_der(der).map_err(|_| AuthError::Configuration)?;
            if !(2048..=4096).contains(&key.bits())
                || !key
                    .rsa()
                    .map_err(|_| AuthError::Configuration)?
                    .check_key()
                    .map_err(|_| AuthError::Configuration)?
            {
                return Err(AuthError::Configuration);
            }
            Ok(Self { key })
        }
    }
    pub fn decode(
        key: Option<&CredentialKey>,
        value: &str,
        encoding: Encoding,
        max: usize,
    ) -> Result<Zeroizing<String>, AuthError> {
        if value.is_empty() || value.len() > 1024 || max == 0 || max > 256 {
            return Err(AuthError::Denied);
        }
        let mut output = match encoding {
            Encoding::Plain => Zeroizing::new(value.as_bytes().to_vec()),
            Encoding::Base64Utf8 => {
                Zeroizing::new(STANDARD.decode(value).map_err(|_| AuthError::Denied)?)
            }
            Encoding::RsaPkcs1 | Encoding::RsaOaepSha1 => {
                let key = key.ok_or(AuthError::Configuration)?;
                let encrypted = STANDARD.decode(value).map_err(|_| AuthError::Denied)?;
                if encrypted.len() != key.key.size() {
                    return Err(AuthError::Denied);
                }
                let mut decrypt = Decrypter::new(&key.key).map_err(|_| AuthError::Configuration)?;
                decrypt
                    .set_rsa_padding(if encoding == Encoding::RsaPkcs1 {
                        Padding::PKCS1
                    } else {
                        Padding::PKCS1_OAEP
                    })
                    .map_err(|_| AuthError::Configuration)?;
                if encoding == Encoding::RsaOaepSha1 {
                    decrypt
                        .set_rsa_oaep_md(MessageDigest::sha1())
                        .map_err(|_| AuthError::Configuration)?;
                    decrypt
                        .set_rsa_mgf1_md(MessageDigest::sha1())
                        .map_err(|_| AuthError::Configuration)?;
                }
                let mut plain = Zeroizing::new(vec![
                    0;
                    decrypt
                        .decrypt_len(&encrypted)
                        .map_err(|_| AuthError::Denied)?
                ]);
                let len = decrypt
                    .decrypt(&encrypted, &mut plain)
                    .map_err(|_| AuthError::Denied)?;
                plain.truncate(len);
                plain
            }
        };
        if output.is_empty() || output.len() > max || output.contains(&0) {
            return Err(AuthError::Denied);
        }
        Ok(Zeroizing::new(
            String::from_utf8(std::mem::take(&mut *output)).map_err(|_| AuthError::Denied)?,
        ))
    }
}

pub mod sdk {
    use crate::auth::{AuthError, new_token, token_digest};
    use crate::persistence::identity::{
        Identity, IdentityRepository, InitialPlayer, PasswordRecord,
    };
    use argon2::{Algorithm, Argon2, Params, Version};
    use astralia_core::PlayerId;
    use zeroize::Zeroizing;
    const SDK_LIFETIME: u64 = 30 * 24 * 60 * 60;
    const GAME_LIFETIME: u64 = 60 * 60;
    const PASSWORD_MAX: usize = 256;
    fn kdf(password: &str, salt: &[u8; 16]) -> Result<[u8; 32], AuthError> {
        let params = Params::new(19_456, 2, 1, Some(32)).map_err(|_| AuthError::Configuration)?;
        let mut output = [0; 32];
        Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
            .hash_password_into(password.as_bytes(), salt, &mut output)
            .map_err(|_| AuthError::Configuration)?;
        Ok(output)
    }
    fn valid_username(username: &str) -> bool {
        !username.is_empty()
            && username.len() <= 64
            && username
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_.@-".contains(&b))
    }
    pub struct Login {
        pub player: PlayerId,
        pub username: String,
        pub token: Zeroizing<String>,
        pub expires_in: u64,
    }
    pub struct VerifiedToken {
        pub identity: Verified,
        pub token: Zeroizing<String>,
    }
    pub struct Verified {
        pub player: PlayerId,
        pub username: String,
        pub expires_in: u64,
    }
    pub struct Combo {
        pub player: PlayerId,
        pub combo_id: u32,
        pub token: Zeroizing<String>,
    }
    pub fn validate_new_credentials(username: &str, password: &str) -> Result<(), AuthError> {
        if !valid_username(username)
            || password.contains('\0')
            || !(8..=PASSWORD_MAX).contains(&password.len())
        {
            return Err(AuthError::Denied);
        }
        Ok(())
    }
    pub fn create<R: IdentityRepository>(
        repository: &mut R,
        username: &str,
        password: &str,
        initial: InitialPlayer,
    ) -> Result<PlayerId, AuthError> {
        let password = password_record(username, password)?;
        repository
            .register_identity(username, password, initial)
            .map_err(|_| AuthError::Storage)
    }
    pub fn password_record(username: &str, password: &str) -> Result<PasswordRecord, AuthError> {
        validate_new_credentials(username, password)?;
        let mut salt = [0; 16];
        openssl::rand::rand_bytes(&mut salt).map_err(|_| AuthError::Configuration)?;
        let hash = kdf(password, &salt)?;
        Ok(PasswordRecord {
            algorithm: 1,
            salt,
            hash,
        })
    }
    pub fn login<R: IdentityRepository>(
        repository: &mut R,
        username: &str,
        password: &str,
        now: u64,
    ) -> Result<Login, AuthError> {
        if !valid_username(username)
            || password.contains('\0')
            || password.is_empty()
            || password.len() > PASSWORD_MAX
        {
            return Err(AuthError::Denied);
        }
        let record = repository
            .identity_by_name(username)
            .map_err(|_| AuthError::Storage)?;
        let salt = record.as_ref().map_or([0; 16], |r| r.password.salt);
        let actual = Zeroizing::new(kdf(password, &salt)?);
        let expected = record.as_ref().map_or([0; 32], |r| r.password.hash);
        let matches = openssl::memcmp::eq(actual.as_ref(), &expected);
        let record = record
            .filter(|r| matches && r.password.algorithm == 1)
            .ok_or(AuthError::Denied)?;
        let token = Zeroizing::new(new_token()?);
        let expires = now.checked_add(SDK_LIFETIME).ok_or(AuthError::Denied)?;
        repository
            .issue_sdk_token(record.player, token_digest(&token), expires)
            .map_err(|_| AuthError::Storage)?;
        Ok(Login {
            player: record.player,
            username: record.username,
            token,
            expires_in: SDK_LIFETIME,
        })
    }
    fn verify_record<R: IdentityRepository>(
        repository: &R,
        player: PlayerId,
        token: &str,
        now: u64,
    ) -> Result<Identity, AuthError> {
        if !(32..=512).contains(&token.len()) || player.0 == 0 {
            return Err(AuthError::Denied);
        }
        let record = repository
            .identity_by_player(player)
            .map_err(|_| AuthError::Storage)?;
        let expected = record.as_ref().map_or([0; 32], |r| r.sdk_digest);
        let matches = openssl::memcmp::eq(&token_digest(token), &expected);
        let record = record.filter(|_| matches).ok_or(AuthError::Denied)?;
        if record.sdk_expires <= now {
            return Err(AuthError::SdkTokenExpired);
        }
        Ok(record)
    }
    pub fn verify<R: IdentityRepository>(
        repository: &R,
        player: PlayerId,
        token: &str,
        now: u64,
    ) -> Result<Verified, AuthError> {
        let record = verify_record(repository, player, token, now)?;
        Ok(Verified {
            player: record.player,
            username: record.username,
            expires_in: record.sdk_expires - now,
        })
    }
    pub fn combo<R: IdentityRepository>(
        repository: &mut R,
        player: PlayerId,
        token: &str,
        now: u64,
    ) -> Result<Combo, AuthError> {
        let combo_id = verify_record(repository, player, token, now)?.combo_id;
        let token = Zeroizing::new(new_token()?);
        let expires = now.checked_add(GAME_LIFETIME).ok_or(AuthError::Denied)?;
        repository
            .issue_game_token(player, token_digest(&token), expires)
            .map_err(|_| AuthError::Storage)?;
        Ok(Combo {
            player,
            combo_id,
            token,
        })
    }
}

pub mod service {
    use crate::auth::{
        AuthError, Exchange, KeyExchange, Request,
        credential::{CredentialKey, Encoding, decode},
        sdk,
    };
    use crate::persistence::identity::IdentityRepository;
    use crate::persistence::{AccountRepository, PlayerRepository};
    use astralia_core::domain::PlayerSnapshot;
    use astralia_core::{PlayerId, SessionKey};
    use std::collections::BTreeMap;
    use thiserror::Error;
    use tokio::sync::{mpsc, oneshot};
    use zeroize::Zeroizing;

    #[derive(Debug, Error)]
    pub enum ServiceError {
        #[error("")]
        Authentication(#[from] AuthError),
        #[error("")]
        Owned,
        #[error("")]
        Capacity,
        #[error("")]
        Stale,
        #[error("")]
        Storage,
        #[error("")]
        Unreleased,
    }
    pub struct Admission {
        pub exchange: Exchange,
        pub snapshot: PlayerSnapshot,
    }
    #[derive(Clone, Copy)]
    struct Lease {
        session: SessionKey,
        revision: u64,
        active: bool,
    }
    struct Leases {
        capacity: usize,
        players: BTreeMap<u32, Lease>,
    }
    impl Leases {
        fn reserve(
            &mut self,
            session: SessionKey,
            snapshot: PlayerSnapshot,
        ) -> Result<(), ServiceError> {
            if self.players.contains_key(&snapshot.player.0)
                || self.players.values().any(|l| l.session == session)
            {
                return Err(ServiceError::Owned);
            }
            if self.players.len() >= self.capacity {
                return Err(ServiceError::Capacity);
            }
            self.players.insert(
                snapshot.player.0,
                Lease {
                    session,
                    revision: snapshot.revision,
                    active: false,
                },
            );
            Ok(())
        }
        fn get(&self, session: SessionKey, player: PlayerId) -> Result<Lease, ServiceError> {
            self.players
                .get(&player.0)
                .copied()
                .filter(|l| l.session == session)
                .ok_or(ServiceError::Stale)
        }
        fn abort(&mut self, session: SessionKey, player: PlayerId) -> Result<(), ServiceError> {
            if self.get(session, player)?.active {
                return Err(ServiceError::Owned);
            }
            self.players.remove(&player.0);
            Ok(())
        }
    }
    pub struct Service<R> {
        exchange: KeyExchange,
        repository: R,
        leases: Leases,
        credential_key: Option<CredentialKey>,
    }
    impl<R: AccountRepository + PlayerRepository> Service<R> {
        pub fn new(
            exchange: KeyExchange,
            repository: R,
            capacity: usize,
        ) -> Result<Self, ServiceError> {
            if capacity == 0 || capacity > 65_536 {
                return Err(ServiceError::Capacity);
            }
            Ok(Self {
                exchange,
                repository,
                credential_key: None,
                leases: Leases {
                    capacity,
                    players: BTreeMap::new(),
                },
            })
        }
        pub fn with_credential_key(mut self, key: CredentialKey) -> Self {
            self.credential_key = Some(key);
            self
        }
        pub fn authenticate(&mut self, request: &Request) -> Result<Admission, ServiceError> {
            let exchange = self.exchange.exchange(
                &self.repository,
                &request.account,
                &request.token,
                &request.client_rand_key,
                request.key_id,
                request.now_seconds,
            )?;
            let snapshot = self
                .repository
                .load_player(exchange.player)
                .map_err(|_| ServiceError::Storage)?
                .ok_or(ServiceError::Storage)?;
            if snapshot.player != exchange.player {
                return Err(ServiceError::Storage);
            }
            self.leases.reserve(request.session, snapshot.clone())?;
            Ok(Admission { exchange, snapshot })
        }
        pub fn activate(
            &mut self,
            session: SessionKey,
            player: PlayerId,
        ) -> Result<(), ServiceError> {
            self.leases.get(session, player)?;
            let lease = self
                .leases
                .players
                .get_mut(&player.0)
                .ok_or(ServiceError::Stale)?;
            lease.active = true;
            Ok(())
        }
        pub fn abort(&mut self, session: SessionKey, player: PlayerId) -> Result<(), ServiceError> {
            self.leases.abort(session, player)
        }
        pub fn close(
            &mut self,
            session: SessionKey,
            snapshot: PlayerSnapshot,
        ) -> Result<u64, ServiceError> {
            let lease = self.leases.get(session, snapshot.player)?;
            if lease.revision != snapshot.revision {
                return Err(ServiceError::Stale);
            }
            let revision = self
                .repository
                .checkpoint(snapshot.clone())
                .map_err(|_| ServiceError::Storage)?;
            self.leases.players.remove(&snapshot.player.0);
            Ok(revision)
        }
        pub fn checkpoint(
            &mut self,
            session: SessionKey,
            snapshot: PlayerSnapshot,
        ) -> Result<u64, ServiceError> {
            let lease = self.leases.get(session, snapshot.player)?;
            if !lease.active || lease.revision != snapshot.revision {
                return Err(ServiceError::Stale);
            }
            let revision =
                self.repository
                    .checkpoint(snapshot.clone())
                    .map_err(|error| match error {
                        crate::persistence::StoreError::Conflict => ServiceError::Stale,
                        _ => ServiceError::Storage,
                    })?;
            if snapshot.revision.checked_add(1) != Some(revision) {
                return Err(ServiceError::Stale);
            }
            self.leases
                .players
                .get_mut(&snapshot.player.0)
                .ok_or(ServiceError::Stale)?
                .revision = revision;
            Ok(revision)
        }
    }
    pub enum Work {
        Checkpoint {
            session: SessionKey,
            snapshot: PlayerSnapshot,
            reply: oneshot::Sender<Result<u64, ServiceError>>,
        },
        EncryptRegion {
            body: std::sync::Arc<[u8]>,
            key_id: u32,
            encoding: crate::auth::RegionEncoding,
            reply: oneshot::Sender<Result<crate::auth::SignedRegion, AuthError>>,
        },

        PasswordLogin {
            account: Zeroizing<String>,
            password: Zeroizing<String>,
            account_encoding: Encoding,
            password_encoding: Encoding,
            now: u64,
            reply: oneshot::Sender<Result<sdk::Login, AuthError>>,
        },
        VerifySdk {
            player: PlayerId,
            token: Zeroizing<String>,
            now: u64,
            reply: oneshot::Sender<Result<sdk::VerifiedToken, AuthError>>,
        },
        Combo {
            player: PlayerId,
            token: Zeroizing<String>,
            now: u64,
            reply: oneshot::Sender<Result<sdk::Combo, AuthError>>,
        },

        Authenticate {
            request: Request,
            reply: oneshot::Sender<Result<Admission, ServiceError>>,
        },
        CheckTokenExchange {
            request: Request,
            reply: oneshot::Sender<Result<(), AuthError>>,
        },
        Activate {
            session: SessionKey,
            player: PlayerId,
            reply: oneshot::Sender<Result<(), ServiceError>>,
        },
        Abort {
            session: SessionKey,
            player: PlayerId,
            reply: oneshot::Sender<Result<(), ServiceError>>,
        },
        Close {
            session: SessionKey,
            snapshot: PlayerSnapshot,
            reply: oneshot::Sender<Result<u64, ServiceError>>,
        },
    }
    pub fn run<R: AccountRepository + PlayerRepository + IdentityRepository>(
        mut service: Service<R>,
        mut inbox: mpsc::Receiver<Work>,
    ) -> Result<(), ServiceError> {
        while let Some(work) = inbox.blocking_recv() {
            match work {
                Work::EncryptRegion {
                    body,
                    key_id,
                    encoding,
                    reply,
                } => {
                    if !reply.is_closed() {
                        let result = match encoding {
                            crate::auth::RegionEncoding::RsaPkcs1 => {
                                service.exchange.encrypt_region(&body, key_id)
                            }
                            crate::auth::RegionEncoding::SignedPlaintext => {
                                service.exchange.signed_plain_region(&body, key_id)
                            }
                        };
                        let _ = reply.send(result);
                    }
                }
                Work::PasswordLogin {
                    account,
                    password,
                    account_encoding,
                    password_encoding,
                    now,
                    reply,
                } => {
                    if reply.is_closed() {
                        continue;
                    }
                    let result = (|| {
                        let account = decode(
                            service.credential_key.as_ref(),
                            &account,
                            account_encoding,
                            64,
                        )?;
                        let password = decode(
                            service.credential_key.as_ref(),
                            &password,
                            password_encoding,
                            256,
                        )?;
                        sdk::login(&mut service.repository, &account, &password, now)
                    })();
                    let _ = reply.send(result);
                }
                Work::VerifySdk {
                    player,
                    token,
                    now,
                    reply,
                } => {
                    if !reply.is_closed() {
                        let _ = reply.send(
                            sdk::verify(&service.repository, player, &token, now)
                                .map(|identity| sdk::VerifiedToken { identity, token }),
                        );
                    }
                }
                Work::Combo {
                    player,
                    token,
                    now,
                    reply,
                } => {
                    if !reply.is_closed() {
                        let _ =
                            reply.send(sdk::combo(&mut service.repository, player, &token, now));
                    }
                }
                Work::CheckTokenExchange { request, reply } => {
                    if !reply.is_closed() {
                        let result = service.exchange.exchange(
                            &service.repository,
                            &request.account,
                            &request.token,
                            &request.client_rand_key,
                            request.key_id,
                            request.now_seconds,
                        );
                        let _ = reply.send(result.map(|_| ()));
                    }
                }
                Work::Authenticate { request, reply } => {
                    if reply.is_closed() {
                        continue;
                    }
                    let result = service.authenticate(&request);
                    let reserved = result.as_ref().ok().map(|a| a.snapshot.player);
                    if reply.send(result).is_err()
                        && let Some(player) = reserved
                    {
                        service.abort(request.session, player)?;
                    }
                }
                Work::Activate {
                    session,
                    player,
                    reply,
                } => {
                    let _ = reply.send(service.activate(session, player));
                }
                Work::Abort {
                    session,
                    player,
                    reply,
                } => {
                    let _ = reply.send(service.abort(session, player));
                }
                Work::Close {
                    session,
                    snapshot,
                    reply,
                } => {
                    let _ = reply.send(service.close(session, snapshot));
                }
                Work::Checkpoint {
                    session,
                    snapshot,
                    reply,
                } => {
                    let _ = reply.send(service.checkpoint(session, snapshot));
                }
            }
        }
        if !service.leases.players.is_empty() {
            return Err(ServiceError::Unreleased);
        }
        Ok(())
    }
}

pub mod keys {
    use astralia_core::crypto::ec2b;
    use base64::{Engine, engine::general_purpose::STANDARD};
    use openssl::{
        bn::BigNumRef,
        hash::MessageDigest,
        pkey::{PKey, Private, Public},
        rand::rand_bytes,
        rsa::{Padding, Rsa},
        sha::sha256,
        sign::{Signer, Verifier},
    };
    use std::{
        collections::BTreeMap,
        error::Error,
        fs::{self, OpenOptions},
        io::{Read, Write},
        path::Path,
    };
    use zeroize::Zeroizing;
    type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

    #[cfg(windows)]
    fn restrict(output: &Path) -> Result<()> {
        use std::process::Command;
        let system =
            std::path::PathBuf::from(std::env::var_os("SystemRoot").ok_or("")?).join("System32");
        let user = Command::new(system.join("whoami.exe"))
            .args(["/user", "/fo", "csv", "/nh"])
            .output()?;
        let row = String::from_utf8_lossy(&user.stdout);
        let sid = row.trim().rsplit(',').next().ok_or("")?.trim_matches('"');
        if !user.status.success()
            || !sid.starts_with("S-1-")
            || !sid[4..].bytes().all(|b| b.is_ascii_digit() || b == b'-')
        {
            return Err("".into());
        }
        let acl = Command::new(system.join("icacls.exe"))
            .arg(fs::canonicalize(output)?)
            .args(["/inheritance:r", "/grant:r", &format!("*{sid}:(OI)(CI)F")])
            .output()?;
        if !acl.status.success() {
            return Err("".into());
        }
        Ok(())
    }

    pub fn ensure(output: &Path) -> Result<()> {
        let parent = output.parent().ok_or("")?;
        if !parent.as_os_str().is_empty() {
            let mut dir = fs::DirBuilder::new();
            dir.recursive(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                dir.mode(0o700);
            }
            dir.create(parent)?;
            if !fs::symlink_metadata(parent)?.is_dir() {
                return Err("".into());
            }
        }
        match fs::symlink_metadata(output) {
            Ok(meta) if meta.is_dir() => verify(output, true),
            Ok(_) => Err("".into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => generate(output, true, None, 0),
            Err(e) => Err(e.into()),
        }
    }
    pub fn read(path: &Path) -> Result<Zeroizing<Vec<u8>>> {
        let meta = fs::symlink_metadata(path)?;
        if !meta.is_file() || meta.len() > 16_384 {
            return Err("".into());
        }
        let mut bytes = Zeroizing::new(Vec::new());
        fs::File::open(path)?.take(16_385).read_to_end(&mut bytes)?;
        if bytes.len() > 16_384 {
            return Err("".into());
        }
        Ok(bytes)
    }
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    fn new_rsa() -> Result<PKey<Private>> {
        Ok(PKey::from_rsa(Rsa::generate(2048)?)?)
    }
    fn check_public(key: &PKey<Public>) -> Result<()> {
        let rsa = key.rsa()?;
        if rsa.n().num_bits() != 2048 || rsa.e().to_vec() != [1, 0, 1] {
            return Err("".into());
        }
        Ok(())
    }
    fn public(key: &PKey<Private>) -> Result<PKey<Public>> {
        Ok(PKey::public_key_from_der(&key.public_key_to_der()?)?)
    }
    fn xml_integer(n: &BigNumRef) -> String {
        STANDARD.encode(n.to_vec())
    }
    fn sdk_xml(key: &PKey<Private>) -> Result<Vec<u8>> {
        let rsa = key.rsa()?;
        Ok(format!(
            "<RSAKeyValue><Modulus>{}</Modulus><Exponent>{}</Exponent></RSAKeyValue>",
            xml_integer(rsa.n()),
            xml_integer(rsa.e())
        )
        .into_bytes())
    }
    fn adapter_exports(key: &PKey<Private>) -> Result<(Vec<u8>, Vec<u8>)> {
        check_public(&public(key)?)?;
        let der = key.rsa()?.public_key_to_der_pkcs1()?;
        if der.len() != 270 || der[..4] != [0x30, 0x82, 1, 10] || der[265..] != [2, 3, 1, 0, 1] {
            return Err("".into());
        }
        let tail = der[2..].to_vec();
        Ok((der, tail))
    }
    fn verify_rsa(key: &PKey<Private>) -> Result<()> {
        let rsa = key.rsa()?;
        if !rsa.check_key()? {
            return Err("".into());
        }
        let pubkey = public(key)?;
        check_public(&pubkey)?;
        let message = b"keygen-v1";
        let mut signer = Signer::new(MessageDigest::sha256(), key)?;
        signer.set_rsa_padding(Padding::PKCS1)?;
        let signature = signer.sign_oneshot_to_vec(message)?;
        let mut verifier = Verifier::new(MessageDigest::sha256(), &pubkey)?;
        verifier.set_rsa_padding(Padding::PKCS1)?;
        if !verifier.verify_oneshot(&signature, message)? {
            return Err("".into());
        }
        let mut encrypted = vec![0; rsa.size() as usize];
        let mut clear = Zeroizing::new(vec![0; rsa.size() as usize]);
        let n = pubkey
            .rsa()?
            .public_encrypt(message, &mut encrypted, Padding::PKCS1)?;
        let n = rsa.private_decrypt(&encrypted[..n], &mut clear, Padding::PKCS1)?;
        if &clear[..n] != message {
            return Err("".into());
        }
        Ok(())
    }
    pub fn verify_dispatch(seed: &[u8], key: &[u8]) -> Result<()> {
        let expected = Zeroizing::new(ec2b::derive(seed)?);
        if key != expected.as_slice() {
            return Err("".into());
        }
        Ok(())
    }
    pub fn generate(output: &Path, full: bool, client: Option<&Path>, id: u32) -> Result<()> {
        let mut random_key = Zeroizing::new([0; 16]);
        let mut data = Zeroizing::new([0; 2048]);
        rand_bytes(random_key.as_mut())?;
        rand_bytes(data.as_mut())?;
        let seed = Zeroizing::new(ec2b::encode(&random_key, &data));
        let key = Zeroizing::new(ec2b::derive(seed.as_slice())?);
        let mut files: BTreeMap<String, Zeroizing<Vec<u8>>> = BTreeMap::new();
        files.insert("dispatchSeed.bin".into(), Zeroizing::new(seed.to_vec()));
        files.insert("dispatchKey.bin".into(), Zeroizing::new(key.to_vec()));
        if full {
            let signing = new_rsa()?;
            let sdk = new_rsa()?;
            verify_rsa(&signing)?;
            verify_rsa(&sdk)?;
            let (der, tail) = adapter_exports(&signing)?;
            for (name, bytes) in [
                ("SigningKey.der", signing.private_key_to_pkcs8()?),
                ("server-public.der", der),
                ("server_public_key.bin", tail),
                ("sdk-private.der", sdk.private_key_to_pkcs8()?),
                ("sdk-public.der", sdk.public_key_to_der()?),
                ("sdk_public_key.xml", sdk_xml(&sdk)?),
            ] {
                files.insert(name.into(), Zeroizing::new(bytes));
            }
            if let Some(path) = client {
                let bytes = read(path)?;
                let key = PKey::public_key_from_der(&bytes)
                    .or_else(|_| PKey::public_key_from_pem(&bytes))
                    .or_else(|_| Rsa::public_key_from_der_pkcs1(&bytes).and_then(PKey::from_rsa))?;
                check_public(&key)?;
                files.insert(
                    format!("{id}_Pub.der"),
                    Zeroizing::new(key.public_key_to_der()?),
                );
            }
        }
        let fingerprints: BTreeMap<_, _> = files
            .iter()
            .map(|(name, bytes)| {
                (
                    name.clone(),
                    serde_json::json!({"bytes":bytes.len(),"sha256":hex(&sha256(bytes))}),
                )
            })
            .collect();
        let manifest = serde_json::json!({"schema":1,"dispatch_format":"Ec2b","bundle":if full {"full"} else {"dispatch"},"client_key_id":if client.is_some() {Some(id)} else {None},"files":fingerprints});
        files.insert(
            "manifest.json".into(),
            Zeroizing::new(serde_json::to_vec_pretty(&manifest)?),
        );
        let dir = &mut fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            dir.mode(0o700);
        }
        dir.create(output)?;
        let mut created = Vec::with_capacity(files.len());
        let result = (|| -> Result<()> {
            #[cfg(windows)]
            restrict(output)?;
            for (name, bytes) in &files {
                let mut opts = OpenOptions::new();
                opts.write(true).create_new(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    opts.mode(0o600);
                }
                let mut file = opts.open(output.join(name))?;
                created.push(name);
                file.write_all(bytes)?;
                file.sync_all()?;
            }
            verify(output, full)?;
            Ok(())
        })();
        if result.is_err() {
            for name in created {
                let _ = fs::remove_file(output.join(name));
            }
            let _ = fs::remove_dir(output);
        }
        result
    }
    fn check_fingerprint(info: &serde_json::Value, bytes: &[u8]) -> Result<()> {
        if info["bytes"].as_u64() != Some(bytes.len() as u64)
            || info["sha256"].as_str() != Some(hex(&sha256(bytes)).as_str())
        {
            return Err("".into());
        }
        Ok(())
    }
    pub fn verify(directory: &Path, require_full: bool) -> Result<()> {
        let manifest: serde_json::Value =
            serde_json::from_slice(&read(&directory.join("manifest.json"))?)?;
        if manifest["schema"] != 1 || manifest["dispatch_format"] != "Ec2b" {
            return Err("".into());
        }
        let files = manifest["files"].as_object().ok_or("")?;
        let (full, derived) = match manifest["bundle"].as_str() {
            Some("full") => (true, None),
            Some("standard") if manifest["client_key_id"].is_null() => {
                (true, Some(manifest["derived"].as_object().ok_or("")?))
            }
            Some("dispatch") if !require_full => (false, None),
            _ => return Err("".into()),
        };
        let mut expected = vec![
            "dispatchSeed.bin".to_string(),
            "dispatchKey.bin".to_string(),
        ];
        if full {
            expected.extend(["SigningKey.der", "sdk-private.der"].map(str::to_string));
        }
        if full && derived.is_none() {
            expected.extend(
                [
                    "server-public.der",
                    "server_public_key.bin",
                    "sdk-public.der",
                    "sdk_public_key.xml",
                ]
                .map(str::to_string),
            );
        }
        if let Some(id) = manifest["client_key_id"].as_u64() {
            if !full || id == 0 || id > u32::MAX as u64 {
                return Err("".into());
            }
            let name = format!("{id}_Pub.der");
            check_public(&PKey::public_key_from_der(&read(&directory.join(&name))?)?)?;
            expected.push(name);
        }
        if files.len() != expected.len() || expected.iter().any(|name| !files.contains_key(name)) {
            return Err("".into());
        }
        for name in expected {
            let bytes = read(&directory.join(&name))?;
            check_fingerprint(&files[&name], &bytes)?;
        }
        verify_dispatch(
            &read(&directory.join("dispatchSeed.bin"))?,
            &read(&directory.join("dispatchKey.bin"))?,
        )?;
        if full {
            let signing = PKey::private_key_from_pkcs8(&read(&directory.join("SigningKey.der"))?)?;
            let sdk = PKey::private_key_from_pkcs8(&read(&directory.join("sdk-private.der"))?)?;
            verify_rsa(&signing)?;
            verify_rsa(&sdk)?;
            let (der, tail) = adapter_exports(&signing)?;
            let exports = [
                ("server-public.der", der),
                ("server_public_key.bin", tail),
                ("sdk-public.der", sdk.public_key_to_der()?),
                ("sdk_public_key.xml", sdk_xml(&sdk)?),
            ];
            if derived.is_some_and(|entries| entries.len() != exports.len()) {
                return Err("".into());
            }
            for (name, expected) in exports {
                if let Some(entries) = derived {
                    check_fingerprint(entries.get(name).ok_or("")?, &expected)?;
                } else if read(&directory.join(name))?.as_slice() != expected {
                    return Err("".into());
                }
            }
        }
        Ok(())
    }
}
