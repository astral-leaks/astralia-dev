#include <algorithm>
#include <cctype>
#include <cerrno>
#include <charconv>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <ctime>
#include <fcntl.h>
#include <filesystem>
#include <fstream>
#include <future>
#include <iomanip>
#include <iostream>
#include <map>
#include <memory>
#include <nlohmann/json.hpp>
#include <openssl/sha.h>
#include <set>
#include <spawn.h>
#include <sqlite3.h>
#include <sstream>
#include <stdexcept>
#include <string>
#include <sys/file.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <unistd.h>
#include <vector>
#define DISTRIBUTION_BUILDER
#include "release.hpp"

namespace fs = std::filesystem;

static std::string quote(const fs::path &path) {
    std::string result = "'";
    for (char c : path.string())
        result += c == '\'' ? "'\\''" : std::string(1, c);
    return result + "'";
}

extern char **environ;
static void run(const std::string &command) {

    char *args[] = {const_cast<char *>("sh"), const_cast<char *>("-c"), const_cast<char *>(command.c_str()),
                    nullptr};
    pid_t pid;
    if (posix_spawn(&pid, "/bin/sh", nullptr, nullptr, args, environ))
        throw std::runtime_error("");
    int status;
    while (waitpid(pid, &status, 0) < 0) {
        if (errno != EINTR)
            throw std::runtime_error("");
    }
    if (!WIFEXITED(status) || WEXITSTATUS(status))
        throw std::runtime_error("");
}

static fs::path sqlcipher_source() {
    std::ifstream lock("server/Cargo.lock");
    std::string name, version;
    while (std::getline(lock, name) && name != "name = \"sqlcipher-src\"") {
    }
    if (!std::getline(lock, version) || !version.starts_with("version = \""))
        throw std::runtime_error("");
    version = version.substr(11, version.size() - 12);
    const auto home = std::getenv("CARGO_HOME") ? fs::path(std::getenv("CARGO_HOME"))
                                                : fs::path(std::getenv("HOME")) / ".cargo";
    for (const auto &registry : fs::directory_iterator(home / "registry/src")) {
        auto source = registry.path() / ("sqlcipher-src-" + version) / "sqlcipher";
        if (fs::is_regular_file(source / "sqlcipher.c") && fs::is_regular_file(source / "sqlite3.h"))
            return source;
    }
    throw std::runtime_error("");
}

static void check_quota(const fs::path &work, const fs::path &crypto, const fs::path &sql,
                        const std::string &flags) {

    const auto test = work / "quota-check";
    fs::create_directory(test);
    run("x86_64-w64-mingw32-gcc -O0 -DDISTRIBUTION_QUOTA_TEST -include "
        "test/storage.cpp "
        "-DSQLITE_THREADSAFE=1 -DSQLITE_HAS_CODEC -DSQLITE_TEMP_STORE=2 -DHAVE_STDINT_H=1 "
        "-DSQLITE_EXTRA_INIT=sqlcipher_extra_init -DSQLITE_EXTRA_SHUTDOWN=sqlcipher_extra_shutdown "
        "-I" +
        quote(crypto.parent_path().parent_path() / "include") + " -c " + quote(sql / "sqlcipher.c") + " -o " +
        quote(test / "quota.o"));
    run("x86_64-w64-mingw32-g++ -std=c++20 -O2 -s -static" + flags +
        " test/storage.cpp " + quote(test / "quota.o") + " " + quote(crypto) +
        " -lcrypt32 -lws2_32 -lbcrypt -ladvapi32 -lgdi32 -o " + quote(test / "quota.exe"));
    run("cd " + quote(test) + " && WINEDEBUG=-all wine ./quota.exe");
}

static void build_windows_tools(const fs::path &work, const fs::path &crypto, const fs::path &cipher,
                                bool full) {
    const auto sql = sqlcipher_source();
    const auto flags = " -DSQLITE_HAS_CODEC -I" + quote(sql) + " -I" + quote(work);
    std::future<void> quota;
    if (full)
        quota = std::async(std::launch::async, check_quota, work, crypto, sql, flags);
    run("x86_64-w64-mingw32-g++ -std=c++20 -O1 -s -static -municode -DPROTECTED_DISTRIBUTION" + flags +
        " -I" + quote(crypto.parent_path().parent_path() / "include") +
        " -idirafter \"$(pkg-config --variable=includedir nlohmann_json)\" share/src/launcher.cpp " +
        quote(cipher) + " " + quote(crypto) + " -o " + quote(work / "launcher.exe") +
        " -lcomdlg32 -lshell32 -lwinhttp -ladvapi32 -lbcrypt -lws2_32 -liphlpapi -lfwpuclnt -lrpcrt4 -lole32 "
        "-lgdi32 -lcrypt32");
    if (quota.valid())
        quota.get();
}

static void build_package_tool(const fs::path &work) {
    const auto sql = sqlcipher_source();
    const auto flags = " -DSQLITE_HAS_CODEC -I" + quote(sql) + " -I" + quote(work);
    run("cc -O0 $(pkg-config --cflags libcrypto) -DSQLITE_HAS_CODEC -DSQLITE_TEMP_STORE=2 "
        "-DSQLITE_EXTRA_INIT=sqlcipher_extra_init -DSQLITE_EXTRA_SHUTDOWN=sqlcipher_extra_shutdown "
        "-DHAVE_STDINT_H=1 -c " +
        quote(sql / "sqlcipher.c") + " -o " + quote(work / "sqlcipher.o"));
    run("c++ -std=c++20 -pthread -O1 $(pkg-config --cflags libcrypto nlohmann_json)" + flags +
        " share/src/package.cpp " + quote(work / "sqlcipher.o") + " $(pkg-config --libs libcrypto) -lz -o " +
        quote(work / "package"));
}

static fs::path windows_sdk() {
    const auto home = std::getenv("HOME");
    if (!home)
        throw std::runtime_error("");
    const auto custom = std::getenv("WINDOWS_SDK_ROOT");
#ifdef __APPLE__
    const auto sdk = custom ? fs::path(custom) : fs::path(home) / ".local/share/astralia/windows-x64";
#else
    if (!custom)
        return {};
    const auto sdk = fs::path(custom);
#endif
    if (!fs::exists(sdk)) {
        return {};
    }
    for (const auto *file : {"ucrt64/lib/libcrypto.a", "ucrt64/lib/libssl.a", "ucrt64/include/openssl/ssl.h",
                             "rustup/settings.toml"})
        if (!fs::is_regular_file(sdk / file))
            throw std::runtime_error("");
    return sdk;
}

static std::string rust_environment(const fs::path &sdk) {
    return "RUSTUP_HOME=" + quote(sdk / "rustup") + " RUSTUP_TOOLCHAIN=nightly-2026-12-16 ";
}

static std::string library_inputs(const fs::path &sdk) {
    std::set<fs::path> files{"server/Cargo.lock", sdk / "ucrt64/lib/libcrypto.a", sdk / "ucrt64/lib/libssl.a"};
    for (const auto &entry : fs::recursive_directory_iterator(sdk / "ucrt64/include/openssl"))
        if (entry.is_regular_file())
            files.insert(entry.path());
    std::string manifest;
    for (const auto &file : files) {
        const auto data = release_crypto::read_bytes(file);
        unsigned char hash[32];
        unsigned size = 0;
        if (!EVP_Digest(data.data(), data.size(), hash, &size, EVP_sha256(), nullptr) || size != sizeof(hash))
            throw std::runtime_error("");
        manifest += file.string();
        manifest.append(reinterpret_cast<const char *>(hash), size);
    }
    return manifest;
}

static void compile_windows(const fs::path &work, const fs::path &keys, bool full, const fs::path &sdk,
                            const fs::path &output) {
    const auto stack = std::to_string(server_image::stack_reserve);
    const auto ssl = sdk / "ucrt64";
    const std::string toolchain =
        sdk.empty()
            ? "CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc CFLAGS_x86_64_pc_windows_gnu='-pipe -O1' "
              "CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++ CXXFLAGS_x86_64_pc_windows_gnu='-pipe -O1' "
              "CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc "
            : rust_environment(sdk) +
                  "X86_64_PC_WINDOWS_GNU_OPENSSL_NO_VENDOR=1 X86_64_PC_WINDOWS_GNU_OPENSSL_STATIC=1 "
                  "X86_64_PC_WINDOWS_GNU_OPENSSL_DIR=" +
                  quote(ssl) +
                  " CC_x86_64_pc_windows_gnu=clang CFLAGS_x86_64_pc_windows_gnu=\"$cross\" "
                  "CXX_x86_64_pc_windows_gnu=clang++ CXXFLAGS_x86_64_pc_windows_gnu=\"$cross -isystem $cxx "
                  "-isystem $cxx/x86_64-w64-mingw32\" ";
    const std::string frontend = sdk.empty()
                                     ? ""
                                     : "-Zunstable-options --jobs-frontend=8 -Clinker=clang "
                                       "-Clink-arg=--target=x86_64-w64-windows-gnu -Clink-arg=--sysroot=$root "
                                       "-Clink-arg=-fuse-ld=$lld -Clink-arg=-L$gcc ";
    const std::string command =
        "cd server && unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS && "
        "root=$(x86_64-w64-mingw32-gcc -print-sysroot)/x86_64-w64-mingw32 && "
        "cxx=$root/include/c++/$(x86_64-w64-mingw32-g++ -dumpfullversion) && "
        "cross=\"--target=x86_64-w64-windows-gnu --sysroot=$root -O1\" && "
        "gcc=$(dirname \"$(x86_64-w64-mingw32-gcc -print-libgcc-file-name)\") && " +
        (sdk.empty()
             ? ""
             : "lld=$(" + rust_environment(sdk) + "rustc --print target-libdir)/../bin/gcc-ld/ld.lld && ") +
        toolchain + "ASTRALIA_DISTRIBUTION_KEY_FILE=" + quote(keys / "runtime-v1.bin") +
        " ASTRALIA_RUNTIME_KEY_FILE=" + quote(keys / "runtime-v2.bin") +
        " ASTRALIA_RESOURCE_KEY_FILE=" + quote(work / "package-key.bin") +
        " CARGO_TARGET_DIR=" + quote(work / "cargo") + " CARGO_BUILD_BUILD_DIR=" + quote(output) +
        " CARGO_INCREMENTAL=0 RUSTC_WRAPPER='' RUSTC_WORKSPACE_WRAPPER='' CCACHE_DISABLE=1 "
        "CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=32 "
        "CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_STRIP=symbols "
        "CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_OPT_LEVEL=3 "
        "AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar "
        "RANLIB_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ranlib "
        "CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS=\"" +
        frontend + "-C link-arg=-Wl,--stack," + stack +
        "\" cargo build --release --locked --target x86_64-pc-windows-gnu " +
        (sdk.empty() ? std::string{}
                     : "-Zprofile-hint-mostly-unused -Zprofile-rustflags "
                       "--config profile.release.package.astralia-combat.hint-mostly-unused=true "
                       "--config "
                       "'profile.release.package.astralia-protocol.rustflags=[\"-Znext-solver=no\",\"-Zmir-opt-"
                       "level=0\"]' "
                       "--config 'profile.release.package.astralia-world.rustflags=[\"-Znext-solver=no\"]' "
                       "--config 'profile.release.package.astralia-server.rustflags=[\"-Znext-solver=no\"]' ") +
        "--config profile.release.package.serde_json.opt-level=3 "
        "--config profile.release.package.miniz_oxide.opt-level=3 "
        "--config profile.release.package.argon2.opt-level=3 "
        "--config profile.release.package.blake2.opt-level=3 "
        "-p astralia-server -p astralia-infra --features astralia-server/protected-distribution "
        "--bin astralia-server --bin astralia-admin --bin astralia-keygen "
        "--message-format=json-render-diagnostics";
    std::set<std::string> local;
    std::future<void> launcher;
    fs::path crypto, cipher;
    std::unique_ptr<FILE, decltype(&pclose)> pipe(popen(command.c_str(), "r"), pclose);
    if (!pipe)
        throw std::runtime_error("");
    struct Line {
        char *data = nullptr;
        size_t capacity = 0;
        ~Line() { std::free(data); }
    } line;
    while (true) {
        const auto length = ::getline(&line.data, &line.capacity, pipe.get());
        if (length < 0)
            break;
        std::string_view msg(line.data, static_cast<size_t>(length));
        const auto item = nlohmann::json::parse(msg);
        const auto reason = item.value("reason", "");
        if (reason != "compiler-artifact" && reason != "build-script-executed")
            continue;
        const auto id = item.at("package_id").get<std::string>();
        if (reason == "compiler-artifact") {
            if (id.starts_with("path+file:")) {
                if (item.at("fresh").get<bool>())
                    throw std::runtime_error("");
                local.insert(id);
            }
            continue;
        }
        const fs::path dir = item.at("out_dir").get<std::string>();
        auto bind = [&](fs::path &dest, const fs::path &candidate) {
            if (!fs::is_regular_file(candidate) || (!dest.empty() && dest != candidate))
                throw std::runtime_error("");
            dest = candidate;
        };
        if (id.find("#openssl-sys@") != id.npos)
            bind(crypto, sdk.empty() ? dir / "openssl-build/install/lib/libcrypto.a" : ssl / "lib/libcrypto.a");
        if (id.find("#libsqlite3-sys@") != id.npos)
            bind(cipher, dir / "libsqlcipher.a");
        if (!crypto.empty() && !cipher.empty() && !launcher.valid()) {
            launcher = std::async(std::launch::async, build_windows_tools, work, crypto, cipher, full);
        }
    }
    if (ferror(pipe.get()) || pclose(pipe.release()) != 0)
        throw std::runtime_error("");
    if (!launcher.valid())
        throw std::runtime_error("");
    launcher.get();
    if (local.empty())
        throw std::runtime_error("");
    fs::rename(work / "cargo/x86_64-pc-windows-gnu/release", work / "binaries");
}

static void build_windows(const fs::path &work, const fs::path &keys, bool full, const fs::path &sdk) {
    if (sdk.empty())
        return compile_windows(work, keys, full, sdk, work / "cargo");

    std::unique_ptr<FILE, decltype(&fclose)> lock(fopen((sdk / "libraries.lock").c_str(), "ae"), fclose);
    if (!lock || flock(fileno(lock.get()), LOCK_EX | LOCK_NB))
        throw std::runtime_error("");
    const auto output = sdk / "cargo-libraries";
    const auto marker = output / ".astralia-library-inputs";
    if (fs::is_symlink(output) || fs::is_symlink(marker))
        throw std::runtime_error("");
    const auto inputs = library_inputs(sdk);
    if (fs::exists(output)) {
        if (!fs::is_regular_file(marker))
            throw std::runtime_error("");
        std::ifstream file(marker, std::ios::binary);
        const std::string previous{std::istreambuf_iterator<char>(file), {}};
        if (previous != inputs) {
            fs::remove_all(output);
        }
    }
    fs::create_directory(output);
    auto mark = [&](const std::string &data) {
        std::ofstream file(marker, std::ios::binary | std::ios::trunc);
        file.exceptions(std::ios::failbit | std::ios::badbit);
        file << data;
        file.close();
    };
    mark({});
    const auto clean =
        "cd server && " + rust_environment(sdk) + "CARGO_BUILD_BUILD_DIR=" + quote(output) +
        " cargo clean --locked --workspace --release --target x86_64-pc-windows-gnu --target-dir " +
        quote(work / "cargo");
    try {
        run(clean);
        compile_windows(work, keys, full, sdk, output);
        run(clean);
        mark(inputs);
    } catch (...) {
        std::error_code error;
        fs::remove_all(output, error);
        throw;
    }
}

using J = nlohmann::json;

static J read_json(const fs::path &p) {
    std::ifstream f(p);
    if (!f)
        throw std::runtime_error("");
    J j;
    f >> j;
    return j;
}

static fs::path latest_profile(const fs::path &root) {
    std::pair<std::vector<std::uint32_t>, fs::path> best;
    for (const auto &entry : fs::directory_iterator(root)) {
        const auto &dir = entry.path();
        if (!entry.is_directory() || !fs::is_regular_file(dir / "wire-profile.json") ||
            !fs::is_regular_file(dir / "resources/bootstrap.json"))
            continue;
        std::ifstream input(dir / "manifest.json");
        if (!input)
            continue;
        const auto manifest = J::parse(input, nullptr, false);
        if (!manifest.is_object() || (manifest.contains("deployable") && manifest.at("deployable") != true) ||
            !manifest.contains("client_build") || !manifest.at("client_build").is_string())
            continue;
        std::string_view build = manifest.at("client_build").get_ref<const std::string &>();
        const auto first = build.find_first_of("0123456789");
        if (first == build.npos)
            continue;
        build = build.substr(first, build.find_last_not_of(" \t\r\n") - first + 1);
        std::vector<std::uint32_t> version;
        for (;;) {
            std::uint32_t part{};
            const auto end = build.data() + build.size();
            const auto [next, error] = std::from_chars(build.data(), end, part);
            if (error != std::errc{})
                break;
            version.push_back(part);
            if (next == end) {
                best = std::max(best, std::make_pair(version, dir));
                break;
            }
            if (*next != '.')
                break;
            build.remove_prefix(next - build.data() + 1);
        }
    }
    if (best.second.empty())
        throw std::runtime_error("");
    return best.second;
}

static void cp(const fs::path &a, const fs::path &b) {
    fs::create_directories(b.parent_path());
    fs::copy_file(a, b, fs::copy_options::overwrite_existing);
}

static constexpr const char *command_guides[] = {"commands.en.md", "commands.ja.md", "commands.zh-CN.md"};

static void install_guides(const fs::path &out) {
    const auto dir = out / "md";
    fs::remove_all(dir);
    fs::create_directory(dir);
    for (auto name : command_guides) {
        const auto source = fs::path("share/md") / name;
        release_crypto::require(fs::is_regular_file(fs::symlink_status(source)) && fs::file_size(source) > 0);
        fs::copy_file(source, dir / name);
    }
}

static fs::path prepare_stage(const fs::path &out, const fs::path &base, bool snapshot, J &info) {
    if (fs::exists(out))
        throw std::runtime_error("");
    fs::create_directories(out);

    if (!base.empty()) {
        fs::copy(base, out, fs::copy_options::recursive | fs::copy_options::overwrite_existing);
        fs::remove(out / "config/client-identity.json");
    }

    fs::create_directories(out / "bin");
    for (auto name : {"server", "launcher", "admin", "keygen"})
        fs::remove(out / "bin" / ("astralia-" + std::string(name) + ".exe"));
    fs::create_directories(out / "client");
    fs::create_directories(out / "config");
    fs::create_directories(out / "data");
    fs::remove_all(out / "docs");
    fs::remove_all(out / "mizuki");
    for (const auto &entry : fs::directory_iterator(out)) {
        auto name = entry.path().filename().string();
        for (char &c : name)
            c = static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
        if (name == "local" || name == "unique" || name == "licenses" || name == "license" ||
            name.starts_with("license.") || name.ends_with(".md"))
            fs::remove_all(entry.path());
    }
    fs::create_directories(out / "keys");

    auto cfg = read_json("unique/client-test.json");
    auto src = [](const std::string &p) {
        fs::path path = p;
        return path.is_absolute() ? path : (fs::path("unique") / path).lexically_normal();
    };

    install_guides(out);
    for (auto [cmd, mode] : {std::pair{"setup", "setup"},
                             {"start-game", "game"},
                             {"start-server", "server"},
                             {"diagnose-login", "diagnose"}}) {
        std::ofstream script(out / (std::string(cmd) + ".cmd"), std::ios::binary);
        script.exceptions(std::ios::badbit | std::ios::failbit);
        script << "@echo off\r\ncd /d \"%~dp0\" || exit /b 1\r\n"
                  "bin\\launcher.exe "
               << mode << "\r\nexit /b %errorlevel%\r\n";
        script.close();
    }

    fs::remove(out / "client/MHYPBase.dll");
    fs::remove(out / "client/Astrolabe.dll");
    for (auto pair : {std::pair{"signing_key", "SigningKey.der"},
                      {"credential_key", "sdk-private.der"},
                      {"dispatch_key", "dispatchKey.bin"},
                      {"dispatch_seed", "dispatchSeed.bin"}}) {
        cp(src(cfg.at(pair.first).get<std::string>()), out / "keys" / pair.second);
        cfg[pair.first] = std::string("../keys/") + pair.second;
    }
    for (auto &k : cfg.at("client_keys")) {
        auto n = std::to_string(k.at("id").get<int>()) + "_Pub.der";
        cp(src(k.at("path").get<std::string>()), out / "keys" / n);
        k["path"] = "../keys/" + n;
    }

    const auto profile = latest_profile("profiles/generated");
    fs::remove_all(out / "protocol-profile");
    cfg.erase("protocol_profile");
    cfg.erase("protocol_catalog");
    cfg.erase("resources");
    cfg.erase("local_beyond_archives");
    fs::remove(out / "resources/server.pack");

    const auto web = out / "server/wish-web";
    fs::remove_all(web);
    for (const auto &[name, bytes] : wish_assets::collect()) {
        fs::create_directories((web / name).parent_path());
        std::ofstream file(web / name, std::ios::binary);
        file.exceptions(std::ios::badbit | std::ios::failbit);
        file.write(bytes.data(), bytes.size());
        file.close();
    }

    if (snapshot) {
        fs::remove(out / "data/server.sqlite");
        sqlite3 *s = nullptr;
        sqlite3 *d = nullptr;
        if (sqlite3_open_v2(src(cfg.at("database").get<std::string>()).c_str(), &s, SQLITE_OPEN_READONLY,
                            nullptr) != SQLITE_OK ||
            sqlite3_open((out / "data/server.sqlite").c_str(), &d) != SQLITE_OK) {
            throw std::runtime_error("");
        }
        auto *b = sqlite3_backup_init(d, "main", s, "main");
        if (!b)
            throw std::runtime_error("");
        auto rc = sqlite3_backup_step(b, -1);
        if (sqlite3_backup_finish(b) != SQLITE_OK || rc != SQLITE_DONE)
            throw std::runtime_error("");

        if (sqlite3_exec(d, "PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode=DELETE;", nullptr, nullptr,
                         nullptr) != SQLITE_OK)
            throw std::runtime_error("");
        sqlite3_stmt *q = nullptr;
        if (sqlite3_prepare_v2(d, "PRAGMA integrity_check", -1, &q, nullptr) != SQLITE_OK ||
            sqlite3_step(q) != SQLITE_ROW ||
            std::string(reinterpret_cast<const char *>(sqlite3_column_text(q, 0))) != "ok") {
            throw std::runtime_error("");
        }
        sqlite3_finalize(q);
        if (sqlite3_close(d) != SQLITE_OK || fs::exists(out / "data/server.sqlite-wal"))
            throw std::runtime_error("");

        fs::remove(out / "data/server.sqlite-shm");
        sqlite3_close(s);

        cfg["database"] = "../data/server.sqlite";
        cfg.erase("client_resource_root");
        std::ofstream(out / "config/game.json") << cfg.dump(2) << '\n';
        if (!fs::is_regular_file(out / "config/auto-login.json")) {
            std::ofstream(out / "config/auto-login.json")
                << J({{"enabled", true}, {"player", 0}}).dump(2) << '\n';
        }
    } else {
        for (const auto *name : {"config/game.json", "config/auto-login.json", "data/server.sqlite"})
            fs::remove(out / name);
    }
    auto rt = fs::is_regular_file("unique/client-runtime.json") ? read_json("unique/client-runtime.json") : J::object();
    J environment = J::object();
    const auto variables = rt.value("server_environment", J::object());
    if (!variables.is_object())
        throw std::runtime_error("");
    for (const auto &[key, value] : variables.items())
        if (distribution::server_variable(key))
            environment[key] = key == "GAME_SERVER_AQ_PROGRESS_DIRECTORY" ? J("data") : value;
    std::ofstream(out / "config/server-environment.json") << environment.dump(2) << '\n';

    info = {
        {"latest_game_ui_tested", false},
        {"windows_native_tested", false},
    };
    return fs::canonical(profile);
}

using release_crypto::require;
using Hashes = std::map<std::string, std::string>;

static std::string hash_file(const fs::path &p) {
    std::ifstream in(p, std::ios::binary);
    std::unique_ptr<EVP_MD_CTX, decltype(&EVP_MD_CTX_free)> ctx(EVP_MD_CTX_new(), EVP_MD_CTX_free);
    require(in && ctx && EVP_DigestInit_ex(ctx.get(), EVP_sha256(), nullptr) == 1);
    char block[65536];
    while (in.read(block, sizeof(block)) || in.gcount())
        require(EVP_DigestUpdate(ctx.get(), block, in.gcount()) == 1);
    unsigned char digest[SHA256_DIGEST_LENGTH];
    require(in.eof() && !in.bad() && EVP_DigestFinal_ex(ctx.get(), digest, nullptr) == 1);
    std::ostringstream o;
    for (auto c : digest)
        o << std::hex << std::setw(2) << std::setfill('0') << static_cast<int>(c);
    return o.str();
}

static Hashes inventory(const fs::path &root) {
    Hashes hashes;
    for (const auto &e : fs::recursive_directory_iterator(root)) {
        require(!e.is_symlink() && (e.is_regular_file() || e.is_directory()));
        if (e.is_directory())
            continue;
        const auto name = e.path().lexically_relative(root).generic_string();
        require(!distribution::excluded_document(name) && !distribution::pack_only(name) &&
                !distribution::key_directory(name));
        require(name.find_first_of("\r\n\\") == std::string::npos);
        hashes.emplace(name, hash_file(e.path()));
    }
    return hashes;
}

static void write_text(const fs::path &path, const std::string &contents) {
    std::ofstream out;
    out.exceptions(std::ios::badbit | std::ios::failbit);
    out.open(path);
    out << contents;
    out.close();
}

static std::string manifest_text(const Hashes &files) {
    std::ostringstream sums;
    for (const auto &[p, h] : files)
        sums << h << "  " << p << '\n';
    return sums.str();
}

static Hashes make_manifest(const fs::path &root) {
    fs::remove(root / "SHA256SUMS.txt");
    auto files = inventory(root);
    write_text(root / "SHA256SUMS.txt", manifest_text(files));
    files.emplace("SHA256SUMS.txt", hash_file(root / "SHA256SUMS.txt"));
    return files;
}

static void pack(const fs::path &root, const fs::path &archive, int level) {
    require(!fs::exists(archive));
    run("cd " + quote(root.parent_path()) + " && $(command -v 7zz || command -v 7z) a -t7z -mx=" +
        std::to_string(level) + " -y " + quote(archive) + " " + quote(root.filename()));
}

static void check_extract(const fs::path &archive, const fs::path &root, const Hashes &expected, bool update) {
    require(fs::create_directory(root.parent_path()));

    constexpr const char *preserved[] = {"data/server.sqlite", "data/server.sqlite-wal", "config/game.json",
                                         "config/auto-login.json"};
    if (update)
        for (auto path : preserved) {
            if (expected.contains(path))
                throw std::runtime_error("");
            fs::create_directories((root / path).parent_path());
            write_text(root / path, std::string("existing:") + path);
        }
    run("$(command -v 7zz || command -v 7z) x -y -o" + quote(root.parent_path()) + " " + quote(archive));
    if (update) {
        for (auto path : preserved) {
            std::ifstream input(root / path, std::ios::binary);
            const std::string contents{std::istreambuf_iterator<char>(input), {}};
            if (!input || contents != std::string("existing:") + path)
                throw std::runtime_error("");
            fs::remove(root / path);
        }
        if (fs::is_empty(root / "data"))
            fs::remove(root / "data");
    }
    auto extracted = inventory(root);
    require(extracted == expected);
    for (auto name : command_guides)
        require(extracted.at(std::string("md/") + name) == hash_file(fs::path("share/md") / name));

    extracted.erase("SHA256SUMS.txt");
    std::ifstream manifest(root / "SHA256SUMS.txt", std::ios::binary);
    std::ostringstream actual;
    actual << manifest.rdbuf();
    require(manifest && actual.str() == manifest_text(extracted));
}

static void make_archive(const fs::path &stage, const fs::path &archive) {
    const auto work = stage.parent_path();
    require(fs::equivalent(archive.parent_path(), work) && archive.extension() == ".7z" &&
            stage.filename() == "Windows-x64" && !fs::exists(archive));
    require((fs::status(work).permissions() & (fs::perms::group_all | fs::perms::others_all)) ==
            fs::perms::none);
    for (auto suffix : {"-wal", "-shm"}) {
        auto sidecar = stage / "data" / (std::string("server.sqlite") + suffix);
        if (fs::exists(sidecar)) {
            if (std::string(suffix) == "-wal" && fs::file_size(sidecar) > 0)
                throw std::runtime_error("");
            fs::remove(sidecar);
        }
    }
    const auto source = make_manifest(stage);

    auto audit =
        std::async(std::launch::async, [&] { run(quote(work / "package") + " check " + quote(stage)); });
    pack(stage, archive, 1);
    check_extract(archive, work / "archive-check" / stage.filename(), source,
                  !source.contains("data/server.sqlite"));
    audit.get();
    write_text(archive.string() + ".sha256", hash_file(archive) + "  " + archive.filename().string() + "\n");
}

static std::string archive_name(const std::string &timestamp, bool with_db) {
    return "astralia-Windows-x64-" + timestamp + (with_db ? "-full-with-db.7z" : "-full-keep-db.7z");
}

int main(int argc, char **argv) {
    fs::path work;
    try {
        umask(0077);
        if (argc == 2 && std::string_view(argv[1]) == "--help")
            return 0;
        const std::string_view option = argc > 1 ? argv[1] : "";
        const bool with_db = option == "--with-db";
        const bool explicit_mode = with_db || option == "--keep-db";
        if ((!explicit_mode && option.starts_with("--")) ||
            (explicit_mode && argc > 2 && std::string_view(argv[2]).starts_with("--")))
            return 2;
        const char *mode = std::getenv("FULL_VERIFY");
        if (mode && std::string_view(mode) != "0" && std::string_view(mode) != "1")
            throw std::runtime_error("");
        const bool full = mode && std::string_view(mode) == "1";
        const int first = explicit_mode ? 2 : 1;
        if (argc > first + 1)
            throw std::runtime_error("");
        const auto release = fs::absolute("share/releases");
        fs::create_directories(release);
        const auto settings = fs::canonical("unique");
        const auto keys = settings / "windows-release-keys";
        if (fs::is_symlink("unique") || fs::is_symlink(keys))
            throw std::runtime_error("");
        fs::create_directory(keys);
        fs::permissions(keys, fs::perms::owner_all);

        fs::path reference;
        if (argc > first) {
            reference = fs::absolute(argv[first]);
            if (!fs::is_regular_file(reference))
                throw std::runtime_error("");
        }
        const bool use_template = !reference.empty();

        fs::create_directories("target");
        const int lock = open("target/windows-full-build.lock", O_CREAT | O_RDWR | O_CLOEXEC, 0600);
        if (lock < 0 || flock(lock, LOCK_EX | LOCK_NB) != 0)
            throw std::runtime_error("");

        setenv("TZ", "JST-9", 1);
        tzset();
        const auto now = std::time(nullptr);
        char timestamp[32], date[16];
        std::strftime(timestamp, sizeof(timestamp), "%Y%m%d-%H%M%S", std::localtime(&now));
        std::strftime(date, sizeof(date), "%Y-%m-%d", std::localtime(&now));

        auto pattern = (fs::absolute("target") / ".windows-build-XXXXXX").string();
        if (!mkdtemp(pattern.data()))
            throw std::runtime_error("");
        work = pattern;
        if ((fs::status(work).permissions() & (fs::perms::group_all | fs::perms::others_all)) !=
            fs::perms::none)
            throw std::runtime_error("");
        const auto stage = work / "Windows-x64";
        const auto snapshot = work / "server.sqlite";
        const auto archive = work / archive_name(timestamp, with_db);
        const auto key = keys / "runtime-v1.bin";

        const auto sdk = windows_sdk();
        std::future<void> windows, protect, client;
        {
            const std::string crypto =
                "c++ -std=c++20 -pthread -O0 $(pkg-config --cflags libcrypto nlohmann_json) -I" + quote(work) +
                " ";
            const std::string link = " $(pkg-config --libs libcrypto) -o ";
            key_writer::generate(key, work / "distribution_keys.hpp");
            windows = std::async(std::launch::async, build_windows, work, keys, full, sdk);
            protect = std::async(std::launch::async, build_package_tool, work);
            if (full) {
                run(crypto + "test/package.cpp -lz" + link +
                    quote(work / "crypto-test"));
                run(quote(work / "crypto-test"));
            }
            if (use_template) {
                run("$(command -v 7zz || command -v 7z) x -y -o" + quote(work / "template") + " " +
                    quote(reference));
                std::vector<fs::path> junk;
                for (const auto &entry : fs::recursive_directory_iterator(work / "template")) {
                    if (entry.is_symlink())
                        throw std::runtime_error("");
                    if (!entry.is_regular_file())
                        continue;
                    const auto name = entry.path().filename().string();
                    if (name == ".DS_Store" || name.starts_with("._"))
                        junk.push_back(entry.path());
                }
                for (const auto &path : junk)
                    fs::remove(path);
            }
        }
        fs::path profile;
        {
            fs::path base;
            if (use_template) {
                base = work / "template";
                for (const auto &entry : fs::directory_iterator(work / "template")) {
                    if (entry.is_directory()) {
                        base = entry.path();
                        break;
                    }
                }
                fs::remove_all(base / "data");
                fs::create_directory(base / "data");
                fs::remove(base / "config/auto-login.json");
                fs::remove(base / "game-path.json");
                fs::remove(base / "resources.aspack");
                fs::remove(base / "release.asmeta");
                fs::remove(base / "release.sig");
                fs::remove_all(base / "keys");
            }
            J info;
            profile = prepare_stage(stage, base, with_db || full, info);
            client = std::async(std::launch::async, [work] {
                run("x86_64-w64-mingw32-g++ -std=c++17 -O2 -static -municode mizuki/tools.cpp -o " +
                    quote(work / "mizuki.exe"));
                run("cd mizuki/client-patch && "
                    "MIZUKI_GENERATED_DIR=../../target/mizuki-integration/generated CARGO_INCREMENTAL=0 "
                    "RUSTC_WRAPPER='' RUSTC_WORKSPACE_WRAPPER='' CCACHE_DISABLE=1 "
                    "CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-g++ "
                    "cargo build --release --locked --offline --target x86_64-pc-windows-gnu --target-dir " +
                    quote(work / "client-build"));
            });

            for (const auto *dll : {"libstdc++-6.dll", "libgcc_s_seh-1.dll", "libwinpthread-1.dll"}) {
                run("dll=$(x86_64-w64-mingw32-g++ -print-file-name=" + std::string(dll) +
                    ") && "
                    "if [ ! -f \"$dll\" ]; then "
                    "base=$(dirname \"$(x86_64-w64-mingw32-g++ -print-file-name=libstdc++-6.dll)\"); "
                    "dll=$base/../bin/" +
                    dll +
                    "; fi; "
                    "x86_64-w64-mingw32-strip --strip-debug -o " +
                    quote(stage / "bin" / dll) + " \"$dll\"");
            }
            for (const auto &entry : fs::directory_iterator(stage)) {
                const auto name = entry.path().filename().string();
                if (name == "README-ja.md" || name.starts_with("UPDATE-") || name == ".DS_Store")
                    fs::remove(entry.path());
            }
            info["created_jst"] = date;
            info["distribution_version"] = timestamp;
            info["template"] = use_template;
            info["database_snapshot"] = with_db;
            info["database_included"] = with_db;
            info["existing_game_config_preserved"] = !with_db;
            info["encryption"] = "ASPACK4";
            info["client_version_lock"] = false;
            info["archive_format"] = "7z";

            info["wine_sdk_http_smoke_tested"] = full;
            info["wine_cli_help_tested"] = full;
            info["verification_mode"] = full ? "full" : "standard";
            info["wine_restart_tested"] = full;
            info["wine_server_http_test"] = full;
            std::ofstream metadata(stage / "build-info.json");
            metadata.exceptions(std::ios::failbit | std::ios::badbit);
            metadata << info.dump(2) << '\n';
            metadata.close();
        }

        {
            protect.get();
            run(quote(work / "package") + " assets " + quote(stage) + " " + quote(profile));
            if (with_db && full)
                fs::copy_file(stage / "data/server.sqlite", snapshot);
        }

        {
            windows.get();
            client.get();
            fs::create_directories(stage / "client");
            fs::rename(work / "client-build/x86_64-pc-windows-gnu/release/ext.dll",
                       stage / "client/Astrolabe.dll");
            const auto bins = work / "binaries";
            for (const std::string name : {"server.exe", "admin.exe", "keygen.exe"})
                fs::rename(bins / ("astralia-" + name), stage / "bin" / name);
            fs::rename(work / "launcher.exe", stage / "bin/launcher.exe");
            fs::rename(work / "mizuki.exe", stage / "bin/mizuki.exe");
            server_image::verify(stage);
            run(quote(work / "package") + " seal " + quote(stage));
        }

        {
            if (full)
                run(quote(work / "package") + " verify " + quote(stage));
            if (with_db && !full)
                fs::rename(stage / "data/server.sqlite", snapshot);
            fs::remove_all(stage / "data");
            if (!with_db) {
                fs::remove(stage / "config/game.json");
                fs::remove(stage / "config/auto-login.json");
            }
            fs::remove(stage / "config/client-identity.json");
            if (!with_db && fs::is_directory(stage / "config") && fs::is_empty(stage / "config"))
                fs::remove(stage / "config");
            for (const auto &entry : fs::recursive_directory_iterator(stage)) {
                const auto name = entry.path().filename().string();
                if (name.ends_with(".sqlite") || name.find(".sqlite-") != std::string::npos ||
                    name.ends_with(".sqlite3") || name.find(".sqlite3-") != std::string::npos ||
                    name.ends_with(".db") || name.find(".db-") != std::string::npos)
                    throw std::runtime_error("");
            }
            if (with_db) {
                fs::create_directory(stage / "data");
                fs::rename(snapshot, stage / "data/server.sqlite");
            }
        }
        {
            make_archive(stage, archive);
            const auto fresh = work / "archive-check" / stage.filename();
            server_image::verify(fresh);
            if (with_db) {
                if (!fs::is_regular_file(fresh / "data/server.sqlite") ||
                    !fs::is_regular_file(fresh / "config/game.json") ||
                    !fs::is_regular_file(fresh / "config/auto-login.json"))
                    throw std::runtime_error("");
            }

            if (full)
                run(quote(work / "package") + " verify " + quote(fresh));
        }

        {
            const auto final = release / archive.filename();
            const auto checksum = fs::path(final.string() + ".sha256");
            if (fs::exists(final) || fs::exists(checksum))
                throw std::runtime_error("");
            fs::create_hard_link(archive.string() + ".sha256", checksum);
            fs::create_hard_link(archive, final);
        }

        fs::remove_all(work);
        return 0;
    } catch (const std::exception &error) {

        if (!work.empty()) {
            std::error_code ignored;
            fs::remove_all(work, ignored);
        }
        return 1;
    }
}
