pub mod admission {
    use astralia_core::SessionKey;
    use astralia_core::domain::{PlayerSnapshot, TransferPoint};
    use astralia_infra::auth::{
        Exchange, Request,
        service::{ServiceError, Work},
    };
    use astralia_protocol::canonical::quests::{self, AqStage};
    use astralia_world::runtime::{Input, RuntimeError};
    use astralia_world::settings::current as runtime_rules;
    use std::path::{Path, PathBuf};
    use thiserror::Error;
    use tokio::sync::{mpsc, oneshot};

    #[derive(Debug, Error)]
    pub enum AdmissionError {
        #[error("")]
        Authentication(#[from] ServiceError),
        #[error("")]
        World(#[from] RuntimeError),
        #[error("")]
        ActorStopped,
        #[error("")]
        Recovery(Box<AdmissionError>),
    }
    pub struct Admitted {
        pub exchange: Exchange,
        pub snapshot: PlayerSnapshot,
        pub enter_token: u32,
        pub aq_checkpoint: Option<PathBuf>,
    }

    pub fn aq_checkpoint_step(path: &Path) -> Option<u32> {
        let value = crate::game::read(path, 32).ok()?;
        std::str::from_utf8(&value).ok()?.trim().parse().ok()
    }

    fn arena_resume_point(step: u32, snapshot: &PlayerSnapshot) -> Option<astralia_core::domain::TransferPoint> {
        let point = quests::metatron_phase_arrival(step)?;
        let saved = snapshot.position;
        (quests::encounter_scene(step) == Some(point.scene)
            || snapshot.scene_id != point.scene
            || (saved.x - point.position.x).powi(2)
                + (saved.y - point.position.y).powi(2)
                + (saved.z - point.position.z).powi(2)
                > 65.0f32.powi(2))
        .then_some(point)
    }

    fn recover_login_to_world(stage: AqStage, scene: u32) -> bool {
        astralia_protocol::canonical::maps::is_hall_scene(scene)
            || crate::game::local_beyond_play_scene().is_some_and(|level| level.scene_id == scene)
            || (stage == AqStage::AllClear && scene == quests::metatron_arena())
    }

    pub async fn admit(
        auth: &mpsc::Sender<Work>,
        world: &mpsc::Sender<Input>,
        request: Request,
        enter_token: u32,
        aq_stage: AqStage,
    ) -> Result<Admitted, AdmissionError> {
        let session = request.session;
        let (reply, result) = oneshot::channel();
        auth.send(Work::Authenticate { request, reply })
            .await
            .map_err(|_| AdmissionError::ActorStopped)?;
        let grant = result.await.map_err(|_| AdmissionError::ActorStopped)?;
        let mut admission = grant?;
        let player = admission.snapshot.player;
        let stage = match aq_stage {
            AqStage::Act7 => Some(7),
            AqStage::Act8 => Some(8),
            AqStage::AllClear | AqStage::Parent(_) => None,
        };
        let aq_checkpoint = stage.and_then(|stage| {
            std::env::var_os("GAME_SERVER_AQ_PROGRESS_DIRECTORY")
                .map(|directory| PathBuf::from(directory).join(format!("{}-act{stage}.step", player.0)))
        });
        let resume = aq_checkpoint
            .as_deref()
            .and_then(aq_checkpoint_step)
            .filter(|&step| step == 0 || quests::chain_walk(aq_stage).iter().any(|row| row.sub == step));
        let recover_to_start = recover_login_to_world(aq_stage, admission.snapshot.scene_id);
        let opening = if recover_to_start {
            None
        } else if aq_stage == AqStage::Act7
            && (resume == Some(quests::ACT7_BEGIN)
                || (resume.is_none()
                    && admission.snapshot.scene_id != astralia_world::settings::current().spawn.scene))
        {
            quests::quest_transmit(quests::ACT7_BEGIN_VISIBLE, 1)
        } else if let Some((scene, [x, y, z])) = resume
            .filter(|&step| step == runtime_rules().arena_step_1)
            .and_then(|_| quests::quest_guide(runtime_rules().dungeon_step_11))
            && (admission.snapshot.scene_id != scene
                || (admission.snapshot.position.x - x).powi(2)
                    + (admission.snapshot.position.y - y).powi(2)
                    + (admission.snapshot.position.z - z).powi(2)
                    > 65.0f32.powi(2))
        {
            Some(astralia_core::domain::TransferPoint {
                scene,
                point: 0,
                position: astralia_core::Vec3 { x, y, z },
                rotation: astralia_world::settings::current().spawn.rotation(),
            })
        } else if let Some(step) = resume.filter(|&step| {
            (step == runtime_rules().dungeon_step_6
                && admission.snapshot.scene_id != runtime_rules().quest_rooms.arrival.scene)
                || step == quests::metatron_entrance_quest()
        }) {
            quests::quest_guide(step).map(|(scene, [x, y, z])| astralia_core::domain::TransferPoint {
                scene,
                point: 0,
                position: astralia_core::Vec3 { x, y, z },
                rotation: astralia_world::settings::current().spawn.rotation(),
            })
        } else if let Some(point) = resume.and_then(|step| arena_resume_point(step, &admission.snapshot)) {
            Some(point)
        } else if resume == Some(runtime_rules().passage_step_5)
            && admission.snapshot.scene_id == astralia_world::settings::current().spawn.scene
            && quests::near_act_start(
                AqStage::Act8,
                (
                    admission.snapshot.position.x,
                    admission.snapshot.position.y,
                    admission.snapshot.position.z,
                ),
            )
        {
            quests::quest_transmit(runtime_rules().passage_step_5, 2)
        } else {
            None
        };
        if let Some(opening) = opening {
            admission.snapshot.scene_id = opening.scene;
            admission.snapshot.position = opening.position;
            admission.snapshot.rotation = opening.rotation;
        }
        let profile_scene = (resume.is_some()
            && astralia_protocol::canonical::world::scene_known(admission.snapshot.scene_id))
        .then_some(admission.snapshot.scene_id);
        let (reply, result) = oneshot::channel();
        if world
            .send(Input::Restore {
                session,
                snapshot: admission.snapshot,
                enter_token,
                profile_scene,
                recover_to_start,
                reply,
            })
            .await
            .is_err()
        {
            abort(auth, session, player).await?;
            return Err(AdmissionError::ActorStopped);
        }
        let snapshot = match result.await.map_err(|_| AdmissionError::ActorStopped)? {
            Ok(snapshot) => snapshot,
            Err(error) => {
                abort(auth, session, player).await?;
                return Err(error.into());
            }
        };
        let (reply, result) = oneshot::channel();
        auth.send(Work::Activate { session, player, reply })
            .await
            .map_err(|_| AdmissionError::ActorStopped)?;
        if let Err(error) = result.await.map_err(|_| AdmissionError::ActorStopped)? {
            checkpoint(auth, world, session, None)
                .await
                .map_err(|e| AdmissionError::Recovery(Box::new(e)))?;
            return Err(error.into());
        }
        Ok(Admitted {
            exchange: admission.exchange,
            snapshot,
            enter_token,
            aq_checkpoint,
        })
    }
    async fn abort(
        auth: &mpsc::Sender<Work>,
        session: SessionKey,
        player: astralia_core::PlayerId,
    ) -> Result<(), AdmissionError> {
        let (reply, result) = oneshot::channel();
        auth.send(Work::Abort { session, player, reply })
            .await
            .map_err(|_| AdmissionError::ActorStopped)?;
        result.await.map_err(|_| AdmissionError::ActorStopped)??;
        Ok(())
    }
    fn checkpoint_location(
        mut snapshot: PlayerSnapshot,
        return_location: Option<(u32, TransferPoint)>,
    ) -> PlayerSnapshot {
        if let Some((temporary_scene, origin)) = return_location
            && snapshot.scene_id == temporary_scene
        {
            snapshot.scene_id = origin.scene;
            snapshot.position = origin.position;
            snapshot.rotation = origin.rotation;
        }
        snapshot
    }

    pub async fn live_checkpoint(
        auth: &mpsc::Sender<Work>,
        world: &mpsc::Sender<Input>,
        session: SessionKey,
        return_location: Option<(u32, TransferPoint)>,
    ) -> Result<Option<u64>, AdmissionError> {
        let (reply, result) = oneshot::channel();
        world
            .send(Input::PrepareCheckpoint { session, reply })
            .await
            .map_err(|_| AdmissionError::ActorStopped)?;
        let Some(issued) = result.await.map_err(|_| AdmissionError::ActorStopped)?? else {
            return Ok(None);
        };
        let (reply, result) = oneshot::channel();
        auth.send(Work::Checkpoint {
            session,
            snapshot: checkpoint_location(issued.snapshot.clone(), return_location),
            reply,
        })
        .await
        .map_err(|_| AdmissionError::ActorStopped)?;
        let committed_revision = match result.await.map_err(|_| AdmissionError::ActorStopped)? {
            Ok(revision) => revision,
            Err(error) => {
                let (reply, result) = oneshot::channel();
                world
                    .send(Input::CancelCheckpoint { session, issued, reply })
                    .await
                    .map_err(|_| AdmissionError::ActorStopped)?;
                result.await.map_err(|_| AdmissionError::ActorStopped)??;
                return Err(error.into());
            }
        };
        let (reply, result) = oneshot::channel();
        world
            .send(Input::CommitCheckpoint {
                session,
                issued,
                committed_revision,
                reply,
            })
            .await
            .map_err(|_| AdmissionError::ActorStopped)?;
        result.await.map_err(|_| AdmissionError::ActorStopped)??;
        Ok(Some(committed_revision))
    }
    pub async fn checkpoint(
        auth: &mpsc::Sender<Work>,
        world: &mpsc::Sender<Input>,
        session: SessionKey,
        return_location: Option<(u32, TransferPoint)>,
    ) -> Result<Option<u64>, AdmissionError> {
        let (reply, result) = oneshot::channel();
        world
            .send(Input::Freeze { session, reply })
            .await
            .map_err(|_| AdmissionError::ActorStopped)?;
        let Some(snapshot) = result.await.map_err(|_| AdmissionError::ActorStopped)?? else {
            world
                .send(Input::Disconnected(session))
                .await
                .map_err(|_| AdmissionError::ActorStopped)?;
            return Ok(None);
        };
        let (reply, result) = oneshot::channel();
        auth.send(Work::Close {
            session,
            snapshot: checkpoint_location(snapshot, return_location),
            reply,
        })
        .await
        .map_err(|_| AdmissionError::ActorStopped)?;
        let committed_revision = result.await.map_err(|_| AdmissionError::ActorStopped)??;
        let (reply, result) = oneshot::channel();
        world
            .send(Input::Release {
                session,
                committed_revision,
                reply,
            })
            .await
            .map_err(|_| AdmissionError::ActorStopped)?;
        result.await.map_err(|_| AdmissionError::ActorStopped)??;
        Ok(Some(committed_revision))
    }
}

pub(crate) mod basic_features;
pub(crate) mod gcg;
mod weather {
    use astralia_protocol::canonical::{
        SceneVector,
        basic_features::SceneWeatherForcastRsp,
        extended_features::SceneAreaWeatherNotify,
        profile_resources::{WeatherCycle, WeatherRegion},
    };
    use std::{
        collections::BTreeMap,
        time::{Duration, Instant},
    };

    #[derive(Clone, Copy)]
    pub(crate) struct WeatherTiming {
        pub speed: u64,
        pub preferred_climate: Option<u32>,
    }

    #[derive(Debug, Clone, Default)]
    pub(crate) struct Weather {
        regions: BTreeMap<(u32, u32), AreaWeather>,
        active: Option<(u32, u32)>,
        next_scan: Option<Instant>,
        unresolved_scene: Option<u32>,
    }

    #[derive(Debug, Clone)]
    struct AreaWeather {
        climate: u32,
        next: Option<(Instant, u32)>,
    }

    fn contains(points: &[astralia_protocol::canonical::profile_resources::WeatherPoint], x: f32, z: f32) -> bool {
        let mut inside = false;
        for (a, b) in points.iter().zip(points.iter().cycle().skip(1)) {
            if (a.y > z) != (b.y > z) && x < (b.x - a.x) * (z - a.y) / (b.y - a.y) + a.x {
                inside = !inside;
            }
        }
        inside
    }

    fn region<'a>(profile: &'a WeatherCycle, scene: u32, pos: &SceneVector) -> Option<&'a WeatherRegion> {
        let regions = profile.scenes.get(&scene)?;
        regions
            .iter()
            .filter(|region| {
                region
                    .polygons
                    .iter()
                    .any(|polygon| contains(polygon, pos.axis_a, pos.axis_c))
            })
            .max_by_key(|region| (region.priority, std::cmp::Reverse(region.weather_area)))
            .or_else(|| {
                let mut defaults = regions
                    .iter()
                    .filter(|region| region.scene_default && region.polygons.is_empty());
                let default = defaults.next()?;
                defaults.next().is_none().then_some(default)
            })
    }

    fn next_weather(
        profile: &WeatherCycle,
        region: &WeatherRegion,
        current: u32,
        now: Instant,
        timing: WeatherTiming,
    ) -> Option<(Instant, u32)> {
        let choices = profile.transitions.get(&region.template)?.get(&current)?;
        let total: f64 = choices.iter().map(|(_, weight)| weight).sum();
        if !total.is_finite() || total <= 0.0 || profile.interval_ms == 0 {
            return None;
        }
        let deadline = now.checked_add(Duration::from_millis(profile.interval_ms.div_ceil(timing.speed)))?;
        if let Some(preferred) = timing.preferred_climate
            && preferred != current
            && choices
                .iter()
                .any(|&(climate, weight)| climate == preferred && weight > 0.0)
        {
            return Some((deadline, preferred));
        }
        let mut sample = rand::random_range(0.0..total);
        for &(climate, weight) in choices {
            if sample < weight {
                return Some((deadline, climate));
            }
            sample -= weight;
        }
        None
    }

    impl Weather {
        pub(crate) fn enter_scene(&mut self) {
            self.active = None;
            self.next_scan = None;
            self.unresolved_scene = None;
        }

        pub(crate) fn update(
            &mut self,
            profile: &WeatherCycle,
            scene: u32,
            pos: &SceneVector,
            now: Instant,
            timing: WeatherTiming,
        ) -> Option<SceneAreaWeatherNotify> {
            if self.next_scan.is_some_and(|scan| now < scan) {
                return None;
            }
            self.next_scan = now.checked_add(Duration::from_secs(1));
            let Some(region) = region(profile, scene, pos) else {
                self.active = None;

                return None;
            };
            self.unresolved_scene = None;
            let key = (scene, region.weather_area);
            let entered = self.active.replace(key) != Some(key);
            let state = self.regions.entry(key).or_insert_with(|| AreaWeather {
                climate: region.initial_climate,
                next: next_weather(profile, region, region.initial_climate, now, timing),
            });
            let previous = state.climate;
            if let Some((deadline, climate)) = state.next
                && now >= deadline
            {
                state.climate = climate;
                state.next = next_weather(profile, region, climate, now, timing);
            }
            if !entered && previous == state.climate {
                return None;
            }

            Some(SceneAreaWeatherNotify {
                weather_area_id: region.weather_area,
                climate_type: state.climate,
                ..Default::default()
            })
        }

        pub(crate) fn forecast(
            &self,
            scene: u32,
            area: u32,
            wall_ms: u64,
            now: Instant,
        ) -> Option<SceneWeatherForcastRsp> {
            let key = (scene, area);
            self.active.filter(|active| *active == key)?;
            let active = self.regions.get(&key)?;
            let (deadline, climate) = active.next?;
            let remaining_ms = u64::try_from(deadline.saturating_duration_since(now).as_millis()).ok()?;
            Some(SceneWeatherForcastRsp {
                next_climate_time: wall_ms.saturating_add(remaining_ms).div_ceil(1000),
                retcode: 0,
                forcast_climate_list: vec![climate],
            })
        }
    }
}

pub(crate) mod beyond_hall;
pub(crate) mod extended_features;
pub mod discovery {
    use astralia_infra::gateway::discovery::Region;
    use astralia_infra::net::crypto::{WireKey, xor_in_place};
    use astralia_protocol::core_types as p;
    use base64::{Engine, engine::general_purpose::STANDARD};
    use prost::Message;
    use std::{net::SocketAddr, sync::Arc};
    pub fn compile_with_profile(
        game: SocketAddr,
        sdk: SocketAddr,
        tls: bool,
        seed: &[u8],
        key: &WireKey,
        client_root: Option<&std::path::Path>,
        wire_profile: &astralia_protocol::wire_profile::WireProfile,
    ) -> Result<Region, crate::game::Error> {
        compile_region(game, sdk, tls, seed, key, client_root, |list, body| {
            Ok((
                wire_profile.transcode_message_outbound("QueryRegionListHttpRsp", list)?,
                wire_profile.transcode_message_outbound("QueryCurrRegionHttpRsp", body)?,
                Arc::from(wire_profile.client_build()),
            ))
        })
    }

    fn compile_region(
        game: SocketAddr,
        sdk: SocketAddr,
        tls: bool,
        seed: &[u8],
        key: &WireKey,
        client_root: Option<&std::path::Path>,
        encode: impl FnOnce(
            bytes::Bytes,
            bytes::Bytes,
        ) -> Result<(bytes::Bytes, bytes::Bytes, Arc<str>), crate::game::Error>,
    ) -> Result<Region, crate::game::Error> {
        if seed.is_empty() || seed.len() > 4096 || game.port() == 0 || sdk.port() == 0 {
            return Err("".into());
        }
        if !sdk.ip().is_loopback() {
            return Err("".into());
        }
        let scheme = if tls { "https" } else { "http" };
        let origin = format!("{scheme}://{sdk}");
        let config_value = serde_json::json!({
            "sdkenv": "2",
            "checkdevice": "false",
            "loadPatch": "false",
            "showexception": "false",
            "regionConfig": "pm|fk|add",
            "downloadMode": "0",
            "coverSwitch": [],
            "ugc_web_api_url": format!("{origin}{}", astralia_infra::gateway::ugc::API_PATH),
            "ugc_web_login_api_url": format!("{origin}{}", astralia_infra::gateway::ugc::TOKEN_PATH),
        });
        let mut config = serde_json::to_vec(&config_value)?;
        xor_in_place(&mut config, key.as_bytes());
        let region = "os_usa";
        let list = p::RegionListRsp {
            retcode: 0,
            regions: vec![p::RegionSimple {
                name: region.into(),
                title: "Server".into(),
                r#type: "DEV_PUBLIC".into(),
                dispatch_url: format!("{origin}/query_cur_region/{region}"),
            }],
            client_secret_key: seed.to_vec().into(),
            config: config.into(),
            enable_login_pc: true,
        };
        let mut resources = Vec::new();
        if let Some(root) = client_root {
            for (source, streaming, names) in [
                (
                    "res_versions_persist",
                    "res_versions_streaming",
                    &["res_versions_external", "res_versions_streaming"][..],
                ),
                (
                    "data_versions_persist",
                    "data_versions_streaming",
                    &["data_versions", "data_versions_external"][..],
                ),
                (
                    "silence_data_versions_persist",
                    "silence_versions_streaming",
                    &["silence_data_versions", "silence_versions_external"][..],
                ),
            ] {
                let persistent = root.join("Persistent").join(source);
                let path = if persistent.is_file() {
                    persistent
                } else {
                    root.join("StreamingAssets").join(streaming)
                };
                if std::fs::metadata(&path)?.len() > 2 * 1024 * 1024 {
                    return Err("".into());
                }
                let body = bytes::Bytes::from(std::fs::read(path)?);
                for name in names {
                    resources.push((Arc::from(format!("client/StandaloneWindows64/{name}")), body.clone()));
                }
            }
        }
        let resource_url = if client_root.is_some() {
            format!("{origin}/client-resources")
        } else {
            String::new()
        };
        let body = p::RegionRsp {
            retcode: 0,
            msg: String::new(),
            region_info: Some(p::RegionInfo {
                gateserver_ip: game.ip().to_string(),
                gateserver_port: u32::from(game.port()),
                resource_url: resource_url.clone(),
                data_url: resource_url,
                game_biz: "hk4e_global".into(),
                ugc_api_origin: origin.clone(),
                ugc_static_api_origin: origin,
            }),
            client_secret_key: seed.to_vec().into(),
        }
        .encode_to_vec();
        let (list_bytes, body_bytes, client_build) =
            encode(bytes::Bytes::from(list.encode_to_vec()), bytes::Bytes::from(body))?;
        let result = Region {
            name: Arc::from(region),
            list: Arc::from(STANDARD.encode(list_bytes.as_ref())),
            body: Arc::from(body_bytes.as_ref()),
            client_build,
            game,
            resources,
        };
        result.validate()?;
        Ok(result)
    }
}

pub mod watermark {
    use serde::Deserialize;
    pub(crate) const MAX_TEXT_BYTES: usize = 254;

    #[derive(Debug, Clone, Deserialize)]
    #[serde(default, deny_unknown_fields)]
    pub struct Options {
        pub enabled: bool,
        pub text: String,
        pub color: String,
        pub gradient_to: String,
        pub cmd_id: i32,
        pub payload_field: u32,
    }

    impl Default for Options {
        fn default() -> Self {
            Self {
                enabled: true,
                text: String::new(),
                color: "#FFFFFF".into(),
                gradient_to: "#6032a8".into(),
                cmd_id: 0,
                payload_field: 0,
            }
        }
    }

    impl Options {
        pub fn validate(&self) -> Result<(), &'static str> {
            if !(-1..=u16::MAX as i32).contains(&self.cmd_id) {
                return Err("");
            }
            if self.payload_field > 0x1fff_ffff || (19_000..=19_999).contains(&self.payload_field) {
                return Err("");
            }
            Ok(())
        }

        pub(crate) fn styled_text(&self) -> String {
            let Some(from) = parse_color(&self.color) else {
                return self.text.clone();
            };
            match parse_color(&self.gradient_to) {
                Some(to) => {
                    let compact = compact_gradient(&self.text, from, to);
                    if compact.len() <= MAX_TEXT_BYTES {
                        compact
                    } else {
                        colorize(&self.text, from)
                    }
                }
                None => colorize(&self.text, from),
            }
        }

        pub(crate) fn wire_text(&self) -> String {
            if !self.enabled || self.cmd_id < 0 || self.text.is_empty() {
                return String::new();
            }
            let styled = self.styled_text();
            if styled.len() < MAX_TEXT_BYTES && !styled.is_empty() && !styled.contains('\0') {
                styled
            } else if self.text.len() < MAX_TEXT_BYTES && !self.text.is_empty() && !self.text.contains('\0') {
                self.text.clone()
            } else {
                String::new()
            }
        }
    }
    fn parse_color(raw: &str) -> Option<u32> {
        let hex = raw.strip_prefix('#').unwrap_or(raw);
        let expanded;
        let hex = if hex.len() == 3 {
            expanded = hex.chars().flat_map(|c| [c, c]).collect::<String>();
            expanded.as_str()
        } else {
            hex
        };
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        u32::from_str_radix(hex, 16).ok()
    }

    fn colorize(text: &str, color: u32) -> String {
        format!("<color=#{color:06X}>{text}</color>")
    }

    fn compact_gradient(text: &str, start: u32, end: u32) -> String {
        let chars = text.chars().collect::<Vec<_>>();
        if chars.is_empty() {
            return text.to_owned();
        }
        let runs = chars.len().min(6);
        let mut result = String::with_capacity(text.len() + runs * 24);
        for run in 0..runs {
            let from = run * chars.len() / runs;
            let to = (run + 1) * chars.len() / runs;
            let t = if runs == 1 { 0.0 } else { run as f64 / (runs - 1) as f64 };
            let color = lerp_color(start, end, t);
            let part = chars[from..to].iter().collect::<String>();
            result.push_str(&colorize(&part, color));
        }
        result
    }

    fn lerp_color(from: u32, to: u32, t: f64) -> u32 {
        let channel = |shift| {
            let a = ((from >> shift) & 0xff_u32) as f64;
            let b = ((to >> shift) & 0xff_u32) as f64;
            (a + (b - a) * t).round() as u32
        };
        (channel(16) << 16) | (channel(8) << 8) | channel(0)
    }
}

pub mod game;
mod local_beyond_archive {
    use std::{
        collections::BTreeMap,
        fmt::Write as _,
        net::SocketAddr,
        path::Path,
        sync::{
            Arc, Mutex, Weak,
            atomic::{AtomicBool, Ordering},
        },
    };

    use astralia_protocol::canonical::{
        PlayerSceneInfo, PostBeyondInfo, beyond_hall as bh, extended_features as ef,
    };
    use astralia_protocol::ugc_search::{Level, SearchResponse};
    use axum::{
        Router,
        extract::{Path as RoutePath, Query, State},
        http::{StatusCode, header},
        response::{IntoResponse, Response},
        routing::{get, post},
    };
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    use bytes::Bytes;
    use prost::Message;
    use serde::Deserialize;

    use crate::{
        basic_features::OutboundPacket,
        game::{Error, read},
    };

    const MAX_ARCHIVE_BYTES: usize = 128 * 1024 * 1024;

    #[derive(Deserialize)]
    struct BinaryGet {
        raw_body: String,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Publication {
        guid: u64,
        timestamp: u32,
        owner_uid: u32,
        entry_id: u32,
        group_id: u32,
        title: String,
        #[serde(default)]
        recommended: bool,
        description: String,
        name: String,
        key: String,
        file: String,
        sha256: String,
        archive_md5: Option<String>,
        active_suites: Option<Vec<i32>>,
        #[serde(default)]
        select_owned_party: bool,
        preparation: Option<PublicationPreparation>,
        scene_furniture: Option<PublicationFurniture>,
        party_furniture: Option<PublicationFurniture>,
        equipment_furniture: Option<PublicationFurniture>,
        training_target: Option<PublicationTrainingTarget>,
        spawn: Option<PublicationSpawn>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct PublicationPreparation {
        values: Vec<PublicationPreparationValue>,
        restricted: bool,
        avatar_ids: Vec<u32>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct PublicationPreparationValue {
        key: u32,
        value: u32,
    }

    #[derive(Clone, Copy, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(crate) struct PublicationSpawn {
        pub position: [f32; 3],
        pub rotation: [f32; 3],
    }

    #[derive(Clone, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(crate) struct PublicationFurniture {
        pub gadget: u32,
        pub position: [f32; 3],
        pub rotation: [f32; 3],
        pub native_options: Option<PublicationFurnitureOptions>,
        pub decoration: Option<PublicationDecoration>,
    }

    #[derive(Clone, Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(crate) struct PublicationDecoration {
        pub gadget: u32,
        pub prefab_name: String,
        pub scale: f32,
    }

    #[derive(Clone, Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(crate) struct PublicationFurnitureOptions {
        pub prefab: u32,
        pub placement: u32,
        pub scale: Option<[f32; 3]>,
        #[serde(default)]
        pub rows: Vec<PublicationOptionRow>,
    }

    #[derive(Clone, Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(crate) struct PublicationOptionRow {
        pub index: i32,
        pub title: String,
        pub active: bool,
    }

    impl PublicationFurnitureOptions {
        fn valid(&self) -> bool {
            self.prefab != 0
                && self.placement != 0
                && self.placement != self.prefab
                && self.scale.is_none_or(|axes| {
                    axes.into_iter().all(|axis| {
                        axis.is_finite() && axis > 0.0 && axis <= astralia_core::MAX_TRANSFORM_COMPONENT
                    })
                })
                && self.rows.len() <= 8
                && self.rows.iter().enumerate().all(|(i, row)| {
                    row.index > 0
                        && !row.title.trim().is_empty()
                        && row.title.len() <= 128
                        && self.rows[..i].iter().all(|other| other.index != row.index)
                })
        }

        pub(crate) fn attach(
            &self,
            entity: &mut astralia_protocol::canonical::SceneEntityProbe,
            gadget: u32,
            scene_guid: u64,
        ) -> bool {
            use astralia_protocol::canonical as cn;
            let Some([axis_a, axis_b, axis_c]) = self.scale else {
                return false;
            };
            entity.beyond = Some(cn::SceneEntityBeyondInfo {
                entity_beyond_id: self.prefab,
                scene_guid,
                scene_entity_guid: u64::from(self.placement),
            });
            entity.gadget_detail = Some(cn::BeyondOptionGadgetDetail::custom(
                gadget,
                self.prefab,
                self.placement,
                cn::SceneVector { axis_a, axis_b, axis_c },
                self.rows
                    .iter()
                    .map(|row| cn::BeyondOptionRow {
                        title: row.title.clone(),
                        active: row.active,
                        index: row.index,
                    })
                    .collect(),
            ));
            true
        }
    }

    #[derive(Clone, Copy, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(crate) struct PublicationTrainingTarget {
        pub monster: u32,
        pub level: u16,
        pub position: [f32; 3],
        pub rotation: [f32; 3],
        pub party_console: Option<[f32; 3]>,
        pub equipment_console: Option<[f32; 3]>,
    }

    impl PublicationTrainingTarget {
        pub(crate) fn in_scene(self, scene: u32) -> astralia_core::domain::TrainingTarget {
            let vector = |[x, y, z]: [f32; 3]| astralia_core::Vec3 { x, y, z };
            astralia_core::domain::TrainingTarget {
                scene,
                monster: self.monster,
                level: self.level,
                position: vector(self.position),
                rotation: vector(self.rotation),
            }
        }
    }

    impl PublicationFurniture {
        pub(crate) const INSTANCE: u32 = 0x07ff_0300;
        pub(crate) const PARTY_INSTANCE: u32 = Self::INSTANCE + 2;
        pub(crate) const EQUIPMENT_INSTANCE: u32 = Self::PARTY_INSTANCE + 1;
        pub(crate) const FIRST_REPLACEMENT: u32 = Self::EQUIPMENT_INSTANCE + 1;
        pub(crate) const LAST_REPLACEMENT: u32 = 0x07ff_03fd;

        pub(crate) fn decoration_entity_id() -> u32 {
            astralia_protocol::canonical::entity_id(4, Self::INSTANCE + 1)
        }

        pub(crate) fn placement(&self, interactive: bool) -> astralia_core::domain::PlacementEntity {
            self.console_placement(Self::INSTANCE, interactive)
        }

        pub(crate) fn console_placement(
            &self,
            instance: u32,
            interactive: bool,
        ) -> astralia_core::domain::PlacementEntity {
            self.gadget_placement(instance, self.gadget, interactive)
        }

        pub(crate) fn party_appearance(
            &self,
            scene: u32,
            guid: u64,
            instance: u32,
        ) -> Option<astralia_protocol::canonical::EntityAppearProbe> {
            use astralia_protocol::canonical as cn;
            let mut appearance =
                cn::world::placement_appearance(self.gadget_placement(instance, self.gadget, false), scene)?;
            self.native_options
                .as_ref()?
                .attach(appearance.entities.first_mut()?, self.gadget, guid)
                .then_some(appearance)
        }

        pub(crate) fn decoration_placement(&self) -> Option<astralia_core::domain::PlacementEntity> {
            let decoration = self.decoration.as_ref()?;
            Some(self.gadget_placement(Self::INSTANCE + 1, decoration.gadget, false))
        }

        fn gadget_placement(
            &self,
            instance: u32,
            gadget: u32,
            interactive: bool,
        ) -> astralia_core::domain::PlacementEntity {
            let vector = |[x, y, z]: [f32; 3]| astralia_core::Vec3 { x, y, z };
            astralia_core::domain::PlacementEntity::Gadget {
                instance,
                gadget,
                position: vector(self.position),
                rotation: vector(self.rotation),
                group: 0,
                config: 0,
                state: 0,
                item: None,
                chest: false,
                interactive,
                health: None,
                worktop_options: Vec::new(),
                platform: None,
            }
        }
    }

    pub(crate) struct PublishedEntry {
        pub scene_info: PlayerSceneInfo,
        pub details: ef::ArchiveUploadLevelDetailsInfo,
        pub archive_md5: Option<String>,
        pub active_suites: Option<Vec<i32>>,
        pub select_owned_party: bool,
        pub scene_furniture: Option<PublicationFurniture>,
        pub party_furniture: Option<PublicationFurniture>,
        pub equipment_furniture: Option<PublicationFurniture>,
        pub training_target: Option<PublicationTrainingTarget>,
        pub training_control: Option<TrainingControl>,
    }

    pub(crate) struct StagePresentation {
        pub prepare: bh::PostBeyondWorldPrepareShowDataNotify,
        pub settle: bh::BeyondDungeonSettleNotify,
    }

    impl StagePresentation {
        pub fn finish_loading(&mut self) -> Option<bh::PostBeyondWorldPrepareShowDataNotify> {
            if !self.prepare.is_show {
                return None;
            }
            self.prepare.is_show = false;
            Some(self.prepare.clone())
        }
    }

    impl PublishedEntry {
        pub fn presentation(
            &self,
            player: bh::FullBeyondPlayerSocialInfo,
            costume: Option<bh::CostumeInfo>,
        ) -> Result<StagePresentation, Error> {
            let info = self.scene_info.dungeon_info.as_ref().ok_or("")?;
            if info.dungeon_guid == 0 || info.version != self.details.timestamp || player.uid == 0 {
                return Err("".into());
            }
            let prepare = bh::PostBeyondWorldPrepareShowDataNotify {
                prepare_show_guid: info.dungeon_guid,
                post_beyond_info: Some(info.clone()),
                post_beyond_world_prepare_show_data_avatar_type: self
                    .details
                    .post_beyond_world_prepare_show_data_avatar_type,
                panoramic_single_world_prepare_info: self.details.panoramic_single_world_prepare_info.clone(),
                costume_beyond_player_social_entry_list: vec![bh::CostumeBeyondPlayerSocialEntry {
                    beyond_player_social_info: Some(player.clone()),
                    costume_info: costume,
                }],
                is_show: true,
            };
            let settle = bh::BeyondDungeonSettleNotify {
                beyond_dungeon_info: Some(bh::BeyondDungeonInfo {
                    beyond_entry_id: self.details.archive_entry_id,
                    beyond_config_id: self.details.config_id,
                }),
                beyond_level_name_info_list: vec![bh::BeyondLevelNameInfo { uid: player.uid }],
                beyond_player_social_info_list: vec![player],
                is_trial: self.scene_info.is_trial,
            };
            Ok(StagePresentation { prepare, settle })
        }

        pub(crate) fn dungeon_status(
            &self,
        ) -> astralia_protocol::canonical::beyond_hall::PostBeyondCurDungeonDataStatusNotify {
            astralia_protocol::canonical::beyond_hall::PostBeyondCurDungeonDataStatusNotify {
                title: self.archive_md5.clone().unwrap_or_default(),
                dungeon_info: self.scene_info.dungeon_info.clone(),
                post_beyond_entry_list: Vec::new(),
                name: String::new(),
            }
        }
    }

    impl Publication {
        fn catalog_level(&self) -> Level<'_> {
            Level {
                id: self.guid,
                title: &self.title,
                description: &self.description,
                timestamp: self.timestamp,
                classic: self.select_owned_party,
            }
        }

        fn level_details(&self) -> ef::ArchiveUploadLevelDetailsInfo {
            use astralia_protocol::canonical::beyond_hall::PrepareAvatarType;
            let avatar_type = if self.select_owned_party {
                PrepareAvatarType::PrimitiveAvatar
            } else {
                PrepareAvatarType::SelfDefineAvatar
            };
            ef::ArchiveUploadLevelDetailsInfo {
                archive_entry_id: self.entry_id,
                config_id: self.group_id,
                timestamp: self.timestamp,
                ugc_level_match_entry: Some(ef::UGCLevelMatchEntry {}),
                level_details_entry: Some(ef::LevelDetailsEntry {}),
                post_beyond_world_prepare_show_data_avatar_type: avatar_type as i32,
                panoramic_single_world_prepare_info: self.preparation.as_ref().map(|prep| {
                    ef::PanoramicSingleWorldPrepareInfo {
                        values: prep
                            .values
                            .iter()
                            .map(|entry| ef::PanoramicSingleValueEntry {
                                key: entry.key,
                                value: entry.value,
                            })
                            .collect(),
                        restricted: prep.restricted,
                        avatar_ids: prep.avatar_ids.clone(),
                    }
                }),
            }
        }
    }

    struct Archive {
        publication: Publication,
        bytes: Bytes,
    }

    #[derive(Clone)]
    pub(crate) struct LocalArchives {
        origin: String,
        archives: Arc<BTreeMap<u64, Archive>>,
        training_controls: Arc<Mutex<BTreeMap<String, Weak<AtomicBool>>>>,
    }

    pub(crate) struct TrainingControl {
        pub stop_url: String,
        requested: Arc<AtomicBool>,
    }

    impl TrainingControl {
        pub(crate) fn take_stop(&self) -> bool {
            self.requested.swap(false, Ordering::AcqRel)
        }
    }

    async fn request_training_stop(
        State(archives): State<LocalArchives>,
        RoutePath(token): RoutePath<String>,
    ) -> StatusCode {
        let request = archives
            .training_controls
            .lock()
            .ok()
            .and_then(|controls| controls.get(&token)?.upgrade());
        let Some(request) = request else {
            return StatusCode::NOT_FOUND;
        };
        request.store(true, Ordering::Release);
        StatusCode::ACCEPTED
    }

    impl LocalArchives {
        pub(crate) fn training_control(&self) -> Option<TrainingControl> {
            let mut controls = self.training_controls.lock().ok()?;
            controls.retain(|_, request| request.strong_count() > 0);
            let token = format!("{:032x}", rand::random::<u128>());
            let requested = Arc::new(AtomicBool::new(false));
            controls.insert(token.clone(), Arc::downgrade(&requested));
            Some(TrainingControl {
                stop_url: format!("{}/local/ugc/training/{token}/stop", self.origin),
                requested,
            })
        }

        pub(crate) fn load(manifest: &Path, address: SocketAddr, tls: bool) -> Result<Self, Error> {
            if !address.ip().is_loopback() {
                return Err("".into());
            }
            let root = manifest.parent().ok_or("")?;
            let declarations: Vec<Publication> = serde_json::from_slice(&read(manifest, 256 * 1024)?)?;
            let mut archives = BTreeMap::new();
            let mut remaining = MAX_ARCHIVE_BYTES;
            for publication in declarations {
                let guid = publication.guid;
                if guid == 0
                    || publication.timestamp == 0
                    || publication.owner_uid == 0
                    || publication.entry_id == 0
                    || (publication.group_id == 0) != publication.key.is_empty()
                    || publication.title.trim().is_empty()
                    || archives.contains_key(&guid)
                {
                    return Err(String::new().into());
                }
                if let Some(spawn) = publication.spawn
                    && !spawn.position.into_iter().chain(spawn.rotation).all(f32::is_finite)
                {
                    return Err(String::new().into());
                }
                if let Some(furniture) = &publication.scene_furniture
                    && (furniture.gadget == 0
                        || furniture
                            .native_options
                            .as_ref()
                            .is_some_and(|options| !options.valid())
                        || furniture.decoration.as_ref().is_some_and(|decoration| {
                            decoration.gadget == 0
                                || decoration.gadget == furniture.gadget
                                || decoration.prefab_name.is_empty()
                                || !decoration
                                    .prefab_name
                                    .bytes()
                                    .all(|c| c.is_ascii_alphanumeric() || c == b'_')
                                || !decoration.scale.is_finite()
                                || !(0.01..=100.0).contains(&decoration.scale)
                        })
                        || !furniture.position.into_iter().chain(furniture.rotation).all(|value| {
                            value.is_finite() && value.abs() <= astralia_core::MAX_TRANSFORM_COMPONENT
                        }))
                {
                    return Err(String::new().into());
                }
                if let Some(target) = publication.training_target
                    && (publication.scene_furniture.is_none()
                        || target.monster == 0
                        || !(1..=200).contains(&target.level)
                        || !target
                            .position
                            .into_iter()
                            .chain(target.rotation)
                            .chain(target.party_console.into_iter().flatten())
                            .chain(target.equipment_console.into_iter().flatten())
                            .all(|value| {
                                value.is_finite() && value.abs() <= astralia_core::MAX_TRANSFORM_COMPONENT
                            }))
                {
                    return Err(String::new().into());
                }
                for party in [&publication.party_furniture, &publication.equipment_furniture]
                    .into_iter()
                    .flatten()
                {
                    if party.gadget == 0
                        || party.decoration.is_some()
                        || !party.position.into_iter().chain(party.rotation).all(|value| {
                            value.is_finite() && value.abs() <= astralia_core::MAX_TRANSFORM_COMPONENT
                        })
                        || !party.native_options.as_ref().is_some_and(|options| {
                            options.valid()
                                && options.scale.is_some()
                                && options.rows.iter().filter(|row| row.active).count() == 1
                                && publication
                                    .scene_furniture
                                    .as_ref()
                                    .and_then(|front| front.native_options.as_ref())
                                    .is_some_and(|front| {
                                        front.placement != options.placement && front.prefab != options.prefab
                                    })
                        })
                        || publication.training_target.is_none()
                        || !publication.select_owned_party
                    {
                        return Err(String::new().into());
                    }
                }
                if let (Some(team), Some(gear)) = (&publication.party_furniture, &publication.equipment_furniture)
                    && let (Some(team), Some(gear)) = (&team.native_options, &gear.native_options)
                    && (team.placement == gear.placement || team.prefab == gear.prefab)
                {
                    return Err(String::new().into());
                }
                if let Some(prep) = &publication.preparation
                    && (!publication.select_owned_party
                        || prep.values.is_empty()
                        || prep
                            .values
                            .iter()
                            .enumerate()
                            .any(|(i, entry)| prep.values[..i].iter().any(|prev| prev.key == entry.key)))
                {
                    return Err(String::new().into());
                }
                if let Some(md5) = &publication.archive_md5
                    && (md5.len() != 32 || !md5.bytes().all(|byte| byte.is_ascii_hexdigit()))
                {
                    return Err(String::new().into());
                }
                let relative = Path::new(&publication.file);
                if !matches!(
                    relative.components().collect::<Vec<_>>().as_slice(),
                    [std::path::Component::Normal(_)]
                ) {
                    return Err(format!("{guid}").into());
                }
                let file = root.join(relative);
                if !std::fs::symlink_metadata(&file)?.file_type().is_file() {
                    return Err(String::new().into());
                }
                let data = read(&file, remaining)?;
                let mut digest = String::with_capacity(64);
                for byte in openssl::sha::sha256(&data) {
                    write!(digest, "{byte:02x}")?;
                }
                if data.is_empty() || !digest.eq_ignore_ascii_case(&publication.sha256) {
                    return Err(String::new().into());
                }
                remaining -= data.len();
                archives.insert(
                    guid,
                    Archive {
                        publication,
                        bytes: Bytes::from(data),
                    },
                );
            }
            let scheme = if tls { "https" } else { "http" };
            Ok(Self {
                origin: format!("{scheme}://{address}"),
                archives: Arc::new(archives),
                training_controls: Default::default(),
            })
        }

        pub(crate) fn routes(&self) -> Router {
            Router::new()
                .route("/local/ugc/archives/{guid}/{timestamp}", get(download))
                .route("/local/ugc/training/{token}/stop", post(request_training_stop))
                .with_state(self.clone())
        }

        pub(crate) fn search_routes(&self, descriptor: &[u8]) -> Result<Router, Error> {
            let response = SearchResponse::resolve(descriptor)?;
            let publications = self.archives.values().map(|archive| &archive.publication);
            let search = response.encode(publications.clone().map(Publication::catalog_level));
            let recommended = Bytes::from(
                response.encode_index(
                    publications
                        .filter(|publication| publication.recommended)
                        .map(Publication::catalog_level),
                ),
            );
            let mut router = Router::new();
            for (path, payload) in [
                ("/ugc_gateway/v1/level_rec/search", Bytes::from(search)),
                ("/ugc_gateway/v1/level_rec/index", recommended.clone()),
                ("/ugc_gateway/v1/level_rec/index_backup", recommended),
                (
                    "/ugc_gateway/v1/levels/collection/tiny_info",
                    Bytes::from(response.encode_empty_collections()),
                ),
                (
                    "/ugc_gateway/v1/level_rec/index_redpoint",
                    Bytes::from(response.encode_no_pending_recommendation_alerts()),
                ),
                ("/ugc_gateway/v1/levels/publish_trend/unread_count", Bytes::new()),
                ("/ugc_gateway/v1/levels/friend_rate", Bytes::new()),
                ("/ugc_gateway/v1/levels/game_records", Bytes::new()),
                ("/ugc_gateway/v1/users/subscribe_level/batch", Bytes::new()),
            ] {
                let bytes = payload;
                let handler = move || {
                    let bytes = bytes.clone();
                    async move { ([(header::CONTENT_TYPE, "application/x-protobuf")], bytes) }
                };
                router = router.route(path, get(handler.clone()).post(handler));
            }
            let response = Arc::new(response);
            type Request = fn(&SearchResponse, &[u8]) -> Result<u64, prost::DecodeError>;
            type Encode = fn(&SearchResponse, Level<'_>) -> Vec<u8>;
            let static_routes: [(&str, Request, Encode); 2] = [
                (
                    "/ugc_gateway/v1/static/levels/tiny_info",
                    SearchResponse::tiny_request,
                    SearchResponse::encode_tiny,
                ),
                (
                    "/ugc_gateway/v1/static/levels/res",
                    SearchResponse::resources_request,
                    |response, _| response.encode_no_loading_resources(),
                ),
            ];
            for (path, decode, encode) in static_routes {
                let archives = self.clone();
                let response = Arc::clone(&response);
                let handle = move |body: Bytes| {
                    let guid = decode(&response, &body).map_err(|_| StatusCode::BAD_REQUEST)?;
                    let Some(archive) = archives.archives.get(&guid) else {
                        return Err(StatusCode::NOT_FOUND);
                    };
                    let publication = &archive.publication;
                    let payload = encode(&response, publication.catalog_level());
                    Ok::<_, StatusCode>(([(header::CONTENT_TYPE, "application/x-protobuf")], payload))
                };
                let handle_post = handle.clone();
                router = router.route(
                    path,
                    post(move |body: Bytes| async move { handle_post(body) }).get(
                        move |Query(query): Query<BinaryGet>| async move {
                            let body = STANDARD.decode(query.raw_body).map_err(|_| StatusCode::BAD_REQUEST)?;
                            handle(Bytes::from(body))
                        },
                    ),
                );
            }
            let detail = self.clone();
            let detail_response = Arc::clone(&response);
            let language = self.clone();
            Ok(router
                .route(
                    "/ugc_gateway/v1/levels/detail",
                    post(move |body: Bytes| async move {
                        let guid = detail_response
                            .detail_request(&body)
                            .map_err(|_| StatusCode::BAD_REQUEST)?;
                        let publication = &detail.archives.get(&guid).ok_or(StatusCode::NOT_FOUND)?.publication;
                        let payload =
                            detail_response.encode_detail(publication.catalog_level(), publication.owner_uid);
                        Ok::<_, StatusCode>(([(header::CONTENT_TYPE, "application/x-protobuf")], payload))
                    }),
                )
                .route(
                    "/ugc_gateway/v1/levels/get_lang_data",
                    post(move |body: Bytes| async move {
                        let ids = response.language_request(&body).map_err(|_| StatusCode::BAD_REQUEST)?;
                        let levels = ids
                            .iter()
                            .filter_map(|id| language.archives.get(id))
                            .map(|archive| archive.publication.catalog_level());
                        let payload = response.encode_language(levels);
                        Ok::<_, StatusCode>(([(header::CONTENT_TYPE, "application/x-protobuf")], payload))
                    }),
                ))
        }

        fn url(&self, publication: &Publication) -> String {
            format!(
                "{}/local/ugc/archives/{}/{}",
                self.origin, publication.guid, publication.timestamp
            )
        }

        pub(crate) fn published_scene_info(
            &self,
            guid: u64,
        ) -> Option<(u32, PublishedEntry, Option<PublicationSpawn>)> {
            let publication = &self.archives.get(&guid)?.publication;
            Some((
                publication.timestamp,
                PublishedEntry {
                    details: publication.level_details(),
                    archive_md5: publication.archive_md5.as_ref().map(|md5| md5.to_ascii_uppercase()),
                    active_suites: publication.active_suites.clone(),
                    select_owned_party: publication.select_owned_party,
                    scene_furniture: publication.scene_furniture.clone(),
                    party_furniture: publication.party_furniture.clone(),
                    equipment_furniture: publication.equipment_furniture.clone(),
                    training_target: publication.training_target,
                    training_control: publication.training_target.and_then(|_| self.training_control()),
                    scene_info: PlayerSceneInfo {
                        name: publication.name.clone(),
                        dungeon_info: Some(PostBeyondInfo {
                            dungeon_guid: publication.guid,
                            version: publication.timestamp,
                            ..Default::default()
                        }),
                        title: publication.title.clone(),
                        ..Default::default()
                    },
                },
                publication.spawn,
            ))
        }

        pub(crate) fn packet(&self, uid: u32, command: u16, body: &[u8]) -> Option<OutboundPacket> {
            match command {
                ef::BEYOND_LEVEL_DATA_SAVE_REFRESH_REQ => {
                    let req = ef::BeyondLevelDataSaveRefreshReq::decode(body).ok()?;
                    if req.editor {
                        return None;
                    }
                    let found = self.archives.get(&req.guid).is_some_and(|a| {
                        let p = &a.publication;
                        req.timestamp == p.timestamp && (req.entry_id == 0 || req.entry_id == p.entry_id)
                    });
                    Some(OutboundPacket::encode(
                        ef::BEYOND_LEVEL_DATA_SAVE_REFRESH_RSP,
                        &ef::BeyondLevelDataSaveRefreshRsp {
                            guid: req.guid,
                            retcode: if found { 0 } else { -1 },
                        },
                    ))
                }
                ef::LIBRARY_PLAYUPDATES_COLLECT_REQ => {
                    let req = ef::LibraryPlayupdatesCollectReq::decode(body).ok()?;
                    let p = &self.archives.get(&req.dungeon_guid)?.publication;
                    Some(OutboundPacket::encode(
                        ef::LIBRARY_PLAYUPDATES_COLLECT_RSP,
                        &ef::LibraryPlayupdatesCollectRsp {
                            player_uid: req.player_uid,
                            retcode: 0,
                            publish_time: p.timestamp,
                            shop_purchase_info: Some(ef::ShopPurchaseInfo {
                                img_score_info: Some(ef::ImgScoreInfo {}),
                            }),
                            archive_upload_level_details_info: Some(p.level_details()),
                            dungeon_guid: p.guid,
                            config_id: req.config_id,
                            beyond_archive_type: ef::BeyondArchiveType::Published as i32,
                        },
                    ))
                }
                ef::BEYOND_ARCHIVE_PUBLISH_REQ => {
                    let req = ef::BeyondArchivePublishReq::decode(body).ok()?;
                    let published = self.archives.get(&req.guid).is_some_and(|archive| {
                        let p = &archive.publication;
                        p.owner_uid == uid && p.timestamp == req.timestamp
                    });
                    if !published {
                        return None;
                    }
                    Some(OutboundPacket::encode(
                        ef::BEYOND_ARCHIVE_PUBLISH_RSP,
                        &ef::BeyondArchivePublishRsp {
                            guid: req.guid,
                            timestamp: req.timestamp,
                            archive_flag: req.archive_flag,
                            retcode: 0,
                        },
                    ))
                }
                ef::BEYOND_DUNGEON_DOWNLOAD_REQ => {
                    let req = ef::BeyondDungeonDownloadReq::decode(body).ok()?;
                    let p = &self.archives.get(&req.guid)?.publication;
                    Some(OutboundPacket::encode(
                        ef::BEYOND_DUNGEON_DOWNLOAD_RSP,
                        &ef::BeyondDungeonDownloadRsp {
                            guid: p.guid,
                            timestamp: p.timestamp,
                            entry_id: p.entry_id,
                            beyond_config_id: p.group_id,
                            beyond_name: p.title.clone(),
                            title: p.description.clone(),
                            name: p.name.clone(),
                            beyond_str: p.key.clone(),
                            url: self.url(p),
                            retcode: 0,
                        },
                    ))
                }
                ef::BEYOND_LEVEL_MATCH_GET_BRIEF_INFO_REQ => {
                    let req = ef::BeyondLevelMatchGetBriefInfoReq::decode(body).ok()?;
                    let p = &self.archives.get(&req.guid)?.publication;
                    Some(OutboundPacket::encode(
                        ef::BEYOND_LEVEL_MATCH_GET_BRIEF_INFO_RSP,
                        &ef::BeyondLevelMatchGetBriefInfoRsp {
                            guid: p.guid,
                            beyond_config_id: p.group_id,
                            publish_time: p.timestamp,
                            reason: req.reason,
                            archive_upload_level_details_info: Some(p.level_details()),
                            retcode: 0,
                        },
                    ))
                }
                _ => None,
            }
        }
    }

    async fn download(
        State(store): State<LocalArchives>,
        RoutePath((guid, timestamp)): RoutePath<(u64, u32)>,
    ) -> Response {
        if let Some(archive) = store.archives.get(&guid)
            && archive.publication.timestamp == timestamp
        {
            return (
                [(header::CONTENT_TYPE, "application/octet-stream")],
                archive.bytes.clone(),
            )
                .into_response();
        }
        StatusCode::NOT_FOUND.into_response()
    }
}

mod npc {
    use astralia_core::Vec3;
    use astralia_protocol::frame::FrameError;

    fn lua_constant(source: &[u8], marker: &str, value: &str) -> Result<Vec<u8>, FrameError> {
        let encoded_len = value.len().checked_add(1).ok_or(FrameError::Limit)?;
        let extra = if encoded_len >= 255 { 8 } else { 0 };
        if source
            .len()
            .saturating_sub(marker.len())
            .saturating_add(value.len())
            .saturating_add(extra)
            > MAX_PROFILE_LUA_SHELL_BYTES
        {
            return Err(FrameError::Limit);
        }
        let matches: Vec<_> = source
            .windows(marker.len())
            .enumerate()
            .filter(|(i, b)| {
                *i >= 2
                    && *b == marker.as_bytes()
                    && source[*i - 2] == 4
                    && usize::from(source[*i - 1]) == marker.len() + 1
            })
            .map(|(i, _)| i)
            .collect();
        let [at] = matches.as_slice() else {
            return Err(FrameError::Limit);
        };
        let mut chunk = source.to_vec();
        chunk[*at - 1] = encoded_len.min(255) as u8;
        let length = (encoded_len as u64).to_le_bytes();
        chunk.splice(
            *at..*at + marker.len(),
            length.into_iter().take(extra).chain(value.bytes()),
        );
        Ok(chunk)
    }

    pub(crate) fn quest_labels(title: &str, goal: &str) -> Option<astralia_protocol::canonical::LuaShellNotify> {
        let base = profile_shell("quest-labels.luac")?;
        let chunk = lua_constant(&base, "ASTRALIA_QUEST_TITLE", &title[..title.floor_char_boundary(253)]).ok()?;
        let payload = lua_constant(&chunk, "ASTRALIA_QUEST_GOAL", &goal[..goal.floor_char_boundary(253)]).ok()?;
        Some(astralia_protocol::canonical::LuaShellNotify {
            shell_type: 1,
            payload: payload.into(),
        })
    }

    const LUA_PART_SIZE: usize = 253;
    const LUA_ROW_PARTS: usize = 8;
    pub(crate) const QUEST_ROW_CAPACITY: usize = LUA_PART_SIZE * LUA_ROW_PARTS;
    pub(crate) fn quest_actor_payload(rows: &str) -> Result<Vec<u8>, FrameError> {
        let source = profile_shell("quest-fallback.luac").ok_or(FrameError::Limit)?;
        lua_ascii_parts(source, "ASTRALIA_QUEST_ACTOR_ROWS", rows)
    }

    fn lua_ascii_parts(mut payload: Vec<u8>, prefix: &str, rows: &str) -> Result<Vec<u8>, FrameError> {
        if !rows.is_ascii() || rows.len() > LUA_PART_SIZE * LUA_ROW_PARTS {
            return Err(FrameError::Limit);
        }
        for index in 0..LUA_ROW_PARTS {
            let start = rows.len().min(index * LUA_PART_SIZE);
            let end = rows.len().min(start + LUA_PART_SIZE);
            payload = lua_constant(&payload, &format!("{prefix}_{index}"), &rows[start..end])?;
        }
        Ok(payload)
    }
    const MAX_PROFILE_LUA_SHELL_BYTES: usize = 256 * 1024;
    const LUA53_HEADER: &[u8; 5] = b"\x1bLua\x53";

    static PROFILE_LUA_DIRECTORY: std::sync::RwLock<Option<std::path::PathBuf>> = std::sync::RwLock::new(None);

    fn load_optional_profile_luac(path: &std::path::Path) -> Option<Vec<u8>> {
        let bytes = astralia_core::distribution::read(path, MAX_PROFILE_LUA_SHELL_BYTES as u64).ok()?;
        bytes.starts_with(LUA53_HEADER).then_some(bytes)
    }

    fn profile_shell(name: &str) -> Option<Vec<u8>> {
        if !name.ends_with(".luac") || name.contains(['/', '\\', ':', '\0']) {
            return None;
        }
        let dir = PROFILE_LUA_DIRECTORY.read().ok()?.clone().or_else(|| {
            astralia_protocol::resource::catalogs::discover_generated_profile_dir().map(|p| p.join("lua-shells"))
        })?;
        load_optional_profile_luac(&dir.join(name))
    }

    pub(crate) fn install_profile_lua_shells(profile_path: &std::path::Path) {
        let dir = if astralia_core::distribution::is_dir(profile_path) {
            profile_path
        } else if let Some(parent) = profile_path.parent() {
            parent
        } else {
            return;
        };
        if let Ok(mut directory) = PROFILE_LUA_DIRECTORY.write() {
            *directory = Some(dir.join("lua-shells"));
        }
    }

    pub(crate) fn stygian_prepare_clear_payload() -> Result<Vec<u8>, FrameError> {
        Ok(profile_shell("stygian-prepare-clear.luac").ok_or(FrameError::Limit)?)
    }

    pub(crate) fn bag_mark_read_payload() -> Option<Vec<u8>> {
        profile_shell("bag-mark-read.luac")
    }

    #[derive(Default)]
    pub(crate) struct TrainingHudDetails<'a> {
        pub remount: bool,
        pub hidden: bool,
        pub team: Option<&'a astralia_protocol::canonical::SceneTeamBootstrap>,
        pub avatar: u32,
        pub target: Option<(u16, [Option<f64>; 8])>,
        pub consoles: Option<([f32; 3], Option<&'a crate::local_beyond_archive::PublicationFurniture>)>,
        pub equipment: Option<&'a crate::local_beyond_archive::PublicationFurniture>,
    }

    pub(crate) fn training_hud_modules() -> Vec<Vec<u8>> {
        [
            "training-dashboard.luac",
            "training-controls.luac",
            "training-scene-hud.luac",
        ]
        .into_iter()
        .filter_map(profile_shell)
        .collect()
    }

    pub(crate) fn training_settings_payload(shell: &str) -> Option<Vec<u8>> {
        profile_shell(shell)
    }

    pub(crate) fn training_hud_payload(
        snapshot: Option<&astralia_core::domain::TrainingSnapshot>,
        visible: bool,
        stop_url: Option<&str>,
        start_label: Option<&str>,
        decoration: Option<(&crate::local_beyond_archive::PublicationDecoration, astralia_core::Vec3)>,
        details: TrainingHudDetails<'_>,
    ) -> Result<Option<Vec<u8>>, FrameError> {
        let delta = (visible && !details.remount && snapshot.is_some())
            .then(|| profile_shell("training-hud-update.luac"))
            .flatten();
        let Some((bytes, incremental)) = delta
            .map(|bytes| (bytes, true))
            .or_else(|| profile_shell("training-hud.luac").map(|bytes| (bytes, false)))
        else {
            return Ok(None);
        };
        let text = match (visible, snapshot) {
            (false, _) => "hide".into(),
            (true, None) => format!("idle,0,0,0,0,0,0,{}", u8::from(!details.hidden)),
            (true, Some(run)) => format!(
                "{},{},{},{},{},{},{},{}",
                if run.active { "run" } else { "done" },
                run.elapsed_ms,
                run.damage,
                run.hits,
                run.max_hit,
                run.recent_dps,
                run.peak_second,
                u8::from(!details.hidden)
            ),
        };
        let decoration =
            decoration.map(|(item, at)| format!("{},{},{},{},{}", item.prefab_name, item.scale, at.x, at.y, at.z));
        let mut bytes = lua_constant(&bytes, "ASTRALIA_TRAINING_HUD_VALUES", &text)?;
        if !incremental {
            bytes = lua_constant(
                &bytes,
                "ASTRALIA_TRAINING_STOP_URL",
                if stop_url.is_some() { "1" } else { "" },
            )?;
            bytes = lua_constant(&bytes, "ASTRALIA_TRAINING_START_LABEL", start_label.unwrap_or(""))?;
            bytes = lua_constant(
                &bytes,
                "ASTRALIA_TRAINING_DECORATION",
                decoration.as_deref().unwrap_or(""),
            )?;
            let mut stations = String::new();
            let mut party_label = "";
            let mut equipment_label = "";
            if let Some(([x, y, z], party)) = details.consoles {
                stations = format!("{x},{y},{z}");
                if let Some(party) = party {
                    let [x, y, z] = party.position;
                    stations.push_str(&format!(",{x},{y},{z}"));
                    party_label = party
                        .native_options
                        .as_ref()
                        .and_then(|options| options.rows.iter().find(|row| row.active))
                        .map_or("", |row| row.title.as_str());
                }
                if let Some(equipment) = details.equipment {
                    if party.is_none() {
                        stations.push_str(",x,x,x");
                    }
                    let [x, y, z] = equipment.position;
                    stations.push_str(&format!(",{x},{y},{z}"));
                    equipment_label = equipment
                        .native_options
                        .as_ref()
                        .and_then(|options| options.rows.iter().find(|row| row.active))
                        .map_or("", |row| row.title.as_str());
                }
            }
            bytes = lua_constant(&bytes, "ASTRALIA_TRAINING_STATIONS", &stations)?;
            bytes = lua_constant(&bytes, "ASTRALIA_TRAINING_PARTY_LABEL", party_label)?;
            bytes = lua_constant(&bytes, "ASTRALIA_TRAINING_EQUIPMENT_LABEL", equipment_label)?;
        }
        let number = |value: Option<f64>| {
            value
                .filter(|v| v.is_finite())
                .map_or_else(|| "~".into(), |v| format!("{v:.3}"))
        };
        let target = details
            .target
            .map(|(level, values)| {
                std::iter::once(level.to_string())
                    .chain(values.map(|v| number(v.map(|r| r * 100.0))))
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .unwrap_or_default();
        if !incremental {
            bytes = lua_constant(&bytes, "ASTRALIA_TRAINING_TARGET_STATS", &target)?;
        }
        let members: Vec<_> = details
            .team
            .into_iter()
            .flat_map(|team| &team.avatars)
            .take(4)
            .collect();
        let active = members.iter().find(|row| row.avatar_entity == details.avatar);
        let attrs = active
            .and_then(|row| row.avatar_info.as_ref())
            .map(|info| {
                use astralia_protocol::values as v;
                [
                    v::FIGHT_ATTACK,
                    v::FIGHT_BASE_ATTACK,
                    v::FIGHT_DEFENSE,
                    v::FIGHT_BASE_DEFENSE,
                    v::FIGHT_CRITICAL,
                    v::FIGHT_CRITICAL_HURT,
                    v::FIGHT_CHARGE_EFFICIENCY,
                    v::FIGHT_ELEMENT_MASTERY,
                    v::FIGHT_PHYSICAL_ADD_HURT,
                    v::FIGHT_FIRE_ADD_HURT,
                    v::FIGHT_WATER_ADD_HURT,
                    v::FIGHT_ELECTRIC_ADD_HURT,
                    v::FIGHT_ICE_ADD_HURT,
                    v::FIGHT_GRASS_ADD_HURT,
                    v::FIGHT_WIND_ADD_HURT,
                    v::FIGHT_ROCK_ADD_HURT,
                ]
                .into_iter()
                .map(|id| number(info.fight_properties.get(&id).copied().map(f64::from)))
                .collect::<Vec<_>>()
                .join(",")
            })
            .unwrap_or_default();
        bytes = lua_constant(&bytes, "ASTRALIA_TRAINING_AVATAR_STATS", &attrs)?;
        for i in 0..5 {
            let marker = format!("ASTRALIA_TRAINING_MEMBER_{}", i + 1);
            let data = snapshot
                .map(|run| {
                    let contributor = |member: &astralia_protocol::canonical::SceneTeamAvatarProbe| {
                        run.contributors[..4]
                            .iter()
                            .find(|row| row.entity != 0 && row.entity == (member.avatar_entity & 0x07ff_ffff))
                            .copied()
                    };
                    let summed: f64 = members
                        .iter()
                        .filter_map(|member| contributor(member))
                        .map(|row| row.damage)
                        .sum();
                    let row = if i == 4 {
                        let mut row = run.contributors[4];
                        row.damage = (run.damage - summed).max(0.0);
                        row
                    } else {
                        members
                            .get(i)
                            .and_then(|member| contributor(member))
                            .unwrap_or_default()
                    };
                    let mut fields = vec![
                        format!("{:.0}", row.damage),
                        row.hits.to_string(),
                        row.critical.to_string(),
                    ];
                    fields.extend(row.reactions.into_iter().map(|n| n.to_string()));
                    fields.join(",")
                })
                .unwrap_or_default();
            bytes = lua_constant(&bytes, &marker, &data)?;
        }
        Ok(Some(bytes))
    }
    pub(crate) fn exact_artifact_affix_payload(rows: &str) -> Result<Option<Vec<u8>>, FrameError> {
        if let Some(bytes) = profile_shell("artifact-exact-affixes.luac") {
            return Ok(Some(lua_constant(&bytes, "ASTRALIA_EXACT_AFFIX_ROWS", rows)?));
        }
        Ok(None)
    }
    pub(crate) fn stygian_battle_ui_payload() -> Result<Vec<u8>, FrameError> {
        Ok(profile_shell("stygian-battle-ui.luac").ok_or(FrameError::Limit)?)
    }
    pub(crate) fn encounter_event_payload(owner: u32, event: &str, value: u32) -> Result<Vec<u8>, FrameError> {
        encounter_update(&format!("{event}:{owner}:{value}"))
    }
    pub(crate) fn encounter_nail_payload(owner: u32, nail: u32, value: u32) -> Result<Vec<u8>, FrameError> {
        encounter_update(&format!("nail:{owner}:{value}:{nail}"))
    }
    fn encounter_update(command: &str) -> Result<Vec<u8>, FrameError> {
        let source = profile_shell("encounter-event.luac").ok_or(FrameError::Limit)?;
        lua_constant(&source, "ASTRALIA_ENCOUNTER_EVENT", command)
    }
    pub(crate) fn native_boss_combat_payload(exit: bool) -> Result<Vec<u8>, FrameError> {
        boss_panel_payload(if exit { "exit" } else { "watch" })
    }
    pub(crate) fn boss_panel_payload(mode: &str) -> Result<Vec<u8>, FrameError> {
        let base = profile_shell("native-boss-combat.luac").ok_or(FrameError::Limit)?;
        lua_constant(&base, "ASTRALIA_BOSS_COMBAT_MODE", mode)
    }
    pub(crate) fn stygian_ready_payload(digit: Option<u32>) -> Result<Vec<u8>, FrameError> {
        let value = match digit {
            Some(digit @ 1..=3) => digit.to_string(),
            Some(_) => return Err(FrameError::Limit),
            None => "hide".into(),
        };
        stygian_ready_chunk(&value)
    }
    pub(crate) fn stygian_ready_battle_payload() -> Result<Vec<u8>, FrameError> {
        stygian_ready_chunk("battle")
    }
    pub(crate) fn stygian_dash_open_payload() -> Result<Vec<u8>, FrameError> {
        stygian_ready_chunk("dash-open")
    }
    pub(crate) fn stygian_ready_prepared_payload() -> Result<Vec<u8>, FrameError> {
        stygian_ready_chunk("prepared")
    }
    pub(crate) fn stygian_ready_finished_payload() -> Result<Vec<u8>, FrameError> {
        stygian_ready_chunk("finished")
    }
    fn stygian_ready_chunk(value: &str) -> Result<Vec<u8>, FrameError> {
        let base = profile_shell("stygian-ready.luac").ok_or(FrameError::Limit)?;
        lua_constant(&base, "ASTRALIA_STYGIAN_READY_DIGIT", value)
    }
    pub(crate) fn stygian_timer_payload(seconds: i32, initial: bool) -> Result<Vec<u8>, FrameError> {
        if seconds >= 0 && !initial {
            return stygian_timer_sample(&seconds.to_string());
        }
        stygian_timer_chunk(seconds, u8::from(initial))
    }
    pub(crate) fn stygian_ready_refresh_payload() -> Result<Vec<u8>, FrameError> {
        stygian_timer_sample("ready")
    }
    pub(crate) fn stygian_view_probe() -> Result<Vec<u8>, FrameError> {
        stygian_timer_sample("view")
    }
    pub(crate) fn stygian_warm_payload(ticket: &str) -> Result<Vec<u8>, FrameError> {
        stygian_chunk(&format!("-2,1,{ticket}"))
    }
    fn stygian_timer_sample(value: &str) -> Result<Vec<u8>, FrameError> {
        let update = profile_shell("stygian-timer-update.luac").ok_or(FrameError::Limit)?;
        lua_constant(&update, "ASTRALIA_LIGHT_TIMER_VALUES", value)
    }
    pub(crate) fn stygian_timer_start_payload(seconds: i32) -> Result<Vec<u8>, FrameError> {
        stygian_timer_chunk(seconds, 2)
    }
    fn stygian_timer_chunk(seconds: i32, mode: u8) -> Result<Vec<u8>, FrameError> {
        stygian_chunk(&format!("{seconds},{mode}"))
    }
    fn stygian_chunk(sample: &str) -> Result<Vec<u8>, FrameError> {
        let base = profile_shell("stygian-timer.luac").ok_or(FrameError::Limit)?;
        lua_constant(&base, "ASTRALIA_LIGHT_TIMER_VALUES", sample)
    }
    pub(crate) fn gacha_banner_payload() -> Option<Vec<u8>> {
        bind_banner(profile_shell("gacha-banner.luac")?)
    }

    pub(crate) fn gacha_refresh_payload() -> Option<Vec<u8>> {
        profile_shell("gacha-refresh.luac")
    }

    fn bind_banner(mut base: Vec<u8>) -> Option<Vec<u8>> {
        let profile = astralia_protocol::canonical::profile_resources::loaded()?;
        let mut rows = Vec::new();
        let mut mixed = None;
        for banner in &profile.extended_gameplay.as_ref()?.gacha_banners {
            if !banner.avatar_cards.is_empty() {
                mixed = Some(banner.title_id.as_str());
            }
            if banner.artwork.is_empty() || banner.artwork.len() != banner.five_stars.len() {
                continue;
            }
            let panel = banner.prefab.strip_prefix("GachaShowPanel_").unwrap_or(&banner.panel);
            if panel.is_empty() || !panel.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                continue;
            }
            let Some(style) = banner.presentation.as_ref() else {
                continue;
            };
            let valid_hash = |value: &str| value.parse::<u64>().is_ok_and(|id| id != 0);
            if !banner.artwork.iter().all(|s| valid_hash(s)) {
                continue;
            }
            let preview = &banner.preview;
            if preview.contains(['|', ';']) {
                continue;
            }
            match style.kind.as_str() {
                "avatar"
                    if banner.artwork.len() == 1
                        && valid_hash(&style.tab)
                        && !style.element.is_empty()
                        && style.element.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') =>
                {
                    rows.push(format!(
                        "{panel}|@avatar|{}|{}|{}|{preview}|{}",
                        banner.artwork[0],
                        style.tab,
                        style.element,
                        banner.four_stars.len()
                    ));
                }
                "weapon" => {
                    for hash in &banner.artwork {
                        rows.push(format!(
                            "{panel}|@weapon|{hash}|||{preview}|{}",
                            banner.four_stars.len()
                        ));
                    }
                }
                _ => (),
            }
        }
        if rows.is_empty() && mixed.is_none() {
            return None;
        }
        if let Some(title) = mixed {
            match lua_constant(&base, "ASTRALIA_MIXED_WISH_TITLE", title) {
                Ok(bytes) => base = bytes,
                Err(_) => (),
            }
        }
        let rows = rows.join(";");
        match lua_ascii_parts(base, "ASTRALIA_WISH_ELEMENT_PICKUPS", &rows) {
            Ok(bytes) => Some(bytes),
            Err(_) => None,
        }
    }
    pub(crate) fn player_name(preset: u8) -> &'static str {
        match preset {
            2 => "Player 2",
            3 => "Player 3",
            4 => "Player 4",
            _ => "Player",
        }
    }
    pub(crate) fn wire_player_payload(preset: u8) -> Result<Vec<u8>, FrameError> {
        wire_uid_payload(&player_watermark(preset)?)
    }
    pub(crate) fn wire_uid_payload(options: &crate::watermark::Options) -> Result<Vec<u8>, FrameError> {
        let base = profile_shell("uid-layout.luac").ok_or(FrameError::Limit)?;
        lua_constant(&base, "ASTRALIA_UID_DISPLAY_VALUE", &options.wire_text())
    }
    pub(crate) fn wire_custom_uid_payload(
        base: &crate::watermark::Options,
        text: &str,
    ) -> Result<Vec<u8>, FrameError> {
        let mut custom = base.clone();
        custom.enabled = true;
        custom.text = text.to_owned();
        wire_uid_payload(&custom)
    }
    fn player_watermark(preset: u8) -> Result<crate::watermark::Options, FrameError> {
        if !(1..=4).contains(&preset) {
            return Err(FrameError::Limit);
        }
        let name = player_name(preset);
        Ok(crate::watermark::Options {
            text: name.into(),
            color: "#FFD400".into(),
            gradient_to: "#FFF176".into(),
            ..Default::default()
        })
    }
    pub(crate) fn clear_payload() -> Vec<u8> {
        let ids = astralia_core::command::added_npc_ids()
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let mut chunk = profile_shell("npc-clear.luac").unwrap_or_default();
        let marker = b"ASTRALIA_NPC_IDS";
        if let Some(at) = chunk.windows(marker.len()).position(|b| b == marker) {
            let mut encoded = vec![255];
            encoded.extend_from_slice(&((ids.len() + 1) as u64).to_le_bytes());
            encoded.extend_from_slice(ids.as_bytes());
            chunk.splice(at - 1..at + marker.len(), encoded);
        }
        chunk
    }

    pub(crate) fn payload(id: u32, scene: u32, position: Vec3) -> Result<Vec<u8>, FrameError> {
        if !astralia_core::command::added_npc_ids().contains(&id)
            || scene == 0
            || !position.within_bounds(astralia_core::MAX_TRANSFORM_COMPONENT)
        {
            return Err(FrameError::Limit);
        }
        let mut chunk = profile_shell("npc-spawn.luac").ok_or(FrameError::Limit)?;
        for (marker, value) in [
            ("ASTRALIA_NPC_ID", id.to_string()),
            ("ASTRALIA_NPC_SCENE", scene.to_string()),
            ("ASTRALIA_NPC_X", position.x.to_string()),
            ("ASTRALIA_NPC_Y", position.y.to_string()),
            ("ASTRALIA_NPC_Z", position.z.to_string()),
        ] {
            let offsets: Vec<_> = chunk
                .windows(marker.len())
                .enumerate()
                .filter(|(i, bytes)| {
                    *i >= 2
                        && *bytes == marker.as_bytes()
                        && chunk[*i - 2] == 4
                        && usize::from(chunk[*i - 1]) == marker.len() + 1
                })
                .map(|(i, _)| i)
                .collect();
            let [offset] = offsets.as_slice() else {
                return Err(FrameError::Limit);
            };
            if value.len() >= 254 {
                return Err(FrameError::Limit);
            }
            chunk[*offset - 1] = (value.len() + 1) as u8;
            chunk.splice(*offset..*offset + marker.len(), value.bytes());
        }
        Ok(chunk)
    }
}

mod wish_web;
pub(crate) mod screen_control {
    use std::sync::Mutex;

    #[derive(Default)]
    struct Presets {
        current: Option<u8>,
        pending: Option<u8>,
    }

    impl Presets {
        fn submit(&mut self, preset: u8) -> bool {
            if let Some(current) = self.current {
                self.pending = (current != preset).then_some(preset);
                return false;
            }
            self.current = Some(preset);
            true
        }

        fn finish(&mut self) -> Option<u8> {
            self.current = self.pending.take();
            self.current
        }
    }

    static QUEUE: Mutex<Presets> = Mutex::new(Presets {
        current: None,
        pending: None,
    });

    pub fn request(preset: u8) {
        if !(1..=5).contains(&preset) {
            return;
        }
        let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
        if !queue.submit(preset) {
            return;
        }
        let spawned = std::thread::Builder::new()
            .name("astralia-screen-preset".into())
            .spawn(move || {
                let mut next = Some(preset);
                while let Some(preset) = next {
                    match run_helper(preset) {
                        Ok(output) if output.status.success() => (),
                        Ok(_output) => (),
                        Err(_) => (),
                    }
                    next = QUEUE.lock().unwrap_or_else(|e| e.into_inner()).finish();
                }
            });
        if let Err(_) = spawned {
            queue.finish();
        }
    }

    fn run_helper(preset: u8) -> std::io::Result<std::process::Output> {
        let executable = std::env::current_exe()?;
        #[cfg(windows)]
        if let Some(bin) = executable.parent() {
            for helper in std::iter::once(bin.join("mizuki.exe")).chain(
                executable
                    .ancestors()
                    .map(|dir| dir.join("local/runtime/mizuki/deployed/screen/mizuki.exe")),
            ) {
                if helper.is_file() {
                    return std::process::Command::new(helper).arg(preset.to_string()).output();
                }
            }
        }
        let root = executable.ancestors().nth(3).ok_or_else(|| std::io::Error::other(""))?;
        let shared = root.join("local/runtime/mizuki/deployed/screen/screen-preset");
        let helper = if shared.is_file() {
            shared
        } else {
            root.join("mizuki/screen/private/screen-preset")
        };
        std::process::Command::new(helper).arg(preset.to_string()).output()
    }
}

pub(crate) mod shards {

    use std::pin::Pin;
    use std::task::{Context, Poll};

    use futures_util::Stream;
    use tokio::sync::mpsc;

    pub struct ChannelStream<T> {
        inner: mpsc::Receiver<T>,
    }

    impl<T> ChannelStream<T> {
        pub fn new(inner: mpsc::Receiver<T>) -> Self {
            Self { inner }
        }
    }

    impl<T> Stream for ChannelStream<T> {
        type Item = T;

        fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<T>> {
            self.get_mut().inner.poll_recv(cx)
        }
    }

    pub type OutputStream<T> = futures_util::stream::SelectAll<ChannelStream<T>>;

    pub fn merge<T>(receivers: Vec<mpsc::Receiver<T>>) -> OutputStream<T> {
        futures_util::stream::select_all(receivers.into_iter().map(ChannelStream::new).collect::<Vec<_>>())
    }

    pub fn owner_index(slot: u32, shards: usize) -> usize {
        (slot as usize) % shards
    }

    pub fn owner<T>(items: &[T], session: astralia_core::SessionKey) -> &T {
        &items[owner_index(session.slot, items.len())]
    }
}
