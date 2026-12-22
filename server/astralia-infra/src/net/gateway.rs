use crate::auth::{credential::Encoding, service::Work};
use astralia_core::PlayerId;
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use hyper::server::conn::http1;
use hyper_util::{
    rt::{TokioIo, TokioTimer},
    service::TowerToHyperService,
};
use openssl::ssl::Ssl;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    net::SocketAddr,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::{
    net::TcpListener,
    sync::{mpsc, watch},
    task::JoinSet,
};
use tokio_openssl::SslStream;
use zeroize::Zeroizing;
const BODY_LIMIT: usize = 16 * 1024;
const MAX_CONNECTIONS: usize = 16;
const CONNECTION_LIFETIME: Duration = Duration::from_secs(15);
const WORK_TIMEOUT: Duration = Duration::from_secs(5);
#[derive(Debug, Default)]
pub struct Metrics {
    pub accepted_connections: u64,
    pub peak_connections: usize,
}
#[derive(Clone)]
pub struct Config {
    pub ma_account_encoding: Encoding,
    pub ma_password_encoding: Encoding,
    pub shield_password_encoding: Encoding,
}
#[derive(Clone)]
pub(crate) struct Gateway {
    sender: mpsc::Sender<Work>,
    config: Config,
    region: Option<discovery::Region>,
    tickets: Option<(&'static str, mpsc::Sender<String>)>,
}
#[derive(Deserialize)]
struct PasswordRequest {
    account: String,
    password: String,
    #[serde(default)]
    is_crypto: bool,
}
#[derive(Deserialize)]
struct VerifyRequest {
    mid: String,
    stoken: String,
}
#[derive(Deserialize)]
struct ShieldVerify {
    uid: String,
    token: String,
}
#[derive(Deserialize)]
struct ComboRequest {
    data: String,
}
#[derive(Deserialize)]
struct ComboData {
    uid: String,
    token: String,
    #[serde(default)]
    guest: bool,
}
fn now() -> Result<u64, ()> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|v| v.as_secs())
        .map_err(|_| ())
}
fn failure() -> Json<Value> {
    Json(json!({"retcode":-201,"message":"","data":null}))
}
fn unavailable() -> Json<Value> {
    Json(json!({"retcode":-1,"message":"","data":null}))
}
fn player(uid: &str) -> Option<PlayerId> {
    if uid.len() > 10 {
        return None;
    }
    uid.parse::<u32>().ok().filter(|v| *v != 0).map(PlayerId)
}
fn user_info(player: PlayerId, username: &str) -> Value {
    json!({"aid":player.0.to_string(),"mid":player.0.to_string(),"account_name":username,"email":username,
        "is_email_verify":1,"area_code":"","mobile":"","safe_area_code":"","safe_mobile":"",
        "realname":"","identity_code":"","rebind_area_code":"","rebind_mobile":"","rebind_mobile_time":"",
        "links":[],"country":"","password_time":"","is_adult":1,"unmasked_email":username,"unmasked_email_type":1})
}
async fn password(gateway: Gateway, body: PasswordRequest, ma: bool) -> Json<Value> {
    let (reply, result) = tokio::sync::oneshot::channel();
    let Ok(now) = now() else {
        return unavailable();
    };
    let work = Work::PasswordLogin {
        account: Zeroizing::new(body.account),
        password: Zeroizing::new(body.password),
        account_encoding: if ma {
            gateway.config.ma_account_encoding
        } else {
            Encoding::Plain
        },
        password_encoding: if ma {
            gateway.config.ma_password_encoding
        } else if body.is_crypto {
            gateway.config.shield_password_encoding
        } else {
            Encoding::Plain
        },
        now,
        reply,
    };
    let result = tokio::time::timeout(WORK_TIMEOUT, async {
        gateway.sender.send(work).await.map_err(|_| ())?;
        result.await.map_err(|_| ())
    })
    .await;
    let login = match result {
        Ok(Ok(Ok(login))) => login,
        Ok(Ok(Err(_))) => return failure(),
        _ => return unavailable(),
    };
    if ma {
        Json(
            json!({"retcode":0,"message":"","data":{"token":{"token_type":1,"token":login.token.as_str(),"expires_in":login.expires_in},
        "user_info":user_info(login.player,&login.username),"ext_user_info":{"guardian_email":"","birth":""},
        "reactivate_action_ticket":"","bind_email_action_ticket":""}}),
        )
    } else {
        shield_response(login.player, &login.username, &login.token)
    }
}
fn shield_response(player: PlayerId, username: &str, token: &str) -> Json<Value> {
    Json(
        json!({"retcode":0,"message":"","data":{"account":{"uid":player.0.to_string(),"token":token,"email":username,
        "name":username,"country":"","mobile":"","is_email_verify":"1","realname":"","identity_card":"","safe_mobile":"","facebook_name":"","google_name":"","twitter_name":"","game_center_name":"","apple_name":"","sony_name":"","tap_name":"","steam_name":""},
        "device_grant_required":false,"realperson_required":false,"safe_moblie_required":false,"realname_operation":"NONE"}}),
    )
}
fn local_session_header(headers: &HeaderMap) -> Result<Option<(String, String)>, ()> {
    let Some(value) = headers.get("x-astralia-local-session") else {
        return Ok(None);
    };
    let value = value.to_str().map_err(|_| ())?;
    let (uid, token) = value.split_once(':').ok_or(())?;
    if player(uid).is_none() || token.len() != 64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(());
    }
    Ok(Some((uid.to_owned(), token.to_owned())))
}
async fn ma_login(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(b): Json<PasswordRequest>,
) -> Json<Value> {
    match local_session_header(&headers) {
        Ok(Some((uid, token))) => {
            return match verify_sdk(g, uid, token).await {
                Ok(v) => Json(json!({"retcode":0,"message":"","data":{
                    "user_info":user_info(v.identity.player,&v.identity.username),
                    "token":{"token_type":1,"token":v.token.as_str(),"expires_in":v.identity.expires_in},
                    "ext_user_info":{"guardian_email":"","birth":""},
                    "reactivate_action_ticket":"","bind_email_action_ticket":""
                }})),
                Err(response) => response,
            };
        }
        Err(()) => return failure(),
        Ok(None) => {}
    }
    password(g, b, true).await
}
async fn shield_login(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(b): Json<PasswordRequest>,
) -> Json<Value> {
    match local_session_header(&headers) {
        Ok(Some((uid, token))) => return verify(g, uid, token, false).await,
        Err(()) => return failure(),
        Ok(None) => {}
    }
    password(g, b, false).await
}
async fn verify_sdk(
    g: Gateway,
    uid: String,
    token: String,
) -> Result<crate::auth::sdk::VerifiedToken, Json<Value>> {
    let Some(player) = player(&uid) else {
        return Err(failure());
    };
    let Ok(now) = now() else {
        return Err(unavailable());
    };
    let token = Zeroizing::new(token);
    let (reply, result) = tokio::sync::oneshot::channel();
    let work = Work::VerifySdk {
        player,
        token,
        now,
        reply,
    };
    let result = tokio::time::timeout(WORK_TIMEOUT, async {
        g.sender.send(work).await.map_err(|_| ())?;
        result.await.map_err(|_| ())
    })
    .await;
    match result {
        Ok(Ok(Ok(v))) => Ok(v),
        Ok(Ok(Err(_))) => Err(failure()),
        _ => Err(unavailable()),
    }
}
async fn verify(g: Gateway, uid: String, token: String, ma: bool) -> Json<Value> {
    let verified = match verify_sdk(g, uid, token).await {
        Ok(verified) => verified,
        Err(response) => return response,
    };
    if ma {
        Json(
            json!({"retcode":0,"message":"","data":{"user_info":user_info(verified.identity.player,&verified.identity.username),
        "tokens":[{"token_type":1,"token":verified.token.as_str()}],"ext_user_info":{"guardian_email":"","birth":""}}}),
        )
    } else {
        shield_response(
            verified.identity.player,
            &verified.identity.username,
            &verified.token,
        )
    }
}
async fn verify_cached(
    g: Gateway,
    headers: &HeaderMap,
    uid: String,
    cached_token: String,
    ma: bool,
) -> Json<Value> {
    match local_session_header(headers) {
        Ok(Some((local_uid, token))) if local_uid == uid => verify(g, local_uid, token, ma).await,
        Ok(_) => verify(g, uid, cached_token, ma).await,
        Err(()) => failure(),
    }
}
async fn ma_verify(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(b): Json<VerifyRequest>,
) -> Json<Value> {
    verify_cached(g, &headers, b.mid, b.stoken, true).await
}
async fn shield_verify(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(b): Json<ShieldVerify>,
) -> Json<Value> {
    verify_cached(g, &headers, b.uid, b.token, false).await
}
async fn combo(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(b): Json<ComboRequest>,
) -> Json<Value> {
    if b.data.len() > 2048 {
        return failure();
    }
    let data = match local_session_header(&headers) {
        Ok(Some((uid, token))) => ComboData {
            uid,
            token,
            guest: false,
        },
        Err(()) => return failure(),
        Ok(None) => match serde_json::from_str::<ComboData>(&b.data) {
            Ok(data) => data,
            Err(_) => return failure(),
        },
    };
    if data.guest {
        return failure();
    }
    let Some(player) = player(&data.uid) else {
        return failure();
    };
    let Ok(now) = now() else {
        return unavailable();
    };
    let (reply, result) = tokio::sync::oneshot::channel();
    let work = Work::Combo {
        player,
        token: Zeroizing::new(data.token),
        now,
        reply,
    };
    let result = tokio::time::timeout(WORK_TIMEOUT, async {
        g.sender.send(work).await.map_err(|_| ())?;
        result.await.map_err(|_| ())
    })
    .await;
    match result {
        Ok(Ok(Ok(c))) => Json(
            json!({"retcode":0,"message":"","data":{"account_type":1,"heartbeat":false,
        "combo_id":c.combo_id.to_string(),"combo_token":c.token.as_str(),"open_id":c.player.0.to_string(),"data":"{\"guest\":false}","fatigue_remind":null}}),
        ),
        Ok(Ok(Err(_))) => failure(),
        _ => unavailable(),
    }
}
async fn security_file() -> Response {
    let Some(path) = std::env::var_os("ASTRALIA_SECURITY_FILE").filter(|p| !p.is_empty()) else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let read = tokio::task::spawn_blocking(move || std::fs::read(path));
    match read.await {
        Ok(Ok(data)) if data.len() <= 1024 * 1024 => (StatusCode::OK, data).into_response(),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, Vec::new()).into_response(),
    }
}
fn router(gateway: Gateway) -> Router {
    let mut router = Router::new();
    for prefix in ["/hk4e_global", "/hk4e_cn"] {
        router = router
            .route(
                &format!("{prefix}/mdk/shield/api/login"),
                post(shield_login),
            )
            .route(
                &format!("{prefix}/mdk/shield/api/verify"),
                post(shield_verify),
            )
            .route(
                &format!("{prefix}/combo/granter/login/v2/login"),
                post(combo),
            )
            .route(
                &format!("{prefix}/account/ma-passport/api/appLoginByPassword"),
                post(ma_login),
            )
            .route(
                &format!("{prefix}/account/ma-passport/token/verifySToken"),
                post(ma_verify),
            );
    }
    ugc::routes(bootstrap::routes(router))
        .route("/query_security_file", get(security_file))
        .route("/query_region_list", get(discovery::list))
        .route("/client-resources/{*path}", get(discovery::resource))
        .route(
            "/query_cur_region/{region}",
            get(discovery::current).head(discovery::availability),
        )
        .route(
            "/dispatch/dispatch/getGateAddress",
            get(discovery::gate_address),
        )
        .route(
            "/account/ma-cn-passport/app/loginByPassword",
            post(ma_login),
        )
        .route(
            "/account/ma-cn-passport/token/verifySToken",
            post(ma_verify),
        )
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .with_state(gateway)
}
pub async fn run(
    listener: TcpListener,
    sender: mpsc::Sender<Work>,
    config: Config,
    shutdown: watch::Receiver<bool>,
) -> std::io::Result<Metrics> {
    run_with_region(listener, sender, config, shutdown, None).await
}
pub async fn run_with_region(
    listener: TcpListener,
    sender: mpsc::Sender<Work>,
    config: Config,
    shutdown: watch::Receiver<bool>,
    region: Option<discovery::Region>,
) -> std::io::Result<Metrics> {
    run_with_profile(listener, sender, config, shutdown, region, None).await
}
pub async fn run_with_profile(
    listener: TcpListener,
    sender: mpsc::Sender<Work>,
    config: Config,
    shutdown: watch::Receiver<bool>,
    region: Option<discovery::Region>,
    tls: Option<tls::Tls>,
) -> std::io::Result<Metrics> {
    run_with_profile_and_routes(
        listener,
        sender,
        config,
        shutdown,
        region,
        tls,
        Router::new(),
    )
    .await
}

pub async fn run_with_profile_and_routes(
    listener: TcpListener,
    sender: mpsc::Sender<Work>,
    config: Config,
    shutdown: watch::Receiver<bool>,
    region: Option<discovery::Region>,
    tls: Option<tls::Tls>,
    routes: Router,
) -> std::io::Result<Metrics> {
    run_with_profile_routes_and_tickets(
        listener, sender, config, shutdown, region, tls, routes, None,
    )
    .await
}

pub async fn run_with_profile_routes_and_tickets(
    listener: TcpListener,
    sender: mpsc::Sender<Work>,
    config: Config,
    mut shutdown: watch::Receiver<bool>,
    region: Option<discovery::Region>,
    tls: Option<tls::Tls>,
    routes: Router,
    tickets: Option<(&'static str, mpsc::Sender<String>)>,
) -> std::io::Result<Metrics> {
    if let Some(region) = &region {
        region.validate()?;
    }
    let bind: SocketAddr = listener.local_addr()?;
    if !bind.ip().is_loopback() {
        return Err(std::io::Error::other(""));
    }
    let router = router(Gateway {
        sender,
        config,
        region,
        tickets,
    })
    .merge(routes);
    let mut connections = JoinSet::new();
    let mut metrics = Metrics::default();
    loop {
        if *shutdown.borrow() {
            break;
        }
        tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break;
                }
            },
            _ = connections.join_next(), if !connections.is_empty() => {},
            accepted = listener.accept(), if connections.len() < MAX_CONNECTIONS => {
                let (socket, _) = accepted?;
                metrics.accepted_connections = metrics.accepted_connections.saturating_add(1);
                metrics.peak_connections = metrics.peak_connections.max(connections.len() + 1);
                let router = router.clone();
                let tls = tls.clone();
                connections.spawn(async move {
                    let mut builder = http1::Builder::new();
                    builder
                        .max_headers(32)
                        .max_buf_size(BODY_LIMIT)
                        .timer(TokioTimer::new())
                        .header_read_timeout(Duration::from_secs(3));
                    if let Some(tls) = tls {
                        let Ok(ssl) = Ssl::new(tls.acceptor.context()) else {
                            return;
                        };
                        let Ok(mut socket) = SslStream::new(ssl, socket) else {
                            return;
                        };
                        if !matches!(
                            tokio::time::timeout(
                                Duration::from_secs(3),
                                std::pin::Pin::new(&mut socket).accept()
                            )
                            .await,
                            Ok(Ok(()))
                        ) {
                            return;
                        }
                        let connection = builder.serve_connection(
                            TokioIo::new(socket),
                            TowerToHyperService::new(router),
                        );
                        let _ = tokio::time::timeout(CONNECTION_LIFETIME, connection).await;
                    } else {
                        let connection = builder.serve_connection(
                            TokioIo::new(socket),
                            TowerToHyperService::new(router),
                        );
                        let _ = tokio::time::timeout(CONNECTION_LIFETIME, connection).await;
                    }
                });
            },
        }
    }
    connections.abort_all();
    while connections.join_next().await.is_some() {}
    Ok(metrics)
}

mod bootstrap {
    use crate::gateway::Gateway;
    use axum::{
        Json, Router,
        body::Bytes,
        extract::{DefaultBodyLimit, State},
        routing::{get, post},
    };
    use serde_json::{Value, json};
    const UPLOAD_LIMIT: usize = 128 * 1024;
    fn success(data: Value) -> Json<Value> {
        Json(json!({"retcode":0,"message":"","data":data}))
    }
    fn account_config() -> Json<Value> {
        success(
            json!({"support_reactivate_account":false,"enable_ps_bind_account":false,"login_mode":"account_login","guest_mode":"close","realperson_mode":"none","safeguard_type":"none","apple_login_enabled":false,"facebook_login_enabled":false,"google_login_enabled":false,"twitter_login_enabled":false}),
        )
    }
    fn load_config(biz: &str) -> Json<Value> {
        success(
            json!({"id":6,"game_key":biz,"client":"PC","identity":"I_IDENTITY","guest":false,"ignore_versions":"","scene":"S_NORMAL","name":"","disable_regist":true,"enable_email_captcha":false,"thirdparty":[],"disable_mmt":true,"server_guest":false,"thirdparty_ignore":{},"enable_ps_bind_account":false,"thirdparty_login_configs":{}}),
        )
    }
    pub(crate) fn routes(mut router: Router<Gateway>) -> Router<Gateway> {
        for biz in ["hk4e_global", "hk4e_cn"] {
            router=router
            .route(&format!("/{biz}/combo/granter/api/compareProtocolVersion"),get(||async {protocol()}).post(|_:Bytes|async {protocol()}))
            .route(&format!("/{biz}/mdk/shield/api/loadConfig"),get(move||async move {load_config(biz)}))
            .route(&format!("/{biz}/account/ma-passport/api/getConfig"),get(||async {account_config()}).post(|_:Bytes|async {account_config()}))
            .route(&format!("/{biz}/mdk/agreement/api/getAgreementInfos"),get(||async {success(json!({"marketing_agreements":[]}))}))
            .route(&format!("/{biz}/combo/granter/api/getConfig"),get(||async {success(json!({"protocol":true,"qr_enabled":false,"announce_url":"","push_alias_type":2,"disable_ysdk_guard":false,"enable_announce_pic_popup":false}))}));
        }
        let mut uploads = Router::new();
        for path in ["/log", "/crash/dataUpload", "/ys_custom/dataUpload"] {
            uploads = uploads.route(path, post(receive_ticket));
        }
        router.merge(uploads.layer(DefaultBodyLimit::max(UPLOAD_LIMIT)))
        .route("/common/h5log/log/batch", post(|| async { Json(json!({"code":0})) }))
        .route("/admin/mi18n/plat_oversea/{bundle}/{file}", get(|path| bundle_version(path, json!({"version":51}))))
        .route("/admin/mi18n/plat_os/{bundle}/{file}", get(|path| bundle_version(path, json!({}))))
        .route("/data_abtest_api/config/experiment/list",post(|_:Bytes|async {Json(json!({"retcode":0,"success":true,"message":"","data":[]}))}))
        .route("/account/risky/api/check",post(|_:Bytes|async {success(json!({"id":"none","action":"ACTION_NONE","geetest":null}))}))
        .route("/combo/box/api/config/sdk/combo",get(||async {success(json!({"vals":{"disable_email_bind_skip":"false","email_bind_remind_interval":"7","email_bind_remind":"false"}}))}))
        .route("/device-fp/api/getExtList",get(||async {success(json!({"ext_list":[],"pkg_list":[]}))}))
        .route("/combo/box/api/config/sw/precache",get(||async {success(json!({}))}))
        .route("/log/sdk/upload",get(||async {Json(json!({"code":0}))}).post(||async {Json(json!({"code":0}))}))
        .route("/sdk/upload",get(||async {Json(json!({"code":0}))}).post(||async {Json(json!({"code":0}))}))
        .route("/sdk/dataUpload",post(||async {Json(json!({"code":0}))}))
    }

    async fn bundle_version(
        axum::extract::Path((bundle, file)): axum::extract::Path<(String, String)>,
        value: Value,
    ) -> Result<Json<Value>, axum::http::StatusCode> {
        if !bundle
            .strip_prefix('m')
            .is_some_and(|id| !id.is_empty() && id.bytes().all(|c| c.is_ascii_digit()))
            || file.strip_suffix("-version.json") != Some(bundle.as_str())
        {
            return Err(axum::http::StatusCode::NOT_FOUND);
        }
        Ok(Json(value))
    }

    fn protocol() -> Json<Value> {
        success(
            json!({"modified":true,"protocol":{"id":0,"app_id":4,"language":"en","user_proto":"","priv_proto":"","major":7,"minimum":0,"create_time":"0","teenager_proto":"","third_proto":""}}),
        )
    }

    async fn receive_ticket(State(gateway): State<Gateway>, body: Bytes) -> Json<Value> {
        if let Some((prefix, sender)) = gateway.tickets
            && !prefix.is_empty()
            && let Ok(value) = serde_json::from_slice::<Value>(&body)
        {
            let rows = value
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_else(|| std::slice::from_ref(&value));
            for row in rows.iter().take(32) {
                let payload = row.get("uploadContent").unwrap_or(row);
                let ticket = [payload, row]
                    .into_iter()
                    .flat_map(|item| [item.get("logStr"), item.get("message")])
                    .flatten()
                    .filter_map(Value::as_str)
                    .find_map(|text| {
                        text.trim()
                            .strip_prefix(prefix)
                            .filter(|s| s.len() == 32 && s.bytes().all(|c| c.is_ascii_hexdigit()))
                    });
                if let Some(ticket) = ticket
                    && sender.try_send(ticket.to_owned()).is_err()
                {
                    break;
                }
            }
        }
        Json(json!({"code":0}))
    }
}

pub mod discovery {
    use crate::auth::service::Work;
    use crate::gateway::{Gateway, WORK_TIMEOUT};
    use axum::{
        Json,
        extract::{Path, Query, State},
        http::StatusCode,
        response::{IntoResponse, Response},
    };
    use serde::Deserialize;
    use std::sync::Arc;

    #[derive(Clone)]
    pub struct Region {
        pub name: Arc<str>,
        pub list: Arc<str>,
        pub body: Arc<[u8]>,
        pub client_build: Arc<str>,
        pub game: std::net::SocketAddr,
        pub resources: Vec<(Arc<str>, axum::body::Bytes)>,
    }
    impl Region {
        pub fn validate(&self) -> std::io::Result<()> {
            if self.name.is_empty()
                || self.name.len() > 32
                || !self
                    .name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                || self.list.is_empty()
                || self.list.len() > 32 * 1024
                || self.body.is_empty()
                || self.body.len() > crate::auth::MAX_REGION_BODY
                || self.client_build.is_empty()
                || self.client_build.len() > 64
                || !self
                    .client_build
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
                || !self.game.ip().is_loopback()
                || self.game.port() == 0
                || self.resources.len() > 8
                || self.resources.iter().any(|(path, body)| {
                    path.len() > 160
                        || !path.starts_with("client/StandaloneWindows64/")
                        || path.contains("..")
                        || body.is_empty()
                        || body.len() > 2 * 1024 * 1024
                })
            {
                return Err(std::io::Error::other(""));
            }
            Ok(())
        }
    }
    pub(crate) async fn resource(
        State(gateway): State<Gateway>,
        Path(path): Path<String>,
    ) -> Response {
        let Some((output, path)) = path.split_once('/') else {
            return StatusCode::NOT_FOUND.into_response();
        };
        if !output.strip_prefix("output_").is_some_and(|version| {
            !version.is_empty() && version.bytes().all(|c| c.is_ascii_digit() || c == b'_')
        }) {
            return StatusCode::NOT_FOUND.into_response();
        }
        gateway
            .region
            .as_ref()
            .and_then(|region| {
                region
                    .resources
                    .iter()
                    .find(|(name, _)| name.as_ref() == path)
            })
            .map_or_else(
                || StatusCode::NOT_FOUND.into_response(),
                |(_, body)| {
                    ([("content-type", "application/octet-stream")], body.clone()).into_response()
                },
            )
    }
    #[derive(Deserialize)]
    pub(crate) struct Request {
        version: String,
        key_id: u32,
        #[serde(default, alias = "dispatchSeed")]
        dispatch_seed: Option<String>,
    }
    fn compatible_build(profile: &str, requested: &str) -> bool {
        if profile == requested {
            return true;
        }
        fn parts(build: &str) -> Option<(u32, u32, u32)> {
            let version = build
                .strip_prefix("CNCBWin")
                .or_else(|| build.strip_prefix("OSCBWin"))?;
            let mut parts = version.split('.');
            let major = parts.next()?.parse().ok()?;
            let minor = parts.next()?.parse().ok()?;
            let patch = parts.next()?.parse().ok()?;
            parts.next().is_none().then_some((major, minor, patch))
        }
        match (parts(profile), parts(requested)) {
            (Some((a, b, c)), Some((x, y, z))) => a == x && b == y && c / 10 == z / 10,
            _ => false,
        }
    }
    pub(crate) async fn list(State(g): State<Gateway>) -> Response {
        match g.region {
            Some(region) => region.list.to_string().into_response(),
            None => StatusCode::NOT_FOUND.into_response(),
        }
    }
    pub(crate) async fn availability(
        State(g): State<Gateway>,
        Path(name): Path<String>,
    ) -> StatusCode {
        match g.region {
            Some(region) if region.name.as_ref() == name => StatusCode::OK,
            _ => StatusCode::NOT_FOUND,
        }
    }
    #[derive(Deserialize)]
    pub(crate) struct GateAddressRequest {
        region: String,
    }
    pub(crate) async fn gate_address(
        State(g): State<Gateway>,
        Query(query): Query<GateAddressRequest>,
    ) -> Response {
        let Some(region) = g.region else {
            return StatusCode::NOT_FOUND.into_response();
        };
        if query.region != region.name.as_ref() {
            return StatusCode::NOT_FOUND.into_response();
        }
        Json(serde_json::json!({
            "retcode": 0,
            "message": "",
            "data": {
                "address_list": [{
                    "ip": region.game.ip().to_string(),
                    "port": region.game.port(),
                }]
            }
        }))
        .into_response()
    }
    pub(crate) async fn current(
        State(g): State<Gateway>,
        Path(name): Path<String>,
        Query(query): Query<Request>,
    ) -> Response {
        let Some(region) = g.region else {
            return StatusCode::NOT_FOUND.into_response();
        };
        if name != region.name.as_ref() {
            return StatusCode::NOT_FOUND.into_response();
        }
        if !compatible_build(region.client_build.as_ref(), &query.version) || query.key_id == 0 {
            return StatusCode::BAD_REQUEST.into_response();
        }
        let (reply, result) = tokio::sync::oneshot::channel();
        let work = Work::EncryptRegion {
            body: region.body.clone(),
            key_id: query.key_id,
            encoding: if query.dispatch_seed.is_some() {
                crate::auth::RegionEncoding::RsaPkcs1
            } else {
                crate::auth::RegionEncoding::SignedPlaintext
            },
            reply,
        };
        match tokio::time::timeout(WORK_TIMEOUT, async {
            g.sender.send(work).await.map_err(|_| ())?;
            result.await.map_err(|_| ())
        })
        .await
        {
            Ok(Ok(Ok(signed))) => {
                Json(serde_json::json!({"content":signed.content,"sign":signed.sign}))
                    .into_response()
            }
            Ok(Ok(Err(_))) => StatusCode::BAD_REQUEST.into_response(),
            _ => StatusCode::SERVICE_UNAVAILABLE.into_response(),
        }
    }
}

pub mod tls {
    use openssl::{
        pkey::PKey,
        ssl::{AlpnError, SslAcceptor, SslMethod, SslVersion, select_next_proto},
        x509::X509,
    };
    use std::sync::Arc;
    #[derive(Clone)]
    pub struct Tls {
        pub(crate) acceptor: Arc<SslAcceptor>,
    }
    impl Tls {
        pub fn from_pem(chain: &[u8], private_key: &[u8]) -> std::io::Result<Self> {
            let invalid = || std::io::Error::other("");
            if chain.is_empty()
                || chain.len() > 64 * 1024
                || private_key.is_empty()
                || private_key.len() > 16 * 1024
            {
                return Err(invalid());
            }
            let certs = X509::stack_from_pem(chain).map_err(|_| invalid())?;
            if certs.is_empty() || certs.len() > 4 {
                return Err(invalid());
            }
            let key = PKey::private_key_from_pem(private_key).map_err(|_| invalid())?;
            let mut builder = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls_server())
                .map_err(|_| invalid())?;
            builder
                .set_min_proto_version(Some(SslVersion::TLS1_2))
                .map_err(|_| invalid())?;
            builder
                .set_certificate(certs.first().ok_or_else(invalid)?)
                .map_err(|_| invalid())?;
            for cert in certs.into_iter().skip(1) {
                builder.add_extra_chain_cert(cert).map_err(|_| invalid())?;
            }
            builder.set_private_key(&key).map_err(|_| invalid())?;
            builder.check_private_key().map_err(|_| invalid())?;
            builder.set_alpn_select_callback(|_, client| {
                select_next_proto(b"\x08http/1.1", client).ok_or(AlpnError::NOACK)
            });
            Ok(Self {
                acceptor: Arc::new(builder.build()),
            })
        }
    }
}

pub mod ugc {
    use crate::auth::{new_token, token_digest};
    use axum::{
        Json, Router,
        body::Bytes,
        extract::{Path, Query},
        http::{StatusCode, header},
        response::{IntoResponse, Response},
        routing::get,
    };
    use serde::Deserialize;
    use std::{
        collections::HashMap,
        sync::{LazyLock, Mutex},
        time::{Duration, Instant},
    };

    use crate::gateway::Gateway;

    pub const API_PATH: &str = "/ugc_gateway";
    pub const TOKEN_PATH: &str = "/ugc_login/v1/client/ugc_token";
    const AUTHKEY_TTL: Duration = Duration::from_secs(300);
    const MAX_KEYS: usize = 4096;
    type AuthKeys = HashMap<[u8; 32], Instant>;
    static KEYS: LazyLock<Mutex<AuthKeys>> = LazyLock::new(Mutex::default);

    pub fn issue_authkey(app: &str) -> Option<String> {
        let key = new_token().ok()?;
        if app == "ugc_login" {
            let mut keys = KEYS.lock().ok()?;
            let now = Instant::now();
            keys.retain(|_, expiry| *expiry > now);
            if keys.len() >= MAX_KEYS {
                return None;
            }
            keys.insert(token_digest(&key), now + AUTHKEY_TTL);
        }
        Some(key)
    }

    fn redeem(key: &str) -> bool {
        let digest = token_digest(key);
        KEYS.lock()
            .ok()
            .and_then(|mut keys| keys.remove(&digest))
            .is_some_and(|expiry| expiry > Instant::now())
    }

    #[derive(Deserialize)]
    struct TokenQuery {
        auth_appid: String,
        authkey: String,
    }

    async fn token(Query(query): Query<TokenQuery>) -> Response {
        if query.auth_appid != "ugc_login" || !redeem(&query.authkey) {
            return StatusCode::UNAUTHORIZED.into_response();
        }
        let Ok(token) = new_token() else {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        };
        (
            [
                ("x-rpc-ugc_login_error_code", "0"),
                ("x-rpc-ugc_hk4e_token", token.as_str()),
                ("x-rpc-ugc_token_expires_in", "3600"),
            ],
            Json(serde_json::json!({"retcode": 0, "message": "", "data": {}})),
        )
            .into_response()
    }

    async fn catalog(Path(operation): Path<String>) -> Response {
        match operation.as_str() {
            "index" | "index_backup" | "list" | "list_backup" | "hot_list" => (
                [(header::CONTENT_TYPE, "application/x-protobuf")],
                Bytes::new(),
            )
                .into_response(),
            _ => StatusCode::NOT_FOUND.into_response(),
        }
    }

    pub(crate) fn routes(router: Router<Gateway>) -> Router<Gateway> {
        router.route(TOKEN_PATH, get(token)).route(
            &format!("{API_PATH}/v1/level_rec/{{operation}}"),
            get(catalog).post(catalog),
        )
    }
}
