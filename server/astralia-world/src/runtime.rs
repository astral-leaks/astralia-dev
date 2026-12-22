use crate::settings::current as runtime_rules;
use crate::world::{MoveError, World};
use astralia_core::domain::{Command, Event, LiveCheckpoint, PlayerSnapshot};
use astralia_core::session::{Rejection, Session};
use astralia_core::{PlayerId, SessionKey};
use astralia_protocol::resource::ResourcePack;
use astralia_protocol::resource::avatars::avatar_id_from_guid;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::{OwnedSemaphorePermit, mpsc, oneshot};
mod barbara {
    use std::time::{Duration, Instant};

    use crate::world::World;
    use astralia_combat::{
        character::barbara::{self, MelodyLoop},
        core::{CombatError, EntityCombatState},
        formula::Formula,
    };
    use astralia_core::domain::Event;
    use astralia_protocol::resource::avatars::AvatarCatalog;

    use crate::runtime::combat_authority::{CombatTables, assemble_authority_report};
    use crate::runtime::live_healing::state_from_report;

    pub(super) fn revive_fallen(
        world: &mut World,
        fallen: u32,
        maximum: f32,
        now: Instant,
        events: &mut Vec<Event>,
    ) {
        let source = barbara::avatar_id();
        if fallen != source
            && world.roster.team.contains(&source)
            && world.roster.constellation_for(source, source) >= 6
            && !world.avatar_is_defeated(source)
            && world.party_revive_ready(source, now)
            && let Some(event) =
                world.revive_party_member(fallen, maximum, barbara::c6_revive_hp_fraction() as f32)
        {
            world.start_party_revive_cooldown(
                source,
                now,
                Duration::from_secs_f64(barbara::constellation6_cooldown_secs()),
            );
            events.push(event);
        }
    }

    fn heal(
        world: &mut World,
        catalog: &AvatarCatalog,
        healer: &EntityCombatState,
        avatar: u32,
        formula: &Formula,
        now: Instant,
        events: &mut Vec<Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) -> Result<(), CombatError> {
        crate::runtime::live_healing::heal(
            world,
            catalog,
            healer,
            avatar,
            formula,
            barbara::barbara_provenance(),
            now,
            events,
            artifact_effects,
        )?;
        Ok(())
    }

    pub(super) fn cast(
        world: &mut World,
        catalog: Option<&AvatarCatalog>,
        skill: u32,
        now: Instant,
        events: &mut Vec<Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) -> Result<(), CombatError> {
        let slot = match skill {
            _ if skill == barbara::skill_elemental() => 0,
            _ if skill == barbara::skill_burst() => 1,
            _ => return Err(CombatError::Invalid),
        };
        if !world.roster.skill_cooldown && world.barbara_skill_ready[slot].is_some_and(|ready| now < ready) {
            return Ok(());
        }
        let catalog = catalog.ok_or(CombatError::Invalid)?;
        let row = catalog.get(barbara::avatar_id()).ok_or(CombatError::Invalid)?;
        static TABLES: std::sync::OnceLock<Result<CombatTables, CombatError>> = std::sync::OnceLock::new();
        let tables = TABLES
            .get_or_init(CombatTables::load)
            .as_ref()
            .map_err(|_| CombatError::Unsupported)?;
        let base_level = if world.roster.maximum {
            row.skill_max
                .as_slice()
                .iter()
                .find(|(id, _)| *id == skill)
                .and_then(|(_, level)| u8::try_from(*level).ok())
                .ok_or(CombatError::Invalid)?
        } else {
            1
        };
        let report = assemble_authority_report(world, Some(catalog), barbara::avatar_id(), None)?;
        let healer = state_from_report(world, barbara::avatar_id(), &report)?;
        if healer.current_hp.get() <= 0.0 {
            return Ok(());
        }
        let cooldown = if slot == 0 {
            barbara::elemental_cooldown_secs(healer.constellation)?
        } else {
            barbara::burst_cooldown_secs()
        };
        let cooldown = Duration::try_from_secs_f64(cooldown * (1.0 - report.skill_cooldown_reduction).max(0.0))
            .map_err(|_| CombatError::Invalid)?;
        if slot == 0 {
            let level = u16::from(barbara::effective_skill_level(base_level, healer.constellation)?);
            let regen = barbara::continuous_regen_formula_at(&tables.talent_values, level)?;
            let activation = barbara::activation_heal_formula_at(&tables.talent_values, level)?;
            let on_hit = [
                barbara::on_hit_heal_formula_at(&tables.talent_values, level, false)?,
                barbara::on_hit_heal_formula_at(&tables.talent_values, level, true)?,
            ];
            let params = barbara::skill_parameters(&tables.talent_parameters, skill, level)?;
            let duration = params
                .get(5)
                .and_then(|value| Duration::try_from_secs_f64(value.get()).ok())
                .ok_or(CombatError::Invalid)?;
            let inherent = row.inherent.as_slice();
            let a1 =
                world.roster.maximum && inherent.contains(&astralia_protocol::combat::wire().barbara_inherent[0]);
            let a4 =
                world.roster.maximum && inherent.contains(&astralia_protocol::combat::wire().barbara_inherent[1]);
            let reduction = if a1 {
                barbara::glorious_season_stamina_ratio(&tables.talent_parameters)?.get()
            } else {
                0.0
            };
            let encore = if a4 {
                Some(barbara::EncoreExtension::new(
                    barbara::encore_max_extension(&tables.talent_parameters)?.get(),
                )?)
            } else {
                None
            };
            heal(
                world,
                catalog,
                &healer,
                barbara::avatar_id(),
                &activation,
                now,
                events,
                artifact_effects,
            )?;
            let mut ring = MelodyLoop::new(now, healer, regen, duration, encore, reduction);
            ring.on_hit = Some(on_hit);
            world.barbara_melody_loop = Some(ring);
            sync_stamina(world, now);
            world.barbara_skill_ready[slot] = Some(now + cooldown);
        } else {
            let level = u16::from(barbara::effective_burst_level(base_level, healer.constellation)?);
            let formula = barbara::burst_heal_formula_at(&tables.talent_values, level)?;
            world.barbara_skill_ready[slot] = Some(now + cooldown);
            heal_party(world, catalog, &healer, &formula, now, events, artifact_effects);
        }
        Ok(())
    }

    fn heal_party(
        world: &mut World,
        catalog: &AvatarCatalog,
        healer: &EntityCombatState,
        formula: &Formula,
        now: Instant,
        events: &mut Vec<Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) {
        let team = world.roster.team;
        for (index, avatar) in team.into_iter().enumerate() {
            if avatar != 0 && !team[..index].contains(&avatar) {
                let _ = heal(world, catalog, healer, avatar, formula, now, events, artifact_effects);
            }
        }
    }

    pub(super) fn landed_hit(
        world: &mut World,
        catalog: &AvatarCatalog,
        kind: astralia_core::domain::CombatHitKind,
        identity: u64,
        now: Instant,
        events: &mut Vec<Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) {
        use astralia_core::domain::{CombatAttackClass as Class, CombatHitKind};
        use barbara::BarbaraHit;
        let hit = match kind {
            CombatHitKind::ConfiguredAttack {
                avatar,
                action: Class::Normal,
                damage: Class::Normal,
                ..
            } if avatar == barbara::avatar_id() => BarbaraHit::Normal1,
            CombatHitKind::ConfiguredAttack {
                avatar,
                action: Class::Charged,
                damage: Class::Charged,
                ..
            } if avatar == barbara::avatar_id() => BarbaraHit::Charged,
            CombatHitKind::ConfiguredGadgetAttack {
                avatar,
                gadget,
                damage: Class::Normal,
                ..
            } if gadget == astralia_protocol::combat::wire().barbara_normal && avatar == barbara::avatar_id() => {
                BarbaraHit::Normal4
            }
            _ => return,
        };
        let Some(ring) = world.barbara_melody_loop.as_mut() else {
            return;
        };
        if !ring.claim_hit(now, identity, hit) {
            return;
        }
        let Some(formulas) = &ring.on_hit else { return };
        let formula = formulas[usize::from(hit == BarbaraHit::Charged)].clone();
        let healer = ring.healer.clone();
        heal_party(world, catalog, &healer, &formula, now, events, artifact_effects);
    }

    fn heal_active(
        world: &mut World,
        catalog: &AvatarCatalog,
        now: Instant,
        events: &mut Vec<Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) -> Result<(), CombatError> {
        let Some(ring) = world.barbara_melody_loop.as_ref() else {
            return Ok(());
        };
        let healer = ring.healer.clone();
        let formula = ring.regen.clone();
        let target = if world.roster.selected == 0 {
            barbara::avatar_id()
        } else {
            world.roster.selected
        };
        heal(world, catalog, &healer, target, &formula, now, events, artifact_effects)
    }

    fn sync_stamina(world: &mut World, now: Instant) {
        let reduction = world.barbara_melody_loop.as_ref().and_then(|ring| {
            (ring.stamina_reduction() > 0.0).then_some((ring.expires(), ring.stamina_reduction()))
        });
        world.stamina.set_timed_cost_reduction(reduction, now);
    }

    pub(super) fn particle(world: &mut World, now: Instant) -> Result<(), CombatError> {
        if let Some(ring) = &mut world.barbara_melody_loop {
            ring.on_particle(now)?;
            sync_stamina(world, now);
        }
        Ok(())
    }

    pub(super) fn tick(
        world: &mut World,
        catalog: Option<&AvatarCatalog>,
        now: Instant,
        events: &mut Vec<Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) {
        while world
            .barbara_melody_loop
            .as_mut()
            .is_some_and(|ring| ring.take_regen_tick(now))
        {
            if let Some(catalog) = catalog {
                let _ = heal_active(world, catalog, now, events, artifact_effects);
            }
        }
        if world
            .barbara_melody_loop
            .as_ref()
            .is_some_and(|ring| now >= ring.expires())
        {
            world.barbara_melody_loop = None;
            sync_stamina(world, now);
        }
    }
}

pub mod combat_authority;
mod live_artifact_effects {
    use astralia_combat::{
        artifact::maiden_beloved as maiden,
        core::{CombatError, EntityId},
        time::CombatTime,
    };
    use astralia_core::domain::RosterPolicy;
    use std::{collections::BTreeMap, time::Instant};

    #[derive(Debug)]
    pub(super) struct LiveArtifactEffects {
        started: Instant,
        maiden: BTreeMap<u32, maiden::MaidenBelovedState>,
    }

    impl Default for LiveArtifactEffects {
        fn default() -> Self {
            Self {
                started: Instant::now(),
                maiden: BTreeMap::new(),
            }
        }
    }

    impl LiveArtifactEffects {
        fn time(&self, now: Instant) -> CombatTime {
            CombatTime(
                now.saturating_duration_since(self.started)
                    .as_micros()
                    .min(u64::MAX as u128) as u64,
            )
        }

        pub(super) fn skill_or_burst_used(
            &mut self,
            roster: &RosterPolicy,
            avatar: u32,
            now: Instant,
            burst: bool,
        ) -> Result<(), CombatError> {
            if !has_set(roster, avatar, maiden::set_id()) {
                return Ok(());
            }
            let params = maiden::resolve_4pc(
                &crate::runtime::combat_authority::reference_combat_tables()?.equipment_parameters,
            )?;
            let at = self.time(now);
            let recipients: Vec<_> = roster
                .team
                .iter()
                .copied()
                .filter(|id| *id != 0)
                .map(|id| EntityId(u64::from(id)))
                .collect();
            let holder = EntityId(u64::from(avatar));
            let state = self.maiden.entry(avatar).or_default();
            if burst {
                state.on_burst_use(&params, holder, at, &recipients)?;
            } else {
                state.on_skill_use(&params, holder, at, &recipients)?;
            }
            Ok(())
        }

        pub(super) fn incoming_healing_bonus(&self, roster: &RosterPolicy, avatar: u32, now: Instant) -> f64 {
            if !roster.team.contains(&avatar) {
                return 0.0;
            }
            let at = self.time(now);
            let recipient = EntityId(u64::from(avatar));
            let active = self.maiden.values().any(|effect| effect.is_active_at(recipient, at));
            if !active {
                return 0.0;
            }
            crate::runtime::combat_authority::reference_combat_tables()
                .and_then(|tables| {
                    let params = maiden::resolve_4pc(&tables.equipment_parameters)?;
                    maiden::set_incoming_healing_bonus(true, &params)
                })
                .map(|delta| delta.get())
                .unwrap_or_default()
        }
    }

    fn has_set(roster: &RosterPolicy, holder: u32, set: u32) -> bool {
        roster.team.contains(&holder)
            && crate::runtime::combat_authority::equipped_set_count(roster, holder, set) >= 4
    }
}

mod live_damage {
    use std::collections::BTreeMap;

    use astralia_combat::{
        core::{DamageType, Element},
        damage::instance::{CalculationKind, DamageOrigin},
        elemental::reactions::ReactionKind,
    };
    use astralia_core::domain::{
        CombatAttackClass, CombatAuraChange, CombatElectroChargedHit, CombatElement, CombatHitEvidence,
        CombatHitKind, CombatSource, CombatTransformativeReaction, ElectroChargedOwnership,
    };

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(super) enum DamageRoute {
        Reported,
        ReportedWithAmplification,
        Recognized(CalculationKind),
    }

    #[derive(Debug, Clone, PartialEq)]
    pub(super) struct LiveHit {
        pub reported_attacker: CombatSource,
        pub emitter: CombatSource,
        pub owner: Option<CombatSource>,
        pub reaction_owner: Option<CombatSource>,
        pub conducted_from: Option<CombatSource>,
        pub conducted_from_inferred: bool,
        pub target: u32,
        pub origin: Option<DamageOrigin>,
        pub element: Option<Element>,
        pub attack_type: Option<DamageType>,
        pub damage_type: Option<DamageType>,
        pub route: DamageRoute,
        pub amplifying_reaction: Option<ReactionKind>,
        pub hit_observed_ms: u64,
        pub dds_target_state_before_hit: Option<bool>,

        pub reaction_aura: Option<AuraStamp>,
        pub reaction_update: Option<AuraStamp>,
        pub reaction_blocked_by_barrier: bool,
        pub aura_observations: Vec<(Element, AuraStamp)>,
        pub wire: CombatHitEvidence,
        pub hit_token: Option<u32>,
        pub reported_amount: f32,
    }

    impl LiveHit {
        pub(super) fn native_monster_reaction(&self) -> Option<ReactionKind> {
            match self.route {
                DamageRoute::Recognized(CalculationKind::Transformative(
                    reaction @ (ReactionKind::ElectroCharged
                    | ReactionKind::Burning
                    | ReactionKind::Overloaded
                    | ReactionKind::Shatter
                    | ReactionKind::Swirl),
                )) => Some(reaction),
                _ => None,
            }
        }

        pub(super) fn identify_reaction_gadget(
            &mut self,
            gadget_entity: u32,
            gadget_owner: Option<CombatSource>,
            reaction: ReactionKind,
        ) {
            let trigger = match self.reported_attacker {
                CombatSource::Avatar(_) => Some(self.reported_attacker),
                CombatSource::ClientGadget(_) => {
                    self.owner.filter(|owner| matches!(owner, CombatSource::Avatar(_)))
                }
                _ => None,
            };
            self.emitter = CombatSource::ClientGadget(gadget_entity);
            self.owner = gadget_owner;
            self.reaction_owner = trigger;
            self.origin = Some(DamageOrigin::Reaction);
            self.attack_type = None;
            self.damage_type = Some(DamageType::Reaction);
            self.route = DamageRoute::Recognized(CalculationKind::Transformative(reaction));

            self.reaction_aura = None;
        }

        pub(super) fn identify_celestial_gadget(
            &mut self,
            gadget: u32,
            owner: Option<CombatSource>,
            kind: astralia_core::domain::CombatCelestialGadgetHit,
        ) {
            use astralia_core::domain::CombatCelestialGadgetHit as L;
            let calculation = match kind {
                L::ChargedStorm => CalculationKind::RankedReaction(ReactionKind::LunarCharged),
                L::CrystallizeBullet => CalculationKind::RankedReaction(ReactionKind::LunarCrystallize),
                L::BloomFollowUp => CalculationKind::DirectReaction(ReactionKind::LunarBloom),
                L::CrystallizeFollowUp => CalculationKind::DirectReaction(ReactionKind::LunarCrystallize),
                L::StellarSwirlBurst => CalculationKind::RankedReaction(ReactionKind::StellarSwirl),
            };
            self.emitter = CombatSource::ClientGadget(gadget);
            self.owner = owner;
            let direct = matches!(calculation, CalculationKind::DirectReaction(_));

            self.reaction_owner = None;
            self.origin = Some(if direct {
                DamageOrigin::Character
            } else {
                DamageOrigin::Reaction
            });
            self.attack_type = None;
            self.damage_type = Some(DamageType::Reaction);
            self.route = DamageRoute::Recognized(calculation);
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(super) struct AuraStamp {
        pub observed_ms: u64,

        pub client_ability_time: Option<f64>,
        pub client_packet_sent_ms: Option<u64>,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(super) struct AuraChange {
        pub target: u32,
        pub modifier: u32,
        pub element: Element,
        pub applier: Option<CombatSource>,
        pub applied: AuraStamp,
        pub removed: Option<AuraStamp>,
    }

    #[derive(Debug, Default)]
    pub(super) struct AuraObservations {
        targets: BTreeMap<u32, BTreeMap<u32, AuraObservation>>,
        removed: BTreeMap<u32, std::collections::VecDeque<AuraChange>>,
        cloud_updates: BTreeMap<u32, (u32, u64)>,
        cloud_participants: BTreeMap<(u32, u32), BTreeMap<u32, u64>>,
        electro_charged_owners: BTreeMap<u32, ElectroChargedObservation>,
        reaction_owners: BTreeMap<(u32, CombatTransformativeReaction), ReactionObservation>,
        conduction_notices: BTreeMap<u32, ElectroChargedObservation>,
        periodic_hit: Option<PeriodicHit>,
    }

    #[derive(Clone, Copy, Debug)]
    struct PeriodicHit {
        packet: u32,
        frame: u32,
        clock: u32,
        source: Option<(u32, CombatSource)>,
    }

    #[derive(Clone, Copy, Debug)]
    struct ElectroChargedObservation {
        owner: Option<u32>,
        update: ElectroChargedOwnership,
        stamp: AuraStamp,
    }

    #[derive(Clone, Copy, Debug)]
    struct ReactionObservation {
        owner: u32,
        stamp: AuraStamp,
        emitter_barrier_active: bool,
    }

    impl AuraStamp {
        fn precedes_notice(self, next: Self) -> bool {
            if let (Some(previous), Some(current)) = (self.client_ability_time, next.client_ability_time) {
                if previous != current {
                    return previous < current;
                }
            }
            self.precedes(next.observed_ms, next.client_packet_sent_ms, u64::MAX)
        }

        fn precedes(self, observed_ms: u64, client_sent_ms: Option<u64>, max_age_ms: u64) -> bool {
            if let (Some(update), Some(event)) = (self.client_packet_sent_ms, client_sent_ms) {
                return event.checked_sub(update).is_some_and(|age| age <= max_age_ms);
            }
            observed_ms
                .checked_sub(self.observed_ms)
                .is_some_and(|age| age <= max_age_ms)
        }
    }

    #[derive(Clone, Copy, Debug)]
    struct AuraObservation {
        element: Element,
        applier: Option<CombatSource>,
        stamp: AuraStamp,
    }

    impl AuraObservations {
        pub(super) fn observe_cloud_update(&mut self, target: u32, emitter: u32, clock: u64) {
            self.cloud_updates.insert(target, (emitter, clock));
        }

        pub(super) fn retain_targets(&mut self, present: impl Fn(u32) -> bool) {
            self.targets.retain(|&target, _| present(target));
            self.cloud_participants.retain(|&(target, _), _| present(target));
            self.removed.retain(|&target, _| present(target));
            self.cloud_updates.retain(|&target, _| present(target));
            self.electro_charged_owners.retain(|&target, _| present(target));
            self.conduction_notices.retain(|&target, _| present(target));
            self.reaction_owners.retain(|&(target, _), _| present(target));
        }

        pub(super) fn modifier(
            &mut self,
            target: u32,
            modifier: u32,
            change: CombatAuraChange,
            stamp: AuraStamp,
            applier: Option<CombatSource>,
        ) -> Option<AuraChange> {
            if change == CombatAuraChange::Remove {
                let modifiers = self.targets.get_mut(&target)?;
                if !modifiers.get(&modifier)?.stamp.precedes_notice(stamp) {
                    return None;
                }
                let aura = modifiers.remove(&modifier)?;
                let transition = AuraChange {
                    target,
                    modifier,
                    element: aura.element,
                    applier: aura.applier,
                    applied: aura.stamp,
                    removed: Some(stamp),
                };
                let history = self.removed.entry(target).or_default();
                if history.len() == 32 {
                    history.pop_front();
                }
                history.push_back(transition);
                return Some(transition);
            }
            let CombatAuraChange::Apply(element) = change else {
                return None;
            };
            let element = combat_element(element);
            let modifiers = self.targets.entry(target).or_default();
            if modifiers
                .get(&modifier)
                .is_some_and(|aura| !aura.stamp.precedes_notice(stamp))
                || self
                    .removed
                    .get(&target)
                    .into_iter()
                    .flatten()
                    .rev()
                    .find(|previous| previous.modifier == modifier)
                    .and_then(|previous| previous.removed)
                    .is_some_and(|removed| !removed.precedes_notice(stamp))
            {
                return None;
            }
            if modifiers.len() < 32 || modifiers.contains_key(&modifier) {
                modifiers.insert(
                    modifier,
                    AuraObservation {
                        element,
                        stamp,
                        applier,
                    },
                );
                return Some(AuraChange {
                    target,
                    modifier,
                    element,
                    applier,
                    applied: stamp,
                    removed: None,
                });
            }
            None
        }

        pub(super) fn reaction_owner(
            &mut self,
            target: u32,
            reaction: CombatTransformativeReaction,
            owner: u32,
            stamp: AuraStamp,
            emitter_barrier_active: bool,
        ) {
            let key = (target, reaction);
            if self.reaction_owners.get(&key).is_none_or(|previous| {
                previous
                    .stamp
                    .precedes(stamp.observed_ms, stamp.client_packet_sent_ms, u64::MAX)
            }) {
                self.reaction_owners.insert(
                    key,
                    ReactionObservation {
                        owner,
                        stamp,
                        emitter_barrier_active,
                    },
                );
            }
        }

        pub(super) fn electro_charged_owner(
            &mut self,
            target: u32,
            update: ElectroChargedOwnership,
            stamp: AuraStamp,
        ) {
            let prior = match update {
                ElectroChargedOwnership::TriggeredByAvatar(_) => self.electro_charged_owners.get(&target),
                ElectroChargedOwnership::ConductedFromMonster(_) => self.conduction_notices.get(&target),
            };
            if let Some(previous) = prior
                && !previous
                    .stamp
                    .precedes(stamp.observed_ms, stamp.client_packet_sent_ms, u64::MAX)
            {
                return;
            }
            let owner = match update {
                ElectroChargedOwnership::TriggeredByAvatar(owner) => Some(owner),
                ElectroChargedOwnership::ConductedFromMonster(origin) => origin
                    .and_then(|origin| self.electro_charged_owners.get(&origin))
                    .filter(|source| {
                        source
                            .stamp
                            .precedes(stamp.observed_ms, stamp.client_packet_sent_ms, 10_000)
                    })
                    .and_then(|source| source.owner),
            };
            let observation = ElectroChargedObservation { owner, update, stamp };
            if matches!(update, ElectroChargedOwnership::ConductedFromMonster(_)) {
                self.conduction_notices.insert(target, observation);
                if owner.is_none() {
                    return;
                }
            }
            if self.electro_charged_owners.get(&target).is_none_or(|previous| {
                previous
                    .stamp
                    .precedes(stamp.observed_ms, stamp.client_packet_sent_ms, u64::MAX)
            }) {
                self.electro_charged_owners.insert(target, observation);
            }
        }

        pub(super) fn correlate_electro_charged_hits(&mut self, hit: &mut LiveHit) {
            let (target, Some(CombatHitKind::ElectroCharged(kind))) = (hit.target, hit.wire.kind) else {
                return;
            };
            let (Some((packet, _)), Some(frame), Some(clock)) =
                (hit.wire.packet_entry, hit.hit_token, hit.wire.client_hit_clock)
            else {
                return;
            };
            if hit.reported_amount <= 0.0 || frame == 0 || clock == 0 {
                return;
            }
            let previous = self
                .periodic_hit
                .filter(|last| (last.packet, last.frame, last.clock) == (packet, frame, clock));
            match kind {
                CombatElectroChargedHit::Periodic => {
                    let source = match previous {
                        Some(previous) => previous.source.filter(|&(id, _)| id == target),
                        None => hit.reaction_owner.map(|owner| (target, owner)),
                    };
                    self.periodic_hit = Some(PeriodicHit {
                        packet,
                        frame,
                        clock,
                        source,
                    });
                }
                CombatElectroChargedHit::Conducted
                    if hit.conducted_from.is_none()
                        && hit.reaction_update.is_some_and(|notice| {
                            notice.client_packet_sent_ms.is_some()
                                && notice.client_packet_sent_ms == hit.wire.client_packet_sent_ms
                        }) =>
                {
                    if let Some((source, owner)) = previous.and_then(|previous| previous.source)
                        && source != target
                    {
                        hit.conducted_from = Some(CombatSource::NativeMonster(source));
                        hit.conducted_from_inferred = true;
                        hit.reaction_owner = Some(owner);
                    }
                }
                _ => {}
            }
        }

        fn applied_at(
            &self,
            target: u32,
            element: Element,
            observed_ms: u64,
            client_sent_ms: Option<u64>,
        ) -> Option<AuraStamp> {
            self.auras_at(target, observed_ms, client_sent_ms)
                .filter_map(|(observed_element, stamp)| (observed_element == element).then_some(stamp))
                .max_by_key(|stamp| match (client_sent_ms, stamp.client_packet_sent_ms) {
                    (Some(_), Some(sent)) => (true, sent, stamp.observed_ms),
                    _ => (false, 0, stamp.observed_ms),
                })
        }

        fn auras_at(
            &self,
            target: u32,
            observed_ms: u64,
            client_sent_ms: Option<u64>,
        ) -> impl Iterator<Item = (Element, AuraStamp)> + '_ {
            let current = self
                .targets
                .get(&target)
                .into_iter()
                .flat_map(|modifiers| modifiers.values())
                .map(|aura| (aura.element, aura.stamp));
            let removed = self
                .removed
                .get(&target)
                .into_iter()
                .flatten()
                .filter(move |aura| {
                    aura.removed
                        .is_some_and(|stamp| !stamp.precedes(observed_ms, client_sent_ms, u64::MAX))
                })
                .map(|aura| (aura.element, aura.applied));
            current
                .chain(removed)
                .filter(move |(_, stamp)| stamp.precedes(observed_ms, client_sent_ms, u64::MAX))
        }

        fn amplifying_reaction(
            &self,
            target: u32,
            element: Option<Element>,
            observed_ms: u64,
            client_sent_ms: Option<u64>,
        ) -> Option<ReactionKind> {
            match element? {
                Element::Hydro => Some(ReactionKind::Vaporize),
                Element::Cryo => Some(ReactionKind::Melt),
                Element::Pyro => match (
                    self.applied_at(target, Element::Hydro, observed_ms, client_sent_ms)
                        .is_some(),
                    self.applied_at(target, Element::Cryo, observed_ms, client_sent_ms)
                        .is_some(),
                ) {
                    (true, false) => Some(ReactionKind::Vaporize),
                    (false, true) => Some(ReactionKind::Melt),
                    _ => None,
                },
                _ => None,
            }
        }

        pub(super) fn resolve(
            &self,
            emitter: CombatSource,
            owner: Option<CombatSource>,
            owner_avatar_id: Option<u32>,
            target: u32,
            wire: CombatHitEvidence,
            received_ms: u64,
        ) -> LiveHit {
            let element = wire.element.map(combat_element);
            let monster = Some(target);
            let electro_charged = match (wire.kind, emitter) {
                (Some(CombatHitKind::ElectroCharged(hit)), CombatSource::NativeMonster(id))
                    if Some(id) == monster =>
                {
                    Some(hit)
                }
                _ => None,
            };
            let scoped_reaction = match (wire.kind, emitter) {
                (
                    Some(CombatHitKind::ScopedReaction {
                        reaction,
                        emitter: host,
                    }),
                    CombatSource::Avatar(_),
                ) => Some((reaction, CombatSource::NativeMonster(host))),
                (
                    Some(CombatHitKind::ScopedReaction {
                        reaction: CombatTransformativeReaction::Burning,
                        emitter: host,
                    }),
                    CombatSource::NativeMonster(attacker),
                ) if host == attacker && monster.is_some() => {
                    Some((CombatTransformativeReaction::Burning, emitter))
                }
                (
                    Some(CombatHitKind::ScopedReaction {
                        reaction:
                            reaction @ (CombatTransformativeReaction::Shatter | CombatTransformativeReaction::Swirl(_)),
                        emitter: host,
                    }),
                    CombatSource::ReactionAbility(_),
                ) if Some(host) == monster => Some((reaction, CombatSource::NativeMonster(host))),
                _ => None,
            };
            let direct = match wire.kind {
                Some(CombatHitKind::DirectReaction {
                    avatar,
                    kind,
                    gadget,
                    action,
                }) if owner_avatar_id == Some(avatar) => Some((kind, gadget, action)),
                _ => None,
            };
            let stellar_swirl = match wire.kind {
                Some(CombatHitKind::StellarSwirl { avatar, gadget, action })
                    if owner_avatar_id == Some(avatar) =>
                {
                    Some((gadget, action))
                }
                _ => None,
            };
            let (attack_type, damage_type) = match wire.kind {
                Some(CombatHitKind::Skill { avatar }) if owner_avatar_id == Some(avatar) => {
                    (Some(DamageType::ElementalSkill), Some(DamageType::ElementalSkill))
                }
                Some(CombatHitKind::Burst { avatar }) if owner_avatar_id == Some(avatar) => {
                    (Some(DamageType::ElementalBurst), Some(DamageType::ElementalBurst))
                }
                Some(CombatHitKind::LinkedMarkHit)
                    if owner_avatar_id == Some(astralia_protocol::combat::wire().linked_owner) =>
                {
                    (Some(DamageType::ElementalSkill), Some(DamageType::ElementalSkill))
                }
                Some(CombatHitKind::ConfiguredAttack {
                    avatar, action, damage, ..
                }) if owner_avatar_id == Some(avatar) => (Some(attack_class(action)), Some(attack_class(damage))),
                Some(CombatHitKind::ConfiguredGadgetAttack {
                    avatar, action, damage, ..
                }) if owner_avatar_id == Some(avatar) => (action.map(attack_class), Some(attack_class(damage))),
                Some(CombatHitKind::DirectReaction { .. }) if let Some((_, _, action)) = direct => {
                    (action.map(attack_class), Some(DamageType::Reaction))
                }
                Some(CombatHitKind::StellarSwirl { .. }) if let Some((_, action)) = stellar_swirl => {
                    (action.map(attack_class), Some(DamageType::Reaction))
                }
                _ if electro_charged.is_some() || scoped_reaction.is_some() => (None, Some(DamageType::Reaction)),
                _ => (None, None),
            };
            let reaction =
                wire.amplification
                    .filter(|&factor| factor > 1.0)
                    .and_then(|_| match wire.amplifying_reaction {
                        Some(astralia_core::domain::CombatAmplifyingReaction::Vaporize) => {
                            Some(ReactionKind::Vaporize)
                        }
                        Some(astralia_core::domain::CombatAmplifyingReaction::Melt) => Some(ReactionKind::Melt),
                        None => {
                            self.amplifying_reaction(monster?, element, received_ms, wire.client_packet_sent_ms)
                        }
                    });
            let additive = match (wire.additive_reaction, owner) {
                (
                    Some(astralia_core::domain::CombatAdditiveReaction::Aggravate),
                    Some(CombatSource::Avatar(_)),
                ) => Some(ReactionKind::Aggravate),
                (Some(astralia_core::domain::CombatAdditiveReaction::Spread), Some(CombatSource::Avatar(_))) => {
                    Some(ReactionKind::Spread)
                }
                _ => None,
            };
            let calculation = if stellar_swirl.is_some() {
                Some(CalculationKind::RankedReaction(ReactionKind::StellarSwirl))
            } else if let Some((kind, _, _)) = direct {
                use astralia_core::domain::CombatDirectReaction as D;
                Some(CalculationKind::DirectReaction(match kind {
                    D::LunarCharged => ReactionKind::LunarCharged,
                    D::LunarBloom => ReactionKind::LunarBloom,
                    D::LunarCrystallize => ReactionKind::LunarCrystallize,
                    D::StellarConduct => ReactionKind::StellarConduct,
                    D::StellarSwirl => ReactionKind::StellarSwirl,
                }))
            } else if let Some((reaction, _)) = scoped_reaction {
                Some(CalculationKind::Transformative(match reaction {
                    CombatTransformativeReaction::Burning => ReactionKind::Burning,
                    CombatTransformativeReaction::Overloaded => ReactionKind::Overloaded,
                    CombatTransformativeReaction::Superconduct => ReactionKind::Superconduct,
                    CombatTransformativeReaction::Shatter => ReactionKind::Shatter,
                    CombatTransformativeReaction::Swirl(_) => ReactionKind::Swirl,
                }))
            } else {
                match (wire.amplification, reaction, damage_type) {
                    (Some(_), Some(kind), _) => Some(CalculationKind::Amplifying(kind)),
                    (None, _, _) if electro_charged.is_some() => {
                        Some(CalculationKind::Transformative(ReactionKind::ElectroCharged))
                    }
                    (None, _, _) if additive.is_some() => additive.map(CalculationKind::Additive),

                    (
                        None,
                        _,
                        Some(DamageType::ElementalSkill | DamageType::ElementalBurst | DamageType::Special),
                    ) => Some(CalculationKind::Talent),
                    (None, _, Some(DamageType::Normal | DamageType::Charged | DamageType::Plunging))
                        if element == Some(Element::Physical) =>
                    {
                        Some(CalculationKind::Talent)
                    }
                    (None, _, Some(DamageType::Normal | DamageType::Charged | DamageType::Plunging))
                        if element.is_some()
                            && matches!(wire.kind, Some(CombatHitKind::ConfiguredAttack { avatar, .. }
                        | CombatHitKind::ConfiguredGadgetAttack { avatar, .. }) if Some(avatar) == owner_avatar_id) =>
                    {
                        Some(CalculationKind::Talent)
                    }
                    _ => None,
                }
            };
            let electro_charged_update = electro_charged.and_then(|kind| {
                let target = monster?;
                let (update, max_age) = if kind == CombatElectroChargedHit::Conducted {
                    (self.conduction_notices.get(&target)?, 1_000)
                } else {
                    (self.electro_charged_owners.get(&target)?, 10_000)
                };
                if kind == CombatElectroChargedHit::Initial
                    && matches!(update.update, ElectroChargedOwnership::ConductedFromMonster(_))
                {
                    return None;
                }
                update
                    .stamp
                    .precedes(received_ms, wire.client_packet_sent_ms, max_age)
                    .then_some(update)
            });
            let scoped_owner_update = scoped_reaction.and_then(|(reaction, host)| {
                let CombatSource::NativeMonster(host) = host else {
                    return None;
                };
                self.reaction_owners
                    .get(&(host, reaction))
                    .filter(|notice| notice.stamp.precedes(received_ms, wire.client_packet_sent_ms, 10_000))
            });

            let reaction_blocked_by_barrier = scoped_reaction.is_some_and(|(_, host)| {
                host == CombatSource::NativeMonster(target)
                    && scoped_owner_update.is_some_and(|notice| {
                        notice.emitter_barrier_active
                            && notice
                                .stamp
                                .client_packet_sent_ms
                                .zip(wire.client_damage_ms)
                                .is_some_and(|(sent, damage)| {
                                    sent.checked_sub(damage).is_some_and(|age| age <= 1000)
                                })
                    })
            });
            let reaction_owner = electro_charged_update
                .and_then(|update| update.owner.map(CombatSource::Avatar))
                .or_else(|| scoped_owner_update.map(|notice| CombatSource::Avatar(notice.owner)))
                .or_else(|| {
                    scoped_reaction.and_then(|_| matches!(emitter, CombatSource::Avatar(_)).then_some(emitter))
                })
                .or_else(|| {
                    matches!(calculation, Some(CalculationKind::Additive(_)))
                        .then_some(owner)
                        .flatten()
                })
                .or_else(|| reaction.and(owner).filter(|_| wire.amplification_owner));
            let owner = if electro_charged.is_some() || scoped_reaction.is_some() {
                None
            } else {
                owner
            };
            let conducted_from = electro_charged
                .filter(|kind| *kind == CombatElectroChargedHit::Conducted)
                .and_then(|_| match electro_charged_update?.update {
                    ElectroChargedOwnership::ConductedFromMonster(source) => source,
                    _ => None,
                })
                .map(CombatSource::NativeMonster);
            let aura_element = match (reaction, element) {
                (Some(ReactionKind::Vaporize), Some(Element::Pyro)) => Some(Element::Hydro),
                (Some(ReactionKind::Vaporize), Some(Element::Hydro))
                | (Some(ReactionKind::Melt), Some(Element::Cryo)) => Some(Element::Pyro),
                (Some(ReactionKind::Melt), Some(Element::Pyro)) => Some(Element::Cryo),
                _ => None,
            };
            let reaction_aura = aura_element
                .and_then(|element| self.applied_at(monster?, element, received_ms, wire.client_packet_sent_ms));
            let aura_observations = monster
                .into_iter()
                .flat_map(|target| self.auras_at(target, received_ms, wire.client_packet_sent_ms))
                .collect();
            let origin = match damage_type {
                Some(DamageType::Reaction) if direct.is_some() => Some(DamageOrigin::Character),
                Some(DamageType::Reaction) => Some(DamageOrigin::Reaction),
                Some(_) => Some(DamageOrigin::Character),
                None if additive.is_some() => Some(DamageOrigin::Character),
                None if reaction.is_some() && reaction_owner.is_some() => Some(DamageOrigin::Character),
                None => None,
            };
            let route = if let Some(kind) = calculation {
                DamageRoute::Recognized(kind)
            } else if wire.amplification.is_some_and(|value| value > 1.0) {
                DamageRoute::ReportedWithAmplification
            } else {
                DamageRoute::Reported
            };
            let reported_amount = wire.damage_before_amplification * wire.amplification.unwrap_or(1.0);
            let physical_emitter = match wire.kind {
                Some(CombatHitKind::DirectReaction { .. }) => direct
                    .and_then(|(_, gadget, _)| gadget)
                    .map_or(emitter, CombatSource::ClientGadget),
                Some(CombatHitKind::StellarSwirl { .. }) => stellar_swirl
                    .and_then(|(gadget, _)| gadget)
                    .map_or(emitter, CombatSource::ClientGadget),
                Some(CombatHitKind::ConfiguredGadgetAttack { avatar, gadget, .. })
                    if owner_avatar_id == Some(avatar) =>
                {
                    CombatSource::ClientGadget(gadget)
                }
                _ => scoped_reaction.map_or(emitter, |(_, host)| host),
            };
            LiveHit {
                reported_attacker: emitter,
                emitter: physical_emitter,
                owner,
                reaction_owner,
                conducted_from,
                conducted_from_inferred: false,
                target,
                origin,
                element,
                attack_type,
                damage_type,
                route,
                amplifying_reaction: reaction,
                hit_observed_ms: received_ms,
                dds_target_state_before_hit: None,
                reaction_aura,
                reaction_update: electro_charged_update
                    .map(|update| update.stamp)
                    .or_else(|| scoped_owner_update.map(|notice| notice.stamp)),
                reaction_blocked_by_barrier,
                aura_observations,
                wire,
                hit_token: wire.hit_token,
                reported_amount,
            }
        }
    }

    fn attack_class(class: CombatAttackClass) -> DamageType {
        match class {
            CombatAttackClass::Normal => DamageType::Normal,
            CombatAttackClass::Charged => DamageType::Charged,
            CombatAttackClass::Plunging => DamageType::Plunging,
            CombatAttackClass::Skill => DamageType::ElementalSkill,
            CombatAttackClass::Burst => DamageType::ElementalBurst,
            CombatAttackClass::Special => DamageType::Special,
        }
    }
    fn combat_element(element: CombatElement) -> Element {
        match element {
            CombatElement::Physical => Element::Physical,
            CombatElement::Pyro => Element::Pyro,
            CombatElement::Hydro => Element::Hydro,
            CombatElement::Dendro => Element::Dendro,
            CombatElement::Electro => Element::Electro,
            CombatElement::Cryo => Element::Cryo,
            CombatElement::Anemo => Element::Anemo,
            CombatElement::Geo => Element::Geo,
        }
    }
}

mod live_elemental {
    use crate::runtime::elemental_rules::{ElementalProfile, FieldConstruct};
    use crate::runtime::live_damage::{DamageRoute, LiveHit};
    use crate::world::World;
    use astralia_combat::{
        core::*,
        elemental::{
            constructs::{ConstructId, ConstructRule, ConstructRuntime},
            geometry::CombatPosition,
            icd::IcdTracker,
            resolve::Application,
        },
        time::CombatTime,
    };
    use astralia_core::domain::CombatSource;
    use std::collections::{BTreeMap, VecDeque};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct ContactKey {
        owner: u32,
        target: u32,
        packet: (u32, u32),
        stele_host: Option<(u32, u32)>,
        action: Option<(i32, u32)>,
    }

    #[derive(Debug)]
    pub(super) struct LiveElemental {
        profile: &'static ElementalProfile,
        icd: IcdTracker,
        now: CombatTime,
        contacts: VecDeque<ContactKey>,
        epoch: Option<u64>,
        constructs: ConstructRuntime,
        construct_positions: BTreeMap<u32, (ConstructId, CombatPosition)>,
    }

    fn position(vec: astralia_core::Vec3) -> Result<CombatPosition, CombatError> {
        Ok(CombatPosition {
            x: CombatFloat::new(vec.x.into())?,
            y: CombatFloat::new(vec.y.into())?,
            z: CombatFloat::new(vec.z.into())?,
        })
    }

    fn is_elemental_contact(hit: &LiveHit) -> bool {
        use astralia_combat::damage::instance::CalculationKind;
        matches!(
            hit.route,
            DamageRoute::Recognized(
                CalculationKind::Talent | CalculationKind::Amplifying(_) | CalculationKind::Additive(_)
            )
        )
    }

    fn resolved_application(
        profile: &ElementalProfile,
        avatar: u32,
        hit: &LiveHit,
    ) -> Result<Option<Application>, CombatError> {
        let (Some(kind), Some(element)) = (hit.wire.kind, hit.element) else {
            return Ok(None);
        };
        (profile.attack)(avatar, kind, element, hit.wire.gadget_resource)
            .or_else(|| (profile.extra_application)(avatar, &hit.wire))
            .map(|(gauge, standard)| {
                Ok(Application {
                    gauge: CombatFloat::new(gauge)?,
                    icd: (profile.application_icd)(avatar, kind, &hit.wire, standard)?,
                })
            })
            .transpose()
    }

    impl LiveElemental {
        pub fn ward_hit(
            &mut self,
            world: &mut World,
            target: u32,
            attacker: Option<u32>,
            hit: &LiveHit,
        ) -> Result<(), CombatError> {
            let Some(element) = hit.element else {
                return Ok(());
            };
            let contact_owner = match hit.owner {
                Some(CombatSource::Avatar(owner)) => Some(owner),
                _ => None,
            };
            let key = contact_owner
                .zip(hit.wire.packet_entry)
                .map(|(owner, packet)| ContactKey {
                    owner,
                    target,
                    packet,
                    stele_host: self.stele_resonance_host(hit),
                    action: hit.wire.ability_local_code.zip(hit.wire.ability_action),
                });
            if key.is_some_and(|key| self.contacts.contains(&key)) {
                return Ok(());
            }
            let mut gauge = 0.;
            if let Some(avatar) = attacker
                && let Some(owner) = contact_owner
                && is_elemental_contact(hit)
                && let Some(application) = resolved_application(self.profile, avatar, hit)?
            {
                let epoch = *self.epoch.get_or_insert(hit.hit_observed_ms);
                let at = CombatTime(
                    hit.hit_observed_ms
                        .saturating_sub(epoch)
                        .saturating_mul(1000)
                        .max(self.now.0),
                );
                let multiplier = self.icd.application_multiplier(
                    &application.icd,
                    owner_id(owner),
                    EntityId(u64::from(target)),
                    at,
                )?;
                gauge = CombatFloat::new(application.gauge.get() * multiplier.get())?.get();
            }
            let poise = attacker
                .zip(hit.wire.kind)
                .map_or(0., |(avatar, kind)| (self.profile.ward_poise)(avatar, kind));
            world.observe_abyss_ward_hit(
                target,
                element,
                f64::from(hit.wire.damage_before_amplification.max(0.)),
                gauge,
                poise,
            )?;
            if let Some(key) = key {
                if self.contacts.len() >= 256 {
                    self.contacts.pop_front();
                }
                self.contacts.push_back(key);
            }
            Ok(())
        }

        pub fn new(profile: &'static ElementalProfile) -> Result<Self, CombatError> {
            Ok(Self {
                profile,
                icd: IcdTracker::default(),
                now: CombatTime(0),
                contacts: Default::default(),
                epoch: None,
                constructs: ConstructRuntime::new(
                    ConstructRule::new()?,
                    astralia_combat::profile::rules().values.max_geo_constructs,
                    16,
                )?,
                construct_positions: BTreeMap::new(),
            })
        }

        pub fn observe_field_construct(
            &mut self,
            owner: u32,
            resource: u32,
            entity: u32,
            pos: astralia_core::Vec3,
            millis: u64,
        ) -> Result<(), CombatError> {
            let Some(kind) = (self.profile.field_construct)(resource) else {
                return Ok(());
            };
            let pos = position(pos)?;
            let epoch = *self.epoch.get_or_insert(millis);
            let at = CombatTime(millis.saturating_sub(epoch).saturating_mul(1000).max(self.now.0));
            self.now = at;
            self.constructs.advance_to(at)?;
            self.construct_positions
                .retain(|_, (slot, _)| self.constructs.contains(*slot));
            if let Some((_, previous)) = self.construct_positions.get_mut(&entity) {
                *previous = pos;
                return Ok(());
            }
            let slot = match kind {
                FieldConstruct::Geo(lifetime) if owner != 0 => {
                    self.constructs.place(owner_id(owner), true, Some(lifetime), at)?.id
                }
                _ => return Ok(()),
            };
            self.construct_positions
                .retain(|_, (slot, _)| self.constructs.contains(*slot));
            self.construct_positions.insert(entity, (slot, pos));
            Ok(())
        }

        pub(super) fn stele_resonance_host(&self, hit: &LiveHit) -> Option<(u32, u32)> {
            let CombatSource::ClientGadget(stele) = hit.emitter else {
                return None;
            };
            let host = (self.profile.stele_resonance_host)(&hit.wire)?;
            if stele == host {
                return Some((stele, host));
            }
            let &(stele_slot, stele_pos) = self.construct_positions.get(&stele)?;
            let &(host_slot, host_pos) = self.construct_positions.get(&host)?;
            if stele_slot == host_slot
                || !self.constructs.contains(stele_slot)
                || !self.constructs.contains(host_slot)
            {
                return None;
            }
            let (radius, height) = (self.profile.stele_resonance_shape)();
            ((stele_pos.x.get() - host_pos.x.get()).hypot(stele_pos.z.get() - host_pos.z.get()) <= radius
                && (stele_pos.y.get() - host_pos.y.get()).abs() <= height)
                .then_some((stele, host))
        }

        pub fn forget_field_construct(&mut self, entity: u32) {
            let Some((slot, _)) = self.construct_positions.remove(&entity) else {
                return;
            };
            let _ = self.constructs.destroy(slot, self.constructs.now());
        }
    }

    fn owner_id(id: u32) -> EntityId {
        EntityId(u64::from(id) | (1 << 32))
    }
}

mod live_environment {
    use crate::world::World;
    use astralia_combat::{
        core::CombatFloat,
        environment::{CorrosionProfile, EnvironmentRule, evaluate_corrosion_tick},
    };
    use astralia_core::domain::Event;
    use astralia_protocol::resource::avatars::AvatarCatalog;
    use std::time::{Duration, Instant};

    pub(super) fn publish_hp(
        world: &mut World,
        avatar: u32,
        current: f32,
        maximum: f32,
        active: bool,
        now: Instant,
        out: &mut Vec<Event>,
    ) {
        if current == 0. && world.avatar_bonds.remove(&avatar).is_some() {
            out.push(Event::AvatarBondChanged {
                avatar_id: avatar,
                current: 0.,
            });
        }
        out.push(Event::AvatarHpChanged {
            avatar_id: avatar,
            current,
            maximum,
        });
        if current == 0. && active {
            crate::runtime::barbara::revive_fallen(world, avatar, maximum, now, out);
            select_living_reserve(world, out);
        }
    }

    pub(super) fn select_living_reserve(world: &mut World, out: &mut Vec<Event>) {
        let active = if world.roster.selected == 0 {
            world.chat.initial_avatar
        } else {
            world.roster.selected
        };
        if !world.avatar_is_defeated(active) {
            return;
        }
        let Some((successor, entity)) = world
            .roster
            .team
            .into_iter()
            .filter(|&id| id != 0 && !world.avatar_is_defeated(id))
            .find_map(|successor| {
                let entity = world
                    .chat
                    .avatar_catalog
                    .as_ref()
                    .and_then(|catalog| catalog.entity_id(successor, world.chat.initial_avatar));
                entity.map(|entity| (successor, entity))
            })
        else {
            return;
        };
        let previous_entity = world.entity_id;
        if world.set_team(world.roster.team, successor).is_err() {
            return;
        }
        world.entity_id = entity;
        out.push(Event::AvatarSelected {
            previous_entity,
            speed: world.speed,
            motion_state: world.motion_state,
            skill: 0,
            accepted: true,
        });
    }

    pub(super) fn tick_corrosion(
        world: &mut World,
        catalog: Option<&AvatarCatalog>,
        initial: u32,
        now: Instant,
        out: &mut Vec<Event>,
    ) {
        if world.corrosion_ticks.is_empty() {
            return;
        }
        let (Ok(profile), Ok(rule)) = (CorrosionProfile::rifthound(), EnvironmentRule::new()) else {
            return;
        };
        let interval = Duration::from_micros(profile.interval.0);
        let mut due = 0;
        world.corrosion_ticks.retain(|_, (next, left)| {
            if now >= *next {
                due += 1;
                *left -= 1;
                *next += interval;
            }
            *left > 0
        });
        if due == 0 {
            return;
        }
        let active = if world.roster.selected == 0 {
            initial
        } else {
            world.roster.selected
        };
        for avatar in world.roster.team.into_iter().filter(|avatar| *avatar != 0) {
            let Ok(report) =
                crate::runtime::combat_authority::assemble_authority_report(world, catalog, avatar, None)
            else {
                continue;
            };
            let Ok(maximum) = CombatFloat::new(report.final_hp) else {
                continue;
            };
            let Ok(ratio) = CombatFloat::new(profile.ratio_per_tick.get() * f64::from(due)) else {
                continue;
            };
            let Ok(amount) = evaluate_corrosion_tick(&rule, maximum, ratio) else {
                continue;
            };
            if let Some((current, maximum)) = world.avatar_environment_drain(
                avatar,
                maximum.get() as f32,
                amount.get() as f32,
                avatar == active,
                profile.off_field_threshold.get(),
            ) {
                publish_hp(world, avatar, current, maximum, avatar == active, now, out);
            }
        }
    }
}

mod live_healing {
    use crate::world::World;
    use astralia_combat::{
        character::{alyosha, furina},
        core::{CombatError, CombatFloat, EntityCombatState, EntityId, Provenance, Stat, StatValue},
        damage::rounding::{NumericPolicy, Precision, Rounding},
        formula::Formula,
        healing,
    };
    use astralia_core::domain::Event;
    use astralia_protocol::resource::avatars::AvatarCatalog;
    use std::time::Instant;

    use crate::runtime::combat_authority::assemble_authority_report;

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct PartyBurstHeal {
        avatar: u32,
        skill: u32,
        group: u32,
        level_up: u8,
        ability: String,
        flat: String,
        ratio: String,
        attack: bool,
    }

    #[derive(Debug)]
    struct HealingWindow {
        caster: u32,
        formula: Formula,
        provenance: Provenance,
        interval: std::time::Duration,
        next: Instant,
        end: Instant,
        field: Option<(astralia_core::Vec3, EntityCombatState)>,
    }

    #[derive(Debug, Default)]
    pub(super) struct PeriodicHeals(Vec<HealingWindow>);

    impl PeriodicHeals {
        pub(super) fn clear(&mut self) {
            self.0.clear();
        }

        pub(super) fn on_burst(
            &mut self,
            world: &World,
            catalog: &AvatarCatalog,
            holder: u32,
            skill: u32,
            now: Instant,
        ) -> Result<(), CombatError> {
            use astralia_combat::character::{escoffier, jean, xianyun};
            if !world.roster.team.contains(&holder) || world.avatar_is_defeated(holder) {
                return Ok(());
            }
            let constellation = world.roster.constellation_for(holder, world.chat.initial_avatar);
            let (formula, provenance, interval, duration, field) = match (holder, skill) {
                pair if pair == (xianyun::avatar_id(), xianyun::skill_burst()) => {
                    let values = healing_talent_values()?;
                    let base = u8::try_from(base_skill_level(world, catalog, holder, skill)?)
                        .map_err(|_| CombatError::Invalid)?;
                    let level = u16::from(xianyun::effective_burst_level(base, constellation)?);
                    let provenance = xianyun::xianyun_provenance();
                    let request = xianyun::drone_heal_request(
                        values,
                        level,
                        EntityId(u64::from(holder)),
                        EntityId(u64::from(holder)),
                        NumericPolicy {
                            precision: Precision::F32,
                            rounding: Rounding::None,
                        },
                        provenance.clone(),
                    )?;
                    (
                        request.base,
                        provenance,
                        xianyun::drone_heal_interval_secs(values, level)?,
                        xianyun::drone_timer_secs(values, level)?,
                        None,
                    )
                }
                pair if pair == (escoffier::avatar_id(), escoffier::skill_burst()) && world.roster.maximum => {
                    let ratio = escoffier::rehab_diet_hot_ratio(healing_talent_values()?)?;
                    (
                        escoffier::rehab_diet_tick_formula(ratio.get())?,
                        escoffier::escoffier_provenance(),
                        1.,
                        escoffier::rehab_diet_duration_secs(constellation)?,
                        None,
                    )
                }
                pair if pair == (jean::avatar_id(), jean::skill_burst()) => {
                    let origin = world.position().ok_or(CombatError::Invalid)?;
                    let base = u8::try_from(base_skill_level(world, catalog, holder, skill)?)
                        .map_err(|_| CombatError::Invalid)?;
                    let level = u16::from(jean::effective_burst_level(base, constellation)?);
                    let formula = jean::field_tick_heal_formula_at(healing_talent_values()?, level)?;
                    (
                        formula,
                        jean::jean_provenance(),
                        jean::field_tick_interval_secs(),
                        jean::burst_duration_secs(),
                        Some((origin, heal_state(world, catalog, holder)?)),
                    )
                }
                _ => return Ok(()),
            };
            let interval = std::time::Duration::try_from_secs_f64(interval)
                .ok()
                .filter(|value| !value.is_zero())
                .ok_or(CombatError::Invalid)?;
            let duration = std::time::Duration::try_from_secs_f64(duration).map_err(|_| CombatError::Invalid)?;
            self.0.retain(|window| window.caster != holder);
            self.0.push(HealingWindow {
                caster: holder,
                formula,
                provenance,
                interval,
                next: now + interval,
                end: now + duration,
                field,
            });
            Ok(())
        }

        pub(super) fn tick(
            &mut self,
            world: &mut World,
            catalog: Option<&AvatarCatalog>,
            now: Instant,
            events: &mut Vec<Event>,
            artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
        ) {
            let Some(catalog) = catalog else { return };
            self.0.retain_mut(|window| {
                if !world.roster.team.contains(&window.caster) {
                    return false;
                }
                if now < window.next {
                    return true;
                }
                let (healer, recipients) = if let Some((origin, snapshot)) = &window.field {
                    let eligible = world.position().is_some_and(|current| {
                        let x = f64::from(current.x - origin.x);
                        let z = f64::from(current.z - origin.z);
                        x * x + z * z <= astralia_combat::character::jean::field_radius_m().powi(2)
                    });
                    (
                        snapshot.clone(),
                        [if eligible { world.roster.selected } else { 0 }, 0, 0, 0],
                    )
                } else {
                    let Ok(healer) = heal_state(world, catalog, window.caster) else {
                        return false;
                    };
                    (healer, world.roster.team)
                };
                while window.next <= now && window.next <= window.end {
                    let tick = window.next;
                    window.next += window.interval;
                    for avatar in recipients.into_iter().filter(|&id| id != 0) {
                        let _ = heal(
                            world,
                            catalog,
                            &healer,
                            avatar,
                            &window.formula,
                            window.provenance.clone(),
                            tick,
                            events,
                            artifact_effects,
                        );
                    }
                }
                window.next <= window.end
            });
        }
    }

    fn base_skill_level(
        world: &World,
        catalog: &AvatarCatalog,
        holder: u32,
        skill: u32,
    ) -> Result<u16, CombatError> {
        if !world.roster.maximum {
            return Ok(1);
        }
        catalog
            .get(holder)
            .and_then(|row| row.skill_max.as_slice().iter().find(|(id, _)| *id == skill))
            .and_then(|(_, level)| u16::try_from(*level).ok())
            .ok_or(CombatError::Invalid)
    }

    fn healing_talent_values()
    -> Result<&'static astralia_combat::versions::talent_values::TalentValues, CombatError> {
        crate::runtime::combat_authority::reference_talent_values().ok_or(CombatError::Invalid)
    }

    pub(super) fn party_burst_heal(
        world: &mut World,
        catalog: &AvatarCatalog,
        holder: u32,
        skill: u32,
        now: Instant,
        events: &mut Vec<Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) -> Result<(), CombatError> {
        use astralia_combat::{
            core::{Knowledge, ParityLevel},
            formula::Variable,
        };
        static RECIPES: std::sync::OnceLock<Option<Vec<PartyBurstHeal>>> = std::sync::OnceLock::new();
        let recipes = RECIPES
            .get_or_init(|| {
                let (bytes, _) = crate::runtime::combat_authority::read_combat_file("healing-bursts.json")?;
                serde_json::from_slice::<Vec<PartyBurstHeal>>(&bytes).ok()
            })
            .as_deref()
            .ok_or(CombatError::Invalid)?;
        let Some(recipe) = recipes.iter().find(|r| r.avatar == holder && r.skill == skill) else {
            return Ok(());
        };
        if world.avatar_is_defeated(holder) || !world.roster.team.contains(&holder) {
            return Ok(());
        }
        let level = base_skill_level(world, catalog, holder, skill)?;
        let constellation = world.roster.constellation_for(holder, world.chat.initial_avatar);
        let level = level + if constellation >= recipe.level_up { 3 } else { 0 };
        let values = healing_talent_values()?;
        let flat = values.value_for(&recipe.ability, &recipe.flat, recipe.group, level)?;
        let ratio = values.value_for(&recipe.ability, &recipe.ratio, recipe.group, level)?;
        let scaling = if recipe.attack {
            Formula::Stat(Stat::Atk)
        } else {
            Formula::Variable(Variable::MaxHp)
        };
        let formula = Formula::Add(vec![
            Formula::Constant(flat),
            Formula::Multiply(vec![Formula::Constant(ratio), scaling]),
        ]);
        let provenance = Provenance {
            source: recipe.ability.clone(),
            knowledge: Knowledge::Inferred,
            parity: ParityLevel::ImplementedUnverified,
        };
        let healer = heal_state(world, catalog, holder)?;
        for avatar in world.roster.team.into_iter().filter(|&id| id != 0) {
            heal(
                world,
                catalog,
                &healer,
                avatar,
                &formula,
                provenance.clone(),
                now,
                events,
                artifact_effects,
            )?;
        }
        Ok(())
    }

    pub(super) fn burst_heal(
        world: &mut World,
        catalog: &AvatarCatalog,
        holder: u32,
        now: Instant,
        events: &mut Vec<Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) -> Result<(), CombatError> {
        use astralia_combat::{
            artifact::traveling_doctor as doctor,
            core::{Knowledge, ParityLevel},
        };
        if crate::runtime::combat_authority::equipped_set_count(&world.roster, holder, doctor::set_id()) < 4
            || !world.avatar_can_receive_normal_healing(holder)
        {
            return Ok(());
        }
        let tables = crate::runtime::combat_authority::reference_combat_tables()?;
        let params = doctor::resolve_4pc(&tables.equipment_parameters)?;
        let healer = heal_state(world, catalog, holder)?;
        heal(
            world,
            catalog,
            &healer,
            holder,
            &doctor::heal_base_formula(&params),
            Provenance {
                source: doctor::passive_4pc_open_config().into(),
                knowledge: Knowledge::Inferred,
                parity: ParityLevel::ImplementedUnverified,
            },
            now,
            events,
            artifact_effects,
        )?;
        Ok(())
    }

    #[derive(Debug)]
    pub(super) struct Tugarin {
        entity: u32,
        expires: Instant,
        bite: Option<u32>,
    }

    impl Tugarin {
        pub(super) fn summoned(entity: u32, now: Instant) -> Self {
            Self {
                entity,
                expires: now + std::time::Duration::from_secs_f64(alyosha::tugarin_gadget_lifetime_cap_secs()),
                bite: None,
            }
        }

        pub(super) fn is_entity(&self, entity: u32) -> bool {
            self.entity == entity
        }

        pub(super) fn observe(
            &mut self,
            entity: u32,
            modifier: u32,
            config: i32,
            action: i32,
            parent: Option<u32>,
            now: Instant,
        ) -> bool {
            const ATTACK_LOGIC: i32 = 4;
            if !self.is_entity(entity)
                || now >= self.expires
                || modifier == 0
                || parent.is_some_and(|hash| {
                    hash != astralia_protocol::resource::ability_hash(alyosha::ability_burst_material())
                })
            {
                return false;
            }
            match action {
                0 if config == ATTACK_LOGIC => {
                    self.bite = Some(modifier);
                    false
                }
                1 if self.bite == Some(modifier) => {
                    self.bite = None;
                    true
                }
                _ => false,
            }
        }
    }

    pub(super) fn heal_tugarin_bite(
        world: &mut World,
        catalog: &AvatarCatalog,
        initial: u32,
        events: &mut Vec<Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) {
        let Some(entity) = catalog.entity_id(alyosha::avatar_id(), initial) else {
            return;
        };
        for ability in [alyosha::ability_permanent_1(), alyosha::ability_talent_heal()] {
            let _ = alyosha_pulse(
                world,
                catalog,
                initial,
                entity,
                astralia_protocol::resource::ability_hash(ability),
                events,
                artifact_effects,
            );
        }
    }

    fn alyosha_pulse(
        world: &mut World,
        catalog: &AvatarCatalog,
        initial: u32,
        entity: u32,
        parent: u32,
        events: &mut Vec<Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) -> Result<(), CombatError> {
        let owner = alyosha::avatar_id();
        let passive = parent == astralia_protocol::resource::ability_hash(alyosha::ability_permanent_1());
        if (!passive && parent != astralia_protocol::resource::ability_hash(alyosha::ability_talent_heal()))
            || !world.roster.team.contains(&owner)
            || catalog.entity_id(owner, initial) != Some(entity)
        {
            return Ok(());
        }
        let (recipient, ratio) = if passive {
            if !world.roster.maximum
                || !catalog.get(owner).is_some_and(|row| {
                    row.inherent
                        .as_slice()
                        .iter()
                        .any(|id| *id / 100 == alyosha::group_ascension_1())
                })
            {
                return Ok(());
            }
            let values =
                crate::runtime::combat_authority::reference_talent_values().ok_or(CombatError::Invalid)?;
            (Some(world.roster.selected), alyosha::ps1_heal_ratio(values)?)
        } else {
            if !alyosha::c4_heal_ready(world.roster.constellation_for(owner, initial))? {
                return Ok(());
            }
            let table = crate::runtime::combat_authority::reference_constellation().ok_or(CombatError::Invalid)?;
            let recipient = world
                .roster
                .team
                .into_iter()
                .filter(|&avatar| avatar != 0 && !world.avatar_is_defeated(avatar))
                .filter_map(|avatar| {
                    let state = heal_state(world, catalog, avatar).ok()?;
                    Some((avatar, state.current_hp.get() / state.max_hp.get()))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(avatar, _)| avatar);
            (recipient, CombatFloat::new(alyosha::c4_heal_ratio(table)?)?)
        };
        let Some(recipient) = recipient.filter(|&id| id != 0) else {
            return Ok(());
        };
        let report = assemble_authority_report(world, Some(catalog), owner, None)?;
        let healer = state_from_report(world, owner, &report)?;
        let amount = Formula::Constant(CombatFloat::new(report.final_atk * ratio.get())?);
        heal(
            world,
            catalog,
            &healer,
            recipient,
            &amount,
            alyosha::provenance(),
            Instant::now(),
            events,
            artifact_effects,
        )?;
        Ok(())
    }

    pub(super) fn native_health(
        world: &mut World,
        catalog: &AvatarCatalog,
        effect: &astralia_core::domain::AvatarHealthEffect,
        now: Instant,
        events: &mut Vec<Event>,
        artifacts: &mut crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) -> Result<(), CombatError> {
        use astralia_combat::core::{Knowledge, ParityLevel};
        let avatar = effect.recipient;
        if [effect.caster, avatar]
            .into_iter()
            .any(|id| id == 0 || !world.roster.team.contains(&id) || world.avatar_is_defeated(id))
        {
            return Ok(());
        }
        let report = assemble_authority_report(world, Some(catalog), effect.caster, None)?;
        let maximum = if avatar == effect.caster {
            report.final_hp
        } else {
            assemble_authority_report(world, Some(catalog), avatar, None)?.final_hp
        } as f32;
        let previous = world.avatar_hp.get(&avatar).copied().unwrap_or(maximum).min(maximum);
        let amount = effect.flat
            + effect.attack * report.final_atk as f32
            + effect.caster_max * report.final_hp as f32
            + effect.target_max * maximum
            + effect.target_current * previous;
        if !amount.is_finite() || amount <= 0. || previous <= 0. || !(0.0..=1.0).contains(&effect.floor) {
            return Ok(());
        }
        if effect.heal {
            let healer = state_from_report(world, effect.caster, &report)?;
            heal_with_policy(
                world,
                catalog,
                &healer,
                avatar,
                &Formula::Constant(CombatFloat::new(f64::from(amount))?),
                Provenance {
                    source: effect.ability.to_string(),
                    knowledge: Knowledge::Inferred,
                    parity: ParityLevel::ImplementedUnverified,
                },
                now,
                events,
                artifacts,
                effect.allow_self_heal && avatar == effect.caster,
            )?;
        } else {
            let floor = (maximum * effect.floor).max(if effect.lethal { 0. } else { 1. });
            let current = (previous - amount).max(floor);
            if current < previous {
                world.avatar_hp.insert(avatar, current);
                events.push(Event::AvatarHpChanged {
                    avatar_id: avatar,
                    current,
                    maximum,
                });
            }
        }
        Ok(())
    }

    pub(super) fn heal_state(
        world: &World,
        catalog: &AvatarCatalog,
        avatar: u32,
    ) -> Result<EntityCombatState, CombatError> {
        let report = assemble_authority_report(world, Some(catalog), avatar, None)?;
        state_from_report(world, avatar, &report)
    }

    pub(super) fn state_from_report(
        world: &World,
        avatar: u32,
        report: &crate::runtime::combat_authority::AuthorityReport,
    ) -> Result<EntityCombatState, CombatError> {
        let max_hp = CombatFloat::new(report.final_hp)?;
        let hp = world
            .avatar_hp
            .get(&avatar)
            .map_or(report.final_hp, |hp| f64::from(*hp).min(report.final_hp));
        Ok(EntityCombatState {
            id: EntityId(u64::from(avatar)),
            level: report.attacker_level,
            current_hp: CombatFloat::new(hp)?,
            max_hp,
            energy: CombatFloat::ZERO,
            max_energy: CombatFloat::ZERO,
            stats: vec![
                StatValue {
                    stat: Stat::Atk,
                    value: CombatFloat::new(report.final_atk)?,
                },
                StatValue {
                    stat: Stat::HealingBonus,
                    value: CombatFloat::new(report.healing_bonus)?,
                },
                StatValue {
                    stat: Stat::IncomingHealingBonus,
                    value: CombatFloat::new(report.incoming_healing_bonus + world.incoming_healing_delta(avatar))?,
                },
            ],
            resources: Vec::new(),
            on_field: world.roster.selected == avatar,
            constellation: world.roster.constellation_for(avatar, avatar),
            refinement: 1,
        })
    }

    pub(super) fn heal(
        world: &mut World,
        catalog: &AvatarCatalog,
        healer: &EntityCombatState,
        avatar: u32,
        formula: &Formula,
        provenance: Provenance,
        now: Instant,
        events: &mut Vec<Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) -> Result<healing::HealApplied, CombatError> {
        heal_with_policy(
            world,
            catalog,
            healer,
            avatar,
            formula,
            provenance,
            now,
            events,
            artifact_effects,
            false,
        )
    }

    fn heal_with_policy(
        world: &mut World,
        catalog: &AvatarCatalog,
        healer: &EntityCombatState,
        avatar: u32,
        formula: &Formula,
        provenance: Provenance,
        now: Instant,
        events: &mut Vec<Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
        allow_self_heal: bool,
    ) -> Result<healing::HealApplied, CombatError> {
        if world.avatar_is_defeated(avatar)
            || (!allow_self_heal && !world.avatar_can_receive_normal_healing(avatar))
        {
            return Ok(healing::HealApplied::default());
        }
        let mut target = heal_state(world, catalog, avatar)?;

        let maiden_bonus = artifact_effects.incoming_healing_bonus(&world.roster, avatar, now);
        if maiden_bonus != 0.0 {
            match target.stats.iter_mut().find(|s| s.stat == Stat::IncomingHealingBonus) {
                Some(row) => {
                    row.value = CombatFloat::new(row.value.get() + maiden_bonus)?;
                }
                None => target.stats.push(StatValue {
                    stat: Stat::IncomingHealingBonus,
                    value: CombatFloat::new(maiden_bonus)?,
                }),
            }
        }
        let previous = target.current_hp.get() as f32;
        let request = healing::StatHealingRequest {
            source: healer.id,
            target: target.id,
            base: formula.clone(),
            independent_multiplier: CombatFloat::ONE,
            provenance,
            numeric: NumericPolicy {
                precision: Precision::F32,
                rounding: Rounding::None,
            },
        };
        let context = healing::from_stats(&request, healer, &target)?;
        let bond = world.avatar_bonds.entry(avatar).or_default();
        let applied = healing::apply(&context, &mut target, bond)?;
        if applied.bond_cleared.get() > 0. {
            events.push(Event::AvatarBondChanged {
                avatar_id: avatar,
                current: bond.amount()? as f32,
            });
        }
        let current = target.current_hp.get() as f32;
        if current > previous {
            world.avatar_hp.insert(avatar, current);
            events.push(Event::AvatarHpChanged {
                avatar_id: avatar,
                current,
                maximum: target.max_hp.get() as f32,
            });
        }
        if applied.overheal.get() > 0. {
            on_overheal(world, catalog, healer.id, avatar, now);
        }
        Ok(applied)
    }

    fn furina_permanent_skill_enabled(world: &World, catalog: &AvatarCatalog) -> bool {
        world.roster.maximum
            && world.roster.team.contains(&furina::avatar_id())
            && catalog.get(furina::avatar_id()).is_some_and(|row| {
                row.inherent
                    .as_slice()
                    .iter()
                    .any(|id| *id / 100 == furina::group_ascension_1())
            })
    }

    fn on_overheal(world: &mut World, catalog: &AvatarCatalog, source: EntityId, target: u32, now: Instant) {
        if source.0 != u64::from(furina::avatar_id())
            && world.roster.selected == target
            && furina_permanent_skill_enabled(world, catalog)
        {
            world.furina_endless_waltz.on_non_furina_overheal(now);
        }
    }

    pub(super) fn tick(
        world: &mut World,
        catalog: Option<&AvatarCatalog>,
        now: Instant,
        events: &mut Vec<Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) {
        let Some(catalog) = catalog.filter(|catalog| furina_permanent_skill_enabled(world, catalog)) else {
            world.furina_endless_waltz = Default::default();
            return;
        };
        while world.furina_endless_waltz.take_tick(now).is_some() {
            let Ok(healer) = heal_state(world, catalog, furina::avatar_id()) else {
                continue;
            };
            let formula = furina::endless_waltz_heal_formula();
            for avatar in world.roster.team.into_iter().filter(|avatar| *avatar != 0) {
                let _ = heal(
                    world,
                    catalog,
                    &healer,
                    avatar,
                    &formula,
                    furina::furina_provenance(),
                    now,
                    events,
                    artifact_effects,
                );
            }
        }
    }
}

mod live_weapon_effects {
    use crate::settings::current as runtime_rules;
    use astralia_combat::{
        core::CombatError,
        time::CombatTime,
        weapon::{
            bloodsoaked_ruins as ruins, brisingamen, fractured_halo as halo, polar_star,
            thrilling_tales::{self, PassiveParams, SwitchOutcome, ThrillingTalesState},
        },
    };
    use astralia_core::domain::RosterPolicy;
    use std::{collections::BTreeMap, time::Instant};

    use astralia_protocol::resource::catalogs::weapon_growth::{NativeWeaponPassive, native_weapon_passives};

    fn equipped_passive(
        roster: &RosterPolicy,
        holder: u32,
        matches: impl Fn(&str) -> bool,
    ) -> Option<(u32, &'static NativeWeaponPassive)> {
        let key = roster.equipped_weapon_item(holder, 0);
        let serial = astralia_core::domain::WeaponInstance::serial_from_equipment_key(key)?;
        let weapon = roster.weapons.iter().find(|w| w.serial == serial)?;
        let rank = u32::from(weapon.refinement.checked_sub(1)?);
        let mut rows = native_weapon_passives()
            .iter()
            .filter(|p| p.weapon == weapon.id && p.refinement == rank && matches(p.name));
        let row = rows.next()?;
        if rows.next().is_some() {
            return None;
        }
        Some((serial, row))
    }

    fn parameter(row: &NativeWeaponPassive, key: &str) -> Result<astralia_combat::core::CombatFloat, CombatError> {
        let value = row
            .parameters
            .iter()
            .find_map(|&(name, v)| (name == key).then_some(v))
            .ok_or(CombatError::Invalid)?;
        astralia_combat::core::CombatFloat::new(f64::from(value))
    }

    #[derive(Debug)]
    struct AmberHealing {
        holder: u32,
        next: Instant,
        end: Instant,
        interval: std::time::Duration,
        ratio: astralia_combat::core::CombatFloat,
    }

    #[derive(Debug)]
    struct TalesBinding {
        serial: u32,
        refinement: u8,
        params: PassiveParams,
        state: ThrillingTalesState,
        recipient: Option<u32>,
    }

    #[derive(Debug)]
    pub(super) struct LiveWeaponEffects {
        started: Instant,
        tales: BTreeMap<u32, TalesBinding>,
        finale_ready: BTreeMap<u32, Instant>,
        black_sword_ready: BTreeMap<u32, Instant>,
        brisingamen: BTreeMap<u32, ((u32, u8), brisingamen::BrisingamenState)>,
        published_max_hp: BTreeMap<u32, f32>,
        ruins: BTreeMap<u32, ((u32, u8), ruins::TummaLyhtyState)>,
        halo: BTreeMap<u32, ((u32, u8), halo::PerdixState)>,
        polar_star: BTreeMap<u32, (u32, polar_star::PolarStarState)>,
        amber_healing: Option<AmberHealing>,
    }

    impl Default for LiveWeaponEffects {
        fn default() -> Self {
            Self {
                started: Instant::now(),
                tales: BTreeMap::new(),
                finale_ready: BTreeMap::new(),
                black_sword_ready: BTreeMap::new(),
                brisingamen: BTreeMap::new(),
                published_max_hp: BTreeMap::new(),
                ruins: BTreeMap::new(),
                halo: BTreeMap::new(),
                polar_star: BTreeMap::new(),
                amber_healing: None,
            }
        }
    }

    impl LiveWeaponEffects {
        pub(super) fn reset_lunar(&mut self) {
            self.brisingamen.clear();
            self.ruins.clear();
            self.halo.clear();
            self.polar_star.clear();
            self.amber_healing = None;
        }

        pub(super) fn arm_amber_heal(
            &mut self,
            roster: &RosterPolicy,
            holder: u32,
            now: Instant,
        ) -> Result<(), CombatError> {
            let Some((_, row)) = equipped_passive(roster, holder, |name| {
                name == "Weapon_Catalyst_TeamHealAfterElementalBurst"
            }) else {
                return Ok(());
            };
            let duration = parameter(row, "Time")?;
            let interval = parameter(row, "Interval")?;
            let ratio = parameter(row, "HealRatio")?;
            if interval.get() <= 0. || duration.get() < interval.get() || ratio.get() <= 0. {
                return Err(CombatError::Invalid);
            }
            let interval = std::time::Duration::from_secs_f64(interval.get());
            self.amber_healing = Some(AmberHealing {
                holder,
                next: now + interval,
                end: now + std::time::Duration::from_secs_f64(duration.get()),
                interval,
                ratio,
            });
            Ok(())
        }

        pub(super) fn tick_amber_heal(
            &mut self,
            world: &mut crate::world::World,
            catalog: Option<&astralia_protocol::resource::avatars::AvatarCatalog>,
            now: Instant,
            events: &mut Vec<astralia_core::domain::Event>,
            artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
        ) -> Result<(), CombatError> {
            use astralia_combat::{
                core::{Knowledge, ParityLevel, Provenance},
                formula::{Formula, Variable},
            };
            let (Some(window), Some(catalog)) = (&mut self.amber_healing, catalog) else {
                return Ok(());
            };
            if !world.roster.team.contains(&window.holder) {
                self.amber_healing = None;
                return Ok(());
            }
            if now < window.next {
                return Ok(());
            }
            let healer = crate::runtime::live_healing::heal_state(world, catalog, window.holder)?;
            let formula = Formula::Multiply(vec![
                Formula::Constant(window.ratio),
                Formula::Variable(Variable::TargetMaxHp),
            ]);
            let provenance = Provenance {
                source: "Weapon_Catalyst_TeamHealAfterElementalBurst".into(),
                knowledge: Knowledge::Inferred,
                parity: ParityLevel::ImplementedUnverified,
            };
            while window.next <= now && window.next <= window.end {
                let tick = window.next;
                window.next += window.interval;
                for avatar in world.roster.team.into_iter().filter(|&id| id != 0) {
                    crate::runtime::live_healing::heal(
                        world,
                        catalog,
                        &healer,
                        avatar,
                        &formula,
                        provenance.clone(),
                        tick,
                        events,
                        artifact_effects,
                    )?;
                }
            }
            if window.next > window.end {
                self.amber_healing = None;
            }
            Ok(())
        }

        pub(super) fn time(&self, now: Instant) -> CombatTime {
            CombatTime(
                now.saturating_duration_since(self.started)
                    .as_micros()
                    .min(u64::MAX as u128) as u64,
            )
        }

        pub(super) fn synchronize(&mut self, roster: &RosterPolicy) {
            self.finale_ready
                .retain(|&serial, _| roster.weapons.iter().any(|weapon| weapon.serial == serial));
            self.black_sword_ready
                .retain(|&serial, _| roster.weapons.iter().any(|weapon| weapon.serial == serial));
            self.tales.retain(|&holder, binding| {
                roster.team.contains(&holder)
                    && equipped_tales(roster, holder) == Some((binding.serial, binding.refinement))
            });
            self.brisingamen.retain(|&holder, (identity, _)| {
                roster.team.contains(&holder)
                    && equipped_weapon(roster, holder, brisingamen::weapon_id()) == Some(*identity)
            });
            self.ruins.retain(|&holder, (identity, _)| {
                roster.team.contains(&holder)
                    && equipped_weapon(roster, holder, ruins::weapon_id()) == Some(*identity)
            });
            self.halo.retain(|&holder, (identity, _)| {
                roster.team.contains(&holder)
                    && equipped_weapon(roster, holder, halo::weapon_id()) == Some(*identity)
            });
            self.polar_star.retain(|&holder, &mut (serial, _)| {
                roster.team.contains(&holder)
                    && equipped_weapon(roster, holder, polar_star::weapon_id())
                        .is_some_and(|(equipped, _)| equipped == serial)
            });
        }

        pub(super) fn finale_skill(
            &mut self,
            world: &mut crate::world::World,
            holder: u32,
            catalog: Option<&astralia_protocol::resource::avatars::AvatarCatalog>,
            now: Instant,
        ) -> Result<Option<astralia_core::domain::Event>, CombatError> {
            let Some((serial, _)) = equipped_weapon(&world.roster, holder, runtime_rules().finale_weapon) else {
                return Ok(None);
            };
            if self.finale_ready.get(&serial).is_some_and(|ready| now < *ready) {
                return Ok(None);
            }
            let maximum =
                crate::runtime::combat_authority::assemble_authority_report(world, catalog, holder, None)?
                    .final_hp;

            let event = world.add_avatar_bond(
                holder,
                runtime_rules().finale_weapon,
                maximum * 0.25,
                maximum,
                self.time(now),
            )?;
            self.finale_ready
                .insert(serial, now + std::time::Duration::from_secs(10));
            Ok(event)
        }

        pub(super) fn black_sword_crit_heal(
            &mut self,
            world: &mut crate::world::World,
            catalog: &astralia_protocol::resource::avatars::AvatarCatalog,
            holder: u32,
            now: Instant,
            events: &mut Vec<astralia_core::domain::Event>,
            artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
        ) -> Result<(), CombatError> {
            use astralia_combat::{
                core::{Knowledge, ParityLevel, Provenance, Stat},
                formula::Formula,
            };
            let Some((serial, row)) =
                equipped_passive(&world.roster, holder, |name| name == "Weapon_Sword_Bloodstained")
            else {
                return Ok(());
            };
            if self.black_sword_ready.get(&serial).is_some_and(|&ready| now < ready)
                || world.avatar_is_defeated(holder)
            {
                return Ok(());
            }
            let ratio = parameter(row, "HealRate")?;
            let cooldown = parameter(row, "CDTime")?;
            let chance = parameter(row, "Chance")?;
            if ratio.get() <= 0. || cooldown.get() <= 0. || chance.get() != 1. {
                return Err(CombatError::Invalid);
            }
            let healer = crate::runtime::live_healing::heal_state(world, catalog, holder)?;
            let formula = Formula::Multiply(vec![Formula::Constant(ratio), Formula::Stat(Stat::Atk)]);
            crate::runtime::live_healing::heal(
                world,
                catalog,
                &healer,
                holder,
                &formula,
                Provenance {
                    source: row.name.into(),
                    knowledge: Knowledge::Inferred,
                    parity: ParityLevel::ImplementedUnverified,
                },
                now,
                events,
                artifact_effects,
            )?;
            self.black_sword_ready
                .insert(serial, now + std::time::Duration::from_secs_f64(cooldown.get()));
            Ok(())
        }

        pub(super) fn elemental_cast(
            &mut self,
            roster: &RosterPolicy,
            avatar: u32,
            burst: bool,
            now: Instant,
        ) -> Result<(), CombatError> {
            self.synchronize(roster);
            let at = self.time(now);
            let tables = &crate::runtime::combat_authority::reference_combat_tables()?.equipment_parameters;
            if let Some(identity) = equipped_weapon(roster, avatar, halo::weapon_id()) {
                let params = halo::resolve_passive(tables, identity.1)?;
                self.halo
                    .entry(avatar)
                    .or_insert_with(|| (identity, halo::PerdixState::new()))
                    .1
                    .on_elemental_skill_or_burst_use(&params, at)?;
            }
            if burst && let Some(identity) = equipped_weapon(roster, avatar, ruins::weapon_id()) {
                let params = ruins::resolve_passive(tables, identity.1)?;
                self.ruins
                    .entry(avatar)
                    .or_insert_with(|| (identity, ruins::TummaLyhtyState::new()))
                    .1
                    .on_elemental_burst_use(&params, at)?;
            }
            Ok(())
        }

        pub(super) fn team_shield_created(
            &mut self,
            roster: &RosterPolicy,
            avatar: u32,
            now: Instant,
        ) -> Result<(), CombatError> {
            self.synchronize(roster);
            let at = self.time(now);
            if let Some((identity, state)) = self.halo.get_mut(&avatar) {
                let tables = &crate::runtime::combat_authority::reference_combat_tables()?.equipment_parameters;
                state.on_shield_created(&halo::resolve_passive(tables, identity.1)?, at, "TeamShield")?;
            }
            Ok(())
        }

        pub(super) fn lunar_stats(
            &self,
            roster: &RosterPolicy,
            avatar: u32,
            now: Instant,
        ) -> Result<(f64, f64), CombatError> {
            let Some((identity, state)) = self.brisingamen.get(&avatar).filter(|(identity, _)| {
                equipped_weapon(roster, avatar, brisingamen::weapon_id()) == Some(*identity)
            }) else {
                return Ok((0., 0.));
            };
            let params = brisingamen::resolve_passive(
                &crate::runtime::combat_authority::reference_combat_tables()?.equipment_parameters,
                identity.1,
            )?;
            let at = self.time(now);
            let hp_ratio = state.extra_hp_ratio_at(&params, at)?.get();
            let crit_damage = state.lunar_crit_dmg_bonus_at(&params, at)?.get();
            Ok((hp_ratio, crit_damage))
        }

        pub(super) fn server_hp_ratio(
            &self,
            roster: &RosterPolicy,
            avatar: u32,
            now: Instant,
        ) -> Result<f64, CombatError> {
            let Some((_, rank)) = equipped_weapon(roster, avatar, brisingamen::weapon_id()) else {
                return Ok(0.);
            };
            let native = astralia_protocol::resource::catalogs::weapon_growth::native_weapon_passives();
            if native.iter().any(|p| {
                p.weapon == brisingamen::weapon_id()
                    && p.affix == brisingamen::affix_id()
                    && p.refinement == u32::from(rank.saturating_sub(1))
                    && p.parameters.iter().any(|&(key, _)| key == "Extra_HpRatio")
            }) {
                return Ok(0.);
            }
            self.lunar_stats(roster, avatar, now).map(|(ratio, _)| ratio)
        }

        pub(super) fn sync_max_hp(
            &mut self,
            roster: &RosterPolicy,
            now: Instant,
            events: &mut Vec<astralia_core::domain::Event>,
        ) -> Result<(), CombatError> {
            let mut active = BTreeMap::new();
            for &avatar in self.brisingamen.keys() {
                if roster.team.contains(&avatar) {
                    let ratio = self.server_hp_ratio(roster, avatar, now)? as f32;
                    if ratio > 0. {
                        active.insert(avatar, ratio);
                        if self.published_max_hp.get(&avatar) != Some(&ratio) {
                            events.push(astralia_core::domain::Event::AvatarMaxHpBonusChanged {
                                avatar_id: avatar,
                                base_hp_ratio: ratio,
                            });
                        }
                    }
                }
            }
            for &avatar in self.published_max_hp.keys() {
                if !active.contains_key(&avatar) {
                    events.push(astralia_core::domain::Event::AvatarMaxHpBonusChanged {
                        avatar_id: avatar,
                        base_hp_ratio: 0.,
                    });
                }
            }
            self.published_max_hp = active;
            Ok(())
        }

        pub(super) fn switched(
            &mut self,
            roster: &RosterPolicy,
            previous: u32,
            next: u32,
            now: Instant,
        ) -> Result<(), CombatError> {
            self.synchronize(roster);
            if previous == next || !roster.team.contains(&previous) || !roster.team.contains(&next) {
                return Ok(());
            }
            let Some((serial, refinement)) = equipped_tales(roster, previous) else {
                return Ok(());
            };
            let at = self.time(now);
            let active_on_next = self.atk_ratio(roster, next, now) > 0.0;
            let binding = match self.tales.entry(previous) {
                std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::btree_map::Entry::Vacant(entry) => entry.insert(TalesBinding {
                    serial,
                    refinement,
                    params: thrilling_tales::resolve_passive(
                        &crate::runtime::combat_authority::reference_combat_tables()?.equipment_parameters,
                        refinement,
                    )?,
                    state: ThrillingTalesState::new(),
                    recipient: None,
                }),
            };
            if let SwitchOutcome::Granted { .. } = binding.state.on_character_switch(&binding.params, at)? {
                binding.recipient = (!active_on_next).then_some(next);
            }
            Ok(())
        }

        pub(super) fn atk_ratio(&self, roster: &RosterPolicy, avatar: u32, now: Instant) -> f64 {
            let at = self.time(now);
            let switch_bonus = self
                .tales
                .iter()
                .find_map(|(&holder, binding)| {
                    (binding.recipient == Some(avatar)
                        && roster.team.contains(&holder)
                        && roster.team.contains(&avatar)
                        && equipped_tales(roster, holder) == Some((binding.serial, binding.refinement)))
                    .then(|| binding.state.atk_percent_at(&binding.params, at).ok())
                    .flatten()
                    .map(|ratio| ratio.get())
                    .filter(|&ratio| ratio > 0.0)
                })
                .unwrap_or_default();
            let halo_bonus = self
                .halo
                .get(&avatar)
                .filter(|(identity, _)| equipped_weapon(roster, avatar, halo::weapon_id()) == Some(*identity))
                .and_then(|(identity, state)| {
                    let table = crate::runtime::combat_authority::reference_combat_tables().ok()?;
                    let params = halo::resolve_passive(&table.equipment_parameters, identity.1).ok()?;
                    state.atk_percent_at(&params, at).ok()
                })
                .map_or(0., |value| value.get());
            let polar_star_bonus = self
                .polar_star
                .get(&avatar)
                .filter(|(serial, _)| {
                    equipped_weapon(roster, avatar, polar_star::weapon_id())
                        .is_some_and(|(equipped, _)| equipped == *serial)
                })
                .and_then(|(_, state)| {
                    let (_, refinement) = equipped_weapon(roster, avatar, polar_star::weapon_id())?;
                    let table = crate::runtime::combat_authority::reference_combat_tables().ok()?;
                    let params = polar_star::resolve_passive(&table.equipment_parameters, refinement).ok()?;
                    state.atk_percent_at(&params, at).ok()
                })
                .map_or(0., |value| value.get());
            switch_bonus + halo_bonus + polar_star_bonus
        }
    }

    pub(super) fn heal_after_monster_kill(
        world: &mut crate::world::World,
        catalog: &astralia_protocol::resource::avatars::AvatarCatalog,
        holder: u32,
        events: &mut Vec<astralia_core::domain::Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) -> Result<(), CombatError> {
        heal_equipped_max_hp(world, catalog, holder, "monster_kill", events, artifact_effects)
    }

    pub(super) fn heal_after_particle(
        world: &mut crate::world::World,
        catalog: &astralia_protocol::resource::avatars::AvatarCatalog,
        events: &mut Vec<astralia_core::domain::Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) -> Result<(), CombatError> {
        for holder in world.roster.team.into_iter().filter(|&id| id != 0) {
            heal_equipped_max_hp(world, catalog, holder, "elemental_particle", events, artifact_effects)?;
        }
        Ok(())
    }

    fn heal_equipped_max_hp(
        world: &mut crate::world::World,
        catalog: &astralia_protocol::resource::avatars::AvatarCatalog,
        holder: u32,
        trigger: &str,
        events: &mut Vec<astralia_core::domain::Event>,
        artifact_effects: &crate::runtime::live_artifact_effects::LiveArtifactEffects,
    ) -> Result<(), CombatError> {
        use astralia_combat::{
            core::{Knowledge, ParityLevel, Provenance},
            formula::{Formula, Variable},
        };
        static HEALS: std::sync::OnceLock<BTreeMap<String, BTreeMap<String, String>>> = std::sync::OnceLock::new();
        let effects = HEALS.get_or_init(|| {
            let mut map = BTreeMap::<String, BTreeMap<String, String>>::new();
            let rows = astralia_protocol::resource::catalogs::read_profile_resource_file("health-effects.json")
                .and_then(|data| serde_json::from_slice::<Vec<serde_json::Value>>(&data).ok());
            let Some(rows) = rows else {
                return map;
            };
            for row in rows {
                if let (Some(event), Some(name), Some(key)) = (
                    row["world_trigger"].as_str(),
                    row["ability"].as_str(),
                    row["action"]["amountByTargetMaxHPRatio"].as_str(),
                ) {
                    map.entry(event.into()).or_default().insert(name.into(), key.into());
                }
            }
            map
        });
        let Some(abilities) = effects.get(trigger) else {
            return Ok(());
        };
        let Some((_, row)) = equipped_passive(&world.roster, holder, |name| abilities.contains_key(name)) else {
            return Ok(());
        };
        let ability = row.name;
        let ratio = parameter(row, &abilities[ability])?;
        if ratio.get() <= 0. {
            return Err(CombatError::Invalid);
        }
        let healer = crate::runtime::live_healing::heal_state(world, catalog, holder)?;
        crate::runtime::live_healing::heal(
            world,
            catalog,
            &healer,
            holder,
            &Formula::Multiply(vec![Formula::Constant(ratio), Formula::Variable(Variable::TargetMaxHp)]),
            Provenance {
                source: ability.into(),
                knowledge: Knowledge::Inferred,
                parity: ParityLevel::ImplementedUnverified,
            },
            Instant::now(),
            events,
            artifact_effects,
        )?;
        Ok(())
    }

    fn equipped_tales(roster: &RosterPolicy, holder: u32) -> Option<(u32, u8)> {
        equipped_weapon(roster, holder, thrilling_tales::weapon_id())
    }

    fn equipped_weapon(roster: &RosterPolicy, holder: u32, weapon_id: u32) -> Option<(u32, u8)> {
        let equipped = roster
            .equipment
            .iter()
            .find(|item| item.avatar == holder && item.slot == 6)?;
        if equipped.item & 0x8000_0000 == 0 {
            return None;
        }
        let serial = equipped.item & 0x7fff_ffff;
        let weapon = roster.weapons.iter().find(|weapon| weapon.serial == serial)?;
        (weapon.id == weapon_id).then_some((serial, weapon.refinement))
    }
}

mod map_bridge {
    pub struct WarpRequest {
        pub id: u64,
        pub mode: u32,
        pub position: astralia_core::Vec3,
        pub destination: Option<u32>,
    }

    #[derive(Debug)]
    pub struct MapBridge {
        pub ack: u64,
        nonce: String,
        published: Option<(u32, u32, u32, bool, u64)>,
        last_poll: std::time::Instant,
    }
    impl Default for MapBridge {
        fn default() -> Self {
            Self {
                ack: 0,
                nonce: format!("{:032x}", rand::random::<u128>()),
                published: None,
                last_poll: std::time::Instant::now(),
            }
        }
    }

    impl MapBridge {
        fn project_root() -> std::path::PathBuf {
            #[cfg(windows)]
            if let Ok(exe) = std::env::current_exe()
                && let Some(bin) = exe.parent()
                && bin.ends_with("bin")
                && bin.join("mizuki.exe").is_file()
                && let Some(root) = bin.parent()
            {
                return root.to_path_buf();
            }
            let has_root = |p: &std::path::Path| {
                p.join("commands/astralia.paths").is_file() || p.join("unique/mizuki").is_dir() || p.join("mizuki").is_dir()
            };
            let cwd = std::env::current_dir().unwrap_or_default();
            if has_root(&cwd) {
                return cwd;
            }
            std::env::current_exe()
                .ok()
                .and_then(|executable| {
                    executable
                        .ancestors()
                        .find(|path| has_root(path))
                        .map(std::path::Path::to_path_buf)
                })
                .unwrap_or(cwd)
        }

        fn path(&self) -> std::path::PathBuf {
            let root = Self::project_root();
            let state = if root.join("commands/astralia.paths").is_file() || root.join("unique/mizuki").is_dir() {
                root.join("unique/mizuki")
            } else if root.join("mizuki").is_dir() {
                root.join("mizuki")
            } else {
                root.join("data/mizuki")
            };
            state.join("mouse teleport/private/warp")
        }

        fn helper(&self) -> std::path::PathBuf {
            let root = Self::project_root();
            #[cfg(windows)]
            {
                if let Some(helper) = std::env::current_exe()
                    .ok()
                    .map(|exe| exe.with_file_name("mizuki.exe"))
                    .filter(|p| p.is_file())
                {
                    return helper;
                }
                root.join("target/host-tools/mizuki.exe")
            }
            #[cfg(not(windows))]
            {
                let current = root.join("target/host-tools/mizuki-cli");
                if current.is_file() {
                    return current;
                }
                std::env::var_os("ASTRALIA_WARP_HELPER").map_or(current, std::path::PathBuf::from)
            }
        }
        fn run(
            &self,
            action: &str,
            uid: u32,
            scene: u32,
            token: u32,
            active: bool,
        ) -> Option<std::process::Output> {
            std::process::Command::new(self.helper())
                .arg(action)
                .arg(self.path())
                .args([
                    uid.to_string(),
                    scene.to_string(),
                    self.nonce.clone(),
                    token.to_string(),
                    u32::from(active).to_string(),
                    self.ack.to_string(),
                    self.ack.to_string(),
                ])
                .output()
                .ok()
        }
        pub fn poll(&mut self, uid: u32, scene: u32, token: u32, active: bool) -> Option<WarpRequest> {
            if self.last_poll.elapsed() < std::time::Duration::from_millis(100) {
                return None;
            }
            self.last_poll = std::time::Instant::now();
            if !self.path().is_dir() {
                return None;
            }
            let stamp = (uid, scene, token, active, self.ack);
            if self.published != Some(stamp) {
                if self
                    .run("publish", uid, scene, token, active)
                    .is_some_and(|o| o.status.success())
                {
                    self.published = Some(stamp);
                }
            }
            if !active
                || !["request.conf", "review-request.conf"]
                    .iter()
                    .any(|name| self.path().join(name).is_file())
            {
                return None;
            }
            let out = self.run("take", uid, scene, token, active)?;
            if !out.status.success() {
                return None;
            }
            let text = String::from_utf8(out.stdout).ok()?;
            let mut fields = text.split_whitespace();
            let id = fields.next()?.parse().ok()?;
            let mode = fields.next()?.parse().ok()?;
            let position = astralia_core::Vec3 {
                x: fields.next()?.parse().ok()?,
                y: fields.next()?.parse().ok()?,
                z: fields.next()?.parse().ok()?,
            };
            let destination = match fields.next() {
                Some(scene) if mode == 0 => Some(scene.parse::<u32>().ok().filter(|&id| id != 0)?),
                Some(_) => return None,
                None => None,
            };
            if fields.next().is_some() {
                return None;
            }
            Some(WarpRequest {
                id,
                mode,
                position,
                destination,
            })
        }
    }
}

pub mod elemental_rules {
    mod reactions {
        use super::ElementalProfile;
        use astralia_combat::{
            character::{anastasya::AnastasyaHit, flins},
            core::{DamageType, Element},
            elemental::{Application, Policy, Reactions, Source},
            profile::rules,
        };
        use astralia_core::domain::{
            CombatAttackClass as Class, CombatElement as E, CombatHitEvidence, CombatHitKind as Hit,
        };
        use astralia_protocol::resource::ability_hash;

        fn reactions() -> &'static Reactions {
            &rules().values.reactions
        }
        fn damage(kind: Class) -> DamageType {
            match kind {
                Class::Normal => DamageType::Normal,
                Class::Charged => DamageType::Charged,
                Class::Plunging => DamageType::Plunging,
                Class::Skill => DamageType::ElementalSkill,
                Class::Burst => DamageType::ElementalBurst,
                Class::Special => DamageType::Special,
            }
        }
        fn attack(kind: Hit) -> Option<(Source, DamageType, Option<DamageType>)> {
            Some(match kind {
                Hit::ConfiguredAttack { action, damage: d, .. } => {
                    (Source::Attack, damage(d), Some(damage(action)))
                }
                Hit::ConfiguredGadgetAttack { action, damage: d, .. } => {
                    (Source::Gadget, damage(d), action.map(damage))
                }
                Hit::Skill { .. } => (Source::Cast, DamageType::ElementalSkill, None),
                Hit::Burst { .. } => (Source::Cast, DamageType::ElementalBurst, None),
                Hit::LinkedMarkHit => (Source::Linked, DamageType::Reaction, None),
                _ => return None,
            })
        }

        fn lookup(
            avatar: u32,
            kind: Hit,
            element: Option<Element>,
            gadget: Option<u32>,
        ) -> Option<&'static Application> {
            let (source, damage, action) = attack(kind)?;
            reactions().application(avatar, source, damage, action, element, gadget)
        }
        fn application(avatar: u32, kind: Hit, element: Element, gadget: Option<u32>) -> Option<(f64, bool)> {
            let row = lookup(avatar, kind, Some(element), gadget)?;
            Some((row.units, row.standard))
        }

        pub(crate) fn anastasya_hit(avatar: u32, hit: &CombatHitEvidence) -> Option<AnastasyaHit> {
            if avatar != rules().values.anastasya_avatar_id
                || !matches!(hit.kind?,Hit::ConfiguredAttack{avatar:id,..}|Hit::ConfiguredGadgetAttack{avatar:id,..}|Hit::DirectReaction{avatar:id,..} if avatar==id)
            {
                return None;
            }
            let element = match hit.element? {
                E::Cryo => Element::Cryo,
                E::Physical => Element::Physical,
                _ => return None,
            };
            if let Some(resource) = hit.gadget_resource {
                let Hit::ConfiguredGadgetAttack { damage: d, .. } = hit.kind? else {
                    return None;
                };
                let &(kind, e, arm) = reactions().arrows.get(&resource)?;
                return (element == e && damage(d) == kind).then_some(arm);
            }
            let parent = hit.ability_parent?;
            let (_, casts) = reactions()
                .casts
                .iter()
                .find(|(ability, _)| ability_hash(ability) == parent)?;
            let &(e, arm) = casts.get(&hit.ability_local_code?)?;
            (element == e).then_some(arm)
        }
        pub(crate) fn ineffa_shield_created(avatar: u32, key: u32, prior: f32, value: f32) -> bool {
            let r = reactions();
            avatar == r.shield_avatar && key == ability_hash(&r.shield_key) && prior != 1. && value == 1.
        }
        pub(crate) fn flins_burst_cast(avatar: u32, skill: u32) -> bool {
            avatar == flins::avatar_id() && skill == flins::skill_burst()
        }
        pub static ELEMENTAL: ElementalProfile = ElementalProfile {
            attack: application,
            ward_poise: |avatar, hit| match hit {
                Hit::ConfiguredAttack {
                    action: Class::Skill,
                    damage: Class::Skill,
                    ..
                }
                | Hit::Skill { .. } => reactions().poise.get(&avatar).copied().unwrap_or_default(),
                _ => 0.,
            },
            field_construct: |gadget| {
                reactions()
                    .constructs
                    .get(&gadget)
                    .map(|&duration| super::FieldConstruct::Geo(astralia_combat::time::CombatDuration(duration)))
            },
            stele_resonance_host,
            stele_resonance_shape: || reactions().stele_shape,
            extra_application: |avatar, hit| {
                let r = reactions();
                if let Some(arm) = anastasya_hit(avatar, hit)
                    && hit.element == Some(E::Cryo)
                {
                    if arm == AnastasyaHit::ChargedMetatron {
                        return None;
                    }
                    return arm.durability().map(|gauge| (gauge / rules().values.gauge_unit, false));
                }
                if avatar == r.stele_avatar && stele_resonance_host(hit).is_some() {
                    return Some((1., true));
                }
                if avatar == r.geo_avatar
                    && hit.element == Some(E::Geo)
                    && hit.ability_local_code == Some(r.geo_local)
                    && matches!(
                        hit.kind,
                        Some(Hit::ConfiguredGadgetAttack {
                            damage: Class::Skill,
                            ..
                        })
                    )
                {
                    return Some((1., false));
                }
                (avatar == r.dendro_avatar
                    && hit.element == Some(E::Dendro)
                    && r.dendro_actions
                        .get(&hit.ability_local_code?)?
                        .contains(&hit.ability_action?)
                    && matches!(
                        hit.kind,
                        Some(Hit::ConfiguredAttack {
                            action: Class::Skill,
                            damage: Class::Skill,
                            ..
                        })
                    ))
                .then_some((1., false))
            },
            application_icd,
            cloud_modifier: |parent, config, action| {
                let (name, c, a) = &reactions().cloud;
                action == *a && config == *c && parent == Some(ability_hash(name))
            },
        };
        fn stele_resonance_host(hit: &CombatHitEvidence) -> Option<u32> {
            let r = reactions();
            let Hit::ConfiguredGadgetAttack {
                avatar,
                gadget,
                damage: Class::Skill,
                ..
            } = hit.kind?
            else {
                return None;
            };
            if avatar != r.stele_avatar
                || hit.element != Some(E::Geo)
                || hit.ability_entity != Some(gadget)
                || hit.gadget_resource.is_some_and(|resource| resource != r.stele_gadget)
            {
                return None;
            }
            let host = hit.ability_target_entity?;
            let route = (hit.ability_local_code?, hit.ability_action?);
            ((route == r.stele_self && host == gadget) || (route == r.stele_host && host != 0 && host != gadget))
                .then_some(host)
        }
        fn application_icd(
            avatar: u32,
            kind: Hit,
            hit: &astralia_core::domain::CombatHitEvidence,
            standard: bool,
        ) -> Result<astralia_combat::elemental::icd::IcdDefinition, astralia_combat::core::CombatError> {
            use astralia_combat::{
                damage::mechanics::provenance,
                elemental::icd::{IcdDefinition, IcdRule, IcdScope, standard_application_icd},
                time::CombatDuration,
            };
            let table = || {
                crate::runtime::combat_authority::reference_combat_tables().map(|table| &table.attack_attenuation)
            };
            let scope = IcdScope::PerTarget;
            if let Some(arm) = anastasya_hit(avatar, hit) {
                use astralia_combat::{
                    character::anastasya::{self, AnastasyaHit::*},
                    damage::rounding::Rounding,
                };
                let hash = astralia_protocol::resource::ability_hash;
                match arm {
                    CrownIce => {
                        return anastasya::crown_icd(
                            table()?,
                            hash(anastasya::attenuation_crown()),
                            scope,
                            Rounding::Floor,
                        );
                    }
                    Descender1Ice | Descender2Ice | Descender3Ice | Descender4Ice | Descender5Ice => {
                        return anastasya::descender_attack_icd(
                            table()?,
                            hash(anastasya::attenuation_descender_normal_attack()),
                            scope,
                            Rounding::Floor,
                        );
                    }
                    _ => {}
                }
            }
            let r = reactions();
            let row = lookup(avatar, kind, None, hit.gadget_resource);
            if let Some(row) = row
                && let Some(policy) = row.policy
            {
                let group = ability_hash(&row.group);
                let rule = match policy {
                    Policy::Attenuation => {
                        return table()?.policy(
                            &row.group,
                            astralia_combat::versions::attack_attenuation::AttenuationChannel::Application,
                            group,
                            scope,
                            astralia_combat::damage::rounding::Rounding::Floor,
                        );
                    }
                    Policy::Standard => return standard_application_icd(group, scope, provenance()),
                    Policy::Sequence => IcdRule::GaugeSequence {
                        interval: CombatDuration(r.sequence_micros),
                        multipliers: r.sequence.clone(),
                    },
                    Policy::Timed => IcdRule::TimeOnly {
                        interval: CombatDuration(r.timed_micros),
                    },
                };
                return Ok(IcdDefinition {
                    group,
                    scope,
                    rule,
                    provenance: provenance(),
                });
            }
            let tag = attack(kind)
                .and_then(|(_, d, _)| r.tags.get(&d))
                .ok_or(astralia_combat::core::CombatError::Invalid)?;
            let group = ability_hash(tag);
            if standard {
                standard_application_icd(group, scope, provenance())
            } else {
                Ok(IcdDefinition {
                    group,
                    scope,
                    rule: IcdRule::None,
                    provenance: provenance(),
                })
            }
        }
        fn absorbed(index: usize) -> Option<f64> {
            use astralia_combat::character::arlecchino as a;
            [a::directive_bol_per_absorb(), a::due_bol_per_absorb()]
                .get(index)
                .copied()
        }
        pub(crate) fn arlecchino_directive_level(key: u32, value: f32) -> Option<f64> {
            let r = reactions();
            if key != ability_hash(&r.debt_key) {
                return None;
            }
            absorbed(r.debt_routes.iter().position(|&(level, _, _)| level == value)?)
        }
        pub(crate) fn arlecchino_directive_absorption(
            parent: Option<u32>,
            config: i32,
            action: i32,
        ) -> Option<f64> {
            let r = reactions();
            if parent != Some(ability_hash(&r.debt_parent)) {
                return None;
            }
            absorbed(r.debt_routes.iter().position(|&(_, c, a)| config == c && action == a)?)
        }
    }

    pub use reactions::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum FieldConstruct {
        Geo(astralia_combat::time::CombatDuration),
    }

    use astralia_combat::core::Element;
    use astralia_core::domain::CombatHitKind;

    #[derive(Debug)]
    pub struct ElementalProfile {
        pub(crate) attack: fn(u32, CombatHitKind, Element, Option<u32>) -> Option<(f64, bool)>,
        pub(crate) extra_application: fn(u32, &astralia_core::domain::CombatHitEvidence) -> Option<(f64, bool)>,
        pub(crate) ward_poise: fn(u32, CombatHitKind) -> f64,
        pub(crate) application_icd:
            fn(
                u32,
                CombatHitKind,
                &astralia_core::domain::CombatHitEvidence,
                bool,
            )
                -> Result<astralia_combat::elemental::icd::IcdDefinition, astralia_combat::core::CombatError>,
        pub(crate) cloud_modifier: fn(Option<u32>, i32, i32) -> bool,
        pub(crate) field_construct: fn(u32) -> Option<FieldConstruct>,
        pub(crate) stele_resonance_host: fn(&astralia_core::domain::CombatHitEvidence) -> Option<u32>,
        pub(crate) stele_resonance_shape: fn() -> (f64, f64),
    }
}

const MAX_EVENTS: usize = 256;

fn artifact_equip_slot(world: &World, item: u32) -> Option<u32> {
    if item & 0xe000_0000 != 0x6000_0000 {
        return None;
    }
    let catalog = world
        .chat
        .artifacts
        .unwrap_or(astralia_protocol::resource::artifacts::default_catalog());
    let id = astralia_core::domain::ArtifactEdit::catalog_id(item);
    let owned = (world.roster.all_artifacts_max
        && catalog.definitions.iter().any(|row| row.0 == (item & 0x1fff_ffff)))
        || world
            .roster
            .artifact_edits
            .iter()
            .any(|edit| edit.item == item & 0x1fff_ffff)
        || world
            .roster
            .equipment
            .iter()
            .any(|entry| entry.item == item && entry.slot != 6);
    owned.then(|| catalog.slot(id)).flatten()
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis().try_into().unwrap_or(u64::MAX))
        .unwrap_or(0)
}
#[derive(Debug)]
struct PlayerContext {
    avatar_catalog: Option<Arc<astralia_protocol::resource::avatars::AvatarCatalog>>,
    point_resolver: Option<fn(u32, u32) -> Option<astralia_core::domain::TransferPoint>>,
    weapon_catalog: Option<Arc<astralia_protocol::resource::weapons::WeaponCatalog>>,
    monster_catalog: Option<Arc<astralia_protocol::resource::monsters::MonsterCatalog>>,
    wish_offers: Option<Arc<[crate::world::WishOffer]>>,
    generation: u64,
    session: Session,
    world: Option<World>,
    enter_token: u32,
    pending_checkpoint: Option<LiveCheckpoint>,
    damage_auras: live_damage::AuraObservations,
    live_elemental: Option<live_elemental::LiveElemental>,
    elemental_profile: Option<&'static elemental_rules::ElementalProfile>,
    weapon_effects: live_weapon_effects::LiveWeaponEffects,
    artifact_effects: live_artifact_effects::LiveArtifactEffects,
    periodic_heals: live_healing::PeriodicHeals,
    tugarin: Option<live_healing::Tugarin>,
    native_reaction_frames:
        std::collections::VecDeque<(u32, u32, astralia_combat::elemental::reactions::ReactionKind, u32)>,
}
#[derive(Debug)]
pub struct Worker {
    map_bridge: map_bridge::MapBridge,
    players: Vec<Option<PlayerContext>>,
    slots: usize,
    shard: astralia_core::Shard,
    gameplay: Option<Gameplay>,
    stygian_preparation_team_lock: bool,
    stygian_random_start: bool,
}
#[derive(Debug, Clone)]
pub struct Gameplay {
    damage_mode: astralia_core::domain::DamageMode,
    avatar_ids: Arc<[u32]>,
    transfers: Arc<[astralia_core::domain::TransferPoint]>,
    profile_scenes: Option<Arc<[u32]>>,
    monsters: Option<Arc<astralia_protocol::resource::monsters::MonsterCatalog>>,
    weapons: Option<Arc<astralia_protocol::resource::weapons::WeaponCatalog>>,
    resources: Arc<ResourcePack>,
}
impl Gameplay {
    pub fn with_damage_mode(mut self, mode: astralia_core::domain::DamageMode) -> Self {
        self.damage_mode = mode;
        self
    }
    pub fn with_weapons(
        mut self,
        catalog: Arc<astralia_protocol::resource::weapons::WeaponCatalog>,
    ) -> Result<Self, RuntimeError> {
        catalog.validate().map_err(|_| RuntimeError::InvalidSnapshot)?;
        self.weapons = Some(catalog);
        Ok(self)
    }
    fn avatar_entity(&self, id: u32) -> Option<u32> {
        let i = self.avatar_ids.binary_search(&id).ok()?;
        Some(if id == self.resources.avatar.id {
            1
        } else {
            i as u32 + 2
        })
    }
    pub fn with_avatar_ids(mut self, ids: Arc<[u32]>) -> Result<Self, RuntimeError> {
        if ids.is_empty() || ids.len() > 256 || ids.contains(&0) || ids.windows(2).any(|w| w[0] >= w[1]) {
            return Err(RuntimeError::InvalidSnapshot);
        }
        self.avatar_ids = ids;
        Ok(self)
    }
    pub fn with_transfers(
        mut self,
        points: Arc<[astralia_core::domain::TransferPoint]>,
    ) -> Result<Self, RuntimeError> {
        if points.len() > 8192
            || points
                .windows(2)
                .any(|w| (w[0].scene, w[0].point) >= (w[1].scene, w[1].point))
            || points.iter().any(|p| {
                p.scene == 0
                    || p.point == 0
                    || !p.position.within_bounds(astralia_core::MAX_TRANSFORM_COMPONENT)
                    || !p.rotation.within_bounds(astralia_core::MAX_TRANSFORM_COMPONENT)
            })
        {
            return Err(RuntimeError::InvalidSnapshot);
        }
        self.transfers = points;
        Ok(self)
    }
    pub fn with_profile_scenes(mut self, scenes: Arc<[u32]>) -> Result<Self, RuntimeError> {
        if !scenes.contains(&self.resources.scene_id)
            || scenes.contains(&0)
            || scenes.windows(2).any(|pair| pair[0] >= pair[1])
        {
            return Err(RuntimeError::InvalidSnapshot);
        }
        self.profile_scenes = Some(scenes);
        Ok(self)
    }
    fn knows_scene(&self, scene: u32) -> bool {
        if let Some(scenes) = &self.profile_scenes {
            scenes.binary_search(&scene).is_ok()
        } else {
            self.transfers.iter().any(|point| point.scene == scene)
                || astralia_protocol::resource::warp::scene(scene).is_some()
        }
    }
    pub fn new(resources: Arc<ResourcePack>) -> Result<Self, RuntimeError> {
        resources.validate().map_err(|_| RuntimeError::InvalidSnapshot)?;
        let monsters = None;
        Ok(Self {
            damage_mode: astralia_core::domain::DamageMode::default(),
            avatar_ids: Arc::from([resources.avatar.id]),
            transfers: Arc::from([]),
            profile_scenes: None,
            resources,
            monsters,
            weapons: None,
        })
    }
    pub fn with_monsters(
        mut self,
        catalog: Arc<astralia_protocol::resource::monsters::MonsterCatalog>,
    ) -> Result<Self, RuntimeError> {
        catalog.validate().map_err(|_| RuntimeError::InvalidSnapshot)?;
        self.monsters = Some(catalog);
        Ok(self)
    }
}
#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error("")]
    Stale,
    #[error("")]
    Session(Rejection),
    #[error("")]
    Movement(MoveError),
    #[error("")]
    Budget,
    #[error("")]
    AlreadyOnline,
    #[error("")]
    Invariant,
    #[error("")]
    InvalidSnapshot,
    #[error("")]
    Checkpoint,
}
#[derive(Debug)]
pub enum Input {
    ConfigureSessionResources {
        elemental_profile: &'static elemental_rules::ElementalProfile,
        artifacts: &'static astralia_protocol::resource::artifacts::Catalog,
        session: SessionKey,
        resolve: fn(u32) -> Option<astralia_core::domain::TransferPoint>,
        resolve_point: fn(u32, u32) -> Option<astralia_core::domain::TransferPoint>,
        monsters: Arc<astralia_protocol::resource::monsters::MonsterCatalog>,
        avatars: Arc<astralia_protocol::resource::avatars::AvatarCatalog>,
        weapons: Arc<astralia_protocol::resource::weapons::WeaponCatalog>,
        wish_offers: Arc<[crate::world::WishOffer]>,
        placements: Option<Arc<astralia_protocol::resource::world_placements::Catalog>>,
    },
    PlacementContext {
        session: SessionKey,
        scene: u32,
        arrival: Option<astralia_core::Vec3>,
        world_level: u32,
    },
    DailyEncounters {
        session: SessionKey,
        encounters: Vec<astralia_core::domain::DailyEncounter>,
    },
    Tick(std::time::Instant),
    PrepareCheckpoint {
        session: SessionKey,
        reply: oneshot::Sender<Result<Option<LiveCheckpoint>, RuntimeError>>,
    },
    CommitCheckpoint {
        session: SessionKey,
        issued: LiveCheckpoint,
        committed_revision: u64,
        reply: oneshot::Sender<Result<(), RuntimeError>>,
    },
    CancelCheckpoint {
        session: SessionKey,
        issued: LiveCheckpoint,
        reply: oneshot::Sender<Result<(), RuntimeError>>,
    },
    Connected(SessionKey),
    Disconnected(SessionKey),
    Authenticated {
        session: SessionKey,
        player: PlayerId,
        enter_token: u32,
    },
    Restore {
        session: SessionKey,
        snapshot: PlayerSnapshot,
        enter_token: u32,
        profile_scene: Option<u32>,
        recover_to_start: bool,
        reply: oneshot::Sender<Result<PlayerSnapshot, RuntimeError>>,
    },
    Command {
        session: SessionKey,
        client_sequence: u32,
        command: Command,
        credit: Option<Arc<OwnedSemaphorePermit>>,
    },
    Freeze {
        session: SessionKey,
        reply: oneshot::Sender<Result<Option<PlayerSnapshot>, RuntimeError>>,
    },
    Release {
        session: SessionKey,
        committed_revision: u64,
        reply: oneshot::Sender<Result<(), RuntimeError>>,
    },
    Shutdown,
}
impl Input {
    pub fn session(&self) -> Option<SessionKey> {
        match self {
            Input::ConfigureSessionResources { session, .. }
            | Input::PlacementContext { session, .. }
            | Input::DailyEncounters { session, .. }
            | Input::PrepareCheckpoint { session, .. }
            | Input::CommitCheckpoint { session, .. }
            | Input::CancelCheckpoint { session, .. }
            | Input::Connected(session)
            | Input::Disconnected(session)
            | Input::Authenticated { session, .. }
            | Input::Restore { session, .. }
            | Input::Command { session, .. }
            | Input::Freeze { session, .. }
            | Input::Release { session, .. } => Some(*session),
            Input::Tick(_) | Input::Shutdown => None,
        }
    }
}
#[derive(Debug, Clone)]
pub struct WorldView {
    pub stamina: u32,
    pub stygian: astralia_core::domain::TimedChallengeState,
    pub stygian_battle_transfer: bool,
    pub stygian_boss: Option<astralia_core::domain::SpawnedMonster>,
    pub metatron_quest: Option<(u32, f32, u8)>,
    pub normal_team: Option<([u32; 4], u32)>,
    pub snapshot: PlayerSnapshot,
    pub entity_id: u32,
    pub enter_token: u32,
    pub avatar_hp: std::collections::HashMap<u32, f32>,
    pub avatar_bonds: std::collections::HashMap<u32, f32>,
    pub special_energy: std::collections::BTreeMap<u32, f32>,
}
fn special_energy_event(out: &mut Vec<Event>, avatar_id: u32, current: f32) {
    if let Some(definition) = astralia_combat::profile::special_energy(avatar_id) {
        out.push(Event::AvatarSpecialEnergyChanged {
            avatar_id,
            current,
            maximum: definition.maximum,
        });
    }
}
impl WorldView {
    fn capture(world: &World, enter_token: u32) -> Result<Arc<Self>, RuntimeError> {
        Ok(Arc::new(Self {
            stamina: world.stamina.current(),
            stygian: world.stygian.state,
            stygian_battle_transfer: world.stygian.state.active && world.stygian.start_after_load,
            stygian_boss: world.stygian_boss(),
            metatron_quest: world.metatron_quest_presentation(),
            snapshot: world.presentation_snapshot().ok_or(RuntimeError::Invariant)?,
            normal_team: world.normal_team(),
            entity_id: world.entity_id,
            enter_token,
            avatar_hp: world.avatar_hp.clone(),
            avatar_bonds: world.avatar_bond_amounts(),
            special_energy: world.special_energy_snapshot(),
        }))
    }
}
#[derive(Debug)]
pub struct Output {
    pub session: SessionKey,
    pub client_sequence: u32,
    pub event: Event,
    pub view: Option<Arc<WorldView>>,
}
impl Worker {
    pub fn configure_session_resources(
        &mut self,
        key: SessionKey,
        resolve: fn(u32) -> Option<astralia_core::domain::TransferPoint>,
        resolve_point: fn(u32, u32) -> Option<astralia_core::domain::TransferPoint>,
        monsters: Arc<astralia_protocol::resource::monsters::MonsterCatalog>,
        avatars: Arc<astralia_protocol::resource::avatars::AvatarCatalog>,
        weapons: Arc<astralia_protocol::resource::weapons::WeaponCatalog>,
        artifacts: &'static astralia_protocol::resource::artifacts::Catalog,
    ) -> Result<(), RuntimeError> {
        avatars.validate().map_err(|_| RuntimeError::InvalidSnapshot)?;
        monsters.validate().map_err(|_| RuntimeError::InvalidSnapshot)?;
        weapons.validate().map_err(|_| RuntimeError::InvalidSnapshot)?;
        let initial = self
            .gameplay
            .as_ref()
            .map_or(runtime_rules().traveler_girl, |g| g.resources.avatar.id);
        let context = self.context(key)?;
        let world = context.world.as_mut().ok_or(RuntimeError::Invariant)?;
        let selected = if world.roster.selected == 0 {
            initial
        } else {
            world.roster.selected
        };
        world.entity_id = avatars
            .entity_id(selected, initial)
            .ok_or(RuntimeError::InvalidSnapshot)?;
        world.chat.warp_destination = Some(resolve);
        world.chat.catalog = Some(monsters.clone());
        world.chat.weapons = Some(weapons.clone());
        world.chat.avatar_catalog = Some(avatars.clone());
        world.chat.artifacts = Some(artifacts);
        let _repaired = world
            .repair_artifact_edits()
            .map_err(|_| RuntimeError::InvalidSnapshot)?;

        context.monster_catalog = Some(monsters);
        context.avatar_catalog = Some(avatars);
        context.point_resolver = Some(resolve_point);
        context.weapon_catalog = Some(weapons);
        Ok(())
    }
    pub fn configure_wish_offers(
        &mut self,
        key: SessionKey,
        offers: Arc<[crate::world::WishOffer]>,
    ) -> Result<(), RuntimeError> {
        self.context(key)?.wish_offers = Some(offers);
        Ok(())
    }
    pub fn new(capacity: usize) -> Self {
        Self {
            map_bridge: map_bridge::MapBridge::default(),
            players: (0..capacity).map(|_| None).collect(),
            slots: capacity,
            shard: astralia_core::Shard::new(0, 1).unwrap_or(astralia_core::Shard { id: 0, count: 1 }),
            gameplay: None,
            stygian_preparation_team_lock: true,
            stygian_random_start: false,
        }
    }
    pub fn with_gameplay(capacity: usize, gameplay: Gameplay) -> Self {
        Self {
            map_bridge: map_bridge::MapBridge::default(),
            players: (0..capacity).map(|_| None).collect(),
            slots: capacity,
            shard: astralia_core::Shard::new(0, 1).unwrap_or(astralia_core::Shard { id: 0, count: 1 }),
            gameplay: Some(gameplay),
            stygian_preparation_team_lock: true,
            stygian_random_start: false,
        }
    }
    pub fn with_shard(mut self, shard: astralia_core::Shard) -> Self {
        self.shard = shard;
        let local = shard.local_capacity(self.slots);
        self.players = (0..local).map(|_| None).collect();
        self
    }
    pub fn shard_of(&self, key: SessionKey) -> astralia_core::Shard {
        astralia_core::Shard::of_slot(key.slot, self.shard.count).unwrap_or(self.shard)
    }
    pub fn owns(&self, key: SessionKey) -> bool {
        self.shard.owns(key.slot)
    }
    pub fn with_stygian_preparation_team_lock(mut self, enabled: bool) -> Self {
        self.stygian_preparation_team_lock = enabled;
        self
    }
    pub fn with_stygian_random_start(mut self, enabled: bool) -> Self {
        self.stygian_random_start = enabled;
        self
    }
    pub fn connect(&mut self, key: SessionKey) -> Result<(), RuntimeError> {
        if !self.shard.owns(key.slot) {
            return Err(RuntimeError::Stale);
        }
        let slot = self
            .players
            .get_mut(self.shard.local_index(key.slot))
            .ok_or(RuntimeError::Stale)?;
        if slot
            .as_ref()
            .is_some_and(|old| old.generation >= key.generation || old.world.is_some())
        {
            return Err(RuntimeError::Stale);
        }
        *slot = Some(PlayerContext {
            avatar_catalog: None,
            point_resolver: None,
            weapon_catalog: None,
            monster_catalog: None,
            wish_offers: None,
            generation: key.generation,
            session: Session::default(),
            world: None,
            enter_token: 0,
            pending_checkpoint: None,
            damage_auras: Default::default(),
            live_elemental: None,
            elemental_profile: None,
            weapon_effects: Default::default(),
            artifact_effects: Default::default(),
            periodic_heals: Default::default(),
            tugarin: None,
            native_reaction_frames: Default::default(),
        });
        Ok(())
    }
    fn context(&mut self, key: SessionKey) -> Result<&mut PlayerContext, RuntimeError> {
        if !self.shard.owns(key.slot) {
            return Err(RuntimeError::Stale);
        }
        let context = self
            .players
            .get_mut(self.shard.local_index(key.slot))
            .and_then(Option::as_mut)
            .ok_or(RuntimeError::Stale)?;
        if context.generation != key.generation {
            return Err(RuntimeError::Stale);
        }
        Ok(context)
    }
    fn spawn_transform(&self) -> (u32, astralia_core::Vec3, astralia_core::Vec3) {
        let Some(gameplay) = &self.gameplay else {
            return (
                crate::settings::current().spawn.scene,
                crate::settings::current().spawn.position(),
                crate::settings::current().spawn.rotation(),
            );
        };
        let [x, y, z] = gameplay.resources.position;
        let [rx, ry, rz] = gameplay.resources.rotation;
        (
            gameplay.resources.scene_id,
            astralia_core::Vec3 { x, y, z },
            astralia_core::Vec3 { x: rx, y: ry, z: rz },
        )
    }
    pub fn authenticate(
        &mut self,
        key: SessionKey,
        player: PlayerId,
        enter_token: u32,
    ) -> Result<(), RuntimeError> {
        let (scene_id, position, rotation) = self.spawn_transform();
        self.restore(
            key,
            PlayerSnapshot {
                roster: astralia_core::domain::RosterPolicy::default(),
                player,
                revision: 0,
                scene_id,
                position,
                rotation,
            },
            enter_token,
        )
    }
    pub fn restore(
        &mut self,
        key: SessionKey,
        snapshot: PlayerSnapshot,
        enter_token: u32,
    ) -> Result<(), RuntimeError> {
        self.restore_with_profile_scene(key, snapshot, enter_token, None, false)
    }

    fn restore_with_profile_scene(
        &mut self,
        key: SessionKey,
        mut snapshot: PlayerSnapshot,
        enter_token: u32,
        profile_scene: Option<u32>,
        recover_to_start: bool,
    ) -> Result<(), RuntimeError> {
        if self
            .players
            .iter()
            .flatten()
            .any(|c| c.world.as_ref().is_some_and(|w| w.player == snapshot.player))
        {
            return Err(RuntimeError::AlreadyOnline);
        }
        if !snapshot.roster.valid() || snapshot.player.0 == 0 {
            return Err(RuntimeError::InvalidSnapshot);
        }
        let durable_scene = snapshot.scene_id;
        let durable_transform = (snapshot.position, snapshot.rotation);
        let (start_scene, start_position, start_rotation) = self.spawn_transform();
        let unknown_scene = snapshot.scene_id != start_scene
            && profile_scene != Some(snapshot.scene_id)
            && !self
                .gameplay
                .as_ref()
                .is_some_and(|gameplay| gameplay.knows_scene(snapshot.scene_id));
        if recover_to_start
            || !snapshot.position.within_bounds(astralia_core::MAX_TRANSFORM_COMPONENT)
            || !snapshot.rotation.within_bounds(astralia_core::MAX_TRANSFORM_COMPONENT)
            || unknown_scene
        {
            snapshot.scene_id = start_scene;
            snapshot.position = start_position;
            snapshot.rotation = start_rotation;
        }
        if snapshot.roster.team[0] == 0 {
            snapshot.roster.team[0] = self
                .gameplay
                .as_ref()
                .map_or(runtime_rules().traveler_girl, |g| g.resources.avatar.id);
        }
        let mut proposed_session = self.context(key)?.session.clone();
        proposed_session
            .authenticate(enter_token)
            .map_err(RuntimeError::Session)?;
        let had_loot = !snapshot.roster.field_drops.is_empty();
        snapshot.roster.field_drops = Default::default();
        let dirty = had_loot
            || durable_scene != snapshot.scene_id
            || durable_transform != (snapshot.position, snapshot.rotation);
        let mut world = World::restore_with_dirty(snapshot, dirty).ok_or(RuntimeError::InvalidSnapshot)?;
        if let Some(g) = &self.gameplay {
            let selected = if world.roster.selected == 0 {
                world.roster.team[0]
            } else {
                world.roster.selected
            };
            world.entity_id = g.avatar_entity(selected).ok_or(RuntimeError::InvalidSnapshot)?;
        }
        let c = self.context(key)?;
        c.session.authenticate(enter_token).map_err(RuntimeError::Session)?;
        c.world = Some(world);
        c.enter_token = enter_token;
        Ok(())
    }
    pub fn disconnect(&mut self, key: SessionKey) -> Result<(), RuntimeError> {
        self.detach(key).map(|_| ())
    }
    pub fn snapshot(&mut self, key: SessionKey) -> Result<Option<PlayerSnapshot>, RuntimeError> {
        let c = self.context(key)?;
        c.world
            .as_ref()
            .map(|w| w.snapshot().ok_or(RuntimeError::Invariant))
            .transpose()
    }
    pub fn detach(&mut self, key: SessionKey) -> Result<Option<PlayerSnapshot>, RuntimeError> {
        if self.context(key)?.pending_checkpoint.is_some() {
            return Err(RuntimeError::Checkpoint);
        }
        let snapshot = self.snapshot(key)?;
        if let Some(slot) = self.players.get_mut(self.shard.local_index(key.slot)) {
            *slot = None;
        }
        Ok(snapshot)
    }
    pub fn view(&mut self, key: SessionKey) -> Result<Option<Arc<WorldView>>, RuntimeError> {
        let c = self.context(key)?;
        c.world
            .as_ref()
            .map(|w| WorldView::capture(w, c.enter_token))
            .transpose()
    }
    pub fn freeze(&mut self, key: SessionKey) -> Result<Option<PlayerSnapshot>, RuntimeError> {
        if self.context(key)?.pending_checkpoint.is_some() {
            return Err(RuntimeError::Checkpoint);
        }
        let snapshot = self.snapshot(key)?;
        self.context(key)?.session.close();
        Ok(snapshot)
    }
    pub fn prepare_checkpoint(&mut self, key: SessionKey) -> Result<Option<LiveCheckpoint>, RuntimeError> {
        let c = self.context(key)?;
        if c.pending_checkpoint.is_some() {
            return Err(RuntimeError::Checkpoint);
        }
        if c.session.state() != astralia_core::session::State::Active {
            return Ok(None);
        }
        let issued = c.world.as_ref().ok_or(RuntimeError::Invariant)?.live_checkpoint();
        c.pending_checkpoint = issued.clone();
        Ok(issued)
    }
    pub fn commit_checkpoint(
        &mut self,
        key: SessionKey,
        issued: LiveCheckpoint,
        committed_revision: u64,
    ) -> Result<(), RuntimeError> {
        let c = self.context(key)?;
        if c.pending_checkpoint.as_ref() != Some(&issued)
            || !c
                .world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .acknowledge_checkpoint(issued, committed_revision)
        {
            return Err(RuntimeError::Checkpoint);
        }
        c.pending_checkpoint = None;
        Ok(())
    }
    pub fn cancel_checkpoint(&mut self, key: SessionKey, issued: LiveCheckpoint) -> Result<(), RuntimeError> {
        let c = self.context(key)?;
        if c.pending_checkpoint.as_ref() != Some(&issued) {
            return Err(RuntimeError::Checkpoint);
        }
        c.pending_checkpoint = None;
        Ok(())
    }
    pub fn release(&mut self, key: SessionKey, committed_revision: u64) -> Result<(), RuntimeError> {
        let c = self.context(key)?;
        let snapshot = c
            .world
            .as_ref()
            .and_then(World::snapshot)
            .ok_or(RuntimeError::Invariant)?;
        if c.session.state() != astralia_core::session::State::Closing
            || snapshot.revision.checked_add(1) != Some(committed_revision)
        {
            return Err(RuntimeError::Checkpoint);
        }
        self.players[self.shard.local_index(key.slot)] = None;
        Ok(())
    }
    fn preflight(
        command: &Command,
        session: &mut Session,
        world: Option<&World>,
        sequence: &mut Option<u32>,
        count: &mut usize,
        proposed_epoch: &mut u64,
    ) -> Result<(), RuntimeError> {
        *count += 1;
        if *count > MAX_EVENTS {
            return Err(RuntimeError::Budget);
        }
        if let Command::Batch(commands) = command {
            for c in commands {
                Self::preflight(c, session, world, sequence, count, proposed_epoch)?;
            }
            return Ok(());
        }
        *count += match command {
            Command::SkillUsed { skill_id, .. }
                if *skill_id == astralia_combat::character::barbara::skill_burst() =>
            {
                8
            }
            Command::SkillUsed { skill_id, .. }
                if *skill_id == astralia_combat::character::barbara::skill_elemental() =>
            {
                2
            }
            Command::SkillUsed { skill_id, .. }
                if *skill_id == astralia_combat::character::qiqi::skill_burst() =>
            {
                3
            }
            Command::SkillUsed { .. } => 1,
            Command::CombatAvatarHit { display, .. } => 2 + usize::from(display.is_some()),
            _ => 0,
        };
        if *count > MAX_EVENTS {
            return Err(RuntimeError::Budget);
        }
        session.accept(command).map_err(RuntimeError::Session)?;
        if let Command::Move { sequence: next, .. } = command {
            world
                .ok_or(RuntimeError::Invariant)?
                .validate_movement(command, *sequence)
                .map_err(RuntimeError::Movement)?;
            *proposed_epoch = proposed_epoch
                .checked_add(1)
                .ok_or(RuntimeError::Movement(MoveError::MutationExhausted))?;
            *sequence = Some(*next);
        }
        Ok(())
    }
    pub fn handle(
        &mut self,
        key: SessionKey,
        command: &Command,
        out: &mut Vec<Event>,
    ) -> Result<(), RuntimeError> {
        let first_event = out.len();
        self.handle_preflight(key, command, out, None)?;
        let c = self.context(key)?;
        if let Some(world) = c.world.as_mut() {
            world.publish_placement_chest_unlocks(out);
            let drop_changed = out[first_event..].iter().any(|event| {
                matches!(
                    event,
                    Event::PlacementGathered {
                        chest: true,
                        result: Ok(Some(_)),
                        ..
                    } | Event::MonsterHealthChanged { killed: true, .. }
                )
            });
            if drop_changed {
                world.publish_field_drops(out);
            }
        }
        if out[first_event..]
            .iter()
            .any(|event| matches!(event, Event::AvatarHpChanged { current, .. } if *current <= 0.))
            && let Some(world) = self.context(key)?.world.as_mut()
        {
            live_environment::select_living_reserve(world, out);
        }
        Ok(())
    }

    fn handle_preflight(
        &mut self,
        key: SessionKey,
        command: &Command,
        out: &mut Vec<Event>,
        reported_hp: Option<f32>,
    ) -> Result<(), RuntimeError> {
        let c = self.context(key)?;
        let mut session = c.session.clone();
        let mut sequence = c.world.as_ref().and_then(World::last_move_sequence);
        let mut count = out.len();
        let mut proposed_epoch = c.world.as_ref().map_or(0, World::mutation_epoch);
        Self::preflight(
            command,
            &mut session,
            c.world.as_ref(),
            &mut sequence,
            &mut count,
            &mut proposed_epoch,
        )?;
        self.apply(key, command, out, reported_hp)
    }
    fn apply(
        &mut self,
        key: SessionKey,
        command: &Command,
        out: &mut Vec<Event>,
        reported_hp: Option<f32>,
    ) -> Result<(), RuntimeError> {
        if let Command::Batch(commands) = command {
            for c in commands {
                self.apply(key, c, out, None)?;
            }
            return Ok(());
        }
        if out.len() >= MAX_EVENTS {
            return Err(RuntimeError::Budget);
        }
        if matches!(
            command,
            Command::TimedChallenge { .. }
                | Command::ChatSend { .. }
                | Command::SceneReady { .. }
                | Command::SceneInit { .. }
                | Command::SceneDone { .. }
                | Command::ScenePost { .. }
        ) {
            let _c = self.context(key)?;
        }
        if let Command::ChatSend { text, .. } = command
            && text.trim().trim_start_matches('/') == "pos"
            && let Some(_world) = self.context(key)?.world.as_ref()
        {}
        if matches!(
            command,
            Command::TimedChallenge {
                operation: astralia_core::domain::TimedChallengeOperation::Abort,
                ..
            }
        ) && self.context(key)?.world.as_ref().is_some_and(|w| {
            w.tps_scene.return_to.is_some()
                || astralia_protocol::resource::snezhnaya_content::is_range(w.scene_id())
        }) {
            return self.apply(key, &Command::TpsDungeonExit, out, None);
        }
        if self.stygian_random_start
            && let Command::ChatSend { text, .. } = command
        {
            let words: Vec<_> = text.split_whitespace().collect();
            if words
                .first()
                .is_some_and(|word| word.trim_start_matches('/').eq_ignore_ascii_case("stygian"))
                && !words.get(1).is_some_and(|word| word.eq_ignore_ascii_case("test"))
            {
                let round = if words.len() == 3 && words[1].eq_ignore_ascii_case("start") {
                    words[2].parse::<u32>().ok().filter(|r| (1..=3).contains(r))
                } else {
                    None
                };
                if let Some(round) = round {
                    self.apply(
                        key,
                        &Command::TimedChallenge {
                            operation: astralia_core::domain::TimedChallengeOperation::Start,
                            difficulty: 0,
                            round,
                            teams: [[0; 4]; 3],
                        },
                        out,
                        None,
                    )?;
                }
                let world = self.context(key)?.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let ok = out
                    .iter()
                    .any(|e| matches!(e, Event::TimedChallenge { retcode: 0, .. }));
                let messages = if ok {
                    world.chat.append(false, "true".into()).into_iter().collect()
                } else {
                    Vec::new()
                };
                out.push(Event::ChatReply {
                    messages,
                    inventory_changed: false,
                    roster_changed: false,
                    monsters: Vec::new(),
                    gadgets: Vec::new(),
                    removed: Vec::new(),
                    killed: false,
                });
                return Ok(());
            }
        }
        let stygian_random_start = self.stygian_random_start;
        let profile_avatars = self.context(key)?.avatar_catalog.clone();
        let initial_id = self
            .gameplay
            .as_ref()
            .map_or(runtime_rules().traveler_girl, |g| g.resources.avatar.id);
        let stygian_preparation_team_lock = self.stygian_preparation_team_lock;
        let catalog = self
            .context(key)?
            .monster_catalog
            .clone()
            .or_else(|| self.gameplay.as_ref().and_then(|g| g.monsters.clone()));
        let weapons = self
            .context(key)?
            .weapon_catalog
            .clone()
            .or_else(|| self.gameplay.as_ref().and_then(|g| g.weapons.clone()));
        let destination = if let Command::Teleport { scene, point } = command {
            match self.context(key)?.point_resolver {
                Some(resolve) => resolve(*scene, *point),
                None => self.gameplay.as_ref().and_then(|g| {
                    g.transfers
                        .binary_search_by_key(&(*scene, *point), |p| (p.scene, p.point))
                        .ok()
                        .map(|i| g.transfers[i])
                }),
            }
        } else if let Command::QuestTransfer(destination) | Command::EnterTrainingStage(destination) = command {
            Some(*destination)
        } else {
            None
        };
        let team_valid =
            if let Command::TeamSetup { members, .. } | Command::EditSavedTeam { members, .. } = command {
                if let Some(catalog) = &profile_avatars {
                    members.iter().all(|id| *id == 0 || catalog.get(*id).is_some())
                } else {
                    self.gameplay.as_ref().is_some_and(|g| {
                        members
                            .iter()
                            .all(|id| *id == 0 || g.avatar_ids.binary_search(id).is_ok())
                    })
                }
            } else {
                false
            };
        let saved_team_target = if let Command::ChooseTeam { team, .. } = command
            && (1..=4).contains(team)
        {
            let world = self.context(key)?.world.as_ref().ok_or(RuntimeError::Invariant)?;
            let roster = &world.roster;
            if *team == roster.current_team {
                Some(Ok(world.entity_id))
            } else {
                let members = roster.saved_teams[*team as usize - 1];
                let selected = roster.selected;
                Some(Err(if selected != 0 && members.contains(&selected) {
                    selected
                } else {
                    members[0]
                }))
            }
        } else {
            None
        };
        let avatar_entity = |id| {
            profile_avatars.as_ref().map_or_else(
                || self.gameplay.as_ref().and_then(|g| g.avatar_entity(id)),
                |catalog| catalog.entity_id(id, initial_id),
            )
        };
        let next_entity = match command {
            Command::SelectAvatar { avatar, .. } => avatar_entity(*avatar),
            Command::ChooseTeam { .. } => saved_team_target.and_then(|target| match target {
                Ok(entity) => Some(entity),
                Err(avatar) => avatar_entity(avatar),
            }),
            Command::TeamSetup { members, selected, .. } | Command::EditSavedTeam { members, selected, .. } => {
                avatar_entity(if *selected == 0 { members[0] } else { *selected })
            }
            _ => None,
        };
        let stygian_avatars = if matches!(command, Command::TimedChallenge { .. }) {
            if let Some(avatars) = &profile_avatars {
                Some((
                    initial_id,
                    avatars
                        .rows
                        .as_slice()
                        .iter()
                        .filter_map(|row| {
                            avatars
                                .entity_id(row.base.id, initial_id)
                                .map(|entity| (row.base.id, entity))
                        })
                        .collect::<Vec<_>>(),
                ))
            } else {
                self.gameplay.as_ref().map(|g| {
                    (
                        g.resources.avatar.id,
                        g.avatar_ids
                            .iter()
                            .filter_map(|id| g.avatar_entity(*id).map(|entity| (*id, entity)))
                            .collect::<Vec<_>>(),
                    )
                })
            }
        } else {
            None
        };
        let equip_catalog = if matches!(
            command,
            Command::Equip { .. } | Command::Unequip { .. } | Command::EquipArtifacts { .. }
        ) {
            profile_avatars
                .clone()
                .or_else(|| astralia_protocol::resource::catalogs::cached_avatars().cloned())
        } else {
            None
        };
        if matches!(
            command,
            Command::AvatarGlobal { .. }
                | Command::AvatarModifier { .. }
                | Command::AvatarAbility { .. }
                | Command::AvatarHealth(_)
        ) {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(world) = c.world.as_mut() {
                match command {
                    Command::AvatarHealth(effect) => {
                        let Some(catalog) = profile_avatars.as_deref().or_else(|| {
                            astralia_protocol::resource::catalogs::cached_avatars().map(|a| a.as_ref())
                        }) else {
                            return Ok(());
                        };
                        let start = out.len();
                        let prior_hp = world.avatar_hp.get(&effect.recipient).copied();
                        if let Err(_) = live_healing::native_health(
                            world,
                            catalog,
                            effect,
                            std::time::Instant::now(),
                            out,
                            &mut c.artifact_effects,
                        ) {
                        } else if let Some((index, avatar_id, delta)) =
                            out[start..].iter().enumerate().find_map(|(index, event)| {
                                let Event::AvatarHpChanged {
                                    avatar_id,
                                    current,
                                    maximum,
                                } = *event
                                else {
                                    return None;
                                };
                                let delta = current - prior_hp.unwrap_or(maximum).min(maximum);
                                (avatar_id == effect.recipient && delta.is_finite() && delta != 0.)
                                    .then_some((index, avatar_id, delta))
                            })
                        {
                            out.insert(start + index, Event::AbilityHpDelta { avatar_id, delta });
                        }
                    }
                    Command::AvatarGlobal { entity, key, value } => {
                        if let Some((avatar, current)) =
                            world.energy_global_change(*entity, *key, *value, initial_id)
                        {
                            special_energy_event(out, avatar, current);
                        }
                        if *key == astralia_protocol::resource::ability_hash("_ABILITY_Anastasya_IsSealed")
                            && let Some(catalog) = profile_avatars.as_deref()
                            && world
                                .roster
                                .team
                                .contains(&astralia_combat::character::anastasya::avatar_id())
                            && world
                                .roster
                                .team
                                .iter()
                                .any(|&avatar| catalog.entity_id(avatar, initial_id) == Some(*entity))
                            && let Some(owner) =
                                catalog.entity_id(astralia_combat::character::anastasya::avatar_id(), initial_id)
                        {
                            world.observe_anastasya_seal(owner, *entity, *value);
                        }
                        if c.elemental_profile.is_some()
                            && let Some(avatar) = profile_avatars.as_deref().and_then(|catalog| {
                                world
                                    .roster
                                    .team
                                    .into_iter()
                                    .find(|&avatar| catalog.entity_id(avatar, initial_id) == Some(*entity))
                            })
                            && elemental_rules::ineffa_shield_created(
                                avatar,
                                *key,
                                world.avatar_global(*entity, *key).unwrap_or(0.),
                                *value,
                            )
                        {
                            let _ = c.weapon_effects.team_shield_created(
                                &world.roster,
                                avatar,
                                std::time::Instant::now(),
                            );
                        }
                        let cd_started = *key == runtime_rules().wrio_buff_cd_flag
                            && *value == 1.0
                            && world.avatar_global(*entity, *key) != Some(1.0)
                            && *entity == world.entity_id;
                        let extend_started = *key == runtime_rules().wrio_extend_cd_flag
                            && *value == 1.0
                            && *entity == world.entity_id;
                        world.note_avatar_global(*entity, *key, *value);

                        if cd_started || extend_started {
                            let avatar_id = if world.roster.selected == 0 {
                                initial_id
                            } else {
                                world.roster.selected
                            };
                            if avatar_id == runtime_rules().wrio_avatar_id {
                                if let Some(maximum) = profile_avatars
                                    .as_ref()
                                    .and_then(|catalog| catalog.get(runtime_rules().wrio_avatar_id))
                                    .map(|row| {
                                        if world.roster.maximum {
                                            row.maximum.hp
                                        } else {
                                            row.base.hp
                                        }
                                    })
                                    .filter(|hp| hp.is_finite() && *hp > 0.0)
                                {
                                    let cons = world.roster.constellation_for(avatar_id, initial_id);
                                    let now = std::time::Instant::now();
                                    world.wrio_extend_e_window(cons, now);
                                    world.note_wrio_special(avatar_id, now);
                                    let star_sc = world.avatar_global(
                                        *entity,
                                        astralia_protocol::resource::ability_hash("_Is_In_StarSCMode"),
                                    ) == Some(1.0);
                                    let (ratio, window) = if star_sc {
                                        (
                                            runtime_rules().wrio_p3_heal_ratio,
                                            std::time::Duration::from_millis(
                                                runtime_rules().wrio_p3_heal_window_ms,
                                            ),
                                        )
                                    } else {
                                        crate::world::World::wrio_heal_params(cons)
                                    };
                                    if let Some((current, maximum)) = world.avatar_hp_heal(
                                        avatar_id,
                                        runtime_rules().wrio_skill_extra,
                                        maximum,
                                        ratio,
                                        now,
                                        window,
                                    ) {
                                        out.push(Event::AvatarHpChanged {
                                            avatar_id,
                                            current,
                                            maximum,
                                        });
                                    }
                                }
                            }
                        }
                    }
                    Command::AvatarModifier {
                        entity,
                        ability,
                        modifier,
                        local,
                        config,
                        action,
                        parent_hash,
                        aura_change: _,
                    } => {
                        let resolved_parent = parent_hash
                            .filter(|hash| *hash != astralia_protocol::resource::ability_hash("Default"))
                            .or_else(|| world.avatar_ability_name(*entity, *ability));
                        world.observe_avatar_invulnerability(
                            *entity,
                            *ability,
                            *modifier,
                            *action,
                            resolved_parent,
                            *config,
                        );
                        world.observe_healing_restriction(*entity, *modifier, *action, resolved_parent, *config);
                        world.note_avatar_modifier(*entity, *ability, *modifier, *local, *action, resolved_parent);
                    }
                    Command::AvatarAbility {
                        entity,
                        ability,
                        name_hash,
                    } => {
                        world.note_avatar_ability(*entity, *ability, *name_hash);
                    }
                    _ => {}
                }
            }
            return Ok(());
        }
        if matches!(
            command,
            Command::ClientGadgetCreate { .. }
                | Command::ClientGadgetDestroy { .. }
                | Command::MiningModifier { .. }
                | Command::MiningFollowMode { .. }
        ) {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(world) = c.world.as_mut() {
                match command {
                    Command::ClientGadgetCreate {
                        owner,
                        gadget,
                        entity,
                        position,
                    } => {
                        use astralia_combat::character::alyosha;
                        if *gadget == alyosha::burst_gadget_id()
                            && world.roster.team.contains(&alyosha::avatar_id())
                            && profile_avatars
                                .as_deref()
                                .and_then(|catalog| catalog.entity_id(alyosha::avatar_id(), initial_id))
                                == Some(*owner)
                            && !c.tugarin.as_ref().is_some_and(|summon| summon.is_entity(*entity))
                        {
                            c.tugarin = Some(live_healing::Tugarin::summoned(*entity, std::time::Instant::now()));
                        }
                        if let Some(profile) = c.elemental_profile
                            && (profile.field_construct)(*gadget).is_some()
                        {
                            if c.live_elemental.is_none() {
                                c.live_elemental = live_elemental::LiveElemental::new(profile).ok();
                            }
                            if let Some(elemental) = &mut c.live_elemental {
                                let _ = elemental.observe_field_construct(
                                    *owner,
                                    *gadget,
                                    *entity,
                                    *position,
                                    now_ms(),
                                );
                            }
                        }
                        if *owner != 0 {
                            world.observe_combat_gadget(
                                *entity,
                                astralia_core::domain::CombatSource::Avatar(*owner),
                                false,
                            );
                        }
                        world.observe_ice_pickaxe_create(*owner, *gadget, *entity, *position);
                        world.create_mitya_core(*owner, *gadget, *entity);
                    }
                    Command::ClientGadgetDestroy { entity } => {
                        if c.tugarin.as_ref().is_some_and(|summon| summon.is_entity(*entity)) {
                            c.tugarin = None;
                        }
                        if let Some(elemental) = &mut c.live_elemental {
                            elemental.forget_field_construct(*entity);
                        }
                        world.remove_combat_gadget(*entity);
                        world.forget_monster_client_gadget(*entity);
                        world.observe_ice_pickaxe_destroy(*entity);
                        world.remove_mitya_core(*entity);
                    }
                    Command::MiningModifier {
                        entity,
                        ability,
                        modifier,
                        local,
                        action,
                    } => world.report_mitya_modifier(*entity, *ability, *modifier, *local, *action),
                    Command::MiningFollowMode { entity, mode } => world.report_mitya_mode(*entity, *mode),
                    _ => {}
                }
                world.tick_mitya_mode(std::time::Instant::now(), out);
            }
            return Ok(());
        }
        if let Command::VoxelPosition { entity, axis, value } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(world) = c.world.as_mut() {
                world.report_voxel_position(*entity, *axis, *value);
            }
            return Ok(());
        }
        if let Command::VoxelExcavated { entity, cells, initial } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(world) = c.world.as_mut() {
                world.native_voxel_excavated(*entity, cells, *initial, out);
            }
            return Ok(());
        }
        if let Command::TeamCorrosion {
            modifier,
            source,
            applied,
        } = command
        {
            let context = self.context(key)?;
            context.session.accept(command).map_err(RuntimeError::Session)?;
            let world = context.world.as_mut().ok_or(RuntimeError::Invariant)?;
            if *applied {
                if source.is_some_and(|source| {
                    world.chat.spawned.iter().any(|monster| {
                        monster.entity_id == source
                            && astralia_protocol::resource::catalogs::rifthound_corrosion_source(
                                monster.monster_id,
                            )
                    })
                }) && world.corrosion_ticks.len() < 32
                {
                    world.corrosion_ticks.entry(*modifier).or_insert((
                        std::time::Instant::now(),
                        astralia_combat::profile::rules().values.corrosion_ticks,
                    ));
                }
            } else {
                world.corrosion_ticks.remove(modifier);
            }
            return Ok(());
        }
        if let Command::AvatarBurstStartup { entity_id, skill_id } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(world) = c.world.as_mut()
                && *entity_id == world.entity_id
                && let Some(row) = profile_avatars.as_ref().and_then(|catalog| {
                    let avatar = world.roster.selected;
                    catalog.get(if avatar == 0 { initial_id } else { avatar })
                })
            {
                let definition = world
                    .roster
                    .protagonist_element
                    .and_then(|element| row.variant_for_element(element.resource_key()))
                    .map_or(&row.base, |variant| &variant.base);
                world.observe_burst_cast_protection(
                    *entity_id,
                    *skill_id,
                    definition.is_primary_burst(*skill_id),
                    definition.ability_hashes.as_slice(),
                    std::time::Instant::now(),
                );
            }
            return Ok(());
        }
        if let Command::CombatAvatarHit {
            display,
            attacker,
            anim_event,
            shielded,
            defender,
            damage,
            evidence,
            sequence,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
            let owner = match attacker {
                astralia_core::domain::CombatSource::ClientGadget(id) => {
                    world.combat_gadget_source(*id).or_else(|| {
                        if !world.stygian.state.active && world.scene_id() != runtime_rules().mare_scene {
                            return None;
                        }
                        let caster = evidence.as_ref()?.ability_entity?;
                        let enemy = match caster >> 27 {
                            2 | 9 => caster & 0x07ff_ffff,
                            4 | 20 => world.monster_projectile_owner(caster)?,
                            _ => return None,
                        };
                        (world.seasonal_binding(enemy) || world.mare_actor(enemy).is_some())
                            .then_some(astralia_core::domain::CombatSource::NativeMonster(enemy))
                    })
                }
                _ => Some(*attacker),
            };
            let source = match owner {
                Some(astralia_core::domain::CombatSource::NativeMonster(id)) => Some(id),
                _ => None,
            };
            let redirected = evidence.is_some_and(|hit| {
                hit.kind == Some(astralia_core::domain::CombatHitKind::RedirectedDamage)
                    && *attacker == astralia_core::domain::CombatSource::Avatar(*defender)
            });
            let environment = evidence.is_some_and(|hit| {
                hit.kind == Some(astralia_core::domain::CombatHitKind::EnvironmentDamage)
                    && *attacker == astralia_core::domain::CombatSource::Avatar(*defender)
            });
            let recoil_core = match evidence.and_then(|wire| wire.kind) {
                Some(astralia_core::domain::CombatHitKind::DendroCore { reaction, gadget })
                    if *attacker == astralia_core::domain::CombatSource::Avatar(*defender) =>
                {
                    Some((
                        gadget,
                        match reaction {
                            astralia_core::domain::CombatCoreReaction::Bloom
                            | astralia_core::domain::CombatCoreReaction::EnhancedBloom => {
                                astralia_combat::elemental::reactions::ReactionKind::Bloom
                            }
                            astralia_core::domain::CombatCoreReaction::Burgeon => {
                                astralia_combat::elemental::reactions::ReactionKind::Burgeon
                            }
                        },
                    ))
                }
                Some(astralia_core::domain::CombatHitKind::HyperbloomProjectile(gadget))
                    if *attacker == astralia_core::domain::CombatSource::Avatar(*defender)
                        && world.is_hyperbloom_gadget(gadget) =>
                {
                    Some((gadget, astralia_combat::elemental::reactions::ReactionKind::Hyperbloom))
                }
                _ => None,
            };
            let avatar = if redirected {
                let Some(avatar) = profile_avatars.as_ref().and_then(|catalog| {
                    world
                        .roster
                        .team
                        .into_iter()
                        .find(|&avatar| catalog.entity_id(avatar, initial_id) == Some(*defender))
                }) else {
                    return Ok(());
                };
                avatar
            } else if world.roster.selected == 0 {
                initial_id
            } else {
                world.roster.selected
            };
            let avatar_stats =
                combat_authority::assemble_authority_report(world, profile_avatars.as_deref(), avatar, None).ok();
            let maximum = avatar_stats.as_ref().map(|report| report.final_hp as f32);
            let projectile = match attacker {
                astralia_core::domain::CombatSource::ClientGadget(wire) => Some(*wire),
                _ => None,
            };
            if (source.is_some() || recoil_core.is_some())
                && world.avatar_is_invulnerable(*defender, std::time::Instant::now())
                && let Some(maximum) = maximum
            {
                let current = world.avatar_hp.get(&avatar).copied().unwrap_or(maximum);
                out.push(Event::AvatarHpChanged {
                    avatar_id: avatar,
                    current,
                    maximum,
                });
                return Ok(());
            }
            let mare = source.is_some_and(|id| world.mare_actor(id).is_some());
            let report_sequence = if mare && *sequence == 0 {
                evidence
                    .and_then(|hit| hit.hit_token)
                    .filter(|&id| id != 0)
                    .map_or(0, |id| u64::from(id) | (1_u64 << 63))
            } else {
                *sequence
            };
            let mut resolved_amount = None;
            let hp = maximum.and_then(|maximum| {
                if redirected {
                    let report_id = evidence
                        .and_then(|wire| wire.hit_token)
                        .filter(|token| *token != 0)
                        .map_or(*sequence, |token| u64::from(token) | (1_u64 << 63));
                    world.avatar_redirected_hit(*defender, avatar, maximum, *damage, report_id)
                } else if environment {
                    let report_id = evidence
                        .and_then(|wire| wire.hit_token)
                        .filter(|token| *token != 0)
                        .map_or(*sequence, |token| u64::from(token) | (1_u64 << 63));
                    world.avatar_environment_hit(*defender, avatar, maximum, *damage, report_id)
                } else if let Some((core, _)) = recoil_core {
                    let report_id = evidence
                        .and_then(|wire| wire.hit_token)
                        .filter(|token| *token != 0)
                        .map_or(*sequence, |token| u64::from(token) | (1_u64 << 63));
                    world.avatar_core_recoil(core, *defender, avatar, maximum, *damage, report_id)
                } else {
                    let effective_damage = if *damage == 0.0
                        && !*shielded
                        && report_sequence != 0
                        && *defender == world.entity_id
                        && let (Some(enemy), Some(hit), Some(stats)) =
                            (source, evidence.as_ref(), avatar_stats.as_ref())
                        && let Some(amount) = world.encounter_contact_damage(
                            enemy,
                            *anim_event,
                            projectile,
                            hit,
                            stats.final_defense,
                            &stats.resistances,
                        ) {
                        resolved_amount = Some(amount);
                        amount
                    } else if *damage <= 0.0 && world.is_metatron_space_stage() {
                        maximum * 0.02
                    } else {
                        *damage
                    };
                    world.avatar_reported_hit(
                        source?,
                        *defender,
                        avatar,
                        maximum,
                        effective_damage,
                        report_sequence,
                    )
                }
            });
            if mare
                && hp.is_some()
                && let (Some((body, seq)), Some(amount)) = (display, resolved_amount)
                && let Some(entry) =
                    astralia_protocol::canonical::CombatInvocation::resolved_avatar_display(body, *seq, amount)
            {
                out.push(Event::CombatDamageVisual {
                    body: entry.body.to_vec(),
                    sequence: *seq,
                    scale: 1.,
                });
            }
            if world.scene_id() == runtime_rules().mare_scene
                && *defender == world.entity_id
                && hp.is_some()
                && let Some(wire) = projectile.or_else(|| evidence.and_then(|hit| hit.ability_entity))
            {
                world.mare_projectile_contact(wire);
            }
            if world.stygian.state.active {
                let before = evidence.map_or(0., |hit| hit.damage_before_amplification);
                if let Some(enemy) = source
                    && *defender == world.entity_id
                    && (hp.is_some() || (before.is_finite() && before > 0.))
                {
                    world.encounter_attack_landed(enemy, *anim_event, projectile, *sequence);
                }
            }
            if let Some((current, maximum)) = hp {
                live_environment::publish_hp(
                    world,
                    avatar,
                    current,
                    maximum,
                    *defender == world.entity_id,
                    std::time::Instant::now(),
                    out,
                );
            }
            return Ok(());
        }
        if let Command::CombatGadgetOwner {
            entity,
            hyperbloom,
            owner,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            c.world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .observe_combat_gadget(*entity, *owner, *hyperbloom);
            return Ok(());
        }
        if let Command::ElectroChargedOwner {
            target,
            owner,
            client_ability_time,
            client_packet_sent_ms,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            let world = c.world.as_ref().ok_or(RuntimeError::Invariant)?;
            if world.spawned_monster_level(*target).is_some() {
                c.damage_auras
                    .retain_targets(|target| world.spawned_monster_level(target).is_some());
                c.damage_auras.electro_charged_owner(
                    *target,
                    *owner,
                    live_damage::AuraStamp {
                        observed_ms: now_ms(),
                        client_ability_time: *client_ability_time,
                        client_packet_sent_ms: *client_packet_sent_ms,
                    },
                );
            }
            return Ok(());
        }
        if let Command::CombatReactionOwner {
            target,
            reaction,
            owner,
            client_ability_time,
            client_packet_sent_ms,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            let world = c.world.as_ref().ok_or(RuntimeError::Invariant)?;
            if world.spawned_monster_level(*target).is_some() {
                c.damage_auras
                    .retain_targets(|target| world.spawned_monster_level(target).is_some());
                c.damage_auras.reaction_owner(
                    *target,
                    *reaction,
                    *owner,
                    live_damage::AuraStamp {
                        observed_ms: now_ms(),
                        client_ability_time: *client_ability_time,
                        client_packet_sent_ms: *client_packet_sent_ms,
                    },
                    world
                        .chat
                        .spawned
                        .iter()
                        .any(|enemy| enemy.entity_id == *target && world.monster_has_elemental_barrier(enemy)),
                );
            }
            return Ok(());
        }
        if let Command::CombatMonsterHit {
            attacker,
            defender,
            damage,
            body,
            sequence,
            heavy,
            evidence,
        } = command
        {
            let c = self.context(key)?;
            if *defender >> 27 == 4
                && let Some(world) = c.world.as_mut()
                && (world.is_damageable_placement(*defender & 0x07ff_ffff)
                    || world.is_placement_elemental_gadget(*defender & 0x07ff_ffff))
            {
                c.session.accept(command).map_err(RuntimeError::Session)?;
                let source = match attacker {
                    astralia_core::domain::CombatSource::ClientGadget(entity) => {
                        world.combat_gadget_source(*entity)
                    }
                    source => Some(*source),
                };
                if matches!(source, Some(astralia_core::domain::CombatSource::Avatar(_))) {
                    let instance = *defender & 0x07ff_ffff;
                    let event = evidence
                        .and_then(|hit| hit.element)
                        .and_then(|element| world.hit_placement_elemental_gadget(instance, element));
                    if let Some(event) = event {
                        out.push(event);
                    }
                    if world.is_damageable_placement(instance) {
                        if let Some(event) = world.hit_placement_gadget_with_heavy(
                            instance,
                            *damage as f32,
                            *heavy,
                            std::time::Instant::now(),
                        ) {
                            out.push(event);
                            world.publish_field_drops(out);
                        }
                    }
                }
                return Ok(());
            }
            if let Some(world) = c.world.as_mut()
                && (world.is_metatron_flower(*defender)
                    || world.is_metatron_death_gadget(*defender)
                    || world.is_metatron_s03_sting(*defender))
            {
                c.session.accept(command).map_err(RuntimeError::Session)?;
                let source = match attacker {
                    astralia_core::domain::CombatSource::ClientGadget(entity) => {
                        world.combat_gadget_source(*entity)
                    }
                    source => Some(*source),
                };
                if world.is_metatron_death_gadget(*defender) {
                    if let Some(source) = source {
                        world.hit_metatron_death_gadget(*defender, source, *damage as f32, out);
                    }
                } else if world.is_metatron_s03_sting(*defender) {
                    if matches!(source, Some(astralia_core::domain::CombatSource::Avatar(_))) {
                        world.hit_metatron_s03_sting(*defender, *damage as f32, out);
                    }
                } else if matches!(source, Some(astralia_core::domain::CombatSource::Avatar(_))) {
                    world.hit_metatron_flower(*defender, *damage as f32, out);
                }
                return Ok(());
            }
            if let Some(world) = c.world.as_ref()
                && world.combat_gadget_source(*defender).is_some()
            {
                c.session.accept(command).map_err(RuntimeError::Session)?;
                return Ok(());
            }
            let (source, native_reaction, hp_damage) = {
                let c = self.context(key)?;
                c.session.accept(command).map_err(RuntimeError::Session)?;
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let classified = evidence.map(|wire| {
                    let owner = match attacker {
                        astralia_core::domain::CombatSource::ClientGadget(entity) => {
                            world.combat_gadget_source(*entity)
                        }
                        _ => Some(*attacker),
                    };
                    let owner_avatar_id = match owner {
                        Some(astralia_core::domain::CombatSource::Avatar(entity)) => {
                            profile_avatars.as_ref().and_then(|catalog| {
                                catalog.rows.as_slice().iter().find_map(|row| {
                                    (catalog.entity_id(row.base.id, initial_id) == Some(entity))
                                        .then_some(row.base.id)
                                })
                            })
                        }
                        _ => None,
                    };
                    let mut hit =
                        c.damage_auras
                            .resolve(*attacker, owner, owner_avatar_id, *defender, wire, now_ms());
                    use astralia_combat::elemental::reactions::ReactionKind;
                    use astralia_core::domain::{CombatCoreReaction, CombatHitKind};
                    let core_reaction = match wire.kind {
                        Some(CombatHitKind::HyperbloomProjectile(gadget))
                            if world.is_hyperbloom_gadget(gadget) =>
                        {
                            Some((gadget, ReactionKind::Hyperbloom))
                        }
                        Some(CombatHitKind::DendroCore { gadget, reaction }) => Some((
                            gadget,
                            match reaction {
                                CombatCoreReaction::Bloom | CombatCoreReaction::EnhancedBloom => {
                                    ReactionKind::Bloom
                                }
                                CombatCoreReaction::Burgeon => ReactionKind::Burgeon,
                            },
                        )),
                        _ => None,
                    };
                    if let Some((gadget, reaction)) = core_reaction {
                        hit.identify_reaction_gadget(gadget, world.combat_gadget_source(gadget), reaction);
                    }
                    if let Some(CombatHitKind::CelestialGadget { kind, gadget }) = wire.kind {
                        hit.identify_celestial_gadget(gadget, world.combat_gadget_source(gadget), kind);
                    }
                    c.damage_auras.correlate_electro_charged_hits(&mut hit);
                    if hit.reaction_blocked_by_barrier {
                        return (None, 0.);
                    }
                    if world.abyss_ward(*defender).is_some() {
                        if c.live_elemental.is_none()
                            && let Some(profile) = c.elemental_profile
                        {
                            c.live_elemental = live_elemental::LiveElemental::new(profile).ok();
                        }
                        if let Some(elemental) = &mut c.live_elemental {
                            let _ = elemental.ward_hit(world, *defender, owner_avatar_id, &hit);
                        }
                    }
                    (hit.native_monster_reaction(), *damage)
                });
                let source = match attacker {
                    astralia_core::domain::CombatSource::Avatar(id) => Some(*id),
                    astralia_core::domain::CombatSource::ClientGadget(id) => world.combat_gadget_avatar(*id),
                    astralia_core::domain::CombatSource::NativeMonster(_)
                    | astralia_core::domain::CombatSource::ReactionAbility(_) => None,
                };
                let (native_reaction, hp_damage) = classified.unwrap_or((None, *damage));
                (source, native_reaction, hp_damage)
            };
            let reaction_host = match *attacker {
                astralia_core::domain::CombatSource::NativeMonster(source) => Some(source),
                astralia_core::domain::CombatSource::ReactionAbility(_)
                    if matches!(
                        native_reaction,
                        Some(
                            astralia_combat::elemental::reactions::ReactionKind::Shatter
                                | astralia_combat::elemental::reactions::ReactionKind::Swirl
                        )
                    ) =>
                {
                    Some(*defender)
                }
                _ => None,
            };
            if let Some(source) = reaction_host {
                let c = self.context(key)?;
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let frame = evidence.and_then(|hit| hit.hit_token).filter(|&frame| frame != 0);
                if source == *defender
                    && native_reaction.is_none()
                    && world
                        .mare_actor(source)
                        .is_some_and(|m| m.monster_id == runtime_rules().samurai_kairagi)
                {
                    if let Some(scale) = world.mare_recoil_scale(source, hp_damage) {
                        out.push(Event::CombatDamageVisual {
                            body: body.clone(),
                            sequence: *sequence,
                            scale,
                        });
                    }
                    return Ok(());
                }
                let event = if let Some(reaction) = native_reaction {
                    let target_frame = frame.map(|frame| {
                        let emitter = if reaction == astralia_combat::elemental::reactions::ReactionKind::Burning {
                            source
                        } else {
                            0
                        };
                        (*defender, frame, reaction, emitter)
                    });
                    if target_frame.is_some_and(|key| c.native_reaction_frames.contains(&key)) {
                        return Ok(());
                    }
                    let event =
                        world.damage_monster_hit(*defender, hp_damage, evidence.map(|v| v.reported_hp_damage));
                    if event.is_some()
                        && let Some(key) = target_frame
                    {
                        if c.native_reaction_frames.len() >= 256 {
                            c.native_reaction_frames.pop_front();
                        }
                        c.native_reaction_frames.push_back(key);
                    }
                    event
                } else {
                    world.native_monster_self_hit(source, *defender, hp_damage)
                };
                if let Some(event) = event {
                    world.attribute_training_hit(*defender, None, hp_damage, *evidence);
                    out.push(Event::CombatDamageVisual {
                        body: body.clone(),
                        sequence: *sequence,
                        scale: 1.,
                    });
                    out.push(event);
                }
                return Ok(());
            }
            if let Some(attacker) = source {
                let before = out.len();
                let scale = if let Some(element) = evidence.and_then(|hit| hit.element) {
                    self.context(key)?
                        .world
                        .as_ref()
                        .ok_or(RuntimeError::Invariant)?
                        .summon_hit_scale(*defender, element)
                } else {
                    1.
                };
                let hp_damage = hp_damage * scale;
                let wrio_active = {
                    let c = self.context(key)?;
                    let world = c.world.as_ref().ok_or(RuntimeError::Invariant)?;
                    attacker == world.entity_id && world.roster.selected == runtime_rules().wrio_avatar_id
                };
                if *heavy && wrio_active {
                    let c = self.context(key)?;
                    c.world
                        .as_mut()
                        .ok_or(RuntimeError::Invariant)?
                        .note_wrio_special(runtime_rules().wrio_avatar_id, std::time::Instant::now());
                }
                self.handle_preflight(
                    key,
                    &Command::MonsterHit {
                        attacker,
                        defender: *defender,
                        damage: hp_damage,
                        sequence: *sequence,
                    },
                    out,
                    evidence.map(|v| v.reported_hp_damage * scale),
                )?;
                if out[before..].iter().any(|event| {
                    matches!(event,
                    Event::MonsterHealthChanged { entity, .. } if entity == defender)
                }) {
                    let world = self.context(key)?.world.as_mut().ok_or(RuntimeError::Invariant)?;
                    if world.scene_id() == runtime_rules().mare_scene {
                        world.mare_player_hit(*defender, hp_damage, evidence.and_then(|e| e.guard_impact));
                    }
                    world.attribute_training_hit(*defender, Some(attacker), hp_damage, *evidence);
                }
                if out[before..].iter().any(|event| {
                    matches!(
                        event,
                        Event::MonsterHealthChanged { entity, killed: true, .. } if entity == defender
                    )
                }) && let Some(catalog) = profile_avatars.as_deref()
                {
                    let c = self.context(key)?;
                    let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                    if let Some(holder) = world
                        .roster
                        .team
                        .into_iter()
                        .find(|&id| catalog.entity_id(id, initial_id) == Some(attacker))
                    {
                        let _ = live_weapon_effects::heal_after_monster_kill(
                            world,
                            catalog,
                            holder,
                            out,
                            &c.artifact_effects,
                        );
                    }
                }
                if let (Some(wire), Some(catalog)) = (evidence, profile_avatars.as_deref())
                    && wire.critical
                    && matches!(
                        command,
                        Command::CombatMonsterHit {
                            attacker: astralia_core::domain::CombatSource::Avatar(_),
                            ..
                        }
                    )
                    && let Some(astralia_core::domain::CombatHitKind::ConfiguredAttack {
                        avatar: holder,
                        damage:
                            astralia_core::domain::CombatAttackClass::Normal
                            | astralia_core::domain::CombatAttackClass::Charged,
                        ..
                    }) = wire.kind
                    && catalog.entity_id(holder, initial_id) == Some(attacker)
                    && out[before..].iter().any(|event| {
                        matches!(
                            event, Event::MonsterHealthChanged { entity, .. } if entity == defender
                        )
                    })
                {
                    let c = self.context(key)?;
                    let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                    if world.roster.team.contains(&holder) {
                        let _ = c.weapon_effects.black_sword_crit_heal(
                            world,
                            catalog,
                            holder,
                            std::time::Instant::now(),
                            out,
                            &c.artifact_effects,
                        );
                    }
                }
                if let (Some(wire), Some(catalog)) = (evidence, profile_avatars.as_deref())
                    && let Some(kind) = wire.kind
                    && (matches!(
                        command,
                        Command::CombatMonsterHit {
                            attacker: astralia_core::domain::CombatSource::Avatar(_),
                            ..
                        }
                    ) || matches!(
                        kind,
                        astralia_core::domain::CombatHitKind::ConfiguredGadgetAttack {
                            avatar, gadget, ..
                        } if gadget == astralia_protocol::combat::wire().barbara_normal && avatar == astralia_combat::character::barbara::avatar_id()
                    ))
                {
                    let c = self.context(key)?;
                    let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                    if attacker == world.entity_id
                        && world.roster.selected == astralia_combat::character::barbara::avatar_id()
                        && (world.spawned_monster_level(*defender).is_some()
                            || out[before..].iter().any(|event| {
                                matches!(event,
                                Event::MonsterHealthChanged { entity, .. } if entity == defender)
                            }))
                    {
                        let identity = wire
                            .hit_token
                            .filter(|&token| token != 0)
                            .map_or(u64::from(*sequence), |token| u64::from(token) | (1 << 63));
                        barbara::landed_hit(
                            world,
                            catalog,
                            kind,
                            identity,
                            std::time::Instant::now(),
                            out,
                            &c.artifact_effects,
                        );
                    }
                }
                if *heavy && wrio_active {
                    let c = self.context(key)?;
                    let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                    let avatar_id = if world.roster.selected == 0 {
                        initial_id
                    } else {
                        world.roster.selected
                    };
                    if avatar_id == runtime_rules().wrio_avatar_id
                        && let Some(maximum) = profile_avatars
                            .as_ref()
                            .and_then(|catalog| catalog.get(runtime_rules().wrio_avatar_id))
                            .map(|row| {
                                if world.roster.maximum {
                                    row.maximum.hp
                                } else {
                                    row.base.hp
                                }
                            })
                            .filter(|hp| hp.is_finite() && *hp > 0.0)
                    {
                        let cons = world.roster.constellation_for(avatar_id, initial_id);
                        let star_sc = world.avatar_global(
                            world.entity_id,
                            astralia_protocol::resource::ability_hash("_Is_In_StarSCMode"),
                        ) == Some(1.0);
                        world.wrio_extend_e_window(cons, std::time::Instant::now());
                        let (ratio, window) = if star_sc {
                            (
                                runtime_rules().wrio_p3_heal_ratio,
                                std::time::Duration::from_millis(runtime_rules().wrio_p3_heal_window_ms),
                            )
                        } else {
                            crate::world::World::wrio_heal_params(cons)
                        };
                        let now = std::time::Instant::now();
                        if let Some((current, maximum)) =
                            world.wrio_armed_heavy_heal(world.entity_id, maximum, ratio, window, now)
                        {
                            out.push(Event::AvatarHpChanged {
                                avatar_id,
                                current,
                                maximum,
                            });
                        }
                    }
                }
                let mavuika = astralia_combat::character::mavuika::avatar_id();
                use astralia_core::domain::{CombatAttackClass as AttackClass, CombatHitKind as MavuikaHit};
                if !*heavy
                    && evidence.and_then(|hit| hit.kind).is_none_or(|kind| {
                        matches!(
                            kind,
                            MavuikaHit::ConfiguredAttack {
                                action: AttackClass::Normal,
                                ..
                            } | MavuikaHit::DirectReaction {
                                action: Some(AttackClass::Normal),
                                gadget: None,
                                ..
                            } | MavuikaHit::StellarSwirl {
                                action: Some(AttackClass::Normal),
                                gadget: None,
                                ..
                            }
                        )
                    })
                    && matches!(
                        command,
                        Command::CombatMonsterHit {
                            attacker: astralia_core::domain::CombatSource::Avatar(_),
                            ..
                        }
                    )
                    && out[before..].iter().any(|event| {
                        matches!(
                            event, Event::MonsterHealthChanged { entity, .. } if entity == defender
                        )
                    })
                    && let Some(spirit) = {
                        let c = self.context(key)?;
                        let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                        let active = if world.roster.selected == 0 {
                            initial_id
                        } else {
                            world.roster.selected
                        };
                        if attacker == world.entity_id
                            && (active == mavuika || world.roster.team.contains(&mavuika))
                        {
                            world.note_mavuika_party(mavuika);
                            let constellation = world.roster.constellation_for(mavuika, initial_id);
                            let constellation = if constellation == 255 { 6 } else { constellation };
                            world.note_mavuika_normal_hit_with_constellation(
                                mavuika,
                                std::time::Instant::now(),
                                constellation,
                            )
                        } else {
                            None
                        }
                    }
                {
                    special_energy_event(out, mavuika, spirit);
                }
                if out.len() > before {
                    out.insert(
                        before,
                        Event::CombatDamageVisual {
                            body: body.clone(),
                            sequence: *sequence,
                            scale,
                        },
                    );
                }
            }
            return Ok(());
        }
        if let Command::MonsterMove {
            entity,
            position,
            rotation,
            sequence,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            c.world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .monster_move(*entity, *position, *rotation, *sequence);
            return Ok(());
        }
        if let Command::MonsterAbility {
            entity,
            ability,
            name_hash,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            c.world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .monster_ability(*entity, *ability, *name_hash);
            return Ok(());
        }
        if let Command::MonsterAbilityRemoved { entity, ability } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            c.world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .remove_stygian_ability(*entity, *ability);
            return Ok(());
        }
        if let Command::MonsterShieldBroken {
            entity,
            ability,
            modifier,
            damage_bar,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            c.world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .observe_monster_shield_break(*entity, *ability, *modifier, *damage_bar);
            return Ok(());
        }
        if let Command::MonsterGlobal {
            entity,
            key: global,
            value,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
            if let Some(event) = world.monster_charge_ui_update(*entity, *global, *value) {
                out.push(event);
            }
            if c.elemental_profile.is_some()
                && let Some(ratio) = elemental_rules::arlecchino_directive_level(*global, *value)
            {
                world.observe_arlecchino_directive(*entity, ratio);
            }
            world.monster_global(*entity, *global, *value);
            return Ok(());
        }
        if let Command::MonsterClientGadget {
            owner,
            entity,
            gadget,
            position,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            c.world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .observe_monster_client_gadget(*owner, *entity, *gadget, *position);
            return Ok(());
        }
        if let Command::LegendGadgetAbility {
            entity,
            ability,
            name_hash,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            c.world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .legend_gadget_ability(*entity, *ability, *name_hash);
            return Ok(());
        }
        if let Command::LegendGadgetTargetAction {
            entity,
            ability,
            local,
            target,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(event) = c
                .world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .legend_gadget_target_action(*entity, *ability, *local, *target)
            {
                out.push(event);
            }
            return Ok(());
        }
        if let Command::LegendGadgetAction { entity, ability, local } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
            if let Some((all, current_ratio, max_ratio, lethal)) =
                world.metatron_party_loss(*entity, *ability, *local, std::time::Instant::now())
            {
                for avatar in world.roster.team.into_iter().filter(|&id| id != 0) {
                    if !all && avatar != world.roster.selected {
                        continue;
                    }
                    let Ok(report) = combat_authority::assemble_authority_report(
                        world,
                        c.avatar_catalog.as_deref(),
                        avatar,
                        None,
                    ) else {
                        continue;
                    };
                    let maximum = report.final_hp as f32;
                    let hp = world.avatar_hp.get(&avatar).copied().unwrap_or(maximum).min(maximum);
                    if hp <= 0. {
                        continue;
                    }
                    let floor = if lethal { 0. } else { 1. };
                    let current = (hp * (1. - current_ratio) - maximum * max_ratio).max(floor);
                    if current < hp {
                        world.avatar_hp.insert(avatar, current);
                        out.push(Event::AvatarHpChanged {
                            avatar_id: avatar,
                            current,
                            maximum,
                        });
                    }
                }
                if lethal {
                    live_environment::select_living_reserve(world, out);
                }
                return Ok(());
            }
            if let Some(event) = world.legend_gadget_action(*entity, *ability, *local) {
                out.push(event);
            }
            return Ok(());
        }
        if let Command::MonsterScopedAction {
            entity,
            ability,
            modifier,
            local,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(events) = c
                .world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .monster_selected_gadget_actions(*entity, *ability, *modifier, *local)
            {
                out.extend(events);
                return Ok(());
            }
            if let Some(event) = c
                .world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .monster_scoped_action(*entity, *ability, *modifier, *local)
            {
                out.push(event);
            }
            return Ok(());
        }
        if let Command::MonsterTargetAction {
            entity,
            ability,
            local,
            target,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(event) = c
                .world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .monster_target_action(*entity, *ability, *local, *target)
            {
                out.push(event);
            }
            return Ok(());
        }
        if let Command::MonsterSummon {
            entity,
            ability,
            modifier,
            local,
            position,
            rotation,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(event) = c
                .world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .monster_scoped_summon(*entity, *ability, *modifier, *local, *position, *rotation)
            {
                out.push(event);
            } else {
            }
            return Ok(());
        }
        if let Command::MonsterCreateGadget {
            entity,
            event_id,
            ability,
            local,
            position,
            rotation,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
            let event =
                world.monster_create_gadget_event(*entity, *event_id, *ability, *local, *position, *rotation);
            if let Some(event) = event {
                out.push(event);
            }
            return Ok(());
        }
        if let Command::ArenaSpaceExit = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(event) = c.world.as_mut().ok_or(RuntimeError::Invariant)?.exit_metatron_space() {
                out.push(event);
            }
            return Ok(());
        }
        if let Command::MonsterServerAction { entity, ability, local } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(events) = c
                .world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .monster_selected_gadget_actions(*entity, *ability, 0, *local)
            {
                out.extend(events);
                return Ok(());
            }
            if let Some(event) = c
                .world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .monster_server_action(*entity, *ability, *local)
            {
                out.push(event);
            } else {
            }
            return Ok(());
        }
        if let Command::MonsterModifier {
            entity,
            ability,
            modifier,
            config,
            action,
            parent_hash,
            source_entity,
            client_ability_time,
            client_packet_sent_ms,
            aura_change,
            aura_applier,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let (Some(summon), Some(world), Some(catalog)) =
                (&mut c.tugarin, c.world.as_mut(), profile_avatars.as_deref())
                && summon.observe(
                    *entity,
                    *modifier,
                    *config,
                    *action,
                    *parent_hash,
                    std::time::Instant::now(),
                )
            {
                live_healing::heal_tugarin_bite(world, catalog, initial_id, out, &c.artifact_effects);
            }
            if c.elemental_profile.is_some()
                && let Some(ratio) =
                    elemental_rules::arlecchino_directive_absorption(*parent_hash, *config, *action)
                && let Some(world) = c.world.as_mut()
                && world.roster.selected == astralia_combat::character::arlecchino::avatar_id()
                && source_entity.is_none_or(|source| source == world.entity_id)
                && let Ok(report) = combat_authority::assemble_authority_report(
                    world,
                    profile_avatars.as_deref(),
                    world.roster.selected,
                    None,
                )
            {
                let now = std::time::Instant::now();
                match world.absorb_arlecchino_directive(
                    *entity,
                    ratio,
                    report.final_hp,
                    now,
                    c.weapon_effects.time(now),
                ) {
                    Ok(Some(event)) => out.push(event),
                    Ok(None) => {}
                    Err(_) => (),
                }
            }
            if let Some(world) = c.world.as_ref()
                && world.spawned_monster_level(*entity).is_some()
            {
                c.damage_auras
                    .retain_targets(|target| world.spawned_monster_level(target).is_some());
                if c.elemental_profile
                    .is_some_and(|profile| (profile.cloud_modifier)(*parent_hash, *config, *action))
                    && let (Some(emitter), Some(clock)) = (*source_entity, *client_packet_sent_ms)
                {
                    c.damage_auras.observe_cloud_update(*entity, emitter, clock);
                }
                if let Some(aura_change) = aura_change {
                    c.damage_auras.modifier(
                        *entity,
                        *modifier,
                        *aura_change,
                        live_damage::AuraStamp {
                            observed_ms: now_ms(),
                            client_ability_time: *client_ability_time,
                            client_packet_sent_ms: *client_packet_sent_ms,
                        },
                        match aura_applier {
                            Some(astralia_core::domain::CombatSource::ClientGadget(gadget)) => {
                                world.combat_gadget_source(*gadget).or(*aura_applier)
                            }
                            _ => *aura_applier,
                        },
                    );
                }
            }
            if let Some(event) = c
                .world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .monster_modifier_with_source(
                    *entity,
                    *ability,
                    *modifier,
                    *config,
                    *action,
                    *parent_hash,
                    *source_entity,
                )
            {
                out.push(event);
            }
            return Ok(());
        }
        if let Command::MonsterHit {
            attacker,
            defender,
            damage,
            ..
        } = command
        {
            let attacker_avatar = if let Some(catalog) = &profile_avatars {
                catalog
                    .rows
                    .as_slice()
                    .iter()
                    .find(|row| catalog.entity_id(row.base.id, initial_id) == Some(*attacker))
                    .map(|row| row.base.id)
            } else {
                self.gameplay.as_ref().and_then(|gameplay| {
                    gameplay
                        .avatar_ids
                        .iter()
                        .find(|id| gameplay.avatar_entity(**id) == Some(*attacker))
                        .copied()
                })
            };
            if attacker_avatar == Some(runtime_rules().wrio_avatar_id) {
                let c = self.context(key)?;
                let wrio_hp = profile_avatars
                    .as_ref()
                    .and_then(|catalog| catalog.get(runtime_rules().wrio_avatar_id))
                    .map(|row| (row.base.hp, row.maximum.hp));
                if let (Some((base_hp, max_hp)), Some(world)) = (wrio_hp, c.world.as_mut()) {
                    let maximum = if world.roster.maximum { max_hp } else { base_hp };
                    if maximum.is_finite() && maximum > 0.0 {
                        let now = std::time::Instant::now();
                        if let Some((current, maximum)) =
                            world.wrio_enhanced_hit_cost(runtime_rules().wrio_avatar_id, maximum, now)
                        {
                            out.push(Event::AvatarHpChanged {
                                avatar_id: runtime_rules().wrio_avatar_id,
                                current,
                                maximum,
                            });
                        }
                    }
                }
            }
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
            let owned =
                *attacker == world.entity_id || attacker_avatar.is_some_and(|id| world.roster.team.contains(&id));
            if owned && let Some(mut event) = world.damage_monster_hit(*defender, *damage, reported_hp) {
                if let Event::MonsterHealthChanged {
                    killed: true,
                    defeated: Some(defeat),
                    ..
                } = &mut event
                {
                    defeat.avatar = Some(*attacker);
                }
                out.push(event);
                world.summon_attacked(*defender, *attacker);
            }
            return Ok(());
        }
        if let Command::OreDurability { entity, remaining } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(world) = c.world.as_mut() {
                if let Some(event) = world.native_ore_durability(*entity, *remaining) {
                    out.push(event);
                }
            }
            return Ok(());
        }
        if let Command::OrnamentQuery { group: ornament } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(world) = c.world.as_mut() {
                if let Event::OrnamentSelected { retcode, ornaments } = world.select_ornament(&[*ornament]) {
                    out.push(Event::OrnamentSingleSelected {
                        retcode,
                        ornament: *ornament,
                        ornaments,
                    });
                }
            }
            return Ok(());
        }
        if let Command::OrnamentSelect { ornaments } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(world) = c.world.as_mut() {
                out.push(world.select_ornament(ornaments));
            }
            return Ok(());
        }
        if let Command::ShopPurchase {
            shop_type,
            goods_id,
            count,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(world) = c.world.as_mut() {
                out.push(world.purchase(*shop_type, *goods_id, *count));
            }
            return Ok(());
        }
        if let Command::StatueSignal { scene, point } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            out.push(astralia_core::domain::Event::StatueSignalled {
                scene: *scene,
                point: *point,
            });
            return Ok(());
        }
        if let Command::ResonateProtagonist { scene, element } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
            if world.scene_id() != *scene {
                return Ok(());
            }
            if !world.set_traveler_element(*element) {
                return Ok(());
            }
            out.push(Event::ProtagonistElementChanged);
            return Ok(());
        }
        if let Command::StatueInteract { entity, gadget } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            out.push(astralia_core::domain::Event::StatueOpened {
                entity: *entity,
                gadget: *gadget,
                retcode: 0,
            });
            return Ok(());
        }
        if let Command::OrePickup { entity, gadget } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(world) = c.world.as_mut() {
                out.push(world.pick_ore(*entity, *gadget));
            }
            return Ok(());
        }
        if let Command::OreShieldRemoved { entity } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            if let Some(world) = c.world.as_mut() {
                if let Some(event) = world.ore_shield_removed(*entity) {
                    out.push(event);
                }
            }
            return Ok(());
        }
        if let Command::OreKill { entity } = command {
            let world = self.context(key)?.world.as_mut().ok_or(RuntimeError::Invariant)?;
            if world.ore_nodes.iter().any(|n| {
                n.entity_id == *entity
                    && astralia_protocol::resource::ores::get(n.gadget_id).is_some_and(|r| r.voxel)
            }) {
                return Ok(());
            }
            if let Some(event) = world.destroy_ore(*entity) {
                out.push(event);
            }
            return Ok(());
        }
        if let Command::RegionalColdDamage { max_hp_ratio, .. }
        | Command::EncounterBulletHit { max_hp_ratio, .. } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            let catalog = c.avatar_catalog.clone();
            let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
            let avatar = if world.roster.selected == 0 {
                world.roster.team[0]
            } else {
                world.roster.selected
            };
            let flat = match command {
                Command::RegionalColdDamage { flat, .. } => *flat,
                Command::EncounterBulletHit {
                    scene, avatar: target, ..
                } if *scene == world.scene_id() && *target == avatar => 0.,
                _ => return Ok(()),
            };
            if let Ok(report) =
                combat_authority::assemble_authority_report(world, catalog.as_deref(), avatar, None)
                && let Some(event) = world.apply_regional_cold(avatar, report.final_hp as f32, flat, *max_hp_ratio)
            {
                out.push(event);
            }
            return Ok(());
        }
        if let Command::RecoverAtStatue { scene, avatar } = command {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
            if world.scene_id() != *scene {
                return Ok(());
            }
            for target in world
                .roster
                .team
                .into_iter()
                .filter(|&id| id != 0 && avatar.is_none_or(|avatar| avatar == id))
            {
                let Ok(report) =
                    combat_authority::assemble_authority_report(world, c.avatar_catalog.as_deref(), target, None)
                else {
                    continue;
                };
                let maximum = report.final_hp as f32;
                if let Some(previous) = world.recover_avatar_hp(target, maximum, true) {
                    out.push(Event::StatueAvatarHealed {
                        avatar_id: target,
                        current: maximum,
                        maximum,
                        delta: maximum - previous,
                    });
                }
            }
            return Ok(());
        }
        if let Command::RestoreAvatarHp {
            avatar_id,
            revive,
            heal_party,
            revive_item,
        } = command
        {
            let c = self.context(key)?;
            c.session.accept(command).map_err(RuntimeError::Session)?;
            let catalog = c.avatar_catalog.clone();
            let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
            let targets: Vec<u32> = if *heal_party {
                world.roster.team.into_iter().filter(|&id| id != 0).collect()
            } else if *avatar_id != 0 {
                vec![*avatar_id]
            } else {
                Vec::new()
            };
            for avatar in targets {
                let was_dead = world.avatar_is_defeated(avatar);
                if was_dead && !*revive {
                    continue;
                }
                let maximum = combat_authority::assemble_authority_report(world, catalog.as_deref(), avatar, None)
                    .map_or(20_000.0, |report| report.final_hp as f32);
                world.avatar_hp.insert(avatar, maximum);
                if was_dead {
                    out.push(Event::AvatarRevived {
                        avatar_id: avatar,
                        item: *revive_item,
                        current: maximum,
                        maximum,
                    });
                } else {
                    out.push(Event::AvatarHpChanged {
                        avatar_id: avatar,
                        current: maximum,
                        maximum,
                    });
                }
            }
            return Ok(());
        }
        let initial_avatar = self
            .gameplay
            .as_ref()
            .map(|g| g.resources.avatar.id)
            .unwrap_or(runtime_rules().traveler_girl);
        let range_entry = if let Command::ShootingRangeEnter { initial_avatar: base } = command {
            let range = astralia_protocol::resource::snezhnaya_content::range().ok_or(RuntimeError::Invariant)?;
            let initial_avatar = *base;
            if self
                .gameplay
                .as_ref()
                .is_some_and(|g| g.resources.avatar.id != initial_avatar)
            {
                return Err(RuntimeError::Invariant);
            }
            let avatar = *range
                .travelers
                .get(&initial_avatar)
                .ok_or_else(|| RuntimeError::Invariant)?;
            let entity = self
                .gameplay
                .as_ref()
                .and_then(|g| g.avatar_entity(avatar))
                .or_else(|| {
                    astralia_protocol::resource::catalogs::cached_avatars()?.entity_id(avatar, initial_avatar)
                });
            Some((range, avatar, entity))
        } else {
            None
        };
        let c = self.context(key)?;
        c.session.accept(command).map_err(RuntimeError::Session)?;
        if let Command::TimedChallengeAssetReady { entities } = command {
            if let Some(world) = c.world.as_mut() {
                world.stygian_asset_ready(entities);
            }
            return Ok(());
        }
        if matches!(command, Command::BootstrapEmpty) {
            return Ok(());
        }
        if let Command::GrantMaterial { item_id, count } = command {
            if let Some(world) = c.world.as_mut() {
                world.credit_material(*item_id, *count);
            }
            return Ok(());
        }
        if let Command::SyncMaterialBalances { balances } = command {
            let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
            if !world.sync_material_balances(balances) {
                return Err(RuntimeError::InvalidSnapshot);
            }
            return Ok(());
        }
        if let Command::ElementalParticleCollected { elemental } = command {
            if let Some(world) = c.world.as_mut() {
                let _ = barbara::particle(world, std::time::Instant::now());
                if *elemental && let Some(catalog) = profile_avatars.as_deref() {
                    let _ = live_weapon_effects::heal_after_particle(world, catalog, out, &c.artifact_effects);
                }
            }
            return Ok(());
        }
        if let Command::StaminaEffect {
            avatar,
            instance,
            ratios,
            flow,
        } = command
        {
            let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
            let now = std::time::Instant::now();
            for &recipient in &world.roster.team {
                if avatar.is_some_and(|id| id != recipient) {
                    continue;
                }
                world.stamina.effect(recipient, *instance, *ratios, now);
                if let Some(flow) = flow {
                    world.stamina.start_flow(recipient, *instance, flow, now);
                }
            }
            if let Some(current) = world.stamina.notification() {
                out.push(Event::StaminaChanged { current });
            }
            return Ok(());
        }
        if let Command::StaminaStep { entity_id, pitch } = command {
            let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
            if *entity_id == world.entity_id {
                world.stamina_step(*pitch, std::time::Instant::now());
                if let Some(current) = world.stamina.notification() {
                    out.push(Event::StaminaChanged { current });
                }
            }
            return Ok(());
        }
        if let Command::SkillStaminaSpent {
            entity_id,
            skill,
            cost,
            computed,
            minimum,
        } = command
        {
            let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
            if *entity_id == world.entity_id
                && astralia_protocol::resource::stamina::rules().is_some_and(|r| {
                    (r.known_skills.contains(skill) || r.skill_costs.contains_key(skill))
                        && cost.is_finite()
                        && *cost >= 0.
                        && r.maximum().is_some_and(|m| *cost * 100. <= m as f32)
                })
            {
                let now = std::time::Instant::now();
                if *computed {
                    if let Some(minimum) = minimum {
                        world.stamina.advance(now);
                        if !minimum.is_finite()
                            || *minimum < 0.
                            || (world.stamina.current() as f32) < minimum * 100.
                        {
                            return Ok(());
                        }
                    }
                    world.stamina.spend_base_skill(*cost, now);
                } else {
                    world.stamina.spend_skill(*cost, now);
                }
                if let Some(current) = world.stamina.notification() {
                    out.push(Event::StaminaChanged { current });
                }
            } else {
            }
            return Ok(());
        }
        if let Command::AvatarStaminaModifier {
            entity_id,
            modifier,
            added,
            dash,
        } = command
        {
            let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
            if *entity_id == world.entity_id
                && *modifier != 0
                && astralia_protocol::resource::stamina::rules()
                    .is_some_and(|r| world.roster.selected == r.anastasya.avatar)
            {
                world.stamina.use_native_dash_entries();
                if *dash {
                    world.stamina.dash_event(*modifier, *added, std::time::Instant::now());
                } else {
                    world
                        .stamina
                        .special_modifier(*modifier, *added, std::time::Instant::now());
                }
            }
            return Ok(());
        }
        if let Command::SkillUsed { entity_id, skill_id } = command {
            let c = self.context(key)?;
            if let Some(world) = c.world.as_ref()
                && *entity_id == world.entity_id
                && let Some(avatar) = profile_avatars
                    .as_ref()
                    .and_then(|catalog| catalog.get(world.roster.selected))
                && world.avatar_hp.get(&avatar.base.id).is_none_or(|hp| *hp > 0.0)
            {
                let variant = world
                    .roster
                    .protagonist_element
                    .and_then(|element| avatar.variant_for_element(element.resource_key()));
                let definition = variant.map_or(&avatar.base, |variant| &variant.base);
                if c.elemental_profile.is_some() {
                    let avatar_id = avatar.base.id;
                    let burst = definition.is_primary_burst(*skill_id)
                        || elemental_rules::flins_burst_cast(avatar_id, *skill_id);
                    if burst || definition.skill_ids.as_slice().get(1) == Some(skill_id) {
                        let _ = c.weapon_effects.elemental_cast(
                            &world.roster,
                            avatar_id,
                            burst,
                            std::time::Instant::now(),
                        );
                    }
                }
                if definition.is_primary_burst(*skill_id)
                    || definition.skill_ids.as_slice().get(1) == Some(skill_id)
                {
                    let _ = c.artifact_effects.skill_or_burst_used(
                        &world.roster,
                        avatar.base.id,
                        std::time::Instant::now(),
                        definition.is_primary_burst(*skill_id),
                    );
                }
            }
            let context = &mut *c;
            if let Some(world) = context.world.as_mut() {
                let now = std::time::Instant::now();
                world.note_skill_cast(*entity_id, *skill_id, now);
                let holder = if world.roster.selected == 0 {
                    initial_id
                } else {
                    world.roster.selected
                };
                if let Some(row) = profile_avatars.as_ref().and_then(|catalog| catalog.get(holder)) {
                    let definition = world
                        .roster
                        .protagonist_element
                        .and_then(|element| row.variant_for_element(element.resource_key()))
                        .map_or(&row.base, |variant| &variant.base);
                    world.observe_burst_cast_protection(
                        *entity_id,
                        *skill_id,
                        definition.is_primary_burst(*skill_id),
                        definition.ability_hashes.as_slice(),
                        now,
                    );
                    if definition.is_primary_burst(*skill_id) {
                        if *entity_id == world.entity_id {
                            let _ = context.weapon_effects.arm_amber_heal(&world.roster, holder, now);
                        }
                        if *entity_id == world.entity_id
                            && let Some(catalog) = profile_avatars.as_deref()
                        {
                            let _ = live_healing::burst_heal(
                                world,
                                catalog,
                                holder,
                                now,
                                out,
                                &context.artifact_effects,
                            );
                            let _ = live_healing::party_burst_heal(
                                world,
                                catalog,
                                holder,
                                *skill_id,
                                now,
                                out,
                                &context.artifact_effects,
                            );
                            let _ = context.periodic_heals.on_burst(world, catalog, holder, *skill_id, now);
                        }
                    }
                }
                if *entity_id == world.entity_id
                    && !world.avatar_is_defeated(holder)
                    && profile_avatars
                        .as_ref()
                        .and_then(|catalog| catalog.get(holder))
                        .is_some_and(|row| {
                            let variant = world
                                .roster
                                .protagonist_element
                                .and_then(|element| row.variant_for_element(element.resource_key()));
                            variant
                                .map_or(&row.base, |variant| &variant.base)
                                .skill_ids
                                .as_slice()
                                .get(1)
                                == Some(skill_id)
                        })
                {
                    match context
                        .weapon_effects
                        .finale_skill(world, holder, profile_avatars.as_deref(), now)
                    {
                        Ok(Some(event)) => out.push(event),
                        Ok(None) => {}
                        Err(_) => (),
                    }
                }
            }
            use astralia_combat::character::{barbara as kit, qiqi};
            if *skill_id == qiqi::skill_burst()
                && let Some(world) = c.world.as_mut()
                && world.entity_id == *entity_id
                && world.roster.selected == qiqi::avatar_id()
                && world.roster.constellation_for(qiqi::avatar_id(), qiqi::avatar_id()) >= 6
                && !world.avatar_is_defeated(qiqi::avatar_id())
            {
                let now = std::time::Instant::now();
                let cooldown = std::time::Duration::from_secs_f64(qiqi::c6_revive_cooldown_secs());
                if world.party_revive_ready(qiqi::avatar_id(), now) {
                    let mut triggered = false;
                    for avatar in world.roster.team.into_iter().filter(|avatar| *avatar != 0) {
                        if world.avatar_is_defeated(avatar)
                            && let Ok(report) = combat_authority::assemble_authority_report(
                                world,
                                profile_avatars.as_deref(),
                                avatar,
                                None,
                            )
                            && let Some(event) = world.revive_party_member(
                                avatar,
                                report.final_hp as f32,
                                qiqi::c6_revive_hp_ratio() as f32,
                            )
                        {
                            triggered = true;
                            out.push(event);
                        }
                    }
                    if triggered {
                        world.start_party_revive_cooldown(qiqi::avatar_id(), now, cooldown);
                    }
                }
            }
            if [kit::skill_elemental(), kit::skill_burst()].contains(skill_id)
                && let Some(world) = c.world.as_mut()
                && world.entity_id == *entity_id
                && (world.roster.selected == kit::avatar_id()
                    || world.roster.selected == 0 && initial_id == kit::avatar_id())
                && !world.avatar_is_defeated(kit::avatar_id())
            {
                let _ = barbara::cast(
                    world,
                    profile_avatars.as_deref(),
                    *skill_id,
                    std::time::Instant::now(),
                    out,
                    &c.artifact_effects,
                );
            }
            if (*skill_id == runtime_rules().wrio_skill_e || *skill_id == runtime_rules().wrio_skill_q)
                && let Some(world) = self.context(key)?.world.as_mut()
            {
                let avatar_id = if world.roster.selected == 0 {
                    initial_avatar
                } else {
                    world.roster.selected
                };
                if avatar_id == runtime_rules().wrio_avatar_id {
                    if *skill_id == runtime_rules().wrio_skill_e {
                        world.note_wrio_e(avatar_id, std::time::Instant::now());
                    } else {
                        world.note_wrio_burst(avatar_id, std::time::Instant::now());
                    }
                }
            }
            if let Some(world) = self.context(key)?.world.as_mut()
                && let Some((avatar, current)) = world.special_skill(*entity_id, *skill_id, initial_avatar)
            {
                special_energy_event(out, avatar, current);
            }
            let world = self.context(key)?.world.as_ref().ok_or(RuntimeError::Invariant)?;
            if !world.roster.skill_cooldown || world.entity_id != *entity_id {
                return Ok(());
            }
            out.push(Event::SkillUsed {
                avatar_id: if world.roster.selected == 0 {
                    initial_avatar
                } else {
                    world.roster.selected
                },
                skill_id: *skill_id,
            });
            return Ok(());
        }
        if matches!(command, Command::LunarTeamObserved { .. }) {
            return Ok(());
        }
        if let Command::AbilityGlobalChanged { owner, key_hash, value } = command {
            let world = self.context(key)?.world.as_ref().ok_or(RuntimeError::Invariant)?;
            if !world.roster.skill_cooldown || !value.is_finite() {
                return Ok(());
            }
            if matches!(owner, astralia_core::domain::AbilityOwner::Avatar(entity) if *entity != world.entity_id) {
                return Ok(());
            }
            out.push(Event::AbilityGlobalChanged {
                avatar_id: if world.roster.selected == 0 {
                    initial_avatar
                } else {
                    world.roster.selected
                },
                owner: *owner,
                key_hash: *key_hash,
                value: *value,
            });
            return Ok(());
        }
        let event_start = out.len();
        let event = match command {
            Command::CosmeticCatalogRequest { kind } => Event::CosmeticCatalogRequested { kind: *kind },
            Command::CosmeticSelect { kind, avatar_guids, id } => {
                use astralia_core::domain::CosmeticKind as Kind;
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let avatars = c
                    .avatar_catalog
                    .as_deref()
                    .or_else(|| astralia_protocol::resource::catalogs::cached_avatars().map(Arc::as_ref));
                let cosmetics = astralia_protocol::resource::catalogs::cached_cosmetics();
                let profile_selection = matches!(kind, Kind::ProfilePicture | Kind::ProfileFrame | Kind::NameCard);
                let valid = if profile_selection && c.avatar_catalog.is_some() {
                    astralia_protocol::resource::catalogs::cached_profile_cosmetics().is_some_and(|catalog| {
                        avatar_guids.is_empty()
                            && (*id == 0
                                || match kind {
                                    Kind::ProfilePicture => catalog.pictures.binary_search(id).is_ok(),
                                    Kind::ProfileFrame => catalog.frames.binary_search(id).is_ok(),
                                    Kind::NameCard => catalog.namecards.binary_search(id).is_ok(),
                                    _ => false,
                                })
                    })
                } else {
                    cosmetics.is_some_and(|catalog| {
                        if profile_selection {
                            avatar_guids.is_empty()
                                && (*id == 0
                                    || match kind {
                                        Kind::ProfilePicture => catalog.owns_picture(*id),
                                        Kind::ProfileFrame => catalog.owns_frame(*id),
                                        Kind::NameCard => catalog.owns_namecard(*id),
                                        _ => false,
                                    })
                        } else {
                            !avatar_guids.is_empty()
                                && avatar_guids.len() <= 256
                                && avatar_guids.iter().enumerate().all(|(i, guid)| {
                                    !avatar_guids[..i].contains(guid)
                                        && avatar_id_from_guid(*guid, world.player.0, initial_avatar).is_some_and(
                                            |avatar| {
                                                avatars.is_some_and(|c| c.get(avatar).is_some())
                                                    && (world.roster.owns_avatar(avatar, initial_avatar))
                                                    && (*id == 0
                                                        || match kind {
                                                            Kind::Costume => catalog.owns_costume(avatar, *id),
                                                            Kind::Trace => catalog.owns_trace(avatar, *id),
                                                            Kind::Flycloak => catalog.owns_flycloak(*id),
                                                            Kind::WeaponSkin => catalog.owns_weapon_skin(*id),
                                                            _ => false,
                                                        })
                                            },
                                        )
                                })
                        }
                    })
                };
                let retcode = if valid && world.select_cosmetic(*kind, avatar_guids, *id) {
                    0
                } else {
                    -1
                };
                Event::CosmeticChanged {
                    kind: *kind,
                    avatar_guids: avatar_guids.clone(),
                    id: *id,
                    retcode,
                }
            }
            Command::Unequip { avatar_guid, slot } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let affected = avatar_id_from_guid(*avatar_guid, world.player.0, initial_avatar)
                    .filter(|id| {
                        world.roster.owns_avatar(*id, initial_avatar)
                            && equip_catalog.as_ref().is_some_and(|catalog| catalog.get(*id).is_some())
                    })
                    .filter(|&id| world.unequip_item(id, *slot))
                    .into_iter()
                    .collect::<Vec<_>>();
                let retcode = i32::from(affected.is_empty());
                c.weapon_effects.synchronize(&world.roster);
                Event::EquipmentRemoved {
                    avatar_guid: *avatar_guid,
                    slot: *slot,
                    affected,
                    retcode,
                }
            }
            Command::EquipArtifacts {
                avatar_guid,
                item_guids,
                preview_index,
            } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let avatar = avatar_id_from_guid(*avatar_guid, world.player.0, initial_avatar).filter(|&id| {
                    world.roster.owns_avatar(id, initial_avatar)
                        && equip_catalog.as_ref().is_some_and(|catalog| catalog.get(id).is_some())
                });
                let items: Option<Vec<(u32, u32)>> = avatar.and_then(|id| {
                    let (weapon, artifact_guids) = item_guids.split_first()?;
                    let weapon_item = world.roster.equipped_weapon_item(id, *avatar_guid as u32 + 1);
                    let expected_weapon = if weapon_item == 0 {
                        0
                    } else {
                        (u64::from(world.player.0) << 32) | u64::from(weapon_item)
                    };
                    if *weapon != expected_weapon || artifact_guids.len() > 5 {
                        return None;
                    }
                    artifact_guids
                        .iter()
                        .map(|&guid| {
                            let same_owner = guid >> 32 == u64::from(world.player.0);
                            let slot = same_owner.then(|| artifact_equip_slot(world, guid as u32)).flatten();

                            slot.map(|slot| (slot, guid as u32))
                        })
                        .collect::<Option<Vec<_>>>()
                });

                if let Some(index) = preview_index {
                    Event::ArtifactEquipmentPreview {
                        avatar: avatar.unwrap_or_default(),
                        index: *index,
                        roster: avatar.zip(items).and_then(|(id, items)| {
                            world
                                .plan_artifact_equipment(id, &items)
                                .map(|(roster, _)| Box::new(roster))
                        }),
                    }
                } else {
                    let changed = avatar
                        .zip(items)
                        .filter(|(_, items)| !items.is_empty())
                        .and_then(|(id, items)| world.equip_artifacts(id, &items));
                    if changed.as_ref().is_some_and(|changes| !changes.is_empty()) {
                        c.weapon_effects.synchronize(&world.roster);
                    }
                    Event::ArtifactEquipmentChanged {
                        retcode: if changed.is_some() { 0 } else { -1 },
                        changes: changed.unwrap_or_default(),
                    }
                }
            }
            Command::Equip { avatar_guid, item_guid } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let owner = world.player.0;
                let target = avatar_id_from_guid(*avatar_guid, owner, initial_avatar);
                let avatar = target.unwrap_or_default();
                let item = *item_guid as u32;
                let avatar_valid = target.is_some()
                    && equip_catalog.as_ref().is_some_and(|c| c.get(avatar).is_some())
                    && (world.roster.owns_avatar(avatar, initial_avatar));
                let weapon_id =
                    if let Some(serial) = astralia_core::domain::WeaponInstance::serial_from_equipment_key(item) {
                        world.roster.weapons.iter().find(|w| w.serial == serial).map(|w| w.id)
                    } else if item == 2 || item % 2 == 1 {
                        let source = if item == 2 { initial_avatar } else { (item - 1) / 2 };
                        equip_catalog
                            .as_ref()
                            .and_then(|catalog| catalog.get(source))
                            .filter(|_| world.roster.owns_starter_weapon(source, initial_avatar, item))
                            .map(|row| row.base.weapon_id)
                    } else {
                        None
                    };
                let slot = if item & 0xe000_0000 == 0x6000_0000 {
                    artifact_equip_slot(world, item)
                } else {
                    weapon_id.map(|_| 6)
                };
                let mut affected = Vec::new();
                let mut retcode = -1;
                let compatible = if slot == Some(6) {
                    let starter_id = equip_catalog
                        .as_ref()
                        .and_then(|c| c.get(avatar))
                        .map(|row| row.base.weapon_id);
                    weapon_id.zip(starter_id).is_some_and(|(item_id, starter_id)| {
                        let parameters = combat_authority::reference_equipment_parameters();
                        let kind = |id| {
                            parameters
                                .and_then(|table| table.weapon_row(id).ok())
                                .and_then(|row| row.weapon_type.as_deref())
                        };
                        match (kind(item_id), kind(starter_id)) {
                            (Some(item_kind), Some(starter_kind)) => item_kind == starter_kind,
                            _ => false,
                        }
                    })
                } else {
                    true
                };
                if avatar_valid
                    && compatible
                    && (*item_guid >> 32) as u32 == owner
                    && let Some(slot) = slot
                {
                    let default = if avatar == initial_avatar { 2 } else { avatar * 2 + 1 };
                    if let Some(changed) = world.equip_item(avatar, slot, item, default, initial_avatar) {
                        affected = changed;
                        retcode = 0;
                    }
                }

                c.weapon_effects.synchronize(&world.roster);
                Event::EquipmentChanged {
                    avatar_guid: *avatar_guid,
                    item_guid: *item_guid,
                    affected,
                    retcode,
                }
            }
            Command::TimedChallenge {
                operation,
                difficulty,
                round,
                teams,
            } => {
                use astralia_core::domain::TimedChallengeOperation as Op;
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                world.chat.catalog = catalog;
                let mut retcode = 0;
                let mut transfer = false;
                match operation {
                    Op::SaveTeams => {
                        if world.stygian.state.active
                            && !matches!(
                                world.stygian.phase,
                                Some(
                                    astralia_core::domain::TimedChallengePhase::Prepared
                                        | astralia_core::domain::TimedChallengePhase::Finished
                                )
                            )
                        {
                            retcode = 14278;
                        } else {
                            let valid = teams.iter().any(|team| team[0] != 0)
                                && teams.iter().all(|team| {
                                    team.iter().enumerate().all(|(i, id)| {
                                        *id == 0
                                            || (stygian_avatars
                                                .as_ref()
                                                .is_some_and(|(_, ids)| ids.iter().any(|(known, _)| known == id))
                                                && !team[..i].contains(id)
                                                && (stygian_avatars.as_ref().is_some_and(|(initial, _)| {
                                                    world.roster.owns_avatar(*id, *initial)
                                                })))
                                    })
                                });
                            if valid {
                                world.replace_stygian_teams(*teams);
                                world.stygian.phase = Some(astralia_core::domain::TimedChallengePhase::Prepared);
                                for index in 0..3 {
                                    if round & (1 << index) != 0 {
                                        world.clear_stygian_round_record(index);
                                    }
                                }
                            } else {
                                retcode = 14289;
                            }
                        }
                    }
                    Op::SelectRound => {
                        if !world.stygian.state.active
                            || !matches!(
                                world.stygian.phase,
                                Some(
                                    astralia_core::domain::TimedChallengePhase::Prepared
                                        | astralia_core::domain::TimedChallengePhase::Finished
                                )
                            )
                            || !(1..=3).contains(round)
                        {
                            retcode = 14278;
                        } else {
                            let index = (*round - 1) as usize;
                            let team = if teams[index] == [0; 4] {
                                world.stygian.state.teams[index]
                            } else {
                                teams[index]
                            };
                            let valid = team[0] != 0
                                && team.iter().enumerate().all(|(i, id)| {
                                    *id == 0
                                        || (stygian_avatars
                                            .as_ref()
                                            .is_some_and(|(_, ids)| ids.iter().any(|(known, _)| known == id))
                                            && !team[..i].contains(id)
                                            && (stygian_avatars.as_ref().is_some_and(|(initial, _)| {
                                                world.roster.owns_avatar(*id, *initial)
                                            })))
                                });
                            if valid {
                                world.reset_stygian_round();
                                world.stygian.state.teams[index] = team;
                                world.stygian.state.round = *round;
                                world.stygian.start_after_load = true;
                                transfer = true;
                            } else {
                                retcode = 14289;
                            }
                        }
                    }
                    Op::Info | Op::PrepareCheck | Op::ReliquaryInfo | Op::RecordResult => {}
                    Op::PlayerInfo => {
                        if world.stygian.state.active
                            && matches!(
                                world.stygian.phase,
                                Some(
                                    astralia_core::domain::TimedChallengePhase::Countdown
                                        | astralia_core::domain::TimedChallengePhase::Battle
                                        | astralia_core::domain::TimedChallengePhase::Finished
                                )
                            )
                        {
                            world.reset_stygian_round();
                            world.stygian.start_after_load = false;
                            transfer = true;
                        }
                    }
                    Op::Difficulty => {
                        if (1..=6).contains(difficulty) && !world.stygian.state.active {
                            world.stygian.state.difficulty = *difficulty;
                        } else {
                            retcode = 14289;
                        }
                    }
                    Op::Create => {
                        let selected = if *difficulty == 0 {
                            world.stygian.state.difficulty
                        } else {
                            *difficulty
                        };
                        let valid_teams = teams.iter().all(|team| {
                            team.iter().enumerate().all(|(i, id)| {
                                *id == 0
                                    || (stygian_avatars
                                        .as_ref()
                                        .is_some_and(|(_, ids)| ids.iter().any(|(known, _)| known == id))
                                        && !team[..i].contains(id)
                                        && (stygian_avatars
                                            .as_ref()
                                            .is_some_and(|(initial, _)| world.roster.owns_avatar(*id, *initial))))
                            })
                        });
                        if world.stygian.state.active {
                            retcode = 14278;
                        } else if !valid_teams || !world.prepare_stygian(selected, *teams) {
                            retcode = 14289;
                        } else {
                            world.stygian.return_team.get_or_insert((
                                world.roster.team,
                                world.roster.selected,
                                world.entity_id,
                            ));
                            transfer = true;
                        }
                    }
                    Op::Enter => {
                        if world.stygian.state.active && (1..=3).contains(round) {
                            world.stygian.state.round = *round;
                            world.reset_stygian_round();
                            transfer = true;
                        } else {
                            retcode = 14278;
                        }
                    }
                    Op::Start => {
                        let selected_round = if *round == 0 { world.stygian.state.round } else { *round };
                        if stygian_random_start {
                            if !world.stygian.state.active
                                || !(1..=3).contains(&selected_round)
                                || !matches!(
                                    world.stygian.phase,
                                    Some(
                                        astralia_core::domain::TimedChallengePhase::Prepared
                                            | astralia_core::domain::TimedChallengePhase::Finished
                                    )
                                )
                            {
                                retcode = 14278;
                            } else {
                                let mut owned: Vec<_> =
                                    stygian_avatars.as_ref().map_or(Vec::new(), |(initial, ids)| {
                                        ids.iter()
                                            .filter(|(id, _)| world.roster.owns_avatar(*id, *initial))
                                            .map(|(id, _)| *id)
                                            .collect()
                                    });
                                use rand::seq::SliceRandom;
                                owned.shuffle(&mut rand::rng());
                                if owned.is_empty() {
                                    retcode = 14289;
                                } else {
                                    transfer = selected_round != world.stygian.state.round;
                                    world.reset_stygian_round();
                                    world.stygian.state.round = selected_round;
                                    let mut party = [0; 4];
                                    for (slot, id) in party.iter_mut().zip(owned) {
                                        *slot = id;
                                    }
                                    world.stygian.temporary_team = Some(party);
                                    world.stygian.start_after_load = transfer;
                                }
                            }
                        } else if !world.stygian.state.active
                            || !matches!(
                                world.stygian.phase,
                                Some(
                                    astralia_core::domain::TimedChallengePhase::Prepared
                                        | astralia_core::domain::TimedChallengePhase::Finished
                                )
                            )
                            || (*round != 0 && *round != world.stygian.state.round)
                            || world.stygian.state.teams[(world.stygian.state.round - 1) as usize][0] == 0
                        {
                            retcode = 14278;
                        } else if world.stygian.phase == Some(astralia_core::domain::TimedChallengePhase::Finished)
                        {
                            world.reset_stygian_round();
                            world.stygian.start_after_load = true;
                            transfer = true;
                        }
                    }
                    Op::Abort | Op::Retry => {
                        if !world.stygian.state.active {
                            retcode = 14278;
                        } else {
                            if let Some(id) = world.stygian.preload_entity.take() {
                                out.push(Event::ChatReply {
                                    inventory_changed: false,
                                    roster_changed: false,
                                    messages: vec![],
                                    monsters: vec![],
                                    gadgets: vec![],
                                    removed: vec![id],
                                    killed: false,
                                });
                            }
                            let party = world.stygian.temporary_team;
                            world.reset_stygian_round();
                            world.stygian.start_after_load = *operation == Op::Retry;
                            if world.stygian.start_after_load {
                                world.stygian.temporary_team = party;
                            }
                            transfer = true;
                        }
                    }
                    Op::Leave => {
                        if world.stygian.return_to.is_none()
                            && crate::world::stygian::is_stygian_scene(world.scene_id())
                        {
                            world.stygian.return_to = Some(astralia_core::domain::TransferPoint {
                                scene: crate::settings::current().spawn.scene,
                                point: 0,
                                position: crate::settings::current().spawn.position(),
                                rotation: crate::settings::current().spawn.rotation(),
                            });
                        }
                        transfer = world.stygian.return_to.is_some();
                    }
                }
                if retcode == 0
                    && matches!(operation, Op::Start | Op::SelectRound)
                    && world.stygian.phase == Some(astralia_core::domain::TimedChallengePhase::Prepared)
                {
                    let team = world
                        .stygian
                        .temporary_team
                        .unwrap_or(world.stygian.state.teams[(world.stygian.state.round - 1) as usize]);
                    if let Some(entity) = stygian_avatars
                        .as_ref()
                        .and_then(|(_, ids)| ids.iter().find(|(id, _)| *id == team[0]).map(|(_, entity)| *entity))
                    {
                        let previous_entity = world.entity_id;
                        world.set_team(team, team[0]).map_err(RuntimeError::Movement)?;
                        world.entity_id = entity;
                        if !transfer {
                            out.push(Event::TeamSetup {
                                previous_entity,
                                speed: world.speed,
                                motion_state: world.motion_state,
                                team: 1,
                                accepted: true,
                            });
                        }
                    } else {
                        retcode = 14289;
                    }
                }
                if transfer {
                    if *operation != Op::Leave
                        && let Some((traveler, ids)) = stygian_avatars.as_ref()
                    {
                        let team = if world.stygian.start_after_load {
                            world
                                .stygian
                                .temporary_team
                                .unwrap_or(world.stygian.state.teams[(world.stygian.state.round - 1) as usize])
                        } else if stygian_preparation_team_lock {
                            [*traveler, 0, 0, 0]
                        } else {
                            world.stygian.state.teams[(world.stygian.state.round - 1) as usize]
                        };
                        let entity = ids
                            .iter()
                            .find(|(id, _)| *id == team[0])
                            .map(|(_, entity)| *entity)
                            .ok_or(RuntimeError::Invariant)?;
                        world.set_team(team, team[0]).map_err(RuntimeError::Movement)?;
                        world.entity_id = entity;
                    }
                    let destination = if *operation == Op::Leave {
                        world.stygian.return_to
                    } else {
                        crate::world::stygian::arena(world.stygian.state.round)
                    };
                    let token = c.enter_token.checked_add(1).ok_or(RuntimeError::Invariant)?;
                    let mut session = c.session.clone();
                    session.begin_transfer(token).map_err(RuntimeError::Session)?;
                    if let Some(destination) = destination
                        && world.transfer(destination)
                    {
                        world.clear_stygian_transfer_state();
                        if *operation != Op::Leave && world.stygian.start_after_load {
                            world.reset_special_energy();
                            for avatar in world.roster.team.into_iter().filter(|&id| id != 0) {
                                world.avatar_hp.remove(&avatar);
                                if let Some(catalog) = c.avatar_catalog.as_deref() {
                                    match combat_authority::assemble_authority_report(
                                        world,
                                        Some(catalog),
                                        avatar,
                                        None,
                                    ) {
                                        Ok(report) => {
                                            world.avatar_hp.insert(avatar, report.final_hp as f32);
                                        }
                                        Err(_) => (),
                                    }
                                }
                            }
                        }
                        c.enter_token = token;
                        c.session = session;
                    } else {
                        transfer = false;
                        retcode = 14289;
                    }
                }
                Event::TimedChallenge {
                    operation: *operation,
                    state: world.stygian.state,
                    retcode,
                    transfer,
                }
            }
            Command::SelectAvatar { owner, avatar, skill } => {
                let w = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let target_instance = next_entity.unwrap_or(w.entity_id);
                let _sealed = w.is_avatar_sealed(target_instance);
                let allowed = *owner == w.player.0
                    && w.roster.team.contains(avatar)
                    && w.metatron_required_avatar().is_none_or(|required| *avatar == required)
                    && *avatar != 0
                    && !(w.stygian.state.active
                        && *avatar == w.roster.selected
                        && matches!(
                            w.stygian.phase,
                            Some(
                                astralia_core::domain::TimedChallengePhase::Loading
                                    | astralia_core::domain::TimedChallengePhase::Countdown
                            )
                        ))
                    && !w.avatar_is_defeated(*avatar)
                    && !(w.stygian.state.active
                        && stygian_preparation_team_lock
                        && matches!(
                            w.stygian.phase,
                            Some(
                                astralia_core::domain::TimedChallengePhase::Prepared
                                    | astralia_core::domain::TimedChallengePhase::Finished
                            )
                        ));
                let previous_entity = w.entity_id;
                let previous_avatar = w.roster.selected;
                let accepted = if allowed
                    && *skill == 0
                    && *avatar == previous_avatar
                    && next_entity == Some(previous_entity)
                {
                    true
                } else if let Some(entity) = next_entity.filter(|_| allowed)
                    && w.set_team(w.roster.team, *avatar).is_ok()
                {
                    w.entity_id = entity;
                    w.clear_avatar_animation_protection(previous_entity);
                    let _ =
                        c.weapon_effects
                            .switched(&w.roster, previous_avatar, *avatar, std::time::Instant::now());
                    let entity = w.entity_id;
                    let _scheduled = w.schedule_window_restore(entity, *avatar, std::time::Instant::now());
                    true
                } else {
                    false
                };

                Event::AvatarSelected {
                    previous_entity,
                    speed: w.speed,
                    motion_state: w.motion_state,
                    skill: *skill,
                    accepted,
                }
            }
            Command::TeamSetup {
                owner,
                team,
                members,
                selected,
            }
            | Command::EditSavedTeam {
                owner,
                team,
                members,
                selected,
            } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let previous_entity = world.entity_id;
                let valid = team_valid
                    && *owner == world.player.0
                    && (1..=4).contains(team)
                    && members[0] != 0
                    && members
                        .iter()
                        .enumerate()
                        .all(|(i, id)| *id == 0 || !members[..i].contains(id))
                    && (*selected == 0 || members.contains(selected));
                let accepted = valid
                    && next_entity.is_some()
                    && !world.stygian.state.active
                    && !world.mirror_locked()
                    && (world.roster.all_owned
                        || members
                            .iter()
                            .all(|id| *id == 0 || world.roster.owns_avatar(*id, initial_avatar)));
                if matches!(command, Command::EditSavedTeam { .. }) && *team != world.roster.current_team {
                    if accepted {
                        world
                            .edit_inactive_team(*team as usize - 1, *members)
                            .map_err(RuntimeError::Movement)?;
                    }
                    Event::SavedTeamEdited {
                        team: *team,
                        selected: *selected,
                        accepted,
                    }
                } else {
                    if accepted {
                        world
                            .set_saved_team(*team, *members, *selected)
                            .map_err(RuntimeError::Movement)?;
                        world.entity_id = next_entity.ok_or(RuntimeError::Invariant)?;
                        c.weapon_effects.synchronize(&world.roster);
                    }
                    Event::TeamSetup {
                        previous_entity,
                        speed: world.speed,
                        motion_state: world.motion_state,
                        team: *team,
                        accepted,
                    }
                }
            }
            Command::ChooseTeam { owner, team } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let previous_entity = world.entity_id;
                let accepted = if let Some(entity) =
                    next_entity.filter(|_| *owner == world.player.0 && !world.mirror_locked())
                {
                    if world.choose_saved_team(*team).map_err(RuntimeError::Movement)? {
                        world.entity_id = entity;
                        c.weapon_effects.synchronize(&world.roster);
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };
                Event::TeamChosen {
                    previous_entity,
                    team: world.roster.current_team,
                    accepted,
                }
            }
            Command::UnlockAvatarTalent { avatar, talent } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let row = profile_avatars.as_ref().and_then(|catalog| catalog.get(*avatar));
                let mut accepted = false;
                let mut depot = 0;
                if world.roster.owns_avatar(*avatar, initial_avatar)
                    && let Some(row) = row
                {
                    let variant = world
                        .roster
                        .protagonist_element
                        .and_then(|element| row.variant_for_element(element.resource_key()));
                    let talents = variant.map_or(row.talents.as_slice(), |v| v.talents.as_slice());
                    if let Some(index) = talents.iter().position(|id| id == talent) {
                        depot = variant.map_or(row.base.skill_depot, |v| v.base.skill_depot);
                        accepted = world
                            .unlock_avatar_constellation(*avatar, index as u8 + 1)
                            .map_err(RuntimeError::Movement)?;
                    } else if let Some((v, index)) = row
                        .depot_variants
                        .as_slice()
                        .iter()
                        .find_map(|v| v.talents.as_slice().iter().position(|id| id == talent).map(|i| (v, i)))
                    {
                        depot = v.base.skill_depot;
                        accepted = world
                            .unlock_avatar_constellation(*avatar, index as u8 + 1)
                            .map_err(RuntimeError::Movement)?;
                    }
                }
                Event::AvatarTalentUnlocked {
                    avatar: *avatar,
                    talent: *talent,
                    depot,
                    accepted,
                }
            }
            Command::Teleport { .. } | Command::QuestTransfer(_) | Command::EnterTrainingStage(_) => {
                let (scene, point) = match command {
                    Command::Teleport { scene, point } => (*scene, *point),
                    Command::QuestTransfer(point) | Command::EnterTrainingStage(point) => {
                        (point.scene, point.point)
                    }
                    _ => unreachable!(),
                };
                let mut accepted = false;
                let mut cross_scene = false;
                if let Some(destination) = destination
                    && c.world.as_ref().is_some_and(|world| {
                        !world.stygian.state.active
                            || (matches!(command, Command::Teleport { .. })
                                && matches!(
                                    world.stygian.phase,
                                    Some(
                                        astralia_core::domain::TimedChallengePhase::Prepared
                                            | astralia_core::domain::TimedChallengePhase::Finished
                                    )
                                )
                                && !crate::world::stygian::is_stygian_scene(destination.scene))
                    })
                    && let Some(token) = c.enter_token.checked_add(1)
                {
                    let mut session = c.session.clone();
                    session.begin_transfer(token).map_err(RuntimeError::Session)?;
                    let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                    cross_scene = world.scene_id() != destination.scene;
                    if if matches!(command, Command::EnterTrainingStage(_)) {
                        world.enter_training_stage(destination)
                    } else if matches!(command, Command::QuestTransfer(_)) {
                        world.quest_transfer(
                            destination,
                            initial_id,
                            profile_avatars.as_deref().or_else(|| {
                                astralia_protocol::resource::catalogs::cached_avatars().map(|v| v.as_ref())
                            }),
                        )
                    } else {
                        world.transfer(destination)
                    } {
                        c.weapon_effects.synchronize(&world.roster);
                        c.session = session;
                        c.enter_token = token;
                        accepted = true;
                    }
                }
                Event::Teleport {
                    scene,
                    point,
                    accepted,
                    cross_scene,
                }
            }
            Command::QuestMirrorTeam { sub } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let changed = world.apply_quest_party(
                    *sub,
                    None,
                    initial_id,
                    profile_avatars
                        .as_deref()
                        .or_else(|| astralia_protocol::resource::catalogs::cached_avatars().map(|v| v.as_ref())),
                );
                if changed {
                    c.weapon_effects.synchronize(&world.roster);
                }
                Event::ChatReply {
                    roster_changed: changed,
                    inventory_changed: false,
                    messages: Vec::new(),
                    monsters: Vec::new(),
                    gadgets: Vec::new(),
                    removed: Vec::new(),
                    killed: false,
                }
            }
            Command::QuestEncounter {
                quest,
                monster,
                level,
                position,
            } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                world.chat.catalog = catalog;
                world.quest_encounter(*quest, *monster, *level, *position)
            }
            Command::QuestWave { quest, monsters } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                world.chat.catalog = catalog;
                world.quest_wave(*quest, monsters)
            }
            Command::QuestEncounterDismiss { quest } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                world.dismiss_quest_encounter(*quest)
            }
            Command::ChatSend { sequence, text } => {
                let command_text = text.trim();
                let mut words = command_text
                    .strip_prefix('/')
                    .unwrap_or(command_text)
                    .split_whitespace();
                let hp_fraction = match (words.next(), words.next(), words.next()) {
                    (Some(first), None, None) if first.eq_ignore_ascii_case("h") => Some(1.),
                    (Some(first), Some(second), None)
                        if first.eq_ignore_ascii_case("h") && second.eq_ignore_ascii_case("h") =>
                    {
                        Some(0.5)
                    }
                    _ => None,
                };
                if let Some(fraction) = hp_fraction {
                    let catalog = c.avatar_catalog.clone();
                    let now = std::time::Instant::now();
                    let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                    let team: Vec<u32> = world.roster.team.iter().copied().filter(|id| *id != 0).collect();
                    for avatar_id in team {
                        if let Ok(report) =
                            combat_authority::assemble_authority_report(world, catalog.as_deref(), avatar_id, None)
                        {
                            let temporary_hp = c
                                .weapon_effects
                                .server_hp_ratio(&world.roster, avatar_id, now)
                                .map_or(0., |ratio| report.base_hp * ratio);
                            let maximum = (report.final_hp + temporary_hp) as f32;
                            if !(maximum.is_finite() && maximum > 0.0) {
                                continue;
                            }
                            let current = maximum * fraction;
                            world.avatar_hp.insert(avatar_id, current);
                            world.avatar_hp_at.remove(&(avatar_id, runtime_rules().wrio_skill_e));
                            world
                                .avatar_hp_at
                                .remove(&(avatar_id, runtime_rules().wrio_skill_extra));
                            out.push(Event::AvatarHpChanged {
                                avatar_id,
                                current,
                                maximum,
                            });
                        }
                    }
                    let mut messages = Vec::with_capacity(2);
                    if let Some(m) = world.chat.append(true, text.to_owned()) {
                        messages.push(m);
                    }
                    if let Some(m) = world.chat.append(false, "true".into()) {
                        messages.push(m);
                    }
                    out.push(Event::ChatReply {
                        inventory_changed: false,
                        roster_changed: false,
                        messages,
                        monsters: Vec::new(),
                        gadgets: Vec::new(),
                        removed: Vec::new(),
                        killed: false,
                    });
                    return Ok(());
                }
                if matches!(
                    astralia_core::command::parse(text),
                    Ok(astralia_core::command::Parsed::Aq { .. })
                ) && c.enter_token == u32::MAX
                {
                    return Err(RuntimeError::Invariant);
                }
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                world.chat.catalog = catalog;
                world.chat.weapons = weapons;
                world.chat.initial_avatar = initial_avatar;
                let event = world.command_chat_with_events(*sequence, text, out);
                if matches!(event, Event::ChatTeleport { .. })
                    && let Some(token) = c.enter_token.checked_add(1)
                {
                    let mut session = c.session.clone();
                    if session.begin_transfer(token).is_ok() {
                        c.session = session;
                        c.enter_token = token;
                    }
                }
                event
            }
            Command::ChatHistory => c.world.as_ref().ok_or(RuntimeError::Invariant)?.chat.history(),
            Command::ChatContact => Event::ChatContact,
            Command::ChatRead { index, sequence } => Event::ChatRead {
                index: *index,
                sequence: *sequence,
            },
            Command::MapStateRequest {
                scene,
                belong_uid,
                relogin,
                kind,
            } => Event::MapStateRequested {
                scene: *scene,
                belong_uid: *belong_uid,
                relogin: *relogin,
                kind: *kind,
            },
            Command::PassViewed { schedule } => Event::PassViewed { schedule: *schedule },
            Command::EventInfoRequest { schedules } => Event::EventInfoRequested {
                schedules: schedules.clone(),
            },
            Command::FeatureStateRequest { key, requested } => Event::FeatureStateRequested {
                key: *key,
                requested: *requested,
            },
            Command::OrnamentQuery { group } => Event::OrnamentQueried { group: *group },
            Command::OrnamentSelect { .. } => {
                return Err(RuntimeError::Session(astralia_core::session::Rejection::State));
            }
            Command::NpcTalk {
                npc_entity_id,
                entity_id,
                talk_id,
            } => Event::NpcTalkFinished {
                npc_entity_id: *npc_entity_id,
                entity_id: *entity_id,
                talk_id: *talk_id,
            },
            Command::TpsWear { avatar, guids } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let snapshot = world.presentation_snapshot().ok_or(RuntimeError::Invariant)?;
                let initial = initial_avatar;
                let avatars = c
                    .avatar_catalog
                    .as_deref()
                    .or_else(|| astralia_protocol::resource::catalogs::cached_avatars().map(Arc::as_ref))
                    .ok_or(RuntimeError::Invariant)?;
                let avatar_valid = avatar_id_from_guid(*avatar, snapshot.player.0, initial)
                    .is_some_and(|id| avatars.get(id).is_some() && snapshot.roster.owns_avatar(id, initial));
                let catalog = astralia_protocol::resource::tps::catalog().ok_or(RuntimeError::Invariant)?;
                let owned: Vec<u32> = catalog.weapons.iter().map(|w| w.id).collect();
                let loadout = catalog.resolve_loadout(snapshot.player.0, guids, &owned);
                let weapon_pool = astralia_protocol::resource::snezhnaya_content::range()
                    .is_some_and(|r| r.has_weapons(&snapshot.roster, snapshot.scene_id));
                let valid = avatar_valid && weapon_pool && loadout.is_some();
                if let Some(ids) = loadout.filter(|_| valid) {
                    let owner =
                        avatar_id_from_guid(*avatar, snapshot.player.0, initial).ok_or(RuntimeError::Invariant)?;
                    world.set_tps_loadout(owner, &ids);
                } else {
                }
                Event::TpsWorn {
                    avatar: *avatar,
                    guids: guids.clone(),
                    retcode: if valid { 0 } else { 1 },
                }
            }
            Command::Synthesize {
                recipe,
                avatar,
                count,
                inputs,
                output,
            } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let result = world.exchange_materials(inputs, *output);
                Event::Synthesized {
                    recipe: *recipe,
                    avatar: *avatar,
                    count: *count,
                    inputs: inputs.clone(),
                    output: *output,
                    result,
                }
            }
            Command::TpsCraft { weapon, accessory } => {
                let world = c.world.as_ref().ok_or(RuntimeError::Invariant)?;
                let valid = world.roster.materials.iter().any(|&(id, n)| {
                    astralia_protocol::resource::snezhnaya_content::range().is_some_and(|r| r.glasses == id)
                        && n > 0
                }) && astralia_protocol::resource::tps::accessories().iter().any(|a| {
                    a.id == *accessory
                        && *weapon == astralia_protocol::resource::tps::guid(world.player.0, a.tps_weapon_id)
                });
                Event::TpsCrafted {
                    weapon: *weapon,
                    accessory: *accessory,
                    retcode: if valid { 0 } else { 1 },
                }
            }
            Command::TpsMercenaryStart {
                level,
                equips,
                factors,
                restart,
            } => {
                use astralia_protocol::resource::snezhnaya_content as snez;
                let destination = snez::challenge(*level);
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let weapon_catalog = astralia_protocol::resource::tps::catalog().ok_or(RuntimeError::Invariant)?;
                let in_origin = if *restart {
                    world.tps_scene.level == *level && destination.is_some_and(|d| d.scene == world.scene_id())
                } else {
                    snez::is_range(world.scene_id())
                };
                let proposed = in_origin
                    .then(|| {
                        let weapon_pool: Vec<_> = weapon_catalog.weapons.iter().map(|w| w.id).collect();
                        weapon_catalog.resolve_loadout(world.player.0, equips, &weapon_pool)
                    })
                    .flatten();
                if !in_origin
                    || destination.is_none()
                    || proposed.is_none()
                    || destination.is_some_and(|d| {
                        factors
                            .iter()
                            .enumerate()
                            .any(|(i, f)| !d.factors.contains(f) || factors[..i].contains(f))
                    })
                {
                    Event::TpsMercenaryStarted {
                        level: *level,
                        equips: equips.clone(),
                        factors: factors.clone(),
                        restart: *restart,
                        retcode: 1,
                    }
                } else {
                    let destination = destination.unwrap();
                    let token = c.enter_token.checked_add(1).ok_or(RuntimeError::Invariant)?;
                    let mut session = c.session.clone();
                    session.begin_transfer(token).map_err(RuntimeError::Session)?;
                    let [x, y, z] = destination.position;
                    let [rx, ry, rz] = destination.rotation;
                    if !world.transfer(astralia_core::domain::TransferPoint {
                        scene: destination.scene,
                        point: destination.point,
                        position: astralia_core::Vec3 { x, y, z },
                        rotation: astralia_core::Vec3 { x: rx, y: ry, z: rz },
                    }) {
                        return Err(RuntimeError::Invariant);
                    }
                    if let Some(ids) = proposed.filter(|ids| !ids.is_empty()) {
                        world.set_tps_trial_loadout(world.roster.selected, &ids);
                    }
                    world.tps_scene.targets.clear();
                    world.tps_scene.level = *level;
                    world.tps_scene.factors = factors.clone();
                    world.tps_scene.spawned = false;
                    c.session = session;
                    c.enter_token = token;
                    out.push(Event::TpsMercenaryStarted {
                        level: *level,
                        equips: equips.clone(),
                        factors: factors.clone(),
                        restart: *restart,
                        retcode: 0,
                    });
                    Event::ChatTeleport {
                        scene: destination.scene,
                        cross_scene: true,
                        dungeon_id: destination.dungeon,
                        tags: None,
                        messages: Vec::new(),
                    }
                }
            }
            Command::TpsTrainingControl { entity, option } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let valid = astralia_protocol::resource::snezhnaya_content::is_range(world.scene_id())
                    && world.tps_scene.spawned
                    && *entity == 0x27fe1007
                    && matches!(*option, 765 | 770 | 1572);
                if valid {
                    let had_targets = !world.tps_scene.targets.is_empty();
                    if *option == 770 {
                        if had_targets {
                            out.push(Event::TpsTrainingTargets { visible: false });
                        }
                        world.tps_scene.targets.clear();
                    } else {
                        world.tps_scene.initialize_targets();
                        if had_targets {
                            for (&entity, (_, maximum, _)) in &world.tps_scene.targets {
                                out.push(Event::TpsTargetHealth {
                                    entity,
                                    current: *maximum,
                                    maximum: *maximum,
                                });
                            }
                        } else {
                            out.push(Event::TpsTrainingTargets { visible: true });
                        }
                        out.push(Event::TpsRefill);
                    }
                }
                Event::TpsTrainingControlResult {
                    entity: *entity,
                    option: *option,
                    retcode: if valid { 0 } else { 806 },
                }
            }
            Command::TpsAmmunitionUsed => {
                let world = c.world.as_ref().ok_or(RuntimeError::Invariant)?;
                if world.tps_scene.return_roster.is_some() {
                    out.push(Event::TpsRefill);
                }
                return Ok(());
            }
            Command::TpsTargetHit { entity, damage } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                if astralia_protocol::resource::snezhnaya_content::is_range(world.scene_id())
                    && world.tps_scene.spawned
                {
                    world
                        .tps_scene
                        .hit_target(*entity, *damage, std::time::Instant::now(), out);
                }
                return Ok(());
            }
            Command::TpsDungeonExit => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                if world.tps_scene.return_to.is_none()
                    && !astralia_protocol::resource::snezhnaya_content::is_range(world.scene_id())
                {
                    return Ok(());
                }
                let destination = world.tps_scene.return_to.ok_or(RuntimeError::Invariant)?;
                let token = c.enter_token.checked_add(1).ok_or(RuntimeError::Invariant)?;
                let mut session = c.session.clone();
                session.begin_transfer(token).map_err(RuntimeError::Session)?;
                if let Some(roster) = world.tps_scene.return_roster.take() {
                    world.roster = roster;
                }
                if let Some(entity) = world.tps_scene.return_entity {
                    world.entity_id = entity;
                }
                let train = world.tps_scene.return_train.take();
                world.tps_scene = Default::default();
                world.tps_scene.return_train = train;
                world.tps_scene.restore_train = true;
                let cross_scene = world.scene_id() != destination.scene;
                if !world.transfer(destination) {
                    return Err(RuntimeError::Invariant);
                }
                c.session = session;
                c.enter_token = token;
                out.push(Event::TpsRosterUpdated);
                Event::ChatTeleport {
                    scene: destination.scene,
                    cross_scene,
                    dungeon_id: 0,
                    tags: None,
                    messages: Vec::new(),
                }
            }
            Command::ShootingRangeEnter { .. } => {
                let (destination, avatar, entity) = range_entry.ok_or(RuntimeError::Invariant)?;
                let [x, y, z] = destination.position;
                let [rx, ry, rz] = destination.rotation;
                let token = c.enter_token.checked_add(1).ok_or(RuntimeError::Invariant)?;
                let mut session = c.session.clone();
                session.begin_transfer(token).map_err(RuntimeError::Session)?;
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let cross_scene = world.scene_id() != destination.scene;
                if world.tps_scene.return_to.is_none() {
                    let before = world.presentation_snapshot().ok_or(RuntimeError::Invariant)?;
                    world.tps_scene.return_to = Some(astralia_core::domain::TransferPoint {
                        scene: before.scene_id,
                        point: 0,
                        position: before.position,
                        rotation: before.rotation,
                    });
                    world.tps_scene.return_roster = Some(before.roster);
                    world.tps_scene.return_entity = Some(world.entity_id);
                    world.tps_scene.return_train = world.last_train.clone();
                }

                let mut owned = world.roster.owned_avatars.to_vec();
                owned.push(avatar);
                owned.sort_unstable();
                owned.dedup();
                world.roster.owned_avatars = owned.into();
                world
                    .set_team([avatar, 0, 0, 0], avatar)
                    .map_err(RuntimeError::Movement)?;
                if let Some(entity) = entity {
                    world.entity_id = entity;
                }
                if !world
                    .roster
                    .equipment
                    .iter()
                    .any(|e| e.avatar == avatar && (100..103).contains(&e.slot))
                {
                    world.set_tps_trial_loadout(avatar, &[destination.initial_weapon]);
                }
                if world.roster.materials.iter().any(|(id, n)| {
                    astralia_protocol::resource::snezhnaya_content::range().is_some_and(|r| r.glasses == *id)
                        && *n > 0
                }) {
                    world.roster.glasses_equipped = true;
                }
                world.tps_scene.level = 0;
                world.tps_scene.factors.clear();
                world.tps_scene.spawned = false;
                if !world.transfer(astralia_core::domain::TransferPoint {
                    scene: destination.scene,
                    point: destination.point,
                    position: astralia_core::Vec3 { x, y, z },
                    rotation: astralia_core::Vec3 { x: rx, y: ry, z: rz },
                }) {
                    return Err(RuntimeError::Invariant);
                }
                c.session = session;
                c.enter_token = token;
                out.push(Event::TpsRosterUpdated);
                Event::ChatTeleport {
                    scene: destination.scene,
                    cross_scene,
                    dungeon_id: destination.dungeon,
                    tags: None,
                    messages: Vec::new(),
                }
            }
            Command::TrainCall {
                path,
                curves,
                curve,
                point,
                progress,
            } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let position = world.position().ok_or(RuntimeError::Invariant)?;
                let checkpoint = world.presentation_snapshot().ok_or(RuntimeError::Invariant)?;
                let known = astralia_protocol::resource::snezhnaya_content::content()
                    .is_some_and(|catalog| curves.iter().all(|id| catalog.train_curves.binary_search(id).is_ok()));
                let allowed = known
                    && world.scene_id() == crate::settings::current().spawn.scene
                    && checkpoint.roster.materials.iter().any(|&(id, n)| {
                        astralia_protocol::resource::snezhnaya_content::range().is_some_and(|r| r.glasses == id)
                            && n > 0
                    });
                let replaced = world.train_present;
                if allowed {
                    world.train_present = true;
                    world.last_train = Some((path.clone(), *point, false));
                    let journey = curves
                        .last()
                        .filter(|last| **last == *curve)
                        .and_then(|_| astralia_protocol::resource::train_arrivals::get(*curve))
                        .and_then(|c| c.journey(*point, *progress, position));
                    world.schedule_train(path.clone(), journey, std::time::Instant::now());
                }
                Event::TrainCalled {
                    path: path.clone(),
                    position,
                    replaced,
                    retcode: if allowed { 0 } else { 1 },
                }
            }
            Command::WorldAreaEnter { kind, area } => {
                let world = c.world.as_ref().ok_or(RuntimeError::Invariant)?;
                Event::WorldAreaEntered {
                    kind: *kind,
                    area: *area,
                    retcode: if astralia_protocol::resource::world_areas::contains(world.scene_id(), *kind, *area)
                    {
                        0
                    } else {
                        1
                    },
                }
            }
            Command::WidgetSlot { material, detach, tags } => c
                .world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .set_graeae_slot(*material, *detach, tags.clone()),
            Command::RegionalLegends { ids } => Event::RegionalLegends { ids: ids.clone() },
            Command::ShopRequest { shop_type } => Event::ShopRequested { shop_type: *shop_type },
            Command::GachaInfoRequest => {
                if let Some(world) = c.world.as_mut() {
                    world.gacha_banner_ready =
                        Some(std::time::Instant::now() + std::time::Duration::from_millis(750));
                }
                Event::GachaInfoRequested
            }
            Command::DoGacha {
                schedule_id,
                gacha_type,
                times,
                random,
                ..
            } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                world.chat.weapons = weapons;
                world.chat.initial_avatar = initial_avatar;
                world.gacha_banner_ready = Some(std::time::Instant::now() + std::time::Duration::from_millis(750));
                let event = world.do_gacha_with_catalog(
                    *schedule_id,
                    *gacha_type,
                    *times,
                    *random,
                    c.wish_offers.as_deref(),
                );
                if let Event::DoGachaDone {
                    retcode: _, rewards: _, ..
                } = &event
                {}
                event
            }
            Command::GachaWish {
                schedule_id,
                gacha_type,
                ..
            } => Event::GachaWishDone {
                schedule_id: *schedule_id,
                gacha_type: *gacha_type,
                retcode: 1403,
            },
            Command::GatherPlacement {
                instance,
                gadget,
                finish,
            } => c
                .world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .gather_placement(*instance, *gadget, *finish),
            Command::PlacementElementalGadgetLua { instance, params } => c
                .world
                .as_mut()
                .ok_or(RuntimeError::Invariant)?
                .execute_placement_elemental_gadget_lua(*instance, *params),
            Command::SelectWorktopOption { instance, option_id } => {
                let events = c
                    .world
                    .as_mut()
                    .ok_or(RuntimeError::Invariant)?
                    .interact_daily_gadget(*instance, *option_id);
                out.extend(events);
                return Ok(());
            }
            Command::StartTraining(target) => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let _ = world.start_training(*target, std::time::Instant::now(), out);
                return Ok(());
            }
            Command::StopTraining { scene } => {
                c.world.as_mut().ok_or(RuntimeError::Invariant)?.stop_training(
                    *scene,
                    std::time::Instant::now(),
                    out,
                );
                return Ok(());
            }
            Command::ReclaimIce {
                scene,
                origin,
                placed,
                field,
            } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                let accepted = if world.scene_id() == *scene {
                    world.reclaim_field_ice(field, std::time::Instant::now())
                } else {
                    Vec::new()
                };
                out.push(Event::IceReclaimed {
                    scene: *scene,
                    origin: *origin,
                    placed: placed.clone(),
                    requested_field: field.clone(),
                    field: accepted,
                });
                world.publish_field_drops(out);
                world.publish_placement_chest_unlocks(out);
                return Ok(());
            }
            Command::PlacementNativeDeath { instance } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                if let Some(event) = world.confirm_native_placement_break(*instance, std::time::Instant::now()) {
                    out.push(event);
                    world.publish_field_drops(out);
                }
                return Ok(());
            }
            Command::ReleaseFieldBoss { instance } => {
                c.world
                    .as_mut()
                    .ok_or(RuntimeError::Invariant)?
                    .release_field_boss(*instance, out);
                return Ok(());
            }
            Command::GrantMaterial { .. } | Command::SyncMaterialBalances { .. } => {
                return Err(RuntimeError::Invariant);
            }
            Command::Ping { client_time, sequence } => Event::Pong {
                client_time: *client_time,
                sequence: *sequence,
            },
            Command::CurrentPing { client_time, sequence } => Event::CurrentPong {
                client_time: *client_time,
                sequence: *sequence,
            },
            Command::Login { .. } => Event::LoginAccepted {
                player: c.world.as_ref().ok_or(RuntimeError::Invariant)?.player,
                scene_id: c.world.as_ref().ok_or(RuntimeError::Invariant)?.scene_id(),
                token: c.enter_token,
            },
            Command::SceneReady { .. } => Event::SceneReady {
                scene_id: c.world.as_ref().ok_or(RuntimeError::Invariant)?.scene_id(),
                token: c.enter_token,
            },
            Command::SceneInit { .. } => Event::SceneInit {
                token: c.enter_token,
                entity_id: c.world.as_ref().ok_or(RuntimeError::Invariant)?.entity_id,
            },
            Command::SceneDone { .. } => Event::SceneDone { token: c.enter_token },
            Command::ScenePost { .. } => Event::ScenePost { token: c.enter_token },
            Command::Move { .. } => {
                let world = c.world.as_mut().ok_or(RuntimeError::Invariant)?;
                if astralia_protocol::resource::stamina::rules()
                    .is_some_and(|r| world.roster.selected == r.anastasya.avatar)
                {
                    world.stamina.use_native_dash_entries();
                }
                let event = world.apply_movement(command).map_err(RuntimeError::Movement)?;
                event
            }
            _ => return Err(RuntimeError::Invariant),
        };
        if let Some(world) = c.world.as_mut() {
            world.flush_mitya_stop(out);
        }
        let resumed_health = match (&event, command, c.world.as_ref()) {
            (Event::ChatReply { monsters, .. }, Command::QuestEncounter { quest, .. }, Some(world))
                if *quest == runtime_rules().opening_battle =>
            {
                monsters.first().and_then(|monster| {
                    let (current, _) = world.spawned_monster_hp(monster.entity_id)?;
                    (current < monster.stats[0]).then_some(Event::MonsterHealthChanged {
                        entity: monster.entity_id,
                        current,
                        maximum: monster.stats[0],
                        killed: false,
                        defeated: None,
                    })
                })
            }
            _ => None,
        };
        out.push(event);
        out.extend(resumed_health);
        if matches!(command, Command::ChatSend { .. }) {
            let batch = &mut out[event_start..];
            let depot_change = batch
                .iter()
                .position(|event| matches!(event, Event::ProtagonistElementChanged));
            let chat_reply = batch.iter().rposition(|event| matches!(event, Event::ChatReply { .. }));
            if let (Some(depot_change), Some(chat_reply)) = (depot_change, chat_reply)
                && depot_change < chat_reply
            {
                batch.swap(depot_change, chat_reply);
            }
        }
        if matches!(command, Command::SceneInit { .. })
            && let Some(world) = c.world.as_mut()
            && world.stygian.start_after_load
        {
            world.preload_stygian_assets(out);
        }
        if matches!(command, Command::SceneInit { .. }) {
            c.damage_auras = Default::default();
            c.weapon_effects.reset_lunar();
            c.periodic_heals.clear();
            c.tugarin = None;
            c.live_elemental = None;
            c.native_reaction_frames.clear();
        }
        if matches!(command, Command::SceneInit { .. })
            && let Some(world) = c.world.as_ref()
            && world.tps_scene.level != 0
        {
            out.push(Event::TpsDungeonContext {
                level: world.tps_scene.level,
                factors: world.tps_scene.factors.clone(),
            });
        }
        if matches!(command, Command::SceneInit { .. }) {
            if let Some(world) = c.world.as_mut() {
                world.clear_avatar_invulnerability();
            }
        }
        if matches!(command, Command::ScenePost { .. }) {
            if let Some(world) = c.world.as_mut()
                && world.tps_scene.restore_train
            {
                world.tps_scene.restore_train = false;
                if world.scene_id() == crate::settings::current().spawn.scene
                    && let Some((path, point, left)) = world.tps_scene.return_train.take()
                {
                    let position = world.position().ok_or(RuntimeError::Invariant)?;
                    world.train_present = true;
                    out.push(Event::TrainCalled {
                        path: path.clone(),
                        position,
                        replaced: false,
                        retcode: 0,
                    });
                    out.push(Event::TrainArrived { path, point, left });
                    world.tps_scene.train_doors_at =
                        Some((std::time::Instant::now() + std::time::Duration::from_millis(750), left));
                }
            }
            if let Some(world) = c.world.as_mut()
                && astralia_protocol::resource::snezhnaya_content::is_range(world.scene_id())
                && !world.tps_scene.spawned
            {
                world.tps_scene.spawned = true;
                world.tps_scene.ammo_refresh_at =
                    Some(std::time::Instant::now() + std::time::Duration::from_millis(750));
                out.push(Event::ShootingRangeReady);
            }
            if let Some(world) = c.world.as_ref()
                && world.stygian.state.active
                && world.stygian.phase == Some(astralia_core::domain::TimedChallengePhase::Prepared)
                && !world.stygian.start_after_load
            {
                out.push(Event::TimedChallengePhase {
                    state: world.stygian.state,
                    phase: astralia_core::domain::TimedChallengePhase::Prepared,
                    remaining_ms: 0,
                    elapsed_seconds: 0,
                    success: false,
                });
            }
        }
        if matches!(
            command,
            Command::TimedChallenge {
                operation: astralia_core::domain::TimedChallengeOperation::Start,
                ..
            }
        ) {
            if out.iter().any(|event| {
                matches!(
                    event,
                    Event::TimedChallenge {
                        operation: astralia_core::domain::TimedChallengeOperation::Start,
                        retcode: 0,
                        ..
                    }
                )
            }) && let Some(world) = c.world.as_mut()
                && !world.stygian.start_after_load
            {
                world.load_stygian_boss(std::time::Instant::now(), out);
            }
        }
        if matches!(command, Command::ScenePost { .. })
            && let Some(world) = c.world.as_mut()
            && world.stygian.start_after_load
        {
            world.stygian.start_after_load = false;
            world.load_stygian_boss(std::time::Instant::now(), out);
        }
        if c.session.state() == astralia_core::session::State::Active
            && matches!(command, Command::ScenePost { .. } | Command::Move { .. })
            && out.len() < MAX_EVENTS
            && let Some(world) = c.world.as_mut()
        {
            if matches!(command, Command::ScenePost { .. }) {
                world.enter_world_placements(out);
            } else {
                world.stream_world_placements(false, out);
            }
        }
        Ok(())
    }
    pub fn tick(&mut self, now: std::time::Instant) -> Result<Vec<Output>, RuntimeError> {
        let mut outputs = Vec::new();
        let initial_avatar = self
            .gameplay
            .as_ref()
            .map_or(runtime_rules().traveler_girl, |g| g.resources.avatar.id);
        let shard = self.shard;
        let local_single_player = self.players.iter().flatten().filter(|p| p.world.is_some()).count() == 1;
        for (local, c) in self.players.iter_mut().enumerate() {
            let Some(c) = c else {
                continue;
            };
            let Some(world) = c.world.as_mut() else {
                continue;
            };
            let slot = shard.global_slot(local);
            let mut events = Vec::new();
            if c.session.state() == astralia_core::session::State::Active {
                world.tick_training(now, &mut events);
                world.expire_avatar_bonds(c.weapon_effects.time(now), &mut events);
                if c.elemental_profile.is_some() {
                    let _ = c.weapon_effects.sync_max_hp(&world.roster, now, &mut events);
                }
                live_environment::tick_corrosion(
                    world,
                    c.avatar_catalog.as_deref(),
                    initial_avatar,
                    now,
                    &mut events,
                );
                live_healing::tick(
                    world,
                    c.avatar_catalog.as_deref(),
                    now,
                    &mut events,
                    &c.artifact_effects,
                );
                c.periodic_heals.tick(
                    world,
                    c.avatar_catalog.as_deref(),
                    now,
                    &mut events,
                    &c.artifact_effects,
                );
                let _ = c.weapon_effects.tick_amber_heal(
                    world,
                    c.avatar_catalog.as_deref(),
                    now,
                    &mut events,
                    &c.artifact_effects,
                );
                barbara::tick(
                    world,
                    c.avatar_catalog.as_deref(),
                    now,
                    &mut events,
                    &c.artifact_effects,
                );
                world.stamina.set_avatar(if world.roster.selected == 0 {
                    initial_avatar
                } else {
                    world.roster.selected
                });
                world.sync_stamina_party(now);
                world.stamina.advance(now);
                if let Some(current) = world.stamina.notification() {
                    events.push(Event::StaminaChanged { current });
                }
            } else {
                world.stamina.suspend(now);
            }
            if local_single_player
                && let Some(snapshot) = world.presentation_snapshot()
                && let Some(map_bridge::WarpRequest {
                    id,
                    mode,
                    position,
                    destination,
                }) = self.map_bridge.poll(
                    snapshot.player.0,
                    world.scene_id(),
                    c.enter_token,
                    c.session.state() == astralia_core::session::State::Active,
                )
            {
                if mode == 0
                    && !world.stygian.state.active
                    && let Some(token) = c.enter_token.checked_add(1)
                {
                    let source_scene = world.scene_id();
                    let mut session = c.session.clone();
                    if session.begin_transfer(token).is_ok() && world.teleport_coords(position, destination) {
                        world.speed = astralia_core::Vec3 { x: 0., y: 0., z: 0. };
                        world.motion_state = 2;
                        c.session = session;
                        c.enter_token = token;
                        self.map_bridge.ack = id;
                        events.push(Event::ChatTeleport {
                            scene: world.scene_id(),
                            cross_scene: source_scene != world.scene_id(),
                            dungeon_id: 0,
                            tags: None,
                            messages: Vec::new(),
                        });
                    }
                } else if mode == 1
                    && (position.x - snapshot.position.x).abs() < 1.0
                    && (position.z - snapshot.position.z).abs() < 1.0
                    && world.teleport_coords(position, None)
                {
                    self.map_bridge.ack = id;
                }
            }
            if world.gacha_banner_ready.is_some_and(|ready| now >= ready) {
                world.gacha_banner_ready = None;
                events.push(Event::GachaBannerReady);
            }
            if let Some((deadline, left)) = world.tps_scene.train_doors_at
                && now >= deadline
            {
                world.tps_scene.train_doors_at = None;
                events.push(Event::TrainDoorsOpened { left });
            }
            if astralia_protocol::resource::snezhnaya_content::is_range(world.scene_id()) {
                world.tps_scene.tick(now, &mut events);
            }
            world.tick_train(now, &mut events);
            let before_stygian = world.stygian.phase;
            world.tick_stygian(now, &mut events);
            if let Some(countdown) = events.iter().position(|event| {
                matches!(
                    event,
                    Event::TimedChallengePhase {
                        phase: astralia_core::domain::TimedChallengePhase::Countdown,
                        ..
                    }
                )
            }) {
                let mut healed = Vec::new();
                world.clear_stygian_combat_state(now, &mut healed);
                c.damage_auras = Default::default();
                c.weapon_effects = Default::default();
                c.artifact_effects = Default::default();
                c.periodic_heals.clear();
                c.tugarin = None;
                c.weapon_effects.synchronize(&world.roster);
                c.live_elemental = None;
                c.native_reaction_frames.clear();
                for avatar in world.roster.team.into_iter().filter(|&avatar| avatar != 0) {
                    if let Ok(report) = combat_authority::assemble_authority_report(
                        world,
                        c.avatar_catalog.as_deref(),
                        avatar,
                        None,
                    ) {
                        let maximum = report.final_hp as f32;
                        world.avatar_hp.insert(avatar, maximum);
                        healed.push(Event::AvatarHpChanged {
                            avatar_id: avatar,
                            current: maximum,
                            maximum,
                        });
                    }
                }
                events.splice(countdown..countdown, healed);
            }
            let finished = world.stygian.state.active
                && before_stygian != world.stygian.phase
                && world.stygian.phase == Some(astralia_core::domain::TimedChallengePhase::Finished);
            if finished {
                world.clear_avatar_invulnerability();
            }
            world.tick_mitya_mode(now, &mut events);
            if c.session.state() == astralia_core::session::State::Active
                || world.metatron_quest_presentation().is_none()
            {
                if let Some((hp, energy)) = world.metatron_party_recovery(now) {
                    for avatar in world.roster.team.into_iter().filter(|&id| id != 0) {
                        if let Ok(report) = combat_authority::assemble_authority_report(
                            world,
                            c.avatar_catalog.as_deref(),
                            avatar,
                            None,
                        ) && let Some((current, maximum)) = world.avatar_hp_heal(
                            avatar,
                            astralia_protocol::resource::ability_hash("UNIQUE_Monster_Metatron_S03_Buff"),
                            report.final_hp as f32,
                            hp,
                            now,
                            std::time::Duration::ZERO,
                        ) {
                            events.push(Event::AvatarHpChanged {
                                avatar_id: avatar,
                                current,
                                maximum,
                            });
                        }
                    }
                    events.push(Event::QuestPartyEnergy { amount: energy });
                }
                while let Some(effect) = world.next_metatron_death_hp_effect(now) {
                    for avatar in world.roster.team.into_iter().filter(|&avatar| avatar != 0) {
                        if let Ok(report) = combat_authority::assemble_authority_report(
                            world,
                            c.avatar_catalog.as_deref(),
                            avatar,
                            None,
                        ) {
                            events.extend(world.apply_metatron_death_hp(avatar, report.final_hp as f32, effect));
                        }
                    }
                }
                world.tick_monster_gadgets(now, &mut events);
            }
            world.drain_mirror_restores(now, world.entity_id, &mut events);
            world.expire_placement_appearances(now, &mut events);
            world.publish_placement_chest_unlocks(&mut events);
            if events
                .iter()
                .any(|event| matches!(event, Event::AvatarHpChanged { current, .. } if *current <= 0.))
            {
                live_environment::select_living_reserve(world, &mut events);
            }
            if events.is_empty() {
                continue;
            }
            let view = Some(WorldView::capture(world, c.enter_token)?);
            for event in events {
                outputs.push(Output {
                    session: SessionKey {
                        slot,
                        generation: c.generation,
                    },
                    client_sequence: 0,
                    event,
                    view: view.clone(),
                });
            }
            if finished && self.stygian_preparation_team_lock {
                let entity = c.avatar_catalog.as_ref().map_or_else(
                    || self.gameplay.as_ref().and_then(|g| g.avatar_entity(initial_avatar)),
                    |catalog| catalog.entity_id(initial_avatar, initial_avatar),
                );
                let Some(entity) = entity else {
                    continue;
                };
                let previous_entity = world.entity_id;
                world
                    .set_team([initial_avatar, 0, 0, 0], initial_avatar)
                    .map_err(RuntimeError::Movement)?;
                world.entity_id = entity;
                if world.avatar_is_defeated(initial_avatar) {
                    world.avatar_hp.remove(&initial_avatar);
                }
                outputs.push(Output {
                    session: SessionKey {
                        slot,
                        generation: c.generation,
                    },
                    client_sequence: 0,
                    event: Event::TeamSetup {
                        previous_entity,
                        speed: world.speed,
                        motion_state: world.motion_state,
                        team: world.roster.current_team,
                        accepted: true,
                    },
                    view: Some(WorldView::capture(world, c.enter_token)?),
                });
            }
        }
        Ok(outputs)
    }
    pub fn position(&mut self, key: SessionKey) -> Option<astralia_core::Vec3> {
        self.context(key).ok()?.world.as_ref()?.position()
    }
}
pub const GAMEPLAY_TICK_INTERVAL: std::time::Duration = std::time::Duration::from_millis(50);

pub fn run(
    mut worker: Worker,
    mut inbox: mpsc::Receiver<Input>,
    output: mpsc::Sender<Output>,
) -> Result<(), RuntimeError> {
    let mut events = Vec::with_capacity(MAX_EVENTS);
    while let Some(input) = inbox.blocking_recv() {
        match input {
            Input::Tick(now) => {
                for item in worker.tick(now)? {
                    if let Event::TimedChallengePhase {
                        state: _,
                        phase: _,
                        success: _,
                        ..
                    } = &item.event
                    {}
                    if output.blocking_send(item).is_err() {
                        return Ok(());
                    }
                }
            }
            Input::PrepareCheckpoint { session, reply } => {
                if !worker.owns(session) {
                    let _ = reply.send(Err(RuntimeError::Stale));
                    continue;
                }
                if !reply.is_closed()
                    && let Err(Ok(Some(issued))) = reply.send(worker.prepare_checkpoint(session))
                {
                    worker.cancel_checkpoint(session, issued)?;
                }
            }
            Input::CommitCheckpoint {
                session,
                issued,
                committed_revision,
                reply,
            } => {
                if !worker.owns(session) {
                    let _ = reply.send(Err(RuntimeError::Stale));
                    continue;
                }
                let _ = reply.send(worker.commit_checkpoint(session, issued, committed_revision));
            }
            Input::CancelCheckpoint { session, issued, reply } => {
                if !worker.owns(session) {
                    let _ = reply.send(Err(RuntimeError::Stale));
                    continue;
                }
                let _ = reply.send(worker.cancel_checkpoint(session, issued));
            }
            Input::Connected(key) => {
                let _ = worker.connect(key);
            }
            Input::Disconnected(key) => {
                let _ = worker.disconnect(key);
            }
            Input::Authenticated {
                session,
                player,
                enter_token,
            } => {
                if !worker.owns(session) {
                    continue;
                }
                let _ = worker.authenticate(session, player, enter_token);
            }
            Input::Restore {
                session,
                snapshot,
                enter_token,
                profile_scene,
                recover_to_start,
                reply,
            } => {
                if !worker.owns(session) {
                    let _ = reply.send(Err(RuntimeError::Stale));
                    continue;
                }
                if reply.is_closed() {
                    continue;
                }
                let result = worker
                    .restore_with_profile_scene(session, snapshot, enter_token, profile_scene, recover_to_start)
                    .and_then(|()| worker.snapshot(session)?.ok_or(RuntimeError::Invariant));
                let admitted = result.is_ok();
                if reply.send(result).is_err() && admitted {
                    let _ = worker.detach(session);
                }
            }
            Input::ConfigureSessionResources {
                elemental_profile,
                session,
                resolve,
                resolve_point,
                monsters,
                avatars,
                weapons,
                wish_offers,
                placements,
                artifacts,
            } => {
                if !worker.owns(session) {
                    continue;
                }
                if let Err(_) = worker.configure_session_resources(
                    session,
                    resolve,
                    resolve_point,
                    monsters,
                    avatars,
                    weapons,
                    artifacts,
                ) {
                } else if let Ok(context) = worker.context(session) {
                    context.elemental_profile = Some(elemental_profile);
                    context.wish_offers = Some(wish_offers);
                    if let (Some(world), Some(placements)) = (context.world.as_mut(), placements) {
                        world.bind_world_placements(placements);
                    }
                }
            }
            Input::DailyEncounters { session, encounters } => {
                events.clear();
                if let Ok(context) = worker.context(session)
                    && let Some(world) = context.world.as_mut()
                {
                    world.sync_daily_encounters(&encounters, &mut events);
                }
                for event in events.drain(..) {
                    if output
                        .blocking_send(Output {
                            session,
                            client_sequence: 0,
                            event,
                            view: None,
                        })
                        .is_err()
                    {
                        return Ok(());
                    }
                }
            }
            Input::PlacementContext {
                session,
                scene,
                arrival,
                world_level,
            } => {
                events.clear();
                if let Ok(context) = worker.context(session)
                    && let Some(world) = context.world.as_mut()
                {
                    world.set_placement_context(scene, arrival, world_level, &mut events);
                }
                for event in events.drain(..) {
                    if output
                        .blocking_send(Output {
                            session,
                            client_sequence: 0,
                            event,
                            view: None,
                        })
                        .is_err()
                    {
                        return Ok(());
                    }
                }
            }
            Input::Command {
                session,
                client_sequence,
                command,
                credit: _credit,
            } => {
                if !worker.owns(session) {
                    continue;
                }
                events.clear();

                let result = worker.handle(session, &command, &mut events);

                if let Err(_) = result {
                    events.clear();
                    continue;
                }
                if let Some(world) = worker.context(session)?.world.as_mut() {
                    let mut defeats = Vec::new();
                    for event in &events {
                        match event {
                            Event::MonsterHealthChanged {
                                entity, killed: true, ..
                            } => {
                                defeats.extend(world.take_daily_monster_defeat(*entity));
                            }
                            Event::PlacementGadgetDamaged { instance, current, .. } if *current == 0.0 => {
                                defeats.extend(world.take_daily_gadget_defeat(*instance));
                            }
                            _ => {}
                        }
                    }
                    events.extend(defeats);
                }
                let view = if events.iter().all(|e| {
                    matches!(
                        e,
                        Event::Moved { .. }
                            | Event::Pong { .. }
                            | Event::CurrentPong { .. }
                            | Event::WorldPlacements { .. }
                    )
                }) {
                    None
                } else {
                    worker.view(session)?
                };
                for event in events.drain(..) {
                    if output
                        .blocking_send(Output {
                            session,
                            client_sequence,
                            event,
                            view: view.clone(),
                        })
                        .is_err()
                    {
                        return Ok(());
                    }
                }
            }
            Input::Freeze { session, reply } => {
                if !worker.owns(session) {
                    let _ = reply.send(Err(RuntimeError::Stale));
                    continue;
                }
                if !reply.is_closed() {
                    let _ = reply.send(worker.freeze(session));
                }
            }
            Input::Release {
                session,
                committed_revision,
                reply,
            } => {
                if !worker.owns(session) {
                    let _ = reply.send(Err(RuntimeError::Stale));
                    continue;
                }
                let _ = reply.send(worker.release(session, committed_revision));
            }
            Input::Shutdown => return Ok(()),
        }
    }
    Ok(())
}
