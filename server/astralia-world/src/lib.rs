pub mod runtime;
pub mod script;
pub mod world;
pub mod settings {
    use std::sync::OnceLock;
    #[derive(serde::Deserialize)]
    pub struct Runtime {
        #[serde(skip)]
        pub spawn: Spawn,
        pub lobby_host: u32,
        pub piece_base: u32,
        pub victory_fx: u32,
        pub red_sign: u32,
        pub blue_sign: u32,
        pub gallery: u32,
        pub progress: u32,
        pub editor_scene: u32,
        pub bullet_group: u32,
        pub widget_embryo: u32,
        pub override_hash: u32,
        pub trial_embryo: u32,
        pub trial_target: u32,
        pub name_card: u32,
        pub frame: u32,
        pub base_frame: u32,
        pub widget_gadget: u32,
        pub pickaxe: u32,
        pub core_stop: u32,
        pub core_start: u32,
        pub ice_node: u32,
        pub worktop: u32,
        pub battle_reset: u32,
        pub wolf_main_call: u32,
        pub wolf_copy_call: u32,
        pub revive_call: u32,
        pub spine_call: u32,
        pub star_call: u32,
        pub dungeon_point: u32,
        pub ores: Vec<(u32, (u32, u32))>,
        pub salvage: Vec<(u32, u32)>,
        pub death_steps: Vec<(u64, f32)>,
        pub quest_rooms: Rooms,
        pub mare_scene: u32,
        pub transfer_scenes: Vec<u32>,
        pub arrival_scene: u32,
        pub bullet_config: u32,
        pub stage_gadget_redirect: [u32; 2],

        pub arena_step_1: u32,
        pub arena_step_11: u32,
        pub arena_step_12: u32,
        pub arena_step_13: u32,
        pub arena_step_16: u32,
        pub arena_step_20: u32,
        pub arena_step_24: u32,
        pub arena_step_25: u32,
        pub arena_step_26: u32,
        pub arena_step_27: u32,
        pub arena_step_3: u32,
        pub arena_step_4: u32,
        pub arena_step_5: u32,
        pub arrival_step_12: u32,
        pub arrival_step_14: u32,
        pub arrival_step_18: u32,
        pub arrival_step_19: u32,
        pub arrival_step_20: u32,
        pub big_cube: u32,
        pub chimera_starlutra_01: u32,
        pub chimera_starlutra_01_last: u32,
        pub cicin_ice_01: u32,
        pub companion: u32,
        pub dungeon_step_10: u32,
        pub dungeon_step_11: u32,
        pub dungeon_step_2: u32,
        pub dungeon_step_6: u32,
        pub dungeon_step_7: u32,
        pub dungeon_step_9: u32,
        pub fatuus_mage_ice_01: u32,
        pub final_battle: u32,
        pub finale_weapon: u32,
        pub kairagi_rush_atk_bullet: u32,
        pub kairagi_rush_atk_bullet_fire: u32,
        pub litolestes_spine: u32,
        pub magbeast_steppenwolf_02_ice: u32,
        pub magbeast_steppenwolf_02_wind: u32,
        pub metatron_s01: u32,
        pub metatron_s01_echo: u32,
        pub metatron_s01_eonothem_area_atk: u32,
        pub metatron_s01_eonothem_cube01: u32,
        pub metatron_s01_eonothem_cube02: u32,
        pub metatron_s01_eonothem_cube_array: u32,
        pub metatron_s01_flower: u32,
        pub metatron_s01_hour_glass: u32,
        pub metatron_s01_revive_buff: u32,
        pub metatron_s01_underling03: u32,
        pub metatron_s03: u32,
        pub metatron_s03_barrier: u32,
        pub metatron_s03_center_anchor: u32,
        pub metatron_s03_constrain_sting01: u32,
        pub metatron_s03_constrain_sting03: u32,
        pub metatron_s03_echo: u32,
        pub metatron_s03_starry_night_avatar_shield: u32,
        pub metatron_s03_sting: u32,
        pub opening_battle: u32,
        pub ornament_skill: u32,
        pub passage_step_4: u32,
        pub passage_step_5: u32,
        pub passage_step_9: u32,
        pub player_bullet: u32,
        pub player_shoot_direction: u32,
        pub prop_metatron_bullet_manager: u32,
        pub prop_metatron_special_bullet_spawn: u32,
        pub samurai_kairagi: u32,
        pub samurai_kairagi_legend_shadow_ghost_attack_plus: u32,
        pub samurai_legend_blade_wave: u32,
        pub snegurochka_contessa_02: u32,
        pub space_cube_alt: u32,
        pub space_stage_exit: u32,
        pub space_stage_orb: u32,
        pub stage_calls: Vec<u32>,
        pub stage_offset: u32,
        pub stage_redirect: [u32; 2],
        pub traveler_boy: u32,
        pub traveler_girl: u32,
        pub volkodlak_arctichare_02: u32,
        pub volkodlak_beaver_02: u32,
        pub volkodlak_sheepdog_02: u32,
        pub watcher_01: u32,
        pub watcher_after_image: u32,
        pub watcher_ground_wave: u32,
        pub watcher_time_item: u32,
        pub watcher_tracking_bullet: u32,
        pub wolf_born_calls: Vec<(u32, u32)>,
        pub wolf_heal_config: i32,
        pub wolf_heal_hp_ratio: f32,
        pub wolf_limbo_config: i32,
        pub wolf_limbo_hp_ratio: f32,
        pub wolf_lock_hp_config: i32,
        pub wolf_monster_calls: Vec<(u32, u32, u32)>,
        pub wolf_reset_calls: Vec<u32>,
        pub wolf_shield_config: i32,
        pub wrio_avatar_id: u32,
        pub wrio_buff_cd_flag: u32,
        pub wrio_buff_flag: u32,
        pub wrio_burst_cost_suppress_ms: u64,
        pub wrio_c1_extend_ms: u64,
        pub wrio_e_cost_ratio: f32,
        pub wrio_e_cost_window_ms: u64,
        pub wrio_e_duration_ms: u64,
        pub wrio_extend_cd_flag: u32,
        pub wrio_half_hp: f32,
        pub wrio_heal_ratio_c0: f32,
        pub wrio_heal_ratio_c4: f32,
        pub wrio_heal_window_c0_ms: u64,
        pub wrio_heal_window_c1_ms: u64,
        pub wrio_p3_heal_ratio: f32,
        pub wrio_p3_heal_window_ms: u64,
        pub wrio_skill_e: u32,
        pub wrio_skill_extra: u32,
        pub wrio_skill_q: u32,
        pub wrio_special_cost_suppress_ms: u64,
    }
    #[derive(serde::Deserialize)]
    pub struct Room {
        pub scene: u32,
        pub dungeon: u32,
    }
    #[derive(serde::Deserialize)]
    pub struct Rooms {
        pub early_left: Room,
        pub early_right: Room,
        pub arrival: Room,
        pub passage: Room,
        pub battle: Room,
        pub exit: Room,
    }
    #[derive(Default)]
    pub struct Spawn {
        pub scene: u32,
        position: [f32; 3],
        rotation: [f32; 3],
    }
    impl Spawn {
        pub fn position(&self) -> astralia_core::Vec3 {
            let [x, y, z] = self.position;
            astralia_core::Vec3 { x, y, z }
        }
        pub fn rotation(&self) -> astralia_core::Vec3 {
            let [x, y, z] = self.rotation;
            astralia_core::Vec3 { x, y, z }
        }
    }
    impl Rooms {
        pub fn active(&self, scene: u32) -> Option<u32> {
            [&self.battle, &self.exit]
                .into_iter()
                .find(|r| r.scene == scene)
                .map(|r| r.dungeon)
        }
        pub fn entry(&self, scene: u32) -> Option<u32> {
            self.active(scene).or_else(|| {
                [&self.early_left, &self.early_right]
                    .into_iter()
                    .find(|r| r.scene == scene)
                    .map(|r| r.dungeon)
            })
        }
    }
    pub fn load() -> Option<&'static Runtime> {
        static ACTIVE: OnceLock<Runtime> = OnceLock::new();
        if let Some(data) = ACTIVE.get() {
            return Some(data);
        }
        #[derive(serde::Deserialize)]
        struct Profile {
            source_version: String,
            runtime: Runtime,
        }
        let (bytes, version) = astralia_protocol::combat::read_combat_file("rules.json")?;
        let mut data = serde_json::from_slice::<Profile>(&bytes).ok()?;
        if data.source_version != version {
            return None;
        }
        let pack = astralia_protocol::resource::catalogs::default_resource_pack(version).ok()?;
        data.runtime.spawn = Spawn {
            scene: pack.scene_id,
            position: pack.position,
            rotation: pack.rotation,
        };
        Some(ACTIVE.get_or_init(|| data.runtime))
    }
    pub fn current() -> &'static Runtime {
        load().unwrap()
    }
}
