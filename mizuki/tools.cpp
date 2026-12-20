#ifndef MIZUKI_GENERATOR
#define MIZUKI_TOOL
#include "mizuki.hpp"
#include <iostream>
#include <string>
#include <cstring>
#ifdef _WIN32
#include <windows.h>
#include <tlhelp32.h>
#include <cwchar>
struct Window {
    DWORD pid = 0;
    HWND hwnd = nullptr;
    long long area = 0;
};
static BOOL CALLBACK find_window(HWND hwnd, LPARAM arg) {
    auto &found = *reinterpret_cast<Window *>(arg);
    DWORD pid = 0;
    GetWindowThreadProcessId(hwnd, &pid);
    if (pid != found.pid || !IsWindowVisible(hwnd) || GetWindow(hwnd, GW_OWNER))
        return TRUE;
    wchar_t name[128]{};
    GetClassNameW(hwnd, name, 128);
    if (std::wcscmp(name, L"UnityWndClass"))
        return TRUE;
    RECT rect{};
    if (!GetClientRect(hwnd, &rect))
        return TRUE;
    const auto area = static_cast<long long>(rect.right) * rect.bottom;
    if (area > found.area) {
        found.hwnd = hwnd;
        found.area = area;
    }
    return TRUE;
}
static int screen(unsigned preset, bool plan) try {
    auto mutex = CreateMutexW(nullptr, TRUE, L"Local\\mizuki-screen-preset");
    if (!mutex || GetLastError() == ERROR_ALREADY_EXISTS)
        throw std::runtime_error("");
    auto snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
    PROCESSENTRY32W entry{};
    entry.dwSize = sizeof entry;
    Window window;
    if (Process32FirstW(snap, &entry))
        do {
            if (!_wcsicmp(entry.szExeFile, L"YuanShen.exe") ||
                !_wcsicmp(entry.szExeFile, L"GenshinImpact.exe")) {
                if (window.pid)
                    throw std::runtime_error("");
                window.pid = entry.th32ProcessID;
            }
        } while (Process32NextW(snap, &entry));
    CloseHandle(snap);
    EnumWindows(find_window, reinterpret_cast<LPARAM>(&window));
    if (!window.hwnd)
        throw std::runtime_error("");
    MONITORINFO info{};
    info.cbSize = sizeof info;
    if (!GetMonitorInfoW(MonitorFromWindow(window.hwnd, MONITOR_DEFAULTTONEAREST), &info))
        throw std::runtime_error("");
    const auto original = GetWindowLongPtrW(window.hwnd, GWL_STYLE);

    const auto style = (original & ~(WS_OVERLAPPEDWINDOW | WS_MAXIMIZE | WS_MINIMIZE)) | WS_POPUP;
    const auto original_ex = GetWindowLongPtrW(window.hwnd, GWL_EXSTYLE);
    RECT inner{};
    if (!GetClientRect(window.hwnd, &inner))
        return 1;
    const auto ex =
        original_ex & ~(WS_EX_DLGMODALFRAME | WS_EX_WINDOWEDGE | WS_EX_CLIENTEDGE | WS_EX_STATICEDGE);
    RECT frame{0, 0, 100, 100};
    if (!AdjustWindowRectEx(&frame, static_cast<DWORD>(style), GetMenu(window.hwnd) != nullptr,
                            static_cast<DWORD>(ex)))
        throw std::runtime_error("");
    const mizuki_screen::Size chrome{frame.right - frame.left - 100, frame.bottom - frame.top - 100};
    const mizuki_screen::Size monitor{info.rcMonitor.right - info.rcMonitor.left,
                                      info.rcMonitor.bottom - info.rcMonitor.top};
    const mizuki_screen::Size work{info.rcWork.right - info.rcWork.left,
                                   info.rcWork.bottom - info.rcWork.top};
    const auto client = mizuki_screen::fit(preset, monitor, work, chrome);
    const int width = client.width + chrome.width, height = client.height + chrome.height;
    const int x = info.rcWork.left + (work.width - width) / 2,
              y = info.rcWork.top + (work.height - height) / 2;
    std::cout << "preset=" << preset << " client=" << client.width << 'x' << client.height
              << " outer=" << width << 'x' << height << " position=" << x << ',' << y
              << " work=" << work.width << 'x' << work.height << " borderless=1 plan=" << plan << std::endl;
    if (!plan) {
        const auto control = RegisterWindowMessageW(L"mizuki.ScreenResolution.v1");
        DWORD_PTR reply = 0;
        const auto target = MAKELONG(client.width, client.height);
        if (!control)
            throw std::runtime_error("");

        const bool current =
            inner.right == client.width && inner.bottom == client.height &&
            SendMessageTimeoutW(window.hwnd, control, 0, 2, SMTO_ABORTIFHUNG | SMTO_BLOCK, 500, &reply) &&
            reply == static_cast<DWORD>(target);
        if (!current) {
            reply = 0;
            if (!SendMessageTimeoutW(window.hwnd, control, target, 1, SMTO_ABORTIFHUNG | SMTO_BLOCK, 2000,
                                     &reply) ||
                reply != 1)
                throw std::runtime_error("");
            const auto until = GetTickCount64() + 11000;
            bool confirmed = false;
            do {
                reply = 0;

                if (SendMessageTimeoutW(window.hwnd, control, 0, 2, SMTO_ABORTIFHUNG | SMTO_BLOCK, 500,
                                        &reply) &&
                    reply == static_cast<DWORD>(target)) {
                    confirmed = true;
                    break;
                }
                Sleep(50);
            } while (GetTickCount64() < until);
            if (!confirmed)
                throw std::runtime_error("");
        }
        mizuki_screen::apply_borderless(window.hwnd, window.pid, x, y, client);
        reply = 0;
        SendMessageTimeoutW(window.hwnd, control, target, 3, SMTO_ABORTIFHUNG | SMTO_BLOCK, 2000, &reply);
    }
    ReleaseMutex(mutex);
    CloseHandle(mutex);
    return 0;
} catch (const std::exception &) {
    return 1;
}
#endif

#include <locale>

#ifdef _WIN32
int wmain(int argc, wchar_t **argv) {
    if (argc == 2 || (argc == 3 && std::wstring_view(argv[1]) == L"--plan")) {
        const std::wstring_view value(argv[argc - 1]);
        if (value.size() != 1 || value[0] < L'1' || value[0] > L'5')
            return 2;
        return screen(unsigned(value[0] - L'0'), argc == 3);
    }
#else
int main(int argc, char **argv) {
#endif
    try {
        if (argc != 10)
            return 2;
        const std::filesystem::path dir = argv[2];
        mizuki_warp::Manifest m;
        const auto action = std::filesystem::path(argv[1]).u8string();
        m.uid = std::stoul(argv[3]);
        m.scene = std::stoul(argv[4]);
        m.nonce = std::filesystem::path(argv[5]).u8string();
        m.token = std::stoul(argv[6]);
        m.active = std::stoul(argv[7]) != 0;
        m.ack = std::stoull(argv[8]);
        const auto previous = std::stoull(argv[9]);
        std::error_code error;
        if (action == "publish") {
            std::filesystem::create_directories(dir, error);
            if (error)
                return 3;
            std::ofstream out(dir / "active.tmp");
            out << "MIZUKI_MAP_V1 " << m.uid << ' ' << m.scene << ' ' << m.nonce << ' ' << m.token << ' '
                << unsigned(m.active) << ' ' << m.ack << '\n';
            out.close();
            if (!out)
                return 4;
            std::filesystem::rename(dir / "active.tmp", dir / "active.conf", error);
            if (error)
                return 5;
            return 0;
        }
        if (action != "take")
            return 2;
        const bool review = !std::filesystem::exists(dir / "request.conf");
        const auto path = dir / (review ? mizuki_warp::review_request_file : "request.conf");
        if (!std::filesystem::exists(path))
            return 0;
        if (std::filesystem::file_size(path) > 512) {
            std::filesystem::remove(path);
            return 6;
        }
        std::filesystem::rename(path, dir / "processing.conf", error);
        if (error)
            return 0;
        std::ifstream in(dir / "processing.conf");
        in.imbue(std::locale::classic());
        mizuki_warp::Request r;
        std::string magic, extra;
        unsigned destination = 0;
        const bool parsed = bool(in >> magic >> r.session.uid >> r.session.scene >> r.session.nonce >>
                                 r.session.token >> r.id >> r.timestamp >> r.mode >> r.x >> r.y >> r.z) &&
                            (!review || (bool(in >> destination) && destination > 0 && r.mode == 0));
        const bool clean = !(in >> extra);
        in.close();
        std::filesystem::remove(dir / "processing.conf", error);
        if (!parsed || !clean || magic != (review ? "MIZUKI_REVIEW_V1" : "MIZUKI_MAP_V1") ||
            !mizuki_warp::valid(r, m, previous))
            return 7;
        std::cout.imbue(std::locale::classic());
        std::cout << std::setprecision(9) << r.id << ' ' << r.mode << ' ' << r.x << ' ' << r.y << ' ' << r.z;
        if (review)
            std::cout << ' ' << destination;
        std::cout << '\n';
        return 0;
    } catch (...) {
        return 8;
    }
}

#else
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <filesystem>
#include <fstream>
#include <iterator>
#include <limits>
#include <memory>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

namespace mizuki_analysis {
struct PeImage {
    std::vector<std::uint8_t> raw, mapped;
    std::uint64_t base = 0;

    std::uint64_t le(std::size_t offset, unsigned width) const {
        if (width > 8 || offset > raw.size() || width > raw.size() - offset)
            throw std::runtime_error("");
        std::uint64_t result = 0;
        for (unsigned i = 0; i < width; ++i)
            result |= std::uint64_t(raw[offset + i]) << (8 * i);
        return result;
    }

    static std::vector<std::uint8_t> read_file(const std::filesystem::path &filename) {
        std::ifstream file(filename, std::ios::binary);
        const auto length = std::filesystem::file_size(filename);
        if (!file || length > std::vector<std::uint8_t>().max_size())
            throw std::runtime_error("");
        std::vector<std::uint8_t> raw(static_cast<std::size_t>(length));
        if (!file.read(reinterpret_cast<char *>(raw.data()), raw.size()) || file.peek() != EOF)
            throw std::runtime_error("");
        return raw;
    }

    explicit PeImage(const std::filesystem::path &filename) : PeImage(read_file(filename)) {}

    explicit PeImage(std::vector<std::uint8_t> bytes) : raw(std::move(bytes)) {
        if (le(0, 2) != 0x5a4d)
            throw std::runtime_error("");
        const auto pe = static_cast<std::size_t>(le(0x3c, 4));
        if (le(pe, 4) != 0x4550 || le(pe + 4, 2) != 0x8664)
            throw std::runtime_error("");
        const auto sections = le(pe + 6, 2), optional_size = le(pe + 20, 2);
        if (optional_size < 112 || le(pe + 24, 2) != 0x20b)
            throw std::runtime_error("");
        const auto image_size = le(pe + 24 + 56, 4), headers = le(pe + 24 + 60, 4);
        if (!image_size || image_size > mapped.max_size() || headers > image_size || headers > raw.size())
            throw std::runtime_error("");
        base = le(pe + 24 + 24, 8);
        if (base > UINT64_MAX - image_size)
            throw std::runtime_error("");
        mapped.resize(static_cast<std::size_t>(image_size));
        std::copy_n(raw.begin(), static_cast<std::size_t>(headers), mapped.begin());
        for (std::uint64_t i = 0; i < sections; ++i) {
            const auto entry = pe + 24 + optional_size + i * 40;
            const auto rva = le(entry + 12, 4), size = le(entry + 16, 4), offset = le(entry + 20, 4);
            if (rva > mapped.size() || size > mapped.size() - rva || offset > raw.size() ||
                size > raw.size() - offset)
                throw std::runtime_error("");
            std::copy_n(raw.begin() + offset, static_cast<std::size_t>(size), mapped.begin() + rva);
        }
    }
};
}
#include <nlohmann/json.hpp>
#include <regex>
#ifdef _WIN32
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <bcrypt.h>
#undef interface
#undef small
#else
#include <openssl/sha.h>
#endif
#include <cstring>
#include <optional>
#include <sstream>
#include <iomanip>
#include <map>
#include <iostream>
#if defined(MIZUKI_BOSS)
namespace mizuki_boss {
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

inline bool in_section(const Section *sections, unsigned count, std::uintptr_t rva, bool exec) {
    for (unsigned i = 0; i < count; ++i)
        if (sections[i].executable == exec && rva >= sections[i].start &&
            rva < sections[i].start + sections[i].size)
            return true;
    return false;
}
constexpr unsigned char P_GATE_RCX[]{0x48, 0x8b, 0x8f, 0, 0, 0, 0,    0x80, 0x7a, 0x60,
                                     1,    0x0f, 0x85, 0, 0, 0, 0,    0x48, 0x85, 0xc9,
                                     0x0f, 0x84, 0,    0, 0, 0, 0x8a, 0x52, 0x63, 0xe8};
constexpr unsigned char W_GATE_RCX[]{0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1,
                                     1, 1, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0};
}
#endif
#if defined(MIZUKI_BOSS) || defined(MIZUKI_BOSS_TEST)
#include <map>
#include <set>

struct BossMetadata {
    struct Method {
        std::string owner, signature;
    };
    struct Field {
        std::string type, name;
        unsigned offset;
    };
    std::map<std::uintptr_t, Method> methods;
    std::map<std::string, std::vector<Field>> fields;
    explicit BossMetadata(const std::filesystem::path &path) {
        std::ifstream in(path);
        if (!in)
            throw std::runtime_error("");
        std::string line, owner;
        std::uintptr_t pending = 0;
        while (std::getline(in, line)) {
            if (!line.empty() && line[0] != '\t' && line.find(" // MetadataToken:") != std::string::npos) {
                owner = line.substr(0, line.find(" // MetadataToken:"));
                pending = 0;
            }
            if (line.rfind("\t// RVA: 0x", 0) == 0)
                pending = std::stoull(line.substr(11), nullptr, 16);
            else if (pending) {
                if (line.find(" { }") != std::string::npos)
                    methods[pending] = {owner, line.substr(0, line.find(" { }"))};
                pending = 0;
            }
            const auto end = line.find("; // Offset: 0x");
            if (end != std::string::npos) {
                auto decl = line.substr(0, end);
                auto split = decl.find_last_of(' ');
                auto name = decl.substr(split + 1);
                decl.resize(split);
                auto type = decl.substr(decl.find_last_of(' ') + 1);
                fields[owner].push_back(
                    {type, name, (unsigned)std::stoul(line.substr(line.find("0x", end) + 2), nullptr, 16)});
            }
        }
    }
    const Method *method(std::uintptr_t at) const {
        auto it = methods.upper_bound(at);
        return it == methods.begin() ? nullptr : &std::prev(it)->second;
    }
    bool same_method(std::uintptr_t a, std::uintptr_t b) const { return method(a) && method(a) == method(b); }
    bool field(const std::string &owner, unsigned offset, const std::string &type) const {
        auto it = fields.find(owner);
        if (it == fields.end())
            return false;
        for (auto &f : it->second)
            if (f.offset == offset && f.type == type)
                return true;
        return false;
    }
};
struct BossDiscovery {
    mizuki_boss::Offsets offsets{};
    std::uintptr_t classification{}, gate{}, init{}, update{}, slot{}, helper{};
    std::uintptr_t placement_accessor{}, property_reader{};
    unsigned property_selector{};
};
inline BossDiscovery discover_inline_boss(const mizuki_analysis::PeImage &im,
                                          const std::vector<mizuki_boss::Section> &sections,
                                          const BossMetadata &metadata, unsigned resource_offset) {
    const auto &m = im.mapped;
    auto u32 = [&](std::uintptr_t at) {
        std::uint32_t v{};
        std::memcpy(&v, m.data() + at, 4);
        return v;
    };
    auto target = [&](std::uintptr_t at) { return at + 5 + (std::int32_t)u32(at + 1); };
    auto bytes = [&](std::uintptr_t at, std::initializer_list<unsigned char> p) {
        return at < m.size() && p.size() <= m.size() - at && std::equal(p.begin(), p.end(), m.begin() + at);
    };
    auto executable = [&](std::uintptr_t at) {
        return mizuki_boss::in_section(sections.data(), sections.size(), at, true);
    };
    auto null_branch_to = [&](std::uintptr_t test, std::uintptr_t destination) {
        if (!bytes(test, {0x48, 0x85, 0xc0}))
            return false;
        const auto branch = test + 3;
        if (bytes(branch, {0x74}))
            return branch + 2 + static_cast<std::int8_t>(m[branch + 1]) == destination;
        if (bytes(branch, {0x0f, 0x84}))
            return branch + 6 + static_cast<std::int32_t>(u32(branch + 2)) == destination;
        if (bytes(branch, {0x75}))
            return branch + 2 == destination;
        return bytes(branch, {0x0f, 0x85}) && branch + 6 == destination;
    };
    auto register_move = [&](std::uintptr_t at) {
        return (m[at] & 0xf8) == 0x48 && (m[at + 1] == 0x89 || m[at + 1] == 0x8b) &&
               (m[at + 2] & 0xc0) == 0xc0;
    };
    auto branch_destination = [&](std::uintptr_t at,
                                  unsigned condition) -> std::pair<std::uintptr_t, unsigned> {
        if (bytes(at, {static_cast<unsigned char>(0x70 + condition)}))
            return {at + 2 + static_cast<std::int8_t>(m[at + 1]), 2};
        if (bytes(at, {0x0f, static_cast<unsigned char>(0x80 + condition)}))
            return {at + 6 + static_cast<std::int32_t>(u32(at + 2)), 6};
        return {};
    };
    unsigned resources = 0;
    for (const auto &[owner, fields] : metadata.fields)
        if (owner.find("MoleMole.IPausableEntity") != std::string::npos)
            for (const auto &field : fields)
                if (field.offset == resource_offset && field.type == "System.UInt32")
                    ++resources;
    if (resources != 1)
        throw std::runtime_error("");
    std::vector<BossDiscovery> candidates;
    for (auto &section : sections)
        if (section.executable)
            for (auto at = section.start; at + 16 < section.start + section.size; ++at) {

                if (!bytes(at, {0xba}) || !bytes(at + 5, {0xe8}) || !bytes(at + 10, {0x88, 0x86}))
                    continue;
                const auto *model = metadata.method(at);
                if (!model)
                    continue;
                bool billboard = false;
                auto mf = metadata.fields.find(model->owner);
                if (mf == metadata.fields.end())
                    continue;
                for (auto &f : mf->second)
                    billboard |= f.type == "MoleMole.MonoCombatBillboard";
                if (!billboard)
                    continue;
                BossDiscovery d;
                d.offsets.classification = u32(at + 12);
                d.offsets.monster_id = resource_offset;
                if (!metadata.field(model->owner, d.offsets.classification, "System.Boolean"))
                    continue;

                unsigned presentation_flag = 0;
                for (auto x = std::max(section.start, at > 1024 ? at - 1024 : section.start); x + 26 < at;
                     ++x) {
                    if (!bytes(x, {0x80, 0xbe}) || u32(x + 2) != d.offsets.classification || m[x + 6] != 0 ||
                        !metadata.same_method(x, at))
                        continue;
                    const auto [registered, branch_size] = branch_destination(x + 7, 5);
                    if (!branch_size || !metadata.same_method(x, registered))
                        continue;
                    const auto second = x + 7 + branch_size;
                    if (!bytes(second, {0x80, 0xbe}) || m[second + 6] != 1 ||
                        branch_destination(second + 7, 4).first != registered)
                        continue;
                    const auto flag = u32(second + 2);
                    if (flag == d.offsets.classification ||
                        !metadata.field(model->owner, flag, "System.Boolean"))
                        continue;
                    if (d.classification)
                        throw std::runtime_error("");
                    d.classification = x;
                    presentation_flag = flag;
                }
                if (!d.classification)
                    continue;
                d.property_reader = target(at + 5);
                if (!executable(d.property_reader))
                    continue;

                for (auto x = d.classification; x + 40 < at; ++x)
                    if (bytes(x, {0x48, 0x8b, 0x46}) && bytes(x + 4, {0x48, 0x85, 0xc0, 0x0f, 0x84}) &&
                        bytes(x + 13, {0x48, 0x8b, 0x40}) &&
                        bytes(x + 26, {0x48, 0x8b, 0x08, 0x48, 0x3b, 0x0d})) {
                        d.offsets.combat = m[x + 3];
                        d.offsets.entity = m[x + 16];
                        d.slot = x + 36 + (std::int32_t)u32(x + 32);
                        for (auto p = x + 36; p + 7 < at; ++p)
                            if (bytes(p, {0x48, 0x8b, 0x88}) && bytes(p + 7, {0x48, 0x85, 0xc9, 0x75}))
                                d.offsets.placement = u32(p + 3);
                    }
                if (!d.offsets.placement) {

                    for (auto x = d.classification; x + 58 < at; ++x) {
                        if (!bytes(x, {0x48, 0x8b, 0x46}) || !bytes(x + 4, {0x48, 0x85, 0xc0, 0x0f, 0x84}) ||
                            !bytes(x + 13, {0x48, 0x8b, 0x48}) ||
                            !bytes(x + 17, {0x48, 0x85, 0xc9, 0x0f, 0x84}) ||
                            !bytes(x + 26, {0x48, 0x8b, 0x01, 0x48, 0x3b, 0x05}) ||
                            !bytes(x + 36, {0x0f, 0x85}) || !bytes(x + 42, {0xe8}) ||
                            !bytes(x + 47, {0x48, 0x85, 0xc0, 0x74}))
                            continue;
                        if (!null_branch_to(x + 47, d.classification))
                            continue;
                        const auto accessor = target(x + 42);
                        const auto signature = metadata.methods.find(accessor);
                        if (!executable(accessor) || signature == metadata.methods.end())
                            continue;
                        const auto &declaration = signature->second.signature;
                        const auto args = declaration.find("()");
                        if (args == std::string::npos)
                            continue;
                        const auto name = declaration.rfind(' ', args);
                        if (name == std::string::npos || !name)
                            continue;
                        const auto type = declaration.rfind(' ', name - 1);
                        if (type == std::string::npos)
                            continue;
                        const auto return_type = declaration.substr(type + 1, name - type - 1);
                        for (auto p = accessor; p + 11 < accessor + 128 && p + 11 < m.size() &&
                                                metadata.same_method(accessor, p);
                             ++p) {

                            if (!(bytes(p, {0x48, 0x8b, 0x81}) || bytes(p, {0x48, 0x8b, 0x82})) ||
                                !bytes(p + 7, {0x48, 0x85, 0xc0}) ||
                                !(bytes(p + 10, {0x75}) || bytes(p + 10, {0x0f, 0x85})) ||
                                !metadata.field(signature->second.owner, u32(p + 3), return_type))
                                continue;
                            if (d.placement_accessor)
                                throw std::runtime_error("");
                            d.placement_accessor = accessor;
                            d.offsets.combat = m[x + 3];
                            d.offsets.entity = m[x + 16];
                            d.slot = x + 36 + static_cast<std::int32_t>(u32(x + 32));
                            d.offsets.placement = u32(p + 3);
                        }
                    }
                }

                for (auto x = at + 16; x + 40 < at + 512 && x + 40 < m.size() && metadata.same_method(at, x);
                     ++x) {

                    const unsigned width = bytes(x, {0xba})                                     ? 5
                                           : (bytes(x, {0x31, 0xd2}) || bytes(x, {0x33, 0xd2})) ? 2
                                                                                                : 0;
                    const auto reader = x + width;
                    if (!width || !bytes(reader, {0xe8}) || !bytes(reader + 5, {0x88, 0x86}) ||
                        target(reader) != d.property_reader || u32(reader + 7) != presentation_flag)
                        continue;
                    auto call = reader + 11;
                    while (call + 3 < x + 40 && register_move(call))
                        call += 3;
                    if (!bytes(call, {0xe8}) || !bytes(call + 5, {0x89, 0x86}) ||
                        !metadata.field(model->owner, u32(call + 7), "System.UInt32"))
                        continue;
                    if (d.offsets.bar_kind)
                        throw std::runtime_error("");
                    d.offsets.bar_kind = u32(call + 7);
                }
                if (!d.offsets.placement || !d.offsets.combat || !d.offsets.bar_kind ||
                    !metadata.field(model->owner, d.offsets.bar_kind, "System.UInt32"))
                    continue;
                d.property_selector = u32(at + 1);
                candidates.push_back(d);
            }
    if (candidates.size() != 1)
        throw std::runtime_error("");
    auto d = candidates.front();
    std::set<std::uintptr_t> helpers, initializers, updates, gates;
    auto gate_pattern = mizuki_boss::BytePattern{
        mizuki_boss::P_GATE_RCX, mizuki_boss::W_GATE_RCX, sizeof mizuki_boss::P_GATE_RCX, 11, 0, 0};
    auto gate_wild = std::vector<unsigned char>(gate_pattern.wild, gate_pattern.wild + gate_pattern.length);
    gate_wild[8] = gate_wild[9] = gate_wild[28] = 1;
    gate_pattern.wild = gate_wild.data();
    for (auto &section : sections)
        if (section.executable)
            for (auto at = section.start; at + 100 < section.start + section.size; ++at) {

                if (bytes(at, {0x48, 0x8b, 0x46}) && m[at + 3] == d.offsets.combat &&
                    bytes(at + 13, {0x48, 0x8b, 0x40}) && m[at + 16] == d.offsets.entity) {

                    auto use = at + 17;
                    if (bytes(use, {0x48, 0x85, 0xc0, 0x0f, 0x84}))
                        use += 9;
                    else if (bytes(use, {0x48, 0x85, 0xc0, 0x74}))
                        use += 5;
                    if (!bytes(use, {0x48, 0x89, 0xf1, 0xe8}) || !bytes(use + 8, {0x88, 0x86}))
                        continue;
                    auto h = target(use + 3);
                    auto *method = metadata.method(at);
                    auto helper = metadata.methods.find(h);
                    if (!method || helper == metadata.methods.end() || helper->second.owner != method->owner)
                        continue;
                    const auto routing = u32(use + 10);
                    if (!metadata.field(method->owner, routing, "System.Boolean"))
                        continue;

                    bool klass = false, placement = false, property = false;
                    for (auto x = h; x + 16 < h + 512 && x + 16 < m.size() && metadata.same_method(h, x);
                         ++x) {
                        if (bytes(x, {0x48, 0x3b}) && (m[x + 2] & 0xc7) == 0x05)
                            klass |= x + 7 + (std::int32_t)u32(x + 3) == d.slot;
                        if (bytes(x, {0x48, 0x8b, 0xb0}))
                            placement |= u32(x + 3) == d.offsets.placement;
                        if (d.placement_accessor && bytes(x, {0xe8}) && target(x) == d.placement_accessor)
                            placement = true;
                        if (bytes(x, {0xba}) && u32(x + 1) == d.property_selector) {
                            for (auto call = x + 5; call <= x + 16 && call + 5 <= m.size(); ++call) {
                                if ((bytes(call, {0xe8}) || bytes(call, {0xe9})) &&
                                    target(call) == d.property_reader)
                                    property = true;
                            }
                        }
                    }
                    if (!klass || !placement || !property)
                        continue;
                    helpers.insert(h);
                    if (d.offsets.routing && routing != d.offsets.routing)
                        throw std::runtime_error("");
                    d.offsets.routing = routing;
                    const auto args = method->signature.substr(method->signature.find('(') + 1);
                    if (method->signature.find("override System.Void") != std::string::npos &&
                        args.find('.') < args.find(' ') && args.rfind("System.", 0) != 0)
                        initializers.insert(use + 8);
                }
                if (bytes(at, {0x48, 0x89, 0xf1, 0xe8}) && bytes(at + 8, {0x48, 0x85, 0xc0, 0x0f, 0x84}) &&
                    bytes(at + 17, {0x8a, 0x86}) && bytes(at + 23, {0x3c, 1, 0x75}))
                    updates.insert(at + 17);
                if (m[at] == 0x48 && mizuki_boss::pattern_matches(m.data() + at, gate_pattern)) {
                    const auto handler = metadata.methods.find(target(at + 29));
                    if (!d.placement_accessor ||
                        (handler != metadata.methods.end() &&
                         handler->second.owner == metadata.method(d.classification)->owner))
                        gates.insert(at + 11);
                }
            }

    if (initializers.size() != 1 || helpers.size() != 1 || gates.size() != 1)
        throw std::runtime_error("");
    d.init = *initializers.begin();
    d.helper = *helpers.begin();
    d.gate = *gates.begin();
    for (auto it = updates.begin(); it != updates.end();) {
        if (u32(*it + 2) != d.offsets.routing || !metadata.method(*it) ||
            metadata.method(*it)->owner != metadata.method(d.init)->owner)
            it = updates.erase(it);
        else
            ++it;
    }
    if (updates.size() != 1)
        throw std::runtime_error("");
    d.update = *updates.begin();
    if (!mizuki_boss::in_section(sections.data(), sections.size(), d.slot, false))
        throw std::runtime_error("");
    return d;
}
#endif
#if defined(MIZUKI_BOSS)
std::vector<mizuki_boss::Section> sections_of(const mizuki_analysis::PeImage &image) {
    std::vector<mizuki_boss::Section> out;
    const std::uint64_t pe = image.le(0x3c, 4);
    const auto sections = image.le(pe + 6, 2);
    const auto optional_size = image.le(pe + 20, 2);
    for (std::uint64_t i = 0; i < sections; ++i) {
        const std::size_t entry = static_cast<std::size_t>(pe + 24 + optional_size + i * 40);
        const auto rva = image.le(entry + 12, 4);
        const auto size = image.le(entry + 8, 4);
        const auto characters = image.le(entry + 36, 4);
        if (!rva || !size || rva >= image.mapped.size() || size > image.mapped.size() - rva)
            continue;
        out.push_back({static_cast<std::uintptr_t>(rva), static_cast<std::size_t>(size),
                       (characters & 0x20000000u) != 0});
    }
    return out;
}
#ifdef _WIN32
int wmain(int argc, wchar_t **argv) {
#else
int main(int argc, char **argv) {
#endif
    if (argc != 8) {
        return 2;
    }
    try {
        const mizuki_analysis::PeImage image(argv[1]);
        const auto sections = sections_of(image);
        if (sections.empty()) {
            return 2;
        }
        const std::filesystem::path dump = argv[3], fields = argv[5], header = argv[7];
        std::ifstream input(fields);
        if (!input)
            throw std::runtime_error("");
        const std::string prefix = "inline constexpr unsigned entity_resource_id=0x";
        unsigned resource_offset = 0;
        std::string line;
        while (std::getline(input, line))
            if (line.rfind(prefix, 0) == 0) {
                if (resource_offset)
                    throw std::runtime_error("");
                std::size_t length = 0;
                const auto value = std::stoul(line.substr(prefix.size()), &length, 16);
                if (value < 16 || value > 0x1000000 || line.substr(prefix.size() + length) != ";")
                    throw std::runtime_error("");
                resource_offset = static_cast<unsigned>(value);
            }
        if (!resource_offset)
            throw std::runtime_error("");
        const BossMetadata metadata(dump);
        const auto d = discover_inline_boss(image, sections, metadata, resource_offset);
        std::ofstream out(header);
        out << "#pragma once\n#define MIZUKI_GENERATED_BOSS_GRAPH 1\nnamespace mizuki_boss {\n";
        unsigned index = 0;
        for (auto at : {d.classification, d.gate - 11, d.init, d.update}) {
            out << "inline constexpr unsigned char graph_bytes" << index << "[]{";
            for (unsigned k = 0; k < 32; ++k)
                out << unsigned(image.mapped[at + k]) << ',';
            out << "};\n";
            ++index;
        }
        out << "inline constexpr unsigned char graph_mask[32]{};\ninline constexpr Record "
               "graph_record{\"metadata-inline-placement\","
            << "{graph_bytes0,graph_mask,32,0,0,0},{graph_bytes1,graph_mask,32,11,0,0},"
            << "{graph_bytes2,graph_mask,32,0,0,0},{graph_bytes3,graph_mask,32,0,0,0},{" << d.offsets.combat
            << ',' << d.offsets.entity << ',' << d.offsets.monster_id << ',' << d.offsets.placement << ','
            << d.offsets.classification << ',' << d.offsets.bar_kind << ',' << d.offsets.routing
            << "},{},true};\n"
            << "inline constexpr Locations locations{\"metadata-inline-placement\"," << d.classification
            << ',' << d.gate << ',' << d.init << ',' << d.update << ',' << d.slot << ',' << d.helper
            << "};\n}\n";
        if (!out)
            throw std::runtime_error("");

        return 0;
    } catch (...) {
        return 1;
    }
}
#elif !defined(MIZUKI_BOSS_TEST)
#ifndef MIZUKI_METADATA_TEST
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
#endif
#include <capstone/capstone.h>
#include <deque>
#include <map>
#include <set>
#include <stdexcept>
#include <cstring>
namespace mizuki_discovery {
struct UnboundedAccessor : std::runtime_error {
    UnboundedAccessor() : std::runtime_error("") {}
};
inline bool executable(const mizuki_analysis::PeImage &image, std::uint64_t rva, std::uint64_t bytes = 1) {
    const auto pe = image.le(0x3c, 4), n = image.le(pe + 6, 2), optional = image.le(pe + 20, 2);
    for (std::uint64_t s = 0; s < n; ++s) {
        const auto at = pe + 24 + optional + s * 40, base = image.le(at + 12, 4), size = image.le(at + 8, 4);
        if (rva >= base && rva - base <= size && bytes <= size - (rva - base) &&
            (image.le(at + 36, 4) & 0x20000000u) && rva <= image.mapped.size() &&
            bytes <= image.mapped.size() - rva)
            return true;
    }
    return false;
}
struct Decoder {
    csh handle = 0;
    cs_insn *instruction = nullptr;
    Decoder() {
        if (cs_open(CS_ARCH_X86, CS_MODE_64, &handle) != CS_ERR_OK)
            throw std::runtime_error("");
        cs_option(handle, CS_OPT_DETAIL, CS_OPT_ON);
        instruction = cs_malloc(handle);
        if (!instruction)
            throw std::runtime_error("");
    }
    ~Decoder() {
        if (instruction)
            cs_free(instruction, 1);
        if (handle)
            cs_close(&handle);
    }
    const cs_insn &at(const mizuki_analysis::PeImage &image, std::uint64_t rva) {
        if (!executable(image, rva))
            throw std::runtime_error("");
        const auto *code = image.mapped.data() + rva;
        auto length = std::min<std::size_t>(15, image.mapped.size() - rva);
        auto address = rva;
        if (!cs_disasm_iter(handle, &code, &length, &address, instruction) ||
            !executable(image, rva, instruction->size))
            throw std::runtime_error("");
        return *instruction;
    }
};
inline std::uint32_t follow_tail_jumps(const mizuki_analysis::PeImage &image, std::uint32_t entry) {
    Decoder decoder;
    std::set<std::uint64_t> seen;
    std::uint64_t at = entry;
    for (unsigned i = 0; i < 32; ++i) {
        if (!seen.insert(at).second)
            throw std::runtime_error("");
        const auto &ins = decoder.at(image, at);
        if (ins.id != X86_INS_JMP)
            return static_cast<std::uint32_t>(at);
        const auto &x = ins.detail->x86;
        if (x.op_count != 1 || x.operands[0].type != X86_OP_IMM || x.operands[0].imm <= 0 ||
            std::uint64_t(x.operands[0].imm) > UINT32_MAX)
            throw std::runtime_error("");
        at = x.operands[0].imm;
    }
    throw std::runtime_error("");
}
struct ByteStore {
    std::uint32_t rva = 0, offset = 0;
    unsigned char value = 0;
};
template <class Visit>
inline bool visit_direct_calls(const mizuki_analysis::PeImage &image, unsigned entry, bool include_tail,
                               Visit visit) {
    Decoder decoder;
    entry = follow_tail_jumps(image, entry);
    std::deque<unsigned> work{entry};
    std::set<unsigned> visited;
    while (!work.empty()) {
        auto pc = work.front();
        work.pop_front();
        while (pc >= entry && pc - entry < 4096 && visited.insert(pc).second) {
            const auto &ins = decoder.at(image, pc);
            const auto &operands = ins.detail->x86;
            const bool direct = operands.op_count == 1 && operands.operands[0].type == X86_OP_IMM;
            if ((ins.id == X86_INS_CALL || (include_tail && ins.id == X86_INS_JMP)) && direct &&
                visit(operands.operands[0].imm))
                return true;
            if (ins.id == X86_INS_RET || ins.id == X86_INS_INT3 || ins.id == X86_INS_UD2)
                break;
            if (cs_insn_group(decoder.handle, &ins, CS_GRP_JUMP)) {
                if (direct && operands.operands[0].imm >= entry && operands.operands[0].imm - entry < 4096)
                    work.push_back(static_cast<unsigned>(operands.operands[0].imm));
                if (ins.id == X86_INS_JMP)
                    break;
            }
            pc += ins.size;
        }
    }
    return false;
}
inline bool directly_calls(const mizuki_analysis::PeImage &image, unsigned entry, unsigned target,
                           bool include_tail = false) {
    return visit_direct_calls(image, entry, include_tail,
                              [&](std::int64_t called) { return called == target; });
}
inline std::pair<unsigned, unsigned> static_pointer_field(const mizuki_analysis::PeImage &image,
                                                          unsigned entry) {
    Decoder decoder;
    auto at = follow_tail_jumps(image, entry);
    const auto &first = decoder.at(image, at);
    const auto a = first.detail->x86;
    if (first.id != X86_INS_MOV || a.op_count != 2 || a.operands[0].type != X86_OP_REG ||
        a.operands[1].type != X86_OP_MEM || a.operands[1].mem.base != X86_REG_RIP || a.operands[1].size != 8)
        throw std::runtime_error("");
    const auto reg = a.operands[0].reg;
    const std::int64_t slot = std::int64_t(at) + first.size + a.operands[1].mem.disp;
    at += first.size;
    const auto &second = decoder.at(image, at);
    const auto b = second.detail->x86;
    if (second.id != X86_INS_MOV || b.op_count != 2 || b.operands[0].reg != reg ||
        b.operands[1].type != X86_OP_MEM || b.operands[1].mem.base != reg || b.operands[1].mem.index ||
        b.operands[1].size != 8 || b.operands[1].mem.disp < 0 || b.operands[1].mem.disp > 0x1000000)
        throw std::runtime_error("");
    const auto offset = unsigned(b.operands[1].mem.disp);
    at += second.size;
    if (decoder.at(image, at).id != X86_INS_RET || slot < 0 || std::uint64_t(slot) + 8 > image.mapped.size())
        throw std::runtime_error("");
    return {unsigned(slot), offset};
}
inline std::pair<unsigned, unsigned> cached_static_pointer_field(const mizuki_analysis::PeImage &image,
                                                                 unsigned entry) {
    Decoder decoder;
    std::set<std::pair<unsigned, unsigned>> candidates;
    auto at = follow_tail_jumps(image, entry);
    for (unsigned n = 0; n < 32; ++n) {
        const auto &first = decoder.at(image, at);
        if (first.id == X86_INS_RET)
            break;
        const auto a = first.detail->x86;
        const auto next = at + first.size;
        const auto next_id = first.id;
        if (next_id == X86_INS_MOV && a.op_count == 2 && a.operands[0].type == X86_OP_REG &&
            a.operands[1].type == X86_OP_MEM && a.operands[1].mem.base == X86_REG_RIP &&
            a.operands[1].size == 8) {
            const auto reg = a.operands[0].reg;
            const auto slot = std::int64_t(next) + a.operands[1].mem.disp;
            const auto &second = decoder.at(image, next);
            const auto b = second.detail->x86;
            if (second.id == X86_INS_MOV && b.op_count == 2 && b.operands[0].type == X86_OP_REG &&
                b.operands[0].reg == reg && b.operands[1].type == X86_OP_MEM &&
                b.operands[1].mem.base == reg && !b.operands[1].mem.index && b.operands[1].size == 8 &&
                b.operands[1].mem.disp > 0 && b.operands[1].mem.disp < 0x1000000 && slot >= 0 &&
                std::uint64_t(slot) + 8 <= image.mapped.size()) {
                const auto offset = unsigned(b.operands[1].mem.disp);
                const auto &store = decoder.at(image, next + second.size);
                const auto c = store.detail->x86;
                if (store.id == X86_INS_MOV && c.op_count == 2 && c.operands[0].type == X86_OP_MEM &&
                    c.operands[0].mem.base != X86_REG_RIP && c.operands[1].type == X86_OP_REG &&
                    c.operands[1].reg == reg)
                    candidates.emplace(unsigned(slot), offset);
            }
        }
        at = next;
    }
    if (candidates.size() != 1)
        throw std::runtime_error("");
    return *candidates.begin();
}
inline unsigned this_read_field(const mizuki_analysis::PeImage &image, unsigned entry, unsigned size) {
    Decoder decoder;
    std::set<unsigned> fields;
    auto at = follow_tail_jumps(image, entry);
    bool returned = false;
    for (unsigned n = 0; n < 64; ++n) {
        const auto &i = decoder.at(image, at);
        const auto &x = i.detail->x86;
        for (unsigned a = 0; a < x.op_count; ++a) {
            const auto &o = x.operands[a];
            if (o.type == X86_OP_MEM && o.mem.base == X86_REG_RCX && o.mem.index == X86_REG_INVALID &&
                o.mem.disp >= 16 && o.mem.disp < 0x10000 && o.size == size && !(o.access & CS_AC_WRITE))
                fields.insert(unsigned(o.mem.disp));
        }
        if (i.id == X86_INS_RET) {
            returned = true;
            break;
        }
        if (cs_insn_group(decoder.handle, &i, CS_GRP_CALL) || cs_insn_group(decoder.handle, &i, CS_GRP_JUMP))
            throw std::runtime_error("");
        for (unsigned a = 0; a < x.op_count; ++a)
            if (x.operands[a].type == X86_OP_REG && x.operands[a].reg == X86_REG_RCX &&
                (x.operands[a].access & CS_AC_WRITE))
                throw std::runtime_error("");
        at += i.size;
    }
    if (!returned || fields.size() != 1)
        throw std::runtime_error("");
    return *fields.begin();
}
inline std::vector<ByteStore> zero_byte_stores(const mizuki_analysis::PeImage &image, std::uint32_t entry,
                                               bool include_true = false) {
    Decoder decoder;
    std::deque<std::uint64_t> work{entry};
    std::map<std::uint64_t, std::uint64_t> decoded;
    std::map<std::uint64_t, ByteStore> stores;
    while (!work.empty()) {
        const auto at = work.front();
        work.pop_front();
        if (decoded.count(at))
            continue;
        if (decoded.size() >= 8192)
            throw std::runtime_error("");
        const auto next = decoded.upper_bound(at);
        if (next != decoded.begin() && std::prev(next)->second > at)
            throw std::runtime_error("");
        const auto &ins = decoder.at(image, at);
        const auto end = at + ins.size;
        if (next != decoded.end() && next->first < end)
            throw std::runtime_error("");
        decoded[at] = end;
        const auto &x = ins.detail->x86;
        if (ins.id == X86_INS_MOV && x.op_count == 2 && x.operands[0].type == X86_OP_MEM &&
            x.operands[0].size == 1 && x.operands[1].type == X86_OP_IMM &&
            (x.operands[1].imm == 0 || (include_true && x.operands[1].imm == 1))) {
            const auto &m = x.operands[0].mem;
            if (m.index == X86_REG_INVALID && m.base != X86_REG_INVALID && m.base != X86_REG_RIP &&
                m.base != X86_REG_RSP && m.base != X86_REG_RBP && m.disp >= 16 && m.disp <= 0x100000)
                stores[at] = {static_cast<std::uint32_t>(at), static_cast<std::uint32_t>(m.disp),
                              static_cast<unsigned char>(x.operands[1].imm)};
        }
        if (ins.id == X86_INS_RET || ins.id == X86_INS_RETF || ins.id == X86_INS_INT3 ||
            ins.id == X86_INS_UD2 || ins.id == X86_INS_HLT)
            continue;
        if (cs_insn_group(decoder.handle, &ins, CS_GRP_JUMP)) {
            if (x.op_count != 1 || x.operands[0].type != X86_OP_IMM || x.operands[0].imm <= 0 ||
                std::uint64_t(x.operands[0].imm) > UINT32_MAX)
                throw std::runtime_error("");
            work.push_back(x.operands[0].imm);
            if (ins.id == X86_INS_JMP)
                continue;
        }
        work.push_back(end);
    }
    std::vector<ByteStore> result;
    for (const auto &[at, store] : stores)
        result.push_back(store);
    return result;
}
inline ByteStore unique_zero_byte_store(const mizuki_analysis::PeImage &image, std::uint32_t entry,
                                        const std::set<unsigned> &excluded = {}) {
    const auto all = zero_byte_stores(image, entry);
    std::vector<ByteStore> stores;
    for (const auto &store : all)
        if (!excluded.count(store.offset))
            stores.push_back(store);
    if (stores.size() != 1) {
        throw std::runtime_error("");
    }
    return stores[0];
}
inline mizuki_runtime::HookPlan make_hook_plan(const mizuki_analysis::PeImage &image, std::uint32_t entry) {
    mizuki_runtime::HookPlan plan;
    plan.rva = entry;
    Decoder decoder;
    std::map<unsigned, unsigned> offsets;
    while (plan.original_size < 14) {
        const unsigned original = plan.original_size, output = plan.code_size;
        const auto &ins = decoder.at(image, std::uint64_t(entry) + original);
        const auto &x = ins.detail->x86;
        if (ins.id == X86_INS_RET || ins.id == X86_INS_RETF || ins.id == X86_INS_INT3 ||
            ins.id == X86_INS_UD2)
            throw std::runtime_error("");
        if (original + ins.size > sizeof(plan.original) || output + ins.size + 8 > sizeof(plan.code))
            throw std::runtime_error("");
        offsets[original] = output;
        std::memcpy(plan.original + original, ins.bytes, ins.size);
        const bool branch = cs_insn_group(decoder.handle, &ins, CS_GRP_JUMP) ||
                            cs_insn_group(decoder.handle, &ins, CS_GRP_CALL);
        if (branch) {
            if (x.op_count != 1 || x.operands[0].type != X86_OP_IMM)
                throw std::runtime_error("");
            unsigned displacement = 0, next = 0;
            if (ins.bytes[0] == 0xeb) {
                plan.code[output] = 0xe9;
                displacement = output + 1;
                next = output + 5;
            } else if (ins.bytes[0] >= 0x70 && ins.bytes[0] <= 0x7f) {
                plan.code[output] = 0x0f;
                plan.code[output + 1] = 0x80 | (ins.bytes[0] & 15);
                displacement = output + 2;
                next = output + 6;
            } else if (ins.bytes[0] == 0xe8 || ins.bytes[0] == 0xe9) {
                std::memcpy(plan.code + output, ins.bytes, ins.size);
                displacement = output + 1;
                next = output + ins.size;
            } else if (ins.bytes[0] == 0x0f && ins.bytes[1] >= 0x80 && ins.bytes[1] <= 0x8f) {
                std::memcpy(plan.code + output, ins.bytes, ins.size);
                displacement = output + 2;
                next = output + ins.size;
            } else
                throw std::runtime_error("");
            if (plan.relocation_count == 16)
                throw std::runtime_error("");
            plan.relocations[plan.relocation_count++] = {displacement, next,
                                                         x.operands[0].imm - std::int64_t(entry), -1};
            plan.code_size = next;
        } else {
            std::memcpy(plan.code + output, ins.bytes, ins.size);
            plan.code_size += ins.size;
            for (unsigned operand = 0; operand < x.op_count; ++operand)
                if (x.operands[operand].type == X86_OP_MEM && x.operands[operand].mem.base == X86_REG_RIP) {
                    if (x.encoding.disp_size != 4 || !x.encoding.disp_offset || plan.relocation_count == 16)
                        throw std::runtime_error("");
                    plan.relocations[plan.relocation_count++] = {
                        output + x.encoding.disp_offset, output + ins.size,
                        std::int64_t(original + ins.size) + x.operands[operand].mem.disp, -1};
                }
        }
        plan.original_size += ins.size;
    }
    for (unsigned i = 0; i < plan.relocation_count; ++i) {
        auto &r = plan.relocations[i];
        if (r.target_delta >= 0 && std::uint64_t(r.target_delta) < plan.original_size) {
            const auto at = offsets.find(static_cast<unsigned>(r.target_delta));
            if (at == offsets.end())
                throw std::runtime_error("");
            r.internal_offset = at->second;
        }
    }
    return plan;
}
}

namespace mizuki_discovery {
inline unsigned register64(unsigned r) {
    switch (r) {
    case X86_REG_EAX:
    case X86_REG_AX:
    case X86_REG_AL:
        return X86_REG_RAX;
    case X86_REG_ECX:
    case X86_REG_CX:
    case X86_REG_CL:
        return X86_REG_RCX;
    case X86_REG_EDX:
    case X86_REG_DX:
    case X86_REG_DL:
        return X86_REG_RDX;
    case X86_REG_EBX:
        return X86_REG_RBX;
    case X86_REG_ESI:
        return X86_REG_RSI;
    case X86_REG_EDI:
        return X86_REG_RDI;
    case X86_REG_R8D:
        return X86_REG_R8;
    case X86_REG_R9D:
        return X86_REG_R9;
    case X86_REG_R10D:
        return X86_REG_R10;
    case X86_REG_R11D:
        return X86_REG_R11;
    case X86_REG_R12D:
        return X86_REG_R12;
    case X86_REG_R13D:
        return X86_REG_R13;
    case X86_REG_R14D:
        return X86_REG_R14;
    case X86_REG_R15D:
        return X86_REG_R15;
    default:
        return r;
    }
}
struct AccessPath {
    int root = -1;
    std::vector<unsigned> offsets;
};
struct AccessFact {
    AccessPath path;
    unsigned size = 0, index_scale = 0, instruction = 0, access = 0;
    int immediate = -1;
};
inline std::vector<AccessFact> native_accesses(const mizuki_analysis::PeImage &image, unsigned entry) {
    Decoder decoder;
    std::map<unsigned, AccessPath> registers;
    std::map<unsigned, unsigned> scale;
    registers[X86_REG_RCX] = {0, {}};
    registers[X86_REG_RDX] = {1, {}};
    std::vector<AccessFact> facts;
    auto at = follow_tail_jumps(image, entry);
    bool returned = false;
    for (unsigned n = 0; n < 1024; ++n) {
        const auto &i = decoder.at(image, at);
        const auto &x = i.detail->x86;
        AccessPath loaded;
        for (unsigned a = 0; a < x.op_count; ++a) {
            const auto &o = x.operands[a];
            if (o.type != X86_OP_MEM || i.id == X86_INS_NOP || o.mem.disp < 0 || o.mem.disp > 0x10000)
                continue;
            auto path = registers[register64(o.mem.base)];
            if (path.root < 0)
                continue;
            path.offsets.push_back(unsigned(o.mem.disp));
            const auto index = register64(o.mem.index);
            const unsigned factor = index ? (scale.count(index) ? scale[index] : 1) * o.mem.scale : 0;
            facts.push_back({path, unsigned(o.size), factor, i.id, unsigned(o.access)});
            if (i.id == X86_INS_MOV && a == 1 && o.size == 8 && !index)
                loaded = path;
        }
        if (x.op_count && x.operands[0].type == X86_OP_REG && (x.operands[0].access & CS_AC_WRITE)) {
            const auto dest = register64(x.operands[0].reg);
            AccessPath path;
            unsigned factor = 1;
            if (i.id == X86_INS_MOV && x.op_count > 1 && x.operands[1].type == X86_OP_REG) {
                const auto from = register64(x.operands[1].reg);
                path = registers[from];
                factor = scale.count(from) ? scale[from] : 1;
            } else if (i.id == X86_INS_MOV)
                path = loaded;
            else if (i.id == X86_INS_LEA && x.op_count > 1) {
                const auto &m = x.operands[1].mem;
                const auto base = register64(m.base), index = register64(m.index);
                if (base && base == index && !m.disp)
                    factor = (scale.count(base) ? scale[base] : 1) * (1 + m.scale);
            }
            registers[dest] = path;
            scale[dest] = factor;
        }
        if (cs_insn_group(decoder.handle, &i, CS_GRP_CALL))
            for (const auto r :
                 {X86_REG_RAX, X86_REG_RCX, X86_REG_RDX, X86_REG_R8, X86_REG_R9, X86_REG_R10, X86_REG_R11}) {
                registers.erase(r);
                scale.erase(r);
            }
        if (i.id == X86_INS_RET) {
            returned = true;
            break;
        }
        if (i.id == X86_INS_INT3)
            break;
        at += i.size;
    }
    if (!returned)
        throw UnboundedAccessor();
    return facts;
}
struct CollectionLayout {
    unsigned array_length, array_data, list_items, list_count, dictionary_entries, entry_stride, entry_hash,
        entry_key, entry_value;
};
inline std::vector<AccessFact> native_access_graph(const mizuki_analysis::PeImage &, unsigned, bool);
inline unsigned discover_entity_dictionary(const mizuki_analysis::PeImage &image, unsigned method,
                                           unsigned field, const CollectionLayout &layout) {
    const auto facts = native_access_graph(image, method, false);
    std::set<unsigned> entries;
    for (const auto &fact : facts) {
        const auto &path = fact.path.offsets;
        if (fact.path.root != 0 || path.size() != 3 || path[0] != field ||
            fact.size != sizeof(std::uintptr_t) || fact.index_scale != layout.entry_stride ||
            path[2] != layout.array_data + layout.entry_value)
            continue;
        for (const auto &bound : facts)
            if (bound.path.root == 0 &&
                bound.path.offsets == std::vector<unsigned>{field, path[1], layout.array_length} &&
                bound.size == sizeof(std::uint32_t) && bound.instruction == X86_INS_CMP)
                entries.insert(path[1]);
    }
    if (entries.size() != 1)
        throw std::runtime_error("");
    return *entries.begin();
}
inline std::vector<AccessFact> outlined_list_accesses(const mizuki_analysis::PeImage &image, unsigned method,
                                                      unsigned field) {
    Decoder decoder;
    std::set<unsigned> callees;
    auto pc = follow_tail_jumps(image, method);
    bool reads_list = false;
    for (unsigned n = 0; n < 256; ++n) {
        const auto &ins = decoder.at(image, pc);
        if (ins.id == X86_INS_RET || ins.id == X86_INS_INT3)
            break;
        const auto &x = ins.detail->x86;
        if (ins.id == X86_INS_MOV && x.op_count == 2 && x.operands[1].type == X86_OP_MEM &&
            x.operands[1].mem.base == X86_REG_RCX && x.operands[1].mem.disp == field &&
            x.operands[1].size == 8)
            reads_list = true;
        if (reads_list && ins.id == X86_INS_CALL && x.op_count == 1 && x.operands[0].type == X86_OP_IMM &&
            executable(image, x.operands[0].imm))
            callees.insert(unsigned(x.operands[0].imm));
        pc += ins.size;
    }
    std::vector<std::vector<AccessFact>> matches;
    for (const auto callee : callees) {
        try {
            auto facts = native_access_graph(image, callee, false);
            std::set<unsigned> counts, versions;
            bool indexed = false;
            for (auto &fact : facts) {
                auto &path = fact.path.offsets;
                if (fact.path.root != 0 || path.empty() || path[0] != 0)
                    continue;
                if (path.size() == 2 && fact.size == 4 && !fact.index_scale) {
                    if (fact.instruction == X86_INS_CMP)
                        versions.insert(path[1]);
                    if (fact.instruction == X86_INS_MOV)
                        counts.insert(path[1]);
                }
                if (path.size() == 3 && fact.size == 8 && fact.index_scale == 8)
                    indexed = true;
                path[0] = field;
            }
            for (const auto version : versions)
                counts.erase(version);
            if (!indexed || counts.size() != 1 || versions.size() != 1)
                continue;
            facts.erase(std::remove_if(facts.begin(), facts.end(),
                                       [&](const AccessFact &fact) {
                                           return fact.path.root == 0 && fact.path.offsets.size() == 2 &&
                                                  fact.size == 4 &&
                                                  (fact.instruction == X86_INS_MOV ||
                                                   fact.instruction == X86_INS_CMP);
                                       }),
                        facts.end());
            facts.push_back({{0, {field, *counts.begin()}}, 4, 0, X86_INS_CMP, CS_AC_READ});
            matches.push_back(std::move(facts));
        } catch (const std::runtime_error &) {
        }
    }
    if (matches.size() != 1)
        throw std::runtime_error("");
    return std::move(matches.front());
}
inline CollectionLayout discover_collections(const mizuki_analysis::PeImage &image, unsigned list_method,
                                             unsigned list_field, unsigned dictionary_method,
                                             unsigned dictionary_field) {
    auto list = native_accesses(image, list_method);
    if (std::none_of(list.begin(), list.end(), [&](const AccessFact &fact) {
            return fact.path.root == 0 && fact.path.offsets.size() == 3 &&
                   fact.path.offsets.front() == list_field && fact.size == 8 && fact.index_scale == 8;
        }))
        list = outlined_list_accesses(image, list_method, list_field);
    auto dict = native_accesses(image, dictionary_method);
    std::set<std::tuple<unsigned, unsigned, unsigned>> arrays;
    std::set<unsigned> counts;
    for (const auto &f : list)
        if (f.path.root == 0 && f.path.offsets.size() == 3 && f.path.offsets[0] == list_field &&
            f.size == 8 && f.index_scale == 8) {
            const auto &v = f.path.offsets;
            for (const auto &length : list)
                if (length.path.root == 0 && length.path.offsets.size() == 3 &&
                    length.path.offsets[0] == list_field && length.path.offsets[1] == v[1] &&
                    length.size == 4 && !length.index_scale && length.instruction == X86_INS_CMP)
                    arrays.insert({v[1], length.path.offsets[2], v[2]});
        }
    if (arrays.size() != 1)
        throw std::runtime_error("");
    const auto [items, length, data] = *arrays.begin();
    if (data != length + 8)
        throw std::runtime_error("");
    for (const auto &f : list)
        if (f.path.root == 0 && f.path.offsets.size() == 2 && f.path.offsets[0] == list_field &&
            f.size == 4 && f.instruction == X86_INS_CMP && !f.index_scale)
            counts.insert(f.path.offsets[1]);

    for (const auto &f : list)
        if (f.path.root == 0 && f.path.offsets.size() == 2 && f.path.offsets[0] == list_field &&
            f.size == 4 && f.instruction == X86_INS_MOV)
            counts.erase(f.path.offsets[1]);
    if (counts.size() != 1)
        throw std::runtime_error("");
    std::set<std::tuple<unsigned, unsigned, unsigned>> entries;
    if (std::none_of(dict.begin(), dict.end(), [&](const AccessFact &fact) {
            return fact.path.root == 0 && fact.path.offsets.size() == 3 &&
                   fact.path.offsets.front() == dictionary_field && fact.size == 8 && fact.index_scale >= 16;
        })) {

        dict = native_access_graph(image, dictionary_method, false);
    }
    for (const auto &f : dict)
        if (f.path.root == 0 && f.path.offsets.size() == 3 && f.path.offsets[0] == dictionary_field &&
            f.size == 8 && f.index_scale >= 16 && f.index_scale <= 64) {
            const auto &v = f.path.offsets;
            bool same_length = false;
            for (const auto &g : dict)
                if (g.path.root == 0 &&
                    g.path.offsets == std::vector<unsigned>{dictionary_field, v[1], length} && g.size == 4 &&
                    g.instruction == X86_INS_CMP)
                    same_length = true;
            if (same_length && v[2] >= data)
                entries.insert({v[1], f.index_scale, v[2] - data});
        }
    if (entries.size() != 1)
        throw std::runtime_error("");
    const auto [entry_field, stride, value] = *entries.begin();

    struct ReferenceEntry {
        std::int32_t hash, next;
        std::uintptr_t key, value;
    };
    if (stride != sizeof(ReferenceEntry) || value != offsetof(ReferenceEntry, value))
        throw std::runtime_error("");
    return {length,
            data,
            items,
            *counts.begin(),
            entry_field,
            stride,
            offsetof(ReferenceEntry, hash),
            offsetof(ReferenceEntry, key),
            value};
}
}
namespace mizuki_discovery {
inline std::vector<AccessFact> native_access_graph(const mizuki_analysis::PeImage &image, unsigned entry,
                                                   bool allow_indirect_exit = false) {
    struct State {
        unsigned pc;
        std::map<unsigned, AccessPath> registers;
        std::map<unsigned, unsigned> scales;
    };
    std::deque<State> work;
    work.push_back({follow_tail_jumps(image, entry), {{X86_REG_RCX, {0, {}}}, {X86_REG_RDX, {1, {}}}}, {}});
    std::set<std::string> visited;
    std::vector<AccessFact> facts;
    Decoder decoder;
    unsigned budget = 65536;
    while (!work.empty()) {
        auto state = std::move(work.front());
        work.pop_front();
        while (budget) {
            --budget;
            std::string identity = std::to_string(state.pc);
            for (const auto &[reg, path] : state.registers)
                if (path.root >= 0) {
                    identity += ":" + std::to_string(reg) + "=" + std::to_string(path.root);
                    for (auto offset : path.offsets)
                        identity += "," + std::to_string(offset);
                }
            for (const auto &[reg, scale] : state.scales)
                identity += "s" + std::to_string(reg) + "=" + std::to_string(scale);
            if (!visited.insert(identity).second)
                break;
            const auto &i = decoder.at(image, state.pc);
            const auto &x = i.detail->x86;
            AccessPath loaded;
            for (unsigned a = 0; a < x.op_count; ++a) {
                const auto &o = x.operands[a];
                if (o.type != X86_OP_MEM || i.id == X86_INS_NOP || o.mem.disp < 0 || o.mem.disp > 0x1000000)
                    continue;
                auto found = state.registers.find(register64(o.mem.base));
                if (found == state.registers.end() || found->second.root < 0)
                    continue;
                auto path = found->second;
                if (path.offsets.size() >= 4)
                    continue;
                path.offsets.push_back(unsigned(o.mem.disp));
                const int immediate = x.op_count == 2 && x.operands[1].type == X86_OP_IMM &&
                                              x.operands[1].imm >= 0 && x.operands[1].imm <= 255
                                          ? int(x.operands[1].imm)
                                          : -1;
                facts.push_back({path, unsigned(o.size),
                                 o.mem.index
                                     ? unsigned(o.mem.scale) * (state.scales.count(register64(o.mem.index))
                                                                    ? state.scales.at(register64(o.mem.index))
                                                                    : 1)
                                     : 0,
                                 i.id, unsigned(o.access), immediate});
                if (i.id == X86_INS_MOV && a == 1 && o.size == 8 && !o.mem.index)
                    loaded = path;
            }
            if (x.op_count && x.operands[0].type == X86_OP_REG && (x.operands[0].access & CS_AC_WRITE)) {
                const auto dest = register64(x.operands[0].reg);
                AccessPath path;
                unsigned scale = 0;
                if (i.id == X86_INS_MOV && x.op_count > 1 && x.operands[0].size == 8) {
                    if (x.operands[1].type == X86_OP_REG && x.operands[1].size == 8) {
                        const auto reg = register64(x.operands[1].reg);
                        auto found = state.registers.find(reg);
                        if (found != state.registers.end())
                            path = found->second;
                        if (state.scales.count(reg))
                            scale = state.scales.at(reg);
                    } else
                        path = loaded;
                }
                if (i.id == X86_INS_LEA && x.op_count == 2 && x.operands[1].type == X86_OP_MEM) {
                    const auto &m = x.operands[1].mem;
                    if (m.base && m.base == m.index && !m.disp)
                        scale = 1 + m.scale;
                }
                if (path.root >= 0)
                    state.registers[dest] = path;
                else
                    state.registers.erase(dest);
                if (scale)
                    state.scales[dest] = scale;
                else
                    state.scales.erase(dest);
            }
            if (cs_insn_group(decoder.handle, &i, CS_GRP_CALL))
                for (const auto reg : {X86_REG_RAX, X86_REG_RCX, X86_REG_RDX, X86_REG_R8, X86_REG_R9,
                                       X86_REG_R10, X86_REG_R11}) {
                    state.registers.erase(reg);
                    state.scales.erase(reg);
                }
            if (i.id == X86_INS_RET || i.id == X86_INS_INT3)
                break;
            if (cs_insn_group(decoder.handle, &i, CS_GRP_JUMP)) {
                if (x.op_count != 1 || x.operands[0].type != X86_OP_IMM) {
                    if (allow_indirect_exit && i.id == X86_INS_JMP)
                        break;
                    throw std::runtime_error("");
                }
                const auto target = x.operands[0].imm;
                if (target < 0 || !executable(image, target))
                    throw std::runtime_error("");
                auto branch = state;
                branch.pc = unsigned(target);
                work.push_back(std::move(branch));
                if (i.id == X86_INS_JMP)
                    break;
            }
            state.pc += i.size;
        }
        if (!budget)
            throw std::runtime_error("");
    }
    return facts;
}
}
using Json = nlohmann::json;
namespace fs = std::filesystem;
struct Method {
    std::string image, space, type, signature;
    std::uint32_t rva = 0;
    int slot = -1;
};
struct Field {
    Method identity;
    std::string owner;
    std::uint32_t offset = 0;
    bool is_static = false;
};
struct TypeHeader {
    Method identity;
    std::string owner, base;
};
std::string trim(std::string s) {
    const auto a = s.find_first_not_of(" \t\r\n");
    return a == std::string::npos ? "" : s.substr(a, s.find_last_not_of(" \t\r\n") - a + 1);
}
std::string signature(std::string s) {
    for (std::size_t a; (a = s.find("/*")) != std::string::npos;) {
        const auto b = s.find("*/", a + 2);
        if (b == std::string::npos)
            throw std::runtime_error("");
        s.erase(a, b + 2 - a);
    }
    const auto a = s.find(" { }");
    if (a != std::string::npos)
        s.resize(a);
    const auto begin = s.find_first_not_of(" \t\r\n");
    if (begin == std::string::npos)
        return {};
    const auto end = s.find_last_not_of(" \t\r\n") + 1;
    std::size_t output = 0;
    bool space = false;
    for (auto at = begin; at < end; ++at) {
        const auto c = s[at];
        if (c == ' ' || c == '\t') {
            if (!space)
                s[output++] = ' ';
            space = true;
        } else {
            s[output++] = c;
            space = false;
        }
    }
    s.resize(output);
    return s;
}
std::string key(const Method &m) { return m.image + "\n" + m.space + "\n" + m.type + "\n" + m.signature; }
Method from_json(const Json &j) {
    return {j.at("image"), j.at("namespace"), j.at("type"), j.at("signature"), 0};
}
std::string type_key(const Method &m) { return m.image + "\n" + m.space + "\n" + m.type; }
std::string declaring_name(const std::string &declaration) {
    for (const auto *tag : {"class ", "struct ", "enum ", "interface "}) {
        const auto at = declaration.find(tag);
        if (at != std::string::npos) {
            auto name = declaration.substr(at + std::strlen(tag));
            const auto end = name.find(" : ");
            if (end != std::string::npos)
                name.resize(end);
            return trim(name);
        }
    }
    throw std::runtime_error("");
}
std::string value_type(std::string declaration) {
    static const std::set<std::string> modifiers{"public",   "private", "protected", "internal", "static",
                                                 "readonly", "const",   "volatile",  "virtual",  "override",
                                                 "abstract", "sealed",  "extern",    "unsafe",   "new"};
    for (;;) {
        const auto end = declaration.find(' ');
        const auto word = declaration.substr(0, end);
        if (!modifiers.count(word))
            break;
        declaration = trim(declaration.substr(end + 1));
    }
    unsigned depth = 0;
    std::string result;
    for (char c : declaration) {
        if ((c == ' ' || c == '(') && !depth)
            break;
        if (c == '<')
            ++depth;
        if (c == '>' && depth)
            --depth;
        result += c;
    }
    return result;
}
std::string short_name(std::string name) {
    const auto generic = name.find('<');
    const auto end = generic == std::string::npos ? name.size() : generic;
    const auto dot = name.rfind('.', end);
    if (dot != std::string::npos)
        name.erase(0, dot + 1);
    return name;
}
std::vector<TypeHeader> type_headers(const fs::path &path) {
    std::ifstream in(path);
    if (!in)
        throw std::runtime_error("");
    std::vector<TypeHeader> result;
    Method m;
    std::string line;
    while (std::getline(in, line)) {
        if (line.rfind("// Image ", 0) == 0) {
            const auto a = line.find(": "), b = line.rfind(" - ");
            m.image = line.substr(a + 2, b - a - 2);
        } else if (line.rfind("// Namespace: ", 0) == 0)
            m.space = trim(line.substr(14));
        else if (!line.empty() && line[0] != '\t' && line.find(" // MetadataToken:") != std::string::npos) {
            m.type = trim(line.substr(0, line.find(" // MetadataToken:")));
            TypeHeader t;
            t.identity = m;
            for (const auto *tag : {"class ", "struct ", "enum ", "interface "}) {
                const auto at = m.type.find(tag);
                if (at == std::string::npos)
                    continue;
                t.owner = m.type.substr(at + std::strlen(tag));
                const auto end = t.owner.find(" : ");
                if (end != std::string::npos) {
                    const auto bases = t.owner.substr(end + 3);
                    t.owner.resize(end);
                    unsigned depth = 0;
                    for (char c : bases) {
                        if (c == ',' && !depth)
                            break;
                        if (c == '<')
                            ++depth;
                        if (c == '>' && depth)
                            --depth;
                        t.base += c;
                    }
                    t.base = trim(t.base);
                }
                break;
            }
            if (!t.owner.empty())
                result.push_back(std::move(t));
        }
    }
    if (!in.eof())
        throw std::runtime_error("");
    return result;
}
std::set<std::string> declaring_types(const std::vector<TypeHeader> &types, const std::string &owner) {
    std::map<std::string, std::vector<const TypeHeader *>> names, qualified;
    for (const auto &t : types) {
        names[t.owner].push_back(&t);
        qualified[t.identity.space.empty() ? t.owner : t.identity.space + "." + t.owner].push_back(&t);
    }
    std::vector<const TypeHeader *> work = names[owner];
    if (work.empty())
        work = qualified[owner];
    std::set<std::string> result;
    while (!work.empty()) {
        const auto *t = work.back();
        work.pop_back();
        if (!result.insert(type_key(t->identity)).second || t->base.empty())
            continue;
        auto bases = qualified[t->identity.space + "." + t->base];
        if (bases.empty())
            bases = qualified[t->base];
        if (bases.empty() && names[t->base].size() == 1)
            bases = names[t->base];
        if (bases.size() == 1)
            work.push_back(bases[0]);
    }
    return result;
}
template <class Visit>
void scan(const fs::path &path, Visit visit,
          const std::function<void(const Method &, const std::string &)> &property = {}) {
    std::ifstream in(path);
    if (!in)
        throw std::runtime_error("");
    Method m;
    std::string line;
    std::uint32_t pending = 0;
    while (std::getline(in, line)) {
        if (line.rfind("// Image ", 0) == 0) {
            const auto a = line.find(": "), b = line.rfind(" - ");
            if (a == std::string::npos || b <= a + 2)
                throw std::runtime_error("");
            m.image = line.substr(a + 2, b - a - 2);
            m.type.clear();
            pending = 0;
        } else if (line.rfind("// Namespace: ", 0) == 0) {
            m.space = trim(line.substr(14));
            m.type.clear();
            pending = 0;
        } else if (!line.empty() && line[0] != '\t' && line.find(" // MetadataToken:") != std::string::npos) {
            const auto end = line.find(" // MetadataToken:");
            m.type = trim(line.substr(0, end));
            pending = 0;
        } else if (line.rfind("\t// RVA: 0x", 0) == 0) {
            pending = static_cast<std::uint32_t>(std::stoul(line.substr(11), nullptr, 16));
            const auto slot = line.find(" Slot: ");
            m.slot = slot == std::string::npos ? -1 : std::stoi(line.substr(slot + 7));
        } else if (property && line.find(" // Get: ") != std::string::npos) {
            property(m, line);
            pending = 0;
        } else if (pending) {
            if (line.find(" { }") != std::string::npos && !m.image.empty() && !m.type.empty()) {
                m.rva = pending;
                m.signature = signature(line);
                visit(m);
            }
            pending = 0;
        }
    }
    if (!in.eof())
        throw std::runtime_error("");
}
template <class Visit> void scan_fields(const fs::path &path, Visit visit) {
    std::ifstream in(path);
    if (!in)
        throw std::runtime_error("");
    Method m;
    std::string owner, line;
    while (std::getline(in, line)) {
        if (line.rfind("// Image ", 0) == 0) {
            const auto a = line.find(": "), b = line.rfind(" - ");
            if (a == std::string::npos || b <= a + 2)
                throw std::runtime_error("");
            m.image = line.substr(a + 2, b - a - 2);
            m.type.clear();
        } else if (line.rfind("// Namespace: ", 0) == 0) {
            m.space = trim(line.substr(14));
            m.type.clear();
        } else if (!line.empty() && line[0] != '\t' && line.find(" // MetadataToken:") != std::string::npos) {
            m.type = trim(line.substr(0, line.find(" // MetadataToken:")));
            owner.clear();
            for (const auto *tag : {"class ", "struct ", "enum "}) {
                const auto a = m.type.find(tag);
                if (a != std::string::npos) {
                    owner = m.type.substr(a + std::strlen(tag));
                    const auto b = owner.find(" : ");
                    if (b != std::string::npos)
                        owner.resize(b);
                    break;
                }
            }
        } else if (!m.type.empty() && line.rfind("\t", 0) == 0) {
            const auto end = line.find("; // ");
            if (end == std::string::npos)
                continue;
            const auto comment = line.substr(end + 5);
            const bool stat = comment.rfind("Static offset: 0x", 0) == 0;
            if (!stat && comment.rfind("Offset: 0x", 0) != 0)
                continue;
            const auto number = comment.find("0x");
            Field f{m, owner, static_cast<std::uint32_t>(std::stoul(comment.substr(number + 2), nullptr, 16)),
                    stat};
            f.identity.signature = signature(line.substr(0, end));
            visit(f);
        }
    }
    if (!in.eof())
        throw std::runtime_error("");
}
std::string digest(const std::vector<std::uint8_t> &data) {
#ifdef _WIN32
    unsigned char out[32];
    BCRYPT_ALG_HANDLE provider{};
    if (data.size() > ULONG_MAX ||
        BCryptOpenAlgorithmProvider(&provider, BCRYPT_SHA256_ALGORITHM, nullptr, 0))
        throw std::runtime_error("");
    const auto status = BCryptHash(provider, nullptr, 0, const_cast<unsigned char *>(data.data()),
                                   ULONG(data.size()), out, sizeof(out));
    BCryptCloseAlgorithmProvider(provider, 0);
    if (status)
        throw std::runtime_error("");
#else
    unsigned char out[SHA256_DIGEST_LENGTH];
    SHA256(data.data(), data.size(), out);
#endif
    std::ostringstream s;
    for (auto b : out)
        s << std::hex << std::setw(2) << std::setfill('0') << unsigned(b);
    return s.str();
}
Json read_json(const fs::path &p) {
    std::ifstream in(p);
    if (!in)
        throw std::runtime_error("");
    return Json::parse(in);
}
void write(const fs::path &path, const std::string &text) {

    auto temp = path;
    temp += ".tmp";
    {
        std::ofstream out(temp);
        if (!out || !(out << text))
            throw std::runtime_error("");
    }
    fs::rename(temp, path);
}
#include <optional>

inline std::string opaque_names(const std::string &value) {
    const auto word = [](char c) {
        return (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9') || c == '_';
    };
    const std::string_view placeholder = "EmptyMethod_";
    std::string result;
    result.reserve(value.size());
    for (std::size_t begin = 0; begin < value.size();) {
        if (!word(value[begin])) {
            result += value[begin++];
            continue;
        }
        auto end = begin;
        bool uppercase = true;
        while (end < value.size() && word(value[end])) {
            const auto c = value[end++];
            uppercase = uppercase && c >= 'A' && c <= 'Z';
        }
        const auto length = end - begin;
        if (uppercase && length >= 11)
            result += "OpaqueType";
        else if (length > placeholder.size() && value.compare(begin, placeholder.size(), placeholder) == 0)
            result += "OpaqueMethod";
        else
            result.append(value, begin, length);
        begin = end;
    }
    return result;
}
inline std::string member_shape(std::string value, bool method) {
    if (!method) {
        const auto end = value.find_last_of(' ');
        if (end != std::string::npos)
            value.resize(end);
        return opaque_names(value);
    }
    const auto begin = value.find('('), end = value.rfind(')');
    if (begin == std::string::npos || end < begin)
        return opaque_names(value);
    std::vector<std::string> types, names;
    std::string argument;
    unsigned depth = 0;
    bool quoted = false, escape = false;
    auto append = [&] {
        argument = trim(argument);
        if (argument.empty())
            return;
        std::string cleaned = argument;
        while (!cleaned.empty() && cleaned.front() == '[') {
            const auto close = cleaned.find(']');
            if (close == std::string::npos)
                throw std::runtime_error("");
            cleaned = trim(cleaned.substr(close + 1));
        }
        const auto equals = cleaned.find('=');
        if (equals != std::string::npos)
            cleaned.resize(equals);
        cleaned = trim(cleaned);
        const auto at = cleaned.find_last_of(' ');
        if (at != std::string::npos) {
            names.push_back(trim(cleaned.substr(at + 1)));
            types.push_back(trim(cleaned.substr(0, at)));
        } else {
            names.push_back("");
            types.push_back(cleaned);
        }
        argument.clear();
    };
    for (std::size_t i = begin + 1; i < end; ++i) {
        const char c = value[i];
        if (quoted) {
            argument += c;
            if (escape)
                escape = false;
            else if (c == '\\')
                escape = true;
            else if (c == '"')
                quoted = false;
            continue;
        }
        if (c == '"') {
            quoted = true;
            argument += c;
            continue;
        }
        if (c == ',' && !depth) {
            append();
            continue;
        }
        if (c == '<' || c == '[')
            ++depth;
        if ((c == '>' || c == ']') && depth)
            --depth;
        argument += c;
    }
    append();
    auto prefix = value.substr(0, begin);
    const auto separator = prefix.find_last_of(' ');
    std::string name = separator == std::string::npos ? prefix : prefix.substr(separator + 1);

    std::string suffix, best;
    for (const auto &parameter : names) {
        suffix += parameter;
        if (name.size() > suffix.size() &&
            name.compare(name.size() - suffix.size(), suffix.size(), suffix) == 0)
            best = suffix;
    }
    if (!best.empty())
        name.resize(name.size() - best.size());
    if (separator == std::string::npos)
        prefix = name;
    else
        prefix.resize(separator + 1), prefix += name;
    std::string result = prefix + "(";
    for (unsigned i = 0; i < types.size(); ++i) {
        if (i)
            result += ",";
        result += types[i];
    }
    return opaque_names(result + ")");
}

struct TypeSchema {
    Method identity;
    std::vector<std::string> fields, methods;
};
inline std::map<std::string, TypeSchema> dump_schema(const fs::path &dump) {
    std::map<std::string, TypeSchema> result;
    for (const auto &t : type_headers(dump))
        result[type_key(t.identity)].identity = t.identity;
    scan_fields(dump,
                [&](const Field &f) { result[type_key(f.identity)].fields.push_back(f.identity.signature); });
    scan(dump, [&](const Method &m) { result[type_key(m)].methods.push_back(m.signature); });
    return result;
}
std::string layout_key(const TypeSchema &type) {
    std::string shape =
        type.identity.image + "\n" + type.identity.space + "\n" + opaque_names(type.identity.type);
    for (const auto &field : type.fields)
        shape += "\nF:" + member_shape(field, false);
    for (const auto &method : type.methods)
        shape += "\nM:" + member_shape(method, true);
    return digest({shape.begin(), shape.end()});
}
void expand(Json &value, const std::map<std::string, const TypeSchema *> &layouts) {
    if (value.is_object() && value.contains("layout")) {
        const auto *type = layouts.at(value.at("layout").get<std::string>());
        if (!type)
            throw std::runtime_error("");
        value.erase("layout");
        value["image"] = type->identity.image;
        value["namespace"] = type->identity.space;
        value["type"] = type->identity.type;
        for (const auto *key : {"method_index", "field_index"}) {
            if (!value.contains(key))
                continue;
            const auto &members = key[0] == 'm' ? type->methods : type->fields;
            value["signature"] = members.at(value.at(key).get<std::size_t>());
            value.erase(key);
        }
    } else if (value.is_array() || value.is_object()) {
        for (auto &child : value)
            expand(child, layouts);
    }
}
Json read_roles(const fs::path &path) {
    std::ifstream input(path);
    if (!input)
        throw std::runtime_error("");
    std::vector<std::set<std::string>> keys;
    auto files = Json::parse(input, [&](int, Json::parse_event_t event, Json &value) {
        if (event == Json::parse_event_t::object_start)
            keys.emplace_back();
        else if (event == Json::parse_event_t::object_end)
            keys.pop_back();
        else if (event == Json::parse_event_t::key && !keys.back().insert(value.get<std::string>()).second)
            throw std::runtime_error("");
        return true;
    });
    if (!files.contains("layouts"))
        return files;

    const auto names = std::move(files.at("layouts"));
    files.erase("layouts");
    if (!names.is_object() || names.empty())
        throw std::runtime_error("");
    for (const auto &[name, hash] : names.items()) {
        const auto &key = hash.get_ref<const std::string &>();
        if (name.empty() || key.size() != 64 || key.find_first_not_of("0123456789abcdef") != std::string::npos)
            throw std::runtime_error("");
    }
    const auto resolve = [&](auto &self, Json &value) -> void {
        if (value.is_object() && value.contains("layout")) {
            auto &ref = value.at("layout");
            ref = names.at(ref.get<std::string>());
        } else if (value.is_array() || value.is_object()) {
            for (auto &child : value)
                self(self, child);
        }
    };
    resolve(resolve, files);
    return files;
}
int prepare(const fs::path &dump, const fs::path &layout, const fs::path &dir) {
    auto files = read_roles(layout);
    const auto types = dump_schema(dump);
    std::map<std::string, const TypeSchema *> layouts;
    for (const auto &[_, type] : types) {
        auto [entry, unique] = layouts.emplace(layout_key(type), &type);
        if (!unique)
            entry->second = nullptr;
    }
    expand(files, layouts);
    for (const auto *name :
         {"bindings.contracts.json", "fields.contracts.json", "hooks.contracts.json", "abi.contracts.json"})
        write(dir / name, files.at(name).dump(2) + "\n");
    return 0;
}
inline Method type_identity(const Json &j) {
    Method m;
    m.image = j.at("image");
    m.space = j.at("namespace");
    m.type = j.at("type");
    return m;
}
namespace enemy_reactions {
inline std::vector<std::string> parameters(const Method &m) {
    const auto start = m.signature.find('('), end = m.signature.rfind(')');
    if (start == std::string::npos || end <= start)
        return {};
    std::istringstream input(m.signature.substr(start + 1, end - start - 1));
    std::vector<std::string> result;
    for (std::string arg; std::getline(input, arg, ',');) {
        std::istringstream words(arg);
        std::string type, name, extra;
        if (!(words >> type >> name) || words >> extra)
            return {};
        result.push_back(type);
    }
    return result;
}

inline void validate_layout(const std::map<unsigned, std::string> &fields, const std::string &level) {
    const std::map<unsigned, std::string> expected{
        {0, level},           {4, level}, {8, "System.Single"}, {12, "System.Single"}, {16, "System.Single"},
        {20, "System.Single"}};
    if (fields != expected)
        throw std::runtime_error("");
}

inline bool reads_reaction(const mizuki_analysis::PeImage &image, unsigned entry, unsigned payload,
                           unsigned reaction) {
    mizuki_discovery::Decoder decoder;
    std::set<x86_reg> events{X86_REG_RDX};
    std::map<x86_reg, std::set<unsigned>> reads;
    const std::set<unsigned> required{0, 4, 12, 16, 20};
    for (auto pc = entry; pc - entry < 1024;) {
        const auto &ins = decoder.at(image, pc);
        if (ins.id == X86_INS_RET || ins.id == X86_INS_INT3 || ins.id == X86_INS_JMP || ins.id == X86_INS_UD2)
            break;
        pc += ins.size;
        if (ins.id == X86_INS_CALL) {
            for (auto reg :
                 {X86_REG_RAX, X86_REG_RCX, X86_REG_RDX, X86_REG_R8, X86_REG_R9, X86_REG_R10, X86_REG_R11}) {
                events.erase(reg);
                reads.erase(reg);
            }
        }
        const auto &x = ins.detail->x86;
        if (!x.op_count || x.operands[0].type != X86_OP_REG || !(x.operands[0].access & CS_AC_WRITE))
            continue;
        const auto dest = x.operands[0].reg;
        const bool copy_event = x.op_count == 2 && ins.id == X86_INS_MOV && x.operands[1].size == 8 &&
                                x.operands[1].type == X86_OP_REG && events.count(x.operands[1].reg);
        const bool load_payload = x.op_count == 2 && ins.id == X86_INS_MOV && x.operands[1].size == 8 &&
                                  x.operands[1].type == X86_OP_MEM &&
                                  x.operands[1].mem.index == X86_REG_INVALID &&
                                  events.count(x.operands[1].mem.base) && x.operands[1].mem.disp == payload;
        events.erase(dest);
        reads.erase(dest);
        if (copy_event)
            events.insert(dest);
        if (load_payload)
            reads.emplace(dest, std::set<unsigned>{});
        if (x.op_count != 2)
            continue;
        const auto &src = x.operands[1];
        if (src.type != X86_OP_MEM || src.mem.index != X86_REG_INVALID)
            continue;
        if ((ins.id != X86_INS_MOV && ins.id != X86_INS_MOVSS) || src.size != 4 || !reads.count(src.mem.base))
            continue;
        const auto offset = src.mem.disp - reaction;
        auto &seen = reads.at(src.mem.base);
        if (offset >= 0 && offset < 28 && required.count(offset))
            seen.insert(offset);
        if (seen == required)
            return true;
    }
    return false;
}
}

inline void discover_enemy_reactions(const fs::path &dump, const mizuki_analysis::PeImage &image,
                                     const fs::path &directory, Json &contract,
                                     std::map<std::string, unsigned> &offsets,
                                     std::map<std::string, std::string> &classes) {
    using namespace enemy_reactions;
    const auto hooks = read_json(directory / "hooks.contracts.json");
    const auto fields = read_json(directory / "fields.contracts.json");
    Method combat;
    for (const auto &h : hooks.at("hooks"))
        if (h.at("action") == "hit") {
            combat = from_json(h.at("method"));
            break;
        }
    const auto args = parameters(combat);
    std::string entity;
    for (const auto &f : fields.at("fields"))
        if (f.at("name") == "entity_kind")
            entity = declaring_name(f.at("field").at("type"));
    if (args.size() != 4 || args[0] != "System.UInt32" || args[2] != "System.Boolean" || entity.empty())
        throw std::runtime_error("");
    const auto attack = args[1], outgoing = args[3];
    const std::vector<std::string> writer_args{entity,           declaring_name(combat.type),
                                               "System.UInt32",  attack,
                                               "System.Boolean", "System.Single",
                                               "System.Boolean"};
    std::vector<Method> writers, handlers, dispatchers;
    std::map<unsigned, unsigned> uses;
    scan(dump, [&](const Method &m) {
        ++uses[m.rva];
        if (m.image != combat.image)
            return;
        if (m.type == combat.type && m.space == combat.space) {
            if (m.signature.rfind("protected System.Void ", 0) == 0 && parameters(m).size() == 1)
                handlers.push_back(m);
            if (m.signature.rfind("protected override System.Boolean ", 0) == 0 && parameters(m).size() == 1)
                dispatchers.push_back(m);
        }
        if (m.signature.rfind("public static System.Void ", 0) == 0 &&
            m.signature.find(attack) != std::string::npos && parameters(m) == writer_args)
            writers.push_back(m);
    });

    std::vector<Method> early, late;
    for (const auto &h : handlers)
        for (const auto &w : writers)
            if (mizuki_discovery::directly_calls(image, h.rva, w.rva))
                early.push_back(h);
    if (early.size() != 1)
        throw std::runtime_error("");
    const auto event = parameters(early.front()).front();
    for (const auto &d : dispatchers) {
        std::set<unsigned> calls;
        mizuki_discovery::visit_direct_calls(image, d.rva, false, [&](auto target) {
            calls.insert(target);
            return false;
        });
        bool sends = false;
        for (const auto &h : handlers)
            if (calls.count(h.rva) && parameters(h).front() == outgoing)
                sends = true;
        if (sends)
            for (const auto &h : handlers)
                if (calls.count(h.rva) && parameters(h).front() == event)
                    late.push_back(h);
    }
    if (late.size() != 1 || late.front().rva == early.front().rva)
        throw std::runtime_error("");
    const auto add = [&](const char *name, const Method &m) {
        if (uses.at(m.rva) != 1 || m.slot >= 0)
            throw std::runtime_error("");
        contract["bindings"].push_back(
            {{"name", name},
             {"hook", true},
             {"method",
              {{"image", m.image}, {"namespace", m.space}, {"type", m.type}, {"signature", m.signature}}}});
    };
    add("enemy_hit_prepare", early.front());
    add("enemy_hit_play", late.front());

    std::map<std::string, std::set<std::string>> members;
    std::ifstream in(dump);
    for (std::string line; std::getline(in, line);) {
        if (line.rfind("\tpublic const ", 0) != 0)
            continue;
        const auto end = line.find(';');
        if (end == std::string::npos)
            continue;
        constexpr auto prefix = sizeof("\tpublic const ") - 1;
        const auto split = line.find(' ', prefix);
        if (split < end)
            members[line.substr(prefix, split - prefix)].insert(line.substr(split + 1, end - split - 1));
    }
    std::set<std::string> levels, poise;
    for (const auto &[name, values] : members) {
        if (values.count("Mute = 0") && values.count("Shake = 1") && values.count("Light = 2") &&
            values.count("Heavy = 3") && values.count("Air = 4"))
            levels.insert(name);
        if (name.rfind(attack + ".", 0) == 0 && values.count("None = 0U") && values.count("OnlyShake = 1U") &&
            values.count("Break = 2U"))
            poise.insert(name);
    }
    if (levels.size() != 1 || poise.size() != 1)
        throw std::runtime_error("");
    std::map<unsigned, std::string> data;
    std::map<std::string, std::map<unsigned, std::string>> nested;
    std::vector<unsigned> payload;
    scan_fields(dump, [&](const Field &f) {
        if (f.is_static || f.identity.image != combat.image || f.identity.space != combat.space)
            return;
        const auto type = value_type(f.identity.signature);
        if (f.owner == event && type == attack && f.identity.type.rfind("public sealed class ", 0) == 0)
            payload.push_back(f.offset);
        if (f.owner == attack)
            data.emplace(f.offset, type);
        if (f.owner.rfind(attack + ".", 0) == 0 && f.identity.type.rfind("public struct ", 0) == 0)
            nested[f.owner].emplace(f.offset, type);
    });
    std::vector<unsigned> start;
    for (const auto &[offset, type] : data)
        if (poise.count(type))
            start.push_back(offset);
    if (payload.size() != 1 || payload.front() < 16 || start.size() != 1 || start.front() < 16)
        throw std::runtime_error("");
    const auto at = start.front();
    const auto next = data.upper_bound(at + 4);
    if (!data.count(at + 4) || next == data.end() || next->first < at + 28)
        throw std::runtime_error("");
    validate_layout(nested.at(data.at(at + 4)), *levels.begin());
    Method component;
    for (const auto &f : fields.at("fields"))
        if (f.at("name") == "component_owner")
            component = from_json(f.at("field"));
    std::vector<Method> listeners, parents, leaves, visual;
    scan(dump, [&](const Method &m) {
        if (m.image != combat.image || m.space != combat.space ||
            m.signature.find(event) == std::string::npos || parameters(m) != std::vector<std::string>{event})
            return;
        if (m.signature.rfind("public override System.Void ", 0) == 0)
            listeners.push_back(m);
        if (m.signature.rfind("protected System.Void ", 0) == 0)
            parents.push_back(m);
        if (m.signature.rfind("private System.Void ", 0) == 0)
            leaves.push_back(m);
    });
    const auto types = type_headers(dump);
    for (const auto &leaf : leaves) {
        if (!reads_reaction(image, leaf.rva, payload.front(), at))
            continue;
        if (!declaring_types(types, declaring_name(leaf.type)).count(type_key(component)))
            continue;
        for (const auto &parent : parents)
            if (parent.type == leaf.type && mizuki_discovery::directly_calls(image, parent.rva, leaf.rva))
                for (const auto &listener : listeners)
                    if (listener.type == leaf.type &&
                        mizuki_discovery::directly_calls(image, listener.rva, parent.rva))
                        visual.push_back(leaf);
    }
    if (visual.size() != 1)
        throw std::runtime_error("");
    add("enemy_hit_visual", visual.front());
    offsets["enemy_event_attack"] = payload.front();
    offsets["enemy_attack_reaction"] = at;
    classes["enemy_hit_event"] = short_name(event);
    classes["enemy_hit_payload"] = short_name(attack);
}

namespace mizuki_beyond_archive_discovery {

using Image = mizuki_analysis::PeImage;

unsigned find_literal_slot(const Json &literals, std::string_view value) {
    std::set<unsigned> slots;
    for (const auto &entry : literals) {
        if (entry.at("value").get_ref<const std::string &>() != value)
            continue;
        const auto &address = entry.at("address").get_ref<const std::string &>();
        std::size_t end{};
        const auto rva = std::stoull(address, &end, 16);
        if (end != address.size() || !rva || rva > UINT32_MAX)
            throw std::runtime_error("");
        slots.insert(static_cast<unsigned>(rva));
    }
    if (slots.size() != 1)
        throw std::runtime_error("");
    return *slots.begin();
}

std::map<unsigned, std::set<unsigned>> literal_reads(const Image &image, const std::set<unsigned> &slots) {
    std::map<unsigned, std::set<unsigned>> references;
    const auto pe = image.le(0x3c, 4);
    const auto count = image.le(pe + 6, 2);
    const auto sections = pe + 24 + image.le(pe + 20, 2);
    mizuki_discovery::Decoder decoder;
    for (std::uint64_t index = 0; index < count; ++index) {
        const auto section = sections + index * 40;
        if (!(image.le(section + 36, 4) & 0x20000000u))
            continue;
        const auto begin = image.le(section + 12, 4);
        const auto limit = begin + std::min(image.le(section + 8, 4), image.le(section + 16, 4));
        for (auto offset = begin; offset + 7 <= limit; ++offset) {
            const auto *bytes = image.mapped.data() + offset;

            if ((bytes[0] & 0xf8) != 0x48 || (bytes[1] != 0x8b && bytes[1] != 0x8d) || (bytes[2] & 0xc7) != 5)
                continue;
            std::int32_t displacement;
            std::memcpy(&displacement, bytes + 3, sizeof displacement);
            const auto target = static_cast<std::int64_t>(offset + 7) + displacement;
            if (target <= 0 || target > UINT32_MAX || !slots.count(target))
                continue;
            const auto &instruction = decoder.at(image, offset);
            const auto &operands = instruction.detail->x86;
            if (operands.op_count == 2 && operands.operands[1].type == X86_OP_MEM &&
                operands.operands[1].mem.base == X86_REG_RIP)
                references[static_cast<unsigned>(target)].insert(static_cast<unsigned>(offset));
        }
    }
    return references;
}

Method unique_method(const std::vector<Method> &candidates, std::string_view role) {
    if (candidates.size() != 1)
        throw std::runtime_error("");
    return candidates.front();
}

unsigned containing_function(const Image &image, unsigned reference) {

    constexpr unsigned exception_directory = 3;
    constexpr unsigned directory_offset = 112 + exception_directory * 8;
    constexpr unsigned entry_size = 12;
    const auto pe = image.le(0x3c, 4);
    const auto optional_header = pe + 24;
    if (image.le(pe + 20, 2) < directory_offset + 8 ||
        image.le(optional_header + 108, 4) <= exception_directory)
        throw std::runtime_error("");
    const auto start = image.le(optional_header + directory_offset, 4);
    const auto size = image.le(optional_header + directory_offset + 4, 4);
    if (start == 0 || start > image.mapped.size() || size > image.mapped.size() - start ||
        size % entry_size != 0)
        throw std::runtime_error("");
    auto field = [&](std::uint64_t index, unsigned offset) {
        const auto *raw = image.mapped.data() + start + index * entry_size + offset;
        return unsigned(raw[0]) | (unsigned(raw[1]) << 8) | (unsigned(raw[2]) << 16) |
               (unsigned(raw[3]) << 24);
    };
    std::uint64_t first = 0, last = size / entry_size;
    while (first < last) {
        const auto mid = first + (last - first) / 2;
        if (field(mid, 0) <= reference)
            first = mid + 1;
        else
            last = mid;
    }
    if (first == 0 || reference >= field(first - 1, 4))
        throw std::runtime_error("");
    return field(first - 1, 0);
}

struct Instruction {
    unsigned rva, size, id;
    cs_x86 operands;
};

std::vector<Instruction> linear_prefix(const Image &image, unsigned first, unsigned limit) {
    mizuki_discovery::Decoder decoder;
    std::vector<Instruction> sequence;
    for (auto at = first; at < limit;) {
        const auto &ins = decoder.at(image, at);
        if (ins.id == X86_INS_RET || ins.id == X86_INS_INT3 || ins.id == X86_INS_JMP)
            break;
        sequence.push_back({at, ins.size, ins.id, ins.detail->x86});
        at += ins.size;
    }
    return sequence;
}

bool memory_operand(const cs_x86_op &op, x86_reg base, unsigned width) {
    return op.type == X86_OP_MEM && op.mem.base == base && !op.mem.index && op.size == width;
}

bool register_operand(const cs_x86_op &op, x86_reg reg) { return op.type == X86_OP_REG && op.reg == reg; }

bool rip_pointer_to(const Instruction &ins, x86_reg reg) {
    const auto &op = ins.operands;
    return ins.id == X86_INS_MOV && op.op_count == 2 && register_operand(op.operands[0], reg) &&
           memory_operand(op.operands[1], X86_REG_RIP, 8);
}

unsigned rip_slot(const Image &image, const Instruction &ins) {
    const auto at = std::int64_t(ins.rva) + ins.size + ins.operands.operands[1].mem.disp;
    if (at <= 0 || std::uint64_t(at) + 8 > image.mapped.size())
        throw std::runtime_error("");
    return static_cast<unsigned>(at);
}

unsigned call_target(const Instruction &ins) {
    const auto &op = ins.operands;
    if (ins.id != X86_INS_CALL || op.op_count != 1 || op.operands[0].type != X86_OP_IMM ||
        op.operands[0].imm <= 0 || op.operands[0].imm > UINT32_MAX)
        return 0;
    return static_cast<unsigned>(op.operands[0].imm);
}

struct BuilderAllocation {
    unsigned class_slot, allocate, witness;
};

BuilderAllocation discover_allocator(const Image &image, const std::vector<Instruction> &code,
                                     unsigned constructor) {
    std::vector<BuilderAllocation> candidates;
    for (std::size_t n = 4; n < code.size(); ++n) {
        if (call_target(code[n]) != constructor || !rip_pointer_to(code[n - 4], X86_REG_RCX))
            continue;
        const auto allocate = call_target(code[n - 3]);
        const auto &save = code[n - 2];
        const auto &load = code[n - 1];
        if (!allocate || save.id != X86_INS_MOV || load.id != X86_INS_MOV || save.operands.op_count != 2 ||
            load.operands.op_count != 2)
            continue;
        const auto &stack = save.operands.operands[0];
        const auto &receiver = load.operands.operands[1];
        if (stack.type != X86_OP_MEM || (stack.mem.base != X86_REG_RBP && stack.mem.base != X86_REG_RSP) ||
            !memory_operand(stack, stack.mem.base, 8) ||
            !register_operand(save.operands.operands[1], X86_REG_RAX) ||
            !register_operand(load.operands.operands[0], X86_REG_RCX) ||
            !memory_operand(receiver, stack.mem.base, 8) || stack.mem.disp != receiver.mem.disp)
            continue;
        candidates.push_back({rip_slot(image, code[n - 4]), allocate, code[n - 4].rva});
    }
    if (candidates.size() != 1)
        throw std::runtime_error("");
    return candidates.front();
}

struct EditorStorage {
    unsigned global_slot, manager_field;
};

EditorStorage discover_editor_storage(const Image &image, unsigned entry, unsigned reference) {
    const auto code = linear_prefix(image, entry, reference);
    std::set<std::pair<unsigned, unsigned>> candidates;
    for (std::size_t i = 1; i + 1 < code.size(); ++i) {
        const auto &compare = code[i];
        const auto &branch = code[i + 1];
        const auto &left = compare.operands.operands[0];
        const auto &right = compare.operands.operands[1];
        if (compare.id != X86_INS_CMP || compare.operands.op_count != 2 || left.type != X86_OP_MEM ||
            !memory_operand(left, left.mem.base, 8) || left.mem.disp <= 0 || left.mem.disp > UINT32_MAX ||
            right.type != X86_OP_IMM || right.imm != 0 || branch.id != X86_INS_JNE ||
            branch.operands.op_count != 1 || branch.operands.operands[0].type != X86_OP_IMM ||
            branch.operands.operands[0].imm <= reference)
            continue;
        for (auto n = i; n-- > 0;) {
            if (rip_pointer_to(code[n], left.mem.base)) {
                candidates.emplace(rip_slot(image, code[n]), static_cast<unsigned>(left.mem.disp));
                break;
            }
        }
    }
    if (candidates.size() != 1)
        throw std::runtime_error("");
    const auto [global, field] = *candidates.begin();
    return {global, field};
}

unsigned discover_stage_manager(const Image &image, const std::vector<Instruction> &code, unsigned getter,
                                unsigned global_slot) {
    std::set<unsigned> fields;
    for (std::size_t i = 3; i < code.size(); ++i) {
        if (call_target(code[i]) != getter)
            continue;
        const auto &load = code[i - 3];
        const auto &test = code[i - 2];
        const auto &branch = code[i - 1];
        if (load.id != X86_INS_MOV || load.operands.op_count != 2 ||
            !register_operand(load.operands.operands[0], X86_REG_RCX) || test.id != X86_INS_TEST ||
            test.operands.op_count != 2 || !register_operand(test.operands.operands[0], X86_REG_RCX) ||
            !register_operand(test.operands.operands[1], X86_REG_RCX) || branch.id != X86_INS_JE)
            continue;
        const auto &manager = load.operands.operands[1];
        if (manager.type != X86_OP_MEM || !memory_operand(manager, manager.mem.base, 8) ||
            manager.mem.disp <= 0 || manager.mem.disp > UINT32_MAX)
            continue;
        for (auto n = i - 3; n-- > 0;) {
            if (!rip_pointer_to(code[n], manager.mem.base))
                continue;
            if (rip_slot(image, code[n]) == global_slot)
                fields.insert(static_cast<unsigned>(manager.mem.disp));
            break;
        }
    }
    if (fields.size() != 1)
        throw std::runtime_error("");
    return *fields.begin();
}

struct MetadataInitialization {
    unsigned entry, token;
};

MetadataInitialization discover_builder_metadata(const Image &image, unsigned owner,
                                                 const std::vector<Instruction> &code) {
    mizuki_discovery::Decoder decoder;
    std::set<std::pair<unsigned, unsigned>> candidates;
    for (std::size_t i = 1; i < code.size(); ++i) {
        const auto &compare = code[i - 1];
        const auto &branch = code[i];
        const auto &flag = compare.operands.operands[0];
        const auto &zero = compare.operands.operands[1];
        if (compare.id != X86_INS_CMP || compare.operands.op_count != 2 ||
            !memory_operand(flag, X86_REG_RIP, 1) || zero.type != X86_OP_IMM || zero.imm != 0 ||
            branch.id != X86_INS_JE || branch.operands.op_count != 1 ||
            branch.operands.operands[0].type != X86_OP_IMM)
            continue;
        const auto cold = branch.operands.operands[0].imm;
        if (cold <= 0 || cold > UINT32_MAX || containing_function(image, cold) != owner)
            continue;
        const auto &token = decoder.at(image, cold);
        const auto arg = token.detail->x86;
        const auto next = token.address + token.size;
        if (token.id != X86_INS_MOV || arg.op_count != 2 || !register_operand(arg.operands[0], X86_REG_ECX) ||
            arg.operands[1].type != X86_OP_IMM || arg.operands[1].imm <= 0 ||
            arg.operands[1].imm > UINT32_MAX)
            continue;
        const auto &call = decoder.at(image, next);
        const auto target = call_target({unsigned(call.address), call.size, call.id, call.detail->x86});
        const auto &mark = decoder.at(image, call.address + call.size);
        const auto operands = mark.detail->x86;
        if (!target || mark.id != X86_INS_MOV || operands.op_count != 2 ||
            !memory_operand(operands.operands[0], X86_REG_RIP, 1) ||
            operands.operands[1].type != X86_OP_IMM || operands.operands[1].imm != 1)
            continue;
        const auto flag_address = std::int64_t(compare.rva) + compare.size + flag.mem.disp;
        if (std::int64_t(mark.address) + mark.size + operands.operands[0].mem.disp != flag_address)
            continue;
        const auto &resume = decoder.at(image, mark.address + mark.size);
        const auto &destination = resume.detail->x86;
        if (resume.id == X86_INS_JMP && destination.op_count == 1 &&
            destination.operands[0].type == X86_OP_IMM &&
            destination.operands[0].imm == branch.rva + branch.size)
            candidates.emplace(target, static_cast<unsigned>(arg.operands[1].imm));
    }
    if (candidates.size() != 1)
        throw std::runtime_error("");
    const auto [entry, token] = *candidates.begin();
    return {entry, token};
}

std::uint64_t discover_builder_argument(const std::vector<Instruction> &code, unsigned builder) {
    std::vector<std::uint64_t> values;
    for (std::size_t i = 1; i < code.size(); ++i) {
        if (call_target(code[i]) != builder)
            continue;
        const auto &preceding = code[i - 1];
        const auto &op = preceding.operands;
        if (op.op_count != 2)
            continue;
        if (preceding.id == X86_INS_XOR && register_operand(op.operands[0], X86_REG_EDX) &&
            register_operand(op.operands[1], X86_REG_EDX)) {
            values.push_back(0);
        } else if (preceding.id == X86_INS_MOV && register_operand(op.operands[0], X86_REG_EDX) &&
                   op.operands[1].type == X86_OP_IMM && op.operands[1].imm >= 0 &&
                   op.operands[1].imm <= UINT32_MAX) {
            values.push_back(static_cast<std::uint64_t>(op.operands[1].imm));
        }
    }
    if (values.size() != 1)
        throw std::runtime_error("");
    return values.front();
}

std::string arguments(const Method &method) {
    const auto shape = member_shape(method.signature, true);
    const auto start = shape.find('(');
    return start == std::string::npos ? std::string{} : shape.substr(start);
}

Json guarded_entry(const Image &binary, unsigned rva) {
    if (!mizuki_discovery::executable(binary, rva, 16))
        throw std::runtime_error("");
    return {
        {"rva", rva},
        {"guard", std::vector<std::uint8_t>(binary.mapped.begin() + rva, binary.mapped.begin() + rva + 16)}};
}

Json describe(const Image &binary, const Method &method) {
    auto result = guarded_entry(binary, method.rva);
    result.update(Json{{"image", method.image},
                       {"namespace", method.space},
                       {"type", method.type},
                       {"signature", method.signature}});
    return result;
}

struct PackageCall {
    unsigned manager_field;
    unsigned argument;
};

Json discover_archive_identifiers(const Image &image, const fs::path &dump, std::string_view wrapper) {
    std::map<unsigned, std::string> fields;
    scan_fields(dump, [&](const Field &field) {
        if (field.owner != wrapper || field.is_static)
            return;
        const auto type = value_type(field.identity.signature);
        if (type == "System.UInt64" || type == "System.UInt32")
            fields.emplace(field.offset, type);
    });
    if (fields.size() != 2)
        throw std::runtime_error("");
    std::vector<Json> candidates;
    scan(dump, [&](const Method &method) {
        if (!method.rva || method.signature.rfind("public override System.Void ", 0) != 0 ||
            declaring_name(method.type) != wrapper)
            return;
        const auto code = linear_prefix(image, method.rva, method.rva + 1024);
        Json tags = Json::object();
        for (std::size_t i = 2; i < code.size(); ++i) {
            const auto &field = code[i].operands;
            const auto &tag = code[i - 2].operands;
            if (code[i].id != X86_INS_MOV || field.op_count != 2 || field.operands[1].type != X86_OP_MEM ||
                code[i - 2].id != X86_INS_MOV || tag.op_count != 2 || !call_target(code[i - 1]) ||
                !register_operand(tag.operands[0], X86_REG_DL) || tag.operands[1].type != X86_OP_IMM ||
                tag.operands[1].imm <= 0 || tag.operands[1].imm >= 128 || tag.operands[1].imm % 8 != 0)
                continue;
            const auto match = fields.find(static_cast<unsigned>(field.operands[1].mem.disp));
            if (match == fields.end())
                continue;
            const bool guid = match->second == "System.UInt64";
            if (!register_operand(field.operands[0], guid ? X86_REG_RDX : X86_REG_EDX) ||
                field.operands[1].size != (guid ? 8 : 4))
                continue;
            tags[guid ? "guid_tag" : "revision_tag"] = tag.operands[1].imm / 8;
        }
        if (tags.size() == 2)
            candidates.push_back(std::move(tags));
    });
    if (candidates.size() != 1 || candidates.front().at("guid_tag") == candidates.front().at("revision_tag"))
        throw std::runtime_error("");
    return candidates.front();
}

PackageCall discover_package_call(const Image &image, const std::vector<Instruction> &code, unsigned callee,
                                  unsigned global_slot, x86_reg argument_register) {
    std::vector<PackageCall> matches;
    for (std::size_t i = 1; i < code.size(); ++i) {
        if (call_target(code[i]) != callee)
            continue;
        unsigned argument = 0;
        bool has_argument = false;
        for (std::size_t j = i; j-- > 0;) {
            const auto &instruction = code[j];
            if (instruction.id == X86_INS_CALL)
                break;
            const auto &op = instruction.operands;
            if (instruction.id == X86_INS_MOV && op.op_count == 2 &&
                register_operand(op.operands[0], argument_register) && op.operands[1].type == X86_OP_IMM &&
                op.operands[1].imm >= 0 && op.operands[1].imm <= UINT32_MAX) {
                argument = static_cast<unsigned>(op.operands[1].imm);
                has_argument = true;
            }
            if (j == 0 || instruction.id != X86_INS_MOV || op.op_count != 2 ||
                !register_operand(op.operands[0], X86_REG_RCX) ||
                !memory_operand(op.operands[1], X86_REG_RAX, 8) || op.operands[1].mem.disp <= 0 ||
                op.operands[1].mem.disp > UINT32_MAX)
                continue;
            if (has_argument && rip_pointer_to(code[j - 1], X86_REG_RAX) &&
                rip_slot(image, code[j - 1]) == global_slot)
                matches.push_back({static_cast<unsigned>(op.operands[1].mem.disp), argument});
            break;
        }
    }
    if (matches.size() != 1)
        throw std::runtime_error("");
    return matches.front();
}

int discover(const fs::path &dump, const fs::path &executable, const fs::path &literal_path,
             const fs::path &output) {
    const Image binary(executable);
    const auto literals = read_json(literal_path);
    const auto init_slot =
        find_literal_slot(literals, "BeyondCloudUploadTask Init: Compress edit data failed");
    const auto decode_slot =
        find_literal_slot(literals, "BeyondLevelDataDownloadTask decompress with header fail");
    const auto editor_slot = find_literal_slot(literals, "Beyond Save Operation can only do in editor scene");
    const auto refs = literal_reads(binary, {init_slot, decode_slot, editor_slot});

    std::map<unsigned, std::set<unsigned>> anchors;
    std::map<unsigned, std::vector<Method>> methods;
    for (auto slot : {init_slot, decode_slot, editor_slot}) {
        const auto matches = refs.find(slot);
        if (matches == refs.end())
            throw std::runtime_error("");
        for (auto reference : matches->second) {
            const auto entry = containing_function(binary, reference);
            anchors[slot].insert(entry);
            methods.try_emplace(entry);
        }
    }
    scan(dump, [&](const Method &method) {
        const auto entry = methods.find(method.rva);
        if (entry != methods.end())
            entry->second.push_back(method);
    });

    std::vector<Method> initializers, decoders;
    std::string wrapper;
    const std::regex consumer(
        R"(private System\.Void [^(]+\(System\.Byte\[\] [^,]+, System\.Int32 [^,]+, out ([^ ]+) [^,]+, out [^ ]+ [^)]+\))");
    auto references_for = [&](unsigned slot, auto visit) {
        for (auto entry : anchors.at(slot))
            for (const auto &method : methods.at(entry))
                visit(method);
    };
    references_for(init_slot, [&](const Method &method) {
        if (method.signature.rfind("public System.Boolean ", 0) == 0 && arguments(method) == "()")
            initializers.push_back(method);
    });
    references_for(decode_slot, [&](const Method &method) {
        std::smatch match;
        if (!std::regex_match(method.signature, match, consumer))
            return;
        wrapper = match[1];
        decoders.push_back(method);
    });
    const auto initializer = unique_method(initializers, "cloud archive initializer");
    const auto decoder = unique_method(decoders, "cloud archive decoder");
    if (refs.at(editor_slot).size() != 1)
        throw std::runtime_error("");
    const auto editor_reference = *refs.at(editor_slot).begin();
    const auto editor =
        discover_editor_storage(binary, containing_function(binary, editor_reference), editor_reference);
    const auto ancestors = declaring_types(type_headers(dump), wrapper);
    std::set<std::string> serializer_arguments;
    for (const auto &identity : ancestors) {
        const auto name = declaring_name(identity.substr(identity.rfind('\n') + 1));
        Method signature_probe;
        signature_probe.signature = "f(" + name + " value)";
        serializer_arguments.insert(arguments(signature_probe));
    }
    std::set<unsigned> calls;
    mizuki_discovery::visit_direct_calls(binary, initializer.rva, false, [&](std::int64_t target) {
        if (target > 0 && target <= UINT32_MAX)
            calls.insert(static_cast<unsigned>(target));
        return false;
    });
    std::vector<Method> builders, constructors, serializers, compressors, stage_getters, upload_calls;
    scan(dump, [&](const Method &method) {
        if (method.image != initializer.image || !calls.count(method.rva))
            return;
        upload_calls.push_back(method);
        const auto result = value_type(method.signature);
        const auto params = arguments(method);
        if (result == wrapper && method.signature.rfind("public ", 0) == 0 && params == "(System.UInt64)")
            builders.push_back(method);
        if (method.signature == "public " + declaring_name(method.type) + "()")
            constructors.push_back(method);
        if (result == "System.Byte[]" && method.signature.rfind("public static ", 0) == 0 &&
            serializer_arguments.count(params))
            serializers.push_back(method);
        if (method.signature.rfind("public static System.Boolean ", 0) == 0 &&
            params == "(System.Byte[],out System.Byte[],out System.Int32,System.Boolean,"
                      "UnityEngine.Utilities.CompressionType,UnityEngine.Utilities.CompressionLevel)")
            compressors.push_back(method);
        if (method.signature.rfind("public System.UInt32 ", 0) == 0 && params == "()")
            stage_getters.push_back(method);
    });
    const auto builder = unique_method(builders, "cloud archive builder");
    constructors.erase(
        std::remove_if(constructors.begin(), constructors.end(),
                       [&](const Method &method) { return type_key(method) != type_key(builder); }),
        constructors.end());
    const auto constructor = unique_method(constructors, "archive builder constructor");
    const auto stage = unique_method(stage_getters, "current archive slot getter");
    const auto setup = linear_prefix(binary, initializer.rva, initializer.rva + 4096);
    const auto allocation = discover_allocator(binary, setup, constructor.rva);
    const auto creation_field = discover_stage_manager(binary, setup, stage.rva, editor.global_slot);
    const auto metadata = discover_builder_metadata(binary, initializer.rva, setup);
    std::vector<Method> package_builders, package_preparers, package_serializers;
    for (const auto &method : upload_calls) {
        if (method.signature.rfind("public ", 0) != 0 || method.signature.rfind("public static ", 0) == 0 ||
            method.signature.find("[Optional] System.Boolean ") == std::string::npos)
            continue;
        const auto result = value_type(method.signature);
        if (result == "System.Byte[]" || result == "System.Boolean" || result == "System.Void")
            continue;
        const auto parents = declaring_types(type_headers(dump), result);
        if (std::none_of(parents.begin(), parents.end(), [&](const std::string &parent) {
                Method declaration;
                declaration.signature =
                    "f(" + declaring_name(parent.substr(parent.rfind('\n') + 1)) + " value)";
                return serializer_arguments.count(arguments(declaration));
            }))
            continue;
        package_builders.push_back(method);
    }
    const auto package_builder = unique_method(package_builders, "native runtime package builder");
    const auto package_type = value_type(package_builder.signature);
    for (const auto &method : upload_calls) {
        if (type_key(method) != type_key(package_builder))
            continue;
        const auto params = arguments(method);
        if (value_type(method.signature) == "System.Void" && params.find(',') == std::string::npos &&
            method.signature.find("(" + package_type + " ") != std::string::npos)
            package_preparers.push_back(method);
        if (value_type(method.signature) == "System.Byte[]" && params.find(',') != std::string::npos &&
            std::any_of(serializer_arguments.begin(), serializer_arguments.end(),
                        [&](const std::string &arg) {
                            const auto suffix = "," + arg.substr(1);
                            return params.size() >= suffix.size() &&
                                   params.compare(params.size() - suffix.size(), suffix.size(), suffix) == 0;
                        }))
            package_serializers.push_back(method);
    }
    const auto package_prepare = unique_method(package_preparers, "native runtime package preparation");
    const auto package_serialize = unique_method(package_serializers, "native runtime container serializer");
    const auto build_call =
        discover_package_call(binary, setup, package_builder.rva, editor.global_slot, X86_REG_DL);
    const auto serialize_call =
        discover_package_call(binary, setup, package_serialize.rva, editor.global_slot, X86_REG_EDX);
    if (build_call.manager_field != serialize_call.manager_field || build_call.argument > 1)
        throw std::runtime_error("");

    const Json profile{
        {"schema", "mizuki.beyond-archive-bindings/2"},
        {"executable_sha256", digest(binary.raw)},
        {"archive_wrapper_type", wrapper},
        {"publication", discover_archive_identifiers(binary, dump, wrapper)},
        {"playback",
         {{"package_class", package_type},
          {"manager_class", declaring_name(package_builder.type)},
          {"manager_field", build_call.manager_field},
          {"builder_argument", build_call.argument},
          {"serializer_argument", serialize_call.argument},
          {"build", describe(binary, package_builder)},
          {"prepare", describe(binary, package_prepare)},
          {"serialize", describe(binary, package_serialize)}}},
        {"runtime",
         {{"global_slot", editor.global_slot},
          {"editor_manager_field", editor.manager_field},
          {"stage_manager_field", creation_field},
          {"builder_class_slot", allocation.class_slot},
          {"builder_class", declaring_name(builder.type)},
          {"stage_manager_class", declaring_name(stage.type)},
          {"metadata_token", metadata.token},
          {"builder_argument", discover_builder_argument(setup, builder.rva)},
          {"allocation_witness", guarded_entry(binary, allocation.witness)}}},
        {"bindings",
         {{"initialize_upload", describe(binary, initializer)},
          {"load_builder_metadata", guarded_entry(binary, metadata.entry)},
          {"decode_archive", describe(binary, decoder)},
          {"allocate_builder", guarded_entry(binary, allocation.allocate)},
          {"construct_builder", describe(binary, constructor)},
          {"current_stage", describe(binary, stage)},
          {"build_archive", describe(binary, builder)},
          {"serialize_archive", describe(binary, unique_method(serializers, "archive serializer"))},
          {"compress_archive", describe(binary, unique_method(compressors, "archive compressor"))}}}};
    write(output, profile.dump(2) + "\n");

    return 0;
}
}

namespace mizuki_shop_discovery {
int discover(const fs::path &dump, const fs::path &executable, const fs::path &literal_path,
             const fs::path &output) {
    using namespace mizuki_beyond_archive_discovery;
    const Image image(executable);
    const auto literals = read_json(literal_path);
    const auto request = find_literal_slot(literals, "login_get_product_list");
    const auto failure = find_literal_slot(literals, "[SDK] OnGetProductListResponse Fail: ");
    const auto empty = find_literal_slot(literals, "OnGetProductListResponse data is null");
    const auto refs = literal_reads(image, {request, failure, empty});
    std::map<unsigned, std::set<unsigned>> entries;
    for (auto slot : {request, failure, empty})
        for (auto ref : refs.at(slot))
            entries[slot].insert(containing_function(image, ref));
    std::vector<Method> requests, responses, strings, invokes;
    scan(dump, [&](const Method &m) {
        if (!m.rva)
            return;
        if (m.space == "MiHoYo.SDK" && m.signature.rfind("public override System.Void Invoke(", 0) == 0 &&
            declaring_name(m.type) == "MiHoYoSDK" &&
            m.signature.find("System.Action<System.String>") != std::string::npos &&
            std::count(m.signature.begin(), m.signature.end(), char(44)) == 2)
            invokes.push_back(m);
        if (m.space == "System.Runtime.InteropServices" &&
            m.signature.rfind("public static System.String PtrToStringAnsi(", 0) == 0 &&
            declaring_name(m.type) == "Marshal" && arguments(m) == "(System.IntPtr)")
            strings.push_back(m);
        if (!entries[request].count(m.rva) && !entries[failure].count(m.rva))
            return;

        if (m.type.find(": MoleMole.GlobalManager") == std::string::npos ||
            m.signature.find(" static ") != std::string::npos || value_type(m.signature) != "System.Void")
            return;
        if (entries[request].count(m.rva) && arguments(m) == "()")
            requests.push_back(m);
        if (entries[failure].count(m.rva) && entries[empty].count(m.rva) && arguments(m) == "(System.String)")
            responses.push_back(m);
    });
    const auto get = unique_method(requests, "shop request");
    const auto receive = unique_method(responses, "shop receiver");
    const auto convert = unique_method(strings, "shop catalog string");
    if (type_key(get) != type_key(receive) || get.rva == receive.rva)
        throw std::runtime_error("");
    auto invoke = unique_method(invokes, "shop SDK dispatch");
    std::set<unsigned> dictionaries;
    scan_fields(dump, [&](const Field &f) {
        if (!f.is_static && type_key(f.identity) == type_key(get) &&
            value_type(f.identity.signature) ==
                "System.Collections.Generic.Dictionary<System.String, System.String>")
            dictionaries.insert(f.offset);
    });

    std::set<unsigned> populated;
    mizuki_discovery::Decoder decoder;
    unsigned pc = receive.rva;
    for (unsigned i = 0; i < 2048 && mizuki_discovery::executable(image, pc, 16); ++i) {
        const auto &ins = decoder.at(image, pc);
        if (ins.id == X86_INS_INT3 || ins.id == X86_INS_RET)
            break;
        const auto &x = ins.detail->x86;
        if (ins.id == X86_INS_MOV && x.op_count == 2 && x.operands[1].type == X86_OP_MEM &&
            x.operands[1].size == 8 && x.operands[1].mem.base != X86_REG_RSP &&
            x.operands[1].mem.base != X86_REG_RBP && x.operands[1].mem.base != X86_REG_RIP &&
            dictionaries.count(x.operands[1].mem.disp))
            populated.insert(x.operands[1].mem.disp);
        pc += ins.size;
    }
    std::map<unsigned, Method> prices;
    scan(dump, [&](const Method &m) {
        if (type_key(m) != type_key(get) || m.signature.rfind("public System.String ", 0) != 0 ||
            arguments(m) != "(System.String)")
            return;
        std::set<unsigned> reads;
        std::vector<mizuki_discovery::AccessFact> facts;
        try {
            facts = mizuki_discovery::native_accesses(image, m.rva);
        } catch (const mizuki_discovery::UnboundedAccessor &) {

            return;
        }
        for (const auto &fact : facts)
            if (fact.path.root == 0 && fact.path.offsets.size() == 1 && fact.size == 8 &&
                populated.count(fact.path.offsets.front()))
                reads.insert(fact.path.offsets.front());
        if (reads.size() == 1) {

            if (!prices.emplace(*reads.begin(), m).second)
                throw std::runtime_error("");
        }
    });
    if (prices.size() != 2)
        throw std::runtime_error("");
    std::ostringstream out;
    out << "#pragma once\nnamespace mizuki_runtime::shop {\n"
        << "inline constexpr char image_sha256[]=\"" << digest(image.raw) << "\";\n";
    auto emit = [&](const char *name, const Method &m) {
        if (!mizuki_discovery::executable(image, m.rva, 16))
            throw std::runtime_error("");
        out << "inline constexpr Binding " << name << "{0x" << std::hex << m.rva << ",{";
        for (unsigned i = 0; i < 16; ++i)
            out << (i ? "," : "") << "0x" << unsigned(image.mapped.at(m.rva + i));
        out << "}};\n";
    };
    emit("invoke", invoke);
    emit("price", prices.begin()->second);
    emit("currency", prices.rbegin()->second);
    emit("request", get);
    emit("receive", receive);
    emit("make_string", convert);
    write(output, out.str() + "}\n");
    return 0;
}
}
std::string checked_action(const std::string &action) {
    static const std::set<std::string> supported{
        "hit",         "hit_secondary", "hit_short",           "move_pair",      "move_mode",
        "move_jump",   "move_kind",     "move_triple",         "move_flag",      "move_nullable",
        "move_target", "move_blend",    "move_pair_secondary", "move_kind_pair", "move_target_secondary"};
    if (!supported.count(action))
        throw std::runtime_error("");
    return action;
}
int hook_contracts(fs::path::value_type **argv) {
    const auto types = type_headers(argv[2]);
    mizuki_analysis::PeImage image(argv[3]);
    const auto contract = read_json(argv[4]);
    if (contract.at("schema") != "mizuki.virtual-hooks/1")
        throw std::runtime_error("");
    std::set<std::string> requested;
    for (const auto &r : contract.at("hooks"))
        requested.insert(key(from_json(r.at("method"))));
    std::map<std::string, std::vector<Method>> found;
    std::map<std::pair<std::string, int>, std::vector<Method>> virtuals;
    scan(argv[2], [&](const Method &m) {
        if (requested.count(key(m)))
            found[key(m)].push_back(m);
        if (m.slot >= 0)
            virtuals[{type_key(m), m.slot}].push_back(m);
    });
    std::map<std::string, std::vector<const TypeHeader *>> qualified;
    for (const auto &t : types) {
        qualified[t.identity.image + "\n" + t.identity.space + "\n" + t.owner].push_back(&t);
    }
    std::map<std::string, std::vector<std::string>> ancestry;
    for (const auto &t : types) {
        std::set<std::string> visited;
        const TypeHeader *at = &t;
        auto &lineage = ancestry[type_key(t.identity)];
        while (at && visited.insert(type_key(at->identity)).second) {
            lineage.push_back(type_key(at->identity));
            if (at->base.empty())
                break;
            auto parents = qualified[at->identity.image + "\n" + at->identity.space + "\n" + at->base];
            if (parents.empty())
                parents = qualified[at->identity.image + "\n\n" + at->base];
            if (parents.empty()) {
                const auto dot = at->base.rfind('.');
                if (dot != std::string::npos)
                    parents = qualified[at->identity.image + "\n" + at->base.substr(0, dot) + "\n" +
                                        at->base.substr(dot + 1)];
            }
            at = parents.size() == 1 ? parents[0] : nullptr;
        }
    }
    struct ResolvedHook {
        Method receiver, method;
        std::string action;
    };
    std::map<std::pair<std::string, std::string>, ResolvedHook> resolved;
    auto call_shape = [](const Method &m) {
        const auto shape = member_shape(m.signature, true);
        const auto begin = shape.find('(');
        return value_type(m.signature) + shape.substr(begin);
    };
    for (const auto &r : contract.at("hooks")) {
        const auto action = checked_action(r.at("action"));
        const auto &v = found[key(from_json(r.at("method")))];
        if (v.size() != 1)
            throw std::runtime_error("");
        const auto &anchor = v[0];
        const auto source_receiver = type_identity(r.at("receiver"));
        if (!ancestry.count(type_key(source_receiver)))
            throw std::runtime_error("");
        if (anchor.slot < 0) {
            if ((action != "hit" && action != "hit_secondary" && action != "hit_short") ||
                anchor.signature.rfind("protected System.Void ", 0) != 0 ||
                !mizuki_discovery::executable(image, anchor.rva, 16))
                throw std::runtime_error("");
            const auto &lineage = ancestry.at(type_key(source_receiver));
            if (std::find(lineage.begin(), lineage.end(), type_key(anchor)) == lineage.end())
                throw std::runtime_error("");
        }
        for (const auto &t : types) {
            const auto &lineage = ancestry[type_key(t.identity)];
            if (std::find(lineage.begin(), lineage.end(), type_key(anchor)) == lineage.end())
                continue;
            Method selected = anchor;
            for (const auto &parent : lineage) {
                const auto candidates = virtuals.find({parent, anchor.slot});
                if (candidates != virtuals.end()) {
                    if (candidates->second.size() != 1)
                        throw std::runtime_error("");
                    selected = candidates->second[0];
                    break;
                }
                if (parent == type_key(anchor))
                    break;
            }
            if (call_shape(selected) != call_shape(anchor))
                throw std::runtime_error("");
            if (!mizuki_discovery::executable(image, selected.rva, 16))
                throw std::runtime_error("");
            const auto id = std::make_pair(type_key(t.identity), action);
            auto old = resolved.find(id);
            if (old != resolved.end() &&
                (old->second.method.rva != selected.rva || old->second.method.slot != selected.slot))
                throw std::runtime_error("");
            resolved[id] = {t.identity, selected, action};
        }
    }
    std::ostringstream out;
    out << "#pragma once\nnamespace mizuki_dumb {\nenum class Action "
           "{hit,hit_secondary,hit_short,move_pair,move_mode,move_jump,move_kind,move_triple,move_flag,move_"
           "nullable,move_target,move_blend,move_pair_secondary,move_kind_pair,move_target_secondary};"
           "\nstruct HookSpec {const char* type;unsigned slot;mizuki_runtime::Binding target;Action "
           "action;bool direct;};\ninline const HookSpec hooks[]{\n";
    std::map<std::string, unsigned> direct;
    std::set<unsigned> direct_rvas;
    for (const auto &[id, hook] : resolved) {
        const auto &m = hook.method;
        if (m.slot < 0) {
            if (direct.emplace(hook.action, m.rva).second) {
                if (!direct_rvas.insert(m.rva).second)
                    throw std::runtime_error("");
                mizuki_discovery::make_hook_plan(image, m.rva);
            } else if (direct.at(hook.action) != m.rva)
                throw std::runtime_error("");
        }
        out << "{" << Json(short_name(declaring_name(hook.receiver.type))).dump() << "," << std::dec
            << std::max(0, m.slot) << ",{0x" << std::hex << m.rva << ",{";
        for (unsigned i = 0; i < 16; ++i) {
            if (i)
                out << ",";
            out << "0x" << unsigned(image.mapped[m.rva + i]);
        }
        out << "}},Action::" << hook.action << "," << (m.slot < 0 ? "true" : "false") << "},\n";
    }
    if (!direct.empty()) {
        std::map<unsigned, unsigned> uses;
        scan(argv[2], [&](const Method &method) {
            if (direct_rvas.count(method.rva))
                ++uses[method.rva];
        });
        for (const auto rva : direct_rvas)
            if (uses[rva] != 1)
                throw std::runtime_error("");
    }
    out << "};\n}\n";
    write(argv[5], out.str());

    return 0;
}

inline int resolve_clock_camera(fs::path::value_type **argv) {
    const mizuki_analysis::PeImage image(argv[3]);
    std::set<unsigned> minimum, rise;
    std::set<std::string> controllers;
    scan_fields(argv[2], [&](const Field &field) {
        if (field.is_static)
            return;
        if (field.owner == "MonoInLevelClockPage" && field.identity.space == "MoleMole") {
            if (field.identity.signature == "public System.Single minHeight")
                minimum.insert(field.offset);
            if (field.identity.signature == "public System.Single minAdditionHeight")
                rise.insert(field.offset);
        }
        if (value_type(field.identity.signature) == "MoleMole.MonoInLevelClockPage")
            controllers.insert(type_key(field.identity));
    });
    if (minimum.size() != 1 || rise.size() != 1 || minimum == rise || controllers.empty())
        throw std::runtime_error("");
    std::set<unsigned> methods;
    scan(argv[2], [&](const Method &method) {
        if (controllers.count(type_key(method)))
            methods.insert(method.rva);
    });
    const auto pe = image.le(0x3c, 4);
    const auto table = image.le(pe + 24 + 112 + 24, 4);
    const auto length = image.le(pe + 24 + 112 + 28, 4);
    if (table > image.mapped.size() || length > image.mapped.size() - table || length % 12)
        throw std::runtime_error("");
    auto word = [&](std::size_t offset) {
        std::uint32_t value;
        std::memcpy(&value, image.mapped.data() + offset, sizeof value);
        return value;
    };
    mizuki_discovery::Decoder decoder;
    std::map<unsigned, unsigned> sites;
    unsigned duration_paths = 0, movement_paths = 0;
    for (std::size_t record = table; record < table + length; record += 12) {
        const auto begin = word(record), end = word(record + 4);
        if (!methods.count(begin) || end <= begin || !mizuki_discovery::executable(image, begin, end - begin))
            continue;
        unsigned page = 0, destination = 0, previous = 0, addition = 0;
        for (unsigned pc = begin; pc < end;) {
            const auto &ins = decoder.at(image, pc);
            const auto size = ins.size;
            const auto &x = ins.detail->x86;
            const bool scalar = x.op_count == 2 && x.operands[0].type == X86_OP_REG;
            const bool memory = scalar && x.operands[1].type == X86_OP_MEM && x.operands[1].size == 4 &&
                                !x.operands[1].mem.index && x.operands[1].mem.base != X86_REG_RIP;
            if (ins.id == X86_INS_MAXSS && memory && x.operands[1].mem.disp == *minimum.begin() &&
                x.operands[1].mem.base == page && x.operands[0].reg == destination && addition == previous) {
                sites.emplace(pc, ins.size);
                const auto &next = decoder.at(image, pc + ins.size);
                if (next.id == X86_INS_SUBSS && next.detail->x86.operands[0].reg == destination)
                    ++duration_paths;
                else
                    ++movement_paths;
            } else if (memory && x.operands[1].mem.disp == *rise.begin() &&
                       (ins.id == X86_INS_ADDSS || ins.id == X86_INS_MOVSS)) {
                page = x.operands[1].mem.base;
                destination = x.operands[0].reg;
                addition = ins.id == X86_INS_ADDSS ? pc : 0;
            } else if (previous && page && !addition && ins.id == X86_INS_ADDSS && scalar &&
                       x.operands[0].reg == destination && x.operands[1].type == X86_OP_REG) {
                addition = pc;
            } else {
                page = destination = addition = 0;
            }
            previous = pc;
            pc += size;
        }
    }
    if (duration_paths != 1 || !movement_paths)
        throw std::runtime_error("");
    std::ostringstream out;
    out << "#pragma once\n#include <cstdint>\nnamespace mizuki_clock_camera {\n"
           "struct Site { std::uint32_t rva; unsigned length; unsigned char expected[15]; };\n"
           "inline constexpr Site sites[]{\n";
    for (const auto &[rva, size] : sites) {
        out << "{0x" << std::hex << rva << "," << std::dec << size << ",{";
        for (unsigned i = 0; i < size; ++i)
            out << (i ? "," : "") << "0x" << std::hex << unsigned(image.mapped[rva + i]);
        out << "}},\n";
    }
    out << "};\n}\n";
    write(argv[5], out.str());

    return 0;
}

namespace encounter_ui {
inline std::string owner(const Method &m) {
    const auto tag = m.type.find("class ");
    if (tag == std::string::npos)
        return {};
    const auto begin = tag + 6;
    return m.type.substr(begin, m.type.find(' ', begin) - begin);
}
inline void discover(const fs::path &dump, Json &contract, std::map<std::string, unsigned> &offsets,
                     std::map<std::string, std::string> &classes) {
    struct Call {
        const char *name;
        const char *type;
        const char *signature;
    };
    const Call calls[] = {
        {"hud_find", "GameObject", "public static UnityEngine.GameObject Find(System.String "},
        {"hud_object", "Component", "public UnityEngine.GameObject get_gameObject()"},
        {"hud_active", "GameObject", "public System.Boolean get_activeInHierarchy()"},
        {"hud_enabled", "GameObject", "public System.Boolean get_activeSelf()"},
        {"hud_enable", "GameObject", "public System.Void SetActive(System.Boolean "},
        {"hud_parent", "Transform", "public UnityEngine.Transform get_parent()"},
        {"hud_child_count", "Transform", "public System.Int32 get_childCount()"},
        {"hud_component", "GameObject", "public UnityEngine.Component GetComponent(System.String "},
        {"hud_alpha", "CanvasGroup", "public System.Single get_alpha()"},
        {"hud_fade", "CanvasGroup", "public System.Void set_alpha(System.Single "},
        {"hud_mask_read", "SmoothMask", "public System.Single get_fillAmount()"},
        {"hud_mask_update", "SmoothMask", "public System.Void set_fillAmount(System.Single "},
        {"hud_create", "Activator", "public static System.Object CreateInstance(System.Type "},
        {"hud_string", "Marshal", "public static System.String PtrToStringUni(System.IntPtr "},
        {"hud_title", "Text", "public virtual System.Void set_text(System.String "},
        {"hud_panel", "MonoInLevelMainPage", "public MoleMole.MonoCombatBars get_combatBars()"},
        {"hud_bind", "MonoInLevelMainPage", "public System.Void TryCreateCombatBars("},
        {"hud_refresh", "MonoInLevelMainPage", "public System.Void UpdateCombatBars("},
        {"hud_show", "MonoInLevelMainPage", "public System.Void set_showCombatBars(System.Boolean "},
        {"hud_health_visible", "MonoCombatBars", "public System.Void set_showHPBar(System.Boolean "},
        {"hud_title_visible", "MonoCombatBars", "public System.Void set_showTitle(System.Boolean "},
        {"hud_health", "MonoCombatBars", "public MoleMole.MonoTransitionalReduceBar get_hpBar()"},
        {"hud_fill_visible", "MonoTransitionalReduceBar", "public System.Void ShowFill(System.Boolean "},
        {"hud_fill_initial", "MonoTransitionalReduceBar", "public System.Void InitFill(System.Single "},
        {"hud_fill_update", "MonoTransitionalReduceBar", "public System.Void UpdateFill(System.Single "},
        {"hud_fill_read", "MonoTransitionalReduceBar", "public System.Single get_fillAmount()"},
        {"hud_skill", "MonoBaseSkillBtn", "public System.UInt32 get_skillId()"},
        {"hud_progress_visible", "MonoBaseSkillBtn", "public System.Void set_showProgress(System.Boolean "},
        {"hud_progress", "MonoBaseSkillBtn", "public System.Void UpdateEnergyProgress(System.Single "},
    };
    std::map<std::string, Method> selected;
    auto select = [&](const std::string &name, const Method &m) {
        if (!selected.emplace(name, m).second)
            throw std::runtime_error("");
    };
    scan(dump, [&](const Method &m) {
        if (m.space != "MoleMole" && m.space != "System" && m.space != "System.Runtime.InteropServices" &&
            m.space != "UnityEngine" && m.space != "UnityEngine.UI")
            return;
        if (m.signature.find(',') != std::string::npos)
            return;
        const auto type = owner(m);
        for (const auto &c : calls)
            if (type == c.type && m.signature.rfind(c.signature, 0) == 0)
                select(c.name, m);
    });
    for (const auto &c : calls)
        if (!selected.count(c.name))
            throw std::runtime_error("");
    const auto &bind = selected.at("hud_bind").signature;
    const auto start = bind.find('(') + 1;
    const auto view = bind.substr(start, bind.find(' ', start) - start);
    if (selected.at("hud_refresh").signature.find("(" + view + " ") == std::string::npos)
        throw std::runtime_error("");
    std::set<std::string> members, billboards;
    scan_fields(dump, [&](const Field &f) {
        if (f.is_static || f.identity.image != "Assembly-CSharp.dll")
            return;
        if (f.owner == "MonoCombatBars" && f.identity.signature == "public UnityEngine.UI.Text combatName")
            offsets["hud_name"] = f.offset;
        if (f.owner == "MonoCombatBars" &&
            f.identity.signature == "public UnityEngine.GameObject localLegendMark")
            offsets["hud_legend_mark"] = f.offset;
        if (f.owner == "MonoBaseSkillBtn" &&
            f.identity.signature == "protected UnityEngine.UI.SmoothMask _progressFill")
            offsets["hud_mask"] = f.offset;
        if (f.owner == view)
            members.insert(value_type(f.identity.signature));
        if (value_type(f.identity.signature) == "MoleMole.MonoCombatBillboard")
            billboards.insert(f.owner);
    });
    std::vector<std::string> models;
    std::set_intersection(members.begin(), members.end(), billboards.begin(), billboards.end(),
                          std::back_inserter(models));
    if (models.size() != 1 || !offsets.count("hud_legend_mark") || !offsets.count("hud_name") ||
        !offsets.count("hud_mask"))
        throw std::runtime_error("");
    classes["hud_view"] = view;
    classes["hud_model"] = models.front();
    scan(dump, [&](const Method &m) {
        if (m.image != "Assembly-CSharp.dll" || owner(m) != view)
            return;
        const auto &s = m.signature;
        if (s.rfind("public System.Void ", 0) == 0 && s.find("(System.UInt32 ") != std::string::npos &&
            s.find(", " + models.front() + " ") != std::string::npos &&
            std::count(s.begin(), s.end(), ',') == 1)
            select("hud_populate", m);
    });
    if (!selected.count("hud_populate"))
        throw std::runtime_error("");
    for (const auto &[name, m] : selected)
        contract["bindings"].push_back(
            {{"name", name},
             {"method",
              {{"image", m.image}, {"namespace", m.space}, {"type", m.type}, {"signature", m.signature}}}});
}
}
#ifdef _WIN32
int wmain(int argc, wchar_t **argv) {
#else
int main(int argc, char **argv) {
#endif
    try {
        if (argc != 6) {
            return 2;
        }
        const auto command = fs::path(argv[1]).u8string();
        if (command == "prepare")
            return prepare(argv[2], argv[3], argv[5]);
        if (command == "resolve-clock-camera")
            return resolve_clock_camera(argv);
        if (command == "discover-local-shop")
            return mizuki_shop_discovery::discover(argv[2], argv[3], argv[4], argv[5]);
        if (command == "discover-beyond-archive")
            return mizuki_beyond_archive_discovery::discover(argv[2], argv[3], argv[4], argv[5]);
        if (command == "resolve-hooks")
            return hook_contracts(argv);
        if (command == "resolve-abi") {
            const auto contract = read_json(argv[4]);
            mizuki_analysis::PeImage image(argv[3]);
            std::map<std::string, std::vector<Method>> methods;
            std::set<std::string> wanted;
            for (const auto *role : {"list", "dictionary"})
                wanted.insert(key(from_json(contract.at(role))));
            const auto bindings = read_json(fs::path(argv[4]).parent_path() / "bindings.contracts.json");
            const auto avatar =
                std::find_if(bindings.at("bindings").begin(), bindings.at("bindings").end(),
                             [](const Json &row) { return row.at("name") == "avatar_lookup"; });
            if (avatar == bindings.at("bindings").end())
                throw std::runtime_error("");
            const auto avatar_key = key(from_json(avatar->at("method")));
            wanted.insert(avatar_key);
            scan(argv[2], [&](const Method &m) {
                if (wanted.count(key(m)))
                    methods[key(m)].push_back(m);
            });
            auto method = [&](const char *role) {
                const auto &v = methods[key(from_json(contract.at(role)))];
                if (v.size() != 1)
                    throw std::runtime_error("");
                return v[0].rva;
            };
            const auto fields = read_json(fs::path(argv[4]).parent_path() / "fields.contracts.json");
            std::map<std::string, std::vector<Field>> found;
            std::map<std::string, std::string> roles;
            for (const auto &f : contract.at("collection_roots"))
                roles[f.at("name")] = key(from_json(f.at("field")));
            for (const auto &f : fields.at("fields"))
                if (f.at("name") == "manager_entities")
                    roles[f.at("name")] = key(from_json(f.at("field")));
            scan_fields(argv[2], [&](const Field &f) {
                for (const auto &[role, k] : roles)
                    if (key(f.identity) == k)
                        found[role].push_back(f);
            });
            auto field = [&](const char *role) {
                if (found[role].size() != 1)
                    throw std::runtime_error("");
                return found[role][0].offset;
            };
            const auto layout =
                mizuki_discovery::discover_collections(image, method("list"), field("list_source"),
                                                       method("dictionary"), field("dictionary_source"));
            if (methods[avatar_key].size() != 1)
                throw std::runtime_error("");
            const auto entity_entries = mizuki_discovery::discover_entity_dictionary(
                image, methods[avatar_key][0].rva, field("manager_entities"), layout);
            const auto &manager_field = found["manager_entities"].front();
            const auto dictionary_type = value_type(manager_field.identity.signature);
            const auto entity_type = dictionary_type.substr(dictionary_type.find_last_of(',') + 2);
            const auto list_type = "System.Collections.Generic.List<" + entity_type;
            std::set<unsigned> entity_lists, entity_dictionaries;
            scan_fields(argv[2], [&](const Field &candidate) {
                if (candidate.is_static || type_key(candidate.identity) != type_key(manager_field.identity))
                    return;
                const auto type = value_type(candidate.identity.signature);
                if (type == list_type)
                    entity_lists.insert(candidate.offset);
                if (type == dictionary_type)
                    entity_dictionaries.insert(candidate.offset);
            });
            if (entity_lists.empty() || entity_dictionaries.empty())
                throw std::runtime_error("");
            std::ostringstream out;
            out << "#pragma once\nnamespace mizuki_runtime::abi {\ninline constexpr char "
                   "target_image_sha256[]=\""
                << digest(image.raw) << "\";\n";
            for (const auto &[name, value] :
                 std::map<std::string, unsigned>{{"array_length", layout.array_length},
                                                 {"array_data", layout.array_data},
                                                 {"list_items", layout.list_items},
                                                 {"list_count", layout.list_count},
                                                 {"dictionary_entries", layout.dictionary_entries},
                                                 {"entity_dictionary_entries", entity_entries},
                                                 {"entry_stride", layout.entry_stride},
                                                 {"entry_hash", layout.entry_hash},
                                                 {"entry_key", layout.entry_key},
                                                 {"entry_value", layout.entry_value}})
                out << "inline constexpr unsigned " << name << "=0x" << std::hex << value << ";\n";
            out << "inline constexpr unsigned entity_lists[]{";
            for (auto offset : entity_lists)
                out << "0x" << std::hex << offset << ",";
            out << "};\n";
            out << "inline constexpr unsigned entity_dictionaries[]{";
            for (auto offset : entity_dictionaries)
                out << "0x" << std::hex << offset << ",";
            out << "};\n";
            out << "}\n";
            write(argv[5], out.str());

            return 0;
        }
        if (command == "resolve-fields") {
            mizuki_analysis::PeImage image(argv[3]);
            const auto contract = read_json(argv[4]);
            if (contract.at("schema") != "mizuki.field-contracts/1")
                throw std::runtime_error("");
            std::map<std::string, std::vector<Field>> found;
            std::set<std::string> requested, names;
            std::map<std::string, unsigned> type_counts;
            for (const auto &t : type_headers(argv[2]))
                ++type_counts[type_key(t.identity)];
            for (const auto &r : contract.at("fields"))
                requested.insert(key(from_json(r.at("field"))));
            scan_fields(argv[2], [&](const Field &f) {
                const auto k = key(f.identity);
                if (requested.count(k))
                    found[k].push_back(f);
            });
            const auto hash = digest(image.raw);
            std::ostringstream out;
            out << "#pragma once\nnamespace mizuki_runtime::fields {\ninline constexpr char "
                   "target_image_sha256[]=\""
                << hash << "\";\n";
            for (const auto &r : contract.at("fields")) {
                const auto name = r.at("name").get<std::string>();
                if (!std::regex_match(name, std::regex("[A-Za-z_][A-Za-z_0-9]*")) ||
                    !names.insert(name).second)
                    throw std::runtime_error("");
                const auto &v = found[key(from_json(r.at("field")))];
                if (v.size() != 1 || v[0].is_static != r.at("static").get<bool>())
                    throw std::runtime_error("");
                if (v[0].offset > 0x1000000 ||
                    (!v[0].is_static && v[0].identity.type.find(" class ") != std::string::npos &&
                     v[0].offset < 16))
                    throw std::runtime_error("");
                out << "inline constexpr unsigned " << name << "=0x" << std::hex << v[0].offset << ";\n";
                out << "inline constexpr char " << name
                    << "_owner[]=" << Json(short_name(declaring_name(v[0].identity.type))).dump() << ";\n";
                out << "inline constexpr char " << name
                    << "_value_class[]=" << Json(short_name(value_type(v[0].identity.signature))).dump()
                    << ";\n";
                if (name == "entity_kind") {
                    std::map<std::string, int> kinds;
                    std::ifstream dump(argv[2]);
                    std::string line;
                    const auto enum_name = short_name(value_type(v[0].identity.signature));
                    const std::string prefix = "\tpublic const " + enum_name + " ";
                    while (std::getline(dump, line))
                        if (line.rfind(prefix, 0) == 0) {
                            const auto equal = line.find(" = ", prefix.size());
                            if (equal == std::string::npos)
                                continue;
                            const auto member = line.substr(prefix.size(), equal - prefix.size());
                            if (member == "Monster" || member == "Team")
                                kinds.emplace(member, std::stoi(line.substr(equal + 3)));
                        }
                    if (kinds.size() != 2)
                        throw std::runtime_error("");
                    out << "inline constexpr int monster_kind=" << std::dec << kinds.at("Monster") << ";\n"
                        << "inline constexpr int team_kind=" << kinds.at("Team") << ";\n";
                }
                Method receiver = v[0].identity;
                if (r.contains("receiver")) {
                    receiver.image = r["receiver"].at("image");
                    receiver.space = r["receiver"].at("namespace");
                    receiver.type = r["receiver"].at("type");
                    if (type_counts[type_key(receiver)] != 1)
                        throw std::runtime_error("");
                }
                out << "inline constexpr char " << name
                    << "_receiver[]=" << Json(short_name(declaring_name(receiver.type))).dump() << ";\n";
            }
            std::map<std::string, std::vector<Field>> group_fields;
            for (const auto &r : contract.value("field_groups", Json::array())) {
                const auto name = r.at("name").get<std::string>();
                if (!std::regex_match(name, std::regex("[A-Za-z_][A-Za-z_0-9]*")) ||
                    !names.insert(name).second || r.at("static").get<bool>())
                    throw std::runtime_error("");
                const auto identity = from_json(r.at("field"));
                const auto expected = value_type(identity.signature);
                scan_fields(argv[2], [&](const Field &f) {
                    if (type_key(f.identity) == type_key(identity) && !f.is_static &&
                        value_type(f.identity.signature) == expected)
                        group_fields[name].push_back(f);
                });
                if (r.contains("native_reader")) {
                    const auto wanted = key(from_json(r.at("native_reader")));
                    std::vector<Method> readers;
                    scan(argv[2], [&](const Method &m) {
                        if (key(m) == wanted)
                            readers.push_back(m);
                    });
                    if (readers.size() != 1)
                        throw std::runtime_error("");
                    std::set<unsigned> accessed;
                    for (const auto &fact : mizuki_discovery::native_access_graph(image, readers[0].rva))
                        if (fact.path.root == 0 && fact.path.offsets.size() == 1 && fact.size == 8 &&
                            !fact.index_scale && fact.instruction == X86_INS_MOV &&
                            (fact.access & CS_AC_READ))
                            accessed.insert(fact.path.offsets[0]);
                    auto &selected = group_fields[name];
                    selected.erase(std::remove_if(selected.begin(), selected.end(),
                                                  [&](const Field &f) { return !accessed.count(f.offset); }),
                                   selected.end());
                }
                const auto &group = group_fields[name];
                if (group.empty() || group.size() > 64)
                    throw std::runtime_error("");
                Method receiver = identity;
                if (r.contains("receiver"))
                    receiver = type_identity(r.at("receiver"));
                if (type_counts[type_key(receiver)] != 1)
                    throw std::runtime_error("");
                out << "inline constexpr unsigned " << name << "[]{";
                std::set<unsigned> unique;
                for (const auto &f : group) {
                    if (f.offset < 16 || f.offset > 0x1000000 || !unique.insert(f.offset).second)
                        throw std::runtime_error("");
                    out << "0x" << std::hex << f.offset << ",";
                }
                out << "};\n";
                out << "inline constexpr char " << name
                    << "_receiver[]=" << Json(short_name(declaring_name(receiver.type))).dump()
                    << ";\ninline constexpr char " << name
                    << "_value_class[]=" << Json(short_name(expected)).dump() << ";\n";
            }
            out << "struct Descriptor {const char*role;unsigned offset;const char*receiver;const "
                   "char*value_class;bool is_static;};\ninline constexpr Descriptor descriptors[]{\n";
            for (const auto &r : contract.at("fields")) {
                const std::string name = r.at("name");
                out << "{" << Json(name).dump() << "," << name << "," << name << "_receiver," << name
                    << "_value_class," << (r.at("static").get<bool>() ? "true" : "false") << "},\n";
            }
            for (const auto &[group, entries] : group_fields)
                for (const auto &f : entries)
                    out << "{" << Json(group).dump() << ",0x" << std::hex << f.offset << "," << group
                        << "_receiver," << group << "_value_class,false},\n";
            out << "};\n}\n";
            write(argv[5], out.str());

            return 0;
        }
        if (command != "resolve")
            throw std::runtime_error("");
        mizuki_analysis::PeImage image(argv[3]);
        const auto hash = digest(image.raw);
        auto contract = read_json(argv[4]);
        if (contract.at("schema") != "mizuki.metadata-contracts/1")
            throw std::runtime_error("");
        std::map<std::string, unsigned> native_fields;
        std::map<std::string, std::string> guarded_classes;
        if (contract.value("enemy_reactions", false))
            discover_enemy_reactions(argv[2], image, fs::path(argv[4]).parent_path(), contract, native_fields,
                                     guarded_classes);
        if (contract.value("encounter_ui", false))
            encounter_ui::discover(argv[2], contract, native_fields, guarded_classes);
        std::set<std::string> names, requested;
        for (const auto &b : contract.at("bindings")) {
            const std::string name = b.at("name");
            if (!std::regex_match(name, std::regex("[A-Za-z_][A-Za-z_0-9]*")) || !names.insert(name).second)
                throw std::runtime_error("");
            if (b.contains("method"))
                requested.insert(key(from_json(b.at("method"))));
            if (b.contains("exclude_field_writes_of"))
                requested.insert(key(from_json(b.at("exclude_field_writes_of"))));
        }
        std::map<std::string, std::string> selector_returns;
        std::map<std::string, std::vector<Method>> selector_candidates;
        if (std::any_of(contract.at("bindings").begin(), contract.at("bindings").end(),
                        [](const Json &b) { return b.contains("selector"); })) {
            const auto fields = read_json(fs::path(argv[4]).parent_path() / "fields.contracts.json");
            for (const auto &b : contract.at("bindings"))
                if (b.contains("selector")) {
                    const std::string role = b.at("selector").at("return_field_owner");
                    std::string expected;
                    for (const auto &f : fields.at("fields"))
                        if (f.at("name") == role) {
                            if (!expected.empty())
                                throw std::runtime_error("");
                            expected = short_name(declaring_name(f.at("field").at("type")));
                        }
                    if (expected.empty())
                        throw std::runtime_error("");
                    selector_returns[b.at("name")] = expected;
                }
        }
        std::map<std::string, std::vector<Method>> found;
        scan(argv[2], [&](const Method &m) {
            const auto k = key(m);
            if (requested.count(k))
                found[k].push_back(m);
            if (!selector_returns.empty() && m.signature.find(" static ") != std::string::npos &&
                m.signature.size() >= 2 && m.signature.substr(m.signature.size() - 2) == "()")
                for (const auto &[name, type] : selector_returns)
                    if (short_name(value_type(m.signature)) == type)
                        selector_candidates[name].push_back(m);
        });
        std::map<std::string, std::vector<Method>> called_accessors;
        for (const auto &binding : contract.at("bindings"))
            if (binding.contains("direct_accessor")) {
                const auto &rule = binding.at("direct_accessor");
                const auto &anchor = rule.at("anchor");
                std::vector<Method> roots;
                scan(argv[2], [&](const Method &method) {
                    if (method.image == anchor.at("assembly") && method.space == anchor.at("space") &&
                        declaring_name(method.type) == anchor.at("owner") &&
                        method.signature.find(" " + anchor.at("method").get<std::string>() + "(") !=
                            std::string::npos)
                        roots.push_back(method);
                });
                if (roots.size() != 1)
                    throw std::runtime_error("");
                const auto name = binding.at("name").get<std::string>();
                const auto result = rule.at("result").get<std::string>();
                const auto args = rule.at("arguments").get<std::string>();
                scan(argv[2], [&](const Method &method) {
                    if (!method.rva || method.image != roots.front().image ||
                        value_type(method.signature) != result)
                        return;
                    const auto shape = member_shape(method.signature, true);
                    const auto start = shape.find('(');
                    if (start == std::string::npos || shape.substr(start) != args)
                        return;
                    if (mizuki_discovery::directly_calls(image, roots.front().rva, method.rva, true))
                        called_accessors[name].push_back(method);
                });
            }
        std::ostringstream out;
        out << "#pragma once\nnamespace mizuki_runtime {\ninline constexpr char "
               "target_image_sha256[]=\""
            << hash << "\";\nstruct Binding { unsigned rva; unsigned char bytes[16]; };\n";
        if (contract.value("encounter_ui", false))
            out << "#define MIZUKI_NATIVE_ENCOUNTER_UI 1\n";
        for (const auto &[name, type] : guarded_classes)
            out << "inline constexpr char " << name << "_class[]=" << Json(type).dump() << ";\n";
        std::map<std::string, std::vector<mizuki_discovery::ByteStore>> native_sets;
        std::vector<mizuki_runtime::HookPlan> hook_plans;
        std::map<std::string, Method> selected_methods;
        for (const auto &b : contract.at("bindings")) {
            const std::string name = b.at("name");
            std::uint32_t rva = 0;
            if (b.contains("direct_accessor")) {
                const auto &candidates = called_accessors[name];
                if (candidates.size() != 1)
                    throw std::runtime_error("");
                rva = candidates[0].rva;
                selected_methods[name] = candidates[0];
            } else if (b.contains("selector")) {
                const auto &candidates = selector_candidates[name];
                if (candidates.size() != 1)
                    throw std::runtime_error("");
                rva = candidates[0].rva;
                selected_methods[name] = candidates[0];
            } else if (b.contains("method")) {
                const auto &candidates = found[key(from_json(b.at("method")))];
                if (candidates.size() != 1)
                    throw std::runtime_error("");
                rva = candidates[0].rva;
                selected_methods[name] = candidates[0];
            } else {
                throw std::runtime_error("");
            }
            if (b.contains("derive")) {
                const std::string rule = b.at("derive");
                if (rule == "tail_jump")
                    rva = mizuki_discovery::follow_tail_jumps(image, rva);
                else if (rule == "this_read_1" || rule == "this_read_4")
                    native_fields[name] =
                        mizuki_discovery::this_read_field(image, rva, rule == "this_read_1" ? 1 : 4);
                else if (rule == "static_pointer_field") {
                    const auto [slot, offset] = mizuki_discovery::static_pointer_field(image, rva);
                    native_fields[name] = offset;
                    native_fields[name + "_slot"] = slot;
                } else if (rule == "cached_static_pointer_field") {
                    const auto [slot, offset] = mizuki_discovery::cached_static_pointer_field(image, rva);
                    native_fields[name] = offset;
                    native_fields[name + "_slot"] = slot;
                } else if (rule == "boolean_store_set") {
                    auto sites = mizuki_discovery::zero_byte_stores(image, rva, true);
                    if (sites.empty() || sites.size() > 32)
                        throw std::runtime_error("");
                    native_sets[name] = sites;
                    rva = sites[0].rva;
                    native_fields[name] = sites[0].offset;
                } else if (rule == "zero_byte_store") {
                    try {
                        std::set<unsigned> excluded;
                        if (b.contains("exclude_field_writes_of")) {
                            const auto &other = found[key(from_json(b.at("exclude_field_writes_of")))];
                            if (other.size() != 1)
                                throw std::runtime_error("");
                            for (const auto &site : mizuki_discovery::zero_byte_stores(image, other[0].rva))
                                excluded.insert(site.offset);
                            if (excluded.empty())
                                throw std::runtime_error("");
                        }
                        const auto site = mizuki_discovery::unique_zero_byte_store(image, rva, excluded);
                        rva = site.rva;
                        native_fields[name] = site.offset;
                    } catch (const std::exception &e) {
                        throw std::runtime_error("");
                    }
                } else
                    throw std::runtime_error("");
            }
            if (!rva || rva > image.mapped.size() || image.mapped.size() - rva < 16)
                throw std::runtime_error("");
            if (b.value("hook", false)) {
                try {
                    hook_plans.push_back(mizuki_discovery::make_hook_plan(image, rva));
                } catch (const std::exception &e) {
                    throw std::runtime_error("");
                }
            }

            const auto pe = image.le(0x3c, 4), sections = image.le(pe + 6, 2),
                       optional = image.le(pe + 20, 2);
            bool executable = false;
            for (std::uint64_t s = 0; s < sections; ++s) {
                const auto at = pe + 24 + optional + s * 40, base = image.le(at + 12, 4),
                           size = image.le(at + 8, 4);
                if (rva >= base && std::uint64_t(rva) - base <= size &&
                    size - (std::uint64_t(rva) - base) >= 16 && (image.le(at + 36, 4) & 0x20000000u))
                    executable = true;
            }
            if (!executable)
                throw std::runtime_error("");
            out << "inline constexpr Binding " << name << "{0x" << std::hex << rva << ",{";
            for (unsigned j = 0; j < 16; ++j)
                out << (j ? "," : "") << "0x" << unsigned(image.mapped[rva + j]);
            out << "}};\n";
        }
        out << "struct NativeFieldGuard {Binding instruction; unsigned offset; unsigned char "
               "value;};\nnamespace native_fields {\n";
        for (const auto &[name, offset] : native_fields)
            out << "inline constexpr unsigned " << name << "=0x" << std::hex << offset << ";\n";
        for (const auto &[name, sites] : native_sets) {
            out << "inline constexpr NativeFieldGuard " << name << "_fields[]{\n";
            for (const auto &site : sites) {
                if (!mizuki_discovery::executable(image, site.rva, 16))
                    throw std::runtime_error("");
                out << "{{0x" << std::hex << site.rva << ",{";
                for (unsigned i = 0; i < 16; ++i)
                    out << (i ? "," : "") << "0x" << unsigned(image.mapped[site.rva + i]);
                out << "}},0x" << site.offset << ",0x" << unsigned(site.value) << "},\n";
            }
            out << "};\n";
        }
        out << "}\nnamespace binding_types {\n";
        for (const auto &[name, m] : selected_methods) {
            if (name == "avatar_lookup")
                out << "inline constexpr bool avatar_lookup_uses_id="
                    << (m.signature.size() < 2 || m.signature.substr(m.signature.size() - 2) != "()"
                            ? "true"
                            : "false")
                    << ";\n";
            out << "inline constexpr char " << name
                << "_owner[]=" << Json(short_name(declaring_name(m.type))).dump() << ";\n";
            out << "inline constexpr char " << name
                << "_result[]=" << Json(short_name(value_type(m.signature))).dump() << ";\n";
        }
        out << "}\ninline constexpr HookPlan hook_plans[]{\n";
        for (const auto &plan : hook_plans) {
            out << "{0x" << std::hex << plan.rva << ",0x" << plan.original_size << ",0x" << plan.code_size
                << ",0x" << plan.relocation_count << ",{";
            for (unsigned i = 0; i < plan.original_size; ++i)
                out << (i ? "," : "") << "0x" << unsigned(plan.original[i]);
            out << "},{";
            for (unsigned i = 0; i < plan.code_size; ++i)
                out << (i ? "," : "") << "0x" << unsigned(plan.code[i]);
            out << "},{";
            for (unsigned i = 0; i < plan.relocation_count; ++i) {
                const auto &r = plan.relocations[i];
                out << (i ? "," : "") << "{" << std::dec << r.displacement_offset << "," << r.next_offset
                    << "," << r.target_delta << "ll," << r.internal_offset << "}";
            }
            out << "}},\n";
        }
        out << "};\n}\n";
        write(argv[5], out.str());

        return 0;
    } catch (const std::exception &e) {
        return 1;
    }
}
#endif
#endif
