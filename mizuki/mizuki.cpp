#include "mizuki.hpp"
#include <map>
#include <mutex>
#include <cstdio>
#include <atomic>
#include <set>
#include <cstddef>
#include <windows.h>
#include <algorithm>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <filesystem>
#include <limits>
#include <string>
#include <cstdint>
#include <vector>
#include <commctrl.h>
#include <cwchar>
#include <winhttp.h>
#include <array>
#include <string_view>
#include <nlohmann/json.hpp>
#include <stdexcept>
#include <tlhelp32.h>
#include <bcrypt.h>
#include <windowsx.h>
#include <imm.h>
#include <memory>
#include <sstream>
#include <utility>
#include <cmath>
#include <chrono>

namespace noclip_detail {
using namespace mizuki_runtime;

template <bool flight_value> struct PhysicsOverride {
    bool changed = false;
    void apply(Address object, const Binding &get, const Binding &set) {
        if (boolean(get, object) == flight_value)
            return;
        boolean(set, object, flight_value);
        changed = true;
    }
    void restore(Address object, const Binding &get, const Binding &set) {
        if (changed && boolean(get, object) == flight_value)
            boolean(set, object, !flight_value);
        changed = false;
    }
};
struct SavedCollider {
    Address object, native;
    PhysicsOverride<false> enabled;
};
struct GameActor final : mizuki_noclip::Actor {
    Address entity = 0, transform = 0, transform_native = 0, body = 0, body_native = 0;
    PhysicsOverride<false> gravity;
    PhysicsOverride<true> kinematic;
    std::vector<SavedCollider> saved;
    std::uintptr_t identity() const override { return entity; }
    bool alive() const override {
        return class_name(entity) == binding_types::avatar_lookup_result &&
               native_alive(transform, transform_native) && native_alive(body, body_native);
    }
    static Address resolve_body(Address entity) {
        const auto direct = value<Address>(entity + fields::entity_body);
        if (class_name(direct) == "Rigidbody" && native(direct))
            return direct;
        return value<Address>(movement(entity) + fields::movement_body);
    }
    bool current(Address e) const {
        return e == entity && alive() && transform == value<Address>(e + fields::entity_transform) &&
               body == resolve_body(e);
    }
    bool bind(Address e) {
        entity = e;
        transform = value<Address>(e + fields::entity_transform);
        body = resolve_body(e);
        transform_native = native(transform);
        body_native = native(body);
        return class_name(transform) == "Transform" && class_name(body) == "Rigidbody" && alive();
    }
    bool capture() override {
        gravity = {};
        kinematic = {};
        saved.clear();
        const auto list = colliders(entity);
        if (list.empty())
            return false;
        for (auto c : list)
            saved.push_back({c, native(c), {}});
        return true;
    }
    bool suspend_physics() override {
        if (!alive())
            return false;
        gravity.apply(body, gravity_get, gravity_set);
        kinematic.apply(body, kinematic_get, kinematic_set);
        for (auto &c : saved)
            if (native_alive(c.object, c.native))
                c.enabled.apply(c.object, collider_get, collider_set);
        return true;
    }
    void restore() override {
        if (current(entity) && matches(body_position)) {
            auto final_position = mizuki_runtime::position(transform);
            if (finite(final_position))
                api<void (*)(Address, Vec3 *)>(body_position)(body, &final_position);
        }
        restore_survivors();
    }
    void restore_survivors() override {
        if (native_alive(body, body_native)) {
            kinematic.restore(body, kinematic_get, kinematic_set);
            gravity.restore(body, gravity_get, gravity_set);
        }
        for (auto &c : saved)
            if (native_alive(c.object, c.native))
                c.enabled.restore(c.object, collider_get, collider_set);
        saved.clear();
    }
    mizuki_noclip::Vector position() override {
        const auto v = mizuki_runtime::position(transform);
        return {v.x, v.y, v.z};
    }
    void position(mizuki_noclip::Vector v) override {
        Vec3 target{v.x, v.y, v.z};
        if (matches(body_position))
            api<void (*)(Address, Vec3 *)>(body_position)(body, &target);
        mizuki_runtime::position(transform, target);
    }
};
GameActor actor;
mizuki_noclip::Flight flight;
FeatureState status = FeatureState::Inactive;
Vec3 last_origin{};
bool origin_saved = false;
bool ready() {
    return matches(transform_get_position) && matches(transform_set_position) && matches(body_position) &&
           matches(transform_get_forward) && matches(component_transform) && matches(camera_main) &&
           matches(gravity_get) && matches(gravity_set) && matches(kinematic_get) && matches(kinematic_set) &&
           matches(collider_get) && matches(collider_set);
}
}
void mizuki_noclip_tick(bool enabled, bool input_allowed, float seconds, double speed_percent) {
    using namespace noclip_detail;

    if (!enabled) {
        flight.stop();
        origin_saved = false;
        status = FeatureState::Inactive;
        return;
    }

    const auto speed = static_cast<float>(std::clamp(speed_percent, 0.0, 100.0) * 0.288f);
    static const bool compatible = ready();
    if (!compatible) {
        status = FeatureState::Blocked;
        return;
    }
    const auto current = avatar();
    if (!current) {
        flight.stop();
        origin_saved = false;
        status = FeatureState::Waiting;
        return;
    }
    if (!actor.current(current)) {
        flight.stop();
        origin_saved = false;
        if (!actor.bind(current)) {
            status = FeatureState::Waiting;
            return;
        }
    }
    if (!flight.active() && !flight.begin(actor)) {
        status = FeatureState::Blocked;
        return;
    }
    if (matches(world_shift)) {
        const auto origin = api<Vec3 (*)()>(world_shift)();
        if (finite(origin)) {
            if (origin_saved &&
                (origin.x != last_origin.x || origin.y != last_origin.y || origin.z != last_origin.z))
                flight.rebase();
            last_origin = origin;
            origin_saved = true;
        }
    }
    mizuki_noclip::Input input;
    mizuki_noclip::Vector forward{0, 0, 1};
    if (input_allowed) {
        auto down = [](int key) { return (GetAsyncKeyState(key) & 0x8000) ? 1.f : 0.f; };
        input = {down('W') - down('S'), down('D') - down('A'), down(VK_SPACE) - down(VK_CONTROL)};
        if (down(VK_SHIFT) && down('S')) {
            input.forward = down('W');
            input.up -= 1.f;
        }
        const auto cam = camera();
        if (cam && native(cam)) {
            const auto transform = api<Address (*)(Address)>(component_transform)(cam);
            if (transform && native(transform)) {
                const auto v = api<Vec3 (*)(Address)>(transform_get_forward)(transform);
                forward = {v.x, v.y, v.z};
            }
        }
    }
    status = flight.tick(input, forward, seconds, speed) ? FeatureState::Active : FeatureState::Waiting;
}
FeatureState mizuki_noclip_status() {
    using namespace noclip_detail;
    return status;
}
void mizuki_noclip_rebase() {
    using namespace noclip_detail;
    flight.rebase();
}

namespace sprint_detail {
using namespace mizuki_runtime;
Address owner = 0, move = 0, klass = 0;
float sprint = 0, mute = 0;
bool active = false;
FeatureState status = FeatureState::Inactive;
struct NamedConfig {
    Address name;
    bool cooldown;
};
std::map<Address, NamedConfig> config_names;
Address special_owner = 0;
ULONGLONG last_ascent_refresh = 0;
Address ability_container(Address entity) {
    const auto plugin = owned_logic_component(entity, [](Address plugin) {
        const auto container = value<Address>(plugin + fields::sprint_plugin_container);
        return class_name(container) == fields::sprint_container_plugin_receiver &&
               value<Address>(container + fields::sprint_container_plugin) == plugin;
    });
    return plugin ? value<Address>(plugin + fields::sprint_plugin_container) : 0;
}
bool refill_vesna_ascent(Address entity) {
    if (!matches(managed_string_ansi) || !matches(sprint_global_present) || !matches(sprint_global_read) ||
        !matches(sprint_global_write))
        return false;
    const auto local = ability_container(entity);
    if (!local)
        return false;
    const auto make_name = api<Address (*)(const char *)>(managed_string_ansi);
    const auto has = api<bool (*)(Address, Address)>(sprint_global_present);
    const auto get = api<float (*)(Address, Address)>(sprint_global_read);
    const auto set = api<void (*)(Address, Address, float, bool, bool, Address)>(sprint_global_write);
    const auto count = make_name("_ABILITY_Avatar_Vesna_Jump_Count");
    if (!count || !has(local, count))
        return false;
    if (get(local, count) > 0.f)
        set(local, count, 0.f, false, false, 0);
    const auto mark = make_name("_ABILITY_Avatar_Vesna_Jump_Count_Mark");
    const auto max_charges = make_name("_ABILITY_Avatar_Vesna_Jump_Count_Mark_MaxChargeCount");
    if (!mark || !max_charges)
        return true;
    const auto manager = entity_manager(), dict = value<Address>(manager + fields::manager_entities);
    const auto entries = value<Address>(dict + abi::entity_dictionary_entries);
    const auto capacity = value<std::uint64_t>(entries + abi::array_length);
    if (capacity > 100000)
        return true;
    for (std::size_t i = 0; i < capacity; ++i) {
        const auto entry = entries + abi::array_data + i * abi::entry_stride;
        if (value<int>(entry + abi::entry_hash) < 0)
            continue;
        const auto team = value<Address>(entry + abi::entry_value);
        if (!team || value<int>(team + fields::entity_kind) != fields::team_kind)
            continue;
        const auto container = ability_container(team);
        if (!container || !has(container, mark) || !has(container, max_charges))
            continue;
        const auto maximum = get(container, max_charges), remaining = get(container, mark);
        if (std::isfinite(maximum) && maximum > 0 && std::isfinite(remaining) && remaining < maximum * 30.f)
            set(container, mark, maximum * 30.f, false, false, 0);
    }
    return true;
}
bool cooldown_config(Address config) {
    const auto name = value<Address>(config + fields::sprint_config_name);
    auto found = config_names.find(config);
    if (found != config_names.end() && found->second.name == name)
        return found->second.cooldown;
    if (class_name(config) != fields::sprint_config_name_receiver)
        return false;
    const int n = value<int>(name + fields::string_length);
    char16_t text[64]{};
    bool match = false;
    if (class_name(name) == "String" && n > 0 && n < 64) {
        SIZE_T read = 0;
        if (ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<void *>(name + fields::string_chars),
                              text, n * 2, &read) &&
            read == static_cast<SIZE_T>(n) * sizeof(char16_t)) {
            const std::u16string s(text, n);
            match = s == u"Vesna_SpecialSprint_CD" || s == u"Vesna_SpecialSprint_CD_Mark" ||
                    s == u"Vesna_SpecialSprint_CD_Applier";
        }
    }
    config_names[config] = {name, match};
    return match;
}
void clear_special_cooldowns(Address entity) {
    if (special_owner != entity) {
        config_names.clear();
        special_owner = entity;
    }
    if (!matches(sprint_modifier_remove))
        return;
    const auto plugin = logic_component(entity, fields::sprint_plugin_container_receiver),
               container = value<Address>(plugin + fields::sprint_plugin_container);
    if (!plugin || class_name(container) != fields::sprint_container_plugin_receiver ||
        value<Address>(container + fields::sprint_container_plugin) != plugin)
        return;
    std::vector<Address> remove;

    for (unsigned offset : fields::sprint_container_lists) {
        const auto list = value<Address>(container + offset), items = value<Address>(list + abi::list_items);
        const int size = value<int>(list + abi::list_count);
        if (!items || size < 0 || size > 4096 ||
            std::uint64_t(size) > value<std::uint64_t>(items + abi::array_length))
            continue;
        for (int i = 0; i < size; ++i) {
            const auto m = value<Address>(items + abi::array_data + 8 * std::size_t(i));
            if (value<Address>(m + fields::sprint_modifier_plugin) == plugin &&
                cooldown_config(value<Address>(m + fields::sprint_modifier_config)) &&
                class_name(m) == fields::sprint_modifier_config_receiver &&
                std::find(remove.begin(), remove.end(), m) == remove.end())
                remove.push_back(m);
        }
    }
    for (const auto m : remove)
        api<bool (*)(Address, Address, bool, int)>(sprint_modifier_remove)(container, m, false, 0);
}
void restore() {
    if (active && class_name(move) == fields::movement_sprint_receiver && value<Address>(move) == klass &&
        value<Address>(move + fields::component_owner) == owner) {
        store(move + fields::movement_sprint, sprint);
        store(move + fields::movement_mute, mute);
    }
    active = false;
    move = 0;
    owner = 0;
    config_names.clear();
    special_owner = 0;
    last_ascent_refresh = 0;
}
}
void mizuki_sprint_tick(bool enabled) {
    using namespace sprint_detail;

    if (!enabled) {
        restore();
        status = FeatureState::Inactive;
        return;
    }
    static const bool compatible = matches(sprint_tick_guard) && matches(sprint_enter_guard);
    if (!compatible) {
        restore();
        status = FeatureState::Blocked;
        return;
    }
    const auto entity = avatar(), current = movement(entity);
    if (active && (owner != entity || current != move))
        restore();
    if (entity) {
        clear_special_cooldowns(entity);
        const auto now = GetTickCount64();
        if (!last_ascent_refresh || now - last_ascent_refresh >= 50) {
            last_ascent_refresh = now;
            refill_vesna_ascent(entity);
        }
    }
    if (!entity || !current) {
        status = FeatureState::Waiting;
        return;
    }
    if (!active) {
        float first = 0, second = 0;
        if (!read(current + fields::movement_sprint, first) ||
            !read(current + fields::movement_mute, second) || !std::isfinite(first) ||
            !std::isfinite(second) || first < 0 || second < 0) {
            status = FeatureState::Blocked;
            return;
        }
        owner = entity;
        move = current;
        klass = value<Address>(move);
        sprint = first;
        mute = second;
        active = true;
    }
    if (!store(move + fields::movement_sprint, 0.f) || !store(move + fields::movement_mute, 0.f)) {
        restore();
        status = FeatureState::Blocked;
        return;
    }
    const auto fsm = value<Address>(move + fields::movement_fsm);
    if (class_name(fsm) != fields::fsm_owner_receiver || value<Address>(fsm + fields::fsm_owner) != move) {
        status = FeatureState::Waiting;
        return;
    }

    if (!store(fsm + fields::fsm_dash_mute, false) || !store(fsm + fields::fsm_first_dash, false)) {
        status = FeatureState::Blocked;
        return;
    }
    status = FeatureState::Active;
}
FeatureState mizuki_sprint_status() {
    using namespace sprint_detail;
    return status;
}

namespace transparency_detail {
using namespace mizuki_runtime;
struct Renderer {
    Address object, native;
    bool enabled, dither = false, has_alpha = false;
    float alpha = 1;
};
int alpha_id = 0;
bool alpha_ready = false;
void resolve_alpha() {
    if (alpha_ready || !matches(managed_string_ansi) || !matches(shader_property) ||
        !matches(renderer_float_get) || !matches(renderer_float_set) || !matches(renderer_dither_get) ||
        !matches(renderer_dither_set))
        return;
    const auto literal = api<Address (*)(const char *)>(managed_string_ansi)("_DitherAlpha");
    if (!literal)
        return;
    alpha_id = api<int (*)(Address)>(shader_property)(literal);
    alpha_ready = true;
}
std::vector<Renderer> saved;
Address owner = 0;
ULONGLONG last_capture = 0;
FeatureState state = FeatureState::Inactive;
void restore() {
    for (const auto &r : saved)
        if (native_alive(r.object, r.native)) {
            boolean(renderer_enabled_set, r.object, r.enabled);
            if (r.has_alpha) {
                boolean(renderer_dither_set, r.object, r.dither);
                api<void (*)(Address, int, float, bool)>(renderer_float_set)(r.object, alpha_id, r.alpha,
                                                                             true);
            }
        }
    saved.clear();
    owner = 0;
    last_capture = 0;
}
void capture(Address entity) {
    auto renderers = child_renderers(entity);
    for (const auto c : components(entity))
        if (class_name(c) == fields::model_renderers_receiver &&
            value<Address>(c + fields::component_owner) == entity) {
            const auto array = value<Address>(c + fields::model_renderers);
            const auto n = value<std::uint64_t>(array + abi::array_length);
            if (array && n <= 256)
                for (std::size_t i = 0; i < n; ++i)
                    renderers.push_back(value<Address>(array + abi::array_data + 8 * i));
        }
    const auto dict = value<Address>(entity + fields::entity_renderers),
               entries = value<Address>(dict + abi::dictionary_entries);
    const auto capacity = value<std::uint64_t>(entries + abi::array_length);
    if (entries && capacity <= 4096)
        for (std::size_t i = 0; i < capacity; ++i) {
            const auto at = entries + abi::array_data + abi::entry_stride * i;
            if (value<int>(at) < 0)
                continue;
            const auto list = value<Address>(at + abi::entry_value),
                       items = value<Address>(list + abi::list_items);
            const int n = value<int>(list + abi::list_count);
            if (!items || n < 0 || n > 256 ||
                std::uint64_t(n) > value<std::uint64_t>(items + abi::array_length))
                continue;
            for (int j = 0; j < n; ++j)
                renderers.push_back(value<Address>(items + abi::array_data + 8 * std::size_t(j)));
        }
    for (const auto r : renderers)
        if (native(r) && class_name(r).find("Renderer") != std::string::npos &&
            std::none_of(saved.begin(), saved.end(),
                         [&](const auto &v) { return v.object == r && v.native == native(r); }))
            saved.push_back({r, native(r), boolean(renderer_enabled_get, r)});
}
}
void mizuki_transparency_tick(bool enabled, int alpha) {
    using namespace transparency_detail;

    static const bool compatible = matches(renderer_enabled_get) && matches(renderer_enabled_set);
    if (!compatible) {
        state = FeatureState::Blocked;
        return;
    }
    if (!enabled) {
        restore();
        state = FeatureState::Inactive;
        return;
    }
    const auto player = avatar();
    if (owner != player)
        restore();
    if (!player) {
        state = FeatureState::Waiting;
        return;
    }
    owner = player;
    const auto now = GetTickCount64();
    if (saved.empty() || now - last_capture >= 250) {
        capture(player);
        last_capture = now;
    }
    resolve_alpha();
    const bool force_opaque = alpha == mizuki_menu::force_opaque_alpha;
    for (auto &r : saved)
        if (native_alive(r.object, r.native)) {
            if (alpha_ready && !r.has_alpha) {
                r.dither = boolean(renderer_dither_get, r.object);
                r.alpha = api<float (*)(Address, int)>(renderer_float_get)(r.object, alpha_id);
                r.has_alpha = std::isfinite(r.alpha);
            }
            boolean(renderer_enabled_set, r.object, force_opaque || (alpha > 0 && r.enabled));
            if (r.has_alpha && alpha) {
                boolean(renderer_dither_set, r.object, !force_opaque && alpha < 255);
                api<void (*)(Address, int, float, bool)>(renderer_float_set)(
                    r.object, alpha_id, force_opaque ? 1.f : std::clamp(alpha, 0, 255) / 255.f, true);
            }
        }
    state = saved.empty()  ? FeatureState::Waiting
            : force_opaque ? (alpha_ready ? FeatureState::Active : FeatureState::Partial)
                           : FeatureState::Active;
}
FeatureState mizuki_transparency_status() {
    using namespace transparency_detail;
    return state;
}

namespace paimon_detail {
using namespace mizuki_runtime;
Address entity = 0, transform = 0, saved_native = 0, component = 0, component_class = 0, brain = 0;
Vec3 original;
bool shown = false, original_visible = false, original_debug = false;
FeatureState state = FeatureState::Inactive;
ULONGLONG missing_since = 0;
MapEntryHook hide_hook;
bool keep_visible = false;
void hide_request(Address c, int reason, bool force, Address method) {
    if (keep_visible && c == component && value<Address>(c + fields::component_owner) == entity) {
        return;
    }
    reinterpret_cast<void (*)(Address, int, bool, Address)>(hide_hook.trampoline)(c, reason, force, method);
}
Address visual_object = 0, visual_native = 0;
bool original_active = false;
struct Visual {
    Address object, native;
    bool enabled, dither;
};
std::vector<Visual> visuals;
void show_model() {
    if (!matches(renderer_enabled_get) || !matches(renderer_enabled_set) || !matches(renderer_dither_get) ||
        !matches(renderer_dither_set))
        return;
    static ULONGLONG last_scan = 0;
    const auto now = GetTickCount64();
    if (visuals.empty() || now - last_scan >= 500) {
        last_scan = now;
        for (const auto c : components(entity))
            if (class_name(c) == fields::paimon_model_renderers_receiver) {
                const auto array = value<Address>(c + fields::paimon_model_renderers);
                const auto n = value<std::uint64_t>(array + abi::array_length);
                if (!array || n > 128)
                    continue;
                for (std::size_t i = 0; i < n; ++i) {
                    const auto r = value<Address>(array + abi::array_data + 8 * i);
                    if (!native(r) || class_name(r).find("Renderer") == std::string::npos)
                        continue;
                    if (std::none_of(visuals.begin(), visuals.end(),
                                     [&](const auto &v) { return v.object == r && v.native == native(r); }))
                        visuals.push_back({r, native(r), boolean(renderer_enabled_get, r),
                                           boolean(renderer_dither_get, r)});
                }
            }
    }
    for (const auto &v : visuals)
        if (native_alive(v.object, v.native)) {
            boolean(renderer_enabled_set, v.object, true);
            boolean(renderer_dither_set, v.object, false);
        }
}
bool valid_component() {
    return class_name(component) == fields::paimon_visible_receiver &&
           value<Address>(component) == component_class &&
           value<Address>(component + fields::component_owner) == entity;
}
void restore() {
    keep_visible = false;
    for (const auto &v : visuals)
        if (native_alive(v.object, v.native)) {
            boolean(renderer_enabled_set, v.object, v.enabled);
            boolean(renderer_dither_set, v.object, v.dither);
        }
    visuals.clear();
    if (native_alive(visual_object, visual_native) && matches(gameobject_active_set))
        boolean(gameobject_active_set, visual_object, original_active);
    visual_object = 0;
    visual_native = 0;
    if (native_alive(transform, saved_native))
        position(transform, original);
    if (shown && valid_component()) {
        if (class_name(brain) == fields::paimon_debug_receiver &&
            value<Address>(brain + fields::component_owner) == entity)
            store(brain + fields::paimon_debug, original_debug);
        if (!original_visible)
            api<void (*)(Address, int, bool, Address)>(paimon_hide)(component, 1, true, 0);
    }
    entity = 0;
    transform = 0;
    component = 0;
    brain = 0;
    shown = false;
    missing_since = 0;
}
}
void mizuki_paimon_tick(bool enabled, float) {
    using namespace paimon_detail;

    static const bool compatible = matches(paimon_entity) && matches(paimon_show) && matches(paimon_hide) &&
                                   matches(transform_get_position) && matches(transform_set_position) &&
                                   matches(transform_get_forward);
    if (!compatible) {
        state = FeatureState::Blocked;
        return;
    }
    if (!enabled) {
        restore();
        state = FeatureState::Inactive;
        return;
    }
#ifndef MIZUKI_RUNTIME_FIXTURE
    if (!hide_hook.install(paimon_hide, reinterpret_cast<Address>(&hide_request))) {
        state = FeatureState::Blocked;
        return;
    }
#endif
    const auto player = avatar();
    if (!player) {
        state = FeatureState::Waiting;
        return;
    }
    const auto current = api<Address (*)()>(paimon_entity)();
    if (!current) {
        const auto now = GetTickCount64();
        if (!missing_since)
            missing_since = now;
        if (entity && now - missing_since >= 1000)
            restore();
        state = FeatureState::Waiting;
        return;
    }
    missing_since = 0;
    if (current != entity)
        restore();
    if (!entity) {
        const auto t = value<Address>(current + fields::entity_transform);
        if (class_name(t) != "Transform" || !native(t)) {
            state = FeatureState::Waiting;
            return;
        }
        const auto c = logic_component(current, fields::paimon_visible_receiver);
        if (!c) {
            state = FeatureState::Waiting;
            return;
        }
        const auto b = value<Address>(c + fields::paimon_brain);
        if (class_name(b) != fields::paimon_debug_receiver ||
            value<Address>(b + fields::component_owner) != current) {
            state = FeatureState::Waiting;
            return;
        }
        const auto p = position(t);
        if (!finite(p)) {
            state = FeatureState::Blocked;
            return;
        }
        entity = current;
        transform = t;
        saved_native = native(t);
        component = c;
        component_class = value<Address>(c);
        brain = b;
        original = p;
        original_visible = value<bool>(component + fields::paimon_visible);
        original_debug = value<bool>(brain + fields::paimon_debug);
        keep_visible = true;
        shown = true;
        if (!original_visible)
            api<void (*)(Address, int, bool, bool, Address)>(paimon_show)(component, 1, true, true, 0);
    }
    if (!valid_component()) {
        restore();
        state = FeatureState::Waiting;
        return;
    }
    show_model();
    const auto visual = value<Address>(entity + fields::entity_visual);
    if (class_name(visual) == "GameObject" && native(visual) && matches(gameobject_active_get) &&
        matches(gameobject_active_set)) {
        if (visual != visual_object || !native_alive(visual_object, visual_native)) {
            visual_object = visual;
            visual_native = native(visual);
            original_active = boolean(gameobject_active_get, visual);
        }
        if (!boolean(gameobject_active_get, visual))
            boolean(gameobject_active_set, visual, true);
    }

    if (class_name(brain) == fields::paimon_debug_receiver &&
        value<Address>(brain + fields::component_owner) == entity &&
        value<bool>(brain + fields::paimon_debug))
        store(brain + fields::paimon_debug, false);
    state = FeatureState::Active;
}
FeatureState mizuki_paimon_status() {
    using namespace paimon_detail;
    return state;
}

namespace time_detail {
using namespace mizuki_runtime;
Address manager = 0, klass = 0;
int mode = 1;
FeatureState state = FeatureState::Inactive;
void set_hour(Address m, float hour) {
    api<void (*)(Address, float, bool, bool, bool)>(time_set)(m, hour, true, true, false);
}
void restore() {
    if (manager && value<Address>(manager) == klass && class_name(manager) == "LevelTimeManager") {
        api<void (*)(Address, int)>(time_mode_set)(manager, mode);
    }
    manager = 0;
    klass = 0;
}
}
void mizuki_time_tick(bool enabled, float hour) {
    using namespace time_detail;

    static const bool compatible = matches(time_get) && matches(time_set) && matches(time_mode_set);
    if (!compatible) {
        state = FeatureState::Blocked;
        return;
    }
    if (!enabled) {
        restore();
        state = FeatureState::Inactive;
        return;
    }
    if (!std::isfinite(hour) || hour < 0 || hour >= 24) {
        state = FeatureState::Blocked;
        return;
    }
    const auto sky = value<Address>(storage() + fields::sky_instance);
    const auto current = class_name(sky) == "EnviroSky" ? value<Address>(sky + fields::sky_clock) : 0;
    if (current != manager)
        restore();
    if (class_name(current) != "LevelTimeManager" || !value<bool>(current + fields::clock_enabled)) {
        state = FeatureState::Waiting;
        return;
    }
    if (!manager) {
        const auto old = api<float (*)(Address)>(time_get)(current);
        const int old_mode = value<int>(current + fields::clock_mode);
        if (!std::isfinite(old) || old < 0 || old >= 24 || old_mode < 0 || old_mode > 2) {
            state = FeatureState::Blocked;
            return;
        }
        manager = current;
        klass = value<Address>(manager);
        mode = old_mode;
    }
    api<void (*)(Address, int)>(time_mode_set)(manager, 0);
    const auto now = api<float (*)(Address)>(time_get)(manager);
    if (std::abs(now - hour) > 0.001f)
        set_hour(manager, hour);
    state = FeatureState::Active;
}
FeatureState mizuki_time_status() {
    using namespace time_detail;
    return state;
}

namespace time_detail {
int apply_clock_camera(Address image) {
    const auto &sites = mizuki_clock_camera::sites;
    for (const auto &site : sites) {
        unsigned char actual[sizeof site.expected]{};
        SIZE_T count = 0;
        if (!ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<const void *>(image + site.rva), actual,
                               site.length, &count) ||
            count != site.length || std::memcmp(actual, site.expected, site.length) != 0)
            return 1;
    }

    auto *first = reinterpret_cast<unsigned char *>(image + sites[0].rva);
    const auto &last = sites[sizeof sites / sizeof sites[0] - 1];
    const auto length = last.rva - sites[0].rva + last.length;
    MEMORY_BASIC_INFORMATION region{};
    if (!VirtualQuery(first, &region, sizeof region) ||
        length > region.RegionSize - (first - static_cast<unsigned char *>(region.BaseAddress)))
        return 2;
    DWORD protection = 0;
    if (!VirtualProtect(first, length, PAGE_EXECUTE_READWRITE, &protection))
        return 2;
    for (const auto &site : sites)
        std::memset(reinterpret_cast<void *>(image + site.rva), 0x90, site.length);
    FlushInstructionCache(GetCurrentProcess(), first, length);
    DWORD ignored = 0;
    if (VirtualProtect(first, length, protection, &ignored))
        return 0;
    for (const auto &site : sites)
        std::memcpy(reinterpret_cast<void *>(image + site.rva), site.expected, site.length);
    FlushInstructionCache(GetCurrentProcess(), first, length);
    VirtualProtect(first, length, protection, &ignored);
    return 3;
}
}

extern "C" int mizuki_clock_camera_start() {
    using namespace time_detail;

    return apply_clock_camera(reinterpret_cast<Address>(GetModuleHandleW(nullptr)));
}

mizuki_runtime::Vec3 mizuki_peeking_offset(mizuki_runtime::Vec3 forward) {
    const auto length = std::hypot(forward.x, forward.z);
    if (!std::isfinite(length) || length < 0.001f)
        return {0.8f, 0, 0};
    return {0.8f * forward.z / length, 0, -0.8f * forward.x / length};
}

void mizuki_fov_render_end();
namespace camera_detail {
using namespace mizuki_runtime;
Address saved = 0, saved_native = 0;
Matrix baseline;
bool changed = false;
FeatureState state = FeatureState::Inactive;
unsigned char automatic = 0;
bool restore_automatic = false;
void restore() {
    if (changed && native_alive(saved, saved_native)) {
        api<void (*)(Address, Matrix *)>(view_set)(saved, &baseline);
        if (restore_automatic)
            store(saved_native + native_fields::camera_view_auto_guard, automatic);
    }
    changed = false;
    restore_automatic = false;
}
}
void mizuki_camera_tick(bool zoom, float multiplier, bool peek) {
    using namespace camera_detail;

    static const bool compatible = matches(camera_main) && matches(component_transform) &&
                                   matches(transform_get_position) && matches(transform_get_forward) &&
                                   matches(view_get) && matches(view_set);
    if (!compatible) {
        state = FeatureState::Blocked;
        return;
    }
    restore();
    if (!zoom && !peek) {
        state = FeatureState::Inactive;
        return;
    }
    if (!std::isfinite(multiplier) || multiplier < 0.01f || multiplier > 4) {
        state = FeatureState::Blocked;
        return;
    }
    const auto cam = camera(),
               transform = cam && native(cam) ? api<Address (*)(Address)>(component_transform)(cam) : 0;
    if (!native(transform)) {
        state = FeatureState::Waiting;
        return;
    }
    const auto current = position(transform);
    Vec3 delta{};
    if (zoom) {
        const auto player = avatar(), pt = value<Address>(player + fields::entity_transform);
        if (!native(pt)) {
            state = FeatureState::Waiting;
            return;
        }
        auto pivot = position(pt);
        pivot.y += 1.4f;
        delta = {(current.x - pivot.x) * (multiplier - 1), (current.y - pivot.y) * (multiplier - 1),
                 (current.z - pivot.z) * (multiplier - 1)};
    }
    if (peek) {
        const auto offset = mizuki_peeking_offset(api<Vec3 (*)(Address)>(transform_get_forward)(transform));
        delta.x += offset.x;
        delta.z += offset.z;
    }
    api<void (*)(Address, Matrix *)>(view_get)(cam, &baseline);
    if (!finite(baseline) || !finite(delta)) {
        state = FeatureState::Blocked;
        return;
    }
    auto view = baseline;
    for (unsigned r = 0; r < 3; ++r)
        view.v[12 + r] -= view.v[r] * delta.x + view.v[4 + r] * delta.y + view.v[8 + r] * delta.z;
    saved = cam;
    saved_native = native(cam);
    restore_automatic = matches(camera_view_auto_guard) &&
                        read(saved_native + native_fields::camera_view_auto_guard, automatic) &&
                        automatic <= 1;
    if (!restore_automatic) {
        state = FeatureState::Blocked;
        return;
    }
    api<void (*)(Address, Matrix *)>(view_set)(cam, &view);
    changed = true;
    state = FeatureState::Active;
}
FeatureState mizuki_camera_status() {
    using namespace camera_detail;
    return state;
}
void mizuki_camera_render_end() {
    using namespace camera_detail;
    restore();
    mizuki_fov_render_end();
}

namespace free_camera_detail {
using namespace mizuki_runtime;
Address camera_object = 0, camera_native = 0;
Matrix original_view{};
Vec3 free_position{}, previous_origin{};
std::atomic<long> mouse_x{0}, mouse_y{0};
float yaw = 0, pitch = 0;
bool holding = false, changed = false, origin_known = false;
unsigned char automatic = 0;
}

void mizuki_free_camera_mouse(long x, long y) {
    using namespace free_camera_detail;

    mouse_x.fetch_add(x, std::memory_order_relaxed);
    mouse_y.fetch_add(y, std::memory_order_relaxed);
}

bool mizuki_free_camera_available() {
    using namespace free_camera_detail;

    static const bool ready =
        matches(camera_main) && matches(view_get) && matches(view_set) && matches(camera_view_auto_guard);
    return ready;
}

void mizuki_free_camera_render_end() {
    using namespace free_camera_detail;

    if (changed && native_alive(camera_object, camera_native)) {
        api<void (*)(Address, Matrix *)>(view_set)(camera_object, &original_view);
        store(camera_native + native_fields::camera_view_auto_guard, automatic);
    }
    changed = false;
}

void mizuki_free_camera_tick(bool active, float seconds, float forward, float right, float up, float speed) {
    using namespace free_camera_detail;

    mizuki_free_camera_render_end();
    const auto dx = mouse_x.exchange(0, std::memory_order_relaxed);
    const auto dy = mouse_y.exchange(0, std::memory_order_relaxed);
    if (!active || !mizuki_free_camera_available()) {
        holding = false;
        origin_known = false;
        return;
    }
    const auto cam = camera(), ptr = native(cam);
    if (!ptr || !read(ptr + native_fields::camera_view_auto_guard, automatic) || automatic > 1) {
        holding = false;
        origin_known = false;
        return;
    }
    api<void (*)(Address, Matrix *)>(view_get)(cam, &original_view);
    if (!finite(original_view))
        return;
    auto view = original_view;
    const auto &m = view.v;
    if (!holding) {

        free_position = {-(m[0] * m[12] + m[1] * m[13] + m[2] * m[14]),
                         -(m[4] * m[12] + m[5] * m[13] + m[6] * m[14]),
                         -(m[8] * m[12] + m[9] * m[13] + m[10] * m[14])};
        seconds = 0;
        origin_known = false;
        yaw = std::atan2(-m[2], -m[10]);
        pitch = std::asin(std::clamp(-m[6], -1.f, 1.f));
    }

    if (holding) {
        yaw = std::remainder(yaw + float(dx) * 0.002f, 6.2831853f);
        pitch = std::clamp(pitch - float(dy) * 0.002f, -1.55f, 1.55f);
    }
    const float sy = std::sin(yaw), cy = std::cos(yaw), sp = std::sin(pitch), cp = std::cos(pitch);
    view.v[0] = cy;
    view.v[4] = 0;
    view.v[8] = -sy;
    view.v[1] = -sy * sp;
    view.v[5] = cp;
    view.v[9] = -cy * sp;
    view.v[2] = -sy * cp;
    view.v[6] = -sp;
    view.v[10] = -cy * cp;
    if (matches(world_shift)) {
        const auto origin = api<Vec3 (*)()>(world_shift)();
        if (finite(origin)) {
            if (origin_known) {
                free_position.x += previous_origin.x - origin.x;
                free_position.y += previous_origin.y - origin.y;
                free_position.z += previous_origin.z - origin.z;
            }
            previous_origin = origin;
            origin_known = true;
        }
    }
    const auto distance = speed * std::clamp(seconds, 0.f, 0.05f) /
                          std::max(1.f, std::sqrt(forward * forward + right * right + up * up));
    free_position.x += (right * m[0] - forward * m[2]) * distance;
    free_position.y += (right * m[4] - forward * m[6] + up) * distance;
    free_position.z += (right * m[8] - forward * m[10]) * distance;
    if (!finite(free_position))
        return;
    for (unsigned row = 0; row < 3; ++row)
        view.v[12 + row] =
            -(m[row] * free_position.x + m[4 + row] * free_position.y + m[8 + row] * free_position.z);
    camera_object = cam;
    camera_native = ptr;
    holding = true;
    api<void (*)(Address, Matrix *)>(view_set)(cam, &view);
    changed = true;
}

namespace fov_detail {
using namespace mizuki_runtime;
Address saved_camera = 0, saved_native = 0;
float original = 60;
FeatureState status = FeatureState::Inactive;
Matrix projection;
bool projection_changed = false;
Matrix nonjittered;
std::vector<std::pair<unsigned, unsigned char>> automatic_flags;
void restore_projection() {
    if (projection_changed && native_alive(saved_camera, saved_native)) {
        api<void (*)(Address, Matrix *)>(projection_set)(saved_camera, &projection);
        api<void (*)(Address, Matrix *)>(nonjittered_set)(saved_camera, &nonjittered);
        for (const auto &flag : automatic_flags)
            store(saved_native + flag.first, flag.second);
    }
    projection_changed = false;
    automatic_flags.clear();
}
template <std::size_t N> bool snapshot_flags(const NativeFieldGuard (&group)[N]) {
    for (const auto &guard : group) {
        if (!matches(guard.instruction))
            return false;
        if (std::any_of(automatic_flags.begin(), automatic_flags.end(),
                        [&](const auto &v) { return v.first == guard.offset; }))
            continue;
        unsigned char value = 0;
        if (!read(saved_native + guard.offset, value) || value > 1)
            return false;
        automatic_flags.push_back({guard.offset, value});
    }
    return true;
}
Matrix focal(Matrix m, float degrees) {
    const float scale = 1.f / std::tan(degrees * 0.00872664626f), ratio = std::abs(m.v[0] / m.v[5]);
    m.v[0] = std::copysign(scale * ratio, m.v[0]);
    m.v[5] = std::copysign(scale, m.v[5]);
    return m;
}
void set(Address cam, float v) { api<void (*)(Address, float)>(fov_set)(cam, v); }
void restore() {
    restore_projection();
    if (native_alive(saved_camera, saved_native))
        set(saved_camera, original);
    saved_camera = 0;
    saved_native = 0;
}
}
void mizuki_fov_tick(bool enabled, float degrees) {
    using namespace fov_detail;

    static const bool compatible = matches(camera_main) && matches(fov_get) && matches(fov_set);
    if (!compatible) {
        status = FeatureState::Blocked;
        return;
    }
    if (!enabled) {
        restore();
        status = FeatureState::Inactive;
        return;
    }
    if (!std::isfinite(degrees) || degrees < 1 || degrees > 179) {
        status = FeatureState::Blocked;
        return;
    }
    const auto cam = camera();
    if (cam != saved_camera || !native_alive(saved_camera, saved_native))
        restore();
    if (!cam || class_name(cam) != "Camera" || !native(cam)) {
        status = FeatureState::Waiting;
        return;
    }
    if (!saved_camera) {
        const auto v = api<float (*)(Address)>(fov_get)(cam);
        if (!std::isfinite(v) || v <= 0 || v >= 180) {
            status = FeatureState::Blocked;
            return;
        }
        saved_camera = cam;
        saved_native = native(cam);
        original = v;
    }
    restore_projection();
    if (!matches(projection_get) || !matches(projection_set) || !matches(nonjittered_get) ||
        !matches(nonjittered_set) || !snapshot_flags(native_fields::camera_projection_auto_guard_fields) ||
        !snapshot_flags(native_fields::camera_nonjittered_auto_guard_fields)) {
        status = FeatureState::Blocked;
        return;
    }
    api<void (*)(Address, Matrix *)>(projection_get)(cam, &projection);
    api<void (*)(Address, Matrix *)>(nonjittered_get)(cam, &nonjittered);
    if (!finite(projection) || std::abs(projection.v[5]) < 0.0001f || std::abs(projection.v[15]) > 0.0001f ||
        !finite(nonjittered)) {
        status = FeatureState::Waiting;
        return;
    }
    auto desired = focal(projection, degrees);
    auto desired_nonjittered =
        focal(std::abs(nonjittered.v[5]) > 0.0001f && std::abs(nonjittered.v[15]) < 0.0001f ? nonjittered
                                                                                            : projection,
              degrees);
    set(cam, degrees);
    api<void (*)(Address, Matrix *)>(projection_set)(cam, &desired);
    api<void (*)(Address, Matrix *)>(nonjittered_set)(cam, &desired_nonjittered);
    projection_changed = true;
    status = FeatureState::Active;
}
FeatureState mizuki_fov_status() {
    using namespace fov_detail;
    return status;
}
void mizuki_fov_render_end() {
    using namespace fov_detail;
    restore_projection();
}

namespace cutin_detail {
using namespace mizuki_runtime;
MapEntryHook request_hook;
std::atomic<bool> active{false};
std::atomic<bool> free_view{false};
FeatureState state = FeatureState::Inactive;

bool burst_shot(Address name) {
    if (class_name(name) != "String")
        return false;
    const auto length = value<std::int32_t>(name + fields::string_length);
    char16_t text[256]{};
    if (length <= 0 || static_cast<unsigned>(length) > std::size(text))
        return false;
    SIZE_T count = 0;
    const auto bytes = static_cast<SIZE_T>(length) * sizeof(char16_t);
    return ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<void *>(name + fields::string_chars), text,
                             bytes, &count) &&
           count == bytes && mizuki_burst_camera_path({text, static_cast<std::size_t>(length)});
}

bool request_gate(Address self, Address request, Address method) {
    if (request && free_view.load(std::memory_order_acquire))
        return true;
    if (active.load(std::memory_order_acquire) && request) {
        const auto config = value<Address>(request + fields::cutin_request_config);
        const auto path = config ? value<Address>(config + fields::cutin_config_path) : 0;
        const auto name = value<Address>(request + fields::cutin_request_name);
        if (burst_shot(path) || burst_shot(name)) {
            return true;
        }
    }
    return reinterpret_cast<bool (*)(Address, Address, Address)>(request_hook.trampoline)(self, request,
                                                                                          method);
}
}

void mizuki_cutin_tick(bool enabled, bool free_camera) {
    using namespace cutin_detail;

    if (!enabled && !free_camera) {
        active.store(false, std::memory_order_release);
        free_view.store(false, std::memory_order_release);
        state = FeatureState::Inactive;
        return;
    }
    if (!request_hook.install(cutin_request, reinterpret_cast<Address>(&request_gate))) {
        state = FeatureState::Blocked;
        return;
    }
    active.store(enabled, std::memory_order_release);
    free_view.store(free_camera, std::memory_order_release);
    state = enabled ? FeatureState::Active : FeatureState::Inactive;
}

FeatureState mizuki_cutin_status() {
    using namespace cutin_detail;
    return state;
}

namespace fps_detail {
using namespace mizuki_runtime;
mizuki_fps::Policy policy;
MapEntryHook fps_hook, vsync_hook;
std::mutex tick_mutex;
FeatureState status = FeatureState::Inactive;
void fps_gate(int value) { reinterpret_cast<void (*)(int)>(fps_hook.trampoline)(policy.fps_request(value)); }
void vsync_gate(int value) {
    reinterpret_cast<void (*)(int)>(vsync_hook.trampoline)(policy.vsync_request(value));
}
}
void mizuki_fps_tick(bool enabled, int limit) {
    using namespace fps_detail;

    std::lock_guard<std::mutex> lock(tick_mutex);
    if (!enabled && !policy.saved) {
        status = FeatureState::Inactive;
        return;
    }
    if (enabled && !mizuki_fps::valid(limit)) {
        status = FeatureState::Blocked;
        return;
    }
    if (!matches(fps_get) || !matches(vsync_get) ||
        !fps_hook.install(fps_set, reinterpret_cast<Address>(&fps_gate)) ||
        !vsync_hook.install(vsync_set, reinterpret_cast<Address>(&vsync_gate))) {
        status = FeatureState::Blocked;
        return;
    }
    policy.tick(
        enabled, limit, [] { return api<int (*)()>(fps_get)(); }, [] { return api<int (*)()>(vsync_get)(); },
        [](int value) { fps_gate(value); }, [](int value) { vsync_gate(value); });
    status = enabled ? FeatureState::Active : FeatureState::Inactive;
}
FeatureState mizuki_fps_status() {
    using namespace fps_detail;
    return status;
}

namespace enemy_detail {
using namespace mizuki_runtime;
using mizuki_dumb::Action;
std::atomic<bool> active{false};
struct Patch {
    Address location, original, replacement;
};
std::map<std::pair<Address, Action>, Patch> patches;
std::map<Action, MapEntryHook> direct_entries;
std::mutex patch_mutex;
std::map<Address, unsigned> enemy_ids;
unsigned enemy_id(Address entity) {
    const auto found = enemy_ids.find(entity);
    return found == enemy_ids.end() ? 0 : found->second;
}
FeatureState state = FeatureState::Inactive;
struct Hold {
    Address entity, transform, transform_native, body, body_native;
    unsigned id;
    Vec3 position;
    bool kinematic;
};
std::vector<Hold> holds;
Vec3 held_origin{};
bool held_origin_saved = false;
void rebase_holds() {
    if (!matches(world_shift))
        return;
    const auto origin = api<Vec3 (*)()>(world_shift)();
    if (!finite(origin))
        return;
    if (held_origin_saved)
        for (auto &h : holds) {
            h.position.x -= origin.x - held_origin.x;
            h.position.y -= origin.y - held_origin.y;
            h.position.z -= origin.z - held_origin.z;
        }
    held_origin = origin;
    held_origin_saved = true;
}
bool holding(const Hold &h) {
    return enemy_id(h.entity) == h.id && value<int>(h.entity + fields::entity_kind) == fields::monster_kind &&
           native_alive(h.transform, h.transform_native);
}

void apply_hold(const Hold &h) {
    if (native_alive(h.body, h.body_native)) {
        boolean(kinematic_set, h.body, true);
        auto anchor = h.position;
        api<void (*)(Address, Vec3 *)>(body_position)(h.body, &anchor);
    }
    position(h.transform, h.position);
}
void hold_enemy(Address e) {
    const auto player = avatar();
    if (e == player)
        return;
    if (!matches(transform_get_position) || !matches(transform_set_position) || !matches(body_position) ||
        !matches(kinematic_get) || !matches(kinematic_set))
        return;
    auto it =
        std::find_if(holds.begin(), holds.end(), [&](const auto &h) { return h.entity == e && holding(h); });
    if (it == holds.end()) {
        const auto t = value<Address>(e + fields::entity_transform),
                   b = value<Address>(e + fields::entity_body);
        if (!native(t) || t == value<Address>(player + fields::entity_transform) ||
            (b && b == value<Address>(player + fields::entity_body)))
            return;
        const auto p = position(t);
        if (!finite(p))
            return;
        holds.push_back(
            {e, t, native(t), b, native(b), enemy_id(e), p, native(b) ? boolean(kinematic_get, b) : false});
        it = std::prev(holds.end());
    }
    apply_hold(*it);
}
bool enemy(Address component) {
    const auto owner = value<Address>(component + fields::component_owner);
    return owner && value<int>(owner + fields::entity_kind) == fields::monster_kind;
}

using ReceivedHit = void (*)(Address, Address, Address);
MapEntryHook prepare_entry, play_entry, visual_entry;
std::atomic<bool> reactions_ready{false};
std::atomic<unsigned> muted_hits{0}, blocked_playback{0}, blocked_visuals{0};
struct Reaction {
    std::uint32_t poise;
    std::int32_t level, secondary_level;
    float impulse[4];
};
static_assert(sizeof(Reaction) == 28);
bool mute_reaction(Address self, Address event) {
    if (!active.load(std::memory_order_acquire) || !reactions_ready.load(std::memory_order_acquire) ||
        !event || !enemy(self) || class_name(event) != enemy_hit_event_class)
        return false;
    const auto attack = value<Address>(event + native_fields::enemy_event_attack);
    if (!attack || class_name(attack) != enemy_hit_payload_class)
        return false;

    return store(attack + native_fields::enemy_attack_reaction, Reaction{});
}
ReceivedHit received_original(const MapEntryHook &entry) {
    std::lock_guard<std::mutex> lock(patch_mutex);
    return reinterpret_cast<ReceivedHit>(entry.trampoline);
}
void prepare_hit(Address self, Address event, Address method) {

    received_original(prepare_entry)(self, event, method);
    if (mute_reaction(self, event))
        muted_hits.fetch_add(1, std::memory_order_relaxed);
}
void play_hit(Address self, Address event, Address method) {

    if (!mute_reaction(self, event))
        received_original(play_entry)(self, event, method);
    else
        blocked_playback.fetch_add(1, std::memory_order_relaxed);
}
void visual_hit(Address self, Address event, Address method) {

    if (!mute_reaction(self, event))
        received_original(visual_entry)(self, event, method);
    else
        blocked_visuals.fetch_add(1, std::memory_order_relaxed);
}
bool install_direct(MapEntryHook &entry, const Binding &binding, Address replacement) {
#ifdef MIZUKI_RUNTIME_FIXTURE
    if (!matches(binding))
        return false;
    auto &target = fixture_apis.at(binding.rva);
    if (entry.installed)
        return target == replacement;
    entry.trampoline = target;
    entry.installed = true;
    target = replacement;
    return true;
#else
    return entry.install(binding, replacement);
#endif
}
bool install_reactions() {
    if (reactions_ready.load(std::memory_order_acquire))
        return true;
    std::lock_guard<std::mutex> lock(patch_mutex);
    if (!install_direct(prepare_entry, enemy_hit_prepare, reinterpret_cast<Address>(&prepare_hit)) ||
        !install_direct(play_entry, enemy_hit_play, reinterpret_cast<Address>(&play_hit)) ||
        !install_direct(visual_entry, enemy_hit_visual, reinterpret_cast<Address>(&visual_hit)))
        return false;
    reactions_ready.store(true, std::memory_order_release);
    return true;
}
Address original(Address object, Action action) {
    std::lock_guard<std::mutex> lock(patch_mutex);
    const auto direct = direct_entries.find(action);
    if (direct != direct_entries.end() && direct->second.installed)
        return direct->second.trampoline;
    const auto it = patches.find({value<Address>(object), action});
    return it == patches.end() ? 0 : it->second.original;
}
template <Action Role, class... Args> void gate(Address self, Args... args) {
    if (active.load(std::memory_order_acquire) && enemy(self))
        return;
    const auto target = original(self, Role);
    if (target)
        reinterpret_cast<void (*)(Address, Args...)>(target)(self, args...);
}
struct NullableVector {
    bool has;
    unsigned char pad[3];
    Vec3 value;
};
Address thunk(Action action) {
    switch (action) {
    case Action::hit:
        return reinterpret_cast<Address>(&gate<Action::hit, unsigned, Address, bool, Address, Address>);
    case Action::hit_secondary:
        return reinterpret_cast<Address>(
            &gate<Action::hit_secondary, unsigned, Address, bool, Address, Address>);
    case Action::hit_short:
        return reinterpret_cast<Address>(&gate<Action::hit_short, unsigned, Address, bool, Address>);
    case Action::move_pair:
        return reinterpret_cast<Address>(&gate<Action::move_pair, Vec3, Vec3, Address>);
    case Action::move_mode:
        return reinterpret_cast<Address>(&gate<Action::move_mode, unsigned, Address>);
    case Action::move_jump:
        return reinterpret_cast<Address>(
            &gate<Action::move_jump, Vec3, int, Vec3, float, float, bool, bool, Address>);
    case Action::move_kind:
        return reinterpret_cast<Address>(&gate<Action::move_kind, Vec3, int, Address>);
    case Action::move_triple:
        return reinterpret_cast<Address>(&gate<Action::move_triple, Vec3, Vec3, Vec3, Address>);
    case Action::move_flag:
        return reinterpret_cast<Address>(&gate<Action::move_flag, Vec3, bool, Address>);
    case Action::move_nullable:
        return reinterpret_cast<Address>(&gate<Action::move_nullable, Vec3, NullableVector, Address>);
    case Action::move_target:
        return reinterpret_cast<Address>(&gate<Action::move_target, Vec3, Address>);
    case Action::move_blend:
        return reinterpret_cast<Address>(&gate<Action::move_blend, Vec3, Vec3, bool, bool, float, Address>);
    case Action::move_pair_secondary:
        return reinterpret_cast<Address>(&gate<Action::move_pair_secondary, Vec3, Vec3, Address>);
    case Action::move_kind_pair:
        return reinterpret_cast<Address>(&gate<Action::move_kind_pair, Vec3, int, Vec3, Address>);
    case Action::move_target_secondary:
        return reinterpret_cast<Address>(&gate<Action::move_target_secondary, Vec3, Address>);
    default:
        return 0;
    }
}
bool exchange(Address at, Address expected, Address desired) {
    DWORD protection = 0;
    if (!VirtualProtect(reinterpret_cast<void *>(at), sizeof(Address), PAGE_READWRITE, &protection))
        return false;
    const auto previous = InterlockedCompareExchangePointer(reinterpret_cast<void *volatile *>(at),
                                                            reinterpret_cast<void *>(desired),
                                                            reinterpret_cast<void *>(expected));
    DWORD ignored = 0;
    const bool restored =
        VirtualProtect(reinterpret_cast<void *>(at), sizeof(Address), protection, &ignored) != 0;
    return reinterpret_cast<Address>(previous) == expected && restored;
}
bool hook(Address object) {
    const auto type = class_name(object);
    const auto klass = value<Address>(object);
    std::vector<const mizuki_dumb::HookSpec *> specs;
    {
        std::lock_guard<std::mutex> lock(patch_mutex);
        const auto known = patches.find({klass, Action::move_mode});
        if (known != patches.end() && value<Address>(known->second.location) == known->second.replacement)
            return true;
    }
    std::lock_guard<std::mutex> lock(patch_mutex);
    bool direct = false;
    for (const auto &spec : mizuki_dumb::hooks)
        if (type == spec.type) {
            if (!spec.direct) {
                specs.push_back(&spec);
                continue;
            }
            auto &entry = direct_entries[spec.action];
            const auto replacement = thunk(spec.action);
            if (!replacement)
                return false;
            if (!install_direct(entry, spec.target, replacement))
                return false;

            direct = true;
        }
    if (specs.empty())
        return direct;
    unsigned layout = 0;

    std::set<Address> targets;
    for (auto s : specs) {
        if (!matches(s->target))
            return false;
        targets.insert(reinterpret_cast<Address>(api<void (*)()>(s->target)));
    }
    if (targets.size() < 2)
        return false;
    for (unsigned candidate = 0; candidate < 4096; candidate += sizeof(Address)) {
        bool valid = true;
        for (auto s : specs) {
            const auto at = klass + candidate + sizeof(Address) * s->slot, current = value<Address>(at);
            auto old = patches.find({klass, s->action});
            const auto target = reinterpret_cast<Address>(api<void (*)()>(s->target));
            if (current != target &&
                (old == patches.end() || old->second.location != at || current != old->second.replacement)) {
                valid = false;
                break;
            }
        }
        if (valid) {
            if (layout)
                return false;
            layout = candidate + 1;
        }
    }
    if (!layout)
        return false;
    --layout;

    for (auto s : specs) {
        const auto at = klass + layout + sizeof(Address) * s->slot, current = value<Address>(at);
        auto found = patches.find({klass, s->action});
        if (!matches(s->target))
            return false;
        const auto target = reinterpret_cast<Address>(api<void (*)()>(s->target));
        if (current != target && (found == patches.end() || current != found->second.replacement))
            return false;
    }
    for (auto s : specs) {
        const auto at = klass + layout + sizeof(Address) * s->slot,
                   target = reinterpret_cast<Address>(api<void (*)()>(s->target)),
                   replacement = thunk(s->action);
        if (!replacement)
            return false;
        auto key = std::make_pair(klass, s->action);
        patches.emplace(key, Patch{at, target, replacement});
        if (value<Address>(at) == replacement)
            continue;
        if (!exchange(at, target, replacement))
            return false;
    }
    return true;
}
std::vector<Address> enemies() {
    enemy_ids.clear();
    std::vector<Address> result;
    const auto manager = entity_manager();
    if (!manager)
        return result;
    const auto add = [&](Address entity, unsigned id) {
        if (entity && value<int>(entity + fields::entity_kind) == fields::monster_kind &&
            enemy_ids.emplace(entity, id).second)
            result.push_back(entity);
    };
    for (const auto offset : abi::entity_dictionaries) {
        const auto dict = value<Address>(manager + offset),
                   entries = value<Address>(dict + abi::entity_dictionary_entries);
        const auto capacity = value<std::uint64_t>(entries + abi::array_length);
        if (!entries || capacity > 100000)
            continue;
        for (std::size_t i = 0; i < capacity; ++i) {
            const auto at = entries + abi::array_data + abi::entry_stride * i;
            if (value<int>(at + abi::entry_hash) < 0)
                continue;
            const auto id = value<unsigned>(at + abi::entry_key);
            if (id)
                add(value<Address>(at + abi::entry_value), id);
        }
    }
    for (const auto offset : abi::entity_lists) {
        const auto list = value<Address>(manager + offset), items = value<Address>(list + abi::list_items);
        const auto size = value<int>(list + abi::list_count);
        if (!items || size < 0 || size > 100000 ||
            std::uint64_t(size) > value<std::uint64_t>(items + abi::array_length))
            continue;
        for (int i = 0; i < size; ++i)
            add(value<Address>(items + abi::array_data + sizeof(Address) * i), 0);
    }
    return result;
}
struct Modifier {
    Address owner, property;
    unsigned id;
    int handle;
    Address name;
};
std::vector<Modifier> modifiers;
struct PendingMove {
    Address controller, data, owner;
    unsigned id;
    bool blocked;
};
std::vector<PendingMove> pending_moves;
void stop_pending_move(Address controller, Address owner) {
    if (class_name(controller) != fields::enemy_controller_data_receiver)
        return;
    const auto data = value<Address>(controller + fields::enemy_controller_data);
    if (class_name(data) != fields::enemy_move_requested_receiver)
        return;
    const auto player = avatar();
    if (owner == player)
        return;
    for (const auto c : components(player))
        if (value<Address>(c + fields::component_owner) == player &&
            value<Address>(c + fields::enemy_controller_data) == data)
            return;
    if (std::none_of(pending_moves.begin(), pending_moves.end(), [&](const auto &m) {
            return m.controller == controller && m.data == data && m.owner == owner;
        }))
        pending_moves.push_back(
            {controller, data, owner, enemy_id(owner), value<bool>(data + fields::enemy_move_blocked)});
    store(data + fields::enemy_move_blocked, true);
    store(data + fields::enemy_move_requested, false);
    store(data + fields::enemy_move_vector, Vec3{});
}
Address endurance_name() {
    return matches(managed_string_ansi)
               ? api<Address (*)(const char *)>(managed_string_ansi)("Actor_EndureDelta")
               : 0;
}
bool valid(const Modifier &m, const std::vector<Address> &entities) {
    return std::find(entities.begin(), entities.end(), m.owner) != entities.end() &&
           enemy_id(m.owner) == m.id && value<Address>(m.owner + fields::entity_property) == m.property &&
           class_name(m.property) == fields::entity_property_value_class;
}
void remove(const Modifier &m) {
    const auto name = endurance_name();
    if (name)
        api<void (*)(Address, Address, int)>(endure_remove)(m.property, name, m.handle);
}
void restore(const std::vector<Address> &entities) {
    for (const auto &h : holds)
        if (std::find(entities.begin(), entities.end(), h.entity) != entities.end() && holding(h) &&
            native_alive(h.body, h.body_native))
            boolean(kinematic_set, h.body, h.kinematic);
    holds.clear();
    active.store(false, std::memory_order_release);
    {
        std::lock_guard<std::mutex> lock(patch_mutex);
        for (const auto &pair : patches) {
            const auto &p = pair.second;
            if (value<Address>(p.location) == p.replacement)
                exchange(p.location, p.replacement, p.original);
        }
    }
    for (const auto &m : modifiers)
        if (valid(m, entities))
            remove(m);
    modifiers.clear();
    for (const auto &m : pending_moves)
        if (std::find(entities.begin(), entities.end(), m.owner) != entities.end() &&
            enemy_id(m.owner) == m.id && value<Address>(m.controller + fields::component_owner) == m.owner &&
            value<Address>(m.controller + fields::enemy_controller_data) == m.data &&
            class_name(m.data) == fields::enemy_move_requested_receiver)
            store(m.data + fields::enemy_move_blocked, m.blocked);
    pending_moves.clear();
}
}

void mizuki_dumb_tick(bool enabled) {
    using namespace enemy_detail;
    if (!enabled && !active.load(std::memory_order_acquire) && modifiers.empty() && pending_moves.empty()) {
        state = FeatureState::Inactive;
        return;
    }
    const auto entities = enemies();
    if (!enabled) {
        restore(entities);
        state = FeatureState::Inactive;
        return;
    }
    const bool reactions = install_reactions();
    rebase_holds();
    holds.erase(std::remove_if(holds.begin(), holds.end(), [](const Hold &hold) { return !holding(hold); }),
                holds.end());
    const auto name = matches(endure_add) && matches(endure_remove) ? endurance_name() : 0;
    for (auto it = modifiers.begin(); it != modifiers.end();)
        if (!valid(*it, entities))
            it = modifiers.erase(it);
        else
            ++it;
    unsigned controlled = 0, resistant = 0, hit_blocked = 0;
    active.store(true, std::memory_order_release);
    for (const auto entity : entities) {
        hold_enemy(entity);
        bool input = false, hit = false;
        for (const auto c : components(entity)) {
            if (value<Address>(c + fields::component_owner) != entity)
                continue;
            stop_pending_move(c, entity);
            if (!hook(c))
                continue;
            const auto k = value<Address>(c);
            std::lock_guard<std::mutex> lock(patch_mutex);
            hit |= patches.count({k, Action::hit}) != 0;
            if (!hit && direct_entries.count(Action::hit)) {
                const auto type = class_name(c);
                for (const auto &spec : mizuki_dumb::hooks)
                    if (spec.direct && spec.action == Action::hit && type == spec.type &&
                        direct_entries.at(Action::hit).installed)
                        hit = true;
            }
            input |= patches.count({k, Action::move_mode}) != 0;
        }
        if (input)
            ++controlled;
        if (hit)
            ++hit_blocked;
        const auto property = value<Address>(entity + fields::entity_property);
        if (!name || class_name(property) != fields::entity_property_value_class ||
            value<Address>(property + fields::component_owner) != entity)
            continue;
        const auto found = std::find_if(modifiers.begin(), modifiers.end(), [&](const auto &m) {
            return m.owner == entity && m.property == property;
        });
        if (found == modifiers.end()) {

            const int handle =
                api<int (*)(Address, Address, float, int)>(endure_add)(property, name, -1.0e30f, 0);
            if (handle < 0)
                continue;
            modifiers.push_back({entity, property, enemy_id(entity), handle, name});
        }
        ++resistant;
    }
    if (!reactions)
        state = FeatureState::Partial;
    else if (entities.empty()) {
        state = FeatureState::Waiting;
    } else if (controlled != entities.size() || hit_blocked != entities.size() ||
               resistant != entities.size())
        state = FeatureState::Partial;
    else
        state = FeatureState::Active;
}
FeatureState mizuki_dumb_status() { return enemy_detail::state; }
void mizuki_dumb_hold_tick() {
    using namespace enemy_detail;
    if (!active.load(std::memory_order_acquire))
        return;
    rebase_holds();
    for (const auto &h : holds)
        if (holding(h))
            apply_hold(h);
}

void mizuki_training_hold_tick(unsigned id, mizuki_runtime::Vec3 anchor) {
    using namespace enemy_detail;
    using namespace mizuki_runtime;
    static unsigned held_id = 0;
    static Address held = 0, property = 0;
    static int endurance = -1;
    const auto manager = id || held_id ? entity_manager() : 0;

    struct Slot {
        unsigned key, offset;
        std::size_t index;
    };
    static Slot slot{};
    const auto find = [&](unsigned key) -> Address {
        if (!key || !manager)
            return 0;
        const auto lookup = [&](unsigned offset, bool hinted) -> Address {
            const auto dictionary = value<Address>(manager + offset);
            if (!dictionary)
                return 0;
            const auto entries = value<Address>(dictionary + abi::entity_dictionary_entries);
            if (!entries)
                return 0;
            const auto count = value<std::uint64_t>(entries + abi::array_length);
            if (count > 100000 || (hinted && slot.index >= count))
                return 0;
            const auto end = hinted ? slot.index + 1 : count;
            for (std::size_t index = hinted ? slot.index : 0; index < end; ++index) {
                const auto entry = entries + abi::array_data + index * abi::entry_stride;
                int hash;
                if (!read(entry + abi::entry_hash, hash) || hash < 0 ||
                    value<unsigned>(entry + abi::entry_key) != key)
                    continue;
                const auto entity = value<Address>(entry + abi::entry_value);
                if (entity && value<int>(entity + fields::entity_kind) == fields::monster_kind) {
                    if (key == id)
                        slot = {key, offset, index};
                    return entity;
                }
            }
            return 0;
        };
        if (slot.key == key) {
            if (const auto match = lookup(slot.offset, true))
                return match;
            slot = {};
        }
        for (const auto offset : abi::entity_dictionaries)
            if (const auto match = lookup(offset, false))
                return match;
        return 0;
    };
    const auto entity = find(id);
    if (held_id && (held_id != id || held != entity)) {
        const auto old = held_id == id ? entity : find(held_id);
        if (old && old == held && endurance >= 0 && matches(endure_remove) &&
            value<Address>(old + fields::entity_property) == property) {
            if (const auto name = endurance_name())
                api<void (*)(Address, Address, int)>(endure_remove)(property, name, endurance);
        }
        held_id = 0;
        held = property = 0;
        endurance = -1;
    }
    if (!entity || entity == avatar()) {
        slot = {};
        return;
    }
    held_id = id;
    held = entity;
    const auto candidate = value<Address>(entity + fields::entity_property);
    if (endurance < 0 && class_name(candidate) == fields::entity_property_value_class &&
        value<Address>(candidate + fields::component_owner) == entity && matches(endure_add) &&
        matches(endure_remove)) {
        if (const auto name = endurance_name()) {
            endurance = api<int (*)(Address, Address, float, int)>(endure_add)(candidate, name, -1.0e30f, 0);
            property = candidate;
        }
    }
    if (!matches(transform_get_position) || !matches(transform_set_position) || !matches(world_shift))
        return;
    const auto transform = value<Address>(entity + fields::entity_transform);
    if (!native(transform))
        return;
    const auto shift = api<Vec3 (*)()>(world_shift)();
    if (!finite(shift) || !finite(anchor))
        return;
    anchor = {anchor.x - shift.x, anchor.y - shift.y, anchor.z - shift.z};
    const auto current = position(transform);
    constexpr float threshold = 0.02f;
    if (std::abs(current.x - anchor.x) > threshold || std::abs(current.y - anchor.y) > threshold ||
        std::abs(current.z - anchor.z) > threshold) {
        const auto body = value<Address>(entity + fields::entity_body);
        if (native(body) && matches(body_position))
            api<void (*)(Address, Vec3 *)>(body_position)(body, &anchor);
        position(transform, anchor);
    }
}

void mizuki_noclip_rebase();
bool mizuki_teleport_to(float, float, float);
namespace teleport_detail {
using namespace mizuki_runtime;
using Point = mizuki_teleport::Point;
using Rect = mizuki_teleport::Rect;
struct Hit {
    Address collider_ptr;
    Vec3 point, normal;
    int face, internal_face;
    float distance;
    float uv[2];
    int collider, tag, surface, layer;
};
static_assert(offsetof(Hit, point) == 8 && offsetof(Hit, layer) == 0x40 && sizeof(Hit) == 0x48);
FeatureState state = FeatureState::Inactive;
std::atomic<bool> enabled{false}, allow_click{false};
MapEntryHook hook, world_hook, point_hook;
bool pending = false;
Point requested{};
thread_local Address click_context = 0;
std::mutex request_mutex;
ULONGLONG last_world_click = 0;
void queue(Point point) {
    std::lock_guard<std::mutex> lock(request_mutex);
    requested = point;
    pending = true;
}
bool capture_world_point(Address context, Point point) {
    if (mizuki_warp_client::busy())
        return false;
    if (!enabled.load(std::memory_order_acquire) || !allow_click.load(std::memory_order_acquire) ||
        click_context != context || class_name(context) != binding_types::map_click_world_owner ||
        !std::isfinite(point.x) || !std::isfinite(point.y) || std::abs(point.x) > 1000000 ||
        std::abs(point.y) > 1000000)
        return false;
    const auto ui = value<Address>(context + fields::world_map_ui),
               map = value<Address>(ui + fields::map_ui_map);
    if (class_name(ui) != "MonoLevelMapUI" || class_name(map) != "MonoLevelMap" ||
        !value<bool>(map + fields::map_active))
        return false;
    queue(point);
    return true;
}
void world_point(Address context, Point point, int argument, unsigned kind, Address method) {
    capture_world_point(context, point);
    reinterpret_cast<void (*)(Address, Point, int, unsigned, Address)>(point_hook.trampoline)(
        context, point, argument, kind, method);
}
bool compatible() {
    return matches(world_relative) && matches(map_gen_world) && matches(map_click) &&
           matches(map_screen_world) && matches(map_inverse_point) && matches(map_rect) &&
           matches(component_transform) && matches(transform_get_position) &&
           matches(transform_set_position) && matches(body_position) && matches(physics_raycast);
}
bool capture_click(Address context, Point screen) {
    if (mizuki_warp_client::busy())
        return false;
    if (!enabled.load(std::memory_order_acquire) || !allow_click.load(std::memory_order_acquire))
        return false;
    const auto type = class_name(context);
    const bool world = type == binding_types::map_click_world_owner;
    if (!world && type != binding_types::map_click_owner)
        return false;
    const auto page = value<Address>(context + (world ? fields::world_map_page : fields::legacy_map_page)),
               map_ui = value<Address>(context + (world ? fields::world_map_ui : fields::legacy_map_ui)),
               map = value<Address>(map_ui + fields::map_ui_map);
    if (class_name(page) != "MonoInLevelMapPage" || class_name(map_ui) != "MonoLevelMapUI" ||
        class_name(map) != "MonoLevelMap" || !value<bool>(map + fields::map_active))
        return false;
    const auto container = value<Address>(page + fields::map_page_container),
               rect_object = value<Address>(page + fields::map_page_rect);
    if (class_name(container) != "MonoLevelMapMarkContainer" || class_name(rect_object) != "RectTransform" ||
        !native(container) || !native(rect_object))
        return false;
    const auto rect_transform = api<Address (*)(Address)>(component_transform)(container),
               manager = ui_manager(), cam = value<Address>(manager + fields::ui_camera);
    if (class_name(rect_transform) != "RectTransform" || !native(rect_transform) ||
        class_name(cam) != "Camera" || !native(cam))
        return false;
    Vec3 world_point{}, local{};
    Rect visible{};
    if (!api<bool (*)(Address, Point, Address, Vec3 *)>(map_screen_world)(rect_transform, screen, cam,
                                                                          &world_point))
        return false;
    api<void (*)(Address, Vec3 *, Vec3 *)>(map_inverse_point)(rect_transform, &world_point, &local);
    api<void (*)(Address, Rect *)>(map_rect)(rect_object, &visible);
    Point destination{};
    if (!mizuki_teleport::destination(
            {local.x, local.y}, visible,
            value<Rect>(context + (world ? fields::world_map_rectangle : fields::legacy_map_rectangle)),
            destination))
        return false;
    {
        std::lock_guard<std::mutex> lock(request_mutex);
        if (!world && last_world_click && GetTickCount64() - last_world_click < 250)
            return false;
    }
    queue(destination);
    return true;
}
void map_clicked(Address context, Point screen, Address method) {

    capture_click(context, screen);
    reinterpret_cast<void (*)(Address, Point, Address)>(hook.trampoline)(context, screen, method);
}
void world_clicked(Address context, Point screen, Address method) {
    {
        std::lock_guard<std::mutex> lock(request_mutex);
        last_world_click = GetTickCount64();
        pending = false;
    }
    const auto previous = click_context;
    click_context = context;
    reinterpret_cast<void (*)(Address, Point, Address)>(world_hook.trampoline)(context, screen, method);
    click_context = previous;
}
}
void mizuki_teleport_tick(bool requested_enabled, bool input_allowed, HWND, bool) {
    using namespace teleport_detail;
    enabled.store(requested_enabled, std::memory_order_release);
    allow_click.store(input_allowed, std::memory_order_release);
    if (requested_enabled)
        mizuki_warp_client::prepare();
    if (mizuki_warp_client::busy()) {
        mizuki_warp_client::tick([](Vec3 relative, Vec3 shift, float &height) {
            Hit hit{};
            Vec3 start{relative.x, 10000.f - shift.y, relative.z}, down{0, -1, 0};
            if (!matches(physics_raycast) ||
                !api<bool (*)(Vec3, Vec3, Hit *, float)>(physics_raycast)(start, down, &hit, 20000.f) ||
                !finite(hit.point) || hit.normal.y < 0.5f || !std::isfinite(hit.distance) ||
                hit.distance < 0 || hit.distance > 20000)
                return false;
            height = hit.point.y;
            return true;
        });
        state = mizuki_warp_client::status;
        return;
    }
    if (!requested_enabled) {
        std::lock_guard<std::mutex> lock(request_mutex);
        pending = false;
        state = FeatureState::Inactive;
        return;
    }
    static const bool ready = compatible();
    if (!ready) {
        state = FeatureState::Blocked;
        return;
    }
#ifndef MIZUKI_RUNTIME_FIXTURE
    if (!hook.install(map_click, reinterpret_cast<Address>(&map_clicked))) {
        state = FeatureState::Blocked;
        return;
    }
    if (!world_hook.install(map_click_world, reinterpret_cast<Address>(&world_clicked))) {
        state = FeatureState::Blocked;
        return;
    }
    if (!point_hook.install(map_world_point, reinterpret_cast<Address>(&world_point))) {
        state = FeatureState::Blocked;
        return;
    }
#endif
    Point destination{};
    {
        std::lock_guard<std::mutex> lock(request_mutex);
        if (!pending) {
            if (state == FeatureState::Inactive)
                state = FeatureState::Active;
            return;
        }
        destination = requested;
        pending = false;
    }
    if (!input_allowed)
        return;
    const auto entity = avatar(), transform = value<Address>(entity + fields::entity_transform);
    if (!entity || class_name(transform) != "Transform" || !native(transform)) {
        state = FeatureState::Waiting;
        return;
    }
    const auto current = position(transform);
    if (!finite(current)) {
        state = FeatureState::Blocked;
        return;
    }

    Vec3 world{};
    api<Vec3 *(*)(Vec3 *, Point, Address)>(map_gen_world)(&world, destination, 0);
    if (!finite(world)) {
        state = FeatureState::Blocked;
        return;
    }
    Vec3 relative{};
    api<Vec3 *(*)(Vec3 *, Vec3 *, Address)>(world_relative)(&relative, &world, 0);
    if (!finite(relative)) {
        state = FeatureState::Blocked;
        return;
    }
    Vec3 start{relative.x, std::max(current.y + 1000.f, 2000.f), relative.z}, down{0, -1, 0};
    Hit hit{};
    const bool ground =
        api<bool (*)(Vec3, Vec3, Hit *, float)>(physics_raycast)(start, down, &hit, 20000.f) &&
        finite(hit.point) && std::isfinite(hit.distance) && hit.distance >= 0 && hit.distance <= 20000;
    const auto shift = matches(world_shift) ? api<Vec3 (*)()>(world_shift)() : Vec3{};
    const float height = ground ? hit.point.y + shift.y + 1.2f : current.y + shift.y + 200.f;
    world.y = height;
    if (!mizuki_warp_client::start(world)) {
        state = mizuki_warp_client::status;
        return;
    }
    state = FeatureState::Waiting;
}
FeatureState mizuki_teleport_status() { return teleport_detail::state; }
void mizuki_teleport_set_root(const wchar_t *root) {
    using namespace teleport_detail;
    mizuki_warp_client::directory = std::filesystem::path(root) / L"mouse teleport/private/warp";
    mizuki_warp_client::prepared = false;
}
bool mizuki_teleport_loading() {
    using namespace teleport_detail;
    return mizuki_warp_client::busy();
}
bool mizuki_teleport_to(float x, float y, float z) {
    using namespace teleport_detail;
    using namespace mizuki_runtime;
    Vec3 destination{x, y, z};
    if (!finite(destination) || std::abs(x) > 1000000 || std::abs(y) > 1000000 || std::abs(z) > 1000000 ||
        !matches(body_position) || !matches(transform_set_position))
        return false;
    const auto entity = avatar(), transform = value<Address>(entity + fields::entity_transform),
               body = value<Address>(entity + fields::entity_body);
    if (!entity || class_name(transform) != "Transform" || !native(transform) ||
        class_name(body) != "Rigidbody" || !native(body))
        return false;
    api<void (*)(Address, Vec3 *)>(body_position)(body, &destination);
    position(transform, destination);
    mizuki_noclip_rebase();
    return true;
}

namespace {
using namespace mizuki_runtime;
using CallbackHook = MapEntryHook;
CallbackHook before, after;
void (*frame_callback)() = nullptr;
void (*end_callback)() = nullptr;
thread_local bool reentered = false;
thread_local Address frame_camera = 0;
void pre(Address cam, Address method) {
    reinterpret_cast<void (*)(Address, Address)>(before.trampoline)(cam, method);
    if (reentered || !frame_callback || !matches(camera_main) || cam != camera())
        return;
    reentered = true;
    if (frame_camera && end_callback)
        end_callback();
    frame_camera = cam;
    frame_callback();
    reentered = false;
}
void post(Address cam, Address method) {

    if (!reentered && end_callback && cam == frame_camera) {
        reentered = true;
        end_callback();
        frame_camera = 0;
        reentered = false;
    }
    reinterpret_cast<void (*)(Address, Address)>(after.trampoline)(cam, method);
}
}
bool mizuki_install_render_frame(void (*frame)(), void (*end)()) {
#ifndef MIZUKI_RUNTIME_FIXTURE

    if (!mizuki_runtime::storage_slot())
        return false;
#endif
    if (!before.install(camera_pre_cull, reinterpret_cast<mizuki_runtime::Address>(&pre)) ||
        !after.install(camera_post_render, reinterpret_cast<mizuki_runtime::Address>(&post)))
        return false;
    frame_callback = frame;
    end_callback = end;
    return true;
}

#ifndef MIZUKI_BOSS_RUNTIME_FIXTURE
#endif
namespace {
std::uintptr_t image;
mizuki_boss::Resolved resolved;
std::uintptr_t model_classification_site;
std::vector<unsigned> runtime_extra_ids, profile_ids;

void load_runtime_boss_ids() {
    profile_ids.clear();

    if (const wchar_t *path = _wgetenv(L"MIZUKI_BOSS_PROFILE_PATH"); path && *path) {
        std::ifstream input{std::filesystem::path(path)};
        std::vector<unsigned> list;
        unsigned long long id;
        while (input >> std::ws && !input.eof()) {
            if (!(input >> id) || !id || id > std::numeric_limits<unsigned>::max() ||
                (!list.empty() && list.back() >= id)) {
                list.clear();
                break;
            }
            list.push_back(static_cast<unsigned>(id));
        }
        if (input.eof() && !input.bad())
            profile_ids.swap(list);
    }
    runtime_extra_ids.clear();
    std::vector<std::filesystem::path> candidates;
    if (const wchar_t *env_path = _wgetenv(L"MIZUKI_BOSS_IDS_PATH"); env_path && *env_path) {
        candidates.emplace_back(env_path);
    }
    HMODULE mod = nullptr;
    if (GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS |
                               GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                           reinterpret_cast<LPCWSTR>(&load_runtime_boss_ids), &mod) &&
        mod) {
        wchar_t path[32768]{};
        const DWORD len = GetModuleFileNameW(mod, path, std::size(path));
        if (len > 0 && len < std::size(path))
            candidates.push_back(std::filesystem::path(path).parent_path() / L"boss_presentation_ids.txt");
    }
    for (const auto &file : candidates) {
        std::ifstream in(file);
        if (!in)
            continue;
        std::string line;
        while (std::getline(in, line)) {
            std::size_t pos = 0;
            while (pos < line.size() && (line[pos] == ' ' || line[pos] == '\t' || line[pos] == '\r'))
                ++pos;
            if (pos >= line.size() || line[pos] < '0' || line[pos] > '9')
                continue;
            unsigned long val = 0;
            while (pos < line.size() && line[pos] >= '0' && line[pos] <= '9') {
                val = val * 10 + static_cast<unsigned long>(line[pos] - '0');
                ++pos;
            }
            if (val > 0 && val <= 0xFFFFFFFFul)
                runtime_extra_ids.push_back(static_cast<unsigned>(val));
        }
        break;
    }
    std::sort(runtime_extra_ids.begin(), runtime_extra_ids.end());
    runtime_extra_ids.erase(std::unique(runtime_extra_ids.begin(), runtime_extra_ids.end()),
                            runtime_extra_ids.end());
}

template <class T> bool get(std::uintptr_t at, T &value) {
    SIZE_T n{};
    return ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<void *>(at), &value, sizeof value, &n) &&
           n == sizeof value;
}
template <class T> T boss_value(std::uintptr_t at) {
    T result{};
    get(at, result);
    return result;
}
bool monster_entity(std::uintptr_t entity) {
    if (!entity)
        return false;
    const auto expected = boss_value<std::uintptr_t>(resolved.entity_klass_slot);
    if (expected && boss_value<std::uintptr_t>(entity) == expected)
        return true;
#ifndef MIZUKI_BOSS_RUNTIME_FIXTURE
    return boss_value<int>(entity + mizuki_runtime::fields::entity_kind) ==
           mizuki_runtime::fields::monster_kind;
#else
    return false;
#endif
}
unsigned missing_placement_boss(std::uintptr_t actor) {
    if (!image || !actor || !resolved.record)
        return 0;
    const auto &offsets = resolved.record->offsets;
    const auto combat = boss_value<std::uintptr_t>(actor + offsets.combat);
    const auto entity = combat ? boss_value<std::uintptr_t>(combat + offsets.entity) : 0;
    if (!monster_entity(entity))
        return 0;
    unsigned id = 0;
    std::uintptr_t placement = 0;
    if (!get(entity + offsets.monster_id, id) || !get(entity + offsets.placement, placement))
        return 0;
    return mizuki_boss::eligible_in(id, placement != 0, runtime_extra_ids, profile_ids) ? id : 0;
}
std::uint16_t rdu(std::uintptr_t at) {
    std::uint16_t v{};
    get(at, v);
    return v;
}
std::uint32_t rdu4(std::uintptr_t at) {
    std::uint32_t v{};
    get(at, v);
    return v;
}

bool rpm_fill(void *, std::uintptr_t rva, unsigned char *out, std::size_t size) {
    SIZE_T got{};
    return ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<void *>(image + rva), out, size, &got) &&
           got == size;
}
}
extern "C" const char *mizuki_boss_record_label() { return resolved.record ? resolved.record->client : ""; }
extern "C" bool mizuki_boss_gate_model_in_rcx() {
    return resolved.record && resolved.record->gate_model_in_rcx;
}
extern "C" std::uintptr_t mizuki_boss_presentation_pre_gate_site(unsigned *model_offset) {
    if (!image || !mizuki_boss_gate_model_in_rcx() || !model_offset)
        return 0;

    const unsigned char code[]{0x48, 0x8b, 0x88, 0, 0,    0,    0,    0x48, 0x85, 0xc9, 0x74, 0, 0xe8,
                               0,    0,    0,    0, 0x48, 0x8b, 0x56, 0,    0x84, 0xc0, 0x74, 0};
    const unsigned char wild[]{0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 1, 0, 1, 1, 1, 1, 0, 0, 0, 1, 0, 0, 0, 1};
    const mizuki_boss::BytePattern pattern{code, wild, sizeof code, 0, 0, 0};
    unsigned char tail[7]{};
    const auto gate = resolved.gate;
    const auto load = gate - resolved.record->gate.site_delta;
    if (!rpm_fill(nullptr, load - image, tail, sizeof tail))
        return 0;
    unsigned offset = 0;
    std::memcpy(&offset, tail + 3, sizeof offset);
    std::uintptr_t match = 0;
    for (auto at = load - 64; at + sizeof code <= load; ++at) {
        unsigned char bytes[sizeof code]{};
        if (!rpm_fill(nullptr, at - image, bytes, sizeof bytes) ||
            !mizuki_boss::pattern_matches(bytes, pattern))
            continue;
        unsigned candidate = 0;
        std::memcpy(&candidate, bytes + 3, sizeof candidate);
        if (candidate != offset || match)
            return 0;
        match = at + 21;
    }
    if (match)
        *model_offset = offset;
    return match;
}
extern "C" std::uintptr_t mizuki_boss_presentation_site(std::uintptr_t base) {
    image = 0;
    resolved = mizuki_boss::Resolved{};
    model_classification_site = 0;
    load_runtime_boss_ids();
    if (!base || rdu(base) != 0x5a4d)
        return 0;
    const std::uint32_t e_lfanew = rdu4(base + offsetof(IMAGE_DOS_HEADER, e_lfanew));
    if (rdu4(base + e_lfanew) != 0x00004550)
        return 0;
    image = base;
    mizuki_boss::Section sections[16]{};
    unsigned count = 0;
    const std::uint16_t total = rdu(base + e_lfanew + 6);
    const std::uint16_t optional = rdu(base + e_lfanew + 20);
    for (std::uint16_t i = 0; i < total && count < 16; ++i) {
        const std::uintptr_t entry = base + e_lfanew + 24 + optional + i * 40;
        const std::uint32_t rva = rdu4(entry + 12);
        const std::uint32_t size = rdu4(entry + 8);
        const std::uint32_t characters = rdu4(entry + 36);
        if (!rva || !size)
            continue;
        sections[count].start = rva;
        sections[count].size = size;
        sections[count].executable = (characters & 0x20000000u) != 0;
        ++count;
    }
    if (!count)
        return 0;
    const mizuki_boss::Reader reader{nullptr, rpm_fill};
    const auto &sites = mizuki_boss::locations;
    const auto &record = mizuki_boss::graph_record;
    if (std::strcmp(record.client, sites.record) != 0 ||
        !mizuki_boss::verify_site(reader, sites.presentation, record.presentation) ||
        !mizuki_boss::verify_site(reader, sites.gate, record.gate) ||
        !mizuki_boss::verify_site(reader, sites.gauge_init, record.gauge_init) ||
        !mizuki_boss::verify_site(reader, sites.gauge_update, record.gauge_update) ||
        !mizuki_boss::in_section(sections, count, sites.entity_klass_slot, false) ||
        !mizuki_boss::in_section(sections, count, sites.helper, true)) {
        resolved = {};
        image = 0;
        return 0;
    }
    resolved = {&record, sites.presentation, sites.gate, sites.gauge_init, sites.gauge_update,
                sites.entity_klass_slot, sites.helper};
    const auto classification =
        mizuki_boss::classification_site(reader, resolved.presentation, *resolved.record);
    if (!classification) {
        image = 0;
        return 0;
    }
    model_classification_site = base + classification;

    resolved.presentation += base;
    resolved.gate += base;
    resolved.gauge_init += base;
    resolved.gauge_update += base;
    resolved.entity_klass_slot += base;
    resolved.helper += base;
    return resolved.gate;
}
extern "C" std::uintptr_t mizuki_boss_presentation_init_site() { return model_classification_site; }
extern "C" std::uintptr_t mizuki_boss_gauge_init_site() { return image ? resolved.gauge_init : 0; }
extern "C" std::uintptr_t mizuki_boss_gauge_update_site() { return image ? resolved.gauge_update : 0; }
extern "C" bool mizuki_boss_gauge_fallback(std::uintptr_t gauge) {
    return missing_placement_boss(gauge) != 0;
}
extern "C" unsigned mizuki_boss_gauge_route_update(std::uintptr_t gauge) {

    const auto id = missing_placement_boss(gauge);
    if (!id || boss_value<unsigned char>(gauge + resolved.record->offsets.routing) == 1)
        return 0;
    *reinterpret_cast<unsigned char *>(gauge + resolved.record->offsets.routing) = 1;
    return id;
}
extern "C" unsigned mizuki_boss_presentation_registration(std::uintptr_t model) {
#if defined(MIZUKI_NATIVE_ENCOUNTER_UI) && !defined(MIZUKI_BOSS_RUNTIME_FIXTURE)

    if (model && resolved.record && mizuki_runtime::class_name(model) == mizuki_runtime::hud_model_class) {
        const auto &layout = resolved.record->offsets;
        auto combat = boss_value<std::uintptr_t>(model + layout.combat);
        auto entity = combat ? boss_value<std::uintptr_t>(combat + layout.entity) : 0;
        if (monster_entity(entity)) {
            auto monster = boss_value<unsigned>(entity + layout.monster_id);
            if (mizuki_boss::eligible_in(monster, false, runtime_extra_ids, profile_ids))
                mizuki_boss::candidate.store(model, std::memory_order_release);
        }
    }
#endif
    const auto id = missing_placement_boss(model);
    if (!id)
        return 0;
    const auto &klass = resolved.record->offsets;
    auto *bytes = reinterpret_cast<unsigned char *>(model);
    bytes[klass.classification] = 1;

    if (boss_value<unsigned>(model + klass.bar_kind) == 0)
        *reinterpret_cast<unsigned *>(model + klass.bar_kind) = 1;
    return id;
}
extern "C" bool mizuki_boss_presentation_fallback(std::uintptr_t model) {
    return mizuki_boss_presentation_registration(model) != 0;
}
extern "C" bool mizuki_boss_presentation_ready_fallback(std::uintptr_t owner, unsigned model_offset) {
    return owner && mizuki_boss_presentation_fallback(boss_value<std::uintptr_t>(owner + model_offset));
}

extern "C" unsigned mizuki_ping_display_sites(std::uintptr_t base, std::uintptr_t *out, unsigned capacity) {
    if (!base || !out || capacity < 2)
        return 0;
    const auto *dos = reinterpret_cast<const IMAGE_DOS_HEADER *>(base);
    if (dos->e_magic != IMAGE_DOS_SIGNATURE)
        return 0;
    const auto *nt = reinterpret_cast<const IMAGE_NT_HEADERS64 *>(base + dos->e_lfanew);
    if (nt->Signature != IMAGE_NT_SIGNATURE || nt->FileHeader.NumberOfSections > 96)
        return 0;
    const auto size = nt->OptionalHeader.SizeOfImage;
    const auto *sections = IMAGE_FIRST_SECTION(nt);
    std::vector<mizuki_ping::Site> sites;
    for (unsigned i = 0; i < nt->FileHeader.NumberOfSections; ++i) {
        if (!(sections[i].Characteristics & IMAGE_SCN_MEM_EXECUTE))
            continue;
        const auto rva = sections[i].VirtualAddress, length = sections[i].Misc.VirtualSize;
        if (rva > size || length > size - rva)
            return 0;
        const auto rows = mizuki_ping::scan(reinterpret_cast<const unsigned char *>(base + rva), length, rva);
        sites.insert(sites.end(), rows.begin(), rows.end());
    }
    const auto executable = [&](std::size_t rva) {
        for (unsigned i = 0; i < nt->FileHeader.NumberOfSections; ++i) {
            const auto &section = sections[i];
            if ((section.Characteristics & IMAGE_SCN_MEM_EXECUTE) && rva >= section.VirtualAddress &&
                rva - section.VirtualAddress < section.Misc.VirtualSize)
                return true;
        }
        return false;
    };
    if (!mizuki_ping::matching_pair(sites) || !executable(sites[0].formatter) || !executable(sites[0].setter))
        return 0;
    for (unsigned i = 0; i < 2; ++i)
        out[i] = base + sites[i].entry;
    return 2;
}

using RegisterCallback = bool (*)(void *);

namespace mizuki_ability_check_rt {

constexpr std::size_t kMaxSwitchIds = 16;
std::atomic<std::uint32_t> g_switch_ids[kMaxSwitchIds]{};
std::atomic<unsigned> g_switch_count{0};

constexpr char16_t kTargetLiteral[] = u"INFO_ABILITY_CHECK_FAIL";
constexpr auto kTargetLen = static_cast<std::int32_t>(sizeof(kTargetLiteral) / sizeof(char16_t) - 1);

struct PageCacheEntry {
    std::uintptr_t base = 0;
    std::uintptr_t end = 0;
    bool readable = false;
};

class SafeReader {
  public:
    bool is_readable(std::uintptr_t addr, std::size_t len) {
        if (addr < 0x10000u || addr > 0x7FFFFFFFFFFFu - len)
            return false;
        const std::uintptr_t end = addr + len;
        for (const auto &entry : cache_) {
            if (entry.base != 0 && addr >= entry.base && end <= entry.end) {
                return entry.readable;
            }
        }
        MEMORY_BASIC_INFORMATION mbi{};
        if (VirtualQuery(reinterpret_cast<LPCVOID>(addr), &mbi, sizeof(mbi)) == 0) {
            return false;
        }
        const DWORD prot = mbi.Protect & 0xFFu;
        const bool ok =
            (mbi.State == MEM_COMMIT) && !(mbi.Protect & (PAGE_GUARD | PAGE_NOACCESS)) &&
            (prot == PAGE_READONLY || prot == PAGE_READWRITE || prot == PAGE_WRITECOPY ||
             prot == PAGE_EXECUTE_READ || prot == PAGE_EXECUTE_READWRITE || prot == PAGE_EXECUTE_WRITECOPY);
        const auto reg_base = reinterpret_cast<std::uintptr_t>(mbi.BaseAddress);
        const auto reg_end = reg_base + mbi.RegionSize;
        cache_[next_] = PageCacheEntry{reg_base, reg_end, ok};
        next_ = (next_ + 1) % kCacheSize;
        return ok && end <= reg_end;
    }

    bool matches_il2cpp_literal(std::uintptr_t str_ptr) {
        constexpr auto length_offset = mizuki_runtime::fields::string_length;
        constexpr auto chars_offset = mizuki_runtime::fields::string_chars;
        constexpr std::size_t length_end = length_offset + sizeof(std::int32_t);
        constexpr std::size_t chars_end = chars_offset + kTargetLen * sizeof(char16_t);
        constexpr std::size_t kNeeded = length_end > chars_end ? length_end : chars_end;
        if ((str_ptr & 0x7u) != 0)
            return false;
        if (!is_readable(str_ptr, kNeeded))
            return false;

        std::int32_t len = 0;
        std::memcpy(&len, reinterpret_cast<const void *>(str_ptr + length_offset), sizeof(len));
        if (len != kTargetLen)
            return false;

        return std::memcmp(reinterpret_cast<const void *>(str_ptr + chars_offset), kTargetLiteral,
                           static_cast<std::size_t>(kTargetLen) * sizeof(char16_t)) == 0;
    }

  private:
    static constexpr std::size_t kCacheSize = 32;
    PageCacheEntry cache_[kCacheSize]{};
    std::size_t next_ = 0;
};

struct DataRange {
    std::size_t rva;
    std::size_t size;
};

bool collect_sections(std::uintptr_t base, std::size_t &image_size,
                      std::vector<mizuki_ability_check::ExecSection> &exec_sections,
                      std::vector<DataRange> &data_ranges) {
    const auto *dos = reinterpret_cast<const IMAGE_DOS_HEADER *>(base);
    if (dos->e_magic != IMAGE_DOS_SIGNATURE)
        return false;
    const auto *nt = reinterpret_cast<const IMAGE_NT_HEADERS64 *>(base + dos->e_lfanew);
    if (nt->Signature != IMAGE_NT_SIGNATURE || nt->OptionalHeader.Magic != IMAGE_NT_OPTIONAL_HDR64_MAGIC ||
        nt->FileHeader.NumberOfSections > 96) {
        return false;
    }
    image_size = nt->OptionalHeader.SizeOfImage;
    const auto *sections = IMAGE_FIRST_SECTION(nt);
    for (unsigned i = 0; i < nt->FileHeader.NumberOfSections; ++i) {
        const auto &sec = sections[i];
        const std::size_t rva = sec.VirtualAddress;
        const std::size_t vsize = sec.Misc.VirtualSize ? sec.Misc.VirtualSize : sec.SizeOfRawData;
        if (rva == 0 || rva >= image_size)
            continue;
        const std::size_t clamped = (vsize > image_size - rva) ? (image_size - rva) : vsize;
        if (clamped < 16)
            continue;

        if (sec.Characteristics & IMAGE_SCN_MEM_EXECUTE) {
            exec_sections.push_back(mizuki_ability_check::ExecSection{
                reinterpret_cast<const unsigned char *>(base + rva),
                clamped,
                rva,
            });
        } else if ((sec.Characteristics & IMAGE_SCN_MEM_READ) &&
                   (sec.Characteristics & IMAGE_SCN_MEM_WRITE)) {

            data_ranges.push_back(DataRange{rva, clamped});
        }
    }
    return !exec_sections.empty() && !data_ranges.empty();
}

std::vector<std::size_t> find_literal_slots(std::uintptr_t base, std::size_t image_size,
                                            const std::vector<DataRange> &data_ranges) {
    std::vector<std::size_t> slots;
    SafeReader reader;
    for (const auto &range : data_ranges) {
        std::size_t offset = 0;
        while (offset + sizeof(std::uintptr_t) <= range.size) {
            const std::uintptr_t slot_va = base + range.rva + offset;

            if (!reader.is_readable(slot_va, sizeof(std::uintptr_t))) {
                const std::size_t page_rem = 0x1000u - (slot_va & 0xFFFu);
                offset += page_rem;
                continue;
            }
            std::uintptr_t ptr = 0;
            std::memcpy(&ptr, reinterpret_cast<const void *>(slot_va), sizeof(ptr));

            if (ptr >= 0x10000u && !(ptr >= base && ptr < base + image_size)) {
                if (reader.matches_il2cpp_literal(ptr)) {
                    slots.push_back(range.rva + offset);
                }
            }
            offset += sizeof(std::uintptr_t);
        }
    }
    return slots;
}

DWORD WINAPI worker(void *context) {
    const auto register_callback = reinterpret_cast<RegisterCallback>(context);
    const auto base = reinterpret_cast<std::uintptr_t>(GetModuleHandleW(nullptr));
    if (!base)
        return 0;

    std::size_t image_size = 0;
    std::vector<mizuki_ability_check::ExecSection> exec_sections;
    std::vector<DataRange> data_ranges;
    if (!collect_sections(base, image_size, exec_sections, data_ranges)) {
        return 0;
    }

    for (unsigned attempt = 0; attempt < 180; ++attempt) {
        const auto slots = find_literal_slots(base, image_size, data_ranges);
        if (!slots.empty()) {
            const auto discovery = mizuki_ability_check::scan_guards(exec_sections, slots);
            if (discovery.code_switch_rva != 0 && !discovery.switch_ids.empty()) {
                const unsigned count = static_cast<unsigned>(discovery.switch_ids.size() > kMaxSwitchIds
                                                                 ? kMaxSwitchIds
                                                                 : discovery.switch_ids.size());
                for (unsigned i = 0; i < count; ++i) {
                    g_switch_ids[i].store(discovery.switch_ids[i], std::memory_order_relaxed);
                }
                g_switch_count.store(count, std::memory_order_release);

                void *target = reinterpret_cast<void *>(base + discovery.code_switch_rva);
                if (!register_callback(target)) {
                    return 0;
                }

                return 0;
            }
        }
        Sleep(500);
    }

    return 0;
}

}

extern "C" void mizuki_ability_check_bypass_start(RegisterCallback register_callback) {
    if (!register_callback)
        return;
    HANDLE thread = CreateThread(nullptr, 0, mizuki_ability_check_rt::worker,
                                 reinterpret_cast<void *>(register_callback), 0, nullptr);
    if (thread) {
        CloseHandle(thread);
    }
}

extern "C" std::uint8_t mizuki_ability_check_invoke(std::uint32_t switch_id, std::uintptr_t method_info,
                                                    std::uintptr_t original) {
    const unsigned count = mizuki_ability_check_rt::g_switch_count.load(std::memory_order_acquire);
    for (unsigned i = 0; i < count; ++i) {
        if (mizuki_ability_check_rt::g_switch_ids[i].load(std::memory_order_relaxed) == switch_id) {
            return 1;
        }
    }
    if (!original)
        return 0;
    using OriginalFn = std::uint8_t (*)(std::uint32_t, std::uintptr_t);
    return reinterpret_cast<OriginalFn>(original)(switch_id, method_info);
}

namespace mizuki_resolution {
using Set = void (*)(int, int, bool, int);
using Get = int (*)();
Set set_resolution = nullptr;
Get get_width = nullptr, get_height = nullptr;
UINT message = 0;
UINT_PTR timer = 0;
DWORD requested = 0, observed = 0;
bool applied = false;
ULONGLONG deadline = 0;
constexpr UINT_PTR subclass_id = 0x534352;
bool resolve() {
    auto *base = reinterpret_cast<unsigned char *>(GetModuleHandleW(nullptr));
    const auto *dos = reinterpret_cast<const IMAGE_DOS_HEADER *>(base);
    if (dos->e_magic != IMAGE_DOS_SIGNATURE)
        return false;
    const auto *pe = reinterpret_cast<const IMAGE_NT_HEADERS64 *>(base + dos->e_lfanew);
    if (pe->Signature != IMAGE_NT_SIGNATURE || pe->OptionalHeader.Magic != IMAGE_NT_OPTIONAL_HDR64_MAGIC)
        return false;
    using namespace mizuki_runtime;
    const auto valid = [&](const Binding &binding) {
        return binding.rva && binding.rva < pe->OptionalHeader.SizeOfImage &&
               sizeof(binding.bytes) <= pe->OptionalHeader.SizeOfImage - binding.rva &&
               std::memcmp(base + binding.rva, binding.bytes, sizeof binding.bytes) == 0;
    };
    if (!valid(screen_set_resolution) || !valid(screen_get_width) || !valid(screen_get_height))
        return false;
    set_resolution = reinterpret_cast<Set>(base + screen_set_resolution.rva);
    get_width = reinterpret_cast<Get>(base + screen_get_width.rva);
    get_height = reinterpret_cast<Get>(base + screen_get_height.rva);
    return true;
}
void CALLBACK tick(HWND window, UINT, UINT_PTR, DWORD) {
    if (!requested)
        return;
    if (GetTickCount64() > deadline) {
        KillTimer(window, timer);
        timer = 0;
        requested = 0;
        return;
    }
    if (!applied) {
        applied = true;
        set_resolution(LOWORD(requested), HIWORD(requested), false, 0);
        return;
    }
    const int width = get_width(), height = get_height();
    if (width > 0 && width <= 16384 && height > 0 && height <= 16384)
        observed = MAKELONG(width, height);
    if (observed == requested) {
        KillTimer(window, timer);
        timer = 0;
    }
}
LRESULT CALLBACK proc(HWND window, UINT msg, WPARAM w, LPARAM l, UINT_PTR, DWORD_PTR) {
    if (msg == message) {
        if (l == 2)
            return observed;
        if (l == 3) {
            if (!observed || observed != requested || observed != static_cast<DWORD>(w))
                return 0;
            wchar_t path[32768]{};
            const auto size = GetEnvironmentVariableW(L"MIZUKI_SCREEN_PRESENTATION_WIN", path, 32768);
            if (!size || size >= 32768)
                return 0;
            const auto flag = CreateFileW(path, GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_DELETE, nullptr,
                                          OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr);
            if (flag == INVALID_HANDLE_VALUE)
                return 0;
            CloseHandle(flag);
            return 1;
        }
        const int width = LOWORD(w), height = HIWORD(w);
        if (l != 1 || width < 320 || height < 240 || width > 16384 || height > 16384 || !set_resolution)
            return 0;
        requested = static_cast<DWORD>(w);
        observed = 0;
        applied = false;
        deadline = GetTickCount64() + 10000;
        if (timer)
            KillTimer(window, timer);
        timer = SetTimer(window, 0x534352, 50, tick);
        return timer ? 1 : 0;
    }
    if (msg == WM_NCDESTROY) {
        if (timer)
            KillTimer(window, timer);
        timer = 0;
        RemoveWindowSubclass(window, proc, subclass_id);
    }
    return DefSubclassProc(window, msg, w, l);
}
HWND game = nullptr;
std::atomic<HHOOK> hook{nullptr};
LRESULT CALLBACK install(int code, WPARAM w, LPARAM l) {
    if (code >= 0 && hook.load()) {
        auto *event = reinterpret_cast<CWPSTRUCT *>(l);
        if (event->hwnd == game) {
            SetWindowSubclass(game, proc, subclass_id, 0);
            auto old = hook.exchange(nullptr);
            UnhookWindowsHookEx(old);
        }
    }
    return CallNextHookEx(nullptr, code, w, l);
}
BOOL CALLBACK find(HWND window, LPARAM) {
    DWORD pid = 0;
    GetWindowThreadProcessId(window, &pid);
    wchar_t cls[128]{};
    GetClassNameW(window, cls, 128);
    if (pid == GetCurrentProcessId() && IsWindowVisible(window) && !GetWindow(window, GW_OWNER) &&
        !std::wcscmp(cls, L"UnityWndClass")) {
        game = window;
        return FALSE;
    }
    return TRUE;
}
DWORD WINAPI worker(void *) {
    if (!resolve()) {
        return 1;
    }
    message = RegisterWindowMessageW(L"mizuki.ScreenResolution.v1");
    if (!message)
        return 1;
    for (unsigned i = 0; i < 600 && !game; ++i) {
        EnumWindows(find, 0);
        if (!game)
            Sleep(500);
    }
    if (!game)
        return 1;

    const auto thread = GetWindowThreadProcessId(game, nullptr);
    hook = SetWindowsHookExW(WH_CALLWNDPROC, install, nullptr, thread);
    if (!hook) {
        return 1;
    }
    DWORD_PTR result = 0;
    SendMessageTimeoutW(game, WM_NULL, 0, 0, SMTO_ABORTIFHUNG, 2000, &result);
    return 0;
}
}
extern "C" void mizuki_screen_resolution_start() {
    auto thread = CreateThread(nullptr, 0, mizuki_resolution::worker, nullptr, 0, nullptr);
    if (thread)
        CloseHandle(thread);
}

extern "C" bool mizuki_local_shop_sites(std::uintptr_t *sites, std::size_t count) {
    using namespace mizuki_runtime;
    static_assert(same_target_image(target_image_sha256, shop::image_sha256));
    constexpr Binding entries[] = {shop::invoke,  shop::make_string, shop::receive,
                                   shop::request, shop::price,       shop::currency};
    if (!sites || count != std::size(entries))
        return false;
    for (const auto &entry : entries)
        if (!matches(entry))
            return false;
    for (std::size_t i = 0; i < count; ++i)
        sites[i] = image_base() + entries[i].rva;
    return true;
}

namespace {
using MakeString = void *(*)(const char *);
using InvokeStringAction = void (*)(void *, void *, void *);
constexpr wchar_t product_path[] = L"/local-shop/sdk-products";
constexpr std::size_t max_response_size = 64 * 1024;
constexpr char failure[] = R"({"ret":-1,"msg":"","data":[]})";

struct HttpHandle {
    HINTERNET value;
    ~HttpHandle() {
        if (value)
            WinHttpCloseHandle(value);
    }
};

std::string read_product_catalog() {
    std::array<wchar_t, 128> origin{};
    const auto length = GetEnvironmentVariableW(L"MIZUKI_DISPATCH_URL", origin.data(), origin.size());
    if (length == 0 || length >= origin.size())
        return {};
    URL_COMPONENTS url{};
    url.dwStructSize = sizeof(url);
    url.dwSchemeLength = url.dwHostNameLength = url.dwUrlPathLength = url.dwExtraInfoLength = DWORD(-1);
    if (!WinHttpCrackUrl(origin.data(), length, 0, &url) || url.nScheme != INTERNET_SCHEME_HTTP || !url.nPort)
        return {};
    const std::wstring host(url.lpszHostName, url.dwHostNameLength);
    if (host != L"127.0.0.1" && host != L"::1" && host != L"[::1]")
        return {};
    const HttpHandle session{
        WinHttpOpen(L"astralia local shop", WINHTTP_ACCESS_TYPE_NO_PROXY, nullptr, nullptr, 0)};
    if (!session.value || !WinHttpSetTimeouts(session.value, 300, 300, 500, 500))
        return {};
    const HttpHandle connection{WinHttpConnect(session.value, host.c_str(), url.nPort, 0)};
    if (!connection.value)
        return {};
    const HttpHandle request{WinHttpOpenRequest(connection.value, L"GET", product_path, nullptr,
                                                WINHTTP_NO_REFERER, WINHTTP_DEFAULT_ACCEPT_TYPES, 0)};
    if (!request.value)
        return {};
    DWORD redirects = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
    if (!WinHttpSetOption(request.value, WINHTTP_OPTION_REDIRECT_POLICY, &redirects, sizeof(redirects)) ||
        !WinHttpSendRequest(request.value, nullptr, 0, nullptr, 0, 0, 0) ||
        !WinHttpReceiveResponse(request.value, nullptr))
        return {};
    DWORD status = 0;
    DWORD status_size = sizeof(status);
    if (!WinHttpQueryHeaders(request.value, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                             WINHTTP_HEADER_NAME_BY_INDEX, &status, &status_size, WINHTTP_NO_HEADER_INDEX) ||
        status != 200)
        return {};

    std::string body;
    std::array<char, 4096> buffer;
    DWORD read = 0;
    do {
        if (!WinHttpReadData(request.value, buffer.data(), buffer.size(), &read) ||
            read > max_response_size - body.size())
            return {};
        body.append(buffer.data(), read);
    } while (read != 0);
    const auto response = nlohmann::json::parse(body, nullptr, false);
    if (!response.is_object() || !response.contains("ret") || response["ret"] != 0 ||
        !response.contains("data") || !response["data"].is_array() || response["data"].empty())
        return {};

    return response.dump(-1, ' ', true);
}
}

extern "C" bool mizuki_local_shop_complete_payment(void *callback, std::uintptr_t success) {
    if (!callback || !success)
        return false;
    using QueueSdkResult = void (*)(int, void *, void *, void *);
    reinterpret_cast<QueueSdkResult>(success)(0, nullptr, callback, nullptr);
    return true;
}

extern "C" bool mizuki_local_shop_reply(void *callback, std::uintptr_t make_string,
                                        std::uintptr_t invoke_action) {
    if (!callback || !make_string || !invoke_action)
        return false;
    std::string body;
    try {
        body = read_product_catalog();
    } catch (...) {
        body.clear();
    }
    auto *result = reinterpret_cast<MakeString>(make_string)(body.empty() ? failure : body.c_str());
    if (!result)
        return false;
    reinterpret_cast<InvokeStringAction>(invoke_action)(callback, result, nullptr);
    return !body.empty();
}

extern "C" bool mizuki_local_shop_update_manager(void *manager, std::uintptr_t make_string,
                                                 std::uintptr_t receive_products) {
    if (!manager || !make_string || !receive_products)
        return false;
    std::string body;
    try {
        body = read_product_catalog();
    } catch (...) {
        return false;
    }
    if (body.empty())
        return false;
    auto *result = reinterpret_cast<MakeString>(make_string)(body.c_str());
    if (!result)
        return false;
    using Receive = void (*)(void *, void *);
    reinterpret_cast<Receive>(receive_products)(manager, result);
    return true;
}

namespace mizuki_beyond {

using mizuki_runtime::Address;
using mizuki_runtime::Binding;

struct ArchiveBindings {
    std::string image_sha256, builder_class, stage_manager_class, archive_wrapper_class;
    unsigned global_slot = 0, editor_manager_field = 0, stage_manager_field = 0;
    unsigned builder_class_slot = 0, metadata_token = 0;
    std::uint64_t builder_argument = 0;
    Binding allocation_witness{}, load_metadata{}, allocate_builder{}, construct_builder{};
    Binding current_stage{}, build_archive{}, serialize_archive{};
};

struct PlaybackBindings {
    std::string manager_class, package_class;
    unsigned manager_field = 0, serializer_argument = 0;
    bool builder_argument = false;
    Binding build{}, prepare{}, serialize{};
};

class ArchiveNotReady : public std::runtime_error {
    using std::runtime_error::runtime_error;
};

inline void require_binding(const Binding &binding) {
    if (!binding.rva || !mizuki_runtime::matches(binding))
        throw std::runtime_error("");
}

inline std::vector<unsigned char> copy_archive_bytes(Address managed_bytes, std::size_t output_limit) {
    using namespace mizuki_runtime;
    if (!managed_bytes || class_name(managed_bytes) != "Byte[]")
        throw std::runtime_error("");
    Address size = 0;
    if (!read(managed_bytes + abi::array_length, size) || !size || size > output_limit)
        throw std::runtime_error("");

    std::vector<unsigned char> payload(size);
    SIZE_T copied = 0;
    if (!ReadProcessMemory(GetCurrentProcess(),
                           reinterpret_cast<const void *>(managed_bytes + abi::array_data), payload.data(),
                           payload.size(), &copied) ||
        copied != payload.size())
        throw std::runtime_error("");
    return payload;
}

inline std::vector<unsigned char> serialize_current_archive(const ArchiveBindings &bindings,
                                                            std::uint32_t expected_stage,
                                                            std::size_t output_limit,
                                                            const PlaybackBindings *playback = nullptr) {
    using namespace mizuki_runtime;
    if (!expected_stage || !output_limit)
        throw std::runtime_error("");
    if (bindings.image_sha256 != target_image_sha256)
        throw std::runtime_error("");
    if (!bindings.global_slot || !bindings.editor_manager_field || !bindings.stage_manager_field ||
        !bindings.builder_class_slot || !bindings.metadata_token || bindings.builder_class.empty() ||
        bindings.stage_manager_class.empty() || bindings.archive_wrapper_class.empty())
        throw std::runtime_error("");

    require_binding(bindings.allocation_witness);
    require_binding(bindings.load_metadata);
    require_binding(bindings.allocate_builder);
    require_binding(bindings.construct_builder);
    require_binding(bindings.current_stage);
    require_binding(bindings.build_archive);
    require_binding(bindings.serialize_archive);

    const auto globals = value<Address>(image_base() + bindings.global_slot);
    if (!globals || !value<Address>(globals + bindings.editor_manager_field))
        throw ArchiveNotReady("");
    const auto stage_manager = value<Address>(globals + bindings.stage_manager_field);
    if (!stage_manager || class_name(stage_manager) != bindings.stage_manager_class)
        throw std::runtime_error("");
    if (api<std::uint32_t (*)(Address)>(bindings.current_stage)(stage_manager) != expected_stage)
        throw ArchiveNotReady("");

    if (playback) {
        require_binding(playback->build);
        require_binding(playback->prepare);
        require_binding(playback->serialize);
        if (!playback->manager_field || playback->manager_class.empty() || playback->package_class.empty())
            throw std::runtime_error("");
        const auto manager = value<Address>(globals + playback->manager_field);
        if (!manager || class_name(manager) != playback->manager_class)
            throw ArchiveNotReady("");
        const auto package =
            api<Address (*)(Address, bool)>(playback->build)(manager, playback->builder_argument);
        if (!package || class_name(package) != playback->package_class)
            throw std::runtime_error("");
        api<void (*)(Address, Address)>(playback->prepare)(manager, package);
        const auto data = api<Address (*)(Address, unsigned, Address)>(playback->serialize)(
            manager, playback->serializer_argument, package);
        return copy_archive_bytes(data, output_limit);
    }

    api<void (*)(unsigned)>(bindings.load_metadata)(bindings.metadata_token);
    const auto klass = value<Address>(image_base() + bindings.builder_class_slot);
    if (!klass || managed_class_name(klass) != bindings.builder_class)
        throw std::runtime_error("");
    const auto builder = api<Address (*)(Address)>(bindings.allocate_builder)(klass);
    if (!builder || value<Address>(builder) != klass)
        throw std::runtime_error("");
    api<void (*)(Address)>(bindings.construct_builder)(builder);
    const auto archive =
        api<Address (*)(Address, std::uint64_t)>(bindings.build_archive)(builder, bindings.builder_argument);
    if (!archive || class_name(archive) != bindings.archive_wrapper_class)
        throw std::runtime_error("");

    const auto managed_bytes = api<Address (*)(Address)>(bindings.serialize_archive)(archive);
    return copy_archive_bytes(managed_bytes, output_limit);
}

}

namespace mizuki_beyond {
namespace {

namespace fs = std::filesystem;
using Json = nlohmann::json;

Json load_json(const fs::path &path, std::uintmax_t limit) {
    if (fs::file_size(path) > limit)
        throw std::runtime_error("");
    std::ifstream input(path, std::ios::binary);
    return Json::parse(input);
}

template <class Number> Number bounded_unsigned(const Json &json) {
    if (!json.is_number_unsigned() || json.get<std::uint64_t>() > std::numeric_limits<Number>::max())
        throw std::runtime_error("");
    return json.get<Number>();
}

Binding read_binding(const Json &json) {
    Binding binding{};
    binding.rva = bounded_unsigned<unsigned>(json.at("rva"));
    const auto &guard = json.at("guard");
    if (!guard.is_array() || guard.size() != sizeof(binding.bytes))
        throw std::runtime_error("");
    for (std::size_t i = 0; i < guard.size(); ++i)
        binding.bytes[i] = bounded_unsigned<unsigned char>(guard.at(i));
    return binding;
}

ArchiveBindings load_bindings(const Json &json) {
    if (json.at("schema") != "mizuki.beyond-archive-bindings/2")
        throw std::runtime_error("");
    const auto &runtime = json.at("runtime");
    const auto &bindings = json.at("bindings");
    ArchiveBindings profile;
    profile.image_sha256 = json.at("executable_sha256").get<std::string>();
    profile.archive_wrapper_class = json.at("archive_wrapper_type").get<std::string>();
    profile.builder_class = runtime.at("builder_class").get<std::string>();
    profile.stage_manager_class = runtime.at("stage_manager_class").get<std::string>();
    profile.global_slot = bounded_unsigned<unsigned>(runtime.at("global_slot"));
    profile.editor_manager_field = bounded_unsigned<unsigned>(runtime.at("editor_manager_field"));
    profile.stage_manager_field = bounded_unsigned<unsigned>(runtime.at("stage_manager_field"));
    profile.builder_class_slot = bounded_unsigned<unsigned>(runtime.at("builder_class_slot"));
    profile.metadata_token = bounded_unsigned<unsigned>(runtime.at("metadata_token"));
    profile.builder_argument = bounded_unsigned<std::uint64_t>(runtime.at("builder_argument"));
    profile.allocation_witness = read_binding(runtime.at("allocation_witness"));
    profile.load_metadata = read_binding(bindings.at("load_builder_metadata"));
    profile.allocate_builder = read_binding(bindings.at("allocate_builder"));
    profile.construct_builder = read_binding(bindings.at("construct_builder"));
    profile.current_stage = read_binding(bindings.at("current_stage"));
    profile.build_archive = read_binding(bindings.at("build_archive"));
    profile.serialize_archive = read_binding(bindings.at("serialize_archive"));
    return profile;
}

PlaybackBindings load_playback(const Json &profile) {
    const auto &json = profile.at("playback");
    const auto builder_argument = bounded_unsigned<unsigned>(json.at("builder_argument"));
    if (builder_argument > 1)
        throw std::runtime_error("");
    return {json.at("manager_class"),
            json.at("package_class"),
            bounded_unsigned<unsigned>(json.at("manager_field")),
            bounded_unsigned<unsigned>(json.at("serializer_argument")),
            builder_argument != 0,
            read_binding(json.at("build")),
            read_binding(json.at("prepare")),
            read_binding(json.at("serialize"))};
}

void write_file(const fs::path &path, std::string_view data) {
    auto temporary = path;
    temporary += L".tmp";
    {
        std::ofstream output(temporary, std::ios::binary | std::ios::trunc);
        output.exceptions(std::ios::failbit | std::ios::badbit);
        output.write(data.data(), data.size());
        output.close();
    }
    if (!MoveFileExW(temporary.c_str(), path.c_str(), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH))
        throw std::runtime_error("");
}

void report(const fs::path &status_path, std::uint64_t request, const char *state, std::string detail) {
    static std::string last_status;
    const std::string status =
        Json{{"request", request}, {"state", state}, {"detail", std::move(detail)}}.dump(2) + "\n";
    if (status == last_status && fs::exists(status_path))
        return;
    write_file(status_path, status);
    last_status = status;
}

}

void export_tick(const fs::path &runtime_root) {
    static ULONGLONG last_poll = 0;
    const auto now = GetTickCount64();
    if (now - last_poll < 500 || runtime_root.empty())
        return;
    last_poll = now;

    const auto directory = runtime_root / L"ugc/private";
    const auto pending = directory / L"export.request.json";
    const auto active = directory / L"export.active.json";
    const auto status = directory / L"export.status.json";
    std::uint64_t request = 0;
    try {
        if (!fs::exists(active)) {
            if (!fs::is_regular_file(pending))
                return;
            fs::rename(pending, active);
        }
        const auto command = load_json(active, 1024);
        request = bounded_unsigned<std::uint64_t>(command.at("request"));
        const auto slot = bounded_unsigned<std::uint32_t>(command.at("slot"));
        if (!request || !slot)
            throw std::runtime_error("");
        const auto kind = command.value("kind", std::string("editor"));
        if (kind != "editor" && kind != "playback")
            throw std::runtime_error("");
        const bool runtime = kind == "playback";
        const auto filename = runtime ? L"playback-" + std::to_wstring(request) + L".bin"
                                      : L"archive-" + std::to_wstring(request) + L".pb";
        const auto output = directory / filename;
        if (fs::exists(output))
            throw std::runtime_error("");
        const auto generated = load_json(runtime_root / L"metadata/beyond-archive-bindings.json", 64 * 1024);
        const auto profile = load_bindings(generated);
        const auto playback = runtime ? load_playback(generated) : PlaybackBindings{};
        const auto payload =
            serialize_current_archive(profile, slot, 128 * 1024 * 1024, runtime ? &playback : nullptr);
        write_file(output, {reinterpret_cast<const char *>(payload.data()), payload.size()});
        report(status, request, "exported", std::to_string(payload.size()));
        fs::remove(active);
    } catch (const ArchiveNotReady &) {
        try {
            report(status, request, "waiting_for_editor", {});
        } catch (const std::exception &) {
        }
    } catch (const std::exception &) {
        try {
            report(status, request, "failed", {});
            fs::remove(active);
        } catch (const std::exception &) {
        }
    }
}

}

namespace client_detail {
struct Handle {
    HANDLE value = nullptr;
    ~Handle() {
        if (value && value != INVALID_HANDLE_VALUE)
            CloseHandle(value);
    }
};
std::string digest(const wchar_t *path) {
    Handle file;
    file.value = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                             nullptr, OPEN_EXISTING, 0, nullptr);
    if (file.value == INVALID_HANDLE_VALUE)
        return {};
    BCRYPT_ALG_HANDLE algorithm = nullptr;
    BCRYPT_HASH_HANDLE hash = nullptr;
    std::string result;
    if (BCryptOpenAlgorithmProvider(&algorithm, BCRYPT_SHA256_ALGORITHM, nullptr, 0) < 0)
        return {};
    if (BCryptCreateHash(algorithm, &hash, nullptr, 0, nullptr, 0, 0) >= 0) {
        std::vector<unsigned char> buffer(1024 * 1024);
        DWORD count = 0;
        bool ok = true;
        for (;;) {
            if (!ReadFile(file.value, buffer.data(), static_cast<DWORD>(buffer.size()), &count, nullptr)) {
                ok = false;
                break;
            }
            if (!count)
                break;
            if (BCryptHashData(hash, buffer.data(), count, 0) < 0) {
                ok = false;
                break;
            }
        }
        std::array<unsigned char, 32> bytes{};
        if (ok && BCryptFinishHash(hash, bytes.data(), bytes.size(), 0) >= 0) {
            constexpr char digits[] = "0123456789abcdef";
            for (auto b : bytes) {
                result += digits[b >> 4];
                result += digits[b & 15];
            }
        }
        BCryptDestroyHash(hash);
    }
    BCryptCloseAlgorithmProvider(algorithm, 0);
    return result;
}
}
void mizuki_fog_tick(bool enabled) {
    static mizuki_menu::Fog fog;
    if (!enabled && !fog.active)
        return;
    if (mizuki_runtime::matches(mizuki_runtime::fog_get) && mizuki_runtime::matches(mizuki_runtime::fog_set))
        fog.tick(enabled, mizuki_runtime::api<bool (*)()>(mizuki_runtime::fog_get),
                 mizuki_runtime::api<void (*)(bool)>(mizuki_runtime::fog_set));
}

namespace mizuki_menu {
inline bool paint_tab(HWND window, HFONT font, bool opened) {
    RECT rect{};
    GetWindowRect(window, &rect);
    const int width = rect.right - rect.left, height = rect.bottom - rect.top;
    if (width <= 0 || height <= 0)
        return false;
    const auto screen = GetDC(nullptr), dc = CreateCompatibleDC(screen);
    BITMAPINFO info{};
    info.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    info.bmiHeader.biWidth = width;
    info.bmiHeader.biHeight = -height;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB;
    std::uint32_t *pixels = nullptr;
    const auto bitmap =
        CreateDIBSection(screen, &info, DIB_RGB_COLORS, reinterpret_cast<void **>(&pixels), nullptr, 0);
    if (!dc || !bitmap) {
        if (dc)
            DeleteDC(dc);
        if (bitmap)
            DeleteObject(bitmap);
        ReleaseDC(nullptr, screen);
        return false;
    }
    const auto old_bitmap = SelectObject(dc, bitmap), old_font = SelectObject(dc, font);
    std::fill(pixels, pixels + width * height, 0);
    SetBkMode(dc, TRANSPARENT);
    SetTextColor(dc, RGB(255, 255, 255));
    RECT label{25, 0, width - 8, height};
    DrawTextW(dc, L"mizuki", -1, &label, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    const int middle = height / 2;
    POINT triangle[3];
    if (opened) {
        triangle[0] = {9, middle - 3};
        triangle[1] = {17, middle - 3};
        triangle[2] = {13, middle + 3};
    } else {
        triangle[0] = {10, middle - 4};
        triangle[1] = {10, middle + 4};
        triangle[2] = {16, middle};
    }
    const auto brush = GetStockObject(WHITE_BRUSH), pen = GetStockObject(WHITE_PEN);
    const auto old_brush = SelectObject(dc, brush), old_pen = SelectObject(dc, pen);
    Polygon(dc, triangle, 3);
    SelectObject(dc, old_brush);
    SelectObject(dc, old_pen);
    GdiFlush();
    const int radius = std::min(6, std::max(3, height / 5));
    for (int y = 0; y < height; ++y)
        for (int x = 0; x < width; ++x) {
            const int cx = x < radius            ? radius
                           : x >= width - radius ? width - radius - 1
                                                 : x,
                      cy = y < radius             ? radius
                           : y >= height - radius ? height - radius - 1
                                                  : y;
            const bool inside = (x - cx) * (x - cx) + (y - cy) * (y - cy) <= radius * radius;
            const unsigned coverage = pixels[y * width + x] & 255u, bg = inside ? 100u : 0u,
                           a = coverage + bg * (255 - coverage) / 255;
            const auto channel = [&](unsigned c) { return coverage + c * bg * (255 - coverage) / 65025; };
            pixels[y * width + x] = (a << 24) | (channel(20) << 16) | (channel(35) << 8) | channel(62);
        }
    POINT position{rect.left, rect.top}, origin{};
    SIZE size{width, height};
    BLENDFUNCTION blend{AC_SRC_OVER, 0, 255, AC_SRC_ALPHA};
    const bool ok =
        UpdateLayeredWindow(window, screen, &position, &size, dc, &origin, 0, &blend, ULW_ALPHA) != 0;
    SelectObject(dc, old_font);
    SelectObject(dc, old_bitmap);
    DeleteObject(bitmap);
    DeleteDC(dc);
    ReleaseDC(nullptr, screen);
    return ok;
}
}

namespace {
using namespace mizuki_menu;
constexpr UINT start_message = WM_APP + 0x537;
constexpr UINT layout_message = start_message + 1;
constexpr UINT_PTR timer_id = 0x4d5a4b49;
HWND game = nullptr, panel = nullptr, tab = nullptr;
WNDPROC previous = nullptr;
HFONT font = nullptr;
std::wstring root;
Settings draft, applied;
bool opened = false, stopping = false, test_mode = false;

std::atomic<bool> training_request_pending{false};
DWORD WINAPI stop_training(void *user) {
    bool accepted = false;
    const std::unique_ptr<std::wstring> url(static_cast<std::wstring *>(user));
    URL_COMPONENTS parsed{};
    parsed.dwStructSize = sizeof(parsed);
    parsed.dwHostNameLength = parsed.dwUrlPathLength = DWORD(-1);
    if (WinHttpCrackUrl(url->c_str(), 0, 0, &parsed) && parsed.nScheme == INTERNET_SCHEME_HTTP &&
        std::wstring_view(parsed.lpszHostName, parsed.dwHostNameLength) == L"127.0.0.1") {
        const std::wstring path(parsed.lpszUrlPath, parsed.dwUrlPathLength);
        if (path.rfind(L"/local/ugc/training/", 0) == 0) {
            const auto session =
                WinHttpOpen(L"astralia training", WINHTTP_ACCESS_TYPE_NO_PROXY, nullptr, nullptr, 0);
            if (session) {
                WinHttpSetTimeouts(session, 400, 400, 400, 400);
                const auto connection = WinHttpConnect(session, L"127.0.0.1", parsed.nPort, 0);
                if (connection) {
                    const auto request =
                        WinHttpOpenRequest(connection, L"POST", path.c_str(), nullptr, nullptr, nullptr, 0);
                    if (request) {
                        DWORD policy = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
                        DWORD status = 0, status_size = sizeof(status);
                        accepted = WinHttpSetOption(request, WINHTTP_OPTION_REDIRECT_POLICY, &policy,
                                                    sizeof(policy)) &&
                                   WinHttpSendRequest(request, nullptr, 0, nullptr, 0, 0, 0) &&
                                   WinHttpReceiveResponse(request, nullptr) &&
                                   WinHttpQueryHeaders(request,
                                                       WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                                                       WINHTTP_HEADER_NAME_BY_INDEX, &status, &status_size,
                                                       WINHTTP_NO_HEADER_INDEX) &&
                                   status >= 200 && status < 300;
                        WinHttpCloseHandle(request);
                    }
                    WinHttpCloseHandle(connection);
                }
                WinHttpCloseHandle(session);
            }
        }
    }
    training_request_pending = false;
    return accepted ? 0 : 1;
}

mizuki_training::Lease read_training_row() {
    const auto row = std::filesystem::path(root) / L"menu/private/training-control.rows";
    std::error_code error;
    const auto modified = std::filesystem::last_write_time(row, error);
    if (error || decltype(modified)::clock::now() - modified >= std::chrono::seconds(3))
        return {};
    std::ifstream input(row);
    auto lease = mizuki_training::read(input);
    return lease;
}

void request_training_stop() {
    static ULONGLONG last_request = 0;
    const auto now = GetTickCount64();
    if (last_request && now - last_request < 250)
        return;
    const auto row = read_training_row();
    if (!row.stop_available() || training_request_pending.exchange(true))
        return;
    auto url = std::make_unique<std::wstring>(row.endpoint.begin(), row.endpoint.end());
    if (QueueUserWorkItem(stop_training, url.get(), WT_EXECUTEDEFAULT)) {
        last_request = now;
        url.release();
    } else {
        training_request_pending = false;
    }
}

const mizuki_training::Lease &training_controls(ULONGLONG now, bool gameplay, bool transferring) {
    static ULONGLONG next_read = 0;
    static mizuki_training::Lease row;
    static bool was_down = false;
    const bool pressed = (GetAsyncKeyState('G') & 0x8000) != 0;
    const bool stop_requested = gameplay && !transferring && pressed && !was_down;
    was_down = pressed;
    if (transferring || stop_requested || now >= next_read) {
        next_read = now + 100;
        row = transferring ? mizuki_training::Lease{} : read_training_row();
    }
    if (stop_requested && row.stop_available())
        request_training_stop();
    return row;
}
mizuki_training::Policy training_policy;
std::array<HWND, features.size()> checks{}, states{}, feature_labels{};
std::array<HWND, parameters.size()> edits{};
HFONT heading = nullptr;
HBRUSH background = nullptr;
HWND zoom_label = nullptr;
constexpr int panel_content_height = 430, scroll_line = 24;
int panel_scroll = 0, wheel_remainder = 0;
struct ControlPosition {
    HWND window;
    int x;
    int y;
};
std::vector<ControlPosition> panel_controls;
bool layout_pending = false;
HWND relayed_click = nullptr;
ULONGLONG last_tick = 0;
bool tab_surface_ready = false;
SIZE tab_surface_size{};
bool no_frame = false, no_windows = false, no_timer = false, no_swallow = false;
bool marker_present(const wchar_t *name) {
    return !root.empty() &&
           GetFileAttributesW((std::filesystem::path(root) / L"menu/private" / name).wstring().c_str()) !=
               INVALID_FILE_ATTRIBUTES;
}
void set_open(bool value);
bool side_held = false;
bool free_camera_requested() {
    return applied.enabled[free_camera] && !opened && GetForegroundWindow() == game &&
           mizuki_free_camera_available();
}
void scroll_panel(int requested) {
    RECT client{};
    if (!GetClientRect(panel, &client))
        return;
    const int page = std::max(1L, client.bottom);
    const int next = std::clamp(requested, 0, std::max(0, panel_content_height - page));
    SCROLLINFO info{};
    info.cbSize = sizeof(info);
    info.fMask = SIF_RANGE | SIF_PAGE | SIF_POS | SIF_DISABLENOSCROLL;
    info.nMax = panel_content_height - 1;
    info.nPage = page;
    info.nPos = next;
    SetScrollInfo(panel, SB_VERT, &info, TRUE);
    const bool changed = panel_scroll != next;
    panel_scroll = next;
    if (!changed)
        return;
    constexpr UINT flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS | SWP_NOREDRAW;
    auto batch = BeginDeferWindowPos(static_cast<int>(panel_controls.size()));
    for (const auto &child : panel_controls) {
        if (!batch)
            break;
        batch = DeferWindowPos(batch, child.window, nullptr, child.x, child.y - next, 0, 0, flags);
    }
    if (!batch || !EndDeferWindowPos(batch))
        for (const auto &child : panel_controls)
            SetWindowPos(child.window, nullptr, child.x, child.y - next, 0, 0, flags);
    RedrawWindow(panel, nullptr, nullptr, RDW_ERASE | RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_UPDATENOW);
}
bool movement_key(WPARAM key) {
    return key == 'W' || key == 'A' || key == 'S' || key == 'D' || key == VK_SPACE || key == VK_CONTROL ||
           key == VK_LCONTROL || key == VK_RCONTROL || key == VK_SHIFT || key == VK_LSHIFT ||
           key == VK_RSHIFT || key == VK_UP || key == VK_DOWN || key == VK_LEFT || key == VK_RIGHT;
}
ULONGLONG side_released_at = 0;
ULONGLONG side_last_toggle = 0;
void toggle_side_button(ULONGLONG now) {
    if (side_last_toggle && now - side_last_toggle < 100)
        return;
    side_last_toggle = now;
    set_open(!opened);
}
void side_button(bool down) {
    if (down == side_held)
        return;
    side_held = down;
    const auto now = GetTickCount64();
    if (down) {
        if (!side_released_at || now - side_released_at >= 25)
            toggle_side_button(now);
    } else
        side_released_at = now;
}
bool side_message(UINT message, WPARAM w, LPARAM l) {
    if (message == WM_XBUTTONDOWN || message == WM_XBUTTONUP || message == WM_XBUTTONDBLCLK) {
        if (HIWORD(w) == XBUTTON2) {
            side_button(message != WM_XBUTTONUP);
            return true;
        }
    }
    if ((message == WM_KEYDOWN || message == WM_KEYUP || message == WM_SYSKEYDOWN ||
         message == WM_SYSKEYUP) &&
        w == VK_BROWSER_FORWARD) {
        if (!(l & (1LL << 30)) || message == WM_KEYUP || message == WM_SYSKEYUP)
            side_button(message == WM_KEYDOWN || message == WM_SYSKEYDOWN);
        return true;
    }
    if (message == WM_APPCOMMAND && GET_APPCOMMAND_LPARAM(l) == APPCOMMAND_BROWSER_FORWARD) {
        if (!side_held && (!side_released_at || GetTickCount64() - side_released_at >= 25)) {
            toggle_side_button(GetTickCount64());
        }
        return true;
    }
    return false;
}
LRESULT CALLBACK control_proc(HWND window, UINT message, WPARAM w, LPARAM l) {
    if (message == WM_MOUSEWHEEL)
        return SendMessageW(panel, message, w, l);
    if (message == WM_KEYDOWN && (w == VK_ESCAPE || w == VK_F8)) {
        set_open(false);
        return 0;
    }
    if (message == WM_CHAR && w == VK_ESCAPE)
        return 0;
    if (message == WM_LBUTTONUP && relayed_click == window)
        relayed_click = nullptr;
    if (side_message(message, w, l))
        return TRUE;

    if (message == WM_LBUTTONDOWN) {
        for (std::size_t i = 0; i < edits.size(); ++i)
            if (window == edits[i]) {
                SetFocus(window);
                break;
            }
    }
    return CallWindowProcW(reinterpret_cast<WNDPROC>(GetPropW(window, L"mizukiOriginalProc")), window,
                           message, w, l);
}
void text(HWND window, const std::wstring &value) {
    if (window)
        SetWindowTextW(window, value.c_str());
}
HWND control(const wchar_t *kind, const wchar_t *label, DWORD style, int x, int y, int width, int height,
             HWND parent, int id) {
    const auto window = CreateWindowExW(0, kind, label, WS_CHILD | WS_VISIBLE | style, x, y, width, height,
                                        parent, reinterpret_cast<HMENU>(static_cast<INT_PTR>(id)),
                                        GetModuleHandleW(nullptr), nullptr);
    if (window && parent == panel)
        panel_controls.push_back({window, x, y});
    SendMessageW(window, WM_SETFONT, reinterpret_cast<WPARAM>(font), TRUE);
    return window;
}
void save_draft() {
    std::error_code ec;
    const auto folder = std::filesystem::path(root) / L"menu/private";
    std::filesystem::create_directories(folder, ec);
    if (ec) {
        return;
    }
    const auto path = folder / L"settings.conf", temp = folder / L"settings.tmp";
    {
        std::ofstream out(temp);
        write(out, draft);
        out.flush();
        if (!out) {
            return;
        }
    }
    if (!MoveFileExW(temp.c_str(), path.c_str(), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)) {
        return;
    }
}
bool collect() {
    Settings next = draft;
    for (std::size_t i = 0; i < checks.size(); ++i)
        next.enabled[i] = SendMessageW(checks[i], BM_GETCHECK, 0, 0) == BST_CHECKED;
    for (std::size_t i = 0; i < edits.size(); ++i) {
        if (i == 2) {
            next.values[i] = SendMessageW(edits[i], TBM_GETPOS, 0, 0) / 100.;
            continue;
        }
        char buffer[96]{};
        GetWindowTextA(edits[i], buffer, sizeof(buffer));
        if (!parse_parameter(i, buffer, next.values[i])) {
            return false;
        }
    }
    if (!valid(next)) {
        return false;
    }
    draft = next;
    return true;
}
void apply() {
    if (!collect())
        return;
    if (test_mode)
        return;
    applied = draft;
}
void populate() {
    for (std::size_t i = 0; i < checks.size(); ++i) {
        SendMessageW(checks[i], BM_SETCHECK, draft.enabled[i] ? BST_CHECKED : BST_UNCHECKED, 0);
        text(states[i], draft.enabled[i] ? L"ON" : L"OFF");
    }
    for (std::size_t i = 0; i < edits.size(); ++i) {
        if (i == 2) {
            SendMessageW(edits[i], TBM_SETPOS, TRUE, LPARAM(draft.values[i] * 100));
            std::wostringstream label;
            label << L"Zoom " << draft.values[i] << L"x";
            text(zoom_label, label.str());
            continue;
        }
        std::wostringstream number;
        number << draft.values[i];
        if (i == 0 && draft.values[i] == force_opaque_alpha)
            number << L"%";
        text(edits[i], number.str());
    }
}
void position_windows() {
    RECT r{};
    if (!GetClientRect(game, &r))
        return;
    POINT p{0, 0};
    ClientToScreen(game, &p);
    const auto foreground = GetForegroundWindow();
    const bool visible =
        !IsIconic(game) && (foreground == game || foreground == panel || (tab && foreground == tab));
    const int width = std::min(660L, std::max(280L, r.right - 16));
    const auto place = [](HWND window, int x, int y, int w, int h) {
        if (!window)
            return;
        RECT current{};
        GetWindowRect(window, &current);
        if (current.left != x || current.top != y || current.right - current.left != w ||
            current.bottom - current.top != h)
            SetWindowPos(window, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | SWP_NOCOPYBITS);
    };
    const int tab_width = std::max(160L, r.right * 40 / 100), tab_height = std::max(18L, r.bottom * 3 / 100);
    if (tab) {
        place(tab, p.x + (r.right - tab_width) / 2, p.y + r.bottom * 2 / 100, tab_width, tab_height);

        if (!tab_surface_ready || tab_surface_size.cx != tab_width || tab_surface_size.cy != tab_height) {
            tab_surface_ready = paint_tab(tab, heading, opened);
            if (tab_surface_ready)
                tab_surface_size = {tab_width, tab_height};
        }
    }
    if (opened)
        place(panel, p.x + (r.right - width) / 2, p.y + 54, width,
              std::min(350L, std::max(1L, r.bottom - 66)));
    if (tab && bool(IsWindowVisible(tab)) != visible)
        ShowWindow(tab, visible ? SW_SHOWNOACTIVATE : SW_HIDE);
    if (panel && bool(IsWindowVisible(panel)) != (visible && opened))
        ShowWindow(panel, visible && opened ? SW_SHOWNOACTIVATE : SW_HIDE);
}
void set_open(bool value) {
    opened = value;
    relayed_click = nullptr;
    if (tab)
        tab_surface_ready = paint_tab(tab, heading, opened);
    if (test_mode) {
        ShowWindow(panel, SW_HIDE);
        return;
    }

    if (!opened) {
        const auto focused = GetFocus();
        if (focused && (focused == panel || (panel && IsChild(panel, focused))))
            SetFocus(game);
    }
    if (opened && GetCapture() == game)
        ReleaseCapture();
    ShowWindow(panel, opened ? SW_SHOWNOACTIVATE : SW_HIDE);
    position_windows();
}
std::array<bool, features.size()> running{};
std::array<ULONGLONG, features.size()> last_run{};
void render_end() {
    mizuki_free_camera_render_end();
    mizuki_camera_render_end();
}
void tick() {
    if (test_mode)
        return;
    const auto now = GetTickCount64();
    const float seconds = last_tick ? static_cast<float>(now - last_tick) / 1000.f : 0.f;
    last_tick = now;
    mizuki_input::tick(opened, now);
    const bool input = GetForegroundWindow() == game && !opened;
    const auto ui_manager = mizuki_runtime::ui_manager(),
               ui_camera = mizuki_runtime::value<mizuki_runtime::Address>(ui_manager +
                                                                          mizuki_runtime::fields::ui_camera);
    const bool ui_camera_selected = mizuki_runtime::matches(mizuki_runtime::camera_main) &&
                                    mizuki_runtime::class_name(ui_camera) == "Camera" &&
                                    mizuki_runtime::camera() == ui_camera;
    const bool transferring = mizuki_teleport_loading();
#if defined(MIZUKI_NATIVE_ENCOUNTER_UI)
    mizuki_boss::encounter_tick(root, now, transferring || ui_camera_selected);
#endif
    if (!transferring)
        mizuki_beyond::export_tick(root);
    const bool gameplay = input && !transferring && !ui_camera_selected &&
                          (!mizuki_runtime::matches(mizuki_runtime::cursor_lock_get) ||
                           mizuki_runtime::api<int (*)()>(mizuki_runtime::cursor_lock_get)() != 0);
    const auto &training = training_controls(now, gameplay, transferring);
    const bool was_managed = training_policy.managed;
    const bool dumb = training_policy.update(training, applied.enabled[3]);
    if (was_managed != training.present || dumb != applied.enabled[3]) {
        applied.enabled[3] = draft.enabled[3] = dumb;
        last_run[3] = 0;
        if (checks[3]) {
            EnableWindow(checks[3], !training.present);
            SendMessageW(checks[3], BM_SETCHECK, dumb ? BST_CHECKED : BST_UNCHECKED, 0);
        }
        text(states[3], dumb ? L"ON" : L"OFF");
    }
    const bool free = gameplay && free_camera_requested();
    mizuki_input::movement_blocked.store(free, std::memory_order_relaxed);
    const auto down = [](int key) { return (GetAsyncKeyState(key) & 0x8000) ? 1.f : 0.f; };
    const auto direction = [&](int positive, int negative) { return down(positive) - down(negative); };
    mizuki_free_camera_tick(free, seconds, direction('W', 'S'), direction('D', 'A'),
                            direction(VK_SPACE, VK_CONTROL),
                            static_cast<float>(applied.values[free_camera_speed]));
    const auto run = [&](std::size_t i, ULONGLONG interval, auto action) {
        const bool enabled = applied.enabled[i];
        if (!enabled && !running[i])
            return;
        if (enabled && running[i] && now - last_run[i] < interval)
            return;
        action();
        running[i] = enabled;
        last_run[i] = now;
    };
    run(0, 0, [&] {
        mizuki_noclip_tick(applied.enabled[0] && !transferring && !ui_camera_selected, gameplay && !free,
                           seconds, applied.values[4]);
    });
    run(1, 0, [&] { mizuki_sprint_tick(applied.enabled[1] && !transferring); });
    run(4, 0,
        [&] { mizuki_fov_tick(applied.enabled[4] && gameplay, static_cast<float>(applied.values[1])); });
    run(fps_limit, 0,
        [&] { mizuki_fps_tick(applied.enabled[fps_limit], static_cast<int>(applied.values[fps_value])); });
    run(2, 0, [&] {
        mizuki_transparency_tick(applied.enabled[2] && !transferring, static_cast<int>(applied.values[0]));
    });
    run(3, 250, [&] { mizuki_dumb_tick(applied.enabled[3] && !transferring); });
    if (applied.enabled[3] && !transferring)
        mizuki_dumb_hold_tick();
    mizuki_training_hold_tick(training.locked ? training.target : 0, {training.x, training.y, training.z});
    run(8, 250, [&] { mizuki_time_tick(applied.enabled[8], static_cast<float>(applied.values[3])); });
    if (applied.enabled[5] || applied.enabled[6] || running[5] || running[6]) {
        mizuki_camera_tick(applied.enabled[5] && gameplay && !free, static_cast<float>(applied.values[2]),
                           applied.enabled[6] && gameplay && !free);
        running[5] = applied.enabled[5];
        running[6] = applied.enabled[6];
    }
    run(7, 0, [&] { mizuki_paimon_tick(applied.enabled[7] && !transferring, seconds); });
    if (applied.enabled[9] || running[9] || transferring) {
        mizuki_teleport_tick(applied.enabled[9], input, game, applied.enabled[0]);
        running[9] = applied.enabled[9];
    }
    run(no_fog, 200, [&] { mizuki_fog_tick(applied.enabled[no_fog]); });
    mizuki_cutin_tick(applied.enabled[burst_camera], free);
}
void disable_all(bool reset_settings = true) {
    applied = Settings{};
    if (reset_settings) {
        draft = Settings{};
        populate();
    }
    running.fill(false);
    if (test_mode)
        return;
    mizuki_fog_tick(false);
    mizuki_noclip_tick(false, false, 0);
    mizuki_sprint_tick(false);
    mizuki_fov_tick(false, 60);
    if (!reset_settings || !training_policy.managed) {
        mizuki_training_hold_tick(0, {});
        mizuki_dumb_tick(false);
    }
    mizuki_cutin_tick(false);
    mizuki_fps_tick(false, 60);
    mizuki_input::movement_blocked.store(false, std::memory_order_relaxed);
    mizuki_free_camera_tick(false, 0, 0, 0, 0, 0);
    mizuki_transparency_tick(false, 128);
    mizuki_time_tick(false, 12);
    mizuki_camera_tick(false, 1, false);
    mizuki_paimon_tick(false, 0);
    if (reset_settings)
        save_draft();
}
LRESULT CALLBACK panel_proc(HWND window, UINT message, WPARAM w, LPARAM l) {
    if (message == WM_MOUSEACTIVATE)
        return MA_NOACTIVATE;
    if (message == WM_SIZE) {
        scroll_panel(panel_scroll);
        return 0;
    }
    if (message == WM_MOUSEWHEEL) {
        wheel_remainder += GET_WHEEL_DELTA_WPARAM(w);
        const int steps = wheel_remainder / WHEEL_DELTA;
        wheel_remainder %= WHEEL_DELTA;
        if (steps)
            scroll_panel(panel_scroll - steps * scroll_line * 3);
        return 0;
    }
    if (message == WM_VSCROLL && !l) {
        SCROLLINFO info{};
        info.cbSize = sizeof(info);
        info.fMask = SIF_PAGE | SIF_TRACKPOS;
        GetScrollInfo(window, SB_VERT, &info);
        int next = panel_scroll;
        switch (LOWORD(w)) {
        case SB_LINEUP:
            next -= scroll_line;
            break;
        case SB_LINEDOWN:
            next += scroll_line;
            break;
        case SB_PAGEUP:
            next -= int(info.nPage);
            break;
        case SB_PAGEDOWN:
            next += int(info.nPage);
            break;
        case SB_THUMBTRACK:
        case SB_THUMBPOSITION:
            next = info.nTrackPos;
            break;
        case SB_TOP:
            next = 0;
            break;
        case SB_BOTTOM:
            next = panel_content_height;
            break;
        }
        scroll_panel(next);
        return 0;
    }
    if (message == WM_HSCROLL && reinterpret_cast<HWND>(l) == edits[2]) {
        draft.values[2] = SendMessageW(edits[2], TBM_GETPOS, 0, 0) / 100.;
        if (!test_mode)
            applied.values[2] = draft.values[2];
        std::wostringstream label;
        label << L"Zoom " << draft.values[2] << L"x";
        text(zoom_label, label.str());
        return 0;
    }
    if (side_message(message, w, l))
        return TRUE;
    if (message == WM_KEYDOWN && (w == VK_ESCAPE || w == VK_F8)) {
        set_open(false);
        return 0;
    }
    if (message == WM_COMMAND) {
        const auto id = LOWORD(w);
        if (id >= 400 && id < 400 + checks.size() && HIWORD(w) == STN_CLICKED) {
            SendMessageW(checks[id - 400], BM_CLICK, 0, 0);
            return 0;
        }
        if (HIWORD(w) == EN_CHANGE && id >= 200 && id < 200 + edits.size() && id != 202) {
            const auto index = id - 200;
            char value[96]{};
            GetWindowTextA(edits[index], value, sizeof(value));
            double number = 0;
            if (parse_parameter(index, value, number)) {
                Settings next = draft;
                next.values[index] = number;
                if (valid(next)) {
                    draft.values[index] = number;
                    if (!test_mode)
                        applied.values[index] = number;
                }
            }
            return 0;
        }
        if (id == 1) {
            set_open(!opened);
            return 0;
        }
        if (id == 6) {
            set_open(false);
            return 0;
        }
        if (id >= 100 && id < 100 + checks.size() && HIWORD(w) == BN_CLICKED) {
            const auto index = static_cast<std::size_t>(id - 100);
            const bool enable = SendMessageW(checks[index], BM_GETCHECK, 0, 0) == BST_CHECKED;
            draft.enabled[index] = enable;
            if (!test_mode) {
                applied.enabled[index] = enable;
                applied.values = draft.values;
                last_run[index] = 0;
            }
            text(states[index], enable ? L"ON" : L"OFF");
            return 0;
        }
        if (id == 2) {
            apply();
            return 0;
        }
        if (id == 3) {
            if (collect())
                save_draft();
            return 0;
        }
        if (id == 4) {
            disable_all();
            return 0;
        }
    }
    if (message == WM_CLOSE) {
        set_open(false);
        return 0;
    }
    if (message == WM_ERASEBKGND) {
        RECT r;
        GetClientRect(window, &r);
        FillRect(reinterpret_cast<HDC>(w), &r, background);
        return 1;
    }
    if (message == WM_CTLCOLORSTATIC || message == WM_CTLCOLORBTN) {
        auto dc = reinterpret_cast<HDC>(w);
        SetTextColor(dc, RGB(225, 232, 245));
        SetBkColor(dc, RGB(0, 0, 0));
        return reinterpret_cast<LRESULT>(background);
    }
    return DefWindowProcW(window, message, w, l);
}
bool create_windows() {

    if (GetFileAttributesW((std::filesystem::path(root) / L"menu/private/gate-disabled").wstring().c_str()) !=
        INVALID_FILE_ATTRIBUTES) {
        mizuki_input::hooks_disabled.store(true, std::memory_order_release);
    }
    no_timer = marker_present(L"timer-disabled");
    no_swallow = marker_present(L"swallow-disabled");

    const DWORD panel_exstyle = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
    font = CreateFontW(-14, 0, 0, 0, FW_NORMAL, FALSE, FALSE, FALSE, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS,
                       CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, DEFAULT_PITCH, L"Segoe UI");
    RECT game_rect{};
    GetClientRect(game, &game_rect);
    heading = CreateFontW(-std::max(10L, game_rect.bottom * 15 / 1000), 0, 0, 0, FW_NORMAL, FALSE, FALSE,
                          FALSE, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS,
                          ANTIALIASED_QUALITY, DEFAULT_PITCH, L"Segoe UI");
    background = CreateSolidBrush(RGB(0, 0, 0));
    INITCOMMONCONTROLSEX controls{sizeof(controls), ICC_BAR_CLASSES};
    if (!InitCommonControlsEx(&controls))
        return false;
    WNDCLASSW wc{};
    wc.lpfnWndProc = panel_proc;
    wc.hInstance = GetModuleHandleW(nullptr);
    wc.lpszClassName = L"mizukiPanel";
    wc.hCursor = LoadCursor(nullptr, IDC_ARROW);
    wc.hbrBackground = reinterpret_cast<HBRUSH>(GetStockObject(BLACK_BRUSH));
    if (!RegisterClassW(&wc) && GetLastError() != ERROR_CLASS_ALREADY_EXISTS)
        return false;

    panel_scroll = 0;
    wheel_remainder = 0;
    panel_controls.clear();
    panel = CreateWindowExW(panel_exstyle, L"mizukiPanel", L"mizuki",
                            WS_POPUP | WS_BORDER | WS_VSCROLL | WS_CLIPCHILDREN, 0, 0, 660, 350, game,
                            nullptr, wc.hInstance, nullptr);
    if (!panel)
        return false;
    ImmAssociateContext(panel, nullptr);
    std::wstring title = L"mizuki";
    control(L"STATIC", title.c_str(), 0, 18, 12, 560, 24, panel, 0);
    control(L"BUTTON", L"close", BS_PUSHBUTTON, 550, 8, 80, 26, panel, 6);
    for (std::size_t i = 0; i < checks.size(); ++i) {
        const int y = 48 + static_cast<int>(i / 2) * 28, x = 18 + int(i % 2) * 318;

        checks[i] = control(L"BUTTON", L"", BS_AUTOCHECKBOX | WS_TABSTOP, x, y, 20, 23, panel,
                            100 + static_cast<int>(i));
        feature_labels[i] = control(L"STATIC", features[i].label, SS_NOTIFY, x + 24, y + 3, 211, 20, panel,
                                    400 + static_cast<int>(i));
        states[i] = control(L"STATIC", L"OFF", 0, x + 245, y + 3, 55, 20, panel, 0);
    }
    for (std::size_t i = 0; i < edits.size(); ++i) {
        const int y = 268 + int(i / 2) * 30, x = 18 + int(i % 2) * 318;
        auto label = control(L"STATIC", parameters[i].label, 0, x, y + 2, 120, 22, panel, 0);
        if (i == 2) {
            zoom_label = label;
            edits[i] =
                control(TRACKBAR_CLASSW, L"", TBS_AUTOTICKS | WS_TABSTOP, x + 125, y, 175, 24, panel, 202);
            SendMessageW(edits[i], TBM_SETRANGE, TRUE, MAKELPARAM(1, 400));
            SendMessageW(edits[i], TBM_SETTICFREQ, 100, 0);
        } else {
            edits[i] = control(L"EDIT", L"", WS_BORDER | ES_AUTOHSCROLL | WS_TABSTOP, x + 125, y, 120, 24,
                               panel, 200 + static_cast<int>(i));
        }
    }
    control(L"BUTTON", L"save", BS_PUSHBUTTON | WS_TABSTOP, 18, 390, 120, 28, panel, 3);
    std::ifstream in(std::filesystem::path(root) / L"menu/private/settings.conf");
    if (in)
        mizuki_menu::read(in, draft);

    if (!test_mode)
        applied = draft;
    EnumChildWindows(
        panel,
        [](HWND child, LPARAM) -> BOOL {
            ImmAssociateContext(child, nullptr);
            SetPropW(child, L"mizukiOriginalProc",
                     reinterpret_cast<HANDLE>(
                         SetWindowLongPtrW(child, GWLP_WNDPROC, reinterpret_cast<LONG_PTR>(control_proc))));
            return TRUE;
        },
        0);
    populate();
    scroll_panel(0);
    position_windows();
    return true;
}
LRESULT CALLBACK game_proc(HWND window, UINT message, WPARAM w, LPARAM l) {
    if (message == layout_message) {
        layout_pending = false;
        position_windows();
        if (opened && panel)
            RedrawWindow(panel, nullptr, nullptr,
                         RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW);
        return 0;
    }
    if ((message == WM_WINDOWPOSCHANGED || message == WM_DPICHANGED) && panel && !layout_pending)
        layout_pending = PostMessageW(window, layout_message, 0, 0) != 0;
    if (message == WM_MOUSEWHEEL && opened && panel)
        return SendMessageW(panel, message, w, l);
    if (opened && panel && IsWindowVisible(panel) &&
        (message == WM_LBUTTONDOWN || message == WM_LBUTTONUP || message == WM_LBUTTONDBLCLK)) {

        POINT point{GET_X_LPARAM(l), GET_Y_LPARAM(l)};
        MapWindowPoints(window, panel, &point, 1);
        auto child = relayed_click;
        if (message != WM_LBUTTONUP) {
            RECT viewport{};
            GetClientRect(panel, &viewport);
            child = PtInRect(&viewport, point)
                        ? ChildWindowFromPointEx(panel, point, CWP_SKIPINVISIBLE | CWP_SKIPDISABLED)
                        : nullptr;
            relayed_click = child && child != panel ? child : nullptr;
        } else
            relayed_click = nullptr;
        if (child && child != panel && IsWindow(child)) {
            MapWindowPoints(panel, child, &point, 1);
            return SendMessageW(child, message, w, MAKELPARAM(point.x, point.y));
        }
    }
    if ((message == WM_KEYDOWN || message == WM_SYSKEYDOWN) && movement_key(w) &&
        mizuki_input::movement_blocked.load(std::memory_order_relaxed))
        return 0;
    if (message == WM_KEYDOWN && w == 'G' && !(l & (1LL << 30)) && !opened &&
        !(GetKeyState(VK_CONTROL) & 0x8000) && GetForegroundWindow() == window)
        request_training_stop();
    if (message == WM_INPUT) {
        ++mizuki_input::raw_messages;
        RAWINPUT input{};
        UINT size = sizeof(input);
        const auto received =
            GetRawInputData(reinterpret_cast<HRAWINPUT>(l), RID_INPUT, &input, &size, sizeof(RAWINPUTHEADER));
        if (received != UINT(-1) && received >= sizeof(RAWINPUTHEADER) &&
            input.header.dwType == RIM_TYPEKEYBOARD && movement_key(input.data.keyboard.VKey) &&
            !(input.data.keyboard.Flags & RI_KEY_BREAK) &&
            mizuki_input::movement_blocked.load(std::memory_order_relaxed))
            return DefWindowProcW(window, message, w, l);
        if (received != UINT(-1) && received >= sizeof(RAWINPUTHEADER) &&
            input.header.dwType == RIM_TYPEMOUSE) {
            const auto buttons = input.data.mouse.usButtonFlags;
            if (mizuki_input::movement_blocked.load(std::memory_order_relaxed) &&
                !(input.data.mouse.usFlags & MOUSE_MOVE_ABSOLUTE))
                mizuki_free_camera_mouse(input.data.mouse.lLastX, input.data.mouse.lLastY);
            if (buttons & RI_MOUSE_BUTTON_5_DOWN)
                side_button(true);
            if (buttons & RI_MOUSE_BUTTON_5_UP)
                side_button(false);
        }
    }
    if (side_message(message, w, l))
        return TRUE;
    if (message == WM_ACTIVATEAPP && !w) {
        side_held = false;
        mizuki_input::movement_blocked.store(false, std::memory_order_relaxed);
    }

    if (!no_swallow && opened && message >= WM_MOUSEFIRST && message <= WM_MOUSELAST &&
        message != WM_MOUSEMOVE)
        return 0;
    if (message == WM_KEYDOWN && w == VK_F8 && !(l & (1LL << 30))) {
        set_open(!opened);
        return 0;
    }
    if (message == WM_KEYUP && w == VK_F8)
        return 0;

    if (opened && message == WM_KEYDOWN && w == VK_ESCAPE) {
        set_open(false);
        return 0;
    }
    if (opened && (message == WM_KEYDOWN || message == WM_SYSKEYDOWN || message == WM_KEYUP ||
                   message == WM_SYSKEYUP || message == WM_CHAR || message == WM_SYSCHAR))
        return 0;
    if (message == start_message) {
        no_frame = marker_present(L"frame-disabled");
        no_windows = marker_present(L"windows-disabled");
        if ((no_windows || create_windows()) && !no_frame && mizuki_install_render_frame(tick, render_end) &&
            !no_windows && !no_timer)
            SetTimer(window, timer_id, 16, nullptr);
        return 0;
    }
    if (message == WM_TIMER && w == timer_id) {
        static bool polled_side = false;
        static ULONGLONG last_position = 0;
        static ULONGLONG signal_size = 0;
        const bool focused = GetForegroundWindow() == game || GetForegroundWindow() == panel;
        WIN32_FILE_ATTRIBUTE_DATA signal{};
        static const auto signal_path =
            (std::filesystem::path(root) / L"menu/private/side-button.signal").wstring();
        if (GetFileAttributesExW(signal_path.c_str(), GetFileExInfoStandard, &signal)) {
            const auto size = (ULONGLONG(signal.nFileSizeHigh) << 32) | signal.nFileSizeLow;
            if (size < signal_size)
                signal_size = 0;
            if (size > signal_size) {
                HANDLE relay = CreateFileW(signal_path.c_str(), GENERIC_READ,
                                           FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, nullptr,
                                           OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, nullptr);
                if (relay != INVALID_HANDLE_VALUE) {
                    LARGE_INTEGER offset{};
                    offset.QuadPart = signal_size;
                    char events[64];
                    DWORD received = 0;
                    if (SetFilePointerEx(relay, offset, nullptr, FILE_BEGIN) &&
                        ReadFile(relay, events, sizeof events, &received, nullptr)) {
                        for (DWORD i = 0; i < received; ++i) {
                            if (events[i] == '4' && focused)
                                toggle_side_button(GetTickCount64());
                        }
                        signal_size += received;
                    }
                    CloseHandle(relay);
                }
            }
        }
        const bool down = focused && (GetAsyncKeyState(VK_XBUTTON2) & 0x8000);
        if (down != polled_side) {
            polled_side = down;
            side_button(down);
        }
        const auto now = GetTickCount64();
        if (now - last_position >= 100) {
            last_position = now;
            position_windows();
        }
        return 0;
    }
    if (message == WM_NCDESTROY) {
        if (!test_mode)
            mizuki_input::tick(false, GetTickCount64());
        stopping = true;
        KillTimer(window, timer_id);
        disable_all(false);
        if (panel)
            DestroyWindow(panel);
        if (tab)
            DestroyWindow(tab);
        if (font)
            DeleteObject(font);
        if (heading)
            DeleteObject(heading);
        if (background)
            DeleteObject(background);
        panel = nullptr;
        tab = nullptr;
    }
    return CallWindowProcW(previous, window, message, w, l);
}
BOOL CALLBACK find_game(HWND window, LPARAM) {
    DWORD process = 0;
    GetWindowThreadProcessId(window, &process);
    if (process != GetCurrentProcessId() || !IsWindowVisible(window) || GetWindow(window, GW_OWNER))
        return TRUE;
    wchar_t klass[128]{};
    GetClassNameW(window, klass, 128);
    if (std::wstring(klass) != L"UnityWndClass")
        return TRUE;
    game = window;
    return FALSE;
}
DWORD WINAPI start_worker(void *) {
    for (int i = 0; i < 600 && !game; ++i) {
        EnumWindows(find_game, 0);
        if (!game)
            Sleep(500);
    }
    if (!game) {
        return 1;
    }
    SetLastError(0);
    previous = reinterpret_cast<WNDPROC>(
        SetWindowLongPtrW(game, GWLP_WNDPROC, reinterpret_cast<LONG_PTR>(game_proc)));
    if (!previous) {
        return 2;
    }
    PostMessageW(game, start_message, 0, 0);
    return 0;
}
}
extern "C" void mizuki_start() {
    wchar_t executable[32768]{};
    const DWORD len = GetModuleFileNameW(nullptr, executable, std::size(executable));
    if (!len || len >= std::size(executable))
        return;
    const auto *path = _wgetenv(L"MIZUKI_ROOT");
    root = path && *path ? std::wstring(path)
                         : (std::filesystem::path(executable).parent_path() / L"mizuki").wstring();
    if (!std::filesystem::path(root).is_absolute() || marker_present(L"mizuki-disabled"))
        return;
    if (client_detail::digest(executable) != mizuki_runtime::target_image_sha256)
        return;
    mizuki_teleport_set_root(root.c_str());
    const auto thread = CreateThread(nullptr, 0, start_worker, nullptr, 0, nullptr);
    if (thread)
        CloseHandle(thread);
}

#ifdef MIZUKI_MENU_ENABLED
extern "C" bool astralia_autologin_register(void *);
namespace {
namespace local_sdk {
bool login_path(const std::wstring &path) {
    const auto p = path.substr(0, path.find_first_of(L"?#"));
    if (p == L"/account/ma-cn-passport/app/loginByPassword" ||
        p == L"/account/ma-cn-passport/token/verifySToken")
        return true;
    for (std::wstring_view prefix : {L"/hk4e_cn", L"/hk4e_global"}) {
        if (p.compare(0, prefix.size(), prefix) != 0)
            continue;
        const auto endpoint = std::wstring_view(p).substr(prefix.size());
        return endpoint == L"/mdk/shield/api/login" || endpoint == L"/mdk/shield/api/verify" ||
               endpoint == L"/account/ma-passport/api/appLoginByPassword" ||
               endpoint == L"/account/ma-passport/token/verifySToken" ||
               endpoint == L"/combo/granter/login/v2/login";
    }
    return false;
}
std::wstring session_header(const std::string &payload) {
    const auto j = nlohmann::json::parse(payload, nullptr, false);
    if (!j.is_object() || j.value("retcode", -1) != 0 || !j.contains("data"))
        return {};
    const auto &d = j["data"];
    if (!d.is_object() || !d.contains("open_id") || !d["open_id"].is_string() ||
        !d.contains("combo_token") || !d["combo_token"].is_string())
        return {};
    const auto uid = d["open_id"].get<std::string>(), token = d["combo_token"].get<std::string>();
    if (uid.empty() || uid.size() > 10 || uid.find_first_not_of("0123456789") != uid.npos ||
        token.size() != 64 || token.find_first_not_of("0123456789abcdef") != token.npos)
        return {};
    const auto h = "X-astralia-Local-Session: " + uid + ":" + token + "\r\n";
    return {h.begin(), h.end()};
}
std::mutex requests_mutex;
std::map<HINTERNET, bool> requests;
std::wstring session;
std::string autologin_response;
void write_log(const char *s, bool newline) {
    wchar_t p[32768]{};
    if (!GetEnvironmentVariableW(L"MIZUKI_LOG", p, 32768))
        return;
    const auto f = CreateFileW(p, FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE, nullptr, OPEN_ALWAYS, 0, nullptr);
    if (f != INVALID_HANDLE_VALUE) {
        DWORD n = 0;
        const std::string text = newline ? std::string(s) + "\n" : std::string(s);
        WriteFile(f, text.data(), static_cast<DWORD>(text.size()), &n, nullptr);
        CloseHandle(f);
    }
}
std::string bounded_cstr(const char *p) {
    char b[128]{};
    SIZE_T got = 0;
    if (!p || !ReadProcessMemory(GetCurrentProcess(), p, b, 127, &got))
        return {};
    const auto *end = std::memchr(b, 0, got);
    return end ? std::string(b, static_cast<std::size_t>(static_cast<const char *>(end) - b)) : std::string{};
}
DWORD WINAPI autologin_worker(void *) {
    char buf[4096]{};
    const auto n = GetEnvironmentVariableA("ASTRALIA_LOCAL_LOGIN_JSON", buf, sizeof(buf));
    SetEnvironmentVariableA("ASTRALIA_LOCAL_LOGIN_JSON", nullptr);
    if (!n || n >= sizeof(buf)) {
        write_log("autologin_disabled", true);
        return 0;
    }
    const auto j = nlohmann::json::parse(buf, nullptr, false);
    SecureZeroMemory(buf, sizeof(buf));
    if (!j.is_object() || j.value("retcode", -1) != 0 || !j.contains("data") || !j["data"].is_object() ||
        !j["data"].contains("combo_token") || !j["data"]["combo_token"].is_string()) {
        write_log("autologin_callback_failed", true);
        return 0;
    }
    autologin_response = j.dump();
    for (int i = 0; i < 1200; ++i) {
        const auto h = GetModuleHandleW(L"AccountPlatNative.dll");
        if (h) {
            const auto p = GetProcAddress(h, "HoYoSDK_Invoke");
            const unsigned char expected[]{0x48, 0x89, 0x5c, 0x24, 0x18, 0x55, 0x56, 0x57,
                                           0x48, 0x81, 0xec, 0x80, 0x00, 0x00, 0x00};
            unsigned char actual[sizeof(expected)]{};
            SIZE_T got = 0;
            if (!p || !ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<const void *>(p), actual,
                                         sizeof(actual), &got) ||
                got != sizeof(actual) || std::memcmp(actual, expected, sizeof(actual)) != 0) {
                write_log("autologin_unsupported_sdk", true);
                return 0;
            }
            if (!astralia_autologin_register(reinterpret_cast<void *>(p))) {
                write_log("autologin_callback_failed", true);
                return 0;
            }
            write_log("autologin_hook_ready", true);
            return 0;
        }
        Sleep(100);
    }
    write_log("autologin_unsupported_sdk", true);
    return 0;
}
}
}
extern "C" void astralia_local_sdk_init() {
    char b[4096]{};
    const auto n = GetEnvironmentVariableA("ASTRALIA_LOCAL_LOGIN_JSON", b, sizeof(b));
    if (n && n < sizeof(b))
        local_sdk::session = local_sdk::session_header(std::string(b, n));
    SecureZeroMemory(b, sizeof(b));
    local_sdk::write_log(local_sdk::session.empty() ? "local_sdk_session_disabled\n" : "local_sdk_session_ready\n", false);
}
extern "C" bool astralia_local_sdk_enabled() { return !local_sdk::session.empty(); }
extern "C" uintptr_t astralia_local_sdk_session_open(uintptr_t original, LPCWSTR agent, DWORD, LPCWSTR, LPCWSTR, DWORD flags) {
    const auto h = reinterpret_cast<decltype(&WinHttpOpen)>(original)(agent, WINHTTP_ACCESS_TYPE_NO_PROXY, nullptr, nullptr, flags);
    local_sdk::write_log(h ? "local_sdk_proxy_session_ready\n" : "local_sdk_proxy_session_failed\n", false);
    return reinterpret_cast<uintptr_t>(h);
}
extern "C" uintptr_t astralia_local_sdk_open(uintptr_t original, HINTERNET connect, LPCWSTR verb, LPCWSTR path,
                                             LPCWSTR version, LPCWSTR referrer, LPCWSTR *accept, DWORD flags) {
    const auto fn = reinterpret_cast<decltype(&WinHttpOpenRequest)>(original);
    const auto h = fn(connect, verb, path, version, referrer, accept, flags & ~WINHTTP_FLAG_SECURE);
    if (h) {
        std::lock_guard<std::mutex> lock(local_sdk::requests_mutex);
        local_sdk::requests[h] = !local_sdk::session.empty() && verb && std::wstring(verb) == L"POST" && path &&
                                 local_sdk::login_path(path);
    }
    local_sdk::write_log("winhttp_request_opened\n", false);
    return reinterpret_cast<uintptr_t>(h);
}
extern "C" uintptr_t astralia_local_sdk_send(uintptr_t original, HINTERNET request, LPCWSTR headers, DWORD headers_len,
                                             LPVOID body, DWORD body_len, DWORD total, DWORD_PTR context) {
    bool login = false;
    {
        std::lock_guard<std::mutex> lock(local_sdk::requests_mutex);
        const auto i = local_sdk::requests.find(request);
        login = i != local_sdk::requests.end() && i->second;
    }
    if (login) {
        const auto add = reinterpret_cast<decltype(&WinHttpAddRequestHeaders)>(
            reinterpret_cast<void *>(GetProcAddress(GetModuleHandleW(L"winhttp.dll"), "WinHttpAddRequestHeaders")));
        if (!add || !add(request, local_sdk::session.c_str(), static_cast<DWORD>(local_sdk::session.size()),
                         WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE)) {
            local_sdk::write_log("local_sdk_session_header_failed\n", false);
            return FALSE;
        }
        local_sdk::write_log("local_sdk_session_attached\n", false);
    }
    return reinterpret_cast<decltype(&WinHttpSendRequest)>(original)(request, headers, headers_len, body, body_len, total, context);
}
extern "C" uintptr_t astralia_local_sdk_close(uintptr_t original, HINTERNET request) {
    {
        std::lock_guard<std::mutex> lock(local_sdk::requests_mutex);
        local_sdk::requests.erase(request);
    }
    return reinterpret_cast<decltype(&WinHttpCloseHandle)>(original)(request);
}
extern "C" void astralia_autologin_start() {
    if (astralia_local_sdk_enabled()) {
        local_sdk::write_log("autologin_native_proxy_mode", true);
        return;
    }
    const auto t = CreateThread(nullptr, 0, local_sdk::autologin_worker, nullptr, 0, nullptr);
    if (t)
        CloseHandle(t);
    else
        local_sdk::write_log("autologin_callback_failed", true);
}
extern "C" uintptr_t astralia_autologin_invoke(const char *method, const char *params, uintptr_t callback, unsigned id, uintptr_t original) {
    using Invoke = void (*)(const char *, const char *, uintptr_t, unsigned);
    using Callback = void (*)(unsigned, const char *);
    const auto name = local_sdk::bounded_cstr(method);
    if (name == "login" || name == "login_switch_role_external" || name == "get_combo_login_result") {
        if (callback && !local_sdk::autologin_response.empty()) {
            reinterpret_cast<Callback>(callback)(id, local_sdk::autologin_response.c_str());
            local_sdk::write_log("autologin_callback_delivered", true);
            return 0;
        }
        local_sdk::write_log("autologin_callback_failed", true);
        return 0;
    }
    if (name.find("login") != std::string::npos)
        local_sdk::write_log("autologin_sdk_method_unrecognized", true);
    if (original)
        reinterpret_cast<Invoke>(original)(method, params, callback, id);
    return 0;
}
#endif
