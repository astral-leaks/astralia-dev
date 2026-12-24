use super::*;
use astralia_core::{
    Vec3,
    command::{Parsed, QuestAction},
    domain::TransferPoint,
};
use astralia_protocol::{
    canonical::{self as cn, quests as q},
    frame::FrameError,
};

#[derive(Clone, Copy)]
struct Prompt {
    index: usize,
    entity: u32,
    model: u32,
    position: [f32; 3],
}

#[derive(Default)]
pub(super) struct Replay {
    saved: Option<(QuestReplaySnapshot, bool)>,
    pub(super) published: Option<u32>,
    target: Option<(u32, u32)>,
    initial_jump: bool,
    scene_prepared: bool,
    loading: Option<(u32, u32)>,
    blocked: bool,
    counts: Vec<u32>,
    dirty: bool,
    skip: bool,
    wave: Option<u32>,
    guard_entity: Option<u32>,
    pending_cut: bool,
    release_fade_at: Option<u64>,
    pub(super) device_destroyed: bool,
    exit_armed: bool,
    device_states: std::collections::BTreeMap<(u32, u32), u32>,
    fixed_devices: std::collections::BTreeSet<(u32, u32)>,
    landing: Option<TransferPoint>,
    requested: Vec<(u32, Option<Vec3>)>,
    live: std::collections::BTreeMap<u32, u32>,
    reinforce: bool,
    pub(super) actors_after: u64,
    talk_request: Option<u64>,
    talk_sent: Option<u64>,
    prompt: Option<Prompt>,
    party_checked: bool,
    activated_at: u64,
    fade_at: Option<u64>,
    transfer_sent: bool,
    labels_at: u64,
    origin: u32,
    finished: std::collections::BTreeSet<u32>,
}
pub(super) fn enabled(s: &SessionState) -> bool {
    matches!(s.wire_aq_stage, q::AqStage::Parent(_))
}
fn current(s: &SessionState) -> Option<&'static q::AqSub> {
    if !enabled(s) {
        return None;
    }
    q::step(*s.wire_aq_active.first()?)
}
pub(super) fn dungeon(s: &SessionState, scene: u32) -> Option<u32> {
    s.replay
        .target
        .filter(|&(dest, d)| enabled(s) && dest == scene && d != 0)
        .map(|v| v.1)
}
pub(super) fn take_loading(s: &mut SessionState, scene: u32, point: Option<u32>) -> u32 {
    s.replay
        .loading
        .take()
        .filter(|(dest, _)| {
            *dest == scene && matches!(point, Some(LOCAL_QUEST_TRANSFER_POINT | LOCAL_QUEST_DUNGEON_POINT))
        })
        .map_or(0, |(_, id)| id)
}
fn landing(link: &q::QuestContinuation) -> TransferPoint {
    TransferPoint {
        scene: link.scene,
        point: LOCAL_QUEST_TRANSFER_POINT,
        position: vec(link.position),
        rotation: vec(link.rotation),
    }
}
pub(super) fn finish_transition(s: &mut SessionState, quest: u32, point: u32, template: u32) -> bool {
    let Some(r) = current(s) else { return false };
    if !s.replay.pending_cut || !s.wire_scene_ready || quest != r.sub || s.replay.published != Some(quest) {
        return false;
    }
    let Some(link) = r.rules.continuation.as_ref().filter(|v| v.point == point) else {
        return false;
    };
    queue_loading(s, link.scene, template);
    s.basic_features
        .extended
        .completed_cutscenes
        .insert(r.rules.transition_cutscene);
    true
}
pub(super) fn transmit(s: &SessionState, quest: u32, point: u32) -> Option<TransferPoint> {
    if s.replay.pending_cut {
        return None;
    }
    if !enabled(s) || point == 0 || !(s.replay.published == Some(quest) || s.wire_aq_last_finished == Some(quest))
    {
        return None;
    }
    let mut dest = q::quest_transmit(quest, point).or_else(|| story_destination(s, current(s)?))?;
    dest.point = if dungeon(s, dest.scene).is_some() && dest.scene != s.wire_scene {
        LOCAL_QUEST_DUNGEON_POINT
    } else {
        LOCAL_QUEST_TRANSFER_POINT
    };
    Some(dest)
}
pub(super) fn queue_loading(s: &mut SessionState, dest: u32, template: u32) {
    s.replay.loading = Some((dest, template));
}
fn status(s: &SessionState) -> String {
    let Some(r) = current(s) else {
        return String::new();
    };
    let mut text = format!("{}　{}", r.rules.quest_title, r.rules.objective_text)
        .trim()
        .to_owned();
    for (i, c) in r.rules.conditions.iter().enumerate() {
        let name = if c.4.is_empty() { c.2.to_string() } else { c.4.clone() };
        text.push_str(&format!(
            "\n{} {} {}/{}",
            c.0.trim_start_matches("QUEST_CONTENT_"),
            name,
            s.replay.counts.get(i).copied().unwrap_or_default(),
            c.3
        ));
    }
    text
}
pub(super) fn chat(s: &mut SessionState, text: &str, now: u64) -> (String, Option<Command>) {
    let lang = s.basic_features.chat_language;
    let report = |s: &SessionState| {
        let info = status(s);
        lang.render(
            "quest",
            &[
                ("status", if info.is_empty() { "-".into() } else { info }),
                ("id", current(s).map_or(0, |r| r.sub).to_string()),
            ],
        )
    };
    let action = match astralia_core::command::parse(text) {
        Ok(Parsed::Quest(a)) => a,
        Err(err) => return (lang.error(text, err), None),
        _ => return (report(s), None),
    };
    let dismiss;
    match action {
        QuestAction::Status => return (report(s), None),
        QuestAction::Talk => {
            let Some(r) = current(s).filter(|r| {
                s.replay.scene_prepared
                    && s.wire_scene_ready
                    && s.replay.published == Some(r.sub)
                    && !s.replay.skip
                    && !s.replay.dirty
                    && r.npcs.is_empty()
                    && !r.rules.actor_script.is_empty()
                    && r.rules.talk_anchor.as_ref().is_some_and(|a| a.readable)
            }) else {
                return (lang.msg("unavailable"), None);
            };
            if !near_talk(s, r) {
                return (lang.msg("unavailable"), None);
            }
            if s.replay.talk_sent.is_some_and(|at| now.saturating_sub(at) < 5000) || s.replay.talk_request.is_some() {
                return (lang.msg("unavailable"), None);
            }
            s.replay.talk_request = Some(now);
            s.replay.actors_after = now;
            return (lang.msg("talk"), None);
        }
        QuestAction::Next => {
            if current(s).is_some() {
                s.replay.skip = true;
                return (lang.msg("next"), None);
            }
        }
        QuestAction::Stop => {
            if let Some((old, delivered)) = s.replay.saved.take() {
                dismiss = s.replay.wave.map(|quest| Command::QuestEncounterDismiss { quest });
                s.replay = Replay::default();
                s.wire_aq_stage = old.stage;
                s.wire_aq_pos = old.pos;
                s.wire_aq_active = old.active;
                s.wire_aq_closed = old.closed;
                s.wire_aq_last_finished = old.last_finished;
                s.wire_aq_checkpoint = old.checkpoint;
                s.wire_aq_delivered = delivered;
                s.wire_aq_placed_step = None;
                s.wire_aq_transfer_retry_at = 0;
                return (lang.msg("stop"), dismiss);
            }
        }
        QuestAction::Start(id) | QuestAction::Sub(id) => {
            let start = if matches!(action, QuestAction::Sub(_)) {
                q::replay_sub(id)
            } else {
                q::replay_start(id)
            };
            let Some((stage, pos)) = start else {
                return (lang.msg("unavailable"), None);
            };
            let walk = q::chain_walk(stage);
            let Some(step) = walk.get(pos - 1) else {
                return (lang.msg("unavailable"), None);
            };
            if enabled(s)
                && s.wire_aq_active.first() == Some(&step.sub)
                && (s.replay.initial_jump
                    || (s.replay.published == Some(step.sub)
                        && (!s.replay.scene_prepared
                            || s.replay.target.is_some_and(|(scene, _)| scene == s.wire_scene))))
                && !s.replay.blocked
            {
                return (report(s), None);
            }
            let saved = s.replay.saved.take().unwrap_or_else(|| {
                (
                    QuestReplaySnapshot {
                        stage: s.wire_aq_stage,
                        pos: s.wire_aq_pos,
                        active: s.wire_aq_active.clone(),
                        closed: s.wire_aq_closed,
                        last_finished: s.wire_aq_last_finished,
                        checkpoint: s.wire_aq_checkpoint.take(),
                    },
                    s.wire_aq_delivered,
                )
            });
            dismiss = s
                .replay
                .wave
                .or_else(|| s.wire_aq_encounter.take().map(|v| v.0))
                .map(|quest| Command::QuestEncounterDismiss { quest });
            s.replay = Replay {
                saved: Some(saved),
                initial_jump: true,
                origin: s.wire_scene,
                finished: walk.iter().take(pos - 1).map(|step| step.sub).collect(),
                ..Default::default()
            };
            s.wire_aq_stage = stage;
            s.wire_aq_pos = pos;
            s.wire_aq_closed = 0;
            s.wire_aq_active = vec![step.sub];
            s.wire_aq_last_finished = None;
            s.wire_aq_placed_step = None;
            s.wire_aq_step_since = now;
            s.wire_aq_delivered = true;
            s.wire_aq_transfer_retry_at = 0;
            return (
                lang.render(
                    if matches!(action, QuestAction::Sub(_)) {
                        "subquest"
                    } else {
                        "start"
                    },
                    &[("id", id.to_string())],
                ),
                dismiss,
            );
        }
    }
    (lang.msg("unavailable"), None)
}
fn vec([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3 { x, y, z }
}
pub(super) fn nearest_rows(rows: &str, origin: [f32; 3]) -> String {
    let mut ranked = rows
        .split_inclusive(';')
        .enumerate()
        .map(|(i, row)| {
            let mut distance = -1.;
            if row.starts_with("n,") || row.starts_with("g,") {
                distance = row
                    .split(',')
                    .skip(6)
                    .zip(origin)
                    .map(|(v, o)| (v.parse::<f32>().unwrap_or(f32::INFINITY) - o).powi(2))
                    .sum::<f32>();
            }
            (i, row, distance)
        })
        .collect::<Vec<_>>();
    ranked.sort_by(|a, b| a.2.total_cmp(&b.2));
    let mut left = crate::npc::QUEST_ROW_CAPACITY;
    ranked.retain(|(_, row, _)| {
        if row.len() > left {
            return false;
        }
        left -= row.len();
        true
    });
    ranked.sort_by_key(|v| v.0);
    ranked.into_iter().map(|(_, row, _)| row).collect()
}
pub(super) fn accept_talk(s: &mut SessionState, talk: u32, now: u64) {
    if enabled(s) || !s.wire_scene_ready || !s.wire_aq_active.is_empty() || talk == 0 {
        return;
    }
    let Some(profile) = cn::profile_resources::loaded() else {
        return;
    };
    let Some(catalog) = profile.all_quests.as_ref() else {
        return;
    };
    let mut matches = catalog
        .acceptance_triggers
        .iter()
        .filter(|m| {
            m.scene == s.wire_scene
                && m.intro != 0
                && q::step(m.intro).is_some_and(|r| r.hidden && r.content == 2 && r.param == talk)
                && wire_quest_near_destination(
                    s,
                    TransferPoint {
                        scene: m.scene,
                        point: 0,
                        position: vec(m.position),
                        rotation: vec([0.; 3]),
                    },
                    80.,
                )
        })
        .map(|m| m.intro);
    let Some(sub) = matches.next() else { return };
    if matches.any(|other| other != sub) {
        return;
    }
    let Some(r) = q::step(sub) else { return };
    chat(s, &format!("/quest sub {sub}"), now);
    if current(s).map(|v| v.sub) != Some(sub) {
        return;
    }
    s.replay.initial_jump = false;
    s.replay.published = Some(sub);
    s.replay.target = Some((s.wire_scene, 0));
    s.replay.activated_at = now;
    s.replay.scene_prepared = true;
    s.replay.counts.resize(r.rules.conditions.len(), 0);
}
fn scene_target(c: &q::QuestCondition) -> bool {
    matches!(
        c.0.as_str(),
        "QUEST_CONTENT_PRESENT_AT_SPECIFIC_SCENE"
            | "QUEST_CONTENT_ENTER_ROOM"
            | "QUEST_CONTENT_ENTER_MY_WORLD_SCENE"
            | "QUEST_CONTENT_ENTER_MY_WORLD"
    )
}
fn destination(r: &q::AqSub, here: u32) -> Result<(u32, u32, Option<TransferPoint>), String> {
    if let Some(c) = r.rules.conditions.iter().find(|c| {
        matches!(
            c.0.as_str(),
            "QUEST_CONTENT_ENTER_DUNGEON" | "QUEST_CONTENT_FINISH_DUNGEON"
        ) && c.2 != 0
    }) {
        let a = cn::world::dungeon_destination(c.2).ok_or("")?;
        let xyz = |v: cn::SceneVector| Vec3 {
            x: v.axis_a,
            y: v.axis_b,
            z: v.axis_c,
        };
        return Ok((
            a.scene,
            c.2,
            Some(TransferPoint {
                scene: a.scene,
                point: LOCAL_QUEST_DUNGEON_POINT,
                position: xyz(a.motion.position.unwrap_or_default()),
                rotation: xyz(a.motion.rotation.unwrap_or_default()),
            }),
        ));
    }
    let anchor = r.rules.talk_anchor.as_ref();
    let guide = q::quest_guide(r.sub);
    let mut scene = r
        .rules
        .conditions
        .iter()
        .find(|c| scene_target(c) && c.2 != 0)
        .map_or(r.guide_scene, |c| c.2);
    let obj = r.rules.enemies.first().or_else(|| r.rules.devices.first());
    if scene == 0 {
        scene = anchor
            .map(|a| a.scene)
            .or_else(|| guide.map(|g| g.0))
            .or_else(|| obj.map(|o| o.1))
            .or_else(|| r.transfers.first().map(|t| t.scene))
            .filter(|&s| s != 0)
            .unwrap_or(here)
    }
    let objective = projectile_trial::objective(scene) == Some(r.sub);
    let target = if objective {
        cn::world::point_destination(scene, 0)
    } else if let Some(a) = anchor.filter(|a| a.scene == scene) {
        let [x, y, z] = a.stand;
        let facing = (a.position[0] - x).atan2(a.position[2] - z).to_degrees();
        Some(TransferPoint {
            scene,
            point: 0,
            position: vec([x, y, z]),
            rotation: vec([0., facing, 0.]),
        })
    } else if let Some((_, p)) = guide.filter(|g| g.0 == scene) {
        let approach = r.rules.combat_device.as_ref().and_then(|v| v.approach);
        let rotation = approach.map(|start| [0., (p[0] - start[0]).atan2(p[2] - start[2]).to_degrees(), 0.]);
        Some(TransferPoint {
            scene,
            position: vec(approach.unwrap_or(p)),
            rotation: vec(rotation.or(r.rules.guide_rotation).unwrap_or_default()),
            point: 0,
        })
    } else if let Some(t) = r.transfers.iter().find(|t| t.scene == scene) {
        Some(*t)
    } else if let Some(o) = obj.filter(|o| o.1 == scene) {
        Some(TransferPoint {
            scene,
            position: vec([o.2, o.3, o.4]),
            rotation: vec([o.5, o.6, o.7]),
            point: 0,
        })
    } else {
        None
    };
    let target = target
        .or_else(|| {
            let res = cn::profile_resources::loaded()?;
            let m = res
                .all_quests
                .as_ref()?
                .acceptance_triggers
                .iter()
                .find(|m| m.scene == scene && m.intro == r.sub)?;
            Some(TransferPoint {
                scene,
                point: 0,
                position: vec(m.position),
                rotation: vec([0.; 3]),
            })
        })
        .or_else(|| {
            (scene != here)
                .then(|| cn::world::point_destination(scene, 0))
                .flatten()
        });
    if scene != here && target.is_none() {
        return Err(String::new());
    }
    let dungeon = cn::profile_resources::loaded()
        .and_then(|res| {
            let mut matches = res.dungeon_entry_index.iter().filter(|(_, v)| v.0 == scene);
            let id = *matches.next()?.0;
            matches.next().is_none().then_some(id)
        })
        .unwrap_or_default();
    Ok((
        scene,
        dungeon,
        target.map(|mut t| {
            t.point = if dungeon != 0 {
                LOCAL_QUEST_DUNGEON_POINT
            } else {
                LOCAL_QUEST_TRANSFER_POINT
            };
            t
        }),
    ))
}
pub(super) fn dungeon_exit(s: &SessionState) -> Option<TransferPoint> {
    if s.wire_personal_jump.is_some() || s.wire_open_dungeon_entry.is_some() || s.wire_aq_dungeon_entry.is_some() {
        return None;
    }
    current(s).and_then(|r| story_destination(s, r)).or_else(|| {
        s.wire_dungeon_return
            .filter(|p| p.scene != 0 && p.scene != s.wire_scene)
    })
}
fn story_destination(s: &SessionState, r: &q::AqSub) -> Option<TransferPoint> {
    let (scene, d) = s.replay.target?;
    let last = s.wire_aq_last_finished.and_then(q::step)?;
    if scene == s.wire_scene
        || s.replay.origin != s.wire_scene
        || !matches!(last.content, 2 | 4)
        || !matches!(r.content, 2 | 4)
        || s.replay.published != Some(r.sub)
    {
        return None;
    }
    let mut candidates = last.transfers.iter().chain(&r.transfers).filter(|t| t.scene == scene);
    if let Some(&mut_point) = candidates.next() {
        if candidates.any(|t| t.position != mut_point.position) {
            return None;
        }
        let mut t = mut_point;
        t.point = if d != 0 {
            LOCAL_QUEST_DUNGEON_POINT
        } else {
            LOCAL_QUEST_TRANSFER_POINT
        };
        return Some(t);
    }
    destination(r, s.wire_scene).ok()?.2.filter(|t| t.scene == scene)
}

fn near_talk(s: &SessionState, r: &q::AqSub) -> bool {
    r.rules.talk_anchor.as_ref().is_some_and(|a| {
        wire_quest_near_destination(
            s,
            TransferPoint {
                scene: a.scene,
                point: 0,
                position: vec(a.position),
                rotation: vec(a.rotation),
            },
            4.,
        )
    })
}

pub(super) fn local_actors(s: &SessionState, r: &q::AqSub, rows: &mut String) {
    use std::fmt::Write;
    let Some(a) = r.rules.talk_anchor.as_ref() else {
        return;
    };
    if a.scene != s.wire_scene || !r.npcs.is_empty() {
        return;
    }
    let Some(parent) = q::parent_of(r.sub) else {
        return;
    };
    let safe = |v: &str| !v.is_empty() && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !safe(&a.alias) {
        return;
    }
    let [x, y, z] = a.position;
    let [rx, ry, rz] = a.rotation;
    let _ = write!(
        rows,
        "n,{},{},{},0,{parent},{x},{y},{z},{rx},{ry},{rz},{},{};",
        a.alias,
        a.npc,
        a.scene,
        u8::from(a.fsm),
        u8::from(a.readable)
    );
    let automatic = a.automatic
        && s.replay.talk_sent.is_none()
        && !s.basic_features.is_paused
        && !s.replay.skip
        && !complete(r, &s.replay.counts);
    if (s.replay.talk_request.is_some() || automatic)
        && (a.readable || automatic)
        && safe(&r.rules.actor_script)
        && near_talk(s, r)
    {
        let _ = write!(
            rows,
            "t,{},{},{},{},{parent},{},{};",
            a.alias,
            a.id,
            a.scene,
            r.rules.actor_script,
            s.replay.talk_request.unwrap_or(s.replay.activated_at),
            u8::from(automatic)
        );
    }
}
pub(super) fn sent_actors(s: &mut SessionState, rows: &str, now: u64) {
    if rows.split(';').any(|row| row.starts_with("t,")) {
        s.replay.talk_sent = Some(now);
        s.replay.talk_request = None;
    }
}
fn approached(s: &SessionState, r: &q::AqSub, now: u64) -> bool {
    if r.rules.approach_talk == 0
        || s.basic_features.is_paused
        || now.saturating_sub(s.replay.activated_at) < 750
        || projectile_trial::has_scene(s.wire_scene)
    {
        return false;
    }
    let Some(position) = r.guide_position else {
        return false;
    };
    let Some(next) = q::step(r.rules.approach_talk) else {
        return false;
    };
    if next.rules.talk_anchor.as_ref().is_some_and(|a| a.automatic) {
        return q::parent_of(next.sub) == q::parent_of(r.sub) && near_talk(s, next);
    }
    r.rules.guide_range > 0
        && q::parent_of(next.sub) == q::parent_of(r.sub)
        && next
            .rules
            .talk_anchor
            .as_ref()
            .is_some_and(|a| a.scene == r.guide_scene)
        && wire_quest_near_destination(
            s,
            TransferPoint {
                scene: r.guide_scene,
                point: 0,
                position: vec(position),
                rotation: vec([0.; 3]),
            },
            r.rules.guide_range as f32,
        )
}

fn update(s: &mut SessionState, n: u32, accept: impl Fn(&q::QuestCondition) -> bool) {
    if n == 0 || !s.wire_scene_ready {
        return;
    }
    let Some(r) = current(s) else { return };
    if s.replay.published != Some(r.sub) || s.replay.target.map(|t| t.0) != Some(s.wire_scene) {
        return;
    }
    for (c, value) in r.rules.conditions.iter().zip(&mut s.replay.counts) {
        if *value < c.3 && accept(c) {
            *value = value.saturating_add(n).min(c.3);
            s.replay.dirty = true;
        }
    }
}
pub(super) fn widget_used(s: &mut SessionState, material: u32) {
    update(s, 1, |c| c.0 == "QUEST_CONTENT_USE_WIDGET" && c.2 == material);
}
pub(super) fn party_locked(s: &SessionState) -> bool {
    current(s).is_some_and(|row| {
        row.rules.party_locked
            && s.replay.published == Some(row.sub)
            && s.replay.target.is_some_and(|(scene, _)| scene == s.wire_scene)
    })
}
fn regional_profile(s: &SessionState) -> Option<(&'static [String], &'static [String])> {
    let row = current(s)?;
    let (scene, gate, team, avatar) = row.rules.regional_abilities.as_ref()?;
    let inherited = q::parent_of(*gate).is_some_and(|parent| Some(parent) != q::parent_of(row.sub));
    if s.wire_scene != *scene
        || !(inherited || s.replay.finished.contains(gate))
        || !s.wire_scene_ready
        || projectile_trial::has_scene(*scene)
    {
        return None;
    }
    Some((team, avatar))
}
fn show_journal(s: &SessionState, book: &cn::profile_resources::RegionJournal) -> bool {
    if !s.wire_scene_ready || book.scene != s.wire_scene {
        return false;
    }
    if let Some((scene, area)) = s.basic_features.journal_area.filter(|&(scene, _)| scene == book.scene) {
        return scene == s.wire_scene && book.areas.contains(&area);
    }
    let Some(p) = s.wire_avatar.as_ref().and_then(|(_, m)| m.position.as_ref()) else {
        return false;
    };
    let mut found = false;
    for &(id, x, z, x2, z2) in &book.bounds {
        if (x..=x2).contains(&p.axis_a) && (z..=z2).contains(&p.axis_c) {
            if !book.areas.contains(&id) {
                return false;
            }
            found = true;
        }
    }
    found
}
pub(super) fn regional_skills(
    s: &mut SessionState,
    buf: &mut BytesMut,
    pending: &mut VecDeque<NetworkCommand>,
    limits: Limits,
    leave: bool,
) -> Result<(), FrameError> {
    use astralia_protocol::resource::ability_hash;
    let profile = if leave { None } else { regional_profile(s) };
    if leave {
        s.basic_features.journal_area = None;
    }
    let resources = cn::profile_resources::loaded();
    let journal = resources
        .as_ref()
        .and_then(|r| r.open_states.as_ref())
        .and_then(|o| o.region_journals.iter().find(|book| !leave && show_journal(s, book)));
    if profile.is_none()
        && journal.is_none()
        && s.basic_features.journal_visible.is_none()
        && s.basic_features.quest_ability_instances.is_empty()
    {
        return Ok(());
    }
    if profile.is_some()
        && (!s.replay.scene_prepared
            || s.replay.initial_jump
            || s.replay.published != s.wire_aq_active.first().copied())
    {
        return Ok(());
    }
    let mut packets = vec![];
    let mut owned = std::mem::take(&mut s.basic_features.quest_ability_instances);
    let mut sync = |entity: u32,
                    mut base: cn::AbilityControl,
                    desired: &[String],
                    mut member: Option<&mut cn::SceneTeamAvatarProbe>| {
        if entity == 0 {
            return;
        }
        let mut displaced = false;
        if let Some(old) = owned.get(&entity).filter(|_| member.is_some()) {
            let count = base.embryos.len();
            base.embryos.retain(|e| {
                !old.iter()
                    .any(|(id, name)| *id == e.id && e.name_hash == ability_hash(name))
            });
            displaced = count - base.embryos.len() != old.len();
        }
        let missing = |name: &&String| !base.embryos.iter().any(|e| e.name_hash == ability_hash(name));
        if !displaced
            && owned
                .get(&entity)
                .is_some_and(|old| old.iter().map(|v| &v.1).eq(desired.iter().filter(missing)))
        {
            return;
        }
        if let Some(old) = owned.remove(&entity) {
            let mut remove = vec![];
            for (id, name) in &old {
                if base.embryos.iter().any(|e| e.id == *id) {
                    continue;
                }
                if let Some(m) = member.as_deref_mut() {
                    conditional_effects::remove_registration(m, *id);
                }
                remove.push((*id, name.as_str()));
            }
            if !remove.is_empty() {
                projectile_trial::dynamic_control(&mut packets, entity, base.clone(), false, remove.into_iter());
            }
        }
        let mut available = (1..=u16::MAX as u32)
            .rev()
            .filter(|id| !base.embryos.iter().any(|e| e.id == *id));
        let mut added = Vec::new();
        for name in desired.iter().filter(missing) {
            let Some(id) = available.next() else { return };
            added.push((id, name.clone()));
        }
        if !added.is_empty() {
            if let Some(m) = member {
                for (id, name) in &added {
                    conditional_effects::overlay_ability(m, *id, name, &[]);
                }
            }
            projectile_trial::dynamic_control(
                &mut packets,
                entity,
                base,
                true,
                added.iter().map(|(id, name)| (*id, name.as_str())),
            );
            owned.insert(entity, added);
        }
    };
    let (team, avatar) = profile.unwrap_or_default();
    let mut desired = team.to_vec();
    if let Some(book) = journal
        && !desired.contains(&book.ability)
    {
        desired.push(book.ability.clone());
    }
    let team = desired.as_slice();
    if !team.is_empty() {
        sync(cn::LOCAL_TEAM_ENTITY, projectile_trial::team_control(s), team, None);
    }
    if let Some(party) = s.wire_team.as_mut() {
        for member in &mut party.avatars {
            sync(
                member.avatar_entity,
                member.control.clone().unwrap_or_default(),
                avatar,
                Some(member),
            );
        }
    }
    if team.is_empty() {
        sync(cn::LOCAL_TEAM_ENTITY, projectile_trial::team_control(s), team, None);
    }
    let visible = journal.map(|b| (b.key.clone(), b.inactive));
    if visible != s.basic_features.journal_visible {
        use cn::native_abilities as ab;
        use prost::Message;
        if let Some((key, off)) = s.basic_features.journal_visible.take() {
            packets.push((ab::INVOCATIONS, ab::team_global_invoke(&key, off).encode_to_vec()));
        }
        if let Some(book) = journal {
            packets.push((
                ab::INVOCATIONS,
                ab::team_global_invoke(&book.key, book.active).encode_to_vec(),
            ));
        }
        s.basic_features.journal_visible = visible;
    }
    owned.retain(|id, _| {
        *id == cn::LOCAL_TEAM_ENTITY
            || s.wire_team
                .as_ref()
                .is_some_and(|team| team.avatars.iter().any(|m| m.avatar_entity == *id))
    });
    if !packets.is_empty() {
        projectile_trial::flush(s, packets, buf, pending, limits)?;
    }
    s.basic_features.quest_ability_instances = owned;
    Ok(())
}
fn state_change(s: &mut SessionState, group: u32, config: u32, state: u32) {
    let Some(r) = current(s) else { return };
    if group == 0
        || config == 0
        || !s.wire_scene_ready
        || s.replay.published != Some(r.sub)
        || s.replay.target.map(|v| v.0) != Some(s.wire_scene)
    {
        return;
    }
    for (i, c) in r.rules.conditions.iter().enumerate() {
        if c.0 != "QUEST_CONTENT_GADGET_STATE_CHANGE"
            || c.2 != group
            || r.rules.secondary.get(i) != Some(&config)
            || c.4.parse::<u32>() != Ok(state)
        {
            continue;
        }
        if s.replay.device_states.insert((group, config), state) == Some(state) {
            continue;
        }
        if let Some(count) = s.replay.counts.get_mut(i) {
            *count = count.saturating_add(1).min(c.3);
            s.replay.dirty = true;
        }
    }
}
pub(super) fn placement_state(s: &mut SessionState, instance: u32, value: u32) {
    if !enabled(s) {
        return;
    }
    let Some(index) = instance.checked_sub(astralia_core::domain::FIRST_FIXED_PLACEMENT_INSTANCE) else {
        return;
    };
    if let Some(row) = s
        .basic_features
        .blossom_placement_catalog
        .as_ref()
        .and_then(|catalog| catalog.entries().get(index as usize))
        && row.scene == s.wire_scene
    {
        state_change(s, row.group, row.config, value);
    }
}
pub(super) fn device_state(s: &SessionState, d: &q::StateDevice) -> Option<u32> {
    let key = (d.group, d.config);
    (!s.replay.fixed_devices.contains(&key))
        .then(|| s.replay.device_states.get(&key).copied().unwrap_or(d.initial))
}
pub(super) fn worktop(s: &mut SessionState, entity: u32, config: u32, option: u32) -> Option<Vec<(u32, u32)>> {
    let r = current(s)?;
    let source = r.rules.state_devices.iter().find(|d| device_id(r, d.index) == entity)?;
    let mut changes = vec![];
    let obj = r.rules.devices.get(source.index)?;
    if (config != 0 && config != source.config)
        || option == 0
        || !s.wire_scene_ready
        || s.replay.published != Some(r.sub)
        || !s.wire_aq_scene_entities.contains_key(&entity)
        || !wire_quest_near_destination(
            s,
            TransferPoint {
                scene: obj.1,
                point: 0,
                position: vec([obj.2, obj.3, obj.4]),
                rotation: vec([0.; 3]),
            },
            5.,
        )
    {
        return Some(changes);
    }
    for &(choice, target, value) in &source.options {
        if choice != option {
            continue;
        }
        if let Some(d) = r
            .rules
            .state_devices
            .iter()
            .find(|d| d.group == source.group && d.config == target)
            && let Some(old) = device_state(s, d)
            && old != value
            && s.wire_aq_scene_entities.contains_key(&device_id(r, d.index))
        {
            state_change(s, d.group, d.config, value);
            if device_state(s, d) == Some(value) {
                changes.push((device_id(r, d.index), value));
            }
        }
    }
    Some(changes)
}
pub(super) fn report(s: &mut SessionState, code: Option<u32>, param: u32, n: u32) {
    let owned = projectile_trial::objective(s.wire_scene) == s.replay.published
        || current(s).is_some_and(|r| {
            lock_step(r) || r.rules.inferred_guard || r.rules.combat_device.is_some() || r.rules.sky_dial.is_some()
        });
    let r_native = current(s).and_then(|r| {
        let unique = r
            .rules
            .conditions
            .iter()
            .filter(|c| c.0 == "QUEST_CONTENT_GADGET_STATE_CHANGE" && c.2 == param)
            .count()
            == 1;
        (unique && !r.rules.state_devices.iter().any(|d| d.group == param)).then_some(param)
    });
    update(s, n, |c| {
        if scene_target(c)
            || matches!(
                c.0.as_str(),
                "QUEST_CONTENT_MONSTER_DIE"
                    | "QUEST_CONTENT_ENTER_DUNGEON"
                    | "QUEST_CONTENT_GAME_TIME_TICK"
                    | "QUEST_CONTENT_QUEST_STATE_EQUAL"
                    | "QUEST_CONTENT_LEAVE_SCENE"
                    | "QUEST_CONTENT_CLEAR_GROUP_MONSTER"
                    | "QUEST_CONTENT_SPECIFIC_WIDGET_ATTACHED"
                    | "QUEST_CONTENT_USE_WIDGET"
            )
        {
            return false;
        }
        if let Some(code) = code {
            if code == 0 || code != c.1 {
                return false;
            }
        } else if !matches!(
            c.0.as_str(),
            "QUEST_CONTENT_COMPLETE_TALK" | "QUEST_CONTENT_FINISH_PLOT"
        ) {
            return false;
        }
        if c.0 == "QUEST_CONTENT_GADGET_STATE_CHANGE" {
            return c.2 == param && param != 0 && r_native == Some(param);
        }
        if c.0 == "QUEST_CONTENT_LUA_NOTIFY" {
            return !owned
                && param != 0
                && (c.2 == param || c.4.trim_start_matches('Q').parse::<u32>() == Ok(param));
        }
        c.2 == param && param != 0
    })
}
pub(super) fn killed(s: &mut SessionState, model: u32) {
    update(s, 1, |c| c.0 == "QUEST_CONTENT_MONSTER_DIE" && c.2 == model)
}
fn start_wave(s: &mut SessionState, r: &q::AqSub, repeat: bool) -> Option<Command> {
    let mut need = std::collections::BTreeMap::new();
    for (c, done) in r.rules.conditions.iter().zip(&s.replay.counts) {
        if c.0 == "QUEST_CONTENT_MONSTER_DIE" && c.2 != 0 && c.3 > *done {
            let v = need.entry(c.2).or_insert(0u32);
            *v = (*v).max(c.3 - *done);
        }
    }
    let mut monsters = vec![];

    for (i, o) in r.rules.enemies.iter().enumerate().filter(|(_, e)| e.1 == s.wire_scene) {
        if repeat
            && monsters.iter().filter(|&&(id, _, _, _)| id == o.0).count()
                >= need.get(&o.0).copied().unwrap_or_default() as usize
        {
            continue;
        }
        let level = r
            .rules
            .enemy_levels
            .get(i)
            .copied()
            .and_then(|l| u16::try_from(l).ok())
            .filter(|l| *l > 0)
            .unwrap_or_else(|| 200);
        monsters.push((o.0, Some(vec([o.2, o.3, o.4])), vec([o.5, o.6, o.7]), level));
    }
    for (id, n) in need {
        if monsters.iter().any(|m| m.0 == id) {
            continue;
        }
        let slots = astralia_core::domain::MAX_WORLD_ENEMIES.saturating_sub(monsters.len());
        for _ in 0..slots.min(n as usize) {
            monsters.push((id, None, vec([0.; 3]), 200));
        }
    }
    if monsters.is_empty() {
        return None;
    }

    s.replay.requested = monsters.iter().map(|m| (m.0, m.1)).collect();
    s.replay.live.clear();
    s.replay.wave = Some(r.sub);
    Some(Command::QuestWave { quest: r.sub, monsters })
}
pub(super) fn spawned(s: &mut SessionState, monster: &astralia_core::domain::SpawnedMonster) {
    let Some(r) = current(s) else { return };
    if s.replay.wave != Some(r.sub) {
        return;
    }
    let Some(i) = s
        .replay
        .requested
        .iter()
        .position(|(id, pos)| *id == monster.monster_id && pos.is_none_or(|p| p == monster.position))
    else {
        return;
    };
    s.replay.requested.swap_remove(i);
    s.replay.live.insert(monster.entity_id, monster.monster_id);
    if s.replay.wave == Some(r.sub)
        && r.rules.inferred_guard
        && s.replay.guard_entity.is_none()
        && r.rules
            .enemies
            .iter()
            .any(|e| e.0 == monster.monster_id && e.1 == s.wire_scene && monster.position == vec([e.2, e.3, e.4]))
    {
        s.replay.guard_entity = Some(monster.entity_id);
    }
}
pub(super) fn configure_target(s: &SessionState, entity: u32, appearance: &mut cn::EntityAppearProbe) {
    if s.replay.guard_entity != Some(entity)
        || s.replay.wave != s.replay.published
        || regional_profile(s).is_none()
    {
        return;
    }
    let Some((id, key, value)) = current(s).and_then(|r| r.rules.target_affix.as_ref()) else {
        return;
    };
    if let Some(obj) = appearance.entities.first_mut()
        && obj.entity_id == cn::world::monster_entity_id(entity)
        && let Some(info) = obj.monster.as_mut()
        && let Some(abilities) = obj.authority.as_mut().and_then(|a| a.abilities.as_mut())
    {
        if !info.affixes.contains(id) {
            info.affixes.push(*id);
        }
        abilities.set_server_global(key, *value);
    } else {
    }
}
pub(super) fn defeated(s: &mut SessionState, entity: u32, model: u32) {
    if s.replay.wave.is_some() {
        if s.replay.live.get(&entity) != Some(&model) {
            return;
        }
        s.replay.live.remove(&entity);
    }
    if s.replay.guard_entity == Some(entity) && s.replay.wave == s.replay.published {
        update(s, 1, |c| c.0 == "QUEST_CONTENT_LUA_NOTIFY");
    }
    killed(s, model);
    if s.replay.wave.is_some()
        && s.replay.live.is_empty()
        && s.replay.requested.is_empty()
        && let Some(r) = current(s)
        && !complete(r, &s.replay.counts)
    {
        if let Some(group) = r.rules.bound_group {
            update(s, 1, |c| c.0 == "QUEST_CONTENT_CLEAR_GROUP_MONSTER" && c.2 == group);
        }
        s.replay.reinforce = r
            .rules
            .conditions
            .iter()
            .zip(&s.replay.counts)
            .any(|(c, n)| c.0 == "QUEST_CONTENT_MONSTER_DIE" && c.2 != 0 && *n < c.3);
    }
}
fn lock_step(r: &q::AqSub) -> bool {
    r.rules
        .quest_lock
        .as_ref()
        .is_some_and(|l| r.sub == l.pickup || r.sub == l.unlock)
}
pub(super) fn device_id(r: &q::AqSub, index: usize) -> u32 {
    cn::entity_id(4, 0x0780_0000 + r.rules.device_base + index as u32)
}
pub(super) fn configure_device(r: &q::AqSub, i: usize, entity: &mut cn::SceneEntityProbe) {
    if let Some(part) = r.rules.sky_dial.as_ref().and_then(|d| d.parts.get(i)) {
        if let Some(g) = entity.gadget.as_mut().filter(|g| g.id == part.model)
            && let Some(abilities) = entity.authority.as_mut().and_then(|a| a.abilities.as_mut())
        {
            g.interactive = i == 0;
            g.state = part.state;
            for (key, value) in &part.globals {
                abilities.set_server_global(key, *value);
            }
        }
        return;
    }
    let Some(device) = &r.rules.combat_device else {
        return;
    };
    if entity.entity_id != device_id(r, 0) {
        return;
    }
    if let Some(g) = entity.gadget.as_mut().filter(|g| g.id == device.model)
        && let Some(authority) = entity.authority.as_mut()
        && let Some(abilities) = authority.abilities.as_mut()
    {
        g.interactive = false;
        g.state = device.state;
        if let Some(ai) = authority.ai.as_mut() {
            ai.enabled = true;
        }
        for (key, value) in &device.globals {
            abilities.set_server_global(key, *value);
        }
    }
}
pub(super) fn dial_event(
    s: &mut SessionState,
    req: &cn::basic_features::ExecuteGadgetLuaReq,
) -> Option<(bool, Vec<cn::world::GadgetStateNotify>)> {
    let row = current(s)?;
    let dial = row.rules.sky_dial.as_ref()?;
    let entity = req.source_entity_id;
    if entity != device_id(row, 0) {
        return None;
    }
    if req.param2 != 0
        || req.param3 != 0
        || s.replay.skip
        || !s.replay.scene_prepared
        || s.replay.target.map(|v| v.0) != Some(s.wire_scene)
        || interact(s, entity, dial.parts.first()?.model, 1) != Some(true)
    {
        return Some((false, vec![]));
    }
    if req.param1 == dial.close || complete(row, &s.replay.counts) {
        return Some((true, vec![]));
    }
    if req.param1 != dial.target {
        return Some((false, vec![]));
    }
    let changes = dial
        .parts
        .iter()
        .enumerate()
        .map(|(i, part)| cn::world::GadgetStateNotify {
            entity: device_id(row, i),
            state: part.finish,
            is_enable_interact: false,
        })
        .collect();
    update(s, 1, |c| c.0 == "QUEST_CONTENT_LUA_NOTIFY");
    Some((true, changes))
}
fn active_device(s: &SessionState, entity: u32) -> Option<&'static q::QuestCombatDevice> {
    let r = current(s)?;
    let d = r.rules.combat_device.as_ref()?;
    if s.replay.published != Some(r.sub)
        || !s.replay.scene_prepared
        || !s.wire_scene_ready
        || s.replay.target.map(|v| v.0) != Some(s.wire_scene)
        || s.replay.skip
        || s.replay.device_destroyed
        || entity != device_id(r, 0)
        || s.wire_aq_scene_entities.get(&entity)?.gadget.as_ref()?.id != d.model
    {
        return None;
    }
    Some(d)
}
pub(super) fn destroyed_device(s: &SessionState, entity: u32) -> bool {
    let Some(_device) = active_device(s, entity) else {
        return false;
    };
    true
}
pub(super) fn device_abilities(s: &mut SessionState, entries: &[cn::native_abilities::Entry]) {
    if current(s).is_none_or(|r| r.rules.combat_device.is_none()) {
        return;
    }
    for e in entries {
        if let Some(d) = active_device(s, e.entity)
            && let Some(m) = e.energy_modifier().filter(|m| m.added)
            && m.config == d.death_modifier
            && m.parent == Some(astralia_protocol::resource::ability_hash(&d.ability))
        {
            s.replay.device_destroyed = true;
        }
    }
}
const PROMPTS: u32 = 0x0740_0000;
fn in_reach(obj: &q::QuestObject, [x, y, z]: [f32; 3]) -> bool {
    (obj.2 - x).powi(2) + (obj.4 - z).powi(2) <= 5.0f32.powi(2) && (obj.3 - y).abs() <= 4.
}
pub(super) fn sync_prompt(
    replay: &mut Replay,
    r: &q::AqSub,
    scene: u32,
    at: Option<[f32; 3]>,
    now: u64,
    entities: &mut Vec<cn::SceneEntityProbe>,
) -> Option<usize> {
    let previous = replay.prompt.take();
    let player = at?;
    let [x, y, z] = player;
    let (i, model, replace, dist) = r
        .rules
        .interaction_points
        .iter()
        .filter_map(|&(i, model, replace)| {
            let obj = r.rules.devices.get(i)?;
            if obj.1 != scene || !in_reach(obj, player) || model == 0 {
                return None;
            }
            let d = (obj.2 - x).powi(2) + (obj.3 - y).powi(2) + (obj.4 - z).powi(2);
            if d <= if replace { 1.0 } else { 2.5f32.powi(2) } {
                return None;
            }
            Some((i, model, replace, d))
        })
        .min_by(|a, b| a.3.total_cmp(&b.3))?;
    let obj = &r.rules.devices[i];
    let p = previous
        .filter(|p| {
            let [a, b, c] = p.position;
            p.index == i
                && p.model == model
                && (a - x).powi(2) + (c - z).powi(2) < 1.6f32.powi(2)
                && (b - y).abs() < 1.35
        })
        .unwrap_or_else(|| {
            let t = 0.65 / dist.sqrt();
            let position = [x + (obj.2 - x) * t, y + 0.35, z + (obj.4 - z) * t];
            let entity = cn::entity_id(4, PROMPTS | (now as u32 & 0x003f_ffff));
            Prompt {
                index: i,
                entity,
                model,
                position,
            }
        });
    let [axis_a, axis_b, axis_c] = p.position;
    entities.push(cn::world::scene_gadget_entity(
        p.entity,
        p.model,
        0,
        r.sub,
        0,
        0,
        0,
        0,
        cn::SceneVector { axis_a, axis_b, axis_c },
        cn::SceneVector::default(),
    ));
    replay.prompt = Some(p);
    replace.then_some(i)
}
pub(super) fn door(s: &SessionState, r: &q::AqSub) -> Option<cn::SceneEntityProbe> {
    let lock = r.rules.quest_lock.as_ref()?;
    if s.wire_scene != lock.scene {
        return None;
    }
    let open = s.replay.finished.contains(&lock.unlock);
    if lock.door == 0 || open {
        return None;
    }
    let v = |[axis_a, axis_b, axis_c]: [f32; 3]| cn::SceneVector { axis_a, axis_b, axis_c };
    let mut obj = cn::world::non_interactive_world_gadget(
        cn::entity_id(4, 0x07fb_fffe + u32::from(open)),
        lock.door,
        if open { lock.opened } else { 0 },
        v(lock.position),
    );
    obj.motion.as_mut()?.rotation = Some(v(lock.rotation));
    Some(obj)
}
pub(super) fn interact(s: &mut SessionState, entity: u32, id: u32, op: i32) -> Option<bool> {
    let r = current(s)?;
    let lock = lock_step(r);
    let helper = (entity & !0x003f_ffff) == cn::entity_id(4, PROMPTS);
    let i = if helper {
        let Some(p) = s.replay.prompt.filter(|p| p.entity == entity && p.model == id) else {
            return Some(false);
        };
        p.index
    } else {
        entity.checked_sub(device_id(r, 0))? as usize
    };
    let obj = r.rules.devices.get(i)?;
    if r.rules.sky_dial.is_some() && (i != 0 || helper) {
        return Some(false);
    }
    let valid = s.replay.published == Some(r.sub)
        && s.wire_scene_ready
        && (!lock
            || (i == 0
                && r.rules
                    .quest_lock
                    .as_ref()
                    .is_some_and(|l| r.sub == l.pickup || s.replay.finished.contains(&l.pickup))))
        && s.wire_aq_scene_entities.contains_key(&entity)
        && (helper || id == obj.0)
        && obj.1 == s.wire_scene
        && matches!(op, 0 | 1)
        && if helper {
            let p = s.replay.prompt?;
            s.wire_avatar
                .as_ref()
                .and_then(|(_, m)| m.position.as_ref())
                .is_some_and(|v| in_reach(obj, [v.axis_a, v.axis_b, v.axis_c]))
                && wire_quest_near_destination(
                    s,
                    TransferPoint {
                        scene: obj.1,
                        point: 0,
                        position: vec(p.position),
                        rotation: vec([0.; 3]),
                    },
                    2.5,
                )
        } else {
            wire_quest_near_destination(
                s,
                TransferPoint {
                    scene: obj.1,
                    point: 0,
                    position: vec([obj.2, obj.3, obj.4]),
                    rotation: vec([0.; 3]),
                },
                if lock { 5. } else { 10. },
            )
        };
    if valid && lock && op == 0 {
        update(s, 1, |c| c.0 == "QUEST_CONTENT_LUA_NOTIFY");
    } else if valid && !lock && op == 0 {
        update(s, 1, |c| c.0 == "QUEST_CONTENT_INTERACT_GADGET" && c.2 == obj.0)
    }
    Some(valid)
}
pub(super) fn transferred(s: &mut SessionState, scene: u32, now: u64) {
    let Some(r) = current(s) else { return };
    if s.replay.published != Some(r.sub) {
        return;
    }
    s.replay.wave = None;
    s.replay.live.clear();
    s.replay.requested.clear();
    s.replay.reinforce = false;
    s.replay.guard_entity = None;
    s.replay.device_destroyed = false;
    s.replay.release_fade_at = None;
    s.replay.exit_armed = false;
    s.replay.prompt = None;
    if r.rules.fail_leave == s.wire_scene
        && scene != s.wire_scene
        && r.rules.rollback != 0
        && q::parent_of(r.rules.rollback) == q::parent_of(r.sub)
    {
        chat(s, &format!("/quest sub {}", r.rules.rollback), now);
    } else if r
        .rules
        .conditions
        .iter()
        .any(|c| c.0 == "QUEST_CONTENT_LEAVE_SCENE" && c.2 == s.wire_scene && scene != s.wire_scene)
    {
        s.replay.origin = s.wire_scene;
        s.replay.target = Some((scene, 0));
    } else if s.replay.target.is_some_and(|t| t.0 == scene) {
        s.replay.scene_prepared = false;
        s.replay.party_checked = false;
    }
}
fn clock(window: &str, minute: u32) -> bool {
    let Some((a, b)) = window.split_once(',') else {
        return false;
    };
    let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) else {
        return false;
    };
    let h = minute / 60;
    if a > b { h >= a || h < b } else { h >= a && h < b }
}
fn complete(r: &q::AqSub, counts: &[u32]) -> bool {
    if counts.is_empty() || counts.len() != r.rules.conditions.len() {
        return false;
    }
    let mut matches = r.rules.conditions.iter().zip(counts).map(|(c, &n)| n >= c.3);
    if r.rules.any {
        matches.any(|m| m)
    } else {
        matches.all(|m| m)
    }
}
pub(super) fn tick(
    s: &mut SessionState,
    now: u64,
    buf: &mut BytesMut,
    net: &mut VecDeque<NetworkCommand>,
    limits: Limits,
) -> Result<Option<Command>, FrameError> {
    if !s.wire_scene_ready
        || s.wire_personal_jump.is_some()
        || s.wire_aq_dungeon_entry.is_some()
        || s.wire_open_dungeon_entry.is_some()
    {
        return Ok(None);
    }
    let Some(r) = current(s) else {
        if !s.replay.party_checked {
            s.replay.party_checked = true;
            return Ok(wire_quest_mirror_update(s));
        }
        return Ok(None);
    };
    let sub = r.sub;
    let head = cn::PacketHead {
        client_sequence_id: 0,
        sent_ms: now,
    };
    macro_rules! emit {
        ($id:expr,$body:expr) => {{
            buf.clear();
            astralia_protocol::frame::encode_messages(buf, $id, &head, &$body, limits)?;
            net.push_back(NetworkCommand::Send {
                session: s.key,
                data: buf.split().freeze(),
            });
        }};
    }
    if s.replay.published != Some(sub) && !s.replay.skip {
        if s.replay.blocked {
            return Ok(None);
        }
        let (scene, d, target) = match s
            .replay
            .landing
            .map(|t| Ok((t.scene, 0, Some(t))))
            .unwrap_or_else(|| destination(r, s.wire_scene))
        {
            Ok(v) => v,
            Err(_) => {
                s.replay.blocked = true;
                return Ok(None);
            }
        };
        if s.replay.initial_jump
            && let Some(t) = target
            && (scene != s.wire_scene
                || (d != 0 && s.wire_aq_loaded_dungeon != Some(d))
                || !wire_quest_near_destination(s, t, if r.rules.talk_anchor.is_some() { 2.5 } else { 12. }))
        {
            if s.replay.target.is_none() {
                s.replay.target = Some((scene, d));
                s.wire_aq_transfer_retry_at = now + 15000;
                return Ok(Some(Command::QuestTransfer(t)));
            }
            if now >= s.wire_aq_transfer_retry_at {
                s.replay.blocked = true
            }
            return Ok(None);
        }
        s.replay.target = Some((scene, d));
        if scene == s.wire_scene && !s.replay.party_checked {
            s.replay.party_checked = true;
            if let Some(command) = wire_quest_mirror_update(s) {
                return Ok(Some(command));
            }
        }
        s.replay.published = Some(sub);
        s.replay.landing = None;
        s.replay.talk_sent = None;
        s.replay.talk_request = None;
        for cut in [r.rules.transition_cutscene, r.rules.plot_cut, r.rules.arrival_cut]
            .into_iter()
            .filter(|id| *id != 0)
        {
            s.basic_features.extended.completed_cutscenes.remove(&cut);
        }
        s.replay.initial_jump = false;
        s.wire_aq_transfer_retry_at = 0;
        s.replay.activated_at = now;
        s.replay.counts.resize(r.rules.conditions.len(), 0);
        let mut globals = std::collections::BTreeMap::new();
        if s.wire_aq_last_finished.is_none() {
            for step in q::chain_walk(s.wire_aq_stage).iter().take(s.wire_aq_pos - 1) {
                if let Some(prev) = q::step(step.sub) {
                    globals.extend(prev.rules.set_globals.iter().copied());
                }
            }
        } else if let Some(prev) = s.wire_aq_last_finished.and_then(q::step) {
            globals.extend(prev.rules.set_globals.iter().copied());
        }
        if !globals.is_empty() {
            emit!(
                q::QUEST_GLOBAL_VAR_NOTIFY,
                q::QuestGlobalVarNotify {
                    var_list: globals
                        .into_iter()
                        .map(|(key, value)| q::QuestGlobalVar { key, value })
                        .collect()
                }
            );
        }
        if s.wire_aq_last_finished.and_then(q::parent_of) != q::parent_of(sub)
            && let Some(parent) = q::parent_of(sub)
        {
            let res = cn::profile_resources::loaded();
            let catalog = res.as_ref().and_then(|res| res.all_quests.as_ref());
            emit!(
                q::FINISHED_PARENT_QUEST_UPDATE_NOTIFY,
                q::FinishedParentQuestUpdates {
                    parents: vec![q::ParentQuest {
                        accept_time: (now / 1000) as u32,
                        parent_quest_id: parent,
                        parent_quest_state: 0,
                        is_finished: false,
                        quest_var: vec![0; 5],
                        children: s
                            .replay
                            .finished
                            .iter()
                            .filter(|&&sub| q::parent_of(sub) == Some(parent))
                            .map(|&sub| q::ChildQuest::finished(sub, catalog))
                            .collect()
                    }]
                }
            );
        }
        let advance = q::AqAdvance {
            finished: vec![],
            activated: vec![sub],
            groups: vec![],
            closed_parents: vec![],
            closed_subs: vec![],
            chapter_notifies: vec![],
            pos: s.wire_aq_pos,
            active: vec![sub],
            closed: s.wire_aq_closed,
        };
        wire_emit_aq_advance(s, buf, net, limits, s.key, 0, now, advance)?;
        if scene != s.wire_scene {
            return Ok(None);
        }
    }
    if !s.replay.skip && !s.replay.scene_prepared {
        let Some((scene, _)) = s.replay.target else {
            return Ok(None);
        };
        if scene != s.wire_scene {
            if now >= s.replay.activated_at.saturating_add(8000)
                && now >= s.wire_aq_transfer_retry_at
                && !s.replay.transfer_sent
                && let Some(t) = story_destination(s, r)
            {
                if let Some(at) = s.replay.fade_at {
                    if now >= at.saturating_add(250) {
                        s.replay.transfer_sent = true;
                        s.wire_aq_transfer_retry_at = now + 5000;
                        return Ok(Some(Command::QuestTransfer(t)));
                    }
                } else {
                    s.replay.fade_at = Some(now);
                    if let Some(shell) =
                        crate::npc::quest_labels("@fade", &q::parent_of(sub).unwrap_or_default().to_string())
                    {
                        emit!(cn::LUA_SHELL_NOTIFY, shell);
                    }
                }
            }
            return Ok(None);
        }
        if !s.replay.party_checked {
            s.replay.party_checked = true;
            if let Some(command) = wire_quest_mirror_update(s) {
                return Ok(Some(command));
            }
        }
        s.replay.scene_prepared = true;
        s.replay.fixed_devices.clear();
        if !r.rules.state_devices.is_empty()
            && let Some(catalog) = s.basic_features.blossom_placement_catalog.as_ref()
        {
            for placement in catalog.entries().iter().filter(|p| p.scene == scene) {
                if r.rules
                    .state_devices
                    .iter()
                    .any(|d| d.group == placement.group && d.config == placement.config)
                {
                    s.replay.fixed_devices.insert((placement.group, placement.config));
                }
            }
        }
        s.replay.actors_after = now.saturating_add(2200);
        if let Some(last) = s.wire_aq_last_finished.and_then(q::step) {
            let suites = q::GroupSuiteNotify {
                groups: last
                    .rules
                    .suites
                    .iter()
                    .filter(|v| v.0 == scene)
                    .map(|v| (v.1, v.2))
                    .collect(),
            };
            if !suites.groups.is_empty() {
                emit!(q::GROUP_SUITE_NOTIFY, suites)
            }
        }
        return Ok(start_wave(s, r, false));
    }
    if s.replay.reinforce && !s.replay.skip {
        if let Some(quest) = s.replay.wave.take() {
            return Ok(Some(Command::QuestEncounterDismiss { quest }));
        }
        s.replay.reinforce = false;
        return Ok(start_wave(s, r, true));
    }
    let scene = s.wire_scene;
    let minute = s.basic_features.current_game_time();
    let won = projectile_trial::completed(s, sub);
    let broken = r.rules.combat_device.is_some() && s.replay.device_destroyed;
    let reached = !lock_step(r) && approached(s, r, now);
    let cut = r.rules.arrival_cut;
    if cut == sub && !s.replay.skip && !complete(r, &s.replay.counts) {
        if s.basic_features.extended.completed_cutscenes.contains(&cut) {
            update(s, 1, |c| c.0 == "QUEST_CONTENT_LUA_NOTIFY");
        } else if !s.replay.pending_cut
            && !s.basic_features.is_paused
            && now >= s.replay.actors_after
            && (r.rules.regional_abilities.is_none() || regional_profile(s).is_some())
            && let Some(pos) = r.guide_position
            && wire_quest_near_destination(
                s,
                TransferPoint {
                    scene: r.guide_scene,
                    position: vec(pos),
                    point: 0,
                    rotation: vec([0.; 3]),
                },
                4.,
            )
            && let Some(parent) = q::parent_of(sub)
        {
            if let Some(shell) = crate::npc::quest_labels("@cut", &format!("{parent},{cut},arrival")) {
                emit!(cn::LUA_SHELL_NOTIFY, shell);
                s.replay.pending_cut = true;
            } else {
                s.replay.blocked = true;
            }
        }
    }
    if now >= s.replay.labels_at
        && s.replay.scene_prepared
        && !s.replay.skip
        && (!r.rules.quest_title.is_empty() || !r.rules.objective_text.is_empty())
    {
        s.replay.labels_at = now.saturating_add(1600);
        let title = q::parent_of(sub)
            .map(|p| format!("{p}|{}", r.rules.quest_title))
            .unwrap_or_default();
        if let Some(shell) = crate::npc::quest_labels(&title, &r.rules.objective_text) {
            emit!(cn::LUA_SHELL_NOTIFY, shell);
        }
    }
    let origin = s.replay.origin;
    let dungeon = s.wire_aq_loaded_dungeon;
    let mut exited = false;
    if let Some(boundary) = &r.rules.exit_boundary {
        let center = TransferPoint {
            scene: r.guide_scene,
            point: 0,
            position: vec(boundary.center),
            rotation: vec([0.; 3]),
        };
        let inside = wire_quest_near_destination(s, center, r.rules.guide_range as f32);
        let in_bounds = wire_quest_near_destination(s, center, boundary.outer);
        exited = s.replay.exit_armed && !inside && in_bounds;
        s.replay.exit_armed = inside;
    }
    if let Some((plot, signal)) = r.rules.plot_signal
        && s.replay.counts.get(plot) == Some(&1)
        && s.replay.counts.get(signal) == Some(&0)
    {
        s.replay.counts[signal] = 1;
        s.replay.dirty = true;
    }
    let slots = &s.basic_features.widget_slots;
    let equipped = r
        .rules
        .conditions
        .iter()
        .find(|c| {
            c.0 == "QUEST_CONTENT_SPECIFIC_WIDGET_ATTACHED"
                && c.2 != 0
                && slots.values().any(|slot| slot.material_id == c.2 && slot.is_active)
        })
        .map(|c| c.2);
    for (i, c) in r.rules.conditions.iter().enumerate() {
        if c.0 == "QUEST_CONTENT_QUEST_STATE_EQUAL"
            && r.rules.secondary.get(i) == Some(&3)
            && s.replay.finished.contains(&c.2)
            && s.replay.counts.get(i) == Some(&0)
        {
            s.replay.counts[i] = 1;
            s.replay.dirty = true;
        }
    }
    update(s, 1, |c| {
        c.3 == 1
            && ((scene_target(c) && scene == c.2)
                || match c.0.as_str() {
                    "QUEST_CONTENT_ENTER_DUNGEON" => dungeon == Some(c.2),
                    "QUEST_CONTENT_LEAVE_SCENE" => origin == c.2 && scene != origin,
                    "QUEST_CONTENT_LUA_NOTIFY" => won || reached || exited || broken,
                    "QUEST_CONTENT_SPECIFIC_WIDGET_ATTACHED" => equipped == Some(c.2),
                    "QUEST_CONTENT_GAME_TIME_TICK" => clock(&c.4, minute),
                    _ => false,
                })
    });
    if !s.replay.skip && !complete(r, &s.replay.counts) {
        if std::mem::take(&mut s.replay.dirty) {
            emit!(
                q::QUEST_PROGRESS_UPDATE_NOTIFY,
                q::QuestProgressUpdateNotify {
                    quest_id: sub,
                    finish_progress_list: s.replay.counts.clone(),
                    fail_progress_list: vec![]
                }
            )
        }
        return Ok(None);
    }
    let walk = q::chain_walk(s.wire_aq_stage);
    if !s.replay.skip
        && r.rules.end_fade_ms > 0
        && r.rules.transition_cutscene == 0
        && !r.finish_parent
        && r.rules.talk_anchor.as_ref().is_some_and(|a| a.automatic)
        && walk
            .get(s.wire_aq_pos)
            .and_then(|step| q::step(step.sub))
            .is_some_and(|next| {
                next.content == q::QUEST_CONTENT_FINISH_PLOT
                    && next.guide_scene == scene
                    && next.transfers.is_empty()
            })
    {
        let at = *s
            .replay
            .release_fade_at
            .get_or_insert_with(|| now.saturating_add(r.rules.end_fade_ms));
        if now < at {
            return Ok(None);
        }
        if let Some(parent) = q::parent_of(sub)
            && let Some(shell) = crate::npc::quest_labels("@endFade", &parent.to_string())
        {
            emit!(cn::LUA_SHELL_NOTIFY, shell);
        } else {
        }
    }
    let Some(step) = walk.get(s.wire_aq_pos - 1) else {
        return Ok(None);
    };
    if let Some(mut advance) =
        q::advance_chain(&walk, s.wire_aq_pos, &[sub], s.wire_aq_closed, step.content, step.param)
    {
        advance.activated.clear();
        advance.groups.clear();
        let link = r.rules.continuation.as_ref().filter(|c| {
            !s.replay.skip
                && r.finish_parent
                && q::parent_of(c.sub) == Some(c.parent)
                && !s.replay.finished.contains(&c.sub)
        });
        let cut = r.rules.transition_cutscene;

        if !s.replay.skip
            && cut != 0
            && !r.rules.dialogue_owns_cut
            && !r.rules.skip_usm
            && !s.basic_features.extended.completed_cutscenes.contains(&cut)
        {
            if s.replay.pending_cut {
                return Ok(None);
            }
            if let Some(parent) = q::parent_of(sub) {
                let mut args = format!("{parent},{cut}");
                if let Some(c) = link {
                    let [x, y, z] = c.position;
                    let [a, b, d] = c.rotation;
                    args.push_str(&format!(",{sub},{},{},{x},{y},{z},{a},{b},{d}", c.scene, c.point));
                }
                if let Some(shell) = crate::npc::quest_labels("@cut", &args) {
                    emit!(cn::LUA_SHELL_NOTIFY, shell);
                    if link.is_some() {
                        s.replay.pending_cut = true;
                        return Ok(None);
                    }
                } else {
                    s.replay.blocked = true;
                    return Ok(None);
                }
            }
        }

        if s.replay.labels_at != 0
            && let Some(shell) = crate::npc::quest_labels("", "")
        {
            emit!(cn::LUA_SHELL_NOTIFY, shell);
        }
        wire_emit_aq_advance(s, buf, net, limits, s.key, 0, now, advance)?;
        let dismiss = s
            .replay
            .wave
            .take()
            .map(|quest| Command::QuestEncounterDismiss { quest });
        s.replay.finished.insert(sub);
        s.replay = Replay {
            saved: s.replay.saved.take(),
            origin: scene,
            loading: s.replay.loading.take(),
            finished: std::mem::take(&mut s.replay.finished),
            ..Default::default()
        };
        let next = r.rules.next_chapter;
        if link.is_none()
            && r.finish_parent
            && next != 0
            && !s.replay.finished.contains(&next)
            && let Some(parent) = q::parent_of(next)
            && Some(parent) != q::parent_of(sub)
            && q::chain_walk(q::AqStage::Parent(parent))
                .first()
                .is_some_and(|row| row.sub == next)
        {
            let finished = std::mem::take(&mut s.replay.finished);
            let loading = s.replay.loading.take();
            chat(s, &format!("/quest sub {next}"), now);
            s.replay.finished.extend(finished);
            s.replay.loading = loading;
            s.replay.initial_jump = false;
            s.wire_aq_last_finished = Some(sub);
        } else if let Some(c) = link {
            let finished = std::mem::take(&mut s.replay.finished);
            let loading = s.replay.loading.take();
            chat(s, &format!("/quest sub {}", c.sub), now);
            s.replay.loading = loading;
            s.replay.finished.extend(finished);
            if s.wire_aq_active.first() == Some(&c.sub) {
                s.replay.landing = Some(landing(c));
            } else {
            }
        }
        return Ok(dismiss);
    }
    Ok(None)
}
