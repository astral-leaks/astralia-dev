#ifndef UNICODE
#define UNICODE
#endif
#ifndef _UNICODE
#define _UNICODE
#endif
#define WIN32_LEAN_AND_MEAN
#include <winsock2.h>
#include "release.hpp"
#include <wincrypt.h>
namespace distribution {
using namespace release_crypto;
inline Bytes profile_blob(const Bytes &input, bool protect, const wchar_t *purpose) {
    require(!input.empty() && input.size() <= 2 * 1024 * 1024);
    DATA_BLOB data{static_cast<DWORD>(input.size()), const_cast<BYTE *>(input.data())}, output{};
    BOOL ok =
        protect
            ? CryptProtectData(&data, purpose, nullptr, nullptr, nullptr, CRYPTPROTECT_UI_FORBIDDEN, &output)
            : CryptUnprotectData(&data, nullptr, nullptr, nullptr, nullptr, CRYPTPROTECT_UI_FORBIDDEN, &output);
    auto erase = [size = output.cbData](BYTE *bytes) {
        SecureZeroMemory(bytes, size);
        LocalFree(bytes);
    };
    std::unique_ptr<BYTE, decltype(erase)> cleanup(output.pbData, erase);
    require(ok && output.pbData);
    return {output.pbData, output.pbData + output.cbData};
}
}

namespace distribution {
inline Bytes profile_protect(const Bytes &input, bool protect) {
    return profile_blob(input, protect, L"Diagnostics");
}
inline std::string read_local_report(const fs::path &path) {
    require(fs::file_size(path) <= 2 * config_limit);
    return unpad_record(path.filename().string(), profile_protect(read_bytes(path), false));
}
inline bool save_local_report(const fs::path &path, const std::string &text) {
    try {
        const auto name = path.filename().string();
        const auto bytes = profile_protect(padded_record(name, text), true);
        auto check = unpad_record(name, profile_protect(bytes, false));
        Wipe clear(check);
        require(check == text);
        replace_bytes(path, bytes);
        return true;
    } catch (const std::exception &) {

        return false;
    }
}
}

#include <windows.h>
#include <commdlg.h>
#include <shellapi.h>
#include <winhttp.h>
#include <tlhelp32.h>
#include <iphlpapi.h>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <thread>
#include <chrono>
#include <vector>
#include <ctime>
#include <nlohmann/json.hpp>
inline std::string networkSummary(DWORD pid) {
    if (!pid)
        return "game_network=not_running";
    unsigned local = 0, external = 0;
    DWORD size = 0;
    for (auto family : {AF_INET, AF_INET6}) {
        GetExtendedTcpTable(nullptr, &size, FALSE, family, TCP_TABLE_OWNER_PID_ALL, 0);
        std::vector<unsigned char> data(size);
        if (GetExtendedTcpTable(data.data(), &size, FALSE, family, TCP_TABLE_OWNER_PID_ALL, 0) != NO_ERROR)
            continue;
        if (family == AF_INET) {
            auto t = (MIB_TCPTABLE_OWNER_PID *)data.data();
            for (DWORD i = 0; i < t->dwNumEntries; i++) {
                auto &r = t->table[i];
                if (r.dwOwningPid != pid || !r.dwRemoteAddr || !r.dwRemotePort)
                    continue;
                if ((ntohl(r.dwRemoteAddr) >> 24) == 127)
                    ++local;
                else
                    ++external;
            }
        } else {
            auto t = (MIB_TCP6TABLE_OWNER_PID *)data.data();
            for (DWORD i = 0; i < t->dwNumEntries; i++) {
                auto &r = t->table[i];
                if (r.dwOwningPid != pid || !r.dwRemotePort)
                    continue;
                bool zero = true;
                for (int n = 0; n < 15; ++n)
                    zero &= r.ucRemoteAddr[n] == 0;
                bool loop = zero && r.ucRemoteAddr[15] == 1;
                bool mapped = true;
                for (int n = 0; n < 10; ++n)
                    mapped &= r.ucRemoteAddr[n] == 0;
                mapped &= r.ucRemoteAddr[10] == 255 && r.ucRemoteAddr[11] == 255 && r.ucRemoteAddr[12] == 127;
                if (loop || mapped)
                    ++local;
                else
                    ++external;
            }
        }
    }
    return "game_loopback_tcp_connections=" + std::to_string(local) +
           "\ngame_external_tcp_connections=" + std::to_string(external);
}

#include <string>
namespace package_status {
enum class InstallAction { Reject, Keep, Replace, SaveOriginal, RepairBackup };

inline InstallAction install_action(const std::string &current, const std::string &source,
                                    const std::string &backup, const std::string &original,
                                    bool known_previous) {
    (void)original;
    (void)known_previous;
    if (current == source)
        return InstallAction::Keep;
    if (backup.empty())
        return InstallAction::SaveOriginal;
    return InstallAction::Replace;
}
}

#include <sqlite3.h>
#ifdef _WIN32
#include <bcrypt.h>
#else
#include <CommonCrypto/CommonDigest.h>
#include <cstdlib>
#endif
#include <cstdint>
#include <array>
#include <stdexcept>
namespace package_status {
#ifdef PROTECTED_DISTRIBUTION
inline void open_distribution_db(sqlite3 *db, const std::filesystem::path &path) {
    int enabled = 0;
    auto check = [](void *flag, int count, char **values, char **) {
        if (count == 1 && values[0] && std::string_view(values[0]) == "1")
            *static_cast<int *>(flag) = 1;
        return 0;
    };
    if (sqlite3_exec(db,
                     "PRAGMA cipher_memory_security=ON; PRAGMA temp_store=MEMORY;"
                     "PRAGMA cipher_memory_security;",
                     check, &enabled, nullptr) != SQLITE_OK ||
        !enabled)
        throw std::runtime_error("");
    std::ifstream input(path, std::ios::binary);
    std::array<char, 16> header{};
    if (!input.read(header.data(), header.size()))
        throw std::runtime_error("");
    if (std::string_view(header.data(), header.size()) == std::string_view("SQLite format 3\0", 16))
        return;
    auto key = distribution::db_key({reinterpret_cast<const unsigned char *>(header.data()), header.size()});
    const int rc = sqlite3_key(db, key.data(), static_cast<int>(key.size()));
    OPENSSL_cleanse(key.data(), key.size());
    if (rc != SQLITE_OK)
        throw std::runtime_error("");
}
#endif
inline constexpr std::time_t local_sdk_lifetime = 30 * 24 * 60 * 60;
inline constexpr std::time_t local_game_lifetime = 60 * 60;
#ifdef _WIN32
inline std::string digest(const std::string &s) {
    BCRYPT_ALG_HANDLE alg = nullptr;
    BCRYPT_HASH_HANDLE h = nullptr;
    std::array<unsigned char, 32> d{};
    if (BCryptOpenAlgorithmProvider(&alg, BCRYPT_SHA256_ALGORITHM, nullptr, 0) < 0)
        throw std::runtime_error("");
    auto status = BCryptCreateHash(alg, &h, nullptr, 0, nullptr, 0, 0);
    if (status >= 0)
        status = BCryptHashData(h, (PUCHAR)s.data(), (ULONG)s.size(), 0);
    if (status >= 0)
        status = BCryptFinishHash(h, d.data(), d.size(), 0);
    if (h)
        BCryptDestroyHash(h);
    BCryptCloseAlgorithmProvider(alg, 0);
    if (status < 0)
        throw std::runtime_error("");
    return {(char *)d.data(), d.size()};
}
#else
inline std::string digest(const std::string &input) {
    std::array<unsigned char, CC_SHA256_DIGEST_LENGTH> hash{};
    if (!CC_SHA256(input.data(), static_cast<CC_LONG>(input.size()), hash.data()))
        throw std::runtime_error("");
    return {reinterpret_cast<const char *>(hash.data()), hash.size()};
}
#endif
inline std::string local_session(const std::filesystem::path &dbpath, uint32_t selected) {
    std::array<unsigned char, 32> random{};
#ifdef _WIN32
    if (BCryptGenRandom(nullptr, random.data(), random.size(), BCRYPT_USE_SYSTEM_PREFERRED_RNG) < 0)
        throw std::runtime_error("");
#else
    arc4random_buf(random.data(), random.size());
#endif
    std::string token;
    for (auto b : random) {
        token += "0123456789abcdef"[b >> 4];
        token += "0123456789abcdef"[b & 15];
    }
    sqlite3 *db = nullptr;
    auto p = dbpath.u8string();
    if (sqlite3_open_v2((const char *)p.c_str(), &db, SQLITE_OPEN_READWRITE, nullptr) != SQLITE_OK) {
        if (db)
            sqlite3_close(db);
        throw std::runtime_error("");
    }
    struct Close {
        sqlite3 *d;
        ~Close() { sqlite3_close(d); }
    } close{db};
    sqlite3_busy_timeout(db, 5000);
#ifdef PROTECTED_DISTRIBUTION
    open_distribution_db(db, dbpath);
#endif
    if (sqlite3_exec(db, "BEGIN IMMEDIATE", nullptr, nullptr, nullptr) != SQLITE_OK)
        throw std::runtime_error("");
    struct Rollback {
        sqlite3 *d;
        ~Rollback() { sqlite3_exec(d, "ROLLBACK", nullptr, nullptr, nullptr); }
    } rollback{db};
    sqlite3_stmt *s = nullptr;
    auto sql = selected ? "SELECT player,combo_id FROM credentials WHERE player=?1"
                        : "SELECT player,combo_id FROM credentials LIMIT 2";
    if (sqlite3_prepare_v2(db, sql, -1, &s, nullptr) != SQLITE_OK)
        throw std::runtime_error("");
    if (selected)
        sqlite3_bind_int64(s, 1, selected);
    uint32_t player = 0, combo_id = 0;
    if (sqlite3_step(s) == SQLITE_ROW) {
        auto v = sqlite3_column_int64(s, 0);
        if (v > 0 && v <= UINT32_MAX)
            player = (uint32_t)v;
        auto id = sqlite3_column_int64(s, 1);
        if (id > 0 && id <= UINT32_MAX)
            combo_id = static_cast<uint32_t>(id);
    }
    bool complete = player && combo_id && sqlite3_step(s) == SQLITE_DONE;
    sqlite3_finalize(s);
    if (!complete)
        throw std::runtime_error("");
    const auto now = std::time(nullptr);
    if (now < 0)
        throw std::runtime_error("");
    auto sha = digest(token);
    if (sqlite3_prepare_v2(db, "UPDATE accounts SET token_digest=?1,expires=?2 WHERE player=?3", -1, &s,
                           nullptr) != SQLITE_OK)
        throw std::runtime_error("");
    sqlite3_bind_blob(s, 1, sha.data(), sha.size(), SQLITE_TRANSIENT);
    sqlite3_bind_int64(s, 2, now + local_game_lifetime);
    sqlite3_bind_int64(s, 3, player);
    auto rc = sqlite3_step(s);
    sqlite3_finalize(s);
    if (rc != SQLITE_DONE || sqlite3_changes(db) != 1)
        throw std::runtime_error("");

    if (sqlite3_prepare_v2(db, "UPDATE credentials SET sdk_digest=?1,sdk_expires=?2 WHERE player=?3", -1, &s,
                           nullptr) != SQLITE_OK)
        throw std::runtime_error("");
    sqlite3_bind_blob(s, 1, sha.data(), sha.size(), SQLITE_TRANSIENT);
    sqlite3_bind_int64(s, 2, now + local_sdk_lifetime);
    sqlite3_bind_int64(s, 3, player);
    rc = sqlite3_step(s);
    sqlite3_finalize(s);
    if (rc != SQLITE_DONE || sqlite3_changes(db) != 1)
        throw std::runtime_error("");
    if (sqlite3_exec(db, "COMMIT", nullptr, nullptr, nullptr) != SQLITE_OK)
        throw std::runtime_error("");
    return nlohmann::json({{"retcode", 0},
                           {"message", "OK"},
                           {"data",
                            {{"account_type", 1},
                             {"heartbeat", false},
                             {"combo_id", std::to_string(combo_id)},
                             {"combo_token", token},
                             {"open_id", std::to_string(player)},
                             {"data", "{\"guest\":false}"},
                             {"fatigue_remind", nullptr}}}})
        .dump();
}
}

inline constexpr GUID filterLayer4{
    0xc38d57d1, 0x05a7, 0x4c33, {0x90, 0x4f, 0x7f, 0xbc, 0xee, 0xe6, 0x0e, 0x82}};
inline constexpr GUID filterLayer6{
    0x4a72393b, 0x319f, 0x44bc, {0x84, 0xc3, 0xba, 0x54, 0xdc, 0xb3, 0xb6, 0xb4}};
inline constexpr GUID filterApp{0xd78e1e87, 0x8644, 0x4ea5, {0x94, 0x37, 0xd8, 0x09, 0xec, 0xef, 0xc9, 0x71}};
inline constexpr GUID filterFlags{0x632ce23b, 0x5167, 0x435c, {0x86, 0xd7, 0xe9, 0x03, 0x68, 0x4a, 0xa8, 0x0c}};
inline constexpr GUID filterUniversal{
    0xeebecc03, 0xced4, 0x4380, {0x81, 0x9a, 0x27, 0x34, 0x39, 0x7b, 0x2b, 0x74}};

#include <fwpmu.h>
#include <fwpmtypes.h>
#include <fwptypes.h>

struct LocalGuard {
    HANDLE engine = nullptr;
    LocalGuard() {
        FWPM_SESSION0 session{};
        session.flags = 0x00000001;
        if (FwpmEngineOpen0(nullptr, RPC_C_AUTHN_WINNT, nullptr, &session, &engine) != ERROR_SUCCESS)
            throw std::runtime_error("");
    }
    void protect(const std::filesystem::path &exe) {
        FWP_BYTE_BLOB *app = nullptr;
        if (FwpmGetAppIdFromFileName0(exe.c_str(), &app) != ERROR_SUCCESS)
            throw std::runtime_error("");
        for (auto layer : {filterLayer4, filterLayer6}) {
            FWPM_FILTER_CONDITION0 c[2]{};
            c[0].fieldKey = filterApp;
            c[0].matchType = FWP_MATCH_EQUAL;
            c[0].conditionValue.type = FWP_BYTE_BLOB_TYPE;
            c[0].conditionValue.byteBlob = app;
            c[1].fieldKey = filterFlags;
            c[1].matchType = FWP_MATCH_FLAGS_NONE_SET;
            c[1].conditionValue.type = FWP_UINT32;
            c[1].conditionValue.uint32 = FWP_CONDITION_FLAG_IS_LOOPBACK;
            FWPM_FILTER0 f{};
            f.displayData.name = (wchar_t *)L"Local only";
            f.layerKey = layer;
            f.subLayerKey = filterUniversal;
            f.action.type = FWP_ACTION_BLOCK;
            f.weight.type = FWP_EMPTY;
            f.numFilterConditions = 2;
            f.filterCondition = c;
            auto status = FwpmFilterAdd0(engine, &f, nullptr, nullptr);
            if (status != ERROR_SUCCESS) {
                FwpmFreeMemory0((void **)&app);
                throw std::runtime_error("");
            }
        }
        FwpmFreeMemory0((void **)&app);
    }
    ~LocalGuard() {
        if (engine)
            FwpmEngineClose0(engine);
    }
};

namespace fs = std::filesystem;
using J = nlohmann::json;
fs::path root;
std::string utf8(fs::path p) {
    auto u = p.u8string();
    return {u.begin(), u.end()};
}
std::wstring wide(std::string s) {
    int n = MultiByteToWideChar(CP_UTF8, 0, s.data(), s.size(), 0, 0);
    std::wstring w(n, 0);
    MultiByteToWideChar(CP_UTF8, 0, s.data(), s.size(), w.data(), n);
    return w;
}
bool protected_config(const fs::path &path) {
    return path == root / "session-start.json" || path == root / "game-path.json" ||
           path == root / "config/game.json" || path == root / "config/auto-login.json";
}
std::string read(fs::path p) {
    if (protected_config(p))
        return distribution::read_config(p);
    std::ifstream f(p, std::ios::binary);
    if (!f)
        throw std::runtime_error("");
    return {std::istreambuf_iterator<char>(f), {}};
}
void write(fs::path p, std::string s) {
    if (protected_config(p))
        return distribution::write_config(p, s);
    std::ofstream f(p, std::ios::binary);
    f << s;
    if (!f)
        throw std::runtime_error("");
}
std::string hash(fs::path p) {
    std::ifstream f(p, std::ios::binary);
    if (!f)
        throw std::runtime_error("");
    BCRYPT_ALG_HANDLE alg = nullptr;
    BCRYPT_HASH_HANDLE h = nullptr;
    if (BCryptOpenAlgorithmProvider(&alg, BCRYPT_SHA256_ALGORITHM, nullptr, 0) < 0 ||
        BCryptCreateHash(alg, &h, nullptr, 0, nullptr, 0, 0) < 0)
        throw std::runtime_error("");
    char b[65536];
    while (f) {
        f.read(b, sizeof(b));
        if (BCryptHashData(h, (PUCHAR)b, (ULONG)f.gcount(), 0) < 0)
            throw std::runtime_error("");
    }
    unsigned char d[32];
    if (BCryptFinishHash(h, d, 32, 0) < 0)
        throw std::runtime_error("");
    BCryptDestroyHash(h);
    BCryptCloseAlgorithmProvider(alg, 0);
    std::string s;
    for (auto c : d) {
        s += "0123456789abcdef"[c >> 4];
        s += "0123456789abcdef"[c & 15];
    }
    return s;
}
fs::path configPath(std::string s) {
    fs::path p = wide(s);
    return p.is_absolute() ? p : (root / "config" / p).lexically_normal();
}
fs::path gameExe() {
    auto j = J::parse(read(root / "game-path.json"));
    fs::path p = wide(j.at("exe"));
    if (p.filename() != L"YuanShen.exe" && p.filename() != L"GenshinImpact.exe")
        throw std::runtime_error("");
    return p;
}
fs::path image(DWORD pid) {
    auto h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
    wchar_t p[32768]{};
    DWORD n = 32768;
    bool ok = h && QueryFullProcessImageNameW(h, 0, p, &n);
    if (h)
        CloseHandle(h);
    return ok ? fs::path(p) : fs::path{};
}
bool same(fs::path a, fs::path b) {
    std::error_code ec;
    bool eq = fs::equivalent(a, b, ec);
    return !ec && eq;
}
DWORD gamePid(fs::path exe) {
    DWORD pid = 0;
    auto s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
    PROCESSENTRY32W e{};
    e.dwSize = sizeof(e);
    if (Process32FirstW(s, &e))
        do {
            if (!_wcsicmp(e.szExeFile, exe.filename().c_str()) && same(image(e.th32ProcessID), exe))
                pid = e.th32ProcessID;
        } while (Process32NextW(s, &e));
    CloseHandle(s);
    return pid;
}
DWORD listener() {
    DWORD n = 0;
    GetExtendedTcpTable(nullptr, &n, FALSE, AF_INET, TCP_TABLE_OWNER_PID_LISTENER, 0);
    std::vector<unsigned char> b(n);
    if (GetExtendedTcpTable(b.data(), &n, FALSE, AF_INET, TCP_TABLE_OWNER_PID_LISTENER, 0) != NO_ERROR)
        return 0;
    auto t = (MIB_TCPTABLE_OWNER_PID *)b.data();
    for (DWORD i = 0; i < t->dwNumEntries; i++)
        if (ntohs((u_short)t->table[i].dwLocalPort) == 32113)
            return t->table[i].dwOwningPid;
    return 0;
}
DWORD httpStatus() {
    auto s = WinHttpOpen(L"diagnostic/2", WINHTTP_ACCESS_TYPE_NO_PROXY, 0, 0, 0);
    if (!s)
        return 0;
    auto c = WinHttpConnect(s, L"127.0.0.1", 32113, 0);
    auto r = c ? WinHttpOpenRequest(c, L"GET", L"/query_region_list", 0, 0, 0, 0) : nullptr;
    DWORD status = 0, n = sizeof(status);
    if (r) {
        WinHttpSetTimeouts(r, 2000, 2000, 2000, 2000);
        if (WinHttpSendRequest(r, 0, 0, 0, 0, 0, 0) && WinHttpReceiveResponse(r, 0))
            WinHttpQueryHeaders(r, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, 0, &status, &n, 0);
        WinHttpCloseHandle(r);
    }
    if (c)
        WinHttpCloseHandle(c);
    WinHttpCloseHandle(s);
    return status;
}
std::string tail(fs::path p, size_t limit = 1024 * 1024) {
    std::ifstream f(p, std::ios::binary | std::ios::ate);
    if (!f)
        return {};
    auto n = f.tellg();
    if (n < 0)
        return {};
    auto size = (size_t)n;
    f.seekg(size > limit ? size - limit : 0);
    return {std::istreambuf_iterator<char>(f), {}};
}
std::vector<fs::path> adapters(fs::path exe) {
    std::vector<fs::path> paths;
    auto plugins = exe.parent_path() / (exe.stem().wstring() + L"_Data") / "Plugins";
    if (fs::is_directory(plugins))
        for (auto e : fs::recursive_directory_iterator(plugins))
            if (e.is_regular_file() && !_wcsicmp(e.path().filename().c_str(), L"Astrolabe.dll"))
                paths.push_back(e.path());
    return paths;
}
void supported(fs::path exe) {
    if (!fs::is_regular_file(exe))
        throw std::runtime_error("");
    auto plugins = exe.parent_path() / (exe.stem().wstring() + L"_Data") / "Plugins";
    if (!fs::is_directory(plugins))
        throw std::runtime_error("");
}

void protectExistingSettings() {
    for (const auto &name : {"config/game.json", "config/auto-login.json", "game-path.json"}) {
        auto file = root / name;
        if (!fs::is_regular_file(file) || fs::is_symlink(file))
            continue;
        if (fs::file_size(file) > distribution::config_limit)
            continue;
        auto data = release_crypto::read_bytes(file);
        release_crypto::Wipe clearInput(data);
        if (release_crypto::protected_data(data) || distribution::starts(data, distribution::record_magic) ||
            distribution::starts(data, distribution::config_magic))
            continue;
        std::string text(data.begin(), data.end());
        release_crypto::Wipe clearText(text);
        auto json = J::parse(text, nullptr, false);
        if (!json.is_object())
            continue;
        auto current = release_crypto::read_bytes(file);
        release_crypto::Wipe clearCheck(current);
        if (current != data)
            throw std::runtime_error("");
        distribution::write_config(file, text);
    }
}
static std::string databaseEngineVersion() {
    sqlite3 *db = nullptr;
    int rc = sqlite3_open(":memory:", &db);
    std::unique_ptr<sqlite3, decltype(&sqlite3_close)> close(db, sqlite3_close);
    if (rc != SQLITE_OK)
        throw std::runtime_error("");
    auto readVersion = [](void *dest, int count, char **columns, char **) {
        if (count == 1 && columns[0])
            *static_cast<std::string *>(dest) = columns[0];
        return 0;
    };
    std::string version;
    if (sqlite3_exec(db, "PRAGMA cipher_version;", readVersion, &version, nullptr) != SQLITE_OK ||
        version.empty())
        throw std::runtime_error("");
    return version;
}
struct UpdateOnly {};
static void requireInstallation() {
    const auto config = root / "config/game.json";
    if (!fs::is_regular_file(config) || !fs::is_regular_file(root / "config/auto-login.json")) {
        auto meta = distribution::read_metadata(root);
        release_crypto::Wipe env(meta.environment), build(meta.build);
        if (!J::parse(meta.build).value("database_included", true))
            throw UpdateOnly{};
        throw std::runtime_error("");
    }
    auto text = read(config);
    release_crypto::Wipe clear(text);
    auto db = configPath(J::parse(text).at("database"));
    if (!fs::is_regular_file(db) || !fs::file_size(db))
        throw std::runtime_error("");
}
static void recordGameState(J &session, const char *state, HANDLE process) {
    try {
        session["game_state"] = state;
        DWORD exitCode = 0;
        if (process && GetExitCodeProcess(process, &exitCode))
            session["game_exit_code"] = exitCode;
        write(root / "session-start.json", session.dump());
    } catch (const std::exception &) {
    }
}
void diagnostic(bool exportText = false) {
    using namespace package_status;
    Evidence e;
    std::string report = "time_epoch=" + std::to_string(std::time(nullptr)) + "\n";
    auto note = [&](std::string s) { report += s + "\n"; };
    auto pid = listener();
    e.http = httpStatus() == 200;
    e.owner = pid && same(image(pid), root / "bin/server.exe");
    note("region_http=" + std::to_string(e.http ? 200 : 0));
    note("server_pid=" + std::to_string(pid));
    note("server_owner_matches_package=" + std::to_string(e.owner));
    try {
        auto cfg = J::parse(read(root / "config/game.json"));
        note("database_exists=" + std::to_string(fs::is_regular_file(configPath(cfg.at("database")))));
        try {
            distribution::verify_release(root);
            note("signed_server_resources=verified");
        } catch (...) {
            note("signed_server_resources=invalid");
        }
        note("sdk_bind=" + cfg.at("sdk_bind").get<std::string>());
        note("game_bind=" + cfg.at("game_bind").get<std::string>());
    } catch (std::exception &x) {
        note("config=0");
    }
    try {
        auto exe = gameExe();
        note("game=" + utf8(exe));
        try {
            supported(exe);
            note("supported_layout=yes");
            note("exe_sha256=" + hash(exe));
            auto sdk =
                exe.parent_path() / (exe.stem().wstring() + L"_Data") / "Plugins" / "AccountPlatNative.dll";
            if (fs::is_regular_file(sdk))
                note("sdk_sha256=" + hash(sdk));
        } catch (std::exception &x) {
            note("supported_layout=0");
        }
        auto paths = adapters(exe);
        note("installed_adapter_candidates=" + std::to_string(paths.size()));
        for (auto p : paths) {
            note("adapter_path=" + utf8(p));
            note("adapter_sha256=" + hash(p));
            e.installed |= hash(p) == hash(root / "client/Astrolabe.dll");
            note("original_backup_exists=" +
                 std::to_string(fs::exists(p.parent_path() / "Astrolabe_orig.dll")));
            if (fs::exists(p.parent_path() / "Astrolabe_orig.dll"))
                note("original_backup_sha256=" + hash(p.parent_path() / "Astrolabe_orig.dll"));
        }
        auto gpid = gamePid(exe);
        e.process = gpid != 0;
        note("game_pid=" + std::to_string(gpid));
        note(networkSummary(gpid));
        if (gpid) {
            auto snap = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, gpid);
            MODULEENTRY32W m{};
            m.dwSize = sizeof(m);
            if (snap == INVALID_HANDLE_VALUE)
                note("module_inspection_error=" + std::to_string(GetLastError()));
            else {
                if (Module32FirstW(snap, &m)) {
                    e.module_checked = true;
                    do {
                        if (!_wcsicmp(m.szModule, L"Astrolabe.dll")) {
                            note("loaded_adapter=" + utf8(m.szExePath));
                            e.module = true;
                        }
                    } while (Module32NextW(snap, &m));
                } else
                    note("module_enumeration_error=" + std::to_string(GetLastError()));
                CloseHandle(snap);
            }
        }
    } catch (std::exception &x) {
        note("game_setup=0");
    }
    auto log = root / "client-patch-runtime.log", session = root / "session-start.json";
    std::time_t launchEpoch = 0;
    try {

        if (fs::exists(session))
            launchEpoch = J::parse(read(session)).value("epoch", std::time_t{});
        if (launchEpoch && fs::is_regular_file(log) && fs::file_size(log)) {
            const auto written = std::chrono::file_clock::to_sys(fs::last_write_time(log));
            e.fresh = written + std::chrono::seconds(2) >= std::chrono::system_clock::from_time_t(launchEpoch);
        }
    } catch (...) {
    }
    if (e.fresh)
        e.log = tail(log);
    note(safe_markers(e.log));
    for (auto code : classify(e))
        note("status=" + std::to_string(code));
    try {
        note("server_stack_reserve_bytes=" +
             std::to_string(server_image::read_reserve(root / "bin/server.exe")));
    } catch (const std::exception &) {
        note("server_stack_reserve_bytes=unavailable");
    }
    try {
        note("launcher_sqlcipher_version=" + databaseEngineVersion());
    } catch (const std::exception &) {
        note("launcher_sqlcipher_version=unavailable");
    }

    std::string server;
    release_crypto::Wipe clearLog(server);
    try {
        uint64_t start = 0;
        if (fs::exists(session)) {
            const auto info = J::parse(read(session));
            start = info.value("encrypted_log_offset", uint64_t(0));
            note("last_launch_epoch=" + std::to_string(info.value("epoch", uint64_t(0))));
            const auto state = info.value("game_state", std::string{});
            for (auto known : {"starting", "launched", "exited", "supervisor_stopped", "wait_failed"})
                if (state == known)
                    note("last_game_event=" + state);
            if (info.contains("game_exit_code"))
                note("game_exit_code=" + std::to_string(info.at("game_exit_code").get<DWORD>()));
        }
        if (fs::exists(root / distribution::log_name)) {
            server = distribution::log_tail(root, start, distribution::profile_protect);
            note("server_log_scope=" +
                 std::string(fs::exists(session) ? "since_game_launch" : "server_history"));
        } else
            note("server_log_scope=unavailable");
    } catch (...) {
        note("log_authenticated=0");
    }
    note(std::string("memory_lock_quota_warning=") +
         (server.find("LastError=1453") != std::string::npos ? "observed" : "unobserved"));
    note("game_token_exchange=" + package_status::exchange_state(server));
    note("last_login_stage=" + package_status::login_stage(server));
    for (auto m :
         {"sdk_login_request_completed", "sdk_login_http_error", "sdk_auth_password_accepted",
          "sdk_auth_password_refused", "sdk_auth_token_accepted", "sdk_auth_token_refused",
          "sdk_auth_combo_accepted", "sdk_auth_combo_refused", "sdk_auth_refused", "sdk_auth_unavailable",
          "game transport connected", "game_session_busy", "game_admission_unavailable",
          "game_admission_refused", "game_token_queued", "game_login_accepted"})
        note(std::string("server_marker:") + m + "=" +
             (server.find(m) != std::string::npos ? "yes" : "unobserved"));
    if (!distribution::save_local_report(root / "login-diagnostic.aslog", report) && exportText)
        throw std::runtime_error("");
    if (exportText)
        write(root / "login-diagnostic.txt", report);
}
void install(fs::path source, fs::path target, fs::path backup, const std::string &previous = "",
             const std::string &original = "", bool knownPrevious = false) {
    if (!fs::is_regular_file(target))
        throw std::runtime_error("");
    auto current = hash(target), saved = fs::exists(backup) ? hash(backup) : std::string{};
    auto action = package_status::install_action(current, hash(source), saved, original,
                                                 knownPrevious || (!previous.empty() && current == previous));
    using A = package_status::InstallAction;
    if (action == A::Reject)
        throw std::runtime_error("");
    if (action == A::Keep)
        return;
    if (action == A::RepairBackup) {
        auto archive = backup;
        archive += L".preserved-" + wide(saved);
        if (!fs::exists(archive))
            fs::copy_file(backup, archive);
        else if (hash(archive) != saved)
            throw std::runtime_error("");
        fs::copy_file(target, backup, fs::copy_options::overwrite_existing);
    }
    if (action == A::SaveOriginal)
        fs::copy_file(target, backup);
    fs::copy_file(source, target, fs::copy_options::overwrite_existing);
}
void configure_game(const fs::path &exe) {
    if (gamePid(exe))
        throw std::runtime_error("");
    supported(exe);
    auto paths = adapters(exe);
    if (paths.size() != 1)
        throw std::runtime_error("");
    auto cfg = J::parse(read(root / "config/game.json"));
    cfg["client_resource_root"] = utf8(exe.parent_path() / (exe.stem().wstring() + L"_Data"));
    const auto &target = paths.front();
    install(root / "client/Astrolabe.dll", target, target.parent_path() / "Astrolabe_orig.dll");
    write(root / "config/game.json", cfg.dump(2));
    write(root / "game-path.json", J({{"exe", utf8(exe)}}).dump(2));
}
void setup() {
    wchar_t filename[32768]{};
    OPENFILENAMEW o{};
    o.lStructSize = sizeof(o);
    o.lpstrFile = filename;
    o.nMaxFile = 32768;
    o.lpstrFilter = L"*.exe\0YuanShen.exe;GenshinImpact.exe\0\0";
    o.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
    if (!GetOpenFileNameW(&o))
        return;
    configure_game(filename);
}
BOOL WINAPI serverControl(DWORD type) { return type == CTRL_C_EVENT || type == CTRL_BREAK_EVENT; }
void server() {
    {
        auto text = read(root / "config/game.json");
        release_crypto::Wipe clear(text);
        auto cfg = J::parse(text);
        if (cfg.at("sdk_bind").get<std::string>() != "127.0.0.1:32113" ||
            cfg.at("game_bind").get<std::string>() != "127.0.0.1:32112")
            throw std::runtime_error("");
        if (listener())
            throw std::runtime_error("");
        auto metadata = distribution::read_metadata(root);
        release_crypto::Wipe environment(metadata.environment), build(metadata.build);
        auto env = J::parse(metadata.environment);
        for (auto [k, v] : env.items()) {
            if (!distribution::server_variable(k))
                throw std::runtime_error("");
            if (!SetEnvironmentVariableW(wide(k).c_str(), wide(v.get<std::string>()).c_str()))
                throw std::runtime_error("");
        }
    }
    std::unique_ptr<distribution::RuntimeLog> log;
    try {
        log = std::make_unique<distribution::RuntimeLog>(root, distribution::profile_protect);
        log->append("\nepoch=" + std::to_string(std::time(nullptr)) + "\n");
    } catch (const std::exception &) {
        log.reset();
    }
    SECURITY_ATTRIBUTES sa{sizeof(sa), nullptr, TRUE};
    HANDLE r = nullptr, w = nullptr;
    if (!CreatePipe(&r, &w, &sa, 0))
        throw std::runtime_error("");
    SetHandleInformation(r, HANDLE_FLAG_INHERIT, 0);
    STARTUPINFOW si{};
    si.cb = sizeof(si);
    si.dwFlags = STARTF_USESTDHANDLES;
    si.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
    si.hStdOutput = si.hStdError = w;
    PROCESS_INFORMATION pi{};
    auto exe = root / "bin/server.exe";
    std::wstring cmd = L"\"" + exe.wstring() + L"\" --config config/game.json";
    if (!CreateProcessW(exe.c_str(), cmd.data(), 0, 0, TRUE, 0, 0, root.c_str(), &si, &pi)) {
        CloseHandle(r);
        CloseHandle(w);
        throw std::runtime_error("");
    }
    CloseHandle(w);
    CloseHandle(pi.hThread);
    SetConsoleCtrlHandler(serverControl, TRUE);
    std::array<char, 16384> buffer{};
    release_crypto::Wipe clear(buffer);
    DWORD n;
    while (ReadFile(r, buffer.data(), buffer.size(), &n, nullptr) && n) {
        if (log) {
            try {
                log->append({buffer.data(), n});
            } catch (const std::exception &) {
                log.reset();
            }
        }
        SecureZeroMemory(buffer.data(), n);
    }
    CloseHandle(r);
    WaitForSingleObject(pi.hProcess, INFINITE);
    DWORD code = 1;
    GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hProcess);
    if (code == 0xc00000fdUL)
        throw std::runtime_error("");
    if (code)
        throw std::runtime_error("");
}
void ensureServer() {
    auto owned = [](DWORD pid) { return same(image(pid), root / "bin/server.exe"); };
    auto healthy = [] { return httpStatus() == 200; };
    if (server_readiness::ready(false, listener, owned, healthy, [] {
            Sleep(500);
            return true;
        }))
        return;
    STARTUPINFOW si{};
    si.cb = sizeof(si);
    PROCESS_INFORMATION pi{};
    auto exe = root / "bin/launcher.exe";
    std::wstring cmd = L"\"" + exe.wstring() + L"\" server";
    if (!CreateProcessW(exe.c_str(), cmd.data(), 0, 0, FALSE, CREATE_NEW_CONSOLE, 0, root.c_str(), &si, &pi))
        throw std::runtime_error("");
    CloseHandle(pi.hThread);
    try {
        server_readiness::ready(true, listener, owned, healthy,
                                [&] { return WaitForSingleObject(pi.hProcess, 500) == WAIT_TIMEOUT; });
    } catch (...) {
        CloseHandle(pi.hProcess);
        throw;
    }
    CloseHandle(pi.hProcess);
}
void game() {
    auto exe = gameExe();
    if (gamePid(exe))
        throw std::runtime_error("");
    if (fs::exists(root / "client-patch-runtime.log"))
        fs::copy_file(root / "client-patch-runtime.log", root / "client-patch-runtime.previous.log",
                      fs::copy_options::overwrite_existing);
    write(root / "client-patch-runtime.log", "");
    J session = {{"epoch", std::time(nullptr)},
                 {"game_state", "starting"},
                 {"encrypted_log_offset", fs::exists(root / distribution::log_name)
                                              ? fs::file_size(root / distribution::log_name)
                                              : 0}};
    write(root / "session-start.json", session.dump());
    supported(exe);
    auto paths = adapters(exe);
    if (paths.size() != 1 || hash(paths[0]) != hash(root / "client/Astrolabe.dll"))
        throw std::runtime_error("");
    LocalGuard guard;
    guard.protect(exe);
    auto plugins = exe.parent_path() / (exe.stem().wstring() + L"_Data") / "Plugins";
    for (auto e : fs::directory_iterator(plugins))
        if (e.is_regular_file() && e.path().extension() == L".exe")
            guard.protect(e.path());
    ensureServer();
    auto cfg = J::parse(read(root / "config/game.json"));
    auto autoCfg = J::parse(read(root / "config/auto-login.json"));
    std::string response;
    if (autoCfg.value("enabled", true))
        response = package_status::local_session(configPath(cfg.at("database")), autoCfg.value("player", 0u));
    SetEnvironmentVariableW(L"ASTRALIA_LOCAL_LOGIN_JSON", response.empty() ? nullptr : wide(response).c_str());
    SetEnvironmentVariableW(
        L"MIZUKI_ROOT",
        (fs::is_directory(root / L"mizuki") ? root / L"mizuki" : root / L"local" / L"mizuki").c_str());
    SetEnvironmentVariableW(L"MIZUKI_MODE", L"apply");
    SetEnvironmentVariableW(L"MIZUKI_DISPATCH_URL", L"http://127.0.0.1:32113");
    SetEnvironmentVariableW(L"MIZUKI_LOG", (root / L"client-patch-runtime.log").c_str());
    auto job = CreateJobObjectW(nullptr, nullptr);
    if (!job)
        throw std::runtime_error("");
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION limit{};
    limit.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    if (!SetInformationJobObject(job, JobObjectExtendedLimitInformation, &limit, sizeof(limit))) {
        CloseHandle(job);
        throw std::runtime_error("");
    }
    struct JobClose {
        HANDLE h;
        ~JobClose() { CloseHandle(h); }
    } jobClose{job};
    STARTUPINFOW si{};
    si.cb = sizeof(si);
    PROCESS_INFORMATION pi{};
    std::wstring cmd = L"\"" + exe.wstring() + L"\"";
    if (!CreateProcessW(exe.c_str(), cmd.data(), 0, 0, FALSE, CREATE_SUSPENDED, 0, exe.parent_path().c_str(),
                        &si, &pi))
        throw std::runtime_error("");
    SetEnvironmentVariableW(L"ASTRALIA_LOCAL_LOGIN_JSON", nullptr);
    SecureZeroMemory(response.data(), response.size());
    if (!AssignProcessToJobObject(job, pi.hProcess)) {
        TerminateProcess(pi.hProcess, 1);
        CloseHandle(pi.hProcess);
        CloseHandle(pi.hThread);
        throw std::runtime_error("");
    }
    ResumeThread(pi.hThread);
    CloseHandle(pi.hThread);
    recordGameState(session, "launched", nullptr);
    distribution::save_local_report(
        root / "launch-diagnostic.aslog",
        "local_only=1\nauto_login=" + std::to_string(autoCfg.value("enabled", true)) + "\n");
    unsigned ticks = 0;
    bool ready = false;
    DWORD wait;
    while ((wait = WaitForSingleObject(pi.hProcess, 1000)) == WAIT_TIMEOUT) {
        ++ticks;
        if (ticks % 5)
            continue;
        auto log = tail(root / "client-patch-runtime.log");
        bool failed = package_status::adapter_failed(log);
        ready = log.find("patch_hooks_initialized") != std::string::npos;
        if (failed || (!ready && ticks >= 120)) {
            TerminateJobObject(job, 1);
            recordGameState(session, "supervisor_stopped", nullptr);
            CloseHandle(pi.hProcess);
            diagnostic();
            throw std::runtime_error("");
        }
        if (ticks == 15 || ticks % 30 == 0)
            diagnostic();
    }
    if (wait == WAIT_OBJECT_0)
        recordGameState(session, "exited", pi.hProcess);
    else
        recordGameState(session, "wait_failed", nullptr);
    CloseHandle(pi.hProcess);
    diagnostic();
}
int wmain(int argc, wchar_t **argv) try {
    if (argc != 2)
        return 2;
    const std::wstring_view mode(argv[1]);
    if (mode == L"--help")
        return 0;
    wchar_t self[32768]{};
    const auto count = GetModuleFileNameW(nullptr, self, 32768);
    if (!count || count >= 32768)
        return 1;
    root = fs::path(self).parent_path().parent_path();
    fs::current_path(root);
    if (mode == L"diagnose" || mode == L"diagnose-cli") {
        diagnostic(mode == L"diagnose");
        return 0;
    }
    distribution::verify_release(root);
    requireInstallation();
    if (mode == L"self-test") {
        databaseEngineVersion();
        return 0;
    }
    if (mode == L"setup" || mode == L"game") {
        SHELLEXECUTEINFOW request{};
        request.cbSize = sizeof(request);
        request.lpVerb = L"runas";
        request.lpFile = self;
        const auto args = std::wstring(mode) + L"-elevated";
        request.lpParameters = args.c_str();
        request.lpDirectory = root.c_str();
        request.nShow = SW_SHOW;
        return ShellExecuteExW(&request) ? 0 : 1;
    }
    if (mode == L"server" || mode == L"game-elevated")
        protectExistingSettings();
    if (mode == L"setup-elevated")
        setup();
    else if (mode == L"game-elevated")
        game();
    else if (mode == L"server")
        server();
    else
        return 2;
    return 0;
} catch (const UpdateOnly &) {
    return distribution::update_only;
} catch (...) {
    return 1;
}
