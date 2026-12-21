#include <string>
#include <string_view>

namespace astralia::mizuki {
inline bool bag_badge_field(std::string_view field) {
    std::string key;
    for (char c : field)
        if (c != '_')
            key += (c >= 'A' && c <= 'Z') ? c + 32 : c;
    return key == "newbagitems" || key == "newbagitemlist" || key == "newbagitemset";
}
}

#ifndef ASTRALIA_BAG_FIELDS_ONLY
#include <windows.h>
#include <nlohmann/json.hpp>
#include <algorithm>
#include <cstdio>
#include <string>
#include <string_view>
#include <vector>

namespace {
using Json = nlohmann::json;
constexpr DWORD max_preference_bytes = 8 * 1024 * 1024;

struct RegistryKey {
    HKEY handle{};
    ~RegistryKey() { if (handle) RegCloseKey(handle); }
};

bool local_player(std::wstring_view name, const std::vector<std::wstring>& players) {
    if (!name.starts_with(L"USD_")) return false;
    name.remove_prefix(4);
    const auto suffix = name.find(L"_h");
    return suffix != name.npos && std::find(players.begin(), players.end(), name.substr(0, suffix)) != players.end();
}

struct Result {
    unsigned records{};
    std::size_t flags{};
    unsigned errors{};
};

void clear_key(HKEY key, const std::vector<std::wstring>& players, bool apply, Result& result) {
    DWORD name_size = 0;
    if (RegQueryInfoKeyW(key, nullptr, nullptr, nullptr, nullptr, nullptr, nullptr,
                        nullptr, &name_size, nullptr, nullptr, nullptr) != ERROR_SUCCESS) {
        ++result.errors;
        return;
    }
    std::wstring name(name_size + 1, L'\0');
    for (DWORD index = 0;; ++index) {
        DWORD length = static_cast<DWORD>(name.size());
        DWORD type = 0, size = 0;
        const auto status = RegEnumValueW(key, index, name.data(), &length, nullptr, &type, nullptr, &size);
        if (status == ERROR_NO_MORE_ITEMS) break;
        if (status != ERROR_SUCCESS) { ++result.errors; break; }
        if (type != REG_BINARY || size == 0 || size > max_preference_bytes ||
            !local_player(std::wstring_view(name.data(), length), players)) continue;

        std::string bytes(size, '\0');
        if (RegQueryValueExW(key, name.c_str(), nullptr, &type,
                             reinterpret_cast<BYTE*>(bytes.data()), &size) != ERROR_SUCCESS ||
            type != REG_BINARY) {
            ++result.errors;
            continue;
        }
        bytes.resize(size);
        const bool terminated = !bytes.empty() && bytes.back() == '\0';
        if (terminated) bytes.pop_back();
        auto data = Json::parse(bytes, nullptr, false);
        if (!data.is_object()) continue;

        std::size_t flags = 0;
        bool recognized = false;
        for (auto& [field, list] : data.items()) {
            if (!astralia::mizuki::bag_badge_field(field) || !list.is_array() ||
                !std::all_of(list.begin(),list.end(),[](const Json& id){return id.is_number_unsigned();})) continue;
            recognized = true;
            flags += list.size();
            list.clear();
        }
        if (!recognized) continue;
        ++result.records;
        if (apply && flags != 0) {
            auto updated = data.dump();
            if (terminated) updated.push_back('\0');
            if (RegSetValueExW(key, name.c_str(), 0, REG_BINARY,
                               reinterpret_cast<const BYTE*>(updated.data()),
                               static_cast<DWORD>(updated.size())) != ERROR_SUCCESS) {
                ++result.errors;
                continue;
            }
        }
        result.flags += flags;
    }
}

Result clear_bag(const wchar_t* path, const std::vector<std::wstring>& players, bool apply, std::wstring_view client) {
    RegistryKey root;
    Result result;
    const auto opened = RegOpenKeyExW(HKEY_CURRENT_USER, path, 0, KEY_ENUMERATE_SUB_KEYS, &root.handle);
    if (opened == ERROR_FILE_NOT_FOUND) return result;
    if (opened != ERROR_SUCCESS) { ++result.errors; return result; }
    std::wstring name(256, L'\0');
    for (DWORD index = 0;; ++index) {
        DWORD length = static_cast<DWORD>(name.size());
        const auto status = RegEnumKeyExW(root.handle, index, name.data(), &length, nullptr, nullptr, nullptr, nullptr);
        if (status == ERROR_NO_MORE_ITEMS) break;
        if (status != ERROR_SUCCESS) { ++result.errors; break; }
        const std::wstring_view product(name.data(), length);
        if (client == L"--os" && product != L"Genshin Impact Beta" && product != L"Genshin Impact") continue;
        if (client == L"--cn" && product != L"原神 Beta" && product != L"原神") continue;
        RegistryKey game;
        const auto access = KEY_QUERY_VALUE | (apply ? KEY_SET_VALUE : 0);
        if (RegOpenKeyExW(root.handle, name.c_str(), 0, access, &game.handle) == ERROR_SUCCESS) {
            clear_key(game.handle, players, apply, result);
        } else {
            ++result.errors;
        }
    }
    return result;
}
}

int wmain(int argc, wchar_t** argv) {
    if (argc < 3) return 2;
    const std::wstring_view mode = argv[1];
    if (mode != L"--apply" && mode != L"--check") return 2;
    std::vector<std::wstring> players;
    const std::wstring_view arg = argv[2];
    const bool scoped = arg == L"--os" || arg == L"--cn";
    if (scoped && argc < 4) return 2;
    for (int i = scoped ? 3 : 2; i < argc; ++i) {
        std::wstring id = argv[i];
        if (id.empty() || id.find_first_not_of(L"0123456789") != id.npos) return 2;
        players.push_back(std::move(id));
    }
    const auto result = clear_bag(L"Software\\miHoYo", players, mode == L"--apply", arg);
    return result.errors == 0 ? 0 : 1;
}

#endif
