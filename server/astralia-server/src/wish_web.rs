use astralia_core::{PlayerId, distribution};
use astralia_infra::persistence::SqliteStore;
use astralia_protocol::canonical::gacha::{self, InfoResponse};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    net::SocketAddr,
    path::{Path as FsPath, PathBuf},
    sync::Arc,
};
use tokio::sync::OnceCell;

const PAGE_PATH: &str = "/wish/web";
const INDEX: &str = "index.html";
const MAX_DOCUMENT: usize = 128 * 1024;
const MAX_ASSET: usize = 16 * 1024 * 1024;

pub(crate) fn clear_links(info: &mut InfoResponse) {
    for banner in &mut info.banners {
        banner.details_url.clear();
        banner.regional_details_url.clear();
        banner.history_url.clear();
        banner.regional_history_url.clear();
    }
}

#[derive(Clone)]
pub(crate) struct WishWeb {
    origin: String,
    database: Arc<PathBuf>,
    signing_key: [u8; 32],
    assets: Arc<PathBuf>,
    page_dir: &'static str,
    fonts: Option<Arc<PathBuf>>,
    document: Arc<OnceCell<String>>,
    display: Arc<DisplayCatalog>,
}

#[derive(Deserialize, Default)]
struct DisplayCatalog {
    #[serde(default)]
    wish_items: BTreeMap<u32, WishItem>,
    #[serde(default)]
    wish_titles: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct WishItem {
    name: String,
    rank: u32,
    avatar: bool,
    #[serde(default)]
    icon: String,
}

#[derive(Deserialize)]
struct Request {
    player: u32,
    schedule: u32,
    kind: u32,
    reward: u32,
    expires: u64,
    token: String,
    gacha_type: Option<u32>,
    end_id: Option<i64>,
    begin_id: Option<i64>,
    size: Option<u32>,
}

impl WishWeb {
    pub(crate) fn new(
        database: PathBuf,
        client_resources: Option<&FsPath>,
        address: SocketAddr,
        secure: bool,
    ) -> Self {
        let scheme = if secure { "https" } else { "http" };
        let display = astralia_protocol::resource::catalogs::read_profile_resource_file("items.json")
            .and_then(|bytes| serde_json::from_slice::<DisplayCatalog>(&bytes).ok())
            .unwrap_or_default();
        #[cfg(feature = "protected-distribution")]
        let assets = PathBuf::from("server/wish-web");
        #[cfg(not(feature = "protected-distribution"))]
        let assets = database.with_file_name("runtime").join("wish-web");
        let page_dir = ["", "web/", "hk4e/event/e20190909gacha-v2/"]
            .into_iter()
            .find(|dir| distribution::is_file(&assets.join(dir).join(INDEX)))
            .unwrap_or_default();

        Self {
            origin: format!("{scheme}://{address}"),
            database: Arc::new(database),
            signing_key: rand::random(),
            assets: Arc::new(assets),
            page_dir,
            fonts: client_resources
                .map(|root| Arc::new(root.join("StreamingAssets/MiHoYoSDKRes/HttpServerResources/font"))),
            document: Arc::new(OnceCell::new()),
            display: Arc::new(display),
        }
    }

    pub(crate) fn routes(&self) -> Router {
        Router::new()
            .route(&format!("{PAGE_PATH}/{INDEX}"), get(document))
            .route(&format!("{PAGE_PATH}/{{*asset}}"), get(page_asset))
            .route("/wish/assets/{*asset}", get(auxiliary_asset))
            .route("/wish/icons/{icon}", get(wish_icon))
            .route("/wish/font/{font}", get(client_font))
            .route("/wish/data/config", get(config))
            .route("/wish/data/log", get(history))
            .route("/wish/data/details", get(details))
            .route("/wish/data/info", get(info))
            .with_state(self.clone())
    }

    fn signature(&self, player: u32, schedule: u32, kind: u32, reward: u32, expires: u64) -> Option<String> {
        use openssl::{hash::MessageDigest, pkey::PKey, sign::Signer};
        let key = PKey::hmac(&self.signing_key).ok()?;
        let mut signer = Signer::new(MessageDigest::sha256(), &key).ok()?;
        for field in [player, schedule, kind, reward] {
            signer.update(&field.to_be_bytes()).ok()?;
        }
        signer.update(&expires.to_be_bytes()).ok()?;
        let signature = signer.sign_to_vec().ok()?;
        use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
        Some(URL_SAFE_NO_PAD.encode(signature))
    }

    fn authorized(&self, request: &Request) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(u64::MAX, |elapsed| elapsed.as_secs());
        request.expires >= now
            && self
                .signature(
                    request.player,
                    request.schedule,
                    request.kind,
                    request.reward,
                    request.expires,
                )
                .is_some_and(|expected| {
                    expected.len() == request.token.len()
                        && openssl::memcmp::eq(expected.as_bytes(), request.token.as_bytes())
                })
    }

    pub(crate) fn add_links(&self, info: &mut InfoResponse, player: u32, now_ms: u64) {
        let timestamp = now_ms / 1000;
        let expires = timestamp + 86_400;
        for banner in &mut info.banners {
            let schedule = banner.schedule;
            let kind = banner.kind;
            let reward = if banner.wish_item_id != 0 {
                gacha::resolve_wish_reward(kind, schedule, banner.wish_item_id)
            } else if banner.uses_featured_pool() && banner.five_stars.len() > 1 {
                0
            } else {
                banner.five_stars.first().copied().unwrap_or_default()
            };
            let Some(token) = self.signature(player, schedule, kind, reward, expires) else {
                continue;
            };
            let url = format!(
                "{}{PAGE_PATH}/{INDEX}?player={player}&schedule={schedule}&kind={kind}&reward={reward}&expires={expires}&token={token}&lang=ja-jp&gacha_id={schedule}&init_type={kind}&gacha_type={kind}&region=local&timestamp={timestamp}&plat_type=pc&device_type=pc&win_mode=fullscreen",
                self.origin
            );
            banner.history_url = format!("{url}#/log");
            banner.regional_history_url = banner.history_url.clone();
            banner.details_url = format!("{url}#/");
            banner.regional_details_url = banner.details_url.clone();
        }
    }

    fn title<'a>(&'a self, banner: &'a gacha::Banner) -> &'a str {
        self.display
            .wish_titles
            .get(&banner.title)
            .or_else(|| self.display.wish_titles.get(category_key(banner.kind)?))
            .map(String::as_str)
            .unwrap_or_default()
    }

    async fn load_document(&self) -> Result<String, &'static str> {
        let bytes = self
            .read_asset(&format!("{}{INDEX}", self.page_dir), MAX_DOCUMENT)
            .await?;
        let document = String::from_utf8(bytes).map_err(|_| "")?;
        if !document.contains("<head>") || !document.contains("id=\"content\"") {
            return Err("");
        }
        let bootstrap = format!(
            "<head><meta name=\"referrer\" content=\"no-referrer\"><base href=\"./\"><script>{}</script>",
            r####"(() => {
    window.Sentry = Object.freeze({
        init() {},
        BrowserTracing: function () {},
        setExtra() {},
        captureException() {},
    });

    const page = new URL(window.location.href);
    const auth = new URLSearchParams();
    for (const name of ["player", "schedule", "kind", "reward", "expires", "token"]) {
        auth.set(name, page.searchParams.get(name) || "");
        page.searchParams.delete(name);
    }
    window.history.replaceState(null, "", page.href);
    const isLocalPage = (url) => new URL(url, document.baseURI).origin === page.origin;
    document.addEventListener("click", event => {
        const link = event.target.closest?.("a[href]");
        if (link && !isLocalPage(link.href) && !link.href.startsWith("uniwebview:")) {
            event.preventDefault();
            event.stopImmediatePropagation();
        }
    }, true);
    const openPage = window.open.bind(window);
    window.open = (url, ...args) => url && isLocalPage(url) ? openPage(url, ...args) : null;
    const api = new Map([
        ["/gacha_info/api/getConfigList", "config"],
        ["/gacha_info/api/getGachaLog", "log"],
        ["/gacha_info/api/getGachaInfo", "info"],
    ]);
    const root = new URL("../", page);
    function localUrl(method, url) {
        const request = new URL(url, document.baseURI);
        const path = request.pathname;
        if (method.toUpperCase() === "GET" && /^https?:$/.test(request.protocol)) {
            const route = api.get(path) ||
                (path.startsWith("/gacha_info/") && path.endsWith(".json") ? "details" : null);
            if (route) {
                const local = new URL("data/" + route, root);
                local.search = auth.toString();
                for (const name of ["gacha_type", "size", "end_id", "begin_id"]) {
                    const value = request.searchParams.get(name);
                    if (value) local.searchParams.set(name, value);
                }
                return local.href;
            }
            if (path.startsWith("/admin/mi18n/") && path.endsWith(".json")) {
                return new URL("assets" + path, root).href;
            }
        }
        if (request.origin !== page.origin) throw new DOMException("", "SecurityError");
        return request.href;
    }
    const open = XMLHttpRequest.prototype.open;
    XMLHttpRequest.prototype.open = function (method, url, ...args) {
        return open.call(this, method, localUrl(method, url), ...args);
    };
    const fetchResource = window.fetch.bind(window);
    window.fetch = async (request, options) => {
        const input = request instanceof Request ? request : null;
        const target = new URL(input ? input.url : request, document.baseURI);
        const url = localUrl(options?.method || input?.method || "GET", target);
        if (url === target.href) return fetchResource(request, options);
        return fetchResource(url, { signal: options?.signal || input?.signal, redirect: "error" });
    };

    if (page.hash !== "#/log") return;
    fetch(new URL("data/config?" + auth, root))
        .then(response => response.ok ? response.json() : null)
        .then(result => {
            const categories = result?.data?.gacha_type_list;
            if (!Array.isArray(categories)) return;
            const observer = new MutationObserver(updateCategories);
            setTimeout(() => observer.disconnect(), 10000);
            function updateCategories() {
                const roots = [...document.querySelectorAll("#frame, #frame *")]
                    .map(element => element.__vue__).filter(Boolean);
                const seen = new Set();
                while (roots.length) {
                    const vm = roots.pop();
                    if (seen.has(vm)) continue;
                    seen.add(vm);
                    if (!Array.isArray(vm.gachaTypeList) || !Array.isArray(vm.gachaTypeMap)) {
                        roots.push(...(vm.$children || []));
                        continue;
                    }
                    if (vm.gachaTypeList !== categories) vm.gachaTypeList = categories;
                    if (vm.gachaTypeMap !== categories) vm.gachaTypeMap = categories;
                    break;
                }
            }
            observer.observe(document.documentElement, { childList: true, subtree: true });
            updateCategories();
        })
        .catch(() => {});
})();
"####
        );
        Ok(local_document(&document)?.replacen("<head>", &bootstrap, 1))
    }

    async fn read_asset(&self, path: &str, limit: usize) -> Result<Vec<u8>, &'static str> {
        if !safe_asset(path) {
            return Err("");
        }
        #[cfg(feature = "protected-distribution")]
        {
            let file = self.assets.join(path);
            tokio::task::spawn_blocking(move || distribution::read(&file, limit as u64))
                .await
                .map_err(|_| "")?
                .map_err(|_| "")
        }
        #[cfg(not(feature = "protected-distribution"))]
        read_local_file(self.assets.clone(), path.to_owned(), limit).await
    }

    fn icon_url(&self, item: &WishItem) -> String {
        if valid_icon_name(&item.icon) {
            let path = format!("icons/{}.png", item.icon);
            if distribution::is_file(&self.assets.join(&path)) {
                return format!("/wish/{path}");
            }
        }
        format!("/wish/icons/rank-{}.svg", item.rank)
    }
}

fn font_file(name: &str) -> bool {
    name.strip_suffix(".ttf").is_some_and(|stem| {
        !stem.is_empty()
            && stem.len() <= 64
            && stem
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    })
}

fn local_document(mut source: &str) -> Result<String, &'static str> {
    let mut html = String::with_capacity(source.len());
    while let Some((before, script)) = source.split_once("<script") {
        html.push_str(before);
        let (attrs, body) = script.split_once('>').ok_or("")?;
        let (contents, rest) = body.split_once("</script>").ok_or("")?;
        if !attrs.contains("//") {
            html.push_str("<script");
            html.push_str(attrs);
            html.push('>');
            html.push_str(contents);
            html.push_str("</script>");
        }
        source = rest;
    }
    html.push_str(source);
    let mut output = String::with_capacity(html.len());
    let mut remaining = html.as_str();
    while let Some((before, url)) = remaining.split_once("url(") {
        output.push_str(before);
        let (value, rest) = url.split_once(')').ok_or("")?;
        let path = value
            .trim()
            .trim_matches(['\'', '"'])
            .split(['?', '#'])
            .next()
            .unwrap_or_default();
        let file = path.rsplit('/').next().unwrap_or_default();
        if font_file(file) {
            output.push_str(&format!("url('../font/{file}')"));
        } else {
            output.push_str("url(");
            output.push_str(value);
            output.push(')');
        }
        remaining = rest;
    }
    output.push_str(remaining);
    Ok(output)
}

async fn read_local_file(
    directory: Arc<PathBuf>,
    relative: String,
    limit: usize,
) -> Result<Vec<u8>, &'static str> {
    tokio::task::spawn_blocking(move || {
        let root = std::fs::canonicalize(directory.as_path()).map_err(|_| "")?;
        let path = std::fs::canonicalize(root.join(relative)).map_err(|_| "")?;
        let metadata = std::fs::metadata(&path).map_err(|_| "")?;
        if !path.starts_with(root) || !metadata.is_file() || metadata.len() > limit as u64 {
            return Err("");
        }
        std::fs::read(path).map_err(|_| "")
    })
    .await
    .map_err(|_| "")?
}

fn safe_asset(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 512
        && path.split('/').all(|part| {
            !matches!(part, "" | "." | ".." | "server" | "keys" | "protocol-profile")
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'@'))
        })
}

async fn page_asset(State(service): State<WishWeb>, Path(asset): Path<String>) -> Response {
    serve_asset(&service, &format!("{}{asset}", service.page_dir)).await
}

async fn auxiliary_asset(State(service): State<WishWeb>, Path(asset): Path<String>) -> Response {
    if !asset.starts_with("admin/mi18n/") || !asset.ends_with(".json") {
        return StatusCode::NOT_FOUND.into_response();
    }
    serve_asset(&service, &asset).await
}

fn valid_icon_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 200 && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

async fn wish_icon(State(service): State<WishWeb>, Path(icon): Path<String>) -> Response {
    let rank = match icon.as_str() {
        "rank-3.svg" => Some((3, "#456d93")),
        "rank-4.svg" => Some((4, "#795c9f")),
        "rank-5.svg" => Some((5, "#996329")),
        _ => None,
    };
    if let Some((stars, color)) = rank {
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
            <rect width="100" height="100" rx="16" fill="{color}"/>
            <path fill="#ffe4a0" d="M50 9 58 26 77 29 63 42 67 61 50 52 33 61 37 42 23 29 42 26Z"/>
            <text x="50" y="89" text-anchor="middle" font-family="sans-serif" font-size="26" fill="white">{stars}</text>
            </svg>"##
        );
        return (
            [
                (header::CONTENT_TYPE, "image/svg+xml"),
                (header::CACHE_CONTROL, "public, max-age=3600"),
            ],
            svg,
        )
            .into_response();
    }
    let Some(name) = icon.strip_suffix(".png").filter(|name| valid_icon_name(name)) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    serve_asset(&service, &format!("icons/{name}.png")).await
}

async fn client_font(State(service): State<WishWeb>, Path(font): Path<String>) -> Response {
    if !font_file(&font) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(directory) = service.fonts else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match read_local_file(directory, font.clone(), MAX_ASSET).await {
        Ok(bytes) if bytes.starts_with(&[0, 1, 0, 0]) => (
            [
                (header::CONTENT_TYPE, "font/ttf"),
                (header::CACHE_CONTROL, "public, max-age=3600"),
            ],
            bytes,
        )
            .into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn serve_asset(service: &WishWeb, path: &str) -> Response {
    if !safe_asset(path) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let content_type = match path.rsplit_once('.').map(|(_, extension)| extension) {
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("png") => "image/png",
        Some("jpg") => "image/jpeg",
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    match service.read_asset(path, MAX_ASSET).await {
        Ok(bytes) => (
            [
                (header::CONTENT_TYPE, content_type),
                (header::CACHE_CONTROL, "public, max-age=3600"),
            ],
            bytes,
        )
            .into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

fn category_key(kind: u32) -> Option<&'static str> {
    match kind {
        100 => Some("UI_GACHA_TYPE_01"),
        200 => Some("UI_GACHA_TYPE_02"),
        301 => Some("UI_GACHA_TYPE_03"),
        302 => Some("UI_GACHA_TYPE_04"),
        400 => Some("UI_GACHA_TYPE_05"),
        500 => Some("UI_GACHA_TYPE_06"),
        _ => None,
    }
}

async fn document(State(service): State<WishWeb>, Query(request): Query<Request>) -> Response {
    if !service.authorized(&request) {
        return StatusCode::FORBIDDEN.into_response();
    }
    match service
        .document
        .get_or_try_init(|| service.load_document())
        .await
    {
        Ok(document) => (
            [
                (header::CACHE_CONTROL, "no-store"),
                (header::REFERRER_POLICY, "no-referrer"),
                (header::HeaderName::from_static("x-dns-prefetch-control"), "off"),
                (header::CONTENT_SECURITY_POLICY, "default-src 'self' data: blob:; base-uri 'self'; form-action 'none'; connect-src 'self'; script-src 'self' 'unsafe-inline' 'unsafe-eval'; style-src 'self' 'unsafe-inline'; object-src 'none'; frame-src uniwebview:"),
            ],
            Html(document.clone()),
        )
            .into_response(),
        Err(_) => {
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
    }
}

fn api(data: Value) -> Response {
    (
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "retcode": 0, "message": "OK", "data": data })),
    )
        .into_response()
}

async fn config(State(service): State<WishWeb>, Query(request): Query<Request>) -> Response {
    if !service.authorized(&request) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut categories = BTreeMap::new();
    for banner in gacha::info().banners {
        let name = category_key(banner.kind)
            .and_then(|key| service.display.wish_titles.get(key))
            .cloned()
            .unwrap_or_else(|| service.title(&banner).to_owned());
        categories.entry(banner.kind.to_string()).or_insert(name);
    }
    api(
        json!({ "gacha_type_list": categories.into_iter().map(|(key, name)| json!({ "key": key, "name": name })).collect::<Vec<_>>() }),
    )
}

async fn history(State(service): State<WishWeb>, Query(request): Query<Request>) -> Response {
    if !service.authorized(&request) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let database = service.database.clone();
    let player = PlayerId(request.player);
    let kind = request.gacha_type.unwrap_or(request.kind);
    let limit = request.size.unwrap_or(5).clamp(1, 50);
    let before = request.end_id.unwrap_or_default();
    let after = request.begin_id.unwrap_or_default();
    let rows = match tokio::task::spawn_blocking(move || {
        SqliteStore::read_gacha_history(&database, player, kind, before, after, limit)
    })
    .await
    {
        Ok(Ok(rows)) => rows,
        _result => {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
    };
    let rows = rows
        .iter()
        .map(|row| {
            let item = service.display.wish_items.get(&row.item);
            let date = time::OffsetDateTime::from_unix_timestamp(row.pulled_at_ms.div_euclid(1000))
                .map(|date| {
                    let date = date.to_offset(time::UtcOffset::from_hms(9, 0, 0).unwrap());
                    format!(
                        "{} {:02}:{:02}:{:02}",
                        date.date(),
                        date.hour(),
                        date.minute(),
                        date.second()
                    )
                })
                .unwrap_or_default();

            json!({
                "id": row.id.to_string(), "gacha_type": kind.to_string(), "item_id": row.item.to_string(),
                "name": item.map(|item| item.name.clone()).unwrap_or_else(|| row.item.to_string()),
                "item_type": item.map_or("", |item| if item.avatar { "キャラクター" } else { "武器" }),
                "rank_type": item.map_or(0, |item| item.rank).to_string(),
                "time": date, "count": "1"
            })
        })
        .collect::<Vec<_>>();
    api(json!({ "list": rows }))
}

async fn details(State(service): State<WishWeb>, Query(request): Query<Request>) -> Response {
    match detail_data(&service, &request) {
        Ok(data) => ([(header::CACHE_CONTROL, "no-store")], Json(data)).into_response(),
        Err(status) => status.into_response(),
    }
}

async fn info(State(service): State<WishWeb>, Query(request): Query<Request>) -> Response {
    match detail_data(&service, &request) {
        Ok(data) => api(data),
        Err(status) => status.into_response(),
    }
}

fn detail_data(service: &WishWeb, request: &Request) -> Result<Value, StatusCode> {
    if !service.authorized(request) {
        return Err(StatusCode::FORBIDDEN);
    }
    let Some(banner) = gacha::info()
        .banners
        .into_iter()
        .find(|banner| banner.schedule == request.schedule && banner.kind == request.kind)
    else {
        return Err(StatusCode::NOT_FOUND);
    };
    let pool = if request.reward == 0 && banner.uses_featured_pool() {
        banner.five_stars.as_slice()
    } else {
        std::slice::from_ref(&request.reward)
    };
    if pool.is_empty() {
        return Err(StatusCode::NOT_FOUND);
    }
    let title = service.title(&banner);
    let mut data = json!({ "title": title, "gacha_type": request.kind.to_string(),
        "content": "", "date_range": "" });
    let rate = |count: usize| format!("{:.3}%", 100.0 * count as f64 / pool.len() as f64);
    for rank in 3..=5 {
        let mut rows = Vec::new();
        let mut up = 0;
        for id in pool {
            let Some(item) = service.display.wish_items.get(id) else {
                return Err(StatusCode::SERVICE_UNAVAILABLE);
            };
            if item.rank != rank {
                continue;
            }
            let featured = banner.five_stars.contains(id)
                || banner.display_up4_item_list.contains(id)
                || banner.display_chronicle_5_item_list.contains(id);
            up += usize::from(featured);
            rows.push(json!({ "item_id": id.to_string(), "item_name": item.name,
                "item_type": if item.avatar { "キャラクター" } else { "武器" },
                "is_up": u32::from(featured), "prob": rate(1), "item_img": service.icon_url(item) }));
        }
        data[format!("r{rank}_prob")] = json!(rate(rows.len()));
        data[format!("r{rank}_baodi_prob")] = json!(rate(rows.len()));
        data[format!("r{rank}_up_prob")] = json!(rate(up));
        data[format!("r{rank}_prob_list")] = Value::Array(rows);
    }
    Ok(data)
}
