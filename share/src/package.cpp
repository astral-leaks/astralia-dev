#include <chrono>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <nlohmann/json.hpp>
#include <signal.h>
#include <sqlite3.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <thread>
#include <unistd.h>
#include <zlib.h>
#include "release.hpp"

namespace fs = std::filesystem;
using J = nlohmann::json;
constexpr auto wine = "wine";

static void cli(const fs::path &exe, const char *option) {
    auto pid = fork();
    if (pid < 0)
        throw std::runtime_error("");
    if (!pid) {
        execlp(wine, wine, exe.c_str(), option, nullptr);
        _exit(127);
    }
    int status;
    if (waitpid(pid, &status, 0) != pid || !WIFEXITED(status) || WEXITSTATUS(status))
        throw std::runtime_error("");
}

static bool wishHttp(const std::string &path, const std::string &expected) {

    if (path.find_first_not_of("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_.@/") !=
        path.npos)
        return false;
    const auto cmd = "curl --noproxy '*' -fsS --max-time 4 http://127.0.0.1:33113/" + path;
    auto pipe = popen(cmd.c_str(), "r");
    if (!pipe)
        return false;
    std::string body;
    char buf[8192];
    while (auto n = fread(buf, 1, sizeof(buf), pipe))
        body.append(buf, n);
    const bool ok = pclose(pipe) == 0 && (expected.empty() ? body.starts_with("<svg ") : body == expected);
    return ok;
}

static void verifyUpdateOnly(const fs::path &out) {
    const auto pid = fork();
    if (pid < 0)
        throw std::runtime_error("");
    if (!pid) {
        execlp(wine, wine, (out / "bin/launcher.exe").c_str(), "self-test", nullptr);
        _exit(127);
    }
    int status;
    if (waitpid(pid, &status, 0) != pid || !WIFEXITED(status) ||
        WEXITSTATUS(status) != distribution::update_only || fs::exists(out / "data/server.sqlite"))
        throw std::runtime_error("");
}

static void verify(const fs::path &out, bool single) {
    setenv("WINEDEBUG", "-all", 1);
    if (!fs::exists(out / "config/game.json")) {
        verifyUpdateOnly(out);
        return;
    }
    const auto wish = wish_assets::collect();
    auto cfg = J::parse(distribution::read_config(out / "config/game.json"));
    cfg["game_bind"] = "127.0.0.1:33112";
    cfg["sdk_bind"] = "127.0.0.1:33113";
    cfg["database"] = "../data/smoke.sqlite";
    fs::copy_file(out / "data/server.sqlite", out / "data/smoke.sqlite");
    distribution::write_config(out / "config/smoke.json", cfg.dump(2));
    for (auto n : {"server", "admin", "keygen"})
        cli(out / "bin" / (std::string(n) + ".exe"), "--help");
    cli(out / "bin/launcher.exe", "self-test");
    auto env = J::parse(distribution::read_metadata(out).environment);
    for (const auto &[k, v] : env.items())
        if (!distribution::server_variable(k) || setenv(k.c_str(), v.get<std::string>().c_str(), 1))
            throw std::runtime_error("");
    const auto query = "curl --noproxy '*' -fsS --max-time 1 http://127.0.0.1:33113/query_region_list -o "
                       "/dev/null 2>/dev/null";

    const auto client = out / "data/smoke client_Data";
    const auto manifest = "curl --noproxy '*' -fsS --max-time 3 "
                          "http://127.0.0.1:33113/client-resources/output_1/client/StandaloneWindows64/"
                          "res_versions_external | grep -qx smoke-resource";
    for (int cycle = 0; cycle < (single ? 1 : 3); ++cycle) {
        if (cycle == 1) {
            if (!fs::create_directory(client))
                throw std::runtime_error("");
            fs::create_directory(client / "StreamingAssets");
            for (auto file :
                 {"res_versions_streaming", "data_versions_streaming", "silence_versions_streaming"})
                std::ofstream(client / "StreamingAssets" / file) << "smoke-resource\n";
            cfg["client_resource_root"] = "../data/smoke client_Data";
            distribution::write_config(out / "config/smoke.json", cfg.dump(2));
        }
        if (cycle)
            cli(out / "bin/launcher.exe", "self-test");
        if (std::system(query) == 0)
            throw std::runtime_error("");
        auto pid = fork();
        if (pid < 0)
            throw std::runtime_error("");
        if (!pid) {
            if (chdir(out.c_str()) != 0)
                _exit(126);
            execlp(wine, wine, (out / "bin/server.exe").c_str(), "--config", "config/smoke.json", nullptr);
            _exit(127);
        }
        bool ok = false, running = true;
        int status;
        const auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds(45);
        while (std::chrono::steady_clock::now() < deadline) {
            std::this_thread::sleep_for(std::chrono::milliseconds(150));
            if (waitpid(pid, &status, WNOHANG) == pid) {
                running = false;
                break;
            }
            if (std::system(query) == 0) {
                running = waitpid(pid, &status, WNOHANG) == 0;
                ok = running && std::system(query) == 0 && std::system(query) == 0 &&
                     (!cycle || std::system(manifest) == 0);
                if (ok && cycle == 0) {

                    const auto sdk =
                        "curl --noproxy '*' -fsS --max-time 2 "
                        "'http://127.0.0.1:33113/hk4e_cn/mdk/shield/api/loadConfig?client=3' -o /dev/null";
                    ok = std::system(query) == 0 && std::system(sdk) == 0;
                    running = waitpid(pid, &status, WNOHANG) == 0;
                    if (!running || !ok) {
                        ok = false;
                        break;
                    }
                    for (const auto &[name, bytes] : wish) {
                        if (name.ends_with(".html") || name.starts_with("icons/"))
                            continue;
                        const auto path = name.starts_with(wish_assets::locale) ? "wish/assets/" + name : name;
                        if (!wishHttp(path, bytes)) {
                            ok = false;
                            break;
                        }
                    }
                    if (ok)
                        ok = wishHttp("wish/icons/rank-5.svg", "");
                }
                break;
            }
        }
        if (running) {
            kill(pid, SIGINT);
            for (int i = 0; i < 100; ++i) {
                if (waitpid(pid, &status, WNOHANG) == pid) {
                    running = false;
                    break;
                }
                std::this_thread::sleep_for(std::chrono::milliseconds(100));
            }
            if (running) {
                kill(pid, SIGTERM);
                waitpid(pid, &status, 0);
            }
        }
        if (!ok)
            throw std::runtime_error("");
    }
    fs::remove_all(client);
    fs::remove(out / "config/smoke.json");
    for (auto n : {"smoke.sqlite", "smoke.sqlite-wal", "smoke.sqlite-shm"})
        fs::remove(out / "data" / n);
}

using namespace release_crypto;

static bool public_file(const fs::path &path) {
    if (distribution::key_directory(path) || distribution::pack_only(path))
        return false;
    auto name = path.filename().string();
    for (char &c : name)
        c = static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
    const auto relative = path.generic_string();
    if (name == "sha256sums" || name.ends_with(".cmd") || name.ends_with(".md") || name.ends_with(".txt") ||
        relative == "bin/mizuki.exe" || relative.starts_with("client/"))
        return true;

    for (auto allowed : distribution::native_files)
        if (relative == allowed)
            return true;
    return false;
}

struct Database {
    sqlite3 *db = nullptr;
    explicit Database(const fs::path &file, bool read_only = false) {
        try {
            const int flags = read_only ? SQLITE_OPEN_READONLY : SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE;
            require(sqlite3_open_v2(file.c_str(), &db, flags, nullptr) == SQLITE_OK);
            exec("PRAGMA cipher_memory_security=ON; PRAGMA temp_store=MEMORY;");
            require(one("PRAGMA cipher_memory_security") == "1");
        } catch (...) {
            sqlite3_close(db);
            throw;
        }
    }
    Database(const Database &) = delete;
    ~Database() { sqlite3_close(db); }
    void exec(const std::string &sql) { exec(sql.c_str()); }
    void exec(const char *sql) {
        if (sqlite3_exec(db, sql, nullptr, nullptr, nullptr) != SQLITE_OK)
            throw std::runtime_error("");
    }
    std::string one(const std::string &sql) {
        sqlite3_stmt *stmt = nullptr;
        require(sqlite3_prepare_v2(db, sql.c_str(), -1, &stmt, nullptr) == SQLITE_OK);
        std::unique_ptr<sqlite3_stmt, decltype(&sqlite3_finalize)> release(stmt, sqlite3_finalize);
        require(sqlite3_step(stmt) == SQLITE_ROW && sqlite3_column_text(stmt, 0));
        return reinterpret_cast<const char *>(sqlite3_column_text(stmt, 0));
    }
};

static void verify_db(const fs::path &path) {
    std::ifstream input(path, std::ios::binary);
    std::array<Byte, 16> bytes;
    require(input.read(reinterpret_cast<char *>(bytes.data()), bytes.size()) &&
            distribution::starts(bytes, distribution::db_prefix));
    Database db(path, true);
    auto key = distribution::db_key(bytes);
    Wipe clear(key);
    require(sqlite3_key(db.db, key.data(), static_cast<int>(key.size())) == SQLITE_OK);
    require(db.one("PRAGMA integrity_check") == "ok");
}

static void protect_db(const fs::path &path, bool legacy) {

    const auto dest = fs::path(path.string() + ".new");
    require(!fs::exists(dest) && !fs::exists(path.string() + "-wal") && !fs::exists(path.string() + "-shm"));
    {
        Database db(path);
        if (legacy) {
            std::array<Byte, 16> header{};
            std::ifstream file(path, std::ios::binary);
            require(file.read(reinterpret_cast<char *>(header.data()), header.size()) &&
                    !distribution::starts(header, distribution::db_prefix));
            auto key = distribution::db_key(header);
            Wipe clear(key);
            require(sqlite3_key(db.db, key.data(), static_cast<int>(key.size())) == SQLITE_OK);
        }
        require(db.one("PRAGMA integrity_check") == "ok");
        const auto version = db.one("PRAGMA user_version"), app = db.one("PRAGMA application_id");
        std::array<Byte, 16> salt;
        std::copy_n(distribution::db_prefix.begin(), 4, salt.begin());
        require(RAND_bytes(salt.data() + 4, 12) == 1);
        {
            auto key = distribution::db_key(salt);
            Wipe clear(key);
            auto *sql = sqlite3_mprintf("ATTACH DATABASE %Q AS protected KEY %Q", dest.c_str(), key.c_str());
            require(sql);
            std::unique_ptr<char, decltype(&sqlite3_free)> free_sql(sql, sqlite3_free);
            db.exec(sql);
        }
        db.exec("SELECT sqlcipher_export('protected')");
        db.exec("PRAGMA protected.user_version=" + version);
        db.exec("PRAGMA protected.application_id=" + app);
        require(db.one("PRAGMA protected.user_version") == version &&
                db.one("PRAGMA protected.application_id") == app);
        sqlite3_stmt *tables = nullptr;
        require(sqlite3_prepare_v2(db.db,
                                   "SELECT name FROM main.sqlite_master WHERE type='table' "
                                   "AND name NOT LIKE 'sqlite_%'",
                                   -1, &tables, nullptr) == SQLITE_OK);
        std::unique_ptr<sqlite3_stmt, decltype(&sqlite3_finalize)> release(tables, sqlite3_finalize);
        int rc;
        while ((rc = sqlite3_step(tables)) == SQLITE_ROW) {
            auto *escaped = sqlite3_mprintf("\"%w\"", sqlite3_column_text(tables, 0));
            require(escaped);
            std::string table = escaped;
            sqlite3_free(escaped);
            auto a = "SELECT * FROM main." + table, b = "SELECT * FROM protected." + table;
            require(db.one("SELECT NOT EXISTS(" + a + " EXCEPT " + b + ") AND NOT EXISTS(" + b + " EXCEPT " +
                           a + ") AND (SELECT count(*) FROM main." + table +
                           ")=(SELECT count(*) FROM protected." + table + ")") == "1");
        }
        require(rc == SQLITE_DONE);
        release.reset();
        db.exec("DETACH DATABASE protected");
    }
    verify_db(dest);
    fs::rename(dest, path);
}

static std::string config_source(const fs::path &path, bool legacy = false) {
    auto data = read_bytes(path);
    require((protected_data(data) || distribution::starts(data, distribution::record_magic)) == legacy &&
            !distribution::starts(data, distribution::config_magic));
    std::string text = legacy ? distribution::read_config(path) : std::string(data.begin(), data.end());
    if (legacy && path.filename() == "build-info.json") {
        const std::string old = text.find("ASPACK2") != std::string::npos
                                    ? "ASPACK2 / per-file HKDF-SHA256 / AES-256-GCM x3 / Ed25519 / SQLCipher v2"
                                    : "AES-256-GCM x3 / SQLCipher";
        const auto pos = text.find(old);
        require(pos != std::string::npos);
        text.replace(pos, old.size(), "ASPACK4");
    }
    return text;
}

static void protect_config(const fs::path &path, bool legacy = false) {
    const auto text = config_source(path, legacy);
    distribution::write_config(path, text);
    require(distribution::read_config(path) == text);
}

int main(int argc, char **argv) {
    try {
        umask(0077);
        require(argc == 3 || argc == 4);
        const std::string_view action(argv[1]);
        const bool assets = action == "assets";
        if (action == "verify") {
            require(argc == 3 || std::string_view(argv[3]) == "--single-boot");
            verify(fs::absolute(argv[2]), argc == 4);
            return 0;
        }
        require(argc == (assets ? 4 : 3));
        const bool seal = action == "seal";
        const bool legacy = action == "upgrade-v1";
        const bool v2 = action == "upgrade-v2";
        const bool prepare = assets || legacy || v2 || action == "prepare";
        const bool metadata = action == "metadata";
        require(prepare || metadata || seal || action == "check");
        const auto root = fs::canonical(argv[2]);
        require(root.filename() == "Windows-x64" &&
                (fs::status(root.parent_path()).permissions() &
                 (fs::perms::group_all | fs::perms::others_all)) == fs::perms::none);
        if (seal) {
            require(!fs::exists(root / "release.sig"));
            resource_pack::sign_release(root);
            return 0;
        }
        if (metadata) {
            distribution::verify_release(root);
            auto info = distribution::read_metadata(root);
            info.build = config_source(root / "build-info.json");
            distribution::write_metadata(root, info);
            require(fs::remove(root / "build-info.json"));
            resource_pack::sign_release(root);
            return 0;
        }
        if (v2)
            distribution::verify_release(root, true);
        distribution::Metadata meta{"", "{}"};
        resource_pack::Sources sources;
        std::vector<fs::path> hidden, folders, files;
        size_t configs = 0, dbs = 0, records = 0;
        for (const auto &e : fs::recursive_directory_iterator(root)) {
            require(!e.is_symlink() && (e.is_regular_file() || e.is_directory()));
            auto file = e.path();
            if (e.is_directory()) {
                if (prepare)
                    folders.push_back(file);
                continue;
            }
            files.push_back(file);
        }

        for (const auto &file : files) {
            auto path = file.lexically_relative(root);
            auto name = path.generic_string();
            if (!prepare)
                require(!distribution::pack_only(path) && !distribution::key_directory(path));
            if (distribution::excluded_document(path)) {
                require(prepare);
                hidden.push_back(file);
                continue;
            }
            if ((!prepare || v2) && (name == "resources.aspack" || name == "release.sig"))
                continue;
            if (!prepare && name == distribution::meta_name)
                continue;
            if (prepare && (name == "config/server-environment.json" || name == "build-info.json")) {
                auto value = config_source(file, legacy || v2);
                if (name == "build-info.json")
                    meta.build = value;
                else
                    meta.environment = value;
                hidden.push_back(file);
                continue;
            }
            if (prepare && (name.starts_with("keys/") || name.starts_with("server/scripts/") ||
                            name.starts_with("server/wish-web/") || name.starts_with("protocol-profile/"))) {

                require(sources.emplace(name, file).second);
                if (!public_file(path))
                    hidden.push_back(file);
            } else if (public_file(path))
                continue;
            else if (name == "data/server.sqlite") {
                if (prepare && !v2)
                    protect_db(file, legacy);
                else
                    verify_db(file);
                ++dbs;
            } else if (name == "config/game.json" || name == "config/auto-login.json") {
                if (prepare)
                    protect_config(file, legacy || v2);
                else
                    require(distribution::starts(read_bytes(file), distribution::config_magic) &&
                            !distribution::read_config(file).empty());
                ++configs;
            } else
                throw std::runtime_error("");
        }
        if (prepare) {
            if (assets) {
                const fs::path profile = argv[3];
                require(profile.is_absolute() && fs::is_directory(profile));
                for (const auto &entry : fs::recursive_directory_iterator(profile)) {
                    if (entry.is_symlink())
                        throw std::runtime_error("");
                    if (entry.is_directory())
                        continue;
                    require(entry.is_regular_file());
                    const auto path = fs::path("protocol-profile") / entry.path().lexically_relative(profile);
                    if (distribution::excluded_document(path))
                        continue;
                    require(sources.emplace(path.generic_string(), entry.path()).second);
                    if (public_file(path)) {
                        fs::create_directories((root / path).parent_path());
                        fs::copy_file(entry.path(), root / path);
                    }
                }
            }
            require(!meta.environment.empty());
            distribution::write_metadata(root, meta);
            if (v2) {
                resource_pack::Writer writer;
                resource_pack::inspect(
                    root / "resources.aspack", true, [&](const std::string &path, const Bytes &plain) {
                        if (distribution::pack_only(path) && fs::is_regular_file(root / path))
                            require(plain == read_bytes(root / path));
                        writer.add(path, plain);
                    });
                for (const auto &[name, file] : sources) {
                    if (distribution::pack_only(file))
                        require(writer.expected.contains(name));
                }
                records = writer.expected.size();
                for (const std::string name : {"server.exe", "admin.exe", "keygen.exe", "launcher.exe"})
                    fs::copy_file(root.parent_path() / ("astralia-" + name), root / "bin" / name,
                                  fs::copy_options::overwrite_existing);
                writer.finish(root);
            } else {
                resource_pack::create(root, sources, legacy);
                records = sources.size();
            }

            if (!assets)
                resource_pack::sign_release(root);
            for (auto &file : hidden)
                require(fs::remove(file));
            for (auto it = folders.rbegin(); it != folders.rend(); ++it)
                if (fs::is_empty(*it))
                    fs::remove(*it);
        } else {
            distribution::verify_release(root);

            size_t audited = 0;
            records = resource_pack::inspect(
                root / "resources.aspack", false, [&](const std::string &path, const Bytes &plain) {
                    if (path != "keys/SigningKey.der" && path != "keys/sdk-private.der" &&
                        path != "keys/dispatchKey.bin" && path != "keys/dispatchSeed.bin" &&
                        !distribution::pack_only(path))
                        return;
                    require(!plain.empty());
                    for (const auto &file : files) {
                        if (fs::file_size(file) < plain.size())
                            continue;
                        const auto bytes = read_bytes(file);
                        require(std::search(bytes.begin(), bytes.end(), plain.begin(), plain.end()) ==
                                bytes.end());
                    }
                    ++audited;
                });

            auto seed = read_bytes(fs::path(resource_pack::key_dir) / "signing-v2.bin");
            Wipe clearSeed(seed);
            require(seed.size() == 32);
            auto previous = fs::path(resource_pack::key_dir) / "resources-v3.bin";
            auto master = fs::exists(previous) ? read_bytes(previous) : Bytes{};
            auto old = read_bytes(fs::path(resource_pack::key_dir) / "resources-v2.bin");
            Wipe clearMaster(master), clearOld(old);
            require((!fs::exists(previous) || master.size() == 128) && old.size() == 128);
            for (const auto &file : files) {
                const auto data = read_bytes(file);
                const auto name = file.lexically_relative(root).generic_string();
                auto forbidden = [&](std::span<const Byte> key) {
                    while (!key.empty()) {
                        auto part = key.first(32);
                        require(std::search(data.begin(), data.end(), part.begin(), part.end()) == data.end());
                        key = key.subspan(32);
                    }
                };
                forbidden(seed);
                if (!master.empty())
                    forbidden({master.data(), 96});
                forbidden({old.data(), 96});
                if (name != "bin/server.exe")
                    forbidden(package_writer_key);
                if (name != "bin/launcher.exe")
                    forbidden(metadata_key);
            }
        }
    } catch (const std::exception &error) {
        return 1;
    }
}
