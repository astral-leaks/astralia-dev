#pragma once
#ifdef _WIN32
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#endif

#include <algorithm>
#include <atomic>
#include <cmath>
#include <cstdint>
#include <string_view>

enum class FeatureState { Inactive, Active, Waiting, Blocked, Partial };

void mizuki_noclip_tick(bool enabled, bool input_allowed, float seconds, double speed_percent = 50.0);
FeatureState mizuki_noclip_status();

void mizuki_sprint_tick(bool enabled);
FeatureState mizuki_sprint_status();

void mizuki_fov_tick(bool enabled, float degrees);
FeatureState mizuki_fov_status();

void mizuki_fps_tick(bool enabled, int limit);
FeatureState mizuki_fps_status();

bool mizuki_free_camera_available();
void mizuki_free_camera_tick(bool active, float seconds, float forward, float right, float up, float speed);
void mizuki_free_camera_mouse(long x, long y);
void mizuki_free_camera_render_end();

inline bool mizuki_burst_camera_path(std::u16string_view path) {
    const auto filename = path.substr(path.find_last_of(u"/\\") + 1);
    constexpr std::u16string_view burst = u"_ElementalBurst";
    const auto marker = filename.find(burst);
    if (filename.substr(0, 7) != u"Camera_" || marker == std::u16string_view::npos || marker <= 7)
        return false;
    const auto suffix = filename.substr(marker + burst.size());
    return suffix.empty() || suffix.front() == u'_' || suffix.front() == u'.';
}

void mizuki_cutin_tick(bool enabled, bool free_camera = false);
FeatureState mizuki_cutin_status();

namespace mizuki_noclip {
struct Vector {
    float x = 0, y = 0, z = 0;
};
struct Input {
    float forward = 0, right = 0, up = 0;
};
struct Actor {
    virtual ~Actor() = default;
    virtual std::uintptr_t identity() const = 0;
    virtual bool alive() const = 0;
    virtual bool capture() = 0;
    virtual bool suspend_physics() = 0;
    virtual void restore() = 0;

    virtual void restore_survivors() {}
    virtual Vector position() = 0;
    virtual void position(Vector) = 0;
};
class Flight {
    Actor *actor_ = nullptr;
    Vector target_{};

  public:
    bool active() const { return actor_ != nullptr; }
    void rebase() {
        if (actor_ && actor_->alive())
            target_ = actor_->position();
    }
    void stop() {
        if (!actor_)
            return;
        auto *previous = actor_;
        actor_ = nullptr;
        if (previous->alive())
            previous->restore();
        else
            previous->restore_survivors();
    }
    bool begin(Actor &actor) {
        if (actor_ == &actor)
            return true;
        stop();
        if (!actor.alive() || !actor.capture())
            return false;
        target_ = actor.position();
        if (!std::isfinite(target_.x) || !std::isfinite(target_.y) || !std::isfinite(target_.z)) {
            actor.restore();
            return false;
        }
        if (!actor.suspend_physics()) {
            actor.restore();
            return false;
        }
        actor_ = &actor;
        return true;
    }
    bool tick(Input input, Vector forward, float seconds, float units_per_second = 14.4f) {
        if (!actor_ || !actor_->alive()) {
            stop();
            return false;
        }
        if (!std::isfinite(seconds) || seconds < 0 || !std::isfinite(units_per_second) ||
            units_per_second < 0 || !std::isfinite(input.forward) || !std::isfinite(input.right) ||
            !std::isfinite(input.up))
            return false;
        seconds = std::min(seconds, 0.05f);
        float length = std::hypot(forward.x, forward.z);
        if (!std::isfinite(length) || length < 0.001f) {
            forward = {0, 0, 1};
            length = 1;
        }
        const float fx = forward.x / length, fz = forward.z / length;
        Vector delta{fx * input.forward + fz * input.right, input.up, fz * input.forward - fx * input.right};
        length = std::sqrt(delta.x * delta.x + delta.y * delta.y + delta.z * delta.z);
        const auto distance = units_per_second * seconds / std::max(1.f, length);
        target_.x += delta.x * distance;
        target_.y += delta.y * distance;
        target_.z += delta.z * distance;
        if (!actor_->suspend_physics()) {
            stop();
            return false;
        }
        actor_->position(target_);
        return true;
    }
};
}

namespace mizuki_fps {
inline bool valid(int value) { return value >= 1 && value <= 1000; }
struct Policy {
    std::atomic<int> limit{0};
    int original_fps = 0, original_vsync = 0;
    bool saved = false;
    template <class GetFps, class GetVsync, class SetFps, class SetVsync>
    bool tick(bool enabled, int desired, GetFps get_fps, GetVsync get_vsync, SetFps set_fps,
              SetVsync set_vsync) {
        if (!enabled) {
            limit.store(0, std::memory_order_release);
            if (saved) {
                set_fps(original_fps);
                set_vsync(original_vsync);
                saved = false;
            }
            return true;
        }
        if (!valid(desired))
            return false;
        if (!saved) {
            original_fps = get_fps();
            original_vsync = get_vsync();
            saved = true;
        }
        limit.store(desired, std::memory_order_release);
        set_vsync(0);
        set_fps(desired);
        return true;
    }
    int fps_request(int requested) const {
        const auto value = limit.load(std::memory_order_acquire);
        return value ? value : requested;
    }
    int vsync_request(int requested) const { return limit.load(std::memory_order_acquire) ? 0 : requested; }
};
}

namespace mizuki_teleport {
struct Point {
    float x, y;
};
struct Rect {
    float x, y, width, height;
};
inline bool destination(Point local, Rect visible, Rect world, Point &out) {
    for (float v : {local.x, local.y, visible.x, visible.y, visible.width, visible.height, world.x, world.y,
                    world.width, world.height})
        if (!std::isfinite(v))
            return false;
    if (visible.width <= 0 || visible.height <= 0 || world.width <= 0 || world.height <= 0)
        return false;
    const auto x = (local.x - visible.x) / visible.width, y = (local.y - visible.y) / visible.height;
    if (x < 0 || x > 1 || y < 0 || y > 1)
        return false;
    out = {world.x + x * world.width, world.y + y * world.height};
    return std::isfinite(out.x) && std::isfinite(out.y) && std::abs(out.x) <= 1000000 &&
           std::abs(out.y) <= 1000000;
}
}

#include <array>
#include <cmath>
#include <fstream>
#include <string>
#include <sstream>
namespace mizuki_menu {
inline constexpr int force_opaque_alpha = -100;
struct Feature {
    const char *key;
    const wchar_t *label;
};
inline constexpr std::size_t no_fog = 10, burst_camera = 11, free_camera = 12;
inline constexpr std::size_t fps_limit = 13, fps_value = 6;
inline constexpr std::array<Feature, 14> features{{{"fly_noclip", L"Fly Mode"},
                                                   {"no_sprint_cd", L"No Sprint Cooldown"},
                                                   {"transparency", L"Transparency"},
                                                   {"dumb_enemy", L"Dumb Enemy"},
                                                   {"fov_custom", L"FOV"},
                                                   {"camera_zoom", L"Camera Zoom"},
                                                   {"peeking", L"Peeking"},
                                                   {"paimon_follow", L"Paimon Follow"},
                                                   {"custom_time", L"Custom Time"},
                                                   {"mouse_teleport", L"Mouse Teleport"},
                                                   {"remove_fog", L"No Fog"},
                                                   {"burst_camera_freedom", L"Burst Camera Freedom"},
                                                   {"free_camera", L"Free Camera"},
                                                   {"fps_limit", L"FPS Limit"}}};
struct Parameter {
    const char *key;
    const wchar_t *label;
    double initial, minimum, maximum;
    bool integral;
};
inline constexpr std::size_t free_camera_speed = 5;
inline constexpr double default_free_camera_speed = 5;
inline constexpr std::array<Parameter, 7> parameters{
    {{"transparency_alpha", L"Invisibility", 0, force_opaque_alpha, 255, true},
     {"fov_degrees", L"FOV", 60, 1, 179, false},
     {"camera_zoom_multiplier", L"Zoom", 1, 0.01, 4, false},
     {"time_hour", L"Time", 12, 0, 23.999999, false},
     {"noclip_speed", L"Noclip Speed", 50, 0, 100, true},
     {"free_camera_speed", L"Free Cam Speed", default_free_camera_speed, 0.5, 20, false},
     {"fps_limit_value", L"FPS (1-1000)", 60, 1, 1000, true}}};
struct Settings {
    std::array<bool, features.size()> enabled{};
    std::array<double, parameters.size()> values{0, 60, 1, 12, 50, default_free_camera_speed, 60};
};
inline bool parse_number(const std::string &text, double &value) {
    try {
        std::size_t end = 0;
        double parsed = std::stod(text, &end);
        if (end != text.size() || !std::isfinite(parsed))
            return false;
        value = parsed;
        return true;
    } catch (...) {
        return false;
    }
}
inline bool parse_parameter(std::size_t index, const std::string &text, double &value) {
    return parse_number(index == 0 && text == "-100%" ? "-100" : text, value);
}
inline bool valid(const Settings &s) {
    for (std::size_t i = 0; i < parameters.size(); ++i) {
        const auto &p = parameters[i];
        const auto v = s.values[i];
        if (!std::isfinite(v) || v < p.minimum || v > p.maximum ||
            (i == 0 && v < 0 && v != force_opaque_alpha) || (p.integral && std::floor(v) != v)) {
            return false;
        }
    }
    return true;
}
inline bool read(std::istream &input, Settings &result) {
    Settings draft;
    std::string line;
    while (std::getline(input, line)) {
        if (!line.empty() && line.back() == '\r')
            line.pop_back();
        if (line.empty() || line[0] == '#')
            continue;
        const auto eq = line.find('=');
        if (eq == std::string::npos) {
            return false;
        }
        const auto key = line.substr(0, eq), value = line.substr(eq + 1);
        bool known = false;
        if (key == "teleport_x" || key == "teleport_y" || key == "teleport_z") {
            double discarded;
            if (!parse_number(value, discarded)) {
                return false;
            }
            continue;
        }
        if (key == "camera_distance") {
            double legacy;
            if (!parse_number(value, legacy)) {
                return false;
            }
            draft.values[2] = 1;
            continue;
        }
        for (std::size_t i = 0; i < features.size(); ++i)
            if (key == features[i].key) {
                if (value != "0" && value != "1") {
                    return false;
                }
                draft.enabled[i] = value == "1";
                known = true;
            }
        for (std::size_t i = 0; i < parameters.size(); ++i)
            if (key == parameters[i].key) {
                if (!parse_parameter(i, value, draft.values[i])) {
                    return false;
                }
                known = true;
            }
        if (!known) {
            return false;
        }
    }
    if (input.bad()) {
        return false;
    }
    if (!valid(draft))
        return false;
    result = draft;
    return true;
}
inline void write(std::ostream &out, const Settings &s) {
    out.precision(17);
    for (std::size_t i = 0; i < features.size(); ++i)
        out << features[i].key << '=' << s.enabled[i] << '\n';
    for (std::size_t i = 0; i < parameters.size(); ++i)
        out << parameters[i].key << '=' << s.values[i] << '\n';
}
}

#include <istream>
#include <cmath>
#include <string>
namespace mizuki_training {
struct Lease {
    bool present = false, locked = false;
    unsigned target = 0;
    float x = 0, y = 0, z = 0;
    std::string endpoint;
    bool stop_available() const { return present && target && endpoint != "-"; }
};
inline Lease read(std::istream &input) {
    Lease row;
    std::string tag, extra;
    int locked;
    if (!(input >> tag >> locked >> row.target >> row.x >> row.y >> row.z >> row.endpoint) || tag != "lab" ||
        (locked != 0 && locked != 1) || !std::isfinite(row.x) || !std::isfinite(row.y) ||
        !std::isfinite(row.z) || (input >> extra))
        return {};
    row.present = true;
    row.locked = locked == 1;
    return row;
}

struct Policy {
    bool managed = false;
    bool update(const Lease &row, bool manual) {
        const bool enabled = row.present ? row.locked : (!managed && manual);
        managed = row.present;
        return enabled;
    }
};
}

#include <filesystem>
#include <fstream>
#include <sstream>
#include <chrono>
#include <cmath>
#include <iomanip>
#include <cstdint>
namespace mizuki_warp {
inline constexpr float landing_clearance = 1.2f;
inline constexpr char review_request_file[] = "review-request.conf";
struct Manifest {
    unsigned uid = 0, scene = 0, token = 0;
    std::string nonce;
    bool active = false;
    std::uint64_t ack = 0;
};
struct Request {
    Manifest session;
    std::uint64_t id = 0;
    long long timestamp = 0;
    unsigned mode = 0;
    float x = 0, y = 0, z = 0;
};
inline long long now() {
    return std::chrono::duration_cast<std::chrono::seconds>(
               std::chrono::system_clock::now().time_since_epoch())
        .count();
}
inline bool read_manifest(const std::filesystem::path &dir, Manifest &out) {
    std::ifstream in(dir / "active.conf");
    std::string magic, extra;
    unsigned active = 0;
    Manifest m;
    if (!(in >> magic >> m.uid >> m.scene >> m.nonce >> m.token >> active >> m.ack) ||
        magic != "MIZUKI_MAP_V1" || !m.uid || !m.scene || !m.token || m.nonce.size() != 32 || active > 1 ||
        (in >> extra))
        return false;
    m.active = active;
    out = m;
    return true;
}
inline bool valid(const Request &r, const Manifest &m, std::uint64_t previous) {
    return m.active && r.session.uid == m.uid && r.session.scene == m.scene && r.session.nonce == m.nonce &&
           r.session.token == m.token && r.id > previous && std::abs(now() - r.timestamp) <= 30 &&
           r.mode <= 1 && std::isfinite(r.x) && std::isfinite(r.y) && std::isfinite(r.z) &&
           std::abs(r.x) <= 1000000 && std::abs(r.y) <= 1000000 && std::abs(r.z) <= 1000000;
}
inline bool write_request(const std::filesystem::path &dir, const Request &r) {
    std::error_code error;
    std::filesystem::create_directories(dir, error);
    if (error)
        return false;
    std::ofstream out(dir / "request.tmp");
    out << std::setprecision(9) << "MIZUKI_MAP_V1 " << r.session.uid << ' ' << r.session.scene << ' '
        << r.session.nonce << ' ' << r.session.token << ' ' << r.id << ' ' << r.timestamp << ' ' << r.mode
        << ' ' << r.x << ' ' << r.y << ' ' << r.z << '\n';
    out.close();
    if (!out)
        return false;
    std::filesystem::rename(dir / "request.tmp", dir / "request.conf", error);
    return !error;
}
}

#include <algorithm>
#include <numeric>
#include <stdexcept>
namespace mizuki_screen {
struct Size {
    int width, height;
};
inline Size fit(unsigned preset, Size monitor, Size work, Size chrome) {
    if (preset < 1 || preset > 5 || monitor.width <= 0 || monitor.height <= 0 || chrome.width < 0 ||
        chrome.height < 0)
        throw std::runtime_error("");
    Size ratio = preset == 1
                     ? monitor
                     : (preset == 2 ? Size{16, 9}
                                    : (preset == 3 ? Size{4, 3} : (preset == 4 ? Size{21, 9} : Size{3, 2})));
    const int divisor = std::gcd(ratio.width, ratio.height);
    ratio.width /= divisor;
    ratio.height /= divisor;
    const int width = work.width - chrome.width - 32, height = work.height - chrome.height - 32;
    const int scale = std::min(width / ratio.width, height / ratio.height);
    if (width <= 0 || height <= 0 || scale < 1)
        throw std::runtime_error("");
    return {ratio.width * scale, ratio.height * scale};
}
}

namespace mizuki_menu {
struct Fog {
    bool active = false, original = false;
    template<class Read, class Write> void tick(bool enabled, Read get, Write set) {
        if (enabled) {
            bool current = get();
            if (!active) original = current;
            if (current) set(false);
        } else if (active) {
            set(original);
        }
        active = enabled;
    }
};
}

#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <vector>

namespace mizuki_ability_check {

struct ExecSection {
    const unsigned char *data;
    std::size_t size;
    std::size_t rva;
};

struct GuardSite {
    std::size_t xref_rva;
    std::size_t code_switch_rva;
    std::uint32_t switch_id;
};

struct DiscoveryResult {
    std::size_t code_switch_rva = 0;
    std::vector<std::uint32_t> switch_ids;
    std::vector<GuardSite> sites;
};

inline bool rva_in_exec(const std::vector<ExecSection> &sections, std::size_t rva) {
    for (const auto &s : sections) {
        if (rva >= s.rva && rva - s.rva < s.size) {
            return true;
        }
    }
    return false;
}

inline DiscoveryResult scan_guards(const std::vector<ExecSection> &sections,
                                   const std::vector<std::size_t> &slot_rvas) {
    DiscoveryResult result;
    if (sections.empty() || slot_rvas.empty()) {
        return result;
    }

    auto is_target_slot = [&](std::size_t rva) {
        return std::find(slot_rvas.begin(), slot_rvas.end(), rva) != slot_rvas.end();
    };

    for (const auto &sec : sections) {
        if (!sec.data || sec.size < 20)
            continue;
        for (std::size_t i = 0; i + 7 <= sec.size; ++i) {

            const unsigned char rex = sec.data[i];
            if ((rex != 0x48 && rex != 0x4C) || sec.data[i + 1] != 0x8B || (sec.data[i + 2] & 0xC7) != 0x05) {
                continue;
            }
            std::int32_t disp = 0;
            std::memcpy(&disp, sec.data + i + 3, sizeof(disp));
            const std::int64_t next_rva = static_cast<std::int64_t>(sec.rva + i + 7);
            const std::int64_t target = next_rva + disp;
            if (target < 0 || !is_target_slot(static_cast<std::size_t>(target))) {
                continue;
            }

            const std::size_t win_start = (i > 28) ? (i - 28) : 0;
            for (std::size_t g = i; g > win_start; --g) {
                const std::size_t pos = g - 1;
                if (sec.data[pos] != 0xB9)
                    continue;
                if (pos + 14 > i)
                    continue;
                if (sec.data[pos + 5] != 0xE8)
                    continue;
                if (sec.data[pos + 10] != 0x84 || sec.data[pos + 11] != 0xC0)
                    continue;

                std::size_t guard_end = 0;
                if (pos + 18 <= i && sec.data[pos + 12] == 0x0F && sec.data[pos + 13] == 0x85) {
                    guard_end = pos + 18;
                } else if (pos + 14 <= i && sec.data[pos + 12] == 0x75) {
                    guard_end = pos + 14;
                } else {
                    continue;
                }

                if (i - guard_end > 6)
                    continue;

                std::uint32_t switch_id = 0;
                std::int32_t call_rel = 0;
                std::memcpy(&switch_id, sec.data + pos + 1, sizeof(switch_id));
                std::memcpy(&call_rel, sec.data + pos + 6, sizeof(call_rel));
                const std::int64_t call_target = static_cast<std::int64_t>(sec.rva + pos + 10) + call_rel;
                if (call_target <= 0 || !rva_in_exec(sections, static_cast<std::size_t>(call_target))) {
                    continue;
                }
                if (switch_id == 0 || switch_id > 1000000u) {
                    continue;
                }

                result.sites.push_back(GuardSite{
                    sec.rva + i,
                    static_cast<std::size_t>(call_target),
                    switch_id,
                });
                break;
            }
        }
    }

    if (result.sites.empty()) {
        return result;
    }

    const std::size_t common_target = result.sites[0].code_switch_rva;
    for (const auto &site : result.sites) {
        if (site.code_switch_rva != common_target) {
            result.sites.clear();
            result.switch_ids.clear();
            return result;
        }
        if (std::find(result.switch_ids.begin(), result.switch_ids.end(), site.switch_id) ==
            result.switch_ids.end()) {
            result.switch_ids.push_back(site.switch_id);
        }
    }
    result.code_switch_rva = common_target;
    return result;
}

}

#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <initializer_list>
#include <vector>

namespace mizuki_ping {
struct Site {
    std::size_t entry, formatter, setter;
};

inline bool bytes(const unsigned char *at, std::initializer_list<unsigned char> pattern) {
    return std::equal(pattern.begin(), pattern.end(), at);
}

inline std::size_t call_target(const unsigned char *code, std::size_t call, std::size_t base) {
    std::int32_t displacement;
    std::memcpy(&displacement, code + call + 1, sizeof displacement);
    return static_cast<std::size_t>(static_cast<std::int64_t>(base + call + 5) + displacement);
}

inline std::vector<Site> scan(const unsigned char *code, std::size_t size, std::size_t rva) {
    std::vector<Site> sites;
    constexpr std::size_t body_limit = 0x180;
    for (std::size_t entry = 0; entry + body_limit <= size; ++entry) {
        const auto *body = code + entry;

        if (!bytes(body, {0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec}) ||
            !bytes(body + 12, {0x45, 0x89, 0xc1}))
            continue;
        const bool widget_in_r14 = bytes(body + 15, {0x49, 0x89, 0xd6});
        if ((!widget_in_r14 && !bytes(body + 15, {0x48, 0x89, 0xd6})) ||
            !bytes(body + 18, {0x48, 0x89, 0xcf}))
            continue;

        std::size_t clamp = 21;
        while (clamp < 64 &&
               !bytes(body + clamp, {0x41, 0x39, 0xc1, 0x41, 0x0f, 0x42, 0xc1, 0x89, 0x44, 0x24}))
            ++clamp;
        if (clamp == 64)
            continue;
        const unsigned char local = body[clamp + 10];
        bool widget = false;
        for (std::size_t i = clamp + 11; i + 4 <= body_limit; ++i) {
            if (bytes(body + i,
                      {static_cast<unsigned char>(widget_in_r14 ? 0x49 : 0x48), 0x8b, 0x5e, 0x30})) {
                widget = true;
                break;
            }
        }
        if (!widget)
            continue;

        std::size_t formatter = 0, setter = 0;
        for (std::size_t i = clamp + 11; i + 11 <= body_limit; ++i) {
            const auto *at = body + i;

            if (bytes(at, {0x48, 0x8d, 0x54, 0x24, local, 0xe8}))
                formatter = call_target(body, i + 5, rva + entry);
            else if (!formatter && (bytes(at, {0x31, 0xc9, 0x48, 0x89, 0xf2, 0xe8}) ||
                                    bytes(at, {0x31, 0xc9, 0x4c, 0x89, 0xf2, 0xe8})))
                formatter = call_target(body, i + 5, rva + entry);
            if (formatter && (bytes(at, {0x48, 0x89, 0xd9, 0x48, 0x89, 0xc2, 0xe8}) ||
                              bytes(at, {0x4c, 0x89, 0xf1, 0x48, 0x89, 0xc2, 0xe8}))) {
                setter = call_target(body, i + 6, rva + entry);
                break;
            }
        }
        if (formatter && setter)
            sites.push_back({rva + entry, formatter, setter});
    }
    return sites;
}

inline bool matching_pair(const std::vector<Site> &sites) {
    return sites.size() == 2 && sites[0].formatter == sites[1].formatter &&
           sites[0].setter == sites[1].setter;
}
}

#include <atomic>
#include <cstdint>
namespace mizuki_boss {
inline std::atomic<std::uintptr_t> candidate{0};
}

#include <cstdint>
#include <istream>
#include <optional>
#include <string>
#include <vector>

namespace mizuki_boss {

struct Visibility {
    using Id = std::uintptr_t;
    struct Change {
        Id component, instance;
        bool alpha, touched;
    };
    std::vector<Change> changed;
    template <class UI> void expose(UI &ui, Id control, bool alpha) {
        const auto instance = ui.instance(control);
        if (!instance)
            return;
        bool tracked = false;
        for (auto &item : changed) {
            if (item.component == control && item.instance == instance && item.alpha == alpha) {
                tracked = item.touched = true;
                break;
            }
        }
        if (!ui.hidden(control, alpha))
            return;
        if (!tracked)
            changed.push_back({control, instance, alpha, true});
        ui.visible(control, alpha, true);
    }
    template <class UI> void finish(UI &ui) {
        for (auto it = changed.begin(); it != changed.end();) {
            if (it->touched) {
                it->touched = false;
                ++it;
                continue;
            }
            if (ui.instance(it->component) == it->instance && ui.still_exposed(it->component, it->alpha))
                ui.visible(it->component, it->alpha, false);
            it = changed.erase(it);
        }
    }
};

struct Encounter {
    std::uint64_t stamp{};
    unsigned owner{}, monster{}, hp{}, skill{};
    int charge{};
    std::string title;

    bool legend{};
    bool fresh(std::uint64_t now) const { return stamp <= now + 1000 && now <= stamp + 3000; }
    static std::optional<Encounter> read(std::istream &in, std::uint64_t now) {
        Encounter row;
        unsigned version{};
        if (!(in >> version >> row.stamp >> row.owner >> row.monster >> row.hp >> row.skill >> row.charge) ||
            (version != 1 && version != 2) || !row.fresh(now) || row.owner >> 27 != 2 || !row.monster ||
            row.hp > 10000 || row.charge < -1 || row.charge > 10000 || in.get() != '\n' ||
            !std::getline(in, row.title) || row.title.empty() || row.title.size() >= 254 ||
            row.title.find('\0') != std::string::npos || in.peek() != std::char_traits<char>::eof())
            return std::nullopt;
        row.legend = version == 2;
        if (row.legend && (row.skill || row.charge != -1 || !row.hp))
            return std::nullopt;
        return row;
    }
};

struct NativePanel {
    using Id = std::uintptr_t;
    Id page{}, panel{}, fill{}, button{};
    unsigned owner{};
    bool started{};
    template <class UI> void update(UI &ui, const Encounter *view) {
        const Id active = ui.page();
        if (!view || !active || page != active || owner != view->owner) {
            if (started && active && active == page && ui.panel(active) == panel)
                ui.hide(active, panel);
            *this = {};
        }
        if (!view || !active)
            return;
        if (view->legend) {
            const Id target = ui.panel(active);
            if (target && !ui.dormant(target) && ui.legend_owner(*view)) {
                page = active;
                owner = view->owner;
                panel = target;
                ui.legend_title(target);
            } else
                *this = {};
            return;
        }
        page = active;
        owner = view->owner;
        button = 0;
        if (view->skill) {
            button = ui.activity(view->skill);
            if (button && view->charge >= 0)
                ui.progress(button, float(view->charge) / 10000.f);
        }
        Id target = ui.panel(page);
        bool created = false;
        if (!target) {
            ui.bind(page, *view);
            target = ui.panel(page);
            created = target != 0;
        }
        if (panel != target) {
            panel = target;
            fill = 0;
            started = panel && (created || ui.dormant(panel));
        }
        if (!panel)
            return;
        ui.show(page, panel);
        const Id health = ui.health(panel);
        if (health && health != fill)
            ui.initialize(health, float(view->hp) / 10000.f);
        if (health)
            ui.name(panel, view->title);
        fill = health;
        if (fill)
            ui.update(fill, float(view->hp) / 10000.f);
    }
};
}

#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <iterator>
#include <vector>

namespace mizuki_boss {

inline constexpr unsigned ids[] = {
20012301u,
20040101u,
20040102u,
20040181u,
20040201u,
20040202u,
20040301u,
20040302u,
20040401u,
20040402u,
20040501u,
20040502u,
20040601u,
20040602u,
20040701u,
20040702u,
20050101u,
20050102u,
20050103u,
20051201u,
20051202u,
20051203u,
20051204u,
20051205u,
20051206u,
20051601u,
20070101u,
20070102u,
20081001u,
20081002u,
20081003u,
20081004u,
20081011u,
20081101u,
20081201u,
20081202u,
20081203u,
20081204u,
20081205u,
20090102u,
20090103u,
21030701u,
21030702u,
21030703u,
21030801u,
21030802u,
22060101u,
22060102u,
22100101u,
22100102u,
22100201u,
22100202u,
22100301u,
22100302u,
22100303u,
22100304u,
22100401u,
22100501u,
22120101u,
22121601u,
22121602u,
22121603u,
22121604u,
22121701u,
22132001u,
22132002u,
22132003u,
22132004u,
22132005u,
22150101u,
22150102u,
22150103u,
22150104u,
22150105u,
22150106u,
22170101u,
22170102u,
23021101u,
23060101u,
23060190u,
23060201u,
23060301u,
23060302u,
23060303u,
23060304u,
23060401u,
23060402u,
23060403u,
23060404u,
23060405u,
23060501u,
23060502u,
23060503u,
23079402u,
23090101u,
23090102u,
24010110u,
24010401u,
24021101u,
24021102u,
24021181u,
24030301u,
24030302u,
24030303u,
24030304u,
24030305u,
24030381u,
24050101u,
24050181u,
24061301u,
24061302u,
24061303u,
24070101u,
24070102u,
24070201u,
24070202u,
24070301u,
24080101u,
24080102u,
24080103u,
24080104u,
24080105u,
24090201u,
24090202u,
24090203u,
24090204u,
24090205u,
24090206u,
24090301u,
24090302u,
24090401u,
24090501u,
24090502u,
24090503u,
24090504u,
24090701u,
24090702u,
24090703u,
24090704u,
24090705u,
24100101u,
24100102u,
24100103u,
24100104u,
24111101u,
24111103u,
24111104u,
24111105u,
24111301u,
25090101u,
25090102u,
25090103u,
25090104u,
25090105u,
25090106u,
25090107u,
25090201u,
25090301u,
25090401u,
25100501u,
25132901u,
25133001u,
25133101u,
25133801u,
25134601u,
25134602u,
25134603u,
25134604u,
25134605u,
25134606u,
25135201u,
25135202u,
25135203u,
25135204u,
25135205u,
25135206u,
25135207u,
25135401u,
25137101u,
25139001u,
25139002u,
25139003u,
25139004u,
25139005u,
25139006u,
25140101u,
25140102u,
25140103u,
25140104u,
25140201u,
25140202u,
25140203u,
25141101u,
25141102u,
25141110u,
25141111u,
25502501u,
25520101u,
25560201u,
25560203u,
25560204u,
25560205u,
25560206u,
25560207u,
25600101u,
26010103u,
26010104u,
26010105u,
26020101u,
26020102u,
26020103u,
26020181u,
26020201u,
26020202u,
26020203u,
26020281u,
26020301u,
26020381u,
26050101u,
26050201u,
26050301u,
26050401u,
26050402u,
26050403u,
26050404u,
26050405u,
26050501u,
26050502u,
26050701u,
26050702u,
26050703u,
26050801u,
26050802u,
26050803u,
26080101u,
26110101u,
26110102u,
26110103u,
26110181u,
26120501u,
26130101u,
26140101u,
26140102u,
26140103u,
26140104u,
26140105u,
26162601u,
26162602u,
26162603u,
26162604u,
26162605u,
26162606u,
26162607u,
26162608u,
26170101u,
26170102u,
26170103u,
26170104u,
26170105u,
26180101u,
26180102u,
26190101u,
26190102u,
26190103u,
26220301u,
26220302u,
26220303u,
26220304u,
26230301u,
26230302u,
26230303u,
26230304u,
26230305u,
26240201u,
26240202u,
26240290u,
26240291u,
26270301u,
26270302u,
26270303u,
26270304u,
26270305u,
26280101u,
26300501u,
26300502u,
26300503u,
26300504u,
26300505u,
26300506u,
26300507u,
26300508u,
26300509u,
26300510u,
26301101u,
26301102u,
26302101u,
26302102u,
26302103u,
26302104u,
26302105u,
26302106u,
26302107u,
26310501u,
26310502u,
26310503u,
26310504u,
26310505u,
26310506u,
26310507u,
26310601u,
26310901u,
26310902u,
26311001u,
26311002u,
26311003u,
26311004u,
26311005u,
28021801u,
29010101u,
29010102u,
29010103u,
29010104u,
29010201u,
29020101u,
29020102u,
29020201u,
29030101u,
29030102u,
29030103u,
29030104u,
29030105u,
29030106u,
29040101u,
29040102u,
29040103u,
29040104u,
29040111u,
29050101u,
29050102u,
29050103u,
29050104u,
29060101u,
29060102u,
29060201u,
29060202u,
29060203u,
29070101u,
29070102u,
29070103u,
29070104u,
29070105u,
29070106u,
29080101u,
29080102u,
29080103u,
29080104u,
29090101u,
29090102u,
29090201u,
29090202u,
29090203u,
29090304u,
29100101u,
29100102u,
29100103u,
29100104u,
29100105u,
29110101u,
29110102u,
29120101u,
29120102u,
29120201u,
29120202u,
29121101u,
29121102u,
29121201u,
29121202u,
29122000u,
29130101u,
29130201u,
29130202u,
29130301u,
29130302u,
29130401u,
29140101u,
29140102u,
29150101u,
29150102u,
29150103u,
29150104u,
29160101u,
29170101u,
29170102u,
29170103u,
84509011u,
84509012u,
84622032u,
84623031u,
84623032u,

};
inline bool eligible_in(unsigned id, bool placement_present, const std::vector<unsigned> &extra_ids,
                        const std::vector<unsigned> &profile = {}) {
    if (placement_present || !id)
        return false;
    const bool primary = profile.empty() ? std::binary_search(std::begin(ids), std::end(ids), id)
                                         : std::binary_search(profile.begin(), profile.end(), id);
    return primary || std::binary_search(extra_ids.begin(), extra_ids.end(), id);
}
inline bool eligible(unsigned id, bool placement_present) {
    return !placement_present && std::binary_search(std::begin(ids), std::end(ids), id);
}

struct BytePattern {
    const unsigned char *bytes;
    const unsigned char *wild;
    unsigned length;
    unsigned site_delta;
    unsigned rip_slot_delta;
    unsigned call_delta;
};

struct Offsets {
    unsigned combat;
    unsigned entity;
    unsigned monster_id;
    unsigned placement;
    unsigned classification;
    unsigned bar_kind;
    unsigned routing;
};

struct Record {
    const char *client;
    BytePattern presentation;
    BytePattern gate;
    BytePattern gauge_init;
    BytePattern gauge_update;
    Offsets offsets;
    BytePattern gauge_placement{};
    bool gate_model_in_rcx = false;
    BytePattern model_classification{};
};

struct Section {
    std::uintptr_t start;
    std::size_t size;
    bool executable;
};

struct Resolved {
    const Record *record;
    std::uintptr_t presentation;
    std::uintptr_t gate;
    std::uintptr_t gauge_init;
    std::uintptr_t gauge_update;
    std::uintptr_t entity_klass_slot;
    std::uintptr_t helper;
};
struct Locations {
    const char *record;
    std::uintptr_t presentation, gate, gauge_init, gauge_update, entity_klass_slot, helper;
};

struct Reader {
    void *user;
    bool (*fill)(void *user, std::uintptr_t rva, unsigned char *out, std::size_t size);
};

inline bool pattern_matches(const unsigned char *at, const BytePattern &pattern) {
    for (unsigned i = 0; i < pattern.length; ++i)
        if (!pattern.wild[i] && at[i] != pattern.bytes[i])
            return false;
    return true;
}

inline bool verify_site(const Reader &reader, std::uintptr_t site, const BytePattern &pattern) {
    if (site < pattern.site_delta || !pattern.length)
        return false;
    std::vector<unsigned char> code(pattern.length);
    return reader.fill(reader.user, site - pattern.site_delta, code.data(), code.size()) &&
           pattern_matches(code.data(), pattern);
}

inline std::uintptr_t classification_site(const Reader &reader, std::uintptr_t placement_site,
                                          const Record &record) {
    if (!record.model_classification.length)
        return placement_site;

    unsigned char branch{};
    if (!reader.fill(reader.user, placement_site + 4, &branch, 1))
        return 0;
    const auto site = placement_site + 5 + static_cast<std::int8_t>(branch);
    return verify_site(reader, site, record.model_classification) ? site : 0;
}

inline bool in_section(const Section *sections, unsigned count, std::uintptr_t rva, bool exec) {
    for (unsigned i = 0; i < count; ++i)
        if (sections[i].executable == exec && rva >= sections[i].start &&
            rva < sections[i].start + sections[i].size)
            return true;
    return false;
}

inline bool scan_unique(const Section *sections, unsigned count, const Reader &reader,
                        const BytePattern &pattern, std::uintptr_t &match, unsigned &found) {
    found = 0;
    if (!pattern.length)
        return false;
    std::vector<unsigned char> buffer;
    for (unsigned i = 0; i < count; ++i) {
        const auto &s = sections[i];
        if (!s.executable)
            continue;
        const std::size_t step = 1u << 20;
        buffer.resize(step + pattern.length);
        std::uintptr_t at = s.start;
        while (at + pattern.length <= s.start + s.size) {
            const auto size = static_cast<std::size_t>(std::min<std::uintptr_t>(step, s.start + s.size - at));
            const auto read_size = static_cast<std::size_t>(
                std::min<std::uintptr_t>(size + pattern.length - 1, s.start + s.size - at));
            if (!reader.fill(reader.user, at, buffer.data(), read_size))
                return false;
            for (std::size_t k = 0; k < size && k + pattern.length <= read_size; ++k) {
                if (pattern_matches(buffer.data() + k, pattern)) {
                    match = at + k;
                    if (++found > 1)
                        return true;
                }
            }
            at += size;
        }
    }
    return true;
}

inline Resolved resolve_core(std::uintptr_t, const Section *sections, unsigned count, const Record *records,
                             unsigned record_count, const Reader &reader) {
    for (unsigned r = 0; r < record_count; ++r) {
        const Record &rec = records[r];
        std::uintptr_t pm = 0, gm = 0, im = 0, um = 0;
        unsigned pf = 0, gf = 0, inf = 0, uf = 0;
        if (!scan_unique(sections, count, reader, rec.presentation, pm, pf) || pf != 1)
            continue;
        if (!scan_unique(sections, count, reader, rec.gate, gm, gf) || gf != 1)
            continue;
        if (!scan_unique(sections, count, reader, rec.gauge_init, im, inf) || inf != 1)
            continue;
        if (!scan_unique(sections, count, reader, rec.gauge_update, um, uf) || uf != 1)
            continue;

        unsigned char raw[4];
        if (!rec.presentation.rip_slot_delta)
            continue;
        if (!reader.fill(reader.user, pm + rec.presentation.rip_slot_delta, raw, 4))
            continue;
        std::int32_t slot_disp{};
        std::memcpy(&slot_disp, raw, 4);
        const auto slot = pm + rec.presentation.rip_slot_delta + 4 + slot_disp;
        if (!in_section(sections, count, slot, false))
            continue;

        auto helper_of = [&](const BytePattern &pat, std::uintptr_t match, bool &ok) {
            ok = false;
            if (!pat.call_delta)
                return std::uintptr_t{0};
            if (!reader.fill(reader.user, match + pat.call_delta, raw, 4))
                return std::uintptr_t{0};
            std::int32_t call_disp{};
            std::memcpy(&call_disp, raw, 4);
            ok = true;
            return match + pat.call_delta + 4 + call_disp;
        };
        bool ok1 = false, ok2 = false;
        const auto h1 = helper_of(rec.presentation, pm, ok1);
        auto h2 = helper_of(rec.gauge_init, im, ok2);
        if (ok2 && rec.gauge_placement.length && in_section(sections, count, h2, true)) {

            unsigned matches = 0;
            unsigned char code[256];
            if (!reader.fill(reader.user, h2, code, sizeof code))
                continue;
            for (unsigned at = 0; at + rec.gauge_placement.length <= sizeof code; ++at) {
                if (!pattern_matches(code + at, rec.gauge_placement))
                    continue;
                std::int32_t disp{};
                const auto rip = rec.gauge_placement.rip_slot_delta;
                std::memcpy(&disp, code + at + rip, sizeof disp);
                if (h2 + at + rip + 4 + disp != slot)
                    continue;
                bool valid;
                if (helper_of(rec.gauge_placement, h2 + at, valid) == h1 && valid)
                    ++matches;
            }
            if (matches != 1)
                continue;
            h2 = h1;
        }
        if (!ok1 || !ok2)
            continue;
        if (!in_section(sections, count, h1, true))
            continue;
        if (h1 != h2)
            continue;
        if (!classification_site(reader, pm + rec.presentation.site_delta, rec))
            continue;
        Resolved out{};
        out.record = &rec;
        out.presentation = pm + rec.presentation.site_delta;
        out.gate = gm + rec.gate.site_delta;
        out.gauge_init = im + rec.gauge_init.site_delta;
        out.gauge_update = um + rec.gauge_update.site_delta;
        out.entity_klass_slot = slot;
        out.helper = h1;
        return out;
    }
    return Resolved{};
}


}

#include <cstdint>
namespace mizuki_runtime {
struct HookRelocation {
    unsigned displacement_offset = 0, next_offset = 0;
    std::int64_t target_delta = 0;
    int internal_offset = -1;
};
struct HookPlan {
    unsigned rva = 0, original_size = 0, code_size = 0, relocation_count = 0;
    unsigned char original[64]{}, code[128]{};
    HookRelocation relocations[16]{};
};
}
#ifdef _WIN32
#include <windows.h>

namespace mizuki_screen {
inline void apply_borderless(HWND hwnd, DWORD expected_pid, int x, int y, Size client) {
    constexpr DWORD frame = WS_OVERLAPPEDWINDOW | WS_MAXIMIZE | WS_MINIMIZE;
    constexpr DWORD edges = WS_EX_DLGMODALFRAME | WS_EX_WINDOWEDGE | WS_EX_CLIENTEDGE | WS_EX_STATICEDGE;

    const auto start = GetTickCount64();
    ULONGLONG stable = 0;
    do {
        DWORD pid = 0;
        if (!GetWindowThreadProcessId(hwnd, &pid) || pid != expected_pid)
            throw std::runtime_error("");
        const DWORD style = GetWindowLongW(hwnd, GWL_STYLE), ex = GetWindowLongW(hwnd, GWL_EXSTYLE);
        RECT outer{}, inner{};
        if (!GetWindowRect(hwnd, &outer) || !GetClientRect(hwnd, &inner))
            throw std::runtime_error("");
        if ((style & WS_POPUP) && !(style & frame) && !(ex & edges) &&
            outer.right - outer.left == client.width && outer.bottom - outer.top == client.height &&
            inner.right == client.width && inner.bottom == client.height) {
            const auto now = GetTickCount64();
            if (!stable)
                stable = now;
            if (now - stable >= 650)
                return;
        } else {
            stable = 0;
            if (style & (WS_MAXIMIZE | WS_MINIMIZE)) {
                ShowWindowAsync(hwnd, SW_SHOWNOACTIVATE);
                Sleep(80);
                continue;
            }
            const DWORD popup = (style & ~frame) | WS_POPUP;
            SetLastError(0);
            if (!SetWindowLongW(hwnd, GWL_STYLE, static_cast<LONG>(popup)) && GetLastError())
                throw std::runtime_error("");
            SetLastError(0);
            if (!SetWindowLongW(hwnd, GWL_EXSTYLE, static_cast<LONG>(ex & ~edges)) && GetLastError()) {
                SetWindowLongW(hwnd, GWL_STYLE, style);
                throw std::runtime_error("");
            }
            if (!SetWindowPos(hwnd, nullptr, x, y, client.width, client.height,
                              SWP_NOACTIVATE | SWP_NOZORDER | SWP_FRAMECHANGED)) {
                SetWindowLongW(hwnd, GWL_STYLE, style);
                SetWindowLongW(hwnd, GWL_EXSTYLE, ex);
                throw std::runtime_error("");
            }
        }
        Sleep(80);
    } while (GetTickCount64() - start < 3500);
    throw std::runtime_error("");
}
}
#endif

#if defined(_WIN32) && !defined(MIZUKI_TOOL)
#include <bindings.hpp>

#include <fields.hpp>

#include <abi.hpp>

#include <clock_camera_sites.hpp>

#include <windows.h>
#include <cstdint>
#include <cstring>
#include <string>
#include <vector>
#include <cmath>
#include <algorithm>
#include <atomic>
#ifdef MIZUKI_RUNTIME_FIXTURE
#include <map>
#endif
namespace mizuki_runtime {
constexpr bool same_target_image(const char *a, const char *b) {
    for (unsigned i = 0;; ++i) {
        if (a[i] != b[i])
            return false;
        if (!a[i])
            return true;
    }
}
static_assert(same_target_image(target_image_sha256, fields::target_image_sha256));
static_assert(same_target_image(target_image_sha256, abi::target_image_sha256));
using Address = std::uintptr_t;
#ifdef MIZUKI_RUNTIME_FIXTURE
inline std::map<unsigned, Address> fixture_apis;
inline Address fixture_image = 0, fixture_static_storage = 0;
inline std::uint64_t fixture_reads = 0;
#endif
inline Address image_base() {
#ifdef MIZUKI_RUNTIME_FIXTURE
    return fixture_image;
#else
    return reinterpret_cast<Address>(GetModuleHandleW(nullptr));
#endif
}
struct Vec3 {
    float x = 0, y = 0, z = 0;
};
struct Matrix {
    float v[16]{};
};
inline bool finite(const Matrix &m) {
    for (float v : m.v)
        if (!std::isfinite(v))
            return false;
    return true;
}
inline bool finite(Vec3 v) { return std::isfinite(v.x) && std::isfinite(v.y) && std::isfinite(v.z); }
template <class T> bool read(Address at, T &out) {
#ifdef MIZUKI_RUNTIME_FIXTURE
    ++fixture_reads;
#endif
    SIZE_T count = 0;
    return at &&
           ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<void *>(at), &out, sizeof(out), &count) &&
           count == sizeof(out);
}
template <class T> T value(Address at) {
    T out{};
    read(at, out);
    return out;
}
template <class T> bool store(Address at, T v) {
    SIZE_T count = 0;
    return at &&
           WriteProcessMemory(GetCurrentProcess(), reinterpret_cast<void *>(at), &v, sizeof(v), &count) &&
           count == sizeof(v);
}
inline unsigned discover_class_name_layout(Address first, const char *first_name, Address second,
                                           const char *second_name) {

    if (!first || !second || first == second || !std::strcmp(first_name, second_name))
        return 0;
    unsigned result = 0;
    auto equal = [](Address at, const char *expected) {
        char text[96]{};
        const auto size = std::strlen(expected) + 1;
        SIZE_T count = 0;
        return size <= sizeof(text) && at &&
               ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<void *>(at), text, size, &count) &&
               count == size && !std::memcmp(text, expected, size);
    };
    for (unsigned offset = 0; offset < 512; offset += sizeof(Address)) {
        if (equal(value<Address>(first + offset), first_name) &&
            equal(value<Address>(second + offset), second_name)) {
            if (result)
                return 0;
            result = offset + 1;
        }
    }
    return result;
}
inline unsigned class_name_layout();
inline std::string managed_class_name(Address klass) {
    const auto layout = class_name_layout();
    if (!layout)
        return {};
    const auto name = value<Address>(klass + layout - 1);
    char text[96]{};
    SIZE_T count = 0;
    if (!name || !ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<void *>(name), text,
                                    sizeof(text) - 1, &count))
        return {};
    return text;
}
inline std::string class_name(Address object) { return managed_class_name(value<Address>(object)); }
inline bool native_alive(Address object, Address native) {
    return object && native && value<Address>(object + fields::native_pointer) == native;
}
inline Address native(Address object) { return value<Address>(object + fields::native_pointer); }
inline bool matches(const Binding &binding) {
#ifdef MIZUKI_RUNTIME_FIXTURE
    return fixture_apis.count(binding.rva) != 0;
#else
    const auto base = image_base();
    unsigned char bytes[16]{};
    SIZE_T count = 0;
    return ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<void *>(base + binding.rva), bytes, 16,
                             &count) &&
           count == 16 && !std::memcmp(bytes, binding.bytes, 16);
#endif
}
template <class Fn> Fn api(const Binding &binding) {
#ifdef MIZUKI_RUNTIME_FIXTURE
    return reinterpret_cast<Fn>(fixture_apis.at(binding.rva));
#else
    return reinterpret_cast<Fn>(image_base() + binding.rva);
#endif
}
inline unsigned class_name_layout() {
#ifdef MIZUKI_RUNTIME_FIXTURE
    return 0x61;
#else
    static std::atomic<unsigned> discovered{0};
    auto layout = discovered.load(std::memory_order_acquire);
    if (layout)
        return layout;
    if (!matches(camera_main) || !matches(component_transform))
        return 0;
    const auto camera = api<Address (*)()>(camera_main)();
    if (!camera)
        return 0;
    const auto transform = api<Address (*)(Address)>(component_transform)(camera);
    if (!transform)
        return 0;
    layout =
        discover_class_name_layout(value<Address>(camera), "Camera", value<Address>(transform), "Transform");
    if (layout)
        discovered.store(layout, std::memory_order_release);
    return layout;
#endif
}
inline Address camera() { return api<Address (*)()>(camera_main)(); }
inline Address callback_storage_reference(Address entry, const Binding &binding) {
    if (binding.bytes[0] != 0x48 || binding.bytes[1] != 0x8b || binding.bytes[2] != 0x05)
        return 0;
    std::int32_t displacement = 0;
    std::memcpy(&displacement, binding.bytes + 3, 4);
    if (entry > UINTPTR_MAX - 7)
        return 0;
    const auto next = entry + 7;
    if (displacement < 0) {
        const auto magnitude = std::uint64_t(-std::int64_t(displacement));
        return magnitude > next ? 0 : next - magnitude;
    }
    return std::uint64_t(displacement) > UINTPTR_MAX - next ? 0 : next + displacement;
}
inline Address storage_slot() {
    static std::atomic<Address> cached{0};
    const auto old = cached.load(std::memory_order_acquire);
    if (old)
        return old;
    if (!matches(camera_pre_cull) || !matches(camera_post_render))
        return 0;
    const auto first = callback_storage_reference(reinterpret_cast<Address>(api<void (*)()>(camera_pre_cull)),
                                                  camera_pre_cull);
    const auto second = callback_storage_reference(
        reinterpret_cast<Address>(api<void (*)()>(camera_post_render)), camera_post_render);
    if (!first || first != second)
        return 0;
    Address current = 0;
    if (!read(first, current))
        return 0;
    cached.store(first, std::memory_order_release);
    return first;
}
inline Address storage() {
#ifdef MIZUKI_RUNTIME_FIXTURE
    return fixture_static_storage;
#else
    const auto slot = storage_slot();
    return slot ? value<Address>(slot) : 0;
#endif
}
inline Address entity_manager() {
    if (!matches(entity_manager_getter))
        return 0;
    const auto m = api<Address (*)(Address)>(entity_manager_getter)(0);
    return class_name(m) == fields::manager_avatar_id_receiver ? m : 0;
}
inline Address ui_manager() {
    if (!matches(ui_manager_getter))
        return 0;
    const auto m = api<Address (*)(Address)>(ui_manager_getter)(0);
    return class_name(m) == fields::ui_camera_receiver ? m : 0;
}
inline Vec3 position(Address transform) {
    Vec3 v;
    api<void (*)(Address, Vec3 *)>(transform_get_position)(transform, &v);
    return v;
}
inline void position(Address transform, Vec3 v) {
    api<void (*)(Address, Vec3 *)>(transform_set_position)(transform, &v);
}
inline bool boolean(const Binding &binding, Address object) {
    return api<bool (*)(Address)>(binding)(object);
}
inline void boolean(const Binding &binding, Address object, bool v) {
    api<void (*)(Address, bool)>(binding)(object, v);
}
inline std::vector<Address> child_renderers(Address entity) {
    std::vector<Address> result;
    const auto object = value<Address>(entity + fields::entity_visual);
    if (class_name(object) != "GameObject" || !native(object) || !matches(managed_string_ansi) ||
        !matches(managed_type) || !matches(child_components))
        return result;
    static Address type = 0;
    if (!type) {
        for (const auto *name :
             {"UnityEngine.Renderer, UnityEngine", "UnityEngine.Renderer, UnityEngine.CoreModule"}) {
            const auto s = api<Address (*)(const char *)>(managed_string_ansi)(name);
            if (!s)
                continue;
            type = api<Address (*)(Address, bool, Address)>(managed_type)(s, false, 0);
            if (type)
                break;
        }
    }
    if (!type)
        return result;
    const auto array =
        api<Address (*)(Address, Address, bool, Address)>(child_components)(object, type, true, 0);
    const auto size = value<std::uint64_t>(array + abi::array_length);
    if (!array || size > 2048)
        return result;
    for (std::size_t i = 0; i < size; ++i) {
        const auto r = value<Address>(array + abi::array_data + 8 * i);
        if (native(r) && class_name(r).find("Renderer") != std::string::npos)
            result.push_back(r);
    }
    return result;
}
inline Address dictionary_find(Address dict, std::uint32_t key, const char *expected = nullptr) {

    const auto entries = value<Address>(dict + abi::dictionary_entries);
    const auto capacity = value<std::uint64_t>(entries + abi::array_length);
    if (!entries || capacity > 100000)
        return 0;
    for (std::size_t i = 0; i < capacity; ++i) {
        const auto at = entries + abi::array_data + i * abi::entry_stride;
        if (value<int>(at) < 0)
            continue;
        const auto object = value<Address>(at + abi::entry_value);
        if (expected ? class_name(object) == expected : value<std::uint32_t>(at + abi::entry_key) == key)
            return object;
    }
    return 0;
}
inline Address avatar() {
    const auto manager = entity_manager();
    if (!manager)
        return 0;
    const auto id = value<std::uint32_t>(manager + fields::manager_avatar_id);
    if (binding_types::avatar_lookup_uses_id && !id)
        return 0;
    static const bool compatible = matches(avatar_lookup);
    if (!compatible)
        return 0;
    const auto result = binding_types::avatar_lookup_uses_id
                            ? api<Address (*)(Address, std::uint32_t)>(avatar_lookup)(manager, id)
                            : api<Address (*)(Address)>(avatar_lookup)(manager);
    return class_name(result) == binding_types::avatar_lookup_result ? result : 0;
}
inline std::vector<Address> components(Address entity) {
    std::vector<Address> result;
    if (!entity)
        return result;

    for (unsigned root : fields::entity_collections) {
        const auto collection = value<Address>(entity + root);
        if (class_name(collection) != fields::collection_owner_receiver ||
            value<Address>(collection + fields::collection_owner) != entity)
            continue;
        for (unsigned offset : fields::collection_lists) {
            const auto list = value<Address>(collection + offset),
                       array = value<Address>(list + abi::list_items);
            const auto count = value<int>(list + abi::list_count);
            const auto capacity = value<std::uint64_t>(array + abi::array_length);
            if (!array || count < 0 || count > 512 || capacity > 4096 || std::uint64_t(count) > capacity)
                continue;
            for (int i = 0; i < count; ++i) {
                const auto item = value<Address>(array + abi::array_data + std::size_t(i) * 8);
                if (item && std::find(result.begin(), result.end(), item) == result.end())
                    result.push_back(item);
            }
        }
    }
    return result;
}
inline Address movement(Address entity) {
    for (auto move : components(entity))
        if (class_name(move) == fields::movement_sprint_receiver &&
            value<Address>(move + fields::component_owner) == entity)
            return move;
    return 0;
}
template <class Predicate> inline Address owned_logic_component(Address entity, Predicate accepts) {

    if (!entity)
        return 0;
    Address result = 0;
    for (unsigned root : fields::entity_collections) {
        const auto collection = value<Address>(entity + root);
        if (class_name(collection) != fields::collection_owner_receiver ||
            value<Address>(collection + fields::collection_owner) != entity)
            continue;
        const auto array = value<Address>(collection + fields::collection_logic_array);
        const auto capacity = value<std::uint64_t>(array + abi::array_length);
        if (!array || capacity > 4096)
            continue;
        for (std::size_t slot = 0; slot < capacity; ++slot) {
            const auto component = value<Address>(array + abi::array_data + sizeof(Address) * slot);
            if (!component || value<Address>(component + fields::component_owner) != entity ||
                !accepts(component))
                continue;
            if (result && result != component)
                return 0;
            result = component;
        }
    }
    return result;
}
inline Address logic_component(Address entity, const char *expected) {
    return owned_logic_component(entity,
                                 [&](Address component) { return class_name(component) == expected; });
}
inline std::vector<Address> colliders(Address entity) {
    std::vector<Address> result;
    auto array = value<Address>(entity + fields::entity_colliders);

    if (!array && matches(entity_colliders))
        array = api<Address (*)(Address)>(entity_colliders)(entity);
    const auto count = value<std::uint64_t>(array + abi::array_length);
    if (!array || count > 128)
        return result;
    for (std::size_t i = 0; i < count; ++i) {
        const auto item = value<Address>(array + abi::array_data + i * 8);
        const auto name = class_name(item);
        if (native(item) && ((name.size() >= 8 && name.substr(name.size() - 8) == "Collider") ||
                             name == "CharacterController"))
            result.push_back(item);
    }
    return result;
}
}

#include <limits>
namespace mizuki_runtime {
#ifdef MIZUKI_RUNTIME_FIXTURE
bool fixture_plan(const Binding &, HookPlan &);
#endif
struct MapEntryHook {
    Address trampoline = 0, target = 0, replacement = 0;
    bool installed = false;
    static void jump(unsigned char *out, Address destination) {
        const unsigned char opcode[6]{0xff, 0x25, 0, 0, 0, 0};
        std::memcpy(out, opcode, 6);
        std::memcpy(out + 6, &destination, 8);
    }
    static bool relocate(const HookPlan &plan, unsigned char *memory, Address original) {
        if (plan.code_size > sizeof(plan.code) || plan.relocation_count > 16)
            return false;
        std::memcpy(memory, plan.code, plan.code_size);
        const auto base = reinterpret_cast<Address>(memory);
        for (unsigned i = 0; i < plan.relocation_count; ++i) {
            const auto &r = plan.relocations[i];
            if (r.displacement_offset > plan.code_size || plan.code_size - r.displacement_offset < 4 ||
                r.next_offset > plan.code_size)
                return false;
            const auto destination = r.internal_offset >= 0 ? std::int64_t(base) + r.internal_offset
                                                            : std::int64_t(original) + r.target_delta;
            const auto distance = destination - (std::int64_t(base) + r.next_offset);
            if (distance < std::numeric_limits<std::int32_t>::min() ||
                distance > std::numeric_limits<std::int32_t>::max())
                return false;
            const auto value = static_cast<std::int32_t>(distance);
            std::memcpy(memory + r.displacement_offset, &value, 4);
        }
        return true;
    }
    static unsigned char *allocate(const HookPlan &plan, Address original) {
        const SIZE_T size = plan.code_size + 14;
        auto *memory = static_cast<unsigned char *>(
            VirtualAlloc(nullptr, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE));
        if (memory) {
            if (relocate(plan, memory, original))
                return memory;
            VirtualFree(memory, 0, MEM_RELEASE);
        }
        SYSTEM_INFO system{};
        GetSystemInfo(&system);
        const Address gran = system.dwAllocationGranularity,
                      minimum = reinterpret_cast<Address>(system.lpMinimumApplicationAddress),
                      maximum = reinterpret_cast<Address>(system.lpMaximumApplicationAddress);
        const Address low = original > 0x7fff0000 ? std::max(minimum, original - 0x7fff0000) : minimum,
                      high = original < maximum - 0x7fff0000 ? original + 0x7fff0000 : maximum;
        for (Address at = low; at < high;) {
            MEMORY_BASIC_INFORMATION region{};
            if (!VirtualQuery(reinterpret_cast<void *>(at), &region, sizeof(region)))
                break;
            const auto begin = reinterpret_cast<Address>(region.BaseAddress);
            if (region.RegionSize > UINTPTR_MAX - begin)
                break;
            const auto end = begin + region.RegionSize;
            if (end <= at)
                break;
            if (region.State == MEM_FREE && end > low && begin < high) {
                const auto first = (std::max(begin, low) + gran - 1) / gran * gran;
                const auto last = std::min(end, high);
                if (first < last && size <= last - first) {
                    const auto limit = (last - size) / gran * gran;
                    const auto desired = std::clamp(original / gran * gran, first, limit);
                    memory = static_cast<unsigned char *>(VirtualAlloc(
                        reinterpret_cast<void *>(desired), size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE));
                    if (memory) {
                        if (relocate(plan, memory, original))
                            return memory;
                        VirtualFree(memory, 0, MEM_RELEASE);
                    }
                }
            }
            at = end;
        }
        return nullptr;
    }
    bool install(const Binding &binding, Address desired) {
        if (!installed && !matches(binding))
            return false;
        const auto entry = reinterpret_cast<Address>(api<void (*)()>(binding));
        if (installed)
            return target == entry && replacement == desired;
        if (!desired)
            return false;
        HookPlan plan{};
#ifdef MIZUKI_RUNTIME_FIXTURE
        if (!fixture_plan(binding, plan))
            return false;
#else
        bool found = false;
        for (const auto &candidate : hook_plans)
            if (candidate.rva == binding.rva) {
                plan = candidate;
                found = true;
                break;
            }
        if (!found)
            return false;
#endif
        if (plan.original_size < 14 || plan.original_size > sizeof(plan.original) || !plan.code_size)
            return false;
        unsigned char actual[64]{};
        SIZE_T count = 0;
        if (!ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<void *>(entry), actual,
                               plan.original_size, &count) ||
            count != plan.original_size || std::memcmp(actual, plan.original, plan.original_size))
            return false;
        unsigned char guard[16]{};
        if (!read(entry, guard) || std::memcmp(guard, binding.bytes, 16))
            return false;
        auto *memory = allocate(plan, entry);
        if (!memory)
            return false;
        jump(memory + plan.code_size, entry + plan.original_size);
        DWORD old = 0;
        if (!VirtualProtect(memory, plan.code_size + 14, PAGE_EXECUTE_READ, &old)) {
            VirtualFree(memory, 0, MEM_RELEASE);
            return false;
        }
        FlushInstructionCache(GetCurrentProcess(), memory, plan.code_size + 14);
        if (!VirtualProtect(reinterpret_cast<void *>(entry), plan.original_size, PAGE_EXECUTE_READWRITE,
                            &old)) {
            VirtualFree(memory, 0, MEM_RELEASE);
            return false;
        }
        unsigned char patch[64];
        std::memset(patch, 0x90, sizeof(patch));
        jump(patch, desired);
        std::memcpy(reinterpret_cast<void *>(entry), patch, plan.original_size);
        FlushInstructionCache(GetCurrentProcess(), reinterpret_cast<void *>(entry), plan.original_size);
        DWORD ignored = 0;
        if (!VirtualProtect(reinterpret_cast<void *>(entry), plan.original_size, old, &ignored)) {
            std::memcpy(reinterpret_cast<void *>(entry), actual, plan.original_size);
            FlushInstructionCache(GetCurrentProcess(), reinterpret_cast<void *>(entry), plan.original_size);
            VirtualFree(memory, 0, MEM_RELEASE);
            return false;
        }
        target = entry;
        trampoline = reinterpret_cast<Address>(memory);
        replacement = desired;
        installed = true;
        return true;
    }
};
}

#include <atomic>
namespace mizuki_input {
using namespace mizuki_runtime;
inline std::atomic<bool> blocked{false};
inline std::atomic<bool> movement_blocked{false};
inline std::atomic<bool> hooks_disabled{false};
inline std::atomic<unsigned> axis_calls{0}, raw_axis_calls{0}, raw_messages{0};
inline std::atomic<float> last_axis{0}, last_raw_axis{0};
inline MapEntryHook normal, raw;
inline bool blocked_axis(Address name) {
    const auto length = value<int>(name + fields::string_length);
    if (length < 5 || length > 64 || class_name(name) != "String")
        return false;
    char16_t letters[65]{};
    SIZE_T count = 0;
    if (!ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<void *>(name + fields::string_chars),
                           letters, length * 2, &count) ||
        count != std::size_t(length * 2))
        return false;
    for (int i = 0; i < length; ++i)
        if (letters[i] >= u'A' && letters[i] <= u'Z')
            letters[i] += u'a' - u'A';
    const std::u16string_view axis_name(letters, length);
    if (movement_blocked.load(std::memory_order_relaxed) &&
        (axis_name == u"horizontal" || axis_name == u"vertical"))
        return true;
    return blocked.load(std::memory_order_relaxed) && axis_name.find(u"mouse") != std::u16string_view::npos &&
           (letters[length - 1] == u'x' || letters[length - 1] == u'y');
}
inline bool masks(Address name) {
    return (blocked.load(std::memory_order_relaxed) || movement_blocked.load(std::memory_order_relaxed)) &&
           blocked_axis(name);
}
inline float axis(Address name) {
    const auto value = reinterpret_cast<float (*)(Address)>(normal.trampoline)(name);
    ++axis_calls;
    last_axis = value;
    return masks(name) ? 0 : value;
}
inline float axis_raw(Address name) {
    const auto value = reinterpret_cast<float (*)(Address)>(raw.trampoline)(name);
    ++raw_axis_calls;
    last_raw_axis = value;
    return masks(name) ? 0 : value;
}
inline bool tick(bool block, ULONGLONG now = GetTickCount64()) {
    (void)now;

    if (hooks_disabled.load(std::memory_order_acquire))
        return true;
#ifndef MIZUKI_RUNTIME_FIXTURE
    if (!normal.install(input_axis, reinterpret_cast<Address>(&axis)) ||
        !raw.install(input_axis_raw, reinterpret_cast<Address>(&axis_raw)))
        return false;
#endif

    blocked.store(block, std::memory_order_release);
    return true;
}
}

#include <local_shop_sites.hpp>

#include <hooks.hpp>

#include <boss_locations.hpp>


#include <limits>
#include <locale>
bool mizuki_teleport_to(float, float, float);
namespace mizuki_warp_client {
using namespace mizuki_runtime;
enum class Stage { Idle, Transfer, Terrain, Settlement, Failed };
inline Stage stage = Stage::Idle;
inline std::filesystem::path directory;
inline bool prepared = false;
inline mizuki_warp::Manifest original_session;
inline std::uint64_t request_id = 0;
inline ULONGLONG deadline = 0;
inline Vec3 target;
inline FeatureState status = FeatureState::Inactive;
inline bool busy() {
    return stage == Stage::Transfer || stage == Stage::Terrain || stage == Stage::Settlement;
}
inline void prepare() {
    if (prepared || directory.empty())
        return;
    std::error_code error;
    std::filesystem::create_directories(directory, error);
    prepared = !error;
}
inline std::uint64_t next_id() {
    static std::uint64_t last = 0;
    const auto now = std::uint64_t(std::chrono::duration_cast<std::chrono::microseconds>(
                                       std::chrono::system_clock::now().time_since_epoch())
                                       .count());
    return last = std::max(now, last + 1);
}
inline bool submit(const mizuki_warp::Manifest &session, unsigned mode, Vec3 absolute) {
    mizuki_warp::Request request;
    request.session = session;
    request.id = next_id();
    request.timestamp = mizuki_warp::now();
    request.mode = mode;
    request.x = absolute.x;
    request.y = absolute.y;
    request.z = absolute.z;
    if (!mizuki_warp::write_request(directory, request))
        return false;
    request_id = request.id;
    return true;
}
inline bool start(Vec3 absolute) {
    if (busy() || directory.empty())
        return false;
    prepare();
    mizuki_warp::Manifest session;
    if (!mizuki_warp::read_manifest(directory, session) || !session.active) {
        status = FeatureState::Blocked;
        return false;
    }
    if (!finite(absolute) || !submit(session, 0, absolute)) {
        status = FeatureState::Blocked;
        return false;
    }
    original_session = session;
    target = absolute;
    stage = Stage::Transfer;
    deadline = GetTickCount64() + 60000;
    status = FeatureState::Waiting;
    return true;
}
template <class Ground> inline void tick(Ground ground) {
    if (!busy())
        return;
    if (GetTickCount64() > deadline) {
        stage = Stage::Failed;
        status = FeatureState::Blocked;
        return;
    }
    mizuki_warp::Manifest session;
    if (!mizuki_warp::read_manifest(directory, session) || session.uid != original_session.uid ||
        session.nonce != original_session.nonce)
        return;
    if (stage == Stage::Transfer) {
        if (session.ack < request_id || session.token == original_session.token || !session.active)
            return;
        stage = Stage::Terrain;
        deadline = GetTickCount64() + 30000;
        status = FeatureState::Waiting;
    }
    if (stage == Stage::Terrain) {
        if (!matches(world_shift) || !matches(world_relative))
            return;
        const auto entity = avatar(), transform = value<Address>(entity + fields::entity_transform);
        if (!native(transform))
            return;
        const auto current = position(transform), shift = api<Vec3 (*)()>(world_shift)();
        if (!finite(current) || !finite(shift) ||
            std::hypot(current.x + shift.x - target.x, current.z + shift.z - target.z) > 3)
            return;
        Vec3 relative{};
        api<Vec3 *(*)(Vec3 *, Vec3 *, Address)>(world_relative)(&relative, &target, 0);
        float height = 0;
        if (!ground(relative, shift, height))
            return;
        const Vec3 measured_ground = {target.x, height + shift.y, target.z};
        if (!finite(measured_ground))
            return;
        Vec3 landed{relative.x, height + mizuki_warp::landing_clearance, relative.z},
            absolute{target.x, landed.y + shift.y, target.z};
        if (!mizuki_teleport_to(landed.x, landed.y, landed.z) || !submit(session, 1, absolute)) {
            stage = Stage::Failed;
            status = FeatureState::Blocked;
            return;
        }
        stage = Stage::Settlement;
        deadline = GetTickCount64() + 10000;
        status = FeatureState::Waiting;
    }
    if (stage == Stage::Settlement && session.active && session.ack >= request_id) {
        stage = Stage::Idle;
        status = FeatureState::Active;
    }
}
}

#include <chrono>
#include <filesystem>
#include <fstream>

#if defined(MIZUKI_NATIVE_ENCOUNTER_UI)
namespace mizuki_boss {
using namespace mizuki_runtime;

struct GameUI {
    Visibility &changes;
    Address root{};
    const char *registration = "waiting";
    bool attached{};
    static Address object(Address control) {
        if (control && native(control) && class_name(control) == "GameObject")
            return control;
        return control && native(control) ? api<Address (*)(Address, Address)>(hud_object)(control, 0) : 0;
    }
    static bool active(Address control) {
        const auto obj = object(control);
        return obj && api<bool (*)(Address, Address)>(hud_active)(obj, 0);
    }
    static void enable(Address control, bool visible) {
        const auto obj = object(control);
        if (obj && api<bool (*)(Address, Address)>(hud_enabled)(obj, 0) != visible)
            api<void (*)(Address, bool, Address)>(hud_enable)(obj, visible, 0);
    }
    static Address instance(Address control) { return control ? native(control) : 0; }
    static bool hidden(Address control, bool alpha) {
        if (alpha)
            return api<float (*)(Address, Address)>(hud_alpha)(control, 0) == 0.f;
        const auto obj = object(control);
        return obj && !api<bool (*)(Address, Address)>(hud_enabled)(obj, 0);
    }
    static bool still_exposed(Address control, bool alpha) {
        if (alpha)
            return class_name(control) == "CanvasGroup" &&
                   api<float (*)(Address, Address)>(hud_alpha)(control, 0) == 1.f;
        const auto name = class_name(control);
        return (name == "Transform" || name == "RectTransform" || name == "GameObject") &&
               !hidden(control, false);
    }
    static void visible(Address control, bool alpha, bool show) {
        if (alpha)
            api<void (*)(Address, float, Address)>(hud_fade)(control, show ? 1.f : 0.f, 0);
        else
            enable(control, show);
    }

    bool reveal(Address control) {
        if (!root || !instance(control))
            return false;
        struct Layer {
            Address node, group;
            bool dedicated;
        };
        std::vector<Layer> path;
        static const bool valid = matches(component_transform) && matches(hud_parent) &&
                                  matches(hud_child_count) && matches(hud_component) && matches(hud_alpha) &&
                                  matches(hud_fade);
        if (!valid)
            return false;
        auto node = api<Address (*)(Address, Address)>(component_transform)(control, 0);
        const auto groupType = text("CanvasGroup");
        if (!groupType)
            return false;
        bool dedicated = true;
        while (node && path.size() < 64) {
            const auto obj = object(node);
            if (!obj)
                return false;
            if (obj == root) {
                for (auto i = path.rbegin(); i != path.rend(); ++i) {
                    if (!i->dedicated)
                        continue;
                    changes.expose(*this, i->node, false);
                    if (i->group)
                        changes.expose(*this, i->group, true);
                }
                return active(control);
            }
            if (!path.empty() && api<int (*)(Address, Address)>(hud_child_count)(node, 0) > 1)
                dedicated = false;
            const auto group = api<Address (*)(Address, Address, Address)>(hud_component)(obj, groupType, 0);
            const auto canvas = group && class_name(group) == "CanvasGroup" && native(group) ? group : 0;
            if (!dedicated && (hidden(node, false) || (canvas && hidden(canvas, true))))
                return false;
            path.push_back({node, canvas, dedicated});
            node = api<Address (*)(Address, Address)>(hud_parent)(node, 0);
        }
        return false;
    }
    static bool ready() {
        for (auto b : {&managed_string_ansi, &managed_type, &child_components, &hud_find, &hud_object,
                       &hud_active, &hud_enabled, &hud_enable})
            if (!matches(*b))
                return false;
        return true;
    }
    static bool bars_ready() {
        static const bool ok = [] {
            for (auto b : {&hud_show, &hud_panel, &hud_health_visible, &hud_health, &hud_fill_visible,
                           &hud_fill_initial, &hud_fill_update, &hud_fill_read, &hud_title_visible,
                           &hud_string, &hud_title})
                if (!matches(*b))
                    return false;
            return true;
        }();
        return ok;
    }
    static Address text(const char *s) { return api<Address (*)(const char *)>(managed_string_ansi)(s); }
    static Address type(const std::string &s) {
        const auto name = text((s + ", Assembly-CSharp").c_str());
        return name ? api<Address (*)(Address, bool, Address)>(managed_type)(name, false, 0) : 0;
    }
    template <class Predicate> Address component(const char *name, Predicate accept) const {
        if (!root)
            return 0;
        const auto kind = type(std::string("MoleMole.") + name);
        if (!kind)
            return 0;
        const auto list =
            api<Address (*)(Address, Address, bool, Address)>(child_components)(root, kind, true, 0);
        if (!list)
            return 0;
        const auto length = value<std::uint64_t>(list + abi::array_length);
        if (length > 2048)
            return 0;
        for (std::size_t i = 0; i < length; ++i) {
            const auto item = value<Address>(list + abi::array_data + sizeof(Address) * i);
            if (item && native(item) && accept(item))
                return item;
        }
        return 0;
    }
    Address page() {
        const auto path = text("Canvas/Pages/InLevelMainPage");
        root = path ? api<Address (*)(Address, Address)>(hud_find)(path, 0) : 0;
        if (!root || class_name(root) != "GameObject" || !native(root))
            return 0;
        return component("MonoInLevelMainPage",
                         [](Address p) { return class_name(p) == "MonoInLevelMainPage"; });
    }
    Address panel(Address page) {
        attached = false;
        if (!bars_ready()) {
            registration = "unavailable";
            return 0;
        }
        const auto p = api<Address (*)(Address, Address)>(hud_panel)(page, 0);
        if (p && native(p) && class_name(p) == "MonoCombatBars") {
            registration = "registered";
            return p;
        }

        Address found = 0;
        bool ambiguous = false;
        component("MonoCombatBars", [&](Address item) {
            if (class_name(item) == "MonoCombatBars" && health(item)) {
                if (found && item != found)
                    ambiguous = true;
                found = item;
            }
            return false;
        });
        if (!found || ambiguous)
            return 0;
        registration = "attached";
        attached = true;
        return found;
    }
    static bool live_entity(unsigned owner, unsigned monster, Address expected) {
        if (!expected || value<int>(expected + fields::entity_kind) != fields::monster_kind ||
            value<unsigned>(expected + fields::entity_resource_id) != monster)
            return false;
        const auto manager = entity_manager();
        if (!manager)
            return false;
        for (auto offset : abi::entity_dictionaries) {
            const auto dict = value<Address>(manager + offset);
            if (!dict)
                continue;
            for (unsigned entries : {abi::entity_dictionary_entries, abi::dictionary_entries}) {
                const auto items = value<Address>(dict + entries);
                if (!items)
                    continue;
                const auto size = value<std::uint64_t>(items + abi::array_length);
                if (!size || size > 100000)
                    continue;
                for (std::size_t i = 0; i < size; ++i) {
                    const auto at = items + abi::array_data + i * abi::entry_stride;
                    if (value<int>(at + abi::entry_hash) < 0 || value<unsigned>(at + abi::entry_key) != owner)
                        continue;
                    if (value<Address>(at + abi::entry_value) == expected)
                        return true;
                }
            }
        }
        return false;
    }
    static bool legend_owner(const Encounter &row) {
#if defined(MIZUKI_GENERATED_BOSS_GRAPH)
        const auto model = candidate.load(std::memory_order_acquire);
        if (!model || class_name(model) != hud_model_class)
            return false;
        const auto combat = value<Address>(model + graph_record.offsets.combat);
        return combat &&
               live_entity(row.owner, row.monster, value<Address>(combat + graph_record.offsets.entity));
#else
        return false;
#endif
    }
    void legend_title(Address panel) {
        const auto mark = value<Address>(panel + native_fields::hud_legend_mark);
        if (mark && native(mark) && class_name(mark) == "GameObject" && active(panel))
            changes.expose(*this, mark, false);
    }
    void bind(Address page, const Encounter &row) {
#if defined(MIZUKI_GENERATED_BOSS_GRAPH)
        if (!bars_ready() || !matches(hud_bind) || !matches(hud_refresh) || !matches(hud_create) ||
            !matches(hud_populate)) {
            registration = "unavailable";
            return;
        }
        registration = "model";
        const auto model = candidate.load(std::memory_order_acquire);
        if (!model || class_name(model) != hud_model_class)
            return;
        registration = "owner";
        const auto combat = value<Address>(model + graph_record.offsets.combat);
        if (!combat ||
            !live_entity(row.owner, row.monster, value<Address>(combat + graph_record.offsets.entity)))
            return;
        registration = "type";
        const auto kind = type(hud_view_class);
        if (!kind)
            return;
        registration = "view";
        const auto view = api<Address (*)(Address, Address)>(hud_create)(kind, 0);
        if (!view || class_name(view) != hud_view_class)
            return;
        api<void (*)(Address, unsigned, Address, Address)>(hud_populate)(view, row.owner, model, 0);
        registration = "create";
        api<void (*)(Address, Address, Address)>(hud_bind)(page, view, 0);
        api<void (*)(Address, Address, Address)>(hud_refresh)(page, view, 0);
#endif
    }
    bool dormant(Address panel) const {
        const auto obj = object(panel);
        return obj && !api<bool (*)(Address, Address)>(hud_enabled)(obj, 0);
    }
    void hide(Address page, Address panel) {
        if (attached)
            enable(panel, false);
        else
            api<void (*)(Address, bool, Address)>(hud_show)(page, false, 0);
    }
    void show(Address page, Address panel) {
        if (!attached)
            api<void (*)(Address, bool, Address)>(hud_show)(page, true, 0);
        reveal(panel);
        api<void (*)(Address, bool, Address)>(hud_health_visible)(panel, true, 0);
        api<void (*)(Address, bool, Address)>(hud_title_visible)(panel, true, 0);
    }
    void name(Address panel, const std::string &title) {
        const auto label = value<Address>(panel + native_fields::hud_name);
        if (!label || !native(label) || (class_name(label) != "Text" && class_name(label) != "SimpleText"))
            return;
        wchar_t wide[256]{};
        if (!MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, title.c_str(), -1, wide, 256))
            return;
        const auto name = api<Address (*)(const wchar_t *, Address)>(hud_string)(wide, 0);
        if (name)
            api<void (*)(Address, Address, Address)>(hud_title)(label, name, 0);
    }
    Address health(Address panel) {
        const auto bar = api<Address (*)(Address, Address)>(hud_health)(panel, 0);
        return bar && native(bar) && class_name(bar) == "MonoTransitionalReduceBar" ? bar : 0;
    }
    void initialize(Address bar, float hp) {
        api<void (*)(Address, float, Address)>(hud_fill_initial)(bar, hp, 0);
    }
    void update(Address bar, float hp) {
        reveal(bar);
        api<void (*)(Address, bool, Address)>(hud_fill_visible)(bar, true, 0);
        api<void (*)(Address, float, Address)>(hud_fill_update)(bar, hp, 0);
    }
    Address activity(unsigned id) {
        if (!matches(hud_skill) || !matches(hud_progress_visible) || !matches(hud_progress))
            return 0;
        Address standby = 0;
        const auto visible = component("MonoBaseSkillBtn", [&](Address button) {
            if (api<unsigned (*)(Address, Address)>(hud_skill)(button, 0) != id)
                return false;
            standby = button;
            return active(button);
        });
        return visible ? visible : standby;
    }
    static Address mask(Address button) {
        if (!button || !native(button))
            return 0;
        const auto fill = value<Address>(button + native_fields::hud_mask);
        return fill && class_name(fill) == "SmoothMask" && native(fill) ? fill : 0;
    }
    static float mask_value(Address button) {
        const auto fill = mask(button);
        return fill && matches(hud_mask_read) ? api<float (*)(Address, Address)>(hud_mask_read)(fill, 0)
                                              : -1.f;
    }
    void progress(Address button, float ratio) {
        reveal(button);
        api<void (*)(Address, bool, Address)>(hud_progress_visible)(button, true, 0);
        api<void (*)(Address, float, Address)>(hud_progress)(button, ratio, 0);
        const auto fill = mask(button);
        if (fill && matches(hud_mask_read) && matches(hud_mask_update)) {
            reveal(fill);
            if (std::fabs(mask_value(button) - ratio) > 0.0001f)
                api<void (*)(Address, float, Address)>(hud_mask_update)(fill, ratio, 0);
        }
    }
};

inline void encounter_tick(const std::wstring &root, std::uint64_t now, bool paused) {
    if (root.empty())
        return;
    static NativePanel state;
    static Visibility changes;
    static std::uint64_t due{};
    if (now < due)
        return;
    due = now + 150;
    if (paused)
        return;
    std::ifstream file(std::filesystem::path(root) / L"menu/private/encounter-hud.rows");
    const auto utc = std::chrono::duration_cast<std::chrono::milliseconds>(
                         std::chrono::system_clock::now().time_since_epoch())
                         .count();
    auto row = file ? Encounter::read(file, utc) : std::nullopt;
    if (!row && !state.owner && changes.changed.empty())
        return;
    static const bool ready = GameUI::ready();
    if (!ready) {
        return;
    }
    GameUI controls{changes};
    state.update(controls, row ? &*row : nullptr);
    changes.finish(controls);
}
}
#endif

#include "client-patch/client.hpp"
#endif
