#pragma region client.cpp
#include "update.hpp"

#include <algorithm>
#include <array>
#include <chrono>
#include <cstdlib>
#include <fstream>
#include <regex>
#include <set>
#ifdef __APPLE__
#include <sys/clonefile.h>
#endif
#ifndef _WIN32
#include <sys/wait.h>
#endif
#include <thread>

namespace astralia::update {
namespace {

std::string lower(std::string value) {
    for (auto& c : value) {
        if (c >= 'A' && c <= 'Z') {
            c += 'a' - 'A';
        }
    }
    return value;
}

bool is_video_asset(std::string value) {
    std::replace(value.begin(), value.end(), '\\', '/');
    return ("/" + lower(std::move(value)) + "/").find("/streamingassets/videoassets/") != std::string::npos;
}

void copy_client_tree(const fs::path& source, const fs::path& destination) {
    fs::create_directory(destination);
    for (auto it = fs::recursive_directory_iterator(source);
         it != fs::recursive_directory_iterator(); ++it) {
        const auto relative = it->path().lexically_relative(source);
        if (is_video_asset(relative.string())) {
            it.disable_recursion_pending();
            continue;
        }
        const auto target = destination / relative;
        const auto kind = it->symlink_status().type();
        if (kind == fs::file_type::directory) {
            fs::create_directory(target);
        } else {
            require(kind == fs::file_type::regular);
#ifdef __APPLE__
            if (clonefile(it->path().c_str(), target.c_str(), 0) == 0) continue;
#endif
            fs::copy_file(it->path(), target);
        }
    }
}

void require_outside(const fs::path& output, const fs::path& source) {
    const auto relative = fs::relative(output, source);
    require(!relative.empty() && *relative.begin() == "..");
}

fs::path unpack(const fs::path& input, const fs::path& root, const fs::path& log) {
    const auto package = root / "package";
    fs::create_directory(package);
    const auto video = std::string("[Ss][Tt][Rr][Ee][Aa][Mm][Ii][Nn][Gg][Aa][Ss][Ss][Ee][Tt][Ss]/"
                                   "[Vv][Ii][Dd][Ee][Oo][Aa][Ss][Ss][Ee][Tt][Ss]");
    require(run({"tar", "-xkf", input.string(), "-C", package.string(),
                 "--exclude", video, "--exclude", "*/" + video}, log) == 0);
    for (const auto& entry : fs::recursive_directory_iterator(package)) {
        const auto kind = entry.symlink_status().type();
        require(kind == fs::file_type::directory || kind == fs::file_type::regular);
        require(!is_video_asset(entry.path().lexically_relative(package).string()));
    }
    const auto begin = fs::directory_iterator(package);
    if (begin != fs::directory_iterator{} && begin->is_directory() &&
        std::next(begin) == fs::directory_iterator{}) {
        return begin->path();
    }
    return package;
}

fs::path find_client(const fs::path& root, const std::string& executable) {
    if (fs::is_regular_file(root / executable)) {
        return root / executable;
    }
    std::vector<fs::path> candidates;
    for (auto it = fs::recursive_directory_iterator(root);
         it != fs::recursive_directory_iterator(); ++it) {
        if (is_video_asset(it->path().lexically_relative(root).string())) {
            it.disable_recursion_pending();
        } else if (it->path().filename() == executable && it->is_regular_file()) {
            candidates.push_back(it->path());
        }
    }
    require(candidates.size() == 1);
    return candidates.front();
}

void check_client(const fs::path& exe, const std::string& executable) {
    require(exe.filename() == executable);
    std::ifstream input(exe, std::ios::binary);
    std::array<char, 2> magic{};
    require(bool(input.read(magic.data(), magic.size())) && magic[0] == 'M' && magic[1] == 'Z');
}

#ifndef _WIN32
std::vector<std::string> wine_args(const fs::path& rozelle, const Json& config) {
    const auto wine = rozelle / config.at("wine").get<std::string>();
    const auto prefix = rozelle / config.at("wineprefix").get<std::string>();
    require(fs::is_regular_file(wine) && fs::is_directory(prefix));
    return {"env", "WINEPREFIX=" + prefix.string(), "WINEDEBUG=-all", wine.string()};
}

std::set<std::string> wine_pids(const std::vector<std::string>& wine, const fs::path& rozelle,
                               const fs::path& log, const std::string& executable) {
    const auto injector = rozelle / "build-windows/rozelle-inject.exe";
    require(fs::is_regular_file(injector));
    std::ofstream clear(log, std::ios::trunc);
    require(bool(clear));
    clear.close();
    auto args = wine;
    args.insert(args.end(), {injector.string(), "--list"});
    require(run(args, log) == 0);
    std::ifstream list(log);
    const auto expected = lower(executable);
    std::set<std::string> pids;
    for (std::string line; std::getline(list, line);) {
        if (line.ends_with('\r')) {
            line.pop_back();
        }
        const auto separator = line.find('\t');
        if (separator != std::string::npos && lower(line.substr(separator + 1)) == expected) {
            const auto pid = line.substr(0, separator);
            if (std::regex_match(pid, std::regex("[1-9][0-9]*"))) {
                pids.insert(pid);
            }
        }
    }
    return pids;
}
#endif
}

fs::path prepare_client(const fs::path& input, const fs::path& root,
                        const std::string& executable) {
    const auto log = root / "prepare.log";
    const bool exe_input = fs::is_regular_file(input) && lower(input.extension().string()) == ".exe";
    const bool archive = fs::is_regular_file(input) && !exe_input;
    const auto package = archive ? unpack(input, root, log) : input;
    require(!(fs::is_regular_file(package / "manifest") && fs::is_directory(package / "ldiff")));

    auto client_root = root / "client";
    if (exe_input) {
        check_client(input, executable);
        return input;
    }
    require(fs::is_directory(package));
    if (archive) {
        client_root = package;
    } else {
        require_outside(root, package);
        const auto folder = find_client(package, executable).parent_path();
        copy_client_tree(folder, client_root);
    }
    const auto exe = find_client(client_root, executable);
    check_client(exe, executable);
    return fs::canonical(exe);
}

#ifndef _WIN32
std::string launch_client(const fs::path& rozelle, const fs::path& root,
                          const fs::path& exe, const Json& config) {
    const auto wine = wine_args(rozelle, config);
    const auto log = root / "wine.log";
    const auto list = root / "wine-processes.log";
    const auto exe_name = exe.filename().string();
    const auto previous = wine_pids(wine, rozelle, list, exe_name);
    auto args = wine;
    args.push_back(exe.string());
    const auto host_pid = spawn_logged(args, log, exe.parent_path());
    const auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds(60);
    bool exited = false;
    do {
        int status = 0;
        if (!exited && waitpid(host_pid, &status, WNOHANG) == host_pid) {
            exited = true;
            require(WIFEXITED(status) && WEXITSTATUS(status) == 0);
        }
        auto pids = wine_pids(wine, rozelle, list, exe_name);
        for (const auto& pid : previous) {
            pids.erase(pid);
        }
        require(pids.size() <= 1);
        if (!pids.empty()) {
            return *pids.begin();
        }
        std::this_thread::sleep_for(std::chrono::seconds(1));
    } while (std::chrono::steady_clock::now() < deadline);
    throw std::runtime_error("");
}
#endif

}

#pragma endregion

#pragma region contract.cpp
#define ASTRALIA_WARDROBE
#include "contract.hpp"
#include "profile_io.hpp"
#include "profile_json.hpp"
#include "profile_aliases.hpp"
#include "paired_scalar_roles.hpp"
#include "ownership_routes.hpp"
#include "canonical_names.hpp"
#include "resources.hpp"
#include "resources/wish_art.hpp"
#include "resources/wish_frames.hpp"
#include "profile_metadata.hpp"
#include "profile_jobs.hpp"

#include <capstone/capstone.h>
#include <google/protobuf/descriptor.pb.h>

#include <algorithm>
#include <charconv>
#include <chrono>
#include <cstdio>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <future>
#include <iomanip>
#include <iostream>
#include <map>
#include <queue>
#include <regex>
#include <set>
#include <sstream>
#include <tuple>

namespace astralia::update {
namespace {

using Descriptor = google::protobuf::DescriptorProto;
using Field = google::protobuf::FieldDescriptorProto;
using EnumDescriptor = google::protobuf::EnumDescriptorProto;

using astralia::mizuki::profile::resolve_native_wardrobe;

std::string read_text_file(const fs::path& path) {
    ProfileInput input(path);
    require(bool(input));
    auto s = read_profile_bytes(input, path);
    if (s.starts_with("\xef\xbb\xbf")) s.erase(0, 3);
    return s;
}

unsigned parse_cmd_id(std::string_view text) {
    unsigned value = 0;
    const auto end = text.data() + text.size();
    const auto res = std::from_chars(text.data(), end, value);
    require(res.ec == std::errc{} && res.ptr == end && value > 0 && value <= 65535);
    return value;
}

std::string field_type_name(Field::Type t) {
    switch (t) {
        case Field::TYPE_DOUBLE: return "double";
        case Field::TYPE_FLOAT: return "float";
        case Field::TYPE_INT64: return "int64";
        case Field::TYPE_UINT64: return "uint64";
        case Field::TYPE_INT32: return "int32";
        case Field::TYPE_FIXED64: return "fixed64";
        case Field::TYPE_FIXED32: return "fixed32";
        case Field::TYPE_BOOL: return "bool";
        case Field::TYPE_STRING: return "string";
        case Field::TYPE_GROUP: return "group";
        case Field::TYPE_MESSAGE: return "message";
        case Field::TYPE_BYTES: return "bytes";
        case Field::TYPE_UINT32: return "uint32";
        case Field::TYPE_ENUM: return "enum";
        case Field::TYPE_SFIXED32: return "sfixed32";
        case Field::TYPE_SFIXED64: return "sfixed64";
        case Field::TYPE_SINT32: return "sint32";
        case Field::TYPE_SINT64: return "sint64";
        default: return "unknown";
    }
}

int wire_type_for_proto_name(const std::string& type) {
    if (type == "int32" || type == "int64" || type == "uint32" || type == "uint64" ||
        type == "sint32" || type == "sint64" || type == "bool" || type == "enum") {
        return 0;
    }
    if (type == "fixed64" || type == "sfixed64" || type == "double") {
        return 1;
    }
    if (type == "string" || type == "bytes" || type == "message") {
        return 2;
    }
    if (type == "fixed32" || type == "sfixed32" || type == "float") {
        return 5;
    }
    return -1;
}

std::string strip_leading_dot(const std::string& s) {
    if (!s.empty() && s.front() == '.') return s.substr(1);
    return s;
}

void index_descriptor_recursive(
    const Descriptor& desc, const std::string& prefix, const std::string& file_name,
    std::map<std::string, const Descriptor*>& messages,
    std::map<std::string, const EnumDescriptor*>& enums,
    std::map<std::string, std::string>& message_file) {
    const std::string full = prefix.empty() ? desc.name() : (prefix + "." + desc.name());
    messages[full] = &desc;
    message_file[full] = file_name;
    for (const auto& nested_enum : desc.enum_type()) {
        enums[full + "." + nested_enum.name()] = &nested_enum;
    }
    for (const auto& nested_msg : desc.nested_type()) {
        index_descriptor_recursive(nested_msg, full, file_name, messages, enums, message_file);
    }
}

google::protobuf::FileDescriptorSet compile_descriptor_set(const fs::path& proto_file,
                                                           const fs::path& out_desc,
                                                           const fs::path& log) {
    const auto dir = proto_file.parent_path().string();
    std::vector<std::string> args{
        "protoc",
        "--proto_path=" + dir,
        "--include_imports",
        "--include_source_info",
        "--descriptor_set_out=" + out_desc.string(),
        proto_file.string(),
    };
    const int code = run(args, log);
    if (code != 0) {
        throw std::runtime_error("");
    }
    google::protobuf::FileDescriptorSet fds;
    std::ifstream in(out_desc, std::ios::binary);
    require(fds.ParseFromIstream(&in));
    return fds;
}

bool is_map_entry(const Descriptor& d) {
    return d.has_options() && d.options().map_entry();
}

const Descriptor* find_nested_map_entry(const Descriptor& parent, const std::string& type_name) {
    const auto cleaned = strip_leading_dot(type_name);
    const auto pos = cleaned.rfind('.');
    const auto short_name = (pos == std::string::npos) ? cleaned : cleaned.substr(pos + 1);
    for (const auto& nested : parent.nested_type()) {
        if (nested.name() == short_name && is_map_entry(nested)) {
            return &nested;
        }
    }
    return nullptr;
}

std::string trim_ascii(std::string s) {
    const auto first = s.find_first_not_of(" \t\r\n");
    if (first == std::string::npos) return {};
    const auto last = s.find_last_not_of(" \t\r\n");
    return s.substr(first, last - first + 1);
}

std::uint64_t parse_u64_imm(const Json& v) {
    if (v.is_number_unsigned()) return v.get<std::uint64_t>();
    if (v.is_number_integer()) return static_cast<std::uint64_t>(v.get<std::int64_t>());
    if (v.is_string()) {
        auto s = trim_ascii(v.get<std::string>());
        if (s.starts_with("0x") || s.starts_with("0X")) {
            return std::stoull(s.substr(2), nullptr, 16);
        }
        return std::stoull(s, nullptr, 10);
    }
    return 0;
}

std::string to_hex_imm(std::uint64_t v) {
    std::ostringstream oss;
    oss << "0x" << std::hex << v;
    return oss.str();
}

Json normalize_dumper_transform(const Json& entry) {
    std::string op = entry.value("op", std::string("xor_then_add"));
    const std::string dir = entry.value("direction", std::string("s2c_client_decode"));
    const unsigned bits = entry.value("bit_width", 32u);
    const bool is_signed = entry.value("signed", false);
    const std::uint64_t mask = (bits == 32) ? 0xffffffffULL : ~0ULL;
    const std::uint64_t x = entry.contains("xor_imm") ? (parse_u64_imm(entry.at("xor_imm")) & mask) : 0ULL;
    std::uint64_t a = entry.contains("add_imm") ? (parse_u64_imm(entry.at("add_imm")) & mask) : 0ULL;

    if (dir == "c2s_client_encode") {

        if (op == "add_then_xor") {
            op = "xor_then_sub";
        } else if (op == "sub_then_xor") {
            op = "xor_then_add";
        } else if (op == "xor_then_add") {
            op = "sub_then_xor";
        } else if (op == "xor_then_sub") {
            op = "add_then_xor";
        } else if (op == "add_only") {
            op = "xor_then_sub";
        }
    }
    return {
        {"op", op},
        {"xor_imm", to_hex_imm(x)},
        {"add_imm", to_hex_imm(a)},
        {"bit_width", bits},
        {"signed", is_signed},
    };
}

std::vector<std::uint8_t> patch_lua53_short_strings(
    const std::vector<std::uint8_t>& base_chunk,
    const std::vector<std::pair<std::string, std::string>>& replacements) {
    static constexpr unsigned char kLua53Hdr[5] = {0x1b, 'L', 'u', 'a', 0x53};
    require(base_chunk.size() >= 32 &&
                std::memcmp(base_chunk.data(), kLua53Hdr, sizeof(kLua53Hdr)) == 0);
    std::vector<std::uint8_t> chunk = base_chunk;
    for (const auto& [old_sym, new_sym] : replacements) {
        if (old_sym == new_sym) continue;
        require(!old_sym.empty() && !new_sym.empty() && old_sym.size() < 254 && new_sym.size() < 254);
        std::vector<std::uint8_t> needle;
        needle.reserve(old_sym.size() + 2);
        needle.push_back(0x04);
        needle.push_back(static_cast<std::uint8_t>(old_sym.size() + 1));
        needle.insert(needle.end(), old_sym.begin(), old_sym.end());

        std::vector<std::size_t> matches;
        for (std::size_t i = 0; i + needle.size() <= chunk.size(); ++i) {
            if (std::memcmp(chunk.data() + i, needle.data(), needle.size()) == 0) {
                matches.push_back(i);
            }
        }
        require(!matches.empty());

        for (auto it = matches.rbegin(); it != matches.rend(); ++it) {
            const std::size_t pos = *it;
            chunk[pos + 1] = static_cast<std::uint8_t>(new_sym.size() + 1);
            chunk.erase(chunk.begin() + static_cast<std::ptrdiff_t>(pos + 2),
                        chunk.begin() + static_cast<std::ptrdiff_t>(pos + 2 + old_sym.size()));
            chunk.insert(chunk.begin() + static_cast<std::ptrdiff_t>(pos + 2),
                         new_sym.begin(), new_sym.end());
        }
    }
    return chunk;
}

using astralia::mizuki::profile::resolve_client_ui_symbols;
using astralia::mizuki::profile::resolve_symbols_from_dump_cs;

std::string resolve_wall_effect(const fs::path& root) {
    if (root.empty()) return {};
    const auto bin = fs::is_directory(root / "Data/_BinOutput") ? root / "Data/_BinOutput" : root / "_BinOutput";
    const auto abilities = bin / "Ability/Temp/GadgetAbilities";
    std::set<std::string> patterns, hashes;
    if (fs::is_directory(abilities)) {
        for (const auto& file : fs::directory_iterator(abilities)) {
            if (file.path().extension() != ".json") continue;
            const auto data = read_text_file(file.path());
            if (data.find("\"CloseWall\"") == std::string::npos) continue;
            for (const auto& row : parse_profile_json(data)) {
                if (!row.is_object() || !row.contains("Default")) continue;
                const auto& ability = row.at("Default");
                if (!ability.contains("modifiers") || !ability.at("modifiers").contains("CloseWall")) continue;
                const auto actions = ability.at("modifiers").at("CloseWall").value("onAdded", Json::array());
                const bool boundary = std::ranges::any_of(actions, [](const auto& action) {
                    const auto names = action.value("transformNames", Json::array());
                    return std::ranges::find(names, "HideFloorCollider") != names.end();
                });
                if (!boundary) continue;
                for (const auto& action : actions)
                    if (action.value("$type","") == "FireEffect" && action.contains("effectPattern"))
                        patterns.insert(action.at("effectPattern").get<std::string>());
            }
        }
    }
    if (patterns.size() == 1) {
        const auto& pattern = *patterns.begin();
        for (const auto& dir : {bin / "_unknown_dir", bin / "Common", bin / "Effect"}) {
            if (!fs::is_directory(dir)) continue;
            for (const auto& file : fs::directory_iterator(dir)) {
                if (file.path().extension() != ".json") continue;
                const auto data = read_text_file(file.path());
                if (data.find(pattern) == std::string::npos) continue;
                for (const auto& dict : parse_profile_json(data)) {
                    if (!dict.contains(pattern)) continue;
                    const auto& value = dict.at(pattern);
                    const auto hash = value.is_string() ? value.get<std::string>() : value.dump();
                    if (!hash.empty() && hash.find_first_not_of("0123456789") == std::string::npos)
                        hashes.insert(hash);
                }
            }
        }
    }
    if (hashes.size() == 1) return *hashes.begin();
    return {};
}

std::vector<ServerCmdRef> extract_7250_server_cmds(const fs::path& workspace) {
    std::vector<ServerCmdRef> refs;
    const auto proto_dir = workspace / "server/astralia-protocol/src/canonical";
    const std::regex const_re(R"re(^\s*pub\s+const\s+([A-Z0-9_]+)\s*:\s*u16\s*=\s*([0-9]+)\s*;(?:\s*//\s*(.*))?$)re");
    for (const auto& entry : fs::directory_iterator(proto_dir)) {
        if (!entry.is_regular_file() || entry.path().extension() != ".rs") continue;
        const auto fname = entry.path().filename().string();
        if (fname.ends_with(".inc.rs")) continue;
        std::ifstream in(entry.path());
        std::string line;
        unsigned lineno = 0;
        while (std::getline(in, line)) {
            ++lineno;
            if (line.ends_with('\r')) line.pop_back();
            std::smatch m;
            if (std::regex_match(line, m, const_re)) {
                refs.push_back({parse_cmd_id(m[2].str()), "astralia-protocol/" + fname, lineno,
                                m[1].str(), m[3].str()});
            }
        }
    }
    const std::vector<ServerCmdRef> extra_proto_literals = {
        {24227, "astralia-protocol/mod.rs", 296, "SCENE_APPEARANCE_24227", "encode_entity_appearance default"},
        {3707, "astralia-protocol/mod.rs", 309, "ALTERNATE_APPEARANCE_3707", "encode_entity_appearance alt"},
        {638, "astralia-protocol/combat_notifications.rs", 101, "COMBAT_NOTIF_638", "ConfigHashes"},
        {29666, "astralia-protocol/combat_notifications.rs", 101, "COMBAT_NOTIF_29666", "NestedHashes"},
        {2501, "astralia-protocol/combat_notifications.rs", 101, "COMBAT_NOTIF_2501", "EntityStates"},
        {2560, "astralia-protocol/combat_notifications.rs", 101, "COMBAT_NOTIF_2560", "entity tag 7"},
        {20537, "astralia-protocol/combat_notifications.rs", 101, "COMBAT_NOTIF_20537", "entity tag 11, forward 15"},
        {6322, "astralia-protocol/combat_notifications.rs", 101, "COMBAT_NOTIF_6322", "Parameters"},
        {8876, "astralia-protocol/combat_notifications.rs", 101, "COMBAT_NOTIF_8876", "entity tag 4, forward 12"},
        {8689, "astralia-protocol/combat_notifications.rs", 101, "COMBAT_NOTIF_8689", "entity tag 13, forward 2"},
        {23814, "astralia-protocol/combat_notifications.rs", 101, "COMBAT_NOTIF_23814", "entity tag 15, forward 5"},
        {29102, "astralia-protocol/combat_notifications.rs", 101, "COMBAT_NOTIF_29102", "EntityRenderersChanged"},
    };
    refs.insert(refs.end(), extra_proto_literals.begin(), extra_proto_literals.end());

    return refs;
}

std::string resolve_combat_arg_message(const std::string& enum_val_name, const DeobfBundle& bundle) {
    static const std::map<std::string, std::string> exact = {
        {"CombatEvtBeingHit", "EvtBeingHitInfo"},
        {"CombatAnimatorStateChanged", "EvtAnimatorStateChangedInfo"},
        {"CombatFaceToDir", "EvtFaceToDirInfo"},
        {"CombatSetAttackTarget", "EvtSetAttackTargetInfo"},
        {"CombatRushMove", "EvtRushMoveInfo"},
        {"CombatAnimatorParameterChanged", "EvtAnimatorParameterInfo"},
        {"EntityMove", "EntityMoveInfo"},
        {"SyncEntityPosition", "EvtSyncEntityPositionInfo"},
        {"CombatSteerMotionInfo", "EvtCombatSteerMotionInfo"},
        {"CombatForceSetPosInfo", "EvtCombatForceSetPosInfo"},
        {"CombatCompensatePosDiff", "EvtCompensatePosDiffInfo"},
        {"CombatMonsterDoBlink", "EvtMonsterDoBlink"},
        {"CombatFixedRushMove", "EvtFixedRushMove"},
        {"CombatSyncTransform", "EvtSyncTransform"},
        {"CombatLightCoreMove", "EvtLightCoreMove"},
        {"CombatBeingHealedNtf", "EvtBeingHealedNotify"},
        {"CombatSkillAnchorPositionNtf", "EvtSyncSkillAnchorPosition"},
        {"CombatGrapplingHookMove", "EvtGrapplingHookMove"},
        {"CombatDieAnimatorChange", "EvtDieAnimatorChange"},
    };
    if (auto it = exact.find(enum_val_name); it != exact.end() && bundle.messages.contains(it->second)) {
        return it->second;
    }
    return {};
}

std::string resolve_ability_arg_message(const std::string& label, int number, const DeobfBundle& ref) {
    for (const auto& binding : ref.proof_report.at("embedded_payload_bindings")) {
        if (binding.at("enum") != "AbilityInvokeArgument" || binding.at("selector") != number) continue;
        const auto name = binding.at("message").get<std::string>();
        require(binding.at("value") == label && ref.messages.contains(name));
        return name;
    }
    if (label == "AbilityMetaOverrideParam" || label == "AbilityMetaGlobalFloatValue" ||
        label == "AbilityMetaClearOverrideParam" || label == "AbilityMetaClearGlobalFloatValue")
        return "AbilityScalarValueEntry";
    if (label == "AbilityMetaAddNewAbility") return "AbilityMetaAddAbility";
    return {};
}

using TransformIndex = std::map<std::pair<std::string, std::string>, Json>;

TransformIndex read_transforms(const DeobfBundle& bundle, const fs::path& path, const std::string& build) {
    const auto& proof = bundle.proof_report;
    require(proof.value("all_proofs_passed", false));
    const auto& files = proof.at("evaluation").at("artifacts");
    auto verify = [&](const fs::path& file, const std::string& key) {
        require(fs::is_regular_file(file) && files.at(key).at("sha256") == sha256(file));
    };
    verify(bundle.main_proto, "deobf_full.proto");
    verify(bundle.packet_ids_path, "deobf_packetIds.json");
    for (const auto& file : bundle.all_protos)
        if (file != bundle.main_proto) verify(file, file.filename().string());
    verify(path, "wire_transforms.json");
    const auto doc = read_json(path);
    require(doc.at("schema") == "astralia.client-wire-transforms/1" && doc.at("client_build") == build &&
            doc.at("summary").at("verified_count") == doc.at("transforms").size() &&
            doc.at("integer_transform_observations_sha256") == proof.at("integer_transform_observations_sha256"));
    TransformIndex result;
    for (const auto& row : doc.at("transforms")) {
        const auto msg = row.at("message").get<std::string>();
        const auto name = row.at("field").get<std::string>();
        const auto& packet = bundle.packets.at(bundle.packet_by_deobf.at(msg));
        const auto& fields = bundle.messages.at(msg)->field();
        const auto field = std::ranges::find_if(fields, [&](const auto& f) { return f.name() == name; });
        const auto bits = row.at("bit_width").get<unsigned>();
        const auto type = std::string(row.at("signed").get<bool>() ? "int" : "uint") + std::to_string(bits);
        const auto& dir = row.at("direction");
        const auto& op = row.at("op");
        require(field != fields.end() && field->number() == row.at("tag") &&
                field->label() != Field::LABEL_REPEATED && field_type_name(field->type()) == type &&
                (row.at("confidence") == "verified_disasm" || row.at("confidence") == "verified") &&
                ((packet.direction == "C2S" && dir == "c2s_client_encode") ||
                 (packet.direction == "S2C" && dir == "s2c_client_decode")) &&
                (op == "add_then_xor" || op == "sub_then_xor" || op == "xor_then_add" || op == "xor_then_sub") &&
                row.contains("add_imm") && row.contains("xor_imm") &&
                result.emplace(std::make_pair(msg, name), normalize_dumper_transform(row)).second);
    }
    return result;
}

Json serialize_descriptor_for_contract(const std::string& canonical_name,
                                       const Descriptor& desc, const TransformIndex& transforms) {
    Json fields = Json::array();
    for (const auto& f : desc.field()) {
        const auto ftype = field_type_name(f.type());
        const auto tname = strip_leading_dot(f.type_name());
        const bool repeated = (f.label() == Field::LABEL_REPEATED);
        const auto* map_entry = (f.type() == Field::TYPE_MESSAGE) ? find_nested_map_entry(desc, f.type_name()) : nullptr;
        Json row{
            {"canonical_tag", f.number()},
            {"canonical_name", f.name()},
            {"type", ftype},
            {"wire_type", wire_type_for_proto_name(ftype)},
            {"repeated", repeated},
            {"is_map", map_entry != nullptr},
        };
        if (transforms.contains({canonical_name, f.name()})) row["requires_transform"] = true;
        if (!tname.empty()) {
            row["type_name"] = tname;
        }
        if (map_entry != nullptr && map_entry->field_size() == 2) {
            row["map_key_type"] = field_type_name(map_entry->field(0).type());
            row["map_value_type"] = field_type_name(map_entry->field(1).type());
            if (!map_entry->field(1).type_name().empty()) {
                row["map_value_type_name"] = strip_leading_dot(map_entry->field(1).type_name());
            }
        }
        if (f.has_oneof_index()) {
            row["oneof_index"] = f.oneof_index();
        }
        fields.push_back(std::move(row));
    }
    return {
        {"canonical_name", canonical_name},
        {"is_map_entry", is_map_entry(desc)},
        {"fields", std::move(fields)},
    };
}

std::string resolve_target_type_name(const Descriptor& parent, const Field& f, const DeobfBundle& bundle) {
    const auto cleaned = strip_leading_dot(f.type_name());
    if (bundle.messages.contains(cleaned)) return cleaned;
    if (const auto* map_entry = find_nested_map_entry(parent, f.type_name())) {

        const auto pos = cleaned.rfind('.');
        const auto short_name = (pos == std::string::npos) ? cleaned : cleaned.substr(pos + 1);
        for (const auto& [full, ptr] : bundle.messages) {
            if (ptr == map_entry) return full;
        }
        return parent.name() + "." + short_name;
    }
    return cleaned;
}

}

DeobfBundle load_deobf_bundle(const fs::path& input, const fs::path& translations_override,
                              const fs::path& staging_dir) {
    DeobfBundle bundle;
    if (fs::is_directory(input)) {
        bundle.root_dir = input;
        for (const auto& candidate : {"deobf_full.proto", "deobf.proto", "Deobfuscated.proto", "deobf_network.proto"}) {
            if (fs::is_regular_file(input / candidate)) {
                bundle.main_proto = input / candidate;
                break;
            }
        }
        if (bundle.main_proto.empty()) {
            std::vector<fs::path> protos;
            for (const auto& e : fs::directory_iterator(input)) {
                if (e.is_regular_file() && e.path().extension() == ".proto") protos.push_back(e.path());
            }
            if (protos.empty() && fs::is_regular_file(input / "recovered/deobf_full.proto"))
                return load_deobf_bundle(input / "recovered", translations_override, staging_dir);
            require(protos.size() == 1);
            bundle.main_proto = protos.front();
        }
        for (const auto& candidate : {"deobf_packetIds.json", "packetIds.json"}) {
            if (fs::is_regular_file(input / candidate)) {
                bundle.packet_ids_path = input / candidate;
                break;
            }
        }
        if (!translations_override.empty()) {
            bundle.translations_path = translations_override;
        } else {
            for (const auto& candidate : {"nameTranslations.txt", "nameTranslation.tsv"}) {
                if (fs::is_regular_file(input / candidate)) {
                    bundle.translations_path = input / candidate;
                    break;
                }
            }
        }
        if (fs::is_regular_file(input / "proof_report.json")) {
            bundle.proof_report_path = input / "proof_report.json";
            bundle.proof_report = read_json(bundle.proof_report_path);
        }
        if (fs::is_regular_file(input / "provenance.jsonl")) {
            bundle.provenance_path = input / "provenance.jsonl";
        }
    } else {
        require(fs::is_regular_file(input));
        bundle.root_dir = input.parent_path();
        bundle.main_proto = input;
        if (!translations_override.empty()) {
            bundle.translations_path = translations_override;
        } else if (fs::is_regular_file(bundle.root_dir / "nameTranslations.txt")) {
            bundle.translations_path = bundle.root_dir / "nameTranslations.txt";
        }
        if (fs::is_regular_file(bundle.root_dir / "deobf_packetIds.json")) {
            bundle.packet_ids_path = bundle.root_dir / "deobf_packetIds.json";
        }
        if (fs::is_regular_file(bundle.root_dir / "proof_report.json")) {
            bundle.proof_report_path = bundle.root_dir / "proof_report.json";
            bundle.proof_report = read_json(bundle.proof_report_path);
        }
        if (fs::is_regular_file(bundle.root_dir / "provenance.jsonl")) {
            bundle.provenance_path = bundle.root_dir / "provenance.jsonl";
        }
    }

    fs::create_directories(staging_dir);
    const auto desc_out = staging_dir / "bundle.desc";
    const auto log_out = staging_dir / "protoc.log";
    bundle.descriptor_set = compile_descriptor_set(bundle.main_proto, desc_out, log_out);

    for (const auto& file : bundle.descriptor_set.file()) {
        const auto fp = bundle.root_dir / file.name();
        if (fs::is_regular_file(fp)) bundle.all_protos.push_back(fp);
        for (const auto& e : file.enum_type()) {
            bundle.enums[e.name()] = &e;
        }
        for (const auto& m : file.message_type()) {
            index_descriptor_recursive(m, "", file.name(), bundle.messages, bundle.enums, bundle.message_file);
        }
    }

    if (!bundle.translations_path.empty() && fs::is_regular_file(bundle.translations_path)) {
        const auto text = read_text_file(bundle.translations_path);
        std::istringstream in(text);
        const std::regex dash_re(R"re(^\s*([A-Za-z_]\w*)\s+-\s+([A-Za-z_]\w*)\s*$)re");
        for (std::string line; std::getline(in, line);) {
            if (line.ends_with('\r')) line.pop_back();
            if (line.empty() || line.starts_with("//") || line.starts_with("#")) continue;
            std::smatch m;
            if (std::regex_match(line, m, dash_re)) {
                bundle.raw_to_deobf[m[1].str()] = m[2].str();
                bundle.deobf_to_raws[m[2].str()].push_back(m[1].str());
            } else if (line.find('\t') != std::string::npos) {
                std::istringstream row(line);
                std::string kind, orig, rec;
                if (std::getline(row, kind, '\t') && std::getline(row, orig, '\t') && std::getline(row, rec, '\t')) {
                    if (!orig.empty() && !rec.empty()) {
                        bundle.raw_to_deobf[orig] = rec;
                        bundle.deobf_to_raws[rec].push_back(orig);
                    }
                }
            }
        }
    }

    if (!bundle.packet_ids_path.empty() && fs::is_regular_file(bundle.packet_ids_path)) {
        const auto doc = read_json(bundle.packet_ids_path);
        if (doc.contains("packets") && doc.at("packets").is_array()) {
            for (const auto& row : doc.at("packets")) {
                PacketRecord rec;
                rec.cmd_id = row.at("cmd_id").get<unsigned>();
                rec.deobf_name = row.at("deobf_name").get<std::string>();
                rec.raw_name = row.value("raw_name", std::string());
                rec.direction = row.value("direction", std::string());
                rec.proof_tier = row.value("proof_tier", std::string());
                rec.rpc_partner_deobf = row.value("rpc_partner_deobf", std::string());
                rec.rpc_partner_raw = row.value("rpc_partner_raw", std::string());
                rec.rpc_partner_source = row.value("rpc_partner_source", std::string());
                const auto idx = bundle.packets.size();
                bundle.packets.push_back(rec);
                bundle.packet_by_deobf[rec.deobf_name] = idx;
                if (!rec.raw_name.empty()) bundle.packet_by_raw[rec.raw_name] = idx;
                bundle.packets_by_cmd[rec.cmd_id].push_back(idx);
            }
        } else {
            const auto& map_obj = doc.contains("packet_ids") ? doc.at("packet_ids") : doc;
            for (const auto& [name, val] : map_obj.items()) {
                PacketRecord rec;
                rec.cmd_id = val.get<unsigned>();
                rec.deobf_name = name;
                const auto idx = bundle.packets.size();
                bundle.packets.push_back(rec);
                bundle.packet_by_deobf[rec.deobf_name] = idx;
                bundle.packets_by_cmd[rec.cmd_id].push_back(idx);
            }
        }
    } else {
        const std::regex cmd_re(R"re(\bCmdId:[ \t]*([^\s|]+))re", std::regex::icase);
        const std::regex orig_re(R"re((?:^|\n)[ \t]*Original:[ \t]*([A-Za-z_][A-Za-z_0-9]*)[ \t]*(?:\r?\n|$))re");
        for (const auto& file : bundle.descriptor_set.file()) {
            for (const auto& loc : file.source_code_info().location()) {
                if (loc.path_size() != 2 || loc.path(0) != 4 || !loc.has_leading_comments()) continue;
                const auto& comments = loc.leading_comments();
                const auto& msg_name = file.message_type(loc.path(1)).name();
                std::string orig;
                std::smatch om;
                if (std::regex_search(comments, om, orig_re)) orig = om[1].str();
                for (auto it = std::sregex_iterator(comments.begin(), comments.end(), cmd_re);
                     it != std::sregex_iterator(); ++it) {
                    if ((*it)[1] == "-") continue;
                    PacketRecord rec;
                    rec.cmd_id = parse_cmd_id((*it)[1].str());
                    rec.deobf_name = msg_name;
                    rec.raw_name = orig;
                    const auto idx = bundle.packets.size();
                    bundle.packets.push_back(rec);
                    bundle.packet_by_deobf[rec.deobf_name] = idx;
                    if (!rec.raw_name.empty()) bundle.packet_by_raw[rec.raw_name] = idx;
                    bundle.packets_by_cmd[rec.cmd_id].push_back(idx);
                }
            }
        }
    }

    if (!bundle.provenance_path.empty() && fs::is_regular_file(bundle.provenance_path)) {
        std::ifstream in(bundle.provenance_path);
        for (std::string line; std::getline(in, line);) {
            if (line.empty()) continue;
            try {
                const auto row = parse_profile_json(line);
                ProvenanceRecord p;
                p.kind = row.value("kind", std::string());
                p.original = row.value("original", std::string());
                p.original_name = row.value("original_name", std::string());
                p.name = row.value("name", std::string());
                p.grade = row.value("grade", std::string());
                p.source = row.value("source", std::string());
                p.score = row.value("score", 0.0);
                p.margin = row.value("margin", 0.0);
                p.certified = row.value("original_name_certified", false);
                if (row.contains("alternatives") && row.at("alternatives").is_array()) {
                    for (const auto& alt : row.at("alternatives")) {
                        if (alt.is_object() && alt.contains("name")) {
                            p.alternatives.push_back(alt.at("name").get<std::string>());
                        }
                    }
                }
                if (row.contains("alternative_names") && row.at("alternative_names").is_array()) {
                    for (const auto& name : row.at("alternative_names")) {
                        if (name.is_string()) p.alternatives.push_back(name.get<std::string>());
                    }
                }
                std::sort(p.alternatives.begin(), p.alternatives.end());
                p.alternatives.erase(std::unique(p.alternatives.begin(), p.alternatives.end()),
                                     p.alternatives.end());
                if (p.kind == "message") {
                    bundle.msg_provenance_by_raw[p.original] = p;
                    bundle.msg_provenance_by_name[p.name] = p;
                } else if (p.kind == "field") {
                    bundle.field_provenance_by_key[p.original] = p;
                } else if (p.kind == "enum") {
                    bundle.enum_provenance_by_raw[p.original] = p;
                }
            } catch (...) {
            }
        }
    }

    return bundle;
}

static const std::map<std::string, std::set<std::string>> stage_views{
    {"PostBeyondWorldPrepareShowDataNotify", {"costume_beyond_player_social_entry_list",
        "prepare_show_guid", "panoramic_single_world_prepare_info", "is_show",
        "post_beyond_world_prepare_show_data_avatar_type", "post_beyond_info"}},
    {"CostumeBeyondPlayerSocialEntry", {"beyond_player_social_info", "costume_info"}},
    {"BeyondDungeonSettleNotify", {"beyond_player_social_info_list", "beyond_level_name_info_list",
        "beyond_dungeon_info", "is_trial"}},
    {"BeyondDungeonInfo", {"beyond_config_id", "beyond_entry_id"}},
    {"BeyondLevelNameInfo", {"uid"}},
};
static const std::map<std::string, std::string> stage_packets{
    {"PostBeyondWorldPrepareShowDataNotify","POST_BEYOND_WORLD_PREPARE_SHOW_DATA_NOTIFY"},
    {"BeyondDungeonSettleNotify","BEYOND_DUNGEON_SETTLE_NOTIFY"},

    {"ReviveReq","BEYOND_STAGE_QUIT_REQ"},
};

static std::string stage_bindings(const DeobfBundle& ref) {
    std::ostringstream code;
    const auto emit_enum = [&](const std::string& type, const std::string& value, const char* symbol) {
        const auto& values = ref.enums.at(type)->value();
        const auto it = std::ranges::find_if(values, [&](const auto& v) {return v.name()==type+"_"+value;});
        require(it != values.end());
        code << "pub const " << symbol << ": i32 = " << it->number() << ";\n";
    };
    emit_enum("BeyondPlayerTeyvatType", "Beyond", "PLAYER_IN_BEYOND");
    emit_enum("BydPlayerDetailOnlineHallType", "Dungeon", "PLAYER_IN_DUNGEON");
    for (const auto& [name, constant] : stage_packets) {
        require(ref.packet_by_deobf.contains(name) && ref.messages.contains(name));
        const auto& packet = ref.packets.at(ref.packet_by_deobf.at(name));
        if (name.ends_with("Req")) {
            require(packet.direction == "C2S" && ref.messages.at(name)->field_size() == 0);
        } else {
            require(packet.direction == "S2C");
        }
        code << "pub const " << constant << ": u16 = " << packet.cmd_id << ";\n";
    }
    for (const auto& [name, fields] : stage_views) {
        const auto& descriptor = *ref.messages.at(name);
        code << "\n#[derive(Clone, PartialEq, Message)]\npub struct " << name << " {\n";
        for (const auto& key : fields) {
            auto it = std::ranges::find_if(descriptor.field(), [&](auto& f){return f.name()==key;});
            require(it != descriptor.field().end());
            auto kind = field_type_name(it->type());
            std::string type;
            if (kind=="message") {
                type = resolve_target_type_name(descriptor, *it, ref);
                if (type=="BeyondPlayerSocialInfo") type="FullBeyondPlayerSocialInfo";
                if (type=="PanoramicSingleWorldPrepareInfo") type="super::extended_features::"+type;
                if (type=="PostBeyondInfo") type="super::"+type;
            } else if (kind=="enum") {
                require(strip_leading_dot(it->type_name())=="PostBeyondWorldPrepareShowDataAvatarType");
                kind="enumeration = \"PrepareAvatarType\"";
                type="i32";
            } else if (kind=="uint32") type="u32";
            else if (kind=="uint64") type="u64";
            else if (kind=="bool") type="bool";
            else throw std::runtime_error("");
            if (it->label()==Field::LABEL_REPEATED) {
                kind+=", repeated";
                type="Vec<"+type+">";
            } else if (kind=="message") {
                kind+=", optional";
                type="Option<"+type+">";
            }
            code << "    #[prost(" << kind << ", tag = \"" << it->number() << "\")]\n"
                 << "    pub " << key << ": " << type << ",\n";
        }
        code << "}\n";
    }
    return code.str();
}

Json build_canonical_contract(const fs::path& workspace, const DeobfBundle& ref,
                              const fs::path& out_path) {
    const auto server_refs = extract_7250_server_cmds(workspace);
    std::map<unsigned, std::vector<ServerCmdRef>> refs_by_cmd;
    for (const auto& r : server_refs) refs_by_cmd[r.cmd_id].push_back(r);

    const auto sidecar = ref.root_dir / "wire_transforms.json";
    const auto baseline = read_json(sidecar).at("client_build").get<std::string>();
    const auto transforms = read_transforms(ref, sidecar, baseline);
    const auto stage_code = stage_bindings(ref);
    for (const auto& [name, constant] : stage_packets) {
        const auto id = ref.packets.at(ref.packet_by_deobf.at(name)).cmd_id;
        require(!refs_by_cmd.contains(id));
        refs_by_cmd[id].push_back({id,"astralia-protocol/beyond_stage.inc.rs",0,constant,{}});
    }

    Json packets = Json::array();
    std::queue<std::string> pending_msgs;
    std::set<std::string> visited_canonical_msgs, needed_enums;
    auto enqueue_msg = [&](const std::string& name) {
        require(ref.messages.contains(name));
        if (visited_canonical_msgs.insert(name).second) pending_msgs.push(name);
    };
    for (const auto* name : {"PacketHead", "UnionCmdNotify", "UnionCmd", "QueryRegionListHttpRsp",
                             "QueryCurrRegionHttpRsp", "RegionInfo", "RegionSimpleInfo"})
        enqueue_msg(name);

    auto normalize_ident = [](const std::string& name) {
        std::string out;
        out.reserve(name.size());
        for (char c : name) {
            if (c == '_') continue;
            if (c >= 'A' && c <= 'Z') out.push_back(static_cast<char>(c - 'A' + 'a'));
            else out.push_back(c);
        }
        return out;
    };
    std::set<std::string> used_packet_canon_names;
    for (const auto& [cmd, rlist] : refs_by_cmd) {
        auto bit = ref.packets_by_cmd.find(cmd);
        require(bit != ref.packets_by_cmd.end() && !bit->second.empty());
        auto chosen_idx = bit->second.front();
        if (bit->second.size() > 1) {
            std::set<std::size_t> matches;
            for (const auto& server : rlist)
                for (auto idx : bit->second)
                    if (normalize_ident(ref.packets[idx].deobf_name) == normalize_ident(server.symbol))
                        matches.insert(idx);
            require(matches.size() == 1);
            chosen_idx = *matches.begin();
        }
        const auto& rec = ref.packets[chosen_idx];
        const auto& name = rec.deobf_name;
        require(used_packet_canon_names.insert(name).second && ref.messages.contains(name));
        packets.push_back({
            {"canonical_cmd_id", cmd}, {"canonical_name", name}, {"direction", rec.direction},
            {"reference_proof_tier", rec.proof_tier}, {"rpc_partner_canonical", rec.rpc_partner_deobf},
            {"rpc_partner_source", rec.rpc_partner_source},
            {"server_symbol", rlist.front().symbol}, {"server_file", rlist.front().file},
        });
        enqueue_msg(name);
    }

    Json combat_cases = Json::array();
    if (auto eit = ref.enums.find("CombatTypeArgument"); eit != ref.enums.end()) {
        needed_enums.insert("CombatTypeArgument");
        for (const auto& v : eit->second->value()) {
            const auto target_msg = resolve_combat_arg_message(v.name(), ref);
            if (!target_msg.empty()) {
                combat_cases.push_back({
                    {"enum_value_name", v.name()},
                    {"canonical_value", v.number()},
                    {"message", target_msg},
                });
                enqueue_msg(target_msg);
            }
        }
    }

    Json ability_cases = Json::array();
    if (auto eit = ref.enums.find("AbilityInvokeArgument"); eit != ref.enums.end()) {
        needed_enums.insert("AbilityInvokeArgument");
        for (const auto& v : eit->second->value()) {
            const auto target_msg = resolve_ability_arg_message(v.name(), v.number(), ref);
            if (!target_msg.empty()) {
                ability_cases.push_back({
                    {"enum_value_name", v.name()},
                    {"canonical_value", v.number()},
                    {"message", target_msg},
                });
                enqueue_msg(target_msg);
            }
        }
    }

    Json messages = Json::object();
    while (!pending_msgs.empty()) {
        const auto canon_name = pending_msgs.front();
        pending_msgs.pop();
        const auto* desc = ref.messages.at(canon_name);
        auto serialized = serialize_descriptor_for_contract(canon_name, *desc, transforms);
        const auto view = stage_views.find(canon_name);
        if (view != stage_views.end()) {
            auto& fields = serialized.at("fields");
            fields.erase(std::remove_if(fields.begin(), fields.end(), [&](const Json& f) {
                return !view->second.contains(f.at("canonical_name").get<std::string>());
            }), fields.end());
        }

        Json dispatches = Json::array();
        if (canon_name == "CombatInvokeEntry" && !combat_cases.empty()) {
            dispatches.push_back({
                {"canonical_data_tag", 6},
                {"canonical_disc_tag", 7},
                {"enum_name", "CombatTypeArgument"},
                {"cases", combat_cases},
            });
        } else if (canon_name == "AbilityInvokeEntry" && !ability_cases.empty()) {
            dispatches.push_back({
                {"canonical_data_tag", 7},
                {"canonical_disc_tag", 3},
                {"enum_name", "AbilityInvokeArgument"},
                {"cases", ability_cases},
            });
        }
        if (!dispatches.empty()) {
            serialized["embedded_dispatches"] = std::move(dispatches);
        }

        for (const auto& f : desc->field()) {
            if (view != stage_views.end() && !view->second.contains(f.name())) continue;
            if (f.type() == Field::TYPE_MESSAGE) {
                const auto child_ref = resolve_target_type_name(*desc, f, ref);
                enqueue_msg(child_ref);
            } else if (f.type() == Field::TYPE_ENUM) {
                const auto ename = strip_leading_dot(f.type_name());
                if (ref.enums.contains(ename)) needed_enums.insert(ename);
            }
        }
        messages[canon_name] = std::move(serialized);
    }

    Json enums = Json::object();
    for (const auto& ename : needed_enums) {
        const auto* ed = ref.enums.at(ename);
        Json vals = Json::object();
        for (const auto& v : ed->value()) {
            vals[v.name()] = v.number();
        }
        enums[ename] = {{"canonical_name", ename}, {"values", std::move(vals)}};
    }

    const auto cmd_id = [&](const std::string& name) {
        require(used_packet_canon_names.contains(name));
        return ref.packets.at(ref.packet_by_deobf.at(name)).cmd_id;
    };
    const auto tag = [&](const std::string& name, const std::string& field) {
        const auto& fields = messages.at(name).at("fields");
        const auto it = std::ranges::find_if(fields, [&](const auto& row) { return row.at("canonical_name") == field; });
        require(it != fields.end());
        return it->at("canonical_tag");
    };
    Json contract{
        {"schema", "astralia.canonical-contract/2"},
        {"canonical_build", baseline},
        {"token_req_cmd_id", cmd_id("GetPlayerTokenReq")},
        {"packet_head_message", "PacketHead"},
        {"union_cmd", {
            {"canonical_cmd_id", cmd_id("UnionCmdNotify")},
            {"canonical_entries_tag", tag("UnionCmdNotify", "cmd_list")},
            {"canonical_entry_cmd_tag", tag("UnionCmd", "message_id")},
            {"canonical_entry_body_tag", tag("UnionCmd", "body")},
        }},
        {"packet_count", packets.size()},
        {"message_count", messages.size()},
        {"enum_count", enums.size()},
        {"packets", std::move(packets)},
        {"messages", std::move(messages)},
        {"enums", std::move(enums)},
    };

    contract = normalize_reference(workspace, std::move(contract));

    for (const auto& p : contract.at("packets")) {
        if (p.at("direction")!="C2S" || p.at("rpc_partner_source")!="client_wait_key") continue;
        const std::string name = p.at("rpc_partner_canonical");
        if (contract.at("messages").contains(name) || !ref.packet_by_deobf.contains(name)) continue;
        const auto& peer = ref.packets.at(ref.packet_by_deobf.at(name));
        if (peer.direction=="S2C" && peer.rpc_partner_source=="client_wait_key" &&
            p.at("canonical_name")==peer.rpc_partner_deobf && ref.messages.contains(name))
            contract["reference_wait_peers"][name] =
                serialize_descriptor_for_contract(name,*ref.messages.at(name),transforms);
    }
    if (!out_path.empty()) {
        fs::create_directories(out_path.parent_path());
        const auto generated = workspace / "server/astralia-protocol/src/canonical/beyond_stage.inc.rs";
        std::ofstream out(generated);
        out << stage_code;
        out.close();
        require(bool(out));
        write_json(out_path, contract);
    }
    return contract;
}

std::string detect_bundle_build(const fs::path&, const fs::path& input,
                                const DeobfBundle& bundle, const std::string& explicit_build) {
    const std::regex ver_re(R"re(([A-Z]{2,12})(?:Win)?([0-9]+\.[0-9]+\.[0-9]+))re");
    auto match_ver = [&](const std::string& s, bool exact) -> std::string {
        std::smatch m;
        const bool ok = exact ? std::regex_match(s, m, ver_re) : std::regex_search(s, m, ver_re);
        return ok ? (m[1].str() + "Win" + m[2].str()) : std::string{};
    };
    if (!explicit_build.empty()) {
        const auto b = match_ver(explicit_build, true);
        require(!b.empty());
        return b;
    }
    const auto sidecar = bundle.root_dir / "wire_transforms.json";
    if (fs::is_regular_file(sidecar)) {
        const auto b = match_ver(read_json(sidecar).at("client_build").get<std::string>(), true);
        if (!b.empty()) return b;
    }
    if (fs::is_regular_file(bundle.root_dir / "inputs.json")) {
        const auto b = match_ver(read_json(bundle.root_dir / "inputs.json").value("target_build", std::string()), true);
        if (!b.empty()) return b;
    }
    for (auto p = input; p.has_filename(); p = p.parent_path()) {
        const auto b = match_ver(p.filename().string(), false);
        if (!b.empty()) return b;
    }
    return {};
}

static std::string resource_digest(const fs::path& root,const fs::path& extension) {
    std::vector<fs::path> paths;
    for (const auto& entry:fs::recursive_directory_iterator(root)) {
        require(!entry.is_symlink());
        if (!entry.is_regular_file() || entry.path().extension()!=extension) continue;
        paths.push_back(entry.path());
    }
    require(!paths.empty());
    std::vector<std::string> hashes(paths.size());
    profile_for(paths.size(),4,[&](size_t i){hashes[i]=sha256(paths[i]);});
    Json files=Json::object();
    for (size_t i=0;i<paths.size();++i) {
        const auto path=paths[i].lexically_relative(root).generic_u8string();
        files[std::string(path.begin(),path.end())]=std::move(hashes[i]);
    }
    const auto bytes=files.dump();
    return sha256_bytes({bytes.begin(),bytes.end()});
}

static fs::path resource_layout(const fs::path& input,const Json& paths,const fs::path& output,
                                const fs::path& lua) {
    if (paths.empty() && lua.empty()) return input;
    const auto root=fs::canonical(input);
    fs::create_directories(output);
    auto link=[](const fs::path& src,const fs::path& dst) {
        fs::create_directories(dst.parent_path());
        std::error_code ec;
        fs::create_hard_link(src,dst,ec);
        if (ec) require(fs::copy_file(src,dst));
    };
    if (!lua.empty()) {
        require(fs::is_directory(lua/"Scene") && fs::is_directory(root/"Data") &&
            !fs::exists(root/"Lua") && !fs::exists(root/"Data/Lua"));
        std::error_code ec;
        fs::create_directory_symlink(fs::canonical(lua),output/"Lua",ec);
        if (ec) {
            for (const auto& entry:fs::recursive_directory_iterator(lua)) {
                require(!entry.is_symlink());
                if (entry.is_regular_file() && entry.path().extension()==".lua")
                    link(entry.path(),output/"Lua"/entry.path().lexically_relative(lua));
            }
        }
    }
    std::set<fs::path> branches;
    const auto safe=[](const fs::path& p) {
        return !p.empty() && !p.has_root_path() && p.lexically_normal()==p &&
            *p.begin()!=".." && p.extension()==".json";
    };
    for (const auto& [name,source]:paths.items()) {
        const fs::path target(name), relative(source.get<std::string>());
        require(safe(target) && safe(relative));
        auto from=root/"Data"/relative;
        require(fs::canonical(from)==from && fs::is_regular_file(from));
        const auto dest=fs::path("Data")/target;
        for (auto p=dest.parent_path();!p.empty();p=p.parent_path()) branches.insert(p);
        link(from,output/dest);
    }
    for (fs::recursive_directory_iterator it(root),last;it!=last;++it) {
        const auto path=it->path().lexically_relative(root);
        require(!it->is_symlink());
        if (it->is_directory()) {
            if (!branches.contains(path) && std::distance(path.begin(),path.end())<=3) {
                std::error_code ec;
                fs::create_directory_symlink(it->path(),output/path,ec);
                if (!ec) { it.disable_recursion_pending(); continue; }
            }
            fs::create_directories(output/path);
        } else {
            require(it->is_regular_file());
            link(it->path(),output/path);
        }
    }
    return output;
}

Json generate_enhanced_profile(const fs::path& workspace, const fs::path& input,
                               const ProfileInputs& supplied,
                               const std::string& explicit_build, const fs::path& explicit_output,
                               ProfileWorkspace& staging, bool force_overwrite, bool require_combat) {
    ProfileInputs extra_inputs=supplied;
    ResourceView view;
    Json resource_proof;
    const auto& raw_root=supplied.resources_dir;
    require(extra_inputs.resource_bindings.empty() || extra_inputs.resource_reference.empty());
    if (!extra_inputs.resource_reference.empty()) {
        require(!raw_root.empty() && !supplied.client_exe.empty());
        auto analyzer=workspace.parent_path()/"nyxora/deobf/build/resource-deobfuscator";
#ifdef _WIN32
        analyzer+=".exe";
#endif
        const auto dest=staging.path/"bindings";
        auto publication=extra_inputs.metadata_path;
        if (fs::is_regular_file(publication)) publication=publication.parent_path();
        if (publication.filename()=="metadata") publication=publication.parent_path();
        const auto args=std::vector<std::string>{analyzer.string(),"--publication",publication.string(),
            "--binary",extra_inputs.client_exe.string(),"--bindings",raw_root.string(),
            "--reference",extra_inputs.resource_reference.string(),"--out",dest.string()};
        require(fs::is_regular_file(analyzer) && run(args,staging.path/"binding.log")==0);
        extra_inputs.resource_bindings=dest/"resource-bindings.json";
    }
    const auto& translations = extra_inputs.translations;
    const auto& against = extra_inputs.against;

    std::vector<std::uint8_t> executable_bytes;
    std::shared_future<std::string> executable_hash;
    if (!extra_inputs.client_exe.empty())
        executable_hash = std::async(std::launch::async, [&] {
            if (raw_root.empty()) return sha256(extra_inputs.client_exe);
            executable_bytes = mizuki_analysis::PeImage::read_file(extra_inputs.client_exe.string());
            return sha256_bytes(executable_bytes);
        }).share();
    auto canonical_input = std::async(std::launch::async, [&] {
        return read_json(workspace / "update/canonical-contract.json");
    });

    std::optional<ResourceInputs> resource_inputs;
    const auto bundle = load_deobf_bundle(input, translations, staging.path / "work");
    require(!bundle.packets.empty());

    const auto build = detect_bundle_build(workspace, input, bundle, explicit_build);
    require(!build.empty());

    auto resolve_sidecar = [&](const fs::path& explicit_path, const char* filename) -> fs::path {
        if (!explicit_path.empty()) return explicit_path;
        if (!bundle.root_dir.empty() && fs::is_regular_file(bundle.root_dir / filename)) {
            return bundle.root_dir / filename;
        }
        return {};
    };
    const auto transforms_path = resolve_sidecar(extra_inputs.transforms_json, "wire_transforms.json");
    const auto crypto_path = resolve_sidecar(extra_inputs.crypto_json, "client_crypto.json");
    const auto symbols_path = resolve_sidecar(extra_inputs.symbols_json, "client_symbols.json");
    auto metadata_path = extra_inputs.metadata_path;
    if (metadata_path.empty()) {
        metadata_path = resolve_sidecar({}, "metadata/dump.cs");
        if (metadata_path.empty()) metadata_path = resolve_sidecar({}, "dump.cs");
    } else if (fs::is_directory(metadata_path)) {
        const auto nested = metadata_path / "metadata/dump.cs";
        metadata_path = fs::is_regular_file(nested) ? nested : metadata_path / "dump.cs";
    }
    require(metadata_path.empty() || fs::is_regular_file(metadata_path));

    const auto target_tx_by_name = read_transforms(bundle, transforms_path, build);

    const auto& proof = bundle.proof_report;
    const Json* damage_evidence = nullptr;
    if (proof.contains("shadowflow_solver") &&
        proof.at("shadowflow_solver").contains("shadow_toproto_attack_result")) {
        damage_evidence = &proof.at("shadowflow_solver").at("shadow_toproto_attack_result");
        require(damage_evidence->value("status", "") == "applied" && damage_evidence->contains("damage_roles"));
        const auto& roles = damage_evidence->at("damage_roles");
        const auto message = bundle.messages.find("AttackResult");
        require(message != bundle.messages.end());
        for (auto [role, name] : {std::pair{"hp", "damage"}, {"base", "attack_hit_impulse"},
                                  {"bonus", "attack_damage_ratio"}}) {
            const auto& fields = message->second->field();
            require(std::count_if(fields.begin(), fields.end(), [&](const auto& field) {
                return field.name() == name && field.number() == roles.at(role) &&
                       field.type() == google::protobuf::FieldDescriptorProto::TYPE_FLOAT;
            }) == 1);
        }
    }
    const auto receipt = read_json(transforms_path);
    const auto binary_hash = receipt.at("binary").at("sha256").get<std::string>();
    const auto bindings_path=resolve_sidecar(extra_inputs.resource_bindings,"resource-bindings.json");
    Json paths=Json::object();
    if (!raw_root.empty() && !bindings_path.empty()) {
        const auto bindings=read_json(bindings_path);
        require(bindings.at("schema")=="nyxora.resource-bindings/1" &&
            bindings.at("client_sha256")==binary_hash && bindings.at("metadata_sha256")==sha256(metadata_path) &&
            bindings.at("data_sha256")==resource_digest(raw_root/"Data",".json"));
        paths=bindings.at("paths");
        require(paths.is_object());
        resource_proof={{"sha256",sha256(bindings_path)},{"fields",bindings.at("fields").size()},
            {"data_sha256",bindings.at("data_sha256")},
            {"types",bindings.at("types").size()},{"paths",bindings.at("paths").size()},
            {"conflicts",bindings.at("conflicts").size()},{"reference_used",bindings.at("reference_used")},
            {"resource_receipt",bindings.at("resource_receipt")}};
    }
    require(!raw_root.empty() || (supplied.lua_root.empty() && supplied.resource_bindings.empty()));
    if (!raw_root.empty()) {
        extra_inputs.resources_dir=resource_layout(raw_root,paths,staging.path/"inputs",supplied.lua_root);
        if (!bindings_path.empty()) view.open(extra_inputs.resources_dir/"Data",bindings_path);
    }
    if (!extra_inputs.resources_dir.empty()) resource_inputs.emplace(extra_inputs.resources_dir);
    const auto verify_binary = [&binary_hash](const std::shared_future<std::string>& digest) {
        if (digest.valid())
            require(digest.get() == binary_hash);
    };

    auto image_input = std::async(std::launch::deferred, [&, digest = executable_hash] {
        verify_binary(digest);
        if (extra_inputs.resources_dir.empty())
            return mizuki_analysis::PeImage(extra_inputs.client_exe.string());
        return mizuki_analysis::PeImage(std::move(executable_bytes));
    }).share();
    auto ui_symbols = std::async(std::launch::async, [&] { return resolve_client_ui_symbols(metadata_path, bundle); });
    std::future<Json> wardrobe;
    if (!extra_inputs.resources_dir.empty()) {
        wardrobe = std::async(std::launch::async, [&, image_input] {
            return resolve_native_wardrobe(extra_inputs.client_exe, metadata_path, bundle, [&]() -> const auto& {
                return image_input.get();
            });
        });
    }
    auto verified_sidecar = [&](const fs::path& path) -> Json {
        if (path.empty()) return Json::object();
        const auto doc = read_json(path);
        require(doc.at("client_build") == build && (!doc.contains("binary") ||
                doc.at("binary").at("sha256") == binary_hash));
        return doc;
    };
    Json crypto_summary = verified_sidecar(crypto_path);
    Json resolved_symbols = verified_sidecar(symbols_path);
    const auto scene_entry_transform = target_tx_by_name.find({"PlayerEnterSceneNotify", "world_type"});
    const bool scene_entry_world_type_verified = scene_entry_transform != target_tx_by_name.end();

    std::map<std::pair<std::string, std::string>, unsigned> crypto_verified_tags;
    if (!crypto_path.empty()) {
        const auto& cdoc = crypto_summary;
        const auto c_schema = cdoc.value("schema", std::string());
        require(c_schema == "astralia.client-crypto/1");
        for (const auto& container_key : {"login_field_verification", "verified_fields", "token_fields"}) {
            if (cdoc.contains(container_key) && cdoc.at(container_key).is_object()) {
                for (const auto& [mname, mobj] : cdoc.at(container_key).items()) {
                    if (!mobj.is_object()) continue;
                    for (const auto& [fname, tval] : mobj.items()) {
                        unsigned tag = 0;
                        if (tval.is_number_unsigned()) {
                            tag = tval.get<unsigned>();
                        } else if (tval.is_object() && tval.contains("tag") && tval.at("tag").is_number_unsigned()) {
                            const auto conf = tval.value("confidence", std::string("verified"));
                            if (conf.starts_with("verified")) {
                                tag = tval.at("tag").get<unsigned>();
                            }
                        }
                        if (tag > 0) {
                            crypto_verified_tags[{mname, fname}] = tag;
                        }
                    }
                }
            }
        }
    }

    fs::path output = explicit_output.empty() ? (workspace / "profiles/generated" / build) : explicit_output;
    staging.check_output(output, {input, extra_inputs.translations, extra_inputs.against,
        extra_inputs.transforms_json, extra_inputs.crypto_json, extra_inputs.symbols_json,
        extra_inputs.metadata_path, extra_inputs.client_exe, raw_root, extra_inputs.combat_defaults,
        supplied.resource_reference,supplied.resource_bindings,supplied.lua_root});
    if (fs::exists(fs::symlink_status(output))) {
        require(force_overwrite);
    }
    const auto out_stage = staging.path / "out";
    fs::create_directories(out_stage);

    auto canonical = canonical_input.get();

    Json reference_fields = Json::object(), reference_types = Json::object();
    if (canonical.contains("canonical_vocabulary")) {
        auto reference = normalize_reference(workspace, canonical, true, &reference_fields, &reference_types);
        if (canonical.at("canonical_build") == build) canonical = std::move(reference);
    }

    for (const auto& p : bundle.all_protos) {
        const auto dest_name = (p == bundle.main_proto) ? fs::path("deobf.proto") : p.filename();
        std::ifstream input(p, std::ios::binary);
        std::ofstream output(out_stage / dest_name, std::ios::binary);
        std::string first;
        require(input && output && std::getline(input, first));
        if (!first.starts_with("// Generate by ")) output << first;
        output << '\n' << input.rdbuf();
        output.close();
        require(!input.bad() && output);
    }
    const auto desc_file = out_stage / "deobf.desc";
    const auto protoc_log = staging.path / "out_protoc.log";
    auto published_descriptor = std::async(std::launch::async, [&] {
        (void)compile_descriptor_set(out_stage / "deobf.proto", desc_file, protoc_log);
    });

    std::vector<PacketRecord> sorted_packets = bundle.packets;
    std::ranges::sort(sorted_packets, {}, [](const auto& p) { return std::pair{p.cmd_id, p.deobf_name}; });

    static constexpr auto zero_name = "ASTRALIA_CMD_ID_UNSPECIFIED";
    std::set<std::string> seen_names{zero_name};
    std::map<unsigned, unsigned> id_counts;
    Json catalog_rows = Json::array();
    for (const auto& p : sorted_packets) {
        require(seen_names.insert(p.deobf_name).second);
        ++id_counts[p.cmd_id];
        Json row{{"name", p.deobf_name}, {"cmd_id", p.cmd_id}};
        if (!p.raw_name.empty() && p.raw_name != p.deobf_name) {
            row["original_name"] = p.raw_name;
        }
        catalog_rows.push_back(std::move(row));
    }
    Json shared_ids = Json::array();
    for (const auto& [id, cnt] : id_counts) {
        if (cnt > 1) shared_ids.push_back(id);
    }
    write_json(out_stage / "packet-catalog.json", {
        {"schema", "astralia.packet-catalog/1"},
        {"client_build", build},
        {"packets", std::move(catalog_rows)},
    });

    Json enum_case_collisions = Json::array();
    {
        auto proto_enum_canonical_key = [](const std::string& name) {
            std::string key;
            key.reserve(name.size());
            for (char c : name) {
                if (c == '_') continue;
                if (c >= 'A' && c <= 'Z') key.push_back(static_cast<char>(c - 'A' + 'a'));
                else key.push_back(c);
            }

            if (key.starts_with("cmdid") && key.size() > 5) key.erase(0, 5);
            return key;
        };
        std::map<std::string, std::pair<std::string, unsigned>> seen_enum_keys;
        seen_enum_keys[proto_enum_canonical_key(zero_name)] = {zero_name, 0};

        std::ofstream pf(out_stage / "packet-ids.proto");
        pf << "syntax = \"proto3\";\n\npackage astralia.catalog;\n\n"
           << "// " << build << " (generated by astralia-update)\n"
           << "enum CmdId {\n";
        if (!shared_ids.empty()) pf << "  option allow_alias = true;\n\n";
        pf << "  " << zero_name << " = 0;\n";
        for (const auto& p : sorted_packets) {
            std::string emit_name = p.deobf_name;
            const auto key = proto_enum_canonical_key(emit_name);
            auto it = seen_enum_keys.find(key);
            bool renamed_for_enum = false;
            if (it != seen_enum_keys.end() && it->second.second != p.cmd_id) {
                emit_name = p.deobf_name + "_CMD_" + std::to_string(p.cmd_id);
                renamed_for_enum = true;
                enum_case_collisions.push_back({
                    {"name", p.deobf_name},
                    {"cmd_id", p.cmd_id},
                    {"emitted_enum_name", emit_name},
                    {"conflicts_with", it->second.first},
                    {"conflicts_with_cmd_id", it->second.second},
                });
            } else if (it == seen_enum_keys.end()) {
                seen_enum_keys.emplace(key, std::pair{p.deobf_name, p.cmd_id});
            }
            pf << "  " << emit_name << " = " << p.cmd_id << ";";
            if (renamed_for_enum || !p.raw_name.empty() || !p.direction.empty() || !p.proof_tier.empty()) {
                pf << "  //";
                if (renamed_for_enum) pf << " ProtoName: " << p.deobf_name;
                if (!p.raw_name.empty() && p.raw_name != p.deobf_name) pf << " Original: " << p.raw_name;
                if (!p.direction.empty()) pf << " [" << p.direction << "]";
                if (!p.proof_tier.empty()) pf << " (" << p.proof_tier << ")";
            }
            pf << '\n';
        }
        pf << "}\n";
        pf.close();
        require(bool(pf));
        const auto id_log = staging.path / "ids.log";
        const auto id_desc = staging.path / "ids.desc";
        if (run({"protoc", "--proto_path=" + out_stage.string(),
                 "--descriptor_set_out=" + id_desc.string(),
                 (out_stage / "packet-ids.proto").string()}, id_log) != 0) {
            throw std::runtime_error("");
        }
    }

    published_descriptor.get();
    require(canonical.at("schema") == "astralia.canonical-contract/2");
    const bool same_build = canonical.at("canonical_build") == build;
    require(bundle.packet_by_deobf.size() == bundle.packets.size());
    auto selected = canonical;
    ProfileAliases aliases;
    const auto& proofs = bundle.proof_report.at("evaluation").at("artifacts");

    if (proofs.contains("input-identities.json")) {
        const auto index = bundle.root_dir / "input-identities.json";
        require(fs::is_regular_file(index) && sha256(index) == proofs.at("input-identities.json").at("sha256").get<std::string>());
        const auto identities = read_json(index);
        for (const auto& [source, identity] : identities.at("files").items()) {
            const auto filename = fs::path(source).filename();
            if (filename=="packet-field-producers.jsonl" || filename=="client-events.jsonl") {
                const auto native=bundle.root_dir.parent_path()/"native"/filename;
                if(fs::is_regular_file(native)) require(sha256(native)==identity.at("sha256").get<std::string>());
            }
            if (filename != "rpc-eventbus-evidence.jsonl" && filename != "shadowflow-evidence.json") continue;
            const auto evidence = bundle.root_dir.parent_path() / "native" / filename;
            require(fs::is_regular_file(evidence) && sha256(evidence) == identity.at("sha256").get<std::string>());
            if (filename == "shadowflow-evidence.json")
                verify_list_writes(bundle, read_json(evidence).at("field_sinks"));
        }
    }
    if (!bundle.provenance_path.empty())
        require(proofs.at("provenance.jsonl").at("sha256") == sha256(bundle.provenance_path));
    Json targets = Json::object();
    for (const auto& [name, descriptor] : bundle.messages)
        targets[name] = serialize_descriptor_for_contract(name, *descriptor, {});
    aliases.select_contract(selected, targets, bundle, target_tx_by_name, same_build, reference_fields, reference_types);
    if (!same_build) paired_scalar_roles(aliases,selected.at("messages"),bundle,metadata_path);
    const auto& canon_messages = selected.at("messages");
    const auto& canon_packets = selected.at("packets");
    const auto& canon_enums = selected.at("enums");
    auto& issues = aliases.issues;
    for (const auto& [key, tag] : crypto_verified_tags) {
        if (!canon_messages.contains(key.first))
            issues["unmapped_crypto_tags"].push_back(key.first + "." + key.second);
    }
    if (!crypto_path.empty()) {
        const bool framing_ok = crypto_summary.contains("packet_framing") &&
            crypto_summary.at("packet_framing").value("standard_magic_unchanged", false);
        const bool mt64_ok = crypto_summary.contains("crypto_constants") &&
            crypto_summary.at("crypto_constants").contains("mt64") &&
            crypto_summary.at("crypto_constants").at("mt64").value("standard_mt19937_64", false);
        if (!framing_ok || !mt64_ok) {
            issues["unverified_crypto_invariants"].push_back({
                {"file", crypto_path.filename().string()},
                {"standard_magic_unchanged", framing_ok},
                {"standard_mt19937_64", mt64_ok},
            });
        }
        if (crypto_verified_tags.empty()) {
            if (!canon_messages.contains("GetPlayerTokenReq") || !canon_messages.contains("GetPlayerTokenRsp")) {
                issues["unverified_login_fields"].push_back(crypto_path.filename().string());
            } else {
                aliases.diagnostics["login_field_verification"] = {
                    {"file", crypto_path.filename().string()},
                    {"status", "sidecar_empty_verified_via_contract"},
                };
            }
        }
    }
    verify_binary(executable_hash);
    auto wall_effect = std::async(extra_inputs.resources_dir.empty() ? std::launch::deferred : std::launch::async,
                                  resolve_wall_effect, extra_inputs.resources_dir);
    bool resources_enabled = !extra_inputs.resources_dir.empty();
    fs::path combat_defaults;
    Json optional_omissions = Json::object();
    Json profile_diagnostics = aliases.diagnostics;
    if (!resource_proof.is_null()) profile_diagnostics["resource_bindings"]=resource_proof;
    if (!supplied.lua_root.empty())
        profile_diagnostics["lua"]={{"source","external"},{"build_verified",false},
            {"sha256",resource_digest(supplied.lua_root,".lua")}};
    profile_diagnostics["hit_damage"] = damage_evidence ? *damage_evidence :
        Json{{"status","legacy_receipt_without_native_damage_evidence"}};
    require(extra_inputs.combat_defaults.empty() || resources_enabled);
    if (resources_enabled) {
        const auto& root = extra_inputs.resources_dir;
        const auto data = fs::is_directory(root / "Data/_ExcelBinOutput") ? root / "Data" : root;
        for (const auto& dir : {"_ExcelBinOutput", "_BinOutput"}) {
            if (!fs::is_directory(data / dir)) {
                issues["missing_resource_directories"].push_back((data / dir).string());
                resources_enabled = false;
            }
        }
        const auto defaults = data / "_BinOutput/Common/ConfigGlobalCombat.json";
        const auto asset_path=[&](const fs::path& path) {
            return path.lexically_relative(root).generic_string();
        };
        if (resources_enabled && !fs::is_regular_file(defaults)) {
            if (fs::is_regular_file(extra_inputs.combat_defaults)) {
                combat_defaults = extra_inputs.combat_defaults;
                profile_diagnostics["combat_defaults"] = {
                    {"source", "supplied_reference"},
                    {"missing_target_file", asset_path(defaults)},
                    {"reference", combat_defaults.string()},
                    {"sha256", sha256(combat_defaults)},
                };
            } else if (!extra_inputs.combat_defaults.empty()) {
                issues["missing_resource_defaults"].push_back({
                    {"missing", defaults.string()},
                    {"missing_reference", extra_inputs.combat_defaults.string()},
                    {"action", "skipped_resource_compilation"},
                });
                resources_enabled = false;
            } else {
                const auto team_abilities = data / "_BinOutput/Ability/Temp/ConfigAbility_Team.json";
                const auto default_avatars = data / "_BinOutput/Ability/Temp/AvatarAbilities/ConfigAbility_Avatar_AllDefault.json";
                if (fs::is_regular_file(team_abilities) && fs::is_regular_file(default_avatars)) {
                    profile_diagnostics["combat_defaults"] = {
                        {"source", "derived_from_target_ability_temp"},
                        {"missing_target_file", asset_path(defaults)},
                        {"team_source", asset_path(team_abilities)},
                        {"avatar_source", asset_path(default_avatars)},
                    };
                } else {
                    issues["missing_resource_defaults"].push_back({
                        {"missing", defaults.string()},
                        {"missing_team_source", team_abilities.string()},
                        {"missing_avatar_source", default_avatars.string()},
                        {"action", "skipped_resource_compilation"},
                    });
                    resources_enabled = false;
                }
            }
        }
    }
    Json native_wardrobe = Json::object();
    if (resources_enabled && (issues.empty() || extra_inputs.allow_partial || !same_build)) {
        try {
            native_wardrobe = wardrobe.get();
        } catch (const std::runtime_error& error) {
            if (!extra_inputs.allow_partial) throw;
            issues["wardrobe"].push_back(nullptr);
        }
    }

    if (!same_build && !issues.empty()) {
        static const std::set<std::string> core_protocol_files = {
            "astralia-protocol/mod.rs",
            "astralia-protocol/union.rs",
            "astralia-protocol/world.rs",
            "astralia-protocol/party.rs",
            "astralia-protocol/equipment.rs",
            "astralia-protocol/gacha.rs",
            "astralia-protocol/chat.rs",
            "astralia-protocol/maps.rs",
            "astralia-protocol/availability.rs",
            "astralia-protocol/native_abilities.rs",
            "astralia-protocol/scene_context.rs",
            "astralia-protocol/cosmetics.rs",
            "astralia-protocol/journal.rs",
            "astralia-protocol/coop.rs",
        };
        static const std::set<std::string> core_envelopes = {
            "PacketHead", "UnionCmdNotify", "UnionCmd",
            "QueryRegionListHttpRsp", "QueryCurrRegionHttpRsp",
            "RegionInfo", "RegionSimpleInfo",
        };

        std::set<std::string> active_server_symbols;
        const auto server_src = workspace / "server/astralia-server/src";
        if (fs::is_directory(server_src)) {
            for (const auto& entry : fs::recursive_directory_iterator(server_src)) {
                if (!entry.is_regular_file() || entry.path().extension() != ".rs") continue;
                std::ifstream in(entry.path());
                std::string line;
                bool pending_cfg_test = false;
                int skip_brace_depth = 0;
                while (std::getline(in, line)) {
                    auto trim_start = line.find_first_not_of(" \t\r\n");
                    const std::string_view trimmed = (trim_start == std::string::npos)
                        ? std::string_view{} : std::string_view(line).substr(trim_start);
                    auto count_braces = [](std::string_view s) {
                        int delta = 0;
                        bool in_str = false;
                        for (std::size_t i = 0; i < s.size(); ++i) {
                            if (s[i] == '"' && (i == 0 || s[i - 1] != '\\')) in_str = !in_str;
                            if (in_str) continue;
                            if (i + 1 < s.size() && s[i] == '/' && s[i + 1] == '/') break;
                            if (s[i] == '{') ++delta;
                            else if (s[i] == '}') --delta;
                        }
                        return delta;
                    };
                    if (skip_brace_depth > 0) {
                        skip_brace_depth += count_braces(trimmed);
                        if (skip_brace_depth < 0) skip_brace_depth = 0;
                        continue;
                    }
                    if (pending_cfg_test) {
                        if (trimmed.empty() || trimmed.starts_with("//") || trimmed.starts_with("#[")) {
                            continue;
                        }
                        const int delta = count_braces(trimmed);
                        if (delta > 0) {
                            skip_brace_depth = delta;
                            pending_cfg_test = false;
                            continue;
                        }
                        if (trimmed.find(';') != std::string_view::npos) {
                            pending_cfg_test = false;
                            continue;
                        }

                        continue;
                    }
                    if (trimmed.find("#[cfg(test)]") != std::string_view::npos) {
                        const int delta = count_braces(trimmed);
                        if (delta > 0) {
                            skip_brace_depth = delta;
                        } else if (trimmed.find(';') == std::string_view::npos) {
                            pending_cfg_test = true;
                        }
                        continue;
                    }
                    collect_server_symbols(line, active_server_symbols);
                }
            }
        }
        std::map<unsigned, std::pair<std::string, std::string>> cmd_to_server_origin;
        for (const auto& cp : canonical.at("packets")) {
            cmd_to_server_origin[cp.at("canonical_cmd_id").get<unsigned>()] = {
                cp.value("server_file", std::string{}),
                cp.value("server_symbol", std::string{}),
            };
        }
        Json blocking_unresolved = Json::array();
        Json optional_unresolved = Json::array();
        if (issues.contains("unresolved_packets")) {
            for (const auto& row : issues.at("unresolved_packets")) {
                const unsigned cmd = row.at("canonical_cmd_id").get<unsigned>();
                const auto origin_it = cmd_to_server_origin.find(cmd);
                const std::string sfile = origin_it != cmd_to_server_origin.end() ? origin_it->second.first : "";
                const std::string ssym = origin_it != cmd_to_server_origin.end() ? origin_it->second.second : "";
                bool hard_conflict = false;
                for (const auto& r : row.at("reasons")) {
                    const auto rs = r.get<std::string>();
                    if (rs == "cmd_id" || rs == "direction") hard_conflict = true;
                }
                const bool is_core_file = core_protocol_files.contains(sfile);
                const bool is_active = active_server_symbols.empty() || ssym.empty() || active_server_symbols.contains(ssym);
                if (hard_conflict || (is_core_file && is_active)) {
                    blocking_unresolved.push_back(row);
                } else {
                    Json opt = row;
                    if (!sfile.empty()) opt["server_file"] = sfile;
                    if (!ssym.empty()) opt["server_symbol"] = ssym;
                    if (is_core_file && !is_active) opt["unreferenced_in_server"] = true;
                    optional_unresolved.push_back(std::move(opt));
                }
            }
            if (!optional_unresolved.empty()) optional_omissions["unresolved_packets"] = std::move(optional_unresolved);
            if (blocking_unresolved.empty()) issues.erase("unresolved_packets");
            else issues["unresolved_packets"] = std::move(blocking_unresolved);
        }

        for (const auto& env : core_envelopes) {
            if (!canon_messages.contains(env)) {
                issues["missing_core_envelopes"].push_back(env);
            }
        }

        const std::size_t total_pkts = canonical.at("packets").size();
        const std::size_t resolved_pkts = canon_packets.size();
        if (total_pkts > 0 && resolved_pkts * 10 < total_pkts * 9) {
            issues["low_contract_coverage"].push_back({
                {"resolved", resolved_pkts}, {"total", total_pkts}, {"minimum_percent", 90},
            });
        }

        if (!issues.contains("unresolved_packets") && !issues.contains("missing_core_envelopes")) {
            for (const char* k : {"missing_messages", "missing_fields", "blocked_dependencies"}) {
                if (issues.contains(k)) {
                    optional_omissions[k] = std::move(issues.at(k));
                    issues.erase(k);
                }
            }
            if (issues.contains("incompatible_fields")) {
                std::set<std::string> core_reachable_msgs = core_envelopes;
                std::vector<std::string> work(core_envelopes.begin(), core_envelopes.end());
                for (const auto& cp : canonical.at("packets")) {
                    const std::string sfile = cp.value("server_file", std::string{});
                    const std::string ssym = cp.value("server_symbol", std::string{});
                    const bool is_core_file = core_protocol_files.contains(sfile);
                    const bool is_active = active_server_symbols.empty() || ssym.empty() || active_server_symbols.contains(ssym);
                    if (is_core_file && is_active) {
                        const std::string m = cp.at("canonical_name").get<std::string>();
                        if (core_reachable_msgs.insert(m).second) work.push_back(m);
                    }
                }
                const auto& all_cmsgs = canonical.at("messages");
                while (!work.empty()) {
                    const auto cur = std::move(work.back());
                    work.pop_back();
                    if (!all_cmsgs.contains(cur)) continue;
                    for (const auto& cf : all_cmsgs.at(cur).at("fields")) {
                        if (aliases.deprecated_fields.contains({cur, cf.at("canonical_name").get<std::string>()})) continue;
                        if (cf.at("type") == "message" && cf.contains("type_name")) {
                            const std::string sub = cf.at("type_name").get<std::string>();
                            if (core_reachable_msgs.insert(sub).second) work.push_back(sub);
                        }
                    }
                }
                Json blocking_incompat = Json::array();
                Json optional_incompat = Json::array();
                for (const auto& row : issues.at("incompatible_fields")) {
                    const auto path = row.get<std::string>();
                    const auto dot = path.find('.');
                    const std::string owner = (dot == std::string::npos) ? path : path.substr(0, dot);
                    if (core_reachable_msgs.contains(owner)) blocking_incompat.push_back(row);
                    else optional_incompat.push_back(row);
                }
                if (!optional_incompat.empty()) optional_omissions["incompatible_fields"] = std::move(optional_incompat);
                if (blocking_incompat.empty()) issues.erase("incompatible_fields");
                else issues["incompatible_fields"] = std::move(blocking_incompat);
            }
        }
    }
    const bool partial = !issues.empty();
    Json issue_counts = Json::object();
    for (const auto& [key, rows] : issues.items()) issue_counts[key] = rows.size();
    Json optional_omission_counts = Json::object();
    for (const auto& [key, rows] : optional_omissions.items()) optional_omission_counts[key] = rows.size();
    require(!partial || extra_inputs.allow_partial);
    if (partial && fs::exists(output)) {
        require(fs::is_regular_file(output / "manifest.json"));
        const auto previous = read_json(output / "manifest.json");
        require(previous.at("client_build") == build && !previous.value("deployable", true));
        require(resources_enabled || !previous.value("resources_enabled",false));
    }
    fs::create_directories(output.parent_path());
    if (!symbols_path.empty()) {
        const auto sym_schema = resolved_symbols.value("schema", std::string());
        require(sym_schema == "astralia.client-symbols/1");
    } else if (!metadata_path.empty()) {
        resolved_symbols = resolve_symbols_from_dump_cs(metadata_path, build);
    }

    const Json no_tables = Json::object();
    const auto& excel_tables = resolved_symbols.contains("excel_tables") ? resolved_symbols.at("excel_tables") : no_tables;

    std::future<ProfileCatalogs> base_catalogs;
    if (resources_enabled) {
        fs::create_directories(out_stage / "resources");
        base_catalogs = std::async(std::launch::async, [&] {
            auto catalogs=compile_base_catalogs(workspace, extra_inputs.resources_dir, bundle, build,
                                         out_stage / "resources", combat_defaults, metadata_path, *resource_inputs, excel_tables);
            const auto rel=fs::absolute(raw_root).lexically_relative(workspace);
            catalogs.summary["source_root"]=(rel.empty()?raw_root.filename():rel).generic_string();
            return catalogs;
        });
    }

    const auto placement_source = workspace / "update/inputs/world-placements.json";
    auto placement_task = std::async(std::launch::async, [&] {
        return compile_placements(workspace, placement_source, extra_inputs.resources_dir, metadata_path,
                                  bundle, canonical, resources_enabled ? &*resource_inputs : nullptr);
    });
    struct ResolvedPacket {
        unsigned canonical_cmd_id = 0;
        unsigned target_cmd_id = 0;
        std::string canonical_name;
        std::string target_name;
        std::string target_raw_name;
        std::string direction;
        std::string match_mode;
        std::string proof_tier;
        std::string provenance_grade;
        std::string server_symbol;
        std::string server_file;
        std::string diagnosis;
    };

    std::vector<ResolvedPacket> resolved_packets;
    std::set<unsigned> claimed_server_cmds;
    std::set<unsigned> claimed_target_cmds;

    for (const auto& cp : canon_packets) {
        ResolvedPacket rp;
        rp.canonical_cmd_id = cp.at("canonical_cmd_id").get<unsigned>();
        rp.canonical_name = cp.at("canonical_name").get<std::string>();
        rp.direction = cp.value("direction", std::string());
        rp.server_symbol = cp.value("server_symbol", std::string());
        rp.server_file = cp.value("server_file", std::string());
        const auto it = bundle.packet_by_deobf.find(aliases.message(rp.canonical_name));
        require(it != bundle.packet_by_deobf.end());
        const auto& rec = bundle.packets.at(it->second);
        require(canon_messages.contains(rp.canonical_name) && claimed_server_cmds.insert(rp.canonical_cmd_id).second &&
                rec.direction == rp.direction && claimed_target_cmds.insert(rec.cmd_id).second &&
                (!same_build || rec.cmd_id == rp.canonical_cmd_id));
        const auto source = cp.at("rpc_partner_source").get<std::string>();
        if (source == "client_wait_key" || source == "client_operation_context") {
            require((rec.rpc_partner_source == "client_wait_key" || rec.rpc_partner_source == "client_operation_context") &&
                    aliases.message(cp.at("rpc_partner_canonical")) == rec.rpc_partner_deobf);
        }
        rp.target_cmd_id = rec.cmd_id;
        rp.target_name = rec.deobf_name;
        rp.target_raw_name = rec.raw_name;
        rp.proof_tier = rec.proof_tier;
        rp.match_mode = rp.target_name == rp.canonical_name ? "exact_name" : "verified_alias";
        if (auto pit = bundle.msg_provenance_by_name.find(rec.deobf_name); pit != bundle.msg_provenance_by_name.end()) {
            rp.provenance_grade = pit->second.grade;

            const auto& proof = pit->second;
            if (!proof.certified && rp.direction == "S2C" && !proof.alternatives.empty()) {
                auto map_contract = [&](const std::string& name) {
                    std::map<std::string, std::string> fields;
                    auto message = bundle.messages.find(name);
                    if (message == bundle.messages.end()) return fields;
                    bool has_map = false;
                    for (const auto& f : message->second->field()) {
                        const auto* map = find_nested_map_entry(*message->second, f.type_name());
                        if (map && map->field_size() == 2) {
                            fields[f.name()] = "map:" + field_type_name(map->field(0).type()) + ":" +
                                               field_type_name(map->field(1).type());
                            has_map = true;
                        } else {
                            fields[f.name()] = std::to_string(f.label()) + ":" + field_type_name(f.type()) + f.type_name();
                        }
                    }
                    if (!has_map) fields.clear();
                    return fields;
                };
                const auto shape = map_contract(proof.name);
                if (!shape.empty()) for (const auto& rival : proof.alternatives) {
                    if (rival == proof.name || !bundle.packet_by_deobf.contains(rival) ||
                        bundle.packets.at(bundle.packet_by_deobf.at(rival)).direction != rp.direction ||
                        map_contract(rival) != shape) continue;
                    rp.diagnosis = "Map update semantics unverified. Same fields as " + rival;
                    profile_diagnostics["ambiguous_map_notifications"][proof.name].push_back(rival);
                }
            }
        }
        resolved_packets.push_back(std::move(rp));
    }

    Json wire_enums = Json::object();
    std::map<std::string, std::map<int, int>> enum_canon_to_target;
    for (const auto& [ename, eobj] : canon_enums.items()) {
        Json c2t = Json::object();
        std::map<int, int> cmap;
        auto teit = bundle.enums.find(aliases.enum_name(ename));
        require(teit != bundle.enums.end());
        {
            std::map<std::string, int> tvals;
            for (const auto& tv : teit->second->value()) tvals[tv.name()] = tv.number();
            for (const auto& [vname, cnum_j] : eobj.at("values").items()) {
                const int cnum = cnum_j.get<int>();
                if (auto vit = tvals.find(vname); vit != tvals.end()) {
                    require(!same_build || cnum == vit->second);
                    cmap[cnum] = vit->second;
                    c2t[std::to_string(cnum)] = vit->second;
                } else {
                    throw std::runtime_error("");
                }
            }
        }
        enum_canon_to_target[ename] = std::move(cmap);
        wire_enums[ename] = {{"canonical_to_target", std::move(c2t)}};
    }

    Json wire_messages = Json::object();
    Json field_discrepancies = Json::array();
    Json scalar_transform_rows = Json::array();
    unsigned total_fields = 0;
    unsigned fields_exact_name = 0;
    unsigned fields_crypto_verified = 0;
    unsigned fields_fallback_matched = 0;
    unsigned fields_tag_changed = 0;
    std::size_t canonical_field_count = 0;
    for (const auto& msg : canonical.at("messages")) canonical_field_count += msg.at("fields").size();
    unsigned scalar_transforms_changed = 0;
    bool all_identity = true;

    for (const auto& [cname, cmsg] : canon_messages.items()) {
        const auto tname = aliases.message(cname);
        require(bundle.messages.contains(tname));
        const auto* tdesc = bundle.messages.at(tname);
        require(is_map_entry(*tdesc) == cmsg.at("is_map_entry"));
        const auto& cfields = cmsg.at("fields");

        std::map<std::string, const Field*> tf_by_name;
        for (const auto& tf : tdesc->field()) tf_by_name.emplace(tf.name(), &tf);
        Json rule_fields = Json::array();

        for (const auto& cf : cfields) {
            const std::string cfname = cf.at("canonical_name").get<std::string>();
            if (aliases.deprecated_fields.contains({cname, cfname})) continue;
            ++total_fields;
            const unsigned ctag = cf.at("canonical_tag").get<unsigned>();
            const std::string ctype = cf.at("type").get<std::string>();
            const int cwt = cf.at("wire_type").get<int>();
            const bool crep = cf.at("repeated").get<bool>();

            const auto it = tf_by_name.find(aliases.field(cname, cfname));
            const auto where = cname + "." + cfname;
            require(it != tf_by_name.end());
            const auto* matched = it->second;
            const unsigned ttag = static_cast<unsigned>(matched->number());
            require((!same_build || ttag == ctag) && field_type_name(matched->type()) == ctype &&
                    (matched->label() == Field::LABEL_REPEATED) == crep &&
                    strip_leading_dot(matched->type_name()) == (ctype == "enum" ?
                        aliases.enum_name(cf.at("type_name")) : aliases.message(cf.value("type_name", std::string{}))) &&
                    matched->has_oneof_index() == cf.contains("oneof_index") &&
                    (!matched->has_oneof_index() || matched->oneof_index() == cf.at("oneof_index")) &&
                    (find_nested_map_entry(*tdesc, matched->type_name()) != nullptr) == cf.at("is_map"));
            if (auto crypto = crypto_verified_tags.find({cname, cfname}); crypto != crypto_verified_tags.end()) {
                require(crypto->second == ttag);
                ++fields_crypto_verified;
            }
            if (cfname == matched->name()) ++fields_exact_name;
            else {
                ++fields_fallback_matched;
                field_discrepancies.push_back({{"message",cname}, {"tag",ttag},
                    {"canonical_field_name",cfname},{"target_field_name",matched->name()},
                    {"provenance_grade","descriptor_alias"}});
            }
            if (ctag != ttag) {
                ++fields_tag_changed;
                all_identity = false;
            }

            std::string kind = "scalar";
            std::string ref_name;
            if (ctype == "message" || ctype == "enum") {
                ref_name = cf.at("type_name").get<std::string>();
                require((ctype == "message" ? canon_messages : canon_enums).contains(ref_name));
                kind = ctype;
            } else if (ctype == "bytes") {
                kind = "bytes";
            }

            Json fr{
                {"canonical_tag", ctag},
                {"target_tag", ttag},
                {"wire_type", cwt},
                {"kind", kind},
            };
            if (!ref_name.empty()) fr["ref_name"] = ref_name;

            const auto tx = target_tx_by_name.find({tname, matched->name()});
            require(tx != target_tx_by_name.end() || !cf.value("requires_transform", false));
            if (tx != target_tx_by_name.end()) {
                fr["target_transform"] = tx->second;
                ++scalar_transforms_changed;
                all_identity = false;
                scalar_transform_rows.push_back({
                    {"message", cname}, {"field", cfname}, {"canonical_tag", ctag}, {"target_tag", ttag},
                    {"canonical_transform", nullptr}, {"target_transform", tx->second}, {"changed", true},
                });
            }
            rule_fields.push_back(std::move(fr));
        }

        Json rule_dispatches = Json::array();
        if (cmsg.contains("embedded_dispatches") && cmsg.at("embedded_dispatches").is_array()) {
            for (const auto& ed : cmsg.at("embedded_dispatches")) {
                const unsigned c_data = ed.at("canonical_data_tag").get<unsigned>();
                const unsigned c_disc = ed.at("canonical_disc_tag").get<unsigned>();
                unsigned t_data = 0, t_disc = 0;
                for (const auto& rf : rule_fields) {
                    if (rf.at("canonical_tag") == c_data && rf.at("kind") == "bytes") t_data = rf.at("target_tag");
                    if (rf.at("canonical_tag") == c_disc && rf.at("kind") == "enum" &&
                        rf.at("ref_name") == ed.at("enum_name")) t_disc = rf.at("target_tag");
                }
                require(t_data && t_disc);
                const auto& emap = enum_canon_to_target.at(ed.at("enum_name").get<std::string>());
                Json cases = Json::array();
                for (const auto& c : ed.at("cases")) {
                    const int cval = c.at("canonical_value").get<int>();
                    const auto mname = c.at("message").get<std::string>();
                    require(canon_messages.contains(mname) && emap.contains(cval));
                    cases.push_back({{"canonical_value", cval}, {"target_value", emap.at(cval)}, {"message", mname}});
                }
                rule_dispatches.push_back({
                    {"canonical_data_tag", c_data},
                    {"target_data_tag", t_data},
                    {"canonical_disc_tag", c_disc},
                    {"target_disc_tag", t_disc},
                    {"cases", std::move(cases)},
                });
            }
        }

        Json mrule{
            {"target_name", tname},
            {"fields", std::move(rule_fields)},
        };
        if (!rule_dispatches.empty()) mrule["embedded_dispatches"] = std::move(rule_dispatches);
        wire_messages[cname] = std::move(mrule);
    }

    const auto skipped_crypto = issues.contains("unmapped_crypto_tags") ? issues.at("unmapped_crypto_tags").size() : 0;
    require(fields_crypto_verified + skipped_crypto == crypto_verified_tags.size());

    Json wire_packets = Json::array();
    const auto token = bundle.packet_by_deobf.find(aliases.message("GetPlayerTokenReq"));
    require(token != bundle.packet_by_deobf.end());
    unsigned token_req_target_cmd = bundle.packets.at(token->second).cmd_id;
    unsigned union_target_cmd = 0;
    unsigned exact_packets = 0;
    unsigned fallback_packets = 0;
    const auto unresolved_packets = canonical.at("packets").size() - resolved_packets.size();
    unsigned cmd_id_changed_packets = 0;

    for (const auto& rp : resolved_packets) {
        if (rp.match_mode == "exact_name") ++exact_packets;
        else ++fallback_packets;
        if (rp.canonical_cmd_id != rp.target_cmd_id) {
            ++cmd_id_changed_packets;
            all_identity = false;
        }
        if (rp.canonical_cmd_id == canonical.at("token_req_cmd_id").get<unsigned>())
            require(token_req_target_cmd == rp.target_cmd_id);
        if (rp.canonical_cmd_id == canonical.at("union_cmd").at("canonical_cmd_id").get<unsigned>()) {
            union_target_cmd = rp.target_cmd_id;
        }
        Json wp{
            {"canonical_cmd_id", rp.canonical_cmd_id},
            {"target_cmd_id", rp.target_cmd_id},
            {"canonical_name", rp.canonical_name},
            {"target_name", rp.target_name},
            {"direction", rp.direction},
            {"status", rp.match_mode},
        };
        if (wire_messages.contains(rp.canonical_name)) {
            wp["message"] = rp.canonical_name;
            const auto& fields = canon_messages.at(rp.canonical_name).at("fields");
            const auto retcode = std::ranges::find_if(fields, [](const auto& field) {
                return field.value("canonical_name", std::string{}) == "retcode";
            });
            if (retcode != fields.end()) {
                const auto tag = retcode->at("canonical_tag");
                const auto& rules = wire_messages.at(rp.canonical_name).at("fields");
                if (std::ranges::any_of(rules, [&](const auto& rule) {
                    return rule.at("canonical_tag") == tag && rule.at("wire_type") == 0;
                })) {
                    wp["canonical_retcode_tag"] = tag;
                }
            }
        }
        wire_packets.push_back(std::move(wp));
    }

    if (resources_enabled) {

        using Field=google::protobuf::FieldDescriptorProto;
        const std::string role="SkillStaminaSpent";
        auto& report=profile_diagnostics["skill_stamina"];
        std::set<unsigned> occupied;
        for(const auto& row:canonical.at("packets")) occupied.insert(row.at("canonical_cmd_id").get<unsigned>());
        for(const auto& row:wire_packets) occupied.insert(row.at("canonical_cmd_id").get<unsigned>());
        std::vector<const PacketRecord*> candidates;
        for(const auto& packet:bundle.packets)
            if(packet.deobf_name=="EvtCostStaminaNotify" && packet.direction!="S2C"
               && bundle.messages.contains(packet.deobf_name)) candidates.push_back(&packet);
        report["candidates"]=candidates.size();
        if(candidates.size()==1){
            const auto& record=*candidates.front();
            const auto& message=*bundle.messages.at(record.deobf_name);
            Json fields=Json::array();
            for(const auto& f:message.field()){
                if(f.label()==Field::LABEL_REPEATED)continue;
                bool skill=f.type()==Field::TYPE_UINT32 && f.name()=="skill_id";
                bool cost=f.type()==Field::TYPE_FLOAT && f.name()=="cost_stamina";
                if(!skill&&!cost)continue;
                Json field={{"canonical_tag",skill?1:2},{"target_tag",f.number()},
                    {"kind","scalar"},{"wire_type",skill?0:5}};
                if(auto tx=target_tx_by_name.find({record.deobf_name,f.name()});tx!=target_tx_by_name.end())
                    field["target_transform"]=tx->second;
                fields.push_back(field);
            }
            unsigned local=std::numeric_limits<uint16_t>::max();
            while(local && occupied.contains(local))--local;
            if(local && message.field_size()==2 && fields.size()==2 &&
                std::ranges::none_of(wire_packets,[&](const Json& row){return row.at("target_cmd_id")==record.cmd_id;})){
                wire_messages[role]={{"target_name",record.deobf_name},{"fields",fields}};
                wire_packets.push_back({{"canonical_name",role},{"canonical_cmd_id",local},{"message",role},
                    {"target_name",record.deobf_name},{"target_cmd_id",record.cmd_id},
                    {"direction","C2S"},{"status","skill_stamina"}});
                report["target"]=record.deobf_name;
                all_identity=false;
            }
        }

        const std::string context = "TpsDungeonContext", detail = "TpsDungeonDetail";
        const std::string dungeon = "DungeonDataNotify", info = "TpsMercenariesDungeonInfo";
        if (bundle.messages.contains(dungeon) && bundle.messages.contains(info)) {
            auto& diag = profile_diagnostics["tps_dungeon"];
            std::vector<const PacketRecord*> routes;
            for (const auto& record : bundle.packets)
                if (record.deobf_name == dungeon && record.direction != "C2S") routes.push_back(&record);
            Json outer = Json::array(), inner = Json::array();
            for (const auto& field : bundle.messages.at(dungeon)->field()) {
                if (field.type() != Field::TYPE_MESSAGE || !field.has_oneof_index()
                    || strip_leading_dot(field.type_name()) != info) continue;
                outer.push_back({{"canonical_tag",1},{"target_tag",field.number()},
                    {"kind","message"},{"wire_type",2},{"ref_name",detail}});
            }
            const std::map<std::string,unsigned> roles = {
                {"level_id",1}, {"dungeon_id",2}, {"tps_mercenaries_debuff_id_list",3}, {"debuff_id_list",3}
            };
            std::set<unsigned> found;
            for (const auto& field : bundle.messages.at(info)->field()) {
                auto role_it = roles.find(field.name());
                if (role_it == roles.end() || field.type() != Field::TYPE_UINT32 ||
                    (field.label() == Field::LABEL_REPEATED) != (role_it->second == 3)) continue;
                found.insert(role_it->second);
                Json mapping = {{"canonical_tag",role_it->second},{"target_tag",field.number()},
                    {"kind","scalar"},{"wire_type",0}};
                if (auto tx = target_tx_by_name.find({info,field.name()}); tx != target_tx_by_name.end())
                    mapping["target_transform"] = tx->second;
                inner.push_back(std::move(mapping));
            }
            for (const auto& row : wire_packets) occupied.insert(row.at("canonical_cmd_id").get<unsigned>());
            unsigned local = std::numeric_limits<uint16_t>::max();
            while (local && occupied.contains(local)) --local;
            if (!local || routes.size() != 1 || outer.size() != 1 || inner.size() != 3 || found.size() != 3 ||
                std::ranges::any_of(wire_packets, [&](const Json& row) {
                    return row.at("target_cmd_id") == routes.front()->cmd_id;
                }))
                throw std::runtime_error("");
            wire_messages[context] = {{"target_name",dungeon},{"fields",outer}};
            wire_messages[detail] = {{"target_name",info},{"fields",inner}};
            wire_packets.push_back({{"canonical_name",context},{"canonical_cmd_id",local},{"message",context},
                {"target_name",dungeon},{"target_cmd_id",routes.front()->cmd_id},
                {"direction","S2C"},{"status","tps_dungeon"}});
            diag["target"] = dungeon;
            all_identity = false;
        }

        auto& check=profile_diagnostics["handbook_check"];
        for (const auto& request:wire_packets) {
            if(request.value("canonical_name","")!="InvestigationCheckReq" ||
               request.value("direction","")!="C2S") continue;
            const auto req=request.value("target_name","");
            if (!req.ends_with("Req")) break;
            const auto rsp=req.substr(0,req.size()-3)+"Rsp";
            std::vector<const PacketRecord*> matches;
            for(const auto& packet:bundle.packets)
                if(packet.deobf_name==rsp && packet.direction!="C2S"
                    && bundle.messages.contains(rsp)) matches.push_back(&packet);
            check["candidates"]=matches.size();
            if (matches.size()!=1) break;
            const auto& record=*matches.front();
            const auto& message=*bundle.messages.at(rsp);
            Json fields=Json::array();
            for(const auto& f:message.field()) {
                if(f.label()==Field::LABEL_REPEATED)continue;
                const bool context=f.type()==Field::TYPE_STRING && f.name()=="client_params";
                const bool result=f.type()==Field::TYPE_INT32 && f.name()=="retcode";
                if (!context && !result) continue;
                Json field={{"canonical_tag",context?1:2},{"target_tag",f.number()},
                    {"kind","scalar"},{"wire_type",context?2:0}};
                if(auto tx=target_tx_by_name.find({rsp,f.name()});tx!=target_tx_by_name.end())
                    field["target_transform"]=tx->second;
                fields.push_back(field);
            }
            unsigned local=std::numeric_limits<uint16_t>::max();
            for(const auto& row:wire_packets) occupied.insert(row.at("canonical_cmd_id").get<unsigned>());
            while(local && occupied.contains(local))--local;
            if (message.field_size()!=2 || fields.size()!=2 || !local ||
                std::ranges::any_of(wire_packets,[&](const Json& row){return row.at("target_cmd_id")==record.cmd_id;})) break;
            const std::string reply="InvestigationCheckRsp";
            wire_messages[reply]={{"target_name",rsp},{"fields",fields}};
            wire_packets.push_back({{"canonical_name",reply},{"canonical_cmd_id",local},{"message",reply},
                {"target_name",rsp},{"target_cmd_id",record.cmd_id},{"direction","S2C"},
                {"status","handbook_check"},{"canonical_retcode_tag",2}});
            check["target"]=rsp;
            all_identity=false;
            break;
        }
        if (append_ownership_route(bundle,canonical,target_tx_by_name,wire_packets,wire_messages,
                                   profile_diagnostics,"AvatarOrnamentUnlocked","OwnedOrnaments"))
            all_identity=false;
    }
    const auto& envelope = canonical.at("union_cmd");
    const auto target_tag = [&](const std::string& msg, const std::string& key) {
        for (const auto& rule : wire_messages.at(msg).at("fields"))
            if (rule.at("canonical_tag") == envelope.at(key)) return rule.at("target_tag");
        throw std::runtime_error("");
    };

    Json wire_profile{
        {"schema", "astralia.wire-profile/2"},
        {"client_build", build},
        {"canonical_build", canonical.at("canonical_build")},
        {"resources_enabled", resources_enabled},
        {"is_identity", all_identity},
        {"token_req_cmd_id", token_req_target_cmd},
        {"packet_head_message", "PacketHead"},
        {"union_cmd", union_target_cmd == 0 ? Json(nullptr) : Json{
            {"canonical_cmd_id", envelope.at("canonical_cmd_id")},
            {"target_cmd_id", union_target_cmd},
            {"canonical_entries_tag", envelope.at("canonical_entries_tag")},
            {"target_entries_tag", target_tag("UnionCmdNotify", "canonical_entries_tag")},
            {"canonical_entry_cmd_tag", envelope.at("canonical_entry_cmd_tag")},
            {"target_entry_cmd_tag", target_tag("UnionCmd", "canonical_entry_cmd_tag")},
            {"canonical_entry_body_tag", envelope.at("canonical_entry_body_tag")},
            {"target_entry_body_tag", target_tag("UnionCmd", "canonical_entry_body_tag")},
        }},
        {"packets", std::move(wire_packets)},
        {"messages", std::move(wire_messages)},
        {"enums", std::move(wire_enums)},
    };
    write_json(out_stage / "wire-profile.json", wire_profile);

    Json packet_rows = Json::array();
    Json discrepancies = Json::array();
    for (const auto& rp : resolved_packets) {
        Json row{
            {"canonical_cmd_id", rp.canonical_cmd_id},
            {"target_cmd_id", rp.target_cmd_id},
            {"cmd_id_match", rp.canonical_cmd_id == rp.target_cmd_id},
            {"canonical_name", rp.canonical_name},
            {"target_name", rp.target_name},
            {"target_raw_name", rp.target_raw_name},
            {"match_mode", rp.match_mode},
            {"proof_tier", rp.proof_tier},
            {"provenance_grade", rp.provenance_grade},
            {"server_symbol", rp.server_symbol},
            {"server_file", rp.server_file},
            {"diagnosis", rp.diagnosis},
        };
        if (rp.match_mode != "exact_name" || rp.canonical_cmd_id != rp.target_cmd_id) {
            discrepancies.push_back(row);
        }
        packet_rows.push_back(std::move(row));
    }

    const bool dispatch_http_covered =
        wire_profile.at("messages").contains("QueryRegionListHttpRsp") &&
        wire_profile.at("messages").contains("QueryCurrRegionHttpRsp") &&
        wire_profile.at("messages").contains("RegionInfo") &&
        wire_profile.at("messages").contains("RegionSimpleInfo");

    std::string lua_shells_status = "ok";
    std::vector<std::string> extra_artifacts;

    auto read_binary_file = [](const fs::path& p) -> std::vector<std::uint8_t> {
        std::ifstream f(p, std::ios::binary);
        require(bool(f));
        return std::vector<std::uint8_t>((std::istreambuf_iterator<char>(f)),
                                         std::istreambuf_iterator<char>());
    };
    auto write_binary_file = [](const fs::path& p, const std::vector<std::uint8_t>& data) {
        fs::create_directories(p.parent_path());
        std::ofstream f(p, std::ios::binary);
        f.write(reinterpret_cast<const char*>(data.data()), static_cast<std::streamsize>(data.size()));
        f.close();
        require(bool(f));
    };
    auto replace_all_text = [](std::string s, const std::vector<std::pair<std::string, std::string>>& reps) {
        for (const auto& [old_s, new_s] : reps) {
            if (old_s == new_s || old_s.empty()) continue;
            std::size_t pos = 0;
            while ((pos = s.find(old_s, pos)) != std::string::npos) {
                s.replace(pos, old_s.size(), new_s);
                pos += new_s.size();
            }
        }
        return s;
    };

    const auto templates_dir = workspace / "update/lua";
    const auto shells_out = out_stage / "lua-shells";
    const auto client_lua_bin = find_helper_binary(workspace, "client-lua");
    auto emit_lua_shell = [&](const std::string& name,
                              const std::vector<std::pair<std::string, std::string>>& reps,
                              std::vector<std::string>& generated) {
        const auto src_lua = templates_dir / (name + ".lua");
        const auto src_luac = templates_dir / (name + ".luac");
        if (!fs::is_regular_file(src_lua)) return;
        fs::create_directories(shells_out);
        const auto dst_lua = shells_out / (name + ".lua");
        const auto dst_luac = shells_out / (name + ".luac");
        {
            std::ofstream out_lua(dst_lua);
            out_lua << replace_all_text(read_text_file(src_lua), reps);
        }
        extra_artifacts.push_back("lua-shells/" + name + ".lua");
        bool compiled = false;
        if (!client_lua_bin.empty()) {
            const auto log = shells_out / ("." + name + ".luac.log");
            if (run({client_lua_bin.string(), "compile", dst_lua.string(), dst_luac.string()}, log) == 0 &&
                fs::is_regular_file(dst_luac)) {
                compiled = true;
            }
            std::error_code ec;
            fs::remove(log, ec);
        }
        if (!compiled && fs::is_regular_file(src_luac)) {
            const auto patched = reps.empty()
                                     ? read_binary_file(src_luac)
                                     : patch_lua53_short_strings(read_binary_file(src_luac), reps);
            write_binary_file(dst_luac, patched);
            compiled = true;
        }
        if (compiled) {
            extra_artifacts.push_back("lua-shells/" + name + ".luac");
            generated.push_back(name + ".luac");
        }
    };

    const auto client_ui = ui_symbols.get();
    std::vector<std::string> generated_shells;
    if (!client_ui.bag_accessors.empty() && !client_ui.bag_new_fields.empty() &&
        bundle.packet_by_deobf.contains(aliases.message("PlayerLuaShellNotify"))) {
        emit_lua_shell("bag-mark-read", {
            {"ASTRALIA_BAG_ACCESSORS", client_ui.bag_accessors},
            {"ASTRALIA_BAG_NEW_FIELDS", client_ui.bag_new_fields},
        }, generated_shells);
    }

    for (const auto& name : std::vector<std::string>{
             "training-hud",
             "training-dashboard",
             "training-controls",
             "training-party",
             "training-hud-update",
             "training-hud-refresh",
             "stygian-battle-ui",
             "stygian-prepare-clear",
             "stygian-timer-update",
             "native-boss-combat",
             "encounter-event",
             "uid-layout",
             "quest-fallback",
             "quest-labels",
             "gacha-refresh",
             "npc-clear",
             "npc-spawn",
         }) {
        emit_lua_shell(name, {}, generated_shells);
    }
    emit_lua_shell("training-equipment",
        {{"ASTRALIA_GEAR_CONTEXT", client_ui.character_context},
         {"ASTRALIA_GEAR_ENTRY_ENUM", client_ui.character_entry},
         {"ASTRALIA_GEAR_PAGE_MANAGER", client_ui.page_manager},
         {"ASTRALIA_GEAR_PAGE_PUSH", client_ui.page_push},
         {"ASTRALIA_GEAR_PUSH_REASON", client_ui.page_push_reason}}, generated_shells);
    const auto stage_property = [&](std::string_view name) -> std::string {
        const auto property = client_ui.stage_chrome_properties.find(std::string(name));
        return property == client_ui.stage_chrome_properties.end() ? "" : property->second;
    };
    emit_lua_shell("stygian-ready",
        {{"ASTRALIA_ACTION_PANEL", stage_property("actionPanelContainer")},
         {"ASTRALIA_BAG_TOGGLE", stage_property("bagPageToggle")},
         {"ASTRALIA_CHARACTER_TOGGLE", stage_property("characterPageToggle")},
         {"ASTRALIA_CHARACTER_SPRITE", stage_property("characterPageSprite")}}, generated_shells);
    emit_lua_shell("stygian-timer", {{"ASTRALIA_WALL_EFFECT", wall_effect.get()}}, generated_shells);
    emit_lua_shell("training-scene-hud",
        {{"ASTRALIA_MINIMAP_PROPERTY", client_ui.minimap_property},
         {"ASTRALIA_STAGE_EXPANSION", stage_property("beyondExpansionInLevel")},
         {"ASTRALIA_INTERACTION_PANEL", stage_property("inteePanel")},
         {"ASTRALIA_ACTION_PANEL", stage_property("actionPanelContainer")},
         {"ASTRALIA_STAGE_PREFAB_PLUGIN", stage_property("prefabPlugin")},
         {"ASTRALIA_ACTIVE_CHAT", stage_property("activeChatDisplayer")},
         {"ASTRALIA_MAIN_CHAT", stage_property("chatDisplayer")},
         {"ASTRALIA_CHAT_VOICE_ENTRY", stage_property("voiceEntry")},
         {"ASTRALIA_CHAT_VOICE_BUTTON", stage_property("btnVoice")},
         {"ASTRALIA_CHAT_MIC_BUTTON", stage_property("btnMic")},
         {"ASTRALIA_CHAT_VOICE_SETTING", stage_property("btnVoiceSettingPS")},
         {"ASTRALIA_OPTION_TEXT", client_ui.option_text},
         {"ASTRALIA_OPTION_KEY_CONTAINER", client_ui.option_key_container},
         {"ASTRALIA_OPTION_ACTION_BUTTON", client_ui.option_action_button}}, generated_shells);

    {
        std::vector<std::pair<std::string, std::string>> gacha_reps;
        gacha_reps.emplace_back("ASTRALIA_SPRITE_LOAD_METHOD",client_ui.sprite_by_hash);
        auto wish_binding=[&](const char* marker,const std::string& symbol){
            gacha_reps.emplace_back(marker,symbol);
        };
        wish_binding("ASTRALIA_WISH_PANEL_ROOT",client_ui.wish_panel_root);
        wish_binding("ASTRALIA_WISH_TAB_GRID",client_ui.wish_tab_grid);
        wish_binding("ASTRALIA_WISH_PANEL_GETTER",client_ui.wish_panel_getter);
        wish_binding("ASTRALIA_WISH_GRID_GETTER",client_ui.wish_grid_getter);
        wish_binding("ASTRALIA_WISH_STYLE_OWNER",client_ui.element_owner);
        wish_binding("ASTRALIA_WISH_STYLE_GETTER",client_ui.element_getter);
        wish_binding("ASTRALIA_WISH_ELEMENT_ENUM",client_ui.element_enum);
        wish_binding("ASTRALIA_WISH_APPLY_ELEMENT",client_ui.panel_element_setter);
        wish_binding("ASTRALIA_WISH_ELEMENT_COLOR",client_ui.element_color);
        wish_binding("ASTRALIA_WISH_ICON_HASH",client_ui.wish_icon_hash);
        wish_binding("ASTRALIA_WISH_SLOTS",client_ui.wish_slots);
        wish_binding("ASTRALIA_WISH_ELEMENT_IMAGE",client_ui.wish_element_image);
        wish_binding("ASTRALIA_WISH_ASSET_TYPE",client_ui.element_asset_type);
        wish_binding("ASTRALIA_WISH_STYLE_MEMBERS",client_ui.element_members);
        wish_binding("ASTRALIA_WISH_PREFAB_OWNER",client_ui.prefab_owner);
        wish_binding("ASTRALIA_WISH_PREFAB_LOAD",client_ui.prefab_load);
        wish_binding("ASTRALIA_WISH_PREFAB_DESTROY",client_ui.prefab_destroy);
        wish_binding("ASTRALIA_WISH_PREFAB_DISMISS",client_ui.prefab_dismiss);
        catalog::WishFrames frames;
        if (resources_enabled) {
            auto data=extra_inputs.resources_dir;
            if (fs::is_directory(data/"Data/_ExcelBinOutput")) data/="Data";
            frames=catalog::compile_wish_frames(metadata_path,data,*resource_inputs->texts);
        }
        wish_binding("ASTRALIA_WISH_FRAME_PATH",frames.prefix);
        wish_binding("ASTRALIA_WISH_FRAME_CHOICES",frames.candidates);
        const auto pickups_path = workspace / "update/inputs/drops.json";
        if (fs::is_regular_file(pickups_path)) {
            try {
                const auto& cfg = catalog::shared_input(workspace, "drops.json").at("banners");
                if (cfg.contains("mixed")) {
                    const auto& tabs=cfg.at("tabs");
                    const auto parent=std::ranges::find_if(tabs,[&](const Json& tab){
                        return tab.at("id")==cfg.at("mixed").at("inherit");
                    });
                    if (parent==tabs.end() || !parent->value("gacha_flag",false))
                        throw std::runtime_error("");
                    const auto art=catalog::mixed_wish_art(cfg.at("mixed"),*parent);
                    gacha_reps.emplace_back("ASTRALIA_MIXED_PREFAB",art.prefab);
                    gacha_reps.emplace_back("ASTRALIA_MIXED_PREVIEW",art.preview);
                    gacha_reps.emplace_back("ASTRALIA_MIXED_BACKGROUND",art.background);
                    gacha_reps.emplace_back("ASTRALIA_WISH_TITLE_PROPERTY",client_ui.wish_title_property);
                }
                if (cfg.contains("pickups") && cfg.at("pickups").is_array() && !cfg.at("pickups").empty()) {
                    std::ostringstream oss;
                    bool first = true;
                    for (const auto& p : cfg.at("pickups")) {
                        if (!p.is_object()) continue;
                        const auto panel = p.value("panel", std::string());
                        const auto sprite = p.value("sprite", std::string());
                        const auto hash = p.value("hash", std::string());
                        if (panel.empty() || sprite.empty() || hash.empty()) continue;
                        if (!first) oss << ';';
                        first = false;
                        oss << panel << '|' << sprite << '|' << hash << '|';
                        if (p.contains("layout") && p.at("layout").is_object()) {
                            const auto& l = p.at("layout");
                            oss << l.value("zoom", 1.0) << '|' << l.value("x", 0.0) << '|' << l.value("y", 0.0);
                        } else {
                            oss << "||";
                        }
                        if (p.contains("accent") && p.at("accent").is_object()) {
                            const auto& a = p.at("accent");
                            oss << '|' << a.value("r", 1.0) << '|' << a.value("g", 1.0) << '|' << a.value("b", 1.0);
                        }
                    }
                    const auto encoded = oss.str();
                    if (!encoded.empty()) {
                        constexpr size_t part_size=253, parts=8;
                        if (encoded.size()>parts*part_size) throw std::runtime_error("");
                        for(size_t i=0;i<parts;++i)
                            gacha_reps.emplace_back("ASTRALIA_WISH_ELEMENT_PICKUPS_"+std::to_string(i),
                                encoded.substr(std::min(encoded.size(),i*part_size),part_size));
                    }
                }
            } catch (const std::exception& e) {
                throw std::runtime_error("");
            }
        }
        emit_lua_shell("gacha-banner", gacha_reps, generated_shells);
    }

    if (!resolved_symbols.empty()) {

        if (!extra_inputs.client_exe.empty() &&
            resolved_symbols.contains("reliquary_affix_excel") &&
            resolved_symbols.at("reliquary_affix_excel").is_object() &&
            (!resolved_symbols.at("reliquary_affix_excel").contains("copy_fields") ||
             resolved_symbols.at("reliquary_affix_excel").at("copy_fields").size() != 3) &&
            resolved_symbols.contains("excel_tables") &&
            resolved_symbols.at("excel_tables").contains("ReliquaryAffixExcelConfigData")) {
            try {
                auto& r = resolved_symbols.at("reliquary_affix_excel");
                const auto& tbl = resolved_symbols.at("excel_tables").at("ReliquaryAffixExcelConfigData");
                auto parse_hex = [](const std::string& s) -> std::uint32_t {
                    std::uint32_t v = 0;
                    const std::size_t off = (s.starts_with("0x") || s.starts_with("0X")) ? 2 : 0;
                    auto [ptr, ec] = std::from_chars(s.data() + off, s.data() + s.size(), v, 16);
                    return (ec == std::errc{} && ptr == s.data() + s.size()) ? v : 0u;
                };
                const std::uint32_t loader_rva = parse_hex(tbl.value("loader_rva", std::string{}));
                std::map<std::uint32_t, std::pair<std::string, std::string>> uint_cands;
                std::vector<std::string> other_fields;
                std::vector<std::pair<std::uint32_t, std::string>> uint_ordered;
                const std::string value_field = r.value("value_field", std::string{});
                if (tbl.contains("fields") && tbl.at("fields").is_array()) {
                    for (const auto& f : tbl.at("fields")) {
                        const std::string fname = f.value("name", std::string{});
                        const std::string ftype = f.value("type", std::string{});
                        const std::string wkind = f.value("wrapper_kind", std::string{});
                        const std::uint32_t foff = parse_hex(f.value("offset", std::string{}));
                        if (fname.empty() || fname == value_field) continue;
                        if (wkind == "uint32" && foff != 0) {
                            uint_cands[foff] = {fname, ftype};
                            uint_ordered.emplace_back(foff, fname);
                        } else {
                            other_fields.push_back(fname);
                        }
                    }
                }
                if (loader_rva != 0 && !uint_cands.empty()) {
                    const auto& image = image_input.get();
                    if (loader_rva < image.mapped.size()) {
                        const std::size_t span_len =
                            std::min<std::size_t>(0x400, image.mapped.size() - loader_rva);
                        csh cs = 0;
                        if (cs_open(CS_ARCH_X86, CS_MODE_64, &cs) == CS_ERR_OK) {
                            cs_option(cs, CS_OPT_DETAIL, CS_OPT_ON);
                            cs_insn* ins = nullptr;
                            const std::size_t cnt = cs_disasm(
                                cs, image.mapped.data() + loader_rva, span_len,
                                image.base + loader_rva, 0, &ins);
                            auto is_gpr64 = [](x86_reg reg) {
                                return reg == X86_REG_RAX || reg == X86_REG_RBX || reg == X86_REG_RCX ||
                                       reg == X86_REG_RDX || reg == X86_REG_RSI || reg == X86_REG_RDI ||
                                       reg == X86_REG_RBP || reg == X86_REG_R8 || reg == X86_REG_R9 ||
                                       reg == X86_REG_R10 || reg == X86_REG_R11 || reg == X86_REG_R12 ||
                                       reg == X86_REG_R13 || reg == X86_REG_R14 || reg == X86_REG_R15;
                            };
                            std::set<x86_reg> reader_regs = {X86_REG_RCX};
                            std::set<x86_reg> row_regs;
                            bool saw_row_deserialize = false;
                            std::map<std::uint32_t, int> offset_votes;
                            for (std::size_t i = 0; i < cnt; ++i) {
                                const auto& ci = ins[i];
                                if (!ci.detail) continue;
                                const auto& x = ci.detail->x86;
                                if (ci.id == X86_INS_MOV && x.op_count == 2 &&
                                    x.operands[0].type == X86_OP_REG) {
                                    const x86_reg dst = x.operands[0].reg;
                                    if (x.operands[1].type == X86_OP_REG &&
                                        reader_regs.count(x.operands[1].reg)) {
                                        reader_regs.insert(dst);
                                    } else if (dst != X86_REG_RCX && reader_regs.count(dst)) {
                                        reader_regs.erase(dst);
                                    }
                                }
                                if (ci.id == X86_INS_CALL && x.op_count == 1) {
                                    if (!offset_votes.empty()) break;
                                    const bool is_vtable = (x.operands[0].type == X86_OP_MEM);
                                    const bool is_direct = (x.operands[0].type == X86_OP_IMM);
                                    if (is_vtable || is_direct) {
                                        std::set<x86_reg> call_row_regs;
                                        bool rcx_from_rax = false;
                                        for (std::size_t back = 1; back <= 6 && back <= i; ++back) {
                                            const auto& prev = ins[i - back];
                                            if (prev.id != X86_INS_MOV || !prev.detail ||
                                                prev.detail->x86.op_count != 2) continue;
                                            const auto& p0 = prev.detail->x86.operands[0];
                                            const auto& p1 = prev.detail->x86.operands[1];
                                            if (p0.type == X86_OP_REG && p0.reg == X86_REG_RCX &&
                                                p1.type == X86_OP_REG && is_gpr64(p1.reg) &&
                                                p1.reg != X86_REG_RSP) {
                                                if (p1.reg == X86_REG_RAX) rcx_from_rax = true;
                                                else if (!reader_regs.count(p1.reg)) call_row_regs.insert(p1.reg);
                                                break;
                                            }
                                        }
                                        if (rcx_from_rax) {
                                            for (std::size_t back = 1; back <= 6 && back <= i; ++back) {
                                                const auto& prev = ins[i - back];
                                                if (prev.id != X86_INS_MOV || !prev.detail ||
                                                    prev.detail->x86.op_count != 2) continue;
                                                const auto& p0 = prev.detail->x86.operands[0];
                                                const auto& p1 = prev.detail->x86.operands[1];
                                                if (p0.type == X86_OP_REG && p1.type == X86_OP_REG &&
                                                    p1.reg == X86_REG_RAX && is_gpr64(p0.reg) &&
                                                    p0.reg != X86_REG_RCX && p0.reg != X86_REG_RAX &&
                                                    p0.reg != X86_REG_RSP && !reader_regs.count(p0.reg)) {
                                                    call_row_regs.insert(p0.reg);
                                                }
                                            }
                                        }
                                        if (!call_row_regs.empty() && (is_vtable || rcx_from_rax)) {
                                            saw_row_deserialize = true;
                                            row_regs = std::move(call_row_regs);
                                            continue;
                                        }
                                    }
                                    continue;
                                }
                                if (saw_row_deserialize) {
                                    for (std::uint8_t o = 0; o < x.op_count; ++o) {
                                        if (x.operands[o].type == X86_OP_MEM &&
                                            row_regs.count(x.operands[o].mem.base) &&
                                            x.operands[o].mem.index == X86_REG_INVALID) {
                                            const std::int64_t disp = x.operands[o].mem.disp;
                                            if (disp >= 0 &&
                                                uint_cands.count(static_cast<std::uint32_t>(disp)) &&
                                                o == 1) {
                                                offset_votes[static_cast<std::uint32_t>(disp)]++;
                                            }
                                        }
                                    }
                                    if (ci.id == X86_INS_MOV && x.op_count == 2 &&
                                        x.operands[0].type == X86_OP_REG &&
                                        x.operands[1].type == X86_OP_REG &&
                                        row_regs.count(x.operands[1].reg)) {
                                        row_regs.insert(x.operands[0].reg);
                                    }
                                }
                            }
                            if (ins) cs_free(ins, cnt);
                            cs_close(&cs);
                            if (offset_votes.size() == 1) {
                                const std::uint32_t key_off = offset_votes.begin()->first;
                                const auto& [id_name, id_wrap] = uint_cands.at(key_off);
                                Json copy_fields = Json::array();
                                for (const auto& of : other_fields) copy_fields.push_back(of);
                                for (auto it = uint_ordered.rbegin(); it != uint_ordered.rend(); ++it) {
                                    if (it->second != id_name) copy_fields.push_back(it->second);
                                }
                                r["id_field"] = id_name;
                                r["id_wrapper"] = id_wrap;
                                r["copy_fields"] = copy_fields;
                                r.erase("confidence");
                                r.erase("reason");
                                r.erase("id_field_candidates");
                                r["resolved_by"] = "loader_binary_disassembly";
                            }
                        }
                    }
                }
            } catch (const std::exception& ex) {
            }
        }

        write_json(out_stage / "client-symbols.json", resolved_symbols);
        extra_artifacts.push_back("client-symbols.json");

        if (resolved_symbols.contains("reliquary_affix_excel") &&
            resolved_symbols.at("reliquary_affix_excel").is_object()) {
            const auto& r = resolved_symbols.at("reliquary_affix_excel");
            if (r.contains("copy_fields") && r.at("copy_fields").is_array() &&
                r.at("copy_fields").size() == 3 &&
                r.contains("id_field") && !r.at("id_field").get<std::string>().empty()) {
                const std::vector<std::pair<std::string, std::string>> reps = {
                    {"OHCKPDMBKJO", r.at("holder_class").get<std::string>()},
                    {"OBGMNAGILIO", r.at("row_class").get<std::string>()},
                    {"AHKKMGELCCK", r.at("dict_field").get<std::string>()},
                    {"HBFOJHCAIJL", r.at("lookup_method").get<std::string>()},
                    {"GCIPFOJCOKG", r.at("value_field").get<std::string>()},
                    {"HJIABDGEFOF", r.at("value_wrapper").get<std::string>()},
                    {"ILAAFHNAIIG", r.at("id_field").get<std::string>()},
                    {"DAIPKKADBLL", r.at("id_wrapper").get<std::string>()},
                    {"MHABCKPDKDG", r.at("copy_fields")[0].get<std::string>()},
                    {"PLAGBNFEIBC", r.at("copy_fields")[1].get<std::string>()},
                    {"KEGLJMABGFF", r.at("copy_fields")[2].get<std::string>()},
                };
                emit_lua_shell("artifact-exact-affixes", reps, generated_shells);
            } else if (all_identity) {
                emit_lua_shell("artifact-exact-affixes", {}, generated_shells);
            }
        } else if (all_identity) {
            emit_lua_shell("artifact-exact-affixes", {}, generated_shells);
        }
    } else if (all_identity) {
        emit_lua_shell("artifact-exact-affixes", {}, generated_shells);
    }

    if (!generated_shells.empty()) {
        lua_shells_status.clear();
        for (std::size_t i = 0; i < generated_shells.size(); ++i) {
            if (i > 0) lua_shells_status += ", ";
            lua_shells_status += generated_shells[i];
        }
    } else {
        lua_shells_status = "";
    }

    if (wardrobe.valid()) {
        wardrobe.wait();
        wardrobe = {};
    }
    image_input = {};
    std::vector<std::uint8_t>{}.swap(executable_bytes);
    if (!crypto_summary.empty()) {
        write_json(out_stage / "client-crypto.json", crypto_summary);
        extra_artifacts.push_back("client-crypto.json");
    }

    auto placement_data = placement_task.get();
    const auto& placements = placement_data.rows;
    const auto placement_output = out_stage / "world-placements.json";

    auto placement_writer = std::async(std::launch::async, [&] {
        placement_data.write(placement_source, placement_output, resources_enabled);
    });
    extra_artifacts.push_back("world-placements.json");

    Json resources_summary = Json::object();
    std::vector<std::future<void>> releasing_catalogs;
    if (resources_enabled) {
        const auto& messages = wire_profile.at("messages");
        const auto& packets = wire_profile.at("packets");
        const auto red_point_wire = messages.find("ServerRedPointRecordNotify");
        const bool red_point_supported = red_point_wire != messages.end() &&
            red_point_wire->at("fields").size() == 2 &&
            std::any_of(packets.begin(), packets.end(), [](const auto& packet) {
                return packet.value("canonical_name", std::string{}) == "ServerRedPointRecordNotify";
            });
        const auto resources_path = out_stage / "resources";
        const auto verified_creator = target_tx_by_name.contains({"PlayerEnterSceneNotify", "create_player_uid"});
        resources_summary = compile_profile_resources(
            workspace, extra_inputs.resources_dir, bundle, build, std::move(base_catalogs), resources_path,
            red_point_supported ? client_ui.tutorial_id : 0, verified_creator, excel_tables,
            native_wardrobe, placement_data, *resource_inputs, output);
        releasing_catalogs = resource_inputs->release_catalog_inputs();
        resources_summary["blossom_camps"]["boss_reward_previews"] = placement_data.boss_reward_previews;
        auto& codex = resources_summary.at("codex");
        if (!codex.value("tutorial_red_point_sync", false)) {
            const auto previous_codex_path = output / "resources/codex.json";
            if (fs::is_regular_file(previous_codex_path)) {
                const auto previous_codex = read_json(previous_codex_path);
                const auto previous_words = previous_codex.find("tutorial_red_point_words");
                require(previous_words == previous_codex.end() || previous_words->empty());
            }
            if (codex.value("rare_growth_tutorial_configured", false)) {
                codex["tutorial_red_point_sync_issue"] = true;
            }
        }
        const auto& world_presentation = placement_data.presentation;
        if (placement_data.has_presentation) {
            write_json(resources_path / "world-presentation.json", world_presentation);
            resources_summary["world_presentation"] = {
                {"item_revive", world_presentation.contains("item_revive")},
                {"chest_unlock_types", world_presentation.value("chest_unlock", Json::object())
                    .value("gadgets", Json::object()).size()},
                {"alternate_locked_models", placements.at("locked_chest_models").size()},
            };
        }
    }
    placement_writer.get();
    if (resources_enabled) {
        const auto resources_path = out_stage / "resources";
        std::vector<std::string> resource_artifacts;
        for (const auto& entry : fs::recursive_directory_iterator(resources_path)) {
            if (entry.is_regular_file()) {
                resource_artifacts.push_back(entry.path().lexically_relative(out_stage).generic_string());
            }
        }
        std::sort(resource_artifacts.begin(), resource_artifacts.end());
        extra_artifacts.insert(extra_artifacts.end(), resource_artifacts.begin(), resource_artifacts.end());
    }

    resources_summary["world_placements"] = {
        {"selection", placements.at("selection")},
        {"sha256", sha256(placement_output)},
        {"entries", placements.at("placements").size()},
    };

    for (auto& job : releasing_catalogs) job.get();
    const auto previous_gameplay_path = output / "resources/extended-gameplay.json";
    if (fs::is_regular_file(previous_gameplay_path)) {
        const auto previous_gameplay = read_json(previous_gameplay_path);
        const auto previous_tree_drops = previous_gameplay.find("tree_type_to_wood");
        if (previous_tree_drops != previous_gameplay.end() && previous_tree_drops->is_object() &&
            !previous_tree_drops->empty()) {
            const auto generated_gameplay_path = out_stage / "resources/extended-gameplay.json";
            require(fs::is_regular_file(generated_gameplay_path));
            const auto generated_gameplay = read_json(generated_gameplay_path);
            const auto& generated_tree_drops = generated_gameplay.at("tree_type_to_wood");
            require(!generated_tree_drops.empty());
            const auto previous_tree_reason = previous_gameplay.find("tree_drop_reason");
            if (previous_tree_reason != previous_gameplay.end() && previous_tree_reason->is_number()) {
                require(generated_gameplay.at("tree_drop_reason").is_number());
            }
            const auto previous_manifest = output / "manifest.json";
            if (fs::is_regular_file(previous_manifest) &&
                read_json(previous_manifest).value("client_build", std::string{}) == build) {
                const auto& patterns = generated_gameplay.at("tree_pattern_to_wood");
                const auto& old_patterns = previous_gameplay.contains("tree_pattern_to_wood")
                    ? previous_gameplay.at("tree_pattern_to_wood") : *previous_tree_drops;
                if (previous_gameplay.contains("tree_pattern_to_wood"))
                    for (const auto& entry : previous_tree_drops->items())
                        require(generated_tree_drops.contains(entry.key()));
                for (const auto& entry : old_patterns.items()) {
                    require(patterns.contains(entry.key()));
                }
            }
        }
    }

    Json contract_report{
        {"schema", "astralia.contract-report/1"},
        {"deployable", !partial}, {"issue_counts", issue_counts}, {"issues", issues},
        {"optional_omission_counts", optional_omission_counts}, {"optional_omissions", optional_omissions},
        {"diagnostics", profile_diagnostics},
        {"aliases", aliases.decisions},
        {"client_build", build},
        {"canonical_build", canonical.at("canonical_build")},
        {"resources_enabled", resources_enabled},
        {"resources_summary", resources_summary},
        {"is_identity_to_canonical", all_identity},
        {"dispatch_http_covered", dispatch_http_covered},
        {"lua_shells_status", lua_shells_status},
        {"scene_entry_world_type_verified", scene_entry_world_type_verified},
        {"summary", {
            {"canonical_packets_total", canonical.at("packets").size()},
            {"packets_resolved", exact_packets + fallback_packets},
            {"packets_exact_name", exact_packets},
            {"packets_fallback_matched", fallback_packets},
            {"packets_unresolved", unresolved_packets},
            {"packets_cmd_id_changed", cmd_id_changed_packets},
            {"messages_in_wire_profile", wire_profile.at("messages").size()},
            {"enums_in_wire_profile", wire_profile.at("enums").size()},
            {"fields_total", canonical_field_count},
            {"fields_exact_name", fields_exact_name},
            {"fields_crypto_verified", fields_crypto_verified},
            {"fields_fallback_matched", fields_fallback_matched},
            {"fields_tag_changed", fields_tag_changed},
            {"fields_unmatched", canonical_field_count - total_fields},
            {"scalar_transforms_verified", target_tx_by_name.size()},
            {"field_name_discrepancies", field_discrepancies.size()},
            {"scalar_transforms_tracked", scalar_transform_rows.size()},
            {"scalar_transforms_changed", scalar_transforms_changed},
        }},
        {"packet_discrepancies", discrepancies},
        {"field_discrepancies", field_discrepancies},
        {"scalar_transforms", scalar_transform_rows},
        {"enum_case_collisions", enum_case_collisions},
        {"packets", packet_rows},
    };
    write_json(out_stage / "contract-report.json", contract_report);

    if (!against.empty()) {
        const auto old = read_json(against);
        const auto old_schema = old.value("schema", std::string());
        require((old_schema == "astralia.packet-catalog/1") && old.at("packets").is_array());
        std::map<std::string, unsigned> prev;
        for (const auto& row : old.at("packets")) {
            prev[row.at("name").get<std::string>()] = row.at("cmd_id").get<unsigned>();
        }
        Json added = Json::array(), changed = Json::array(), removed = Json::array();
        for (const auto& p : sorted_packets) {
            auto it = prev.find(p.deobf_name);
            if (it == prev.end()) {
                added.push_back({{"name", p.deobf_name}, {"cmd_id", p.cmd_id}});
            } else {
                if (it->second != p.cmd_id) {
                    changed.push_back({{"name", p.deobf_name}, {"previous_cmd_id", it->second}, {"cmd_id", p.cmd_id}});
                }
                prev.erase(it);
            }
        }
        for (const auto& [n, id] : prev) {
            removed.push_back({{"name", n}, {"cmd_id", id}});
        }
        write_json(out_stage / "packet-id-diff.json", {
            {"schema", "astralia.packet-id-diff/1"},
            {"previous_build", old.at("client_build")},
            {"client_build", build},
            {"added", std::move(added)},
            {"removed", std::move(removed)},
            {"changed_cmd_ids", std::move(changed)},
        });
    }

    Json sources = Json::object();
    sources["main_proto"] = {{"file", bundle.main_proto.filename().string()}, {"sha256", sha256(bundle.main_proto)}};
    if (!bundle.packet_ids_path.empty()) {
        sources["packet_ids"] = {{"file", bundle.packet_ids_path.filename().string()}, {"sha256", sha256(bundle.packet_ids_path)}};
    }
    if (!bundle.translations_path.empty()) {
        sources["translations"] = {{"file", bundle.translations_path.filename().string()}, {"sha256", sha256(bundle.translations_path)}};
    }
    if (!bundle.proof_report_path.empty()) {
        sources["proof_report"] = {{"file", bundle.proof_report_path.filename().string()}, {"sha256", sha256(bundle.proof_report_path)}};
    }

    if (!transforms_path.empty()) {
        sources["wire_transforms"] = {{"file", transforms_path.filename().string()}, {"sha256", sha256(transforms_path)}};
    }
    if (!crypto_path.empty()) {
        sources["client_crypto"] = {{"file", crypto_path.filename().string()}, {"sha256", sha256(crypto_path)}};
    }
    if (!symbols_path.empty()) {
        sources["client_symbols"] = {{"file", symbols_path.filename().string()}, {"sha256", sha256(symbols_path)}};
    }

    Json artifacts = {
        "manifest.json",
        "packet-catalog.json",
        "packet-ids.proto",
        "wire-profile.json",
        "deobf.proto",
        "deobf.desc",
        "contract-report.json",
    };
    for (const auto& a : extra_artifacts) artifacts.push_back(a);
    if (!resource_proof.is_null()) {
        const auto dest=out_stage/"resource-bindings.json";
        fs::copy_file(bindings_path,dest);
        require(resource_proof.at("sha256")==sha256(dest));
        artifacts.push_back("resource-bindings.json");
        sources["resource_bindings"]={{"file",dest.filename().string()},{"sha256",resource_proof.at("sha256")}};
    }
    if (!against.empty()) artifacts.push_back("packet-id-diff.json");
    for (const auto& file : bundle.all_protos)
        if (file != bundle.main_proto) artifacts.push_back(file.filename().string());
    fs::copy_file(transforms_path, out_stage / "wire_transforms.json");
    artifacts.push_back("wire_transforms.json");

    Json manifest{
        {"schema", "astralia.protocol-profile/2"},
        {"deployable", !partial}, {"issue_counts", issue_counts},
        {"optional_omission_counts", optional_omission_counts},
        {"diagnostics", profile_diagnostics},
        {"binary_sha256",binary_hash},
        {"client_build", build},
        {"canonical_build", canonical.at("canonical_build")},
        {"resources_enabled", resources_enabled},
        {"resources_summary", resources_summary},
        {"is_identity_to_canonical", all_identity},
        {"dispatch_http_covered", dispatch_http_covered},
        {"lua_shells_status", lua_shells_status},
        {"source_format", "deobf_bundle"},
        {"source_sha256", sha256(bundle.main_proto)},
        {"sources", std::move(sources)},
        {"packet_count", sorted_packets.size()},
        {"shared_cmd_ids", std::move(shared_ids)},
        {"contract_summary", contract_report.at("summary")},
        {"artifacts", std::move(artifacts)},
    };
    write_json(out_stage / "manifest.json", manifest);

    if (require_combat)
        require(manifest.at("resources_summary").at("combat").at("enabled").get<bool>());
    staging.publish(output, force_overwrite, require_combat);
    return manifest;
}


}

#pragma endregion

#pragma region main.cpp
#include "update.hpp"
#include "profile_io.hpp"
#include "profile_json.hpp"
#include "contract.hpp"
#include "resources.hpp"

#include <openssl/evp.h>

#include <array>
#include <chrono>
#include <fcntl.h>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <memory>
#include <map>
#include <set>
#include <cerrno>
#include <regex>
#ifdef _WIN32
#include <windows.h>
#include <process.h>
#else
#include <spawn.h>
#include <sstream>
#include <sys/wait.h>
#include <unistd.h>

extern char** environ;
#endif

namespace astralia::update {

void require(bool condition) {
    if (!condition) {
        throw std::runtime_error("");
    }
}

Json read_json(const fs::path& path) {
    ProfileInput input(path);
    require(bool(input));
    return parse_profile_json(read_profile_bytes(input, path));
}

void write_json(const fs::path& path, const Json& value) {
    auto temporary = path;
    temporary += ".tmp";
    std::ofstream output(temporary, std::ios::binary);
    const bool compact = path.filename() == "native-encounters.json" || path.filename() == "weapon-growth.json";
    output << value.dump(compact ? -1 : 2) << '\n';
    output.close();
    require(bool(output));
    fs::rename(temporary, path);
}

static std::string format_digest(const std::array<unsigned char, 32>& bytes) {
    std::ostringstream hex;
    for (const auto byte : bytes) {
        hex << std::hex << std::setfill('0') << std::setw(2) << unsigned(byte);
    }
    return hex.str();
}

std::string sha256_bytes(const std::vector<std::uint8_t>& bytes) {
    std::array<unsigned char, 32> digest{};
    unsigned length = 0;
    require(EVP_Digest(bytes.data(), bytes.size(), digest.data(), &length, EVP_sha256(), nullptr) == 1 &&
            length == digest.size());
    return format_digest(digest);
}

std::string sha256(const fs::path& path) {
    std::ifstream input(path, std::ios::binary);
    require(bool(input));
    std::unique_ptr<EVP_MD_CTX, decltype(&EVP_MD_CTX_free)> digest(EVP_MD_CTX_new(), EVP_MD_CTX_free);
    require(digest && EVP_DigestInit_ex(digest.get(), EVP_sha256(), nullptr) == 1);
    std::array<char, 65536> block{};
    while (input.read(block.data(), block.size()) || input.gcount() != 0) {
        require(EVP_DigestUpdate(digest.get(), block.data(), input.gcount()) == 1);
    }
    require(input.eof() && !input.bad());
    std::array<unsigned char, 32> bytes{};
    unsigned length = 0;
    require(EVP_DigestFinal_ex(digest.get(), bytes.data(), &length) == 1 &&
                length == bytes.size());
    return format_digest(bytes);
}

#ifndef _WIN32
pid_t spawn_logged(const std::vector<std::string>& args, const fs::path& log,
                   const fs::path& directory) {
    std::vector<char*> argv;
    for (const auto& arg : args) {
        argv.push_back(const_cast<char*>(arg.c_str()));
    }
    argv.push_back(nullptr);

    posix_spawn_file_actions_t actions;
    require(posix_spawn_file_actions_init(&actions) == 0);
    int result = posix_spawn_file_actions_addopen(
        &actions, STDOUT_FILENO, log.c_str(), O_WRONLY | O_APPEND | O_CREAT, 0600);
    if (result == 0) {
        result = posix_spawn_file_actions_adddup2(&actions, STDOUT_FILENO, STDERR_FILENO);
    }
    if (result == 0 && !directory.empty()) {
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
        result = posix_spawn_file_actions_addchdir_np(&actions, directory.c_str());
#pragma clang diagnostic pop
    }
    pid_t pid = 0;
    if (result == 0) {
        result = posix_spawnp(&pid, argv.front(), &actions, nullptr, argv.data(), environ);
    }
    posix_spawn_file_actions_destroy(&actions);
    require(result == 0);
    return pid;
}

int run(const std::vector<std::string>& args, const fs::path& log) {
    const auto pid = spawn_logged(args, log);
    int status = 0;
    pid_t waited;
    do {
        waited = waitpid(pid, &status, 0);
    } while (waited < 0 && errno == EINTR);
    require(waited == pid);
    return WIFEXITED(status) ? WEXITSTATUS(status) : 128 + WTERMSIG(status);
}
#else
int run(const std::vector<std::string>& args, const fs::path& log) {
    require(!args.empty());
    std::wstring command;
    for (const auto& arg : args) {
        if (!command.empty()) command += L' ';
        command += L'"';
        size_t slashes = 0;
        for (auto c : fs::path(arg).wstring()) {
            if (c == L'\\') { ++slashes; continue; }
            command.append(c == L'"' ? slashes * 2 + 1 : slashes, L'\\');
            slashes = 0;
            command += c;
        }
        command.append(slashes * 2, L'\\');
        command += L'"';
    }
    SECURITY_ATTRIBUTES sa{sizeof(sa), nullptr, TRUE};
    HANDLE file = CreateFileW(log.c_str(), FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE,
                              &sa, OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr);
    require(file != INVALID_HANDLE_VALUE);
    STARTUPINFOW info{};
    info.cb = sizeof(info);
    info.dwFlags = STARTF_USESTDHANDLES;
    info.hStdOutput = info.hStdError = file;
    info.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
    PROCESS_INFORMATION child{};
    const auto ok = CreateProcessW(nullptr, command.data(), nullptr, nullptr, TRUE, 0,
                                   nullptr, nullptr, &info, &child);
    CloseHandle(file);
    require(ok);
    CloseHandle(child.hThread);
    DWORD code = 1;
    const bool finished = WaitForSingleObject(child.hProcess, INFINITE) == WAIT_OBJECT_0 &&
                          GetExitCodeProcess(child.hProcess, &code);
    CloseHandle(child.hProcess);
    require(finished);
    return static_cast<int>(code);
}
#endif

fs::path path_option(const Options& options, const std::string& key) {
    const auto it = options.find(key);
    return it == options.end() ? fs::path{} : fs::absolute(it->second).lexically_normal();
}

namespace {

using Clock = std::chrono::steady_clock;
enum Step { Prepare, Launch, Dump, Restore, Protocol, Resources, Build, Deploy };

struct Stage {
    std::string name;
    std::string status = "Pending";
    std::string detail{};
    Clock::time_point started{};
    long long ms = 0;
};

class Progress {
public:
    explicit Progress(fs::path root) : root_(std::move(root)),
        stages_{{"prepare"}, {"launch"}, {"dump"}, {"restore"}, {"protocol"}, {"resources"}, {"build"}, {"deploy"}} {
        save();
    }

    void start(std::size_t index) {
        stages_.at(index).started = Clock::now();
        update(index, "Running", {});
    }

    void finish(std::size_t index, const std::string& status, const std::string& detail = {}) {
        auto& stage = stages_.at(index);
        if (stage.status == "Running") {
            stage.ms = std::chrono::duration_cast<std::chrono::milliseconds>(
                Clock::now() - stage.started).count();
        }
        update(index, status, detail);
    }

    void fail_running(const std::string& detail) {
        for (std::size_t i = 0; i < stages_.size(); ++i) {
            if (stages_[i].status == "Running") {
                finish(i, "Failed", detail);
            }
        }
    }

private:
    void update(std::size_t index, const std::string& status, const std::string& detail) {
        auto& stage = stages_.at(index);
        stage.status = status;
        stage.detail = detail;
        save();

    }

    void save() {
        Json rows = Json::array();
        for (const auto& stage : stages_) {
            rows.push_back({{"name", stage.name}, {"status", stage.status},
                            {"elapsed_ms", stage.ms}, {"detail", stage.detail}});
        }
        write_json(root_ / "progress.json", {{"stages", rows}});
    }

    fs::path root_;
    std::vector<Stage> stages_;
};

std::string build_name(const Options& options, const fs::path& input, const Json& local) {
    auto selected = options.find("--build");
    if (selected != options.end()) {
        return selected->second;
    }
    const std::regex version(client_family_pattern + "(?:Win)?" + version_number_pattern);
    const auto name = input.filename().string();
    std::smatch match;
    if (std::regex_search(name, match, version)) {
        return match[1].str() + "Win" + match[2].str();
    }
    const auto family = local.value("default_family", std::string());
    const std::regex mini(R"(_([0-9]+\.[0-9]+\.[0-9]+)(?:_mini|\.proto$))");
    if (!family.empty() && std::regex_search(name, match, mini)) {
        return family + "Win" + match[1].str();
    }
    throw std::runtime_error("");
}

std::string catalog_build(const fs::path& input, const Options& options) {
    const std::regex version(R"(([A-Z]{2,12})(?:Win)?([0-9]+\.[0-9]+\.[0-9]+))");
    const auto match_build = [&](const std::string& value, bool exact) -> std::string {
        std::smatch match;
        const bool found = exact ? std::regex_match(value, match, version)
                                 : std::regex_search(value, match, version);
        return found ? match[1].str() + "Win" + match[2].str() : "";
    };
    if (const auto it = options.find("--build"); it != options.end()) {
        const auto build = match_build(it->second, true);
        require(!build.empty());
        return build;
    }
    const auto transforms = (fs::is_directory(input) ? input : input.parent_path()) / "wire_transforms.json";
    if (fs::is_regular_file(transforms))
        return match_build(read_json(transforms).at("client_build").get<std::string>(), true);
    const auto receipt = input.parent_path() / "inputs.json";
    if ((input.filename() == "deobf.proto" || input.filename() == "Deobfuscated.proto") &&
        fs::is_regular_file(receipt)) {
        const auto build = match_build(read_json(receipt).value("target_build", std::string()), true);
        if (!build.empty()) return build;
    }
    for (auto path = input; path.has_filename(); path = path.parent_path()) {
        const auto build = match_build(path.filename().string(), false);
        if (!build.empty()) return build;
    }
    return {};
}

int create_catalog(const fs::path& workspace, const fs::path& input, Options options) {
    const bool is_bundle = fs::is_directory(input) || input.extension() == ".proto";
    const bool force = options.contains("--force");
    if (is_bundle) {
        std::string explicit_build;
        if (const auto it = options.find("--build"); it != options.end()) {
            explicit_build = it->second;
        }


        auto output = path_option(options, "--out");
        ProfileInputs extra;
        extra.allow_partial = options.contains("--allow-partial");
        extra.combat_defaults = path_option(options, "--combat-defaults");
        extra.translations = path_option(options, "--translations");
        extra.against = path_option(options, "--against");
        extra.transforms_json = path_option(options, "--transforms");
        extra.crypto_json = path_option(options, "--crypto");
        extra.symbols_json = path_option(options, "--symbols");
        extra.metadata_path = path_option(options, "--metadata");
        extra.client_exe = path_option(options, "--client-exe");
        extra.resources_dir = path_option(options, "--resources");
        extra.resource_reference = path_option(options, "--resource-reference");
        extra.resource_bindings = path_option(options, "--resource-bindings");
        extra.lua_root = path_option(options, "--lua-root");
        ProfileWorkspace staging(workspace);
        generate_enhanced_profile(workspace, input, extra, explicit_build, output, staging, force, false);
        return 0;
    }

    auto build = catalog_build(input, options);

    require(!build.empty());
    auto output = path_option(options, "--out");
    if (output.empty()) output = workspace / "profiles/generated" / build;
    const auto profile = generate_catalog(input, path_option(options, "--translations"),
                                          path_option(options, "--against"), build, output);
    return 0;
}

fs::path find_proto(const fs::path& dump) {
    const std::regex proto_name("Genshin_(?:" + client_family_pattern + "(?:Win)?)?" +
                                version_number_pattern + R"(\.proto)");
    for (const auto& subfolder : {"proto-draft", "proto"}) {
        const auto folder = dump / subfolder;
        if (!fs::is_directory(folder)) {
            continue;
        }
        std::vector<fs::path> candidates;
        for (const auto& entry : fs::directory_iterator(folder)) {
            const auto name = entry.path().filename().string();
            if (entry.is_regular_file() && std::regex_match(name, proto_name)) {
                candidates.push_back(entry.path());
            }
        }
        if (!candidates.empty()) {
            require(candidates.size() == 1);
            return candidates.front();
        }
    }
    throw std::runtime_error("");
}

#ifndef _WIN32
fs::path acquire_dump(const fs::path& rozelle, const fs::path& root, const fs::path& exe,
                      const std::string& build, const Options& options) {
    const auto config_path = rozelle / "commnad/rozelle.json";
    auto config = read_json(config_path);
    config["client"] = exe.string();
    const auto settings = root / "rozelle.json";
    write_json(settings, config);
    const auto work = root / "dump";
    auto label = std::regex_replace(build, std::regex("Win"), "");
    std::vector<std::string> args{(rozelle / "build/rozelle-launch").string(),
        "--config", settings.string(), "--label", label,
        "--work-dir", work.string(), "--output-dir", (root / "dump-publication").string()};
    if (const auto pid = options.find("--pid"); pid != options.end()) {
        require(std::regex_match(pid->second, std::regex("[1-9][0-9]*")));
        args.insert(args.end(), {"--pid", pid->second});
    }
    const auto code = run(args, root / "dump.log");
    require(code == 0);
    return work;
}

fs::path recover_proto(const fs::path& nyxora, const fs::path& root, const fs::path& dump,
                       const fs::path& raw, const fs::path& exe, const std::string& build,
                       Progress& progress) {
    const auto parent = root / "nyxora";
    fs::create_directory(parent);
    const auto code = run({(nyxora / "deobf/launch.command").string(), "--run", dump.string(),
                           raw.string(), exe.string(), build, parent.string()}, root / "nyxora.log");
    require(code == 0 || code == 4);
    std::vector<fs::path> found;
    for (const auto& entry : fs::directory_iterator(parent)) {
        const auto recovered = entry.path() / "results/recovered";
        if (fs::is_regular_file(recovered / "deobf_full.proto")) {
            found.push_back(recovered);
        }
    }
    require(found.size() == 1);
    const auto complete = read_json(found.front() / "proof_report.json").at("verified_counts").at("opaque_identifiers_remaining") == 0;
    progress.finish(Restore, code == 4 || complete != true ? "Partial" : "Done", found.front().string());
    return found.front();
}

#endif
int update(const fs::path& workspace, const fs::path& input, const fs::path& binary,
           Options options) {
    const auto local_path = workspace / "config/update-inputs.json";
    const auto local = fs::is_regular_file(local_path) ? read_json(local_path) : Json::object();
    const auto build = build_name(options, input, local);
    const std::regex valid_build(client_build_pattern);
    std::smatch match;
    require(std::regex_match(build, match, valid_build));
    const auto family = match[1].str();
    ProfileWorkspace staging(workspace, path_option(options, "--out"));
    const auto& root = staging.path;
    std::cout << root.string() << std::endl;
    Progress progress(root);

    try {
        progress.start(Prepare);
        auto raw = path_option(options, "--obfproto");
        auto dump = path_option(options, "--dump");
        auto recovery = path_option(options, "--recovery");
        fs::path exe;
        if (input.extension() == ".proto") {
            require(raw.empty() || raw == input);
            raw = input;
        } else {
            exe = prepare_client(input, root, client_executables.at(family));
        }
        Json receipt{{"client_build", build}, {"input", input.string()},
            {"client", exe.string()}, {"family", family},
            {"mode", exe.empty() ? "proto" : "client"}, {"skip_video_assets", !exe.empty()}};
        write_json(root / "input.json", receipt);
        progress.finish(Prepare, "Done", exe.empty() ? raw.string() : "");
        const auto rozelle = workspace.parent_path() / "rozelle";
        if (!exe.empty()) {
            const auto relative = exe.parent_path().lexically_relative(fs::canonical(root));
            if (!relative.empty() && *relative.begin() != ".." && relative != ".") {
                const auto renamed = root / (family + match[2].str());
                require(!fs::exists(renamed));
                fs::rename(exe.parent_path(), renamed);
                exe = fs::canonical(renamed / exe.filename());
                receipt["client"] = exe.string();
                write_json(root / "input.json", receipt);
            }
        }
        if (options.contains("--prepare-only")) {
            staging.keep();
            return 0;
        }

        if (dump.empty() && raw.empty() && recovery.empty()) {
#ifdef _WIN32
            throw std::runtime_error("");
#else
            if (!options.contains("--pid") && !options.contains("--no-launch")) {
                progress.start(Launch);
                const auto config = read_json(rozelle / "commnad/rozelle.json");
                const auto pid = launch_client(rozelle, root, exe, config);
                options.emplace("--pid", pid);
                progress.finish(Launch, "Done", "" + pid);
            } else {
                progress.finish(Launch, "Skipped", "");
            }
            progress.start(Dump);
            dump = acquire_dump(rozelle, root, exe, build, options);
            progress.finish(Dump, "Done", dump.string());
#endif
        } else {
            progress.finish(Launch, "Skipped", "");
            progress.finish(Dump, dump.empty() ? "Skipped" : "Provided", dump.string());
        }
        if (raw.empty() && !dump.empty()) {
            raw = find_proto(dump);
        }
        require(fs::is_regular_file(raw));
        if (recovery.empty() && !dump.empty() && !exe.empty()) {
#ifndef _WIN32
            progress.start(Restore);
            recovery = recover_proto(workspace.parent_path() / "nyxora", root, dump, raw,
                                     exe, build, progress);
#else
            throw std::runtime_error("");
#endif
        } else {
            const auto status = recovery.empty() ? "Skipped" :
                read_json(recovery / "proof_report.json").at("verified_counts").at("opaque_identifiers_remaining") == 0 ?
                    "Provided" : "Partial";
            progress.finish(Restore, status, recovery.string());
        }

        progress.start(Protocol);
        auto ids = path_option(options, "--packet-ids");
        if (ids.empty()) {
            auto name = raw.stem().string();
            const auto prefix = std::string("Genshin_");
            const auto candidate = name.starts_with(prefix) ?
                raw.parent_path() / ("packetIds_" + name.substr(prefix.size()) + ".json") : fs::path{};
            if (fs::is_regular_file(candidate)) {
                ids = candidate;
            } else if (fs::is_regular_file(raw.parent_path() / "packetIds.json")) {
                ids = raw.parent_path() / "packetIds.json";
            }
        }
        const auto result = generate_protocol(raw, ids, recovery, exe, build,
                                              root / "protocol", root / "protocol.log");
        progress.finish(Protocol, "Done");

        const auto resources = path_option(options, "--resources");
        const auto reference=path_option(options,"--resource-reference");
        const auto bindings=path_option(options,"--resource-bindings");
        const auto lua=path_option(options,"--lua-root");
        require((reference.empty() && bindings.empty() && lua.empty()) ||
                (!resources.empty() && !recovery.empty()));
        if (!resources.empty()) {
            progress.start(Resources);
            const auto resource_receipt = read_json(resources / "receipt.json");
            require(result.contains("client_sha256") &&
                        resource_receipt.at("client_sha256") == result.at("client_sha256") &&
                        resource_receipt.at("resources_complete") == true);
            for (const auto& name : {"_ExcelBinOutput", "_BinOutput"}) {
                require(fs::is_directory(resources / "Data" / name) &&
                            !fs::is_empty(resources / "Data" / name));
            }
            const auto text=fs::is_directory(resources/"TextMap") ? resources/"TextMap" : resources/"Data/TextMap";
            require(fs::is_directory(text) && !fs::is_empty(text));
            const auto compiler = binary.parent_path() / combat_compiler;
            if (recovery.empty()) {
                const auto log = root / "resources.log";
                require(run({compiler.string(), resources.string(), build, (root / "combat").string()}, log) == 0);
                progress.finish(Resources, "Done");
            } else {
#ifdef _WIN32
                const bool executable = fs::is_regular_file(compiler);
#else
                const bool executable = !access(compiler.c_str(), X_OK);
#endif
                require(executable && fs::is_directory(resources / "Data/_BinOutput/Ability/Temp"));
            }
        } else {
            progress.finish(Resources, "Skipped", "");
        }

        if (!recovery.empty()) {
            progress.start(Build);
            const auto profile_out = workspace / "profiles/generated" / build;
            staging.check_output(profile_out, {input, raw, ids});
            ProfileInputs extra;
            extra.metadata_path = dump;
            const auto published = raw.parent_path();
            if (fs::is_regular_file(published / "client_crypto.json"))
                extra.crypto_json = published / "client_crypto.json";
            if (fs::is_regular_file(published / "client_symbols.json"))
                extra.symbols_json = published / "client_symbols.json";
            extra.client_exe = exe;
            extra.resources_dir = resources;
            extra.resource_reference=reference;
            extra.resource_bindings=bindings;
            extra.lua_root=lua;
            generate_enhanced_profile(workspace, recovery, extra, build, profile_out, staging, true, !resources.empty());
            return 0;
        }

        progress.finish(Build, "Blocked");
        progress.finish(Deploy, "Blocked");
        return 4;
    } catch (const std::exception& error) {
        progress.fail_running("");
        throw;
    }
}
}
}

int main(int argc, char** argv) {
    using namespace astralia::update;
    try {
        require(argc >= 2);
        Options options;
        std::string input;
        bool catalog_mode = false;
        int first_option = 3;
        require(argc >= 3);
        {
            input = argv[2];
            if (input == "profile-encounters") {
                require(argc == 6 || (argc == 8 && std::string_view(argv[6]) == "--metadata"));
                std::cout << compile_encounter_resources(argv[3], argv[4], argv[5], fs::canonical(argv[1]),
                                                        argc == 8 ? argv[7] : "").dump(2) << '\n';
                return 0;
            }
            if (input == "profile") {
                require(argc >= 4 && !std::string_view(argv[3]).starts_with("--"));
                catalog_mode = true;
                input = argv[3];
                first_option = 4;
            }
        }
        if (input == "status") {
            require(argc == 4);
            std::cout << read_json(fs::path(argv[3]) / "progress.json").dump() << '\n';
            return 0;
        }
        if (input == "init-canonical") {
            require(argc >= 4);
            const auto workspace = fs::canonical(argv[1]);
            const auto target = fs::canonical(argv[3]);
            ProfileWorkspace staging(workspace);
            const auto bundle = load_deobf_bundle(target, {}, staging.path);
            const auto out_path = workspace / "update/canonical-contract.json";
            const auto contract = build_canonical_contract(workspace, bundle, out_path);
            return 0;
        }
        const std::set<std::string> keys = catalog_mode
            ? std::set<std::string>{"--build", "--out", "--translations", "--against",
                                    "--transforms", "--crypto", "--symbols", "--metadata", "--resources", "--client-exe",
                                    "--combat-defaults","--resource-reference","--resource-bindings","--lua-root"}
            : std::set<std::string>{"--build", "--out", "--dump",
                "--obfproto", "--packet-ids", "--recovery", "--resources", "--pid",
                "--resource-reference","--resource-bindings","--lua-root"};
        for (int i = first_option; i < argc; ++i) {
            const std::string key = argv[i];
            if (catalog_mode && (key == "--force" || key == "--allow-partial")) {
                require(options.emplace(key, "").second);
                continue;
            }
            if (!catalog_mode && (key == "--prepare-only" || key == "--no-launch")) {
                require(options.emplace(key, "").second);
                continue;
            }
            require(keys.contains(key) && i + 1 < argc);
            require(options.emplace(key, argv[++i]).second);
        }
        if (catalog_mode) {
            return create_catalog(fs::canonical(argv[1]), fs::canonical(input), std::move(options));
        }
        return update(fs::canonical(argv[1]), fs::canonical(input), fs::canonical(argv[0]),
                      std::move(options));
    } catch (const std::exception& error) {
        return 1;
    }
}

#pragma endregion

#pragma region profile_json.cpp
#define ASTRALIA_JSON_IMPLEMENTATION
#include "profile_json.hpp"
#include "profile_io.hpp"
#include <unordered_map>
#include <unordered_set>
#include <algorithm>
#include <charconv>
#ifdef ASTRALIA_SIMDJSON
#include <simdjson.h>
#endif

namespace astralia::update {
using Document = nlohmann::json;

namespace {
struct ResourceSchema {
    std::filesystem::path root, source;
    std::unordered_map<std::string,std::string> fields, types;
    Document projections, tagged, defaults, sequences;
};
std::optional<ResourceSchema> resource_schema;

struct ResourceReader {
    const ResourceSchema& schema;
    const std::string& input;
    std::string output;
    size_t at=0, start=0;
    void skip() {
        at=input.find_first_not_of(" \r\n\t",at);
        if (at==input.npos) throw std::runtime_error("");
    }
    void replace(size_t from,const std::string& value) {
        output.append(input,start,from-start);
        output+=value;
        start=at;
    }
    std::string token() {
        const auto from=at;
        if (input.at(at++)!='"') throw std::runtime_error("");
        bool escaped=false;
        for (;;) {
            at=input.find_first_of("\\\"",at);
            if (at==input.npos) throw std::runtime_error("");
            if (input[at++]=='"') break;
            escaped=true;
            ++at;
        }
        return escaped ? Document::parse(input.substr(from,at-from)).get<std::string>() :
            input.substr(from+1,at-from-2);
    }
    static void unwrap(Document& value,const Document& rule) {
        const auto* node=&value;
        for (const auto& name:rule.at("path")) {
            if (!node->is_object()) return;
            const auto item=node->find(name.get_ref<const std::string&>());
            if (item==node->end()) {
                if (node->empty() && rule.value("zero",false)) value=0;
                return;
            }
            if (node->size()!=1) return;
            node=&*item;
        }
        if (node->is_primitive()) value=Document(*node);
    }
    std::optional<Document> scalar(const std::string& slot,const Document& node) const {
        if (!node.is_object() || !node.contains("$type") || !node.at("$type").is_string()) return {};
        const auto& type=node.at("$type").get_ref<const std::string&>();
        const auto& types=schema.tagged.at(slot);
        if (!types.contains(type)) return {};
        const Document* payload=nullptr;
        for (const auto& [label,value]:node.items()) {
            if (!types.at(type).contains(label)) continue;
            if (payload || !(value.is_number() || value.is_string())) throw std::runtime_error("");
            payload=&value;
        }
        if (payload) return *payload;
        if (node.size()==1 && schema.defaults.contains(slot) && schema.defaults.at(slot).contains(type))
            return schema.defaults.at(slot).at(type);
        return {};
    }
    std::optional<Document> project_box(const std::string& slot,const Document& node) const {
        if (auto value=scalar(slot,node)) return value;
        if (node.size()!=2 || !node.contains("$type") || !node.at("$type").is_string() ||
            !schema.sequences.contains(slot)) return {};
        const auto& rules=schema.sequences.at(slot);
        const auto& type=node.at("$type").get_ref<const std::string&>();
        if (!rules.contains(type)) return {};
        const auto& rule=rules.at(type);
        const auto& key=rule.at("field").get_ref<const std::string&>();
        const auto& atoms=rule.at("atoms");
        if (!node.contains(key) || !node.at(key).is_array()) return {};
        auto result=Document::array();
        for (const auto& item:node.at(key)) {
            if (auto value=scalar(slot,item)) result.push_back(std::move(*value));
            else if (const auto found=atoms.find(item.dump());found!=atoms.end()) result.push_back(*found);
            else return {};
        }
        return result;
    }
    void read(unsigned depth,const std::string& key={}) {
        if (depth>256) throw std::runtime_error("");
        skip();
        const auto from=at;
        const char c=input[at];
        if (c=='"') {
            const auto name=token();
            if (key=="$type")
                if (auto i=schema.types.find(name);i!=schema.types.end()) replace(from,Document(i->second).dump());
            return;
        }
        if (c!='{' && c!='[') {
            at=input.find_first_of(",]} \r\n\t",at);
            if (at==input.npos) at=input.size();
            if (at==from) throw std::runtime_error("");
            return;
        }
        const char end=c=='{' ? '}' : ']';
        const auto rule=schema.projections.find(key);
        const auto saved=output.size(), before=start;
        ++at;
        skip();
        std::unordered_set<std::string> names;
        std::string wrapper;
        if (input[at]!=end) for (;;) {
            std::string name;
            if (c=='{') {
                const auto pos=at;
                name=token();
                if (schema.tagged.contains(name)) wrapper=name;
                if (auto i=schema.fields.find(name);i!=schema.fields.end()) {
                    name=i->second;
                    replace(pos,Document(name).dump());
                }
                if (!names.insert(name).second) throw std::runtime_error("");
                skip();
                if (input.at(at++)!=':') throw std::runtime_error("");
            }
            read(depth+1,name);
            skip();
            if (input[at]==end) break;
            if (input[at++]!=',') throw std::runtime_error("");
            skip();
        }
        ++at;
        if (!wrapper.empty() && names.size()==1) {
            const auto box=Document::parse(input.substr(from,at-from));
            if (auto value=project_box(wrapper,box.at(wrapper))) {
                output.resize(saved);
                start=before;
                replace(from,value->dump());
                return;
            }
        }
        if (rule!=schema.projections.end() && c=='{') {
            auto doc=Document::parse(input.substr(from,at-from));
            const auto old=doc;
            if (rule->value("dictionary",false)) {
                for (auto& entry:doc) unwrap(entry,*rule);
            } else unwrap(doc,*rule);
            if (old!=doc) {
                output.resize(saved);
                start=before;
                replace(from,doc.dump());
            }
        }
    }
};
}

void ResourceView::open(const std::filesystem::path& data,const std::filesystem::path& bindings) {
    if (resource_schema || !std::filesystem::is_directory(data)) throw std::runtime_error("");
    const auto doc=Document::parse(std::ifstream(bindings));
    if (doc.at("schema")!="nyxora.resource-bindings/1") throw std::runtime_error("");
    ResourceSchema value;
    value.root=std::filesystem::absolute(data).lexically_normal();
    value.source=bindings;
    doc.at("fields").get_to(value.fields);
    doc.at("types").get_to(value.types);
    value.projections=doc.value("projections",Document::object());
    value.tagged=doc.value("tagged",Document::object());
    value.defaults=doc.value("tagged_defaults",Document::object());
    value.sequences=doc.value("sequences",Document::object());
    resource_schema.emplace(std::move(value));
    active_=true;
}
ResourceView::~ResourceView() {
    if (active_) resource_schema.reset();
}
std::vector<std::string> ResourceView::command(std::vector<std::string> args) {
    if (resource_schema) args.insert(args.end(),{"--resource-bindings",resource_schema->source.string()});
    return args;
}
std::string ResourceView::project(const std::filesystem::path& file,std::string bytes) {
    if (!resource_schema || file.extension()!=".json") return bytes;
    const auto rel=std::filesystem::absolute(file).lexically_normal().lexically_relative(resource_schema->root);
    if (rel.empty() || *rel.begin()=="..") return bytes;
    ResourceReader reader{*resource_schema,bytes,{}};
    reader.read(0);
    if (bytes.find_first_not_of(" \r\t\n",reader.at)!=bytes.npos) throw std::runtime_error("");
    if (!reader.start) return bytes;
    reader.output.append(bytes,reader.start);
    return std::move(reader.output);
}

#ifdef ASTRALIA_SIMDJSON
namespace {
namespace dom = simdjson::dom;
using Kind = dom::element_type;
struct UseReferenceParser {};

bool has_integer_negative_zero(const std::string& bytes) {
    for (auto i = bytes.find("-0"); i != bytes.npos; i = bytes.find("-0", i + 2)) {
        if (i + 2 == bytes.size() || std::string_view(",]} \n\r\t").find(bytes[i+2]) != std::string_view::npos)
            return true;
    }
    return false;
}

Document materialize(dom::element e) {
    switch (e.type()) {
    case Kind::OBJECT: {
        Document result = Document::object();
        auto& entries = result.get_ref<Document::object_t&>();
        for (const auto [key, child] : e.get_object()) {
            if (!entries.emplace(std::string(key), materialize(child)).second)
                throw UseReferenceParser{};
        }
        return result;
    }
    case Kind::ARRAY: {
        const auto children = e.get_array().value();
        Document result = Document::array();
        auto& array = result.get_ref<Document::array_t&>();
        array.reserve(children.size());
        for (const auto child : children) array.emplace_back(materialize(child));
        return result;
    }
    case Kind::STRING: return std::string(e.get_string().value());
    case Kind::BOOL: return e.get_bool().value();
    case Kind::DOUBLE: return e.get_double().value();
    case Kind::UINT64: return e.get_uint64().value();
    case Kind::INT64: {
        const auto n = e.get_int64().value();
        return n < 0 ? Document(n) : Document(static_cast<std::uint64_t>(n));
    }
    case Kind::NULL_VALUE: return nullptr;
    default: throw UseReferenceParser{};
    }
}

bool decode(const std::string& bytes, Document& result,
            std::vector<std::vector<std::string>>* orders = nullptr) {
    if (has_integer_negative_zero(bytes)) return false;

    thread_local dom::parser small;
    dom::parser large;
    auto& parser = bytes.size() <= 1024 * 1024 ? small : large;
    dom::element root;
    if (parser.parse(bytes).get(root)) return false;
    if (orders && !root.is_array()) return false;
    try {
        result = materialize(root);
        if (orders && root.is_array()) {
            const auto rows = root.get_array().value();
            orders->reserve(rows.size());
            for (const auto row : rows) {
                auto& keys = orders->emplace_back();
                dom::element modifiers;
                if (row["Default"]["modifiers"].get(modifiers)) continue;
                if (!modifiers.is_object()) return false;
                for (auto field : modifiers.get_object()) keys.emplace_back(field.key);
            }
        }
        return true;
    } catch (const UseReferenceParser&) {
        return false;
    }
}
}
#endif

Document parse_profile_json(const std::string& bytes, bool exceptions) {
#ifdef ASTRALIA_SIMDJSON
    Document result;
    if (decode(bytes, result)) return result;
#endif

    return Document::parse(bytes, nullptr, exceptions);
}

namespace {
bool decimal_key(std::string_view key, std::uint64_t& result) {
    if (key.empty() || (key.size() > 1 && key.front() == '0')) return false;
    auto [end, error] = std::from_chars(key.data(), key.data() + key.size(), result);
    return error == std::errc{} && end == key.data() + key.size();
}
}

ProfileText::ProfileText(const std::string& bytes) {
    const auto append = [&](std::uint64_t hash, std::string_view text) {
        index_.push_back({hash, text_.size(), text.size()});
        text_.append(text);
    };
    const auto less = [](const Entry& a, const Entry& b) { return a.hash < b.hash; };
#ifdef ASTRALIA_SIMDJSON

    dom::parser parser;
    dom::object entries;
    if (!parser.parse(bytes).get_object().get(entries)) {
        index_.reserve(entries.size());
        text_.reserve(bytes.size());
        for (const auto [key, item] : entries) {
            std::uint64_t hash;
            std::string_view text;
            if (!decimal_key(key, hash) || item.get_string().get(text)) break;
            append(hash, text);
        }
        if (index_.size() == entries.size()) {
            std::sort(index_.begin(), index_.end(), less);
            if (std::adjacent_find(index_.begin(), index_.end(),
                    [](const Entry& a, const Entry& b) { return a.hash == b.hash; }) == index_.end()) {
                compact_ = true;
                return;
            }
        }
        index_.clear();
        text_.clear();
    }
#endif
    original_ = Document::parse(bytes);
    if (!original_.is_object()) return;

    index_.reserve(original_.size());
    bool canonical = true;
    for (const auto& [key, item] : original_.items()) {
        if (!item.is_string()) { canonical = false; continue; }
        std::uint64_t hash;
        if (!decimal_key(key, hash)) {
            canonical = false;
            try { hash = std::stoull(key); }
            catch (const std::invalid_argument&) { continue; }
            catch (const std::out_of_range&) { continue; }
        }
        append(hash, item.get_ref<const std::string&>());
    }
    if (canonical) {
        original_ = nullptr;
        compact_ = true;
        std::sort(index_.begin(), index_.end(), less);
    } else {
        std::stable_sort(index_.begin(), index_.end(), less);
    }
}

std::optional<std::string_view> ProfileText::by_hash(std::uint64_t hash) const {
    auto it = std::lower_bound(index_.begin(), index_.end(), hash,
                               [](const Entry& row, std::uint64_t h) { return row.hash < h; });
    if (it == index_.end() || it->hash != hash) return std::nullopt;
    return view(*it);
}

std::optional<std::string_view> ProfileText::label(const std::string& key) const {
    if (!compact_) {
        const auto it = original_.find(key);
        if (it == original_.end() || !it->is_string()) return std::nullopt;
        return it->get_ref<const std::string&>();
    }
    std::uint64_t hash;
    if (!decimal_key(key, hash)) return std::nullopt;
    return by_hash(hash);
}

std::string ProfileText::value(const std::string& key, const std::string& fallback) const {
    if (!compact_) return original_.is_object() ? original_.value(key, fallback) : fallback;
    const auto text = label(key);
    return text ? std::string(*text) : fallback;
}

AbilityDocument parse_ability_json(const std::string& bytes) {
#ifdef ASTRALIA_SIMDJSON
    AbilityDocument result;
    if (decode(bytes, result.rows, &result.modifier_keys)) return result;
#endif
    return read_ordered_abilities(bytes);
}
}

#ifdef ASTRALIA_SHARED_JSON
template std::string nlohmann::basic_json<>::dump(int, char, bool, nlohmann::json::error_handler_t) const;
#endif

#pragma endregion

#pragma region protocol.cpp
#include "update.hpp"

#include <google/protobuf/descriptor.pb.h>
#include <google/protobuf/compiler/parser.h>
#include <google/protobuf/io/tokenizer.h>
#include <google/protobuf/io/zero_copy_stream_impl.h>

#include <algorithm>
#include <charconv>
#include <cstdlib>
#include <fstream>
#include <map>
#include <regex>
#include <set>
#include <sstream>

namespace astralia::update {
namespace {

using Descriptor = google::protobuf::DescriptorProto;
using Schema = std::map<std::string, Descriptor>;
using CommandIds = std::map<std::string, unsigned>;

struct Proto {
    Schema messages;
    CommandIds commands;
    std::map<std::string, std::string> originals;
    bool linked = false;
};

std::string read_text(const fs::path& path);

unsigned command_id(std::string_view text) {
    unsigned value = 0;
    const auto end = text.data() + text.size();
    const auto result = std::from_chars(text.data(), end, value);
    require(result.ec == std::errc{} && result.ptr == end && value > 0 &&
                value <= 65535);
    return value;
}

Proto compile_proto(const fs::path& source, const fs::path& output,
                    const fs::path& log, bool allow_unlinked = false, bool include_imports = false) {
    const auto folder = source.parent_path().string();
    std::vector<std::string> args{"protoc", "--proto_path=" + folder, "--include_source_info",
                                  "--descriptor_set_out=" + output.string()};
    if (include_imports) args.push_back("--include_imports");
    args.push_back(source.string());
    const bool linked = run(args, log) == 0;
    google::protobuf::FileDescriptorSet descriptors;
    int source_index = 0;
    if (linked) {
        std::ifstream input(output, std::ios::binary);
        require(descriptors.ParseFromIstream(&input));
        while (source_index < descriptors.file_size() &&
               descriptors.file(source_index).name() != source.filename().string()) {
            ++source_index;
        }
        require(source_index < descriptors.file_size());
    } else {
        if (!allow_unlinked) {
            throw std::runtime_error("");
        }
        std::ifstream input(source);
        google::protobuf::io::IstreamInputStream stream(&input);
        google::protobuf::io::Tokenizer tokens(&stream, nullptr);
        google::protobuf::compiler::Parser parser;
        tokens.set_comment_style(google::protobuf::io::Tokenizer::CPP_COMMENT_STYLE);
        require(parser.Parse(&tokens, descriptors.add_file()));
    }
    const auto& file = descriptors.file(source_index);
    Proto result;
    result.linked = linked;
    for (const auto& message : file.message_type()) {
        require(result.messages.emplace(message.name(), message).second);
    }
    const std::regex pattern(R"(\bCmdId:[ \t]*([^\s|]+))", std::regex::icase);
    const std::regex original(R"((?:^|\n)[ \t]*Original:[ \t]*([A-Za-z_][A-Za-z_0-9]*)[ \t]*(?:\r?\n|$))");
    for (const auto& location : file.source_code_info().location()) {
        if (location.path_size() != 2 || location.path(0) != 4 ||
            !location.has_leading_comments()) {
            continue;
        }
        std::smatch match;
        const auto& comments = location.leading_comments();
        const auto& name = file.message_type(location.path(1)).name();
        if (std::regex_search(comments, match, original)) {
            result.originals.emplace(name, match[1].str());
        }
        for (auto it = std::sregex_iterator(comments.begin(), comments.end(), pattern);
             it != std::sregex_iterator(); ++it) {
            if ((*it)[1] == "-") continue;
            const auto id = command_id((*it)[1].str());
            const auto [entry, inserted] = result.commands.emplace(name, id);
            require(inserted || entry->second == id);
        }
    }
    return result;
}

CommandIds load_command_ids(const fs::path& path, const Proto& schema,
                            const std::string& build, const std::string& client_hash) {
    if (path.empty()) {
        return schema.commands;
    }
    const auto document = read_json(path);
    if (document.contains("dump_metadata")) {
        const auto& metadata = document.at("dump_metadata");
        const auto version = metadata.value("client_version", std::string());
        const auto client_build = metadata.value("client_build", std::string());
        const auto hash = metadata.value("executable_sha256", std::string());
        require((version.empty() || version == build.substr(7)) &&
                    (client_build.empty() || client_build == build) &&
                    (hash.empty() || client_hash.empty() || hash == client_hash));
    }
    const auto& rows = document.contains("packet_ids") ? document.at("packet_ids") : document;
    require(rows.is_object());
    CommandIds ids;
    for (const auto& [name, value] : rows.items()) {
        require(schema.messages.contains(name) && value.is_number_integer());
        const auto id = command_id(value.dump());
        const auto comment = schema.commands.find(name);
        require(comment == schema.commands.end() || comment->second == id);
        ids.emplace(name, id);
    }
    for (const auto& [name, id] : schema.commands) {
        require(ids.contains(name));
    }
    return ids;
}

struct Name {
    std::string recovered;
    std::string grade;
};

bool same_numbered_shape(const Descriptor& raw, const Descriptor& recovered) {
    using Field = google::protobuf::FieldDescriptorProto;
    const auto oneofs = [](const Descriptor& descriptor) {
        std::map<int, std::set<int>> groups;
        for (const auto& field : descriptor.field()) {
            if (field.has_oneof_index()) {
                groups[field.oneof_index()].insert(field.number());
            }
        }
        std::set<std::set<int>> members;
        for (const auto& [index, group] : groups) {
            members.insert(group);
        }
        return members;
    };
    if (raw.field_size() != recovered.field_size() || oneofs(raw) != oneofs(recovered)) {
        return false;
    }
    std::map<int, const Field*> fields;
    for (const auto& field : recovered.field()) {
        fields.emplace(field.number(), &field);
    }
    for (const auto& source : raw.field()) {
        const auto it = fields.find(source.number());
        if (it == fields.end()) {
            return false;
        }
        const auto& target = *it->second;
        const auto packed = [](const Field& field) {
            return field.options().has_packed() ? (field.options().packed() ? 1 : 0) : -1;
        };
        if (source.type() != target.type() || source.label() != target.label() ||
            source.has_oneof_index() != target.has_oneof_index() ||
            packed(source) != packed(target)) {
            return false;
        }
    }
    return true;
}

struct CatalogEntry {
    std::string name;
    std::string original;
    unsigned id;
};

std::string read_text(const fs::path& path) {
    std::ifstream input(path, std::ios::binary);
    require(bool(input));
    std::ostringstream text;
    text << input.rdbuf();
    require(!input.bad());
    auto content = text.str();
    if (content.starts_with("\xef\xbb\xbf")) content.erase(0, 3);
    return content;
}

std::vector<CatalogEntry> read_catalog_text(const std::string& content) {
    const std::regex row(R"(^\s*([A-Za-z_]\w*)\s*(?:[=,]|[ \t])\s*([0-9]+)\s*[,;]?\s*(?://.*)?$)");
    const std::regex attributed(
        R"re(^\s*\[(?:[A-Za-z_]\w*::)?OriginalName\("([A-Za-z_]\w*)"\)\]\s*([A-Za-z_]\w*)\s*=\s*([0-9]+)\s*[,;]?\s*(?://.*)?$)re");
    const std::regex ignored(R"(^\s*(?:(?://|#).*|[{}];?)?\s*$)");
    const std::regex enum_header(R"(^\s*(?:public\s+)?enum\s+[A-Za-z_]\w*(?:\s*:\s*[A-Za-z_]\w*)?\s*\{?\s*$)");
    std::vector<CatalogEntry> entries;
    std::istringstream input(content);
    for (std::string line; std::getline(input, line);) {
        std::smatch match;
        if (std::regex_match(line, match, attributed)) {
            entries.push_back({match[2].str(), match[1].str(), command_id(match[3].str())});
        } else if (std::regex_match(line, match, row)) {
            entries.push_back({match[1].str(), {}, command_id(match[2].str())});
        } else {
            require(std::regex_match(line, ignored) || std::regex_match(line, enum_header));
        }
    }
    return entries;
}

std::map<std::string, std::string> read_translations(const fs::path& path) {
    std::istringstream input(read_text(path));
    const std::regex row(R"(^\s*([A-Za-z_]\w*)\s+-\s+([A-Za-z_]\w*)\s*$)");
    std::map<std::string, std::string> translations;
    for (std::string line; std::getline(input, line);) {
        if (line.find_first_not_of(" \t\r") == std::string::npos) continue;
        std::smatch match;
        require(std::regex_match(line, match, row));
        const auto [entry, inserted] = translations.emplace(match[1].str(), match[2].str());
        require(inserted || entry->second == match[2]);
    }
    return translations;
}

Json compare_catalog_ids(const fs::path& path, const std::string& build,
                         const std::vector<CatalogEntry>& entries) {
    const auto old = read_json(path);
    const auto old_schema = old.value("schema", std::string());
    require((old_schema == "astralia.packet-catalog/1") && old.at("packets").is_array());
    CommandIds previous;
    for (const auto& row : old.at("packets")) {
        const auto name = row.at("name").get<std::string>();
        const auto id = command_id(row.at("cmd_id").dump());
        require(!name.empty() && previous.emplace(name, id).second);
    }
    require(!previous.empty());
    Json added = Json::array(), changed = Json::array(), removed = Json::array();
    for (const auto& [name, original, id] : entries) {
        const auto it = previous.find(name);
        if (it == previous.end()) {
            added.push_back({{"name", name}, {"cmd_id", id}});
        } else {
            if (it->second != id) {
                changed.push_back({{"name", name}, {"previous_cmd_id", it->second}, {"cmd_id", id}});
            }
            previous.erase(it);
        }
    }
    for (const auto& [name, id] : previous) {
        removed.push_back({{"name", name}, {"cmd_id", id}});
    }
    return {{"schema", "astralia.packet-id-diff/1"}, {"previous_build", old.at("client_build")},
            {"client_build", build}, {"added", std::move(added)}, {"removed", std::move(removed)},
            {"changed_cmd_ids", std::move(changed)}};
}
}

Json generate_catalog(const fs::path& input, const fs::path& translations, const fs::path& against,
                      const std::string& build, const fs::path& output) {
    require(fs::is_regular_file(input));
    require(!fs::exists(fs::symlink_status(output)));
    fs::create_directories(output.parent_path());
    auto temporary = temporary_directory(output.parent_path());
    struct Cleanup {
        fs::path path;
        ~Cleanup() { std::error_code error; fs::remove_all(path, error); }
    } staging{temporary};
    const auto input_hash = sha256(input);
    const auto content = read_text(input);
    const std::regex proto_declaration(R"(^[ \t]*(?:syntax\s*=|package\s+\w+|message\s+\w+\s*\{))",
                                       std::regex::multiline);
    const bool is_proto = input.extension() == ".proto" || std::regex_search(content, proto_declaration);
    std::vector<CatalogEntry> entries;
    Json manifest{{"client_build", build}, {"source_sha256", input_hash},
                  {"source_format", is_proto ? "protobuf" : "packet_list"}};
    if (is_proto) {
        const auto log = staging.path / "protoc.log";
        const auto schema = compile_proto(input, staging.path / "deobf.desc", log, false, true);
        fs::copy_file(input, staging.path / "deobf.proto");
        require(sha256(staging.path / "deobf.proto") == input_hash);
        fs::remove(log);
        for (const auto& [name, id] : schema.commands) {
            const auto original = schema.originals.find(name);
            entries.push_back({name, original == schema.originals.end() ? "" : original->second, id});
        }
    } else {
        entries = read_catalog_text(content);
    }
    require(sha256(input) == input_hash);
    require(!entries.empty());
    if (!translations.empty()) {
        const auto hash = sha256(translations);
        const auto names = read_translations(translations);
        require(sha256(translations) == hash);
        manifest["translations_sha256"] = hash;
        unsigned translated = 0;
        for (auto& entry : entries) {
            if (const auto it = names.find(entry.name); it != names.end() && it->second != entry.name) {
                if (entry.original.empty()) entry.original = entry.name;
                entry.name = it->second;
                ++translated;
            }
        }
        manifest["translated_packet_count"] = translated;
    }
    std::ranges::sort(entries, {}, [](const auto& entry) { return std::pair{entry.id, entry.name}; });
    static constexpr auto zero_name = "ASTRALIA_CMD_ID_UNSPECIFIED";
    std::set<std::string> names{zero_name};
    std::map<unsigned, unsigned> counts;
    Json rows = Json::array();
    for (const auto& [name, original, id] : entries) {
        require(names.insert(name).second);
        ++counts[id];
        Json row{{"name", name}, {"cmd_id", id}};
        if (!original.empty() && name != original) row["original_name"] = original;
        rows.push_back(std::move(row));
    }
    Json shared = Json::array();
    for (const auto& [id, count] : counts) {
        if (count > 1) shared.push_back(id);
    }
    write_json(staging.path / "packet-catalog.json",
               {{"schema", "astralia.packet-catalog/1"}, {"client_build", build}, {"packets", std::move(rows)}});
    if (!against.empty()) {
        write_json(staging.path / "packet-id-diff.json", compare_catalog_ids(against, build, entries));
    }
    std::ofstream readable(staging.path / "packet-ids.proto");
    readable << "syntax = \"proto3\";\n\npackage astralia.catalog;\n\n"
             << "// " << build << "\nenum CmdId {\n";
    if (!shared.empty()) readable << "  option allow_alias = true;\n\n";
    readable << "  " << zero_name << " = 0;\n";
    for (const auto& [name, original, id] : entries) {
        readable << "  " << name << " = " << id << ";";
        readable << '\n';
    }
    readable << "}\n";
    readable.close();
    require(bool(readable));
    const auto log = staging.path / "catalog.log";
    const auto descriptor = staging.path / "catalog.desc";
    if (run({"protoc", "--proto_path=" + staging.path.string(),
             "--descriptor_set_out=" + descriptor.string(),
             (staging.path / "packet-ids.proto").string()}, log) != 0) {
        throw std::runtime_error("");
    }
    fs::remove(log);
    fs::remove(descriptor);
    manifest["schema"] = "astralia.protocol-profile/1";
    manifest["packet_count"] = entries.size();
    manifest["shared_cmd_ids"] = std::move(shared);
    write_json(staging.path / "manifest.json", manifest);
    fs::rename(staging.path, output);
    return manifest;
}

Json generate_protocol(const fs::path& raw, const fs::path& packet_ids,
                       const fs::path& recovery, const fs::path& client,
                       const std::string& build,
                       const fs::path& output, const fs::path& log) {
    require(fs::create_directory(output));
    const auto hash = sha256(raw);
    const auto copy = output / "obf.proto";
    fs::copy_file(raw, copy);
    require(sha256(copy) == hash);
    const auto source = compile_proto(copy, output / "obf.desc", log, recovery.empty());
    const auto client_hash = client.empty() ? std::string() : sha256(client);
    const auto commands = load_command_ids(packet_ids, source, build, client_hash);
    require(!commands.empty());

    Proto recovered;
    std::map<std::string, Name> names;
    Json result{{"schema", "astralia.protocol-candidate/1"}, {"client_build", build},
                {"raw_proto_sha256", hash}, {"obfuscated_messages", source.messages.size()},
                {"shape_comparison_scope", "top_level_numbered_fields"},
                {"packet_count", commands.size()}, {"raw_descriptor_linked", source.linked}};
    if (!client.empty()) {
        result["client_sha256"] = client_hash;
    }
    if (!recovery.empty()) {
        const auto proof = read_json(recovery / "proof_report.json");
        const auto& artifacts = proof.at("evaluation").at("artifacts");
        require(proof.at("all_proofs_passed") == true);
        for (const auto& file : {"deobf_full.proto", "deobf_enums.proto", "deobf_packetIds.json",
                                 "input-identities.json", "wire_transforms.json"}) {
            fs::copy_file(recovery / file, output / file);
            require(artifacts.at(file).at("sha256") == sha256(output / file));
        }
        write_json(output / "proof_report.json", proof);
        const auto transforms = read_json(output / "wire_transforms.json");
        const auto identities = read_json(output / "input-identities.json").at("files");
        require(transforms.at("client_build") == build && transforms.at("source_proto_sha256") == hash &&
                identities.at(proof.at("target").get<std::string>()).at("sha256") == hash);
        if (!client.empty()) {
            require(transforms.at("binary").at("sha256") == client_hash);
        }
        recovered = compile_proto(output / "deobf_full.proto", output / "deobf.desc", log, false, true);

        const auto packet_doc = read_json(output / "deobf_packetIds.json");
        for (const auto& row : packet_doc.at("packets")) {
            const auto original = row.at("raw_name").get<std::string>();
            require(commands.contains(original) && row.at("cmd_id") == commands.at(original) &&
                    names.emplace(original, Name{row.at("deobf_name"), row.at("proof_tier")}).second);
        }
        require(names.size() == commands.size());
        const auto& counts = proof.at("verified_counts");
        result["identifier_coverage_complete"] = counts.at("opaque_identifiers_remaining") == 0;
        result["opaque_identifiers_remaining"] = counts.at("opaque_identifiers_remaining");
    }
    Json packets = Json::array();
    size_t candidates = 0;
    std::map<unsigned, unsigned> id_counts;
    std::map<std::string, unsigned> name_counts;
    for (const auto& [name, id] : commands) {
        ++id_counts[id];
        if (const auto it = names.find(name); it != names.end()) {
            ++name_counts[it->second.recovered];
        }
    }
    for (const auto& [original, id] : commands) {
        Json row{{"obfuscated_name", original}, {"cmd_id", id},
                 {"shared_cmd_id", id_counts.at(id) > 1}, {"status", "unresolved"}};
        if (const auto it = names.find(original); it != names.end()) {
            const auto& name = it->second;
            row["name"] = name.recovered;
            row["name_grade"] = name.grade;
            const auto target = recovered.messages.find(name.recovered);
            if (!name.grade.ends_with("UNRESOLVED") && name.recovered != original) {
                if (name_counts.at(name.recovered) != 1 || target == recovered.messages.end()) {
                    row["status"] = "ambiguous_recovered_name";
                } else if (!same_numbered_shape(source.messages.at(original), target->second)) {
                    row["status"] = "numbered_shape_differs";
                } else {
                    row["status"] = "recovered_candidate";
                    ++candidates;
                }
            }
        }
        packets.push_back(std::move(row));
    }
    write_json(output / "packets.json", packets);
    result["recovered_packet_candidates"] = candidates;
    write_json(output / "manifest.json", result);
    return result;
}
}

#pragma endregion

#pragma region lua.cpp
#include <algorithm>
#include <array>
#include <cstdint>
#include <cstring>
#include <fstream>
#include <filesystem>
#include <memory>
#include <iterator>
#include <stdexcept>
#include <string>
#include <vector>
extern "C" {
#include "lua.h"
#include "lauxlib.h"
#include "lualib.h"
}
using Bytes = std::vector<unsigned char>;

constexpr std::array<unsigned,47> client_opcodes{
 21,22,28,24,38,26,36,41,34,40,31,43,29,0,1,2,3,4,5,6,7,8,9,10,
 11,12,13,14,15,16,17,18,19,20,46,35,44,32,25,30,42,39,33,27,45,37,23};
struct Chunk {
 Bytes& bytes; size_t offset=34;
 void skip(size_t n){if(n>bytes.size()-offset)throw std::runtime_error("");offset+=n;}
 unsigned byte(){if(offset>=bytes.size())throw std::runtime_error("");return bytes[offset++];}
 std::uint32_t count(){std::uint32_t n=0;for(unsigned i=0;i<4;++i)n|=byte()<<(i*8);return n;}
 void string(){std::uint64_t n=byte();if(n==255){n=0;for(unsigned i=0;i<8;++i)n|=std::uint64_t(byte())<<(i*8);}if(n)skip(n-1);}
 void function(bool to_client,unsigned depth=0){
  if(depth>64)throw std::runtime_error("");
  string();skip(11);const auto instructions=count();
  if(instructions>(bytes.size()-offset)/4)throw std::runtime_error("");
  for(unsigned i=0;i<instructions;++i){
   unsigned opcode=bytes[offset]&63;
   if(to_client){if(opcode>=client_opcodes.size())throw std::runtime_error("");opcode=client_opcodes[opcode];}
   else {const auto found=std::find(client_opcodes.begin(),client_opcodes.end(),opcode);if(found==client_opcodes.end())throw std::runtime_error("");opcode=found-client_opcodes.begin();}
   bytes[offset]=(bytes[offset]&0xc0)|opcode;skip(4);
  }
  auto n=count();if(n>bytes.size())throw std::runtime_error("");
  while(n--){switch(byte()){case 0:break;case 1:skip(1);break;case 3:case 19:skip(8);break;case 4:case 20:string();break;default:throw std::runtime_error("");}}
  skip(std::uint64_t(count())*2);n=count();if(n>bytes.size())throw std::runtime_error("");while(n--)function(to_client,depth+1);
  skip(std::uint64_t(count())*4);n=count();if(n>bytes.size())throw std::runtime_error("");while(n--){string();skip(8);}
  n=count();if(n>bytes.size())throw std::runtime_error("");while(n--)string();
 }
};
void opcodes(Bytes& bytes,bool to_client){Chunk chunk{bytes};chunk.function(to_client);if(chunk.offset!=bytes.size())throw std::runtime_error("");}
static Bytes read(const std::filesystem::path& path) {
    std::ifstream in(path, std::ios::binary);
    if (!in) throw std::runtime_error("");
    return Bytes(std::istreambuf_iterator<char>(in), {});
}

#ifndef ASTRALIA_LUA_TEST
static int collect(lua_State*, const void* data, size_t size, void* context) {
    auto& out = *static_cast<Bytes*>(context);
    const auto* begin = static_cast<const unsigned char*>(data);
    out.insert(out.end(), begin, begin + size);
    return 0;
}
#ifdef _WIN32
int wmain(int argc, wchar_t** argv) try {
#else
int main(int argc, char** argv) try {
#endif
    if (argc != 4 || std::filesystem::path(argv[1]) != "compile") return 2;
    std::unique_ptr<lua_State, decltype(&lua_close)> state(luaL_newstate(), lua_close);
    if (!state) return 1;
    const auto source = read(argv[2]);
    if (luaL_loadbuffer(state.get(), reinterpret_cast<const char*>(source.data()), source.size(), "") != LUA_OK)
        return 1;
    Bytes bytes;
    if (lua_dump(state.get(), collect, &bytes, 1)) return 1;
    if (bytes.size() < 34 || bytes[4] != 0x53 || bytes[13] != 8) return 1;
    opcodes(bytes, true);
    bytes[5] = 1;
    bytes.erase(bytes.begin() + 13);
    std::ofstream out(std::filesystem::path(argv[3]), std::ios::binary);
    out.write(reinterpret_cast<const char*>(bytes.data()), bytes.size());
    out.close();
    if (!out) return 1;
    return 0;
} catch (...) {
    return 1;
}
#endif

#pragma endregion
