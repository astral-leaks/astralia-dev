#include "astralia_build.hpp"

#include <algorithm>
#include <chrono>
#include <iostream>
#include <iterator>
#include <nlohmann/json.hpp>

#if defined(ASTRALIA_SCREEN_PRESET) && !defined(_WIN32)

int main(int argc, char **argv) try {
    if (argc != 2 && argc != 3)
        throw std::runtime_error("");
    if (argc == 3 && std::string(argv[1]) != "--plan")
        throw std::runtime_error("");
    const std::string preset = argv[argc - 1];
    if (preset.size() != 1 || preset[0] < '1' || preset[0] > '5')
        throw std::runtime_error("");
    namespace fs = std::filesystem;
    const auto directory = mizuki_paths::executable_path(argv[0]).parent_path();
    const fs::path config_name = (path_for("config") + "/client-runtime.json");
    const auto root = mizuki_paths::find_root(directory, config_name);
    if (root.empty())
        throw std::runtime_error("");
    const auto config_path = root / config_name;
    std::ifstream file(config_path);
    if (!file)
        throw std::runtime_error("");
    const auto config = nlohmann::json::parse(file);
    const astralia::wine::Runtime runtime{
        mizuki_paths::configured_path(config_path, config.at("wine").get<std::string>()),
        mizuki_paths::configured_path(config_path, config.at("prefix").get<std::string>())};
    const auto &wine = runtime.wine;
    const auto helper = (directory / "mizuki.exe").string();
    if (access(wine.c_str(), X_OK) || !fs::is_directory(runtime.prefix) || !fs::is_regular_file(helper))
        throw std::runtime_error("");
    runtime.configure();
    if (argc == 3)
        execl(wine.c_str(), wine.c_str(), helper.c_str(), "--plan", preset.c_str(), nullptr);
    else
        execl(wine.c_str(), wine.c_str(), helper.c_str(), preset.c_str(), nullptr);
    throw std::runtime_error("");
} catch (const std::exception &) {
    return 1;
}

#elif defined(ASTRALIA_MIZUKI_UPDATE)

#ifdef __APPLE__
#include <objc/message.h>
#include <objc/runtime.h>
#elif defined(_WIN32)
#include <commdlg.h>
#endif
#include <optional>

namespace mizuki_update {
#ifdef __APPLE__
template <class Result, class... Args> Result message(id object, const char *selector, Args... args) {
    return reinterpret_cast<Result (*)(id, SEL, Args...)>(objc_msgSend)(object, sel_registerName(selector),
                                                                        args...);
}
std::filesystem::path choose_file() {
    id pool = message<id>(reinterpret_cast<id>(objc_getClass("NSAutoreleasePool")), "new");
    id app = message<id>(reinterpret_cast<id>(objc_getClass("NSApplication")), "sharedApplication");
    message<void>(app, "setActivationPolicy:", 1L);
    message<void>(app, "activateIgnoringOtherApps:", true);
    id panel = message<id>(reinterpret_cast<id>(objc_getClass("NSOpenPanel")), "openPanel");

    message<void>(panel, "setCanChooseFiles:", true);
    message<void>(panel, "setCanChooseDirectories:", false);
    message<void>(panel, "setAllowsMultipleSelection:", false);
    const long response = message<long>(panel, "runModal");
    std::filesystem::path path;
    if (response == 1) {
        id url = message<id>(panel, "URL"), value = message<id>(url, "path");
        const auto *text = message<const char *>(value, "UTF8String");
        if (text)
            path = text;
    }
    message<void>(pool, "drain");
    return path;
}

#elif defined(_WIN32)
fs::path choose_file() {
    wchar_t name[32768]{};
    OPENFILENAMEW dialog{};
    dialog.lStructSize = sizeof(dialog);
    dialog.lpstrFile = name;
    dialog.nMaxFile = 32768;
    dialog.Flags = OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST;
    return GetOpenFileNameW(&dialog) ? fs::path(name) : fs::path{};
}
#else
fs::path choose_file() { return {}; }
#endif
struct Options {
    fs::path root, dump, exe, wine, prefix;
    std::string scope;
    bool noninteractive = false, no_deploy = false, prepare = false, resume = false;
};
Options arguments(int argc, char **argv) {
    Options options;
    for (int i = 1; i < argc; ++i) {
        std::string name = argv[i];
        if (name == "--non-interactive")
            options.noninteractive = true;
        else if (name == "--no-deploy")
            options.no_deploy = true;
        else if (name == "--prepare-only")
            options.prepare = true;
        else {
            if (name == "--resume") {
                options.resume = true;
                options.noninteractive = true;
                continue;
            }
            if (i + 1 >= argc)
                throw std::runtime_error("");
            fs::path value = argv[++i];
            if (name == "--root")
                options.root = value;
            else if (name == "--dump")
                options.dump = value;
            else if (name == "--exe")
                options.exe = value;
            else if (name == "--wine")
                options.wine = value;
            else if (name == "--prefix")
                options.prefix = value;
            else if (name == "--scope")
                options.scope = value.string();
            else
                throw std::runtime_error("");
        }
    }
    if (options.root.empty())
        options.root = mizuki_paths::find_root(mizuki_paths::executable_path(argv[0]).parent_path(),
                                               (path_for("clientSource") + "/CMakeLists.txt"));
    if (options.root.empty())
        throw std::runtime_error("");
    options.root = fs::canonical(options.root);
    return options;
}
fs::path executable(const std::string &name) {
    auto path = mizuki_paths::executable_path(program(name));
    if (path.empty())
        throw std::runtime_error("");
    return path;
}
void recover(const fs::path &updates, Monitor &monitor) {
    if (!fs::exists(updates))
        return;
    for (const auto &entry : fs::directory_iterator(updates)) {
        if (!needs_update_recovery(entry.path()))
            continue;
        if (mizuki_paths::game_running())
            throw std::runtime_error("");
        const auto j = read_json(entry.path() / "transaction/journal.json");
        Transaction transaction(entry.path() / "transaction");
        transaction.journal = j;
        if (j.at("schema") == "mizuki.update-journal/2") {
            const auto inputs = read_json(entry.path() / "inputs.json");
            if (hash(inputs.at("executable").get<std::string>()) != inputs.at("exe_sha256").get<std::string>())
                throw std::runtime_error("");
            transaction.commit();
            const auto result_path = entry.path() / "update-result.json";
            auto result = read_json(result_path);
            result["status"] = "complete";
            atomic_json(result_path, result);
            const auto progress_path = entry.path() / "progress.json";
            if (fs::is_regular_file(progress_path)) {
                auto progress = read_json(progress_path);
                progress["status"] = "complete";

                if (!progress["phases"].empty())
                    progress["phases"].back()["status"] = "passed";
                atomic_json(progress_path, progress);
            }
            clean_update_scratch(entry.path());
        } else if (j.at("schema") == "mizuki.update-journal/1") {
            transaction.rollback();
        } else
            throw std::runtime_error("");
    }
}

const std::vector<fs::path> &generated_files() {
    static const std::vector<fs::path> paths{
        "generated/bindings.hpp", "generated/fields.hpp", "generated/abi.hpp", "generated/clock_camera_sites.hpp",
        "generated/hooks.hpp", "generated/boss_locations.hpp", "generated/local_shop_sites.hpp"};
    return paths;
}
#ifdef _WIN32
constexpr auto archive_file = "mizuki/metadata/beyond-archive-bindings.json";
#else
constexpr auto archive_file = "runtime/mizuki/metadata/beyond-archive-bindings.json";
#endif
const std::vector<fs::path> &metadata_files() {
    static const auto files = [] {
        auto paths = generated_files();
        paths.emplace_back("generated/bindings.contracts.json");
        paths.emplace_back(archive_file);
        return paths;
    }();
    return files;
}
Json file_hashes(const fs::path &root, const std::vector<fs::path> &paths) {
    Json result = Json::object();
    for (const auto &path : paths)
        result[path.string()] = hash(root / path);
    return result;
}
bool reuse_metadata(const fs::path &cache, const Json &key, const fs::path &stage) {
    try {
        const auto manifest = read_json(cache / "manifest.json");
        if (manifest.at("key") != key || manifest.at("files") != file_hashes(cache, metadata_files()))
            return false;
    } catch (const std::exception &) {
        return false;
    }
    for (const auto &path : metadata_files()) {
        fs::create_directories((stage / path).parent_path());
        fs::copy_file(cache / path, stage / path);
    }
    return true;
}
void save_metadata(const fs::path &cache, const Json &key, const fs::path &stage) {
    const auto hashes = file_hashes(stage, metadata_files());
    fs::remove(cache / "manifest.json");
    for (const auto &path : metadata_files()) {
        fs::create_directories((cache / path).parent_path());
        fs::copy_file(stage / path, cache / path, fs::copy_options::overwrite_existing);
    }
    atomic_json(cache / "manifest.json", {{"key", key}, {"files", hashes}});
}
int execute(Options options) {
    if (!options.resume) {
        for (const auto &file :
             {(path_for("integration") + "/CMakeLists.txt"), (path_for("clientSource") + "/roles.json"),
              (path_for("config") + "/client-runtime.json")})
            if (!fs::is_regular_file(options.root / file))
                throw std::runtime_error("");
        if (!options.prepare && !fs::is_regular_file(options.root / path_for("adapter") / "Cargo.toml"))
            throw std::runtime_error("");
    }
    Lock lock(mizuki_storage(options.root) / "update.lock");
    const auto storage = mizuki_storage(options.root),
               host_tools = options.root / (path_for("output") + "/mizuki/host-integration"),
               updates = storage / "updates";
    const auto id = std::to_string(std::chrono::system_clock::now().time_since_epoch().count());
    const auto directory = options.resume ? storage / "resume" : updates / id, stage = directory / "workspace",
               logs = options.root / (path_for("output") + "/logs/mizuki");
    const auto client_inputs = storage / "client-inputs";
    UpdateScratch scratch{directory};
    Monitor monitor(directory, 11);
    std::signal(SIGINT, interrupt);
    std::signal(SIGTERM, interrupt);
    auto step = [&](unsigned n, const std::function<void()> &work) {
        monitor.begin(n);
        work();
        monitor.done(n);
    };
    Json identity;
    try {
        Lock staging_lock(options.root / (path_for("config") + "/staging-start.lock")),
            official_lock(options.root / (path_for("config") + "/official-start.lock"));
        if (fs::exists(options.root / (path_for("config") + "/official-swap.json")))
            throw std::runtime_error("");
        const auto pending = storage / "pending-deployment.json";
        if (!options.no_deploy && !options.prepare) {
            recover(updates, monitor);
            fs::remove(pending);
        }
        if (options.resume) {
            monitor.finish("complete");
            return 0;
        }
        mizuki_layout::prepare_live_layout(options.root);
        prune_update_runs(updates, directory);
        const auto config_path = options.root / (path_for("config") + "/client-runtime.json");
        const auto config_hash = hash(config_path);
        step(0, [&] {
            if (!options.scope.empty() && options.scope != "all")
                throw std::runtime_error("");
            options.scope = "all";
            const auto cfg = read_json(config_path);
            const auto game = mizuki_paths::configured_path(config_path, cfg.at("game").get<std::string>());
            if (options.dump.empty()) {
                if (options.noninteractive)
                    throw std::runtime_error("");
                options.dump = choose_file();
                if (options.dump.empty())
                    throw Cancelled();
            }
            options.dump = normalize_dump_input(options.dump);
            identity = capture_identity(options.dump);
            options.exe = select_executable(options.exe, game, identity, fs::path{});
            if (options.exe.empty()) {
                if (options.noninteractive)
                    throw std::runtime_error("");
                options.exe = choose_file();
                if (options.exe.empty())
                    throw Cancelled();
            }
            options.dump = fs::canonical(options.dump);
            options.exe = fs::canonical(options.exe);
            if (options.dump == options.exe)
                throw std::runtime_error("");
        });
        ClientDeployment deployment;
        fs::path wine, compiler, cmake, cargo, target, original;
        Json receipt, adapter;
        std::string dump_hash, exe_hash, target_hash, original_hash;
        std::set<std::string> expected_exports;
        std::map<fs::path, std::string> source_hashes;
        step(1, [&] {
            if (!fs::is_regular_file(options.dump) || fs::file_size(options.dump) < 32)
                throw std::runtime_error("");
            cmake = executable("cmake");
            dump_hash = hash(options.dump);
            exe_hash = hash(options.exe);
            verify_capture_identity(identity, exe_hash, dump_hash);
            Json inputs{{"dump", options.dump.string()}, {"dump_sha256", dump_hash},
                        {"executable", options.exe.string()}, {"exe_sha256", exe_hash}};
            if (options.prepare) {
                atomic_json(directory / "inputs.json", inputs);
                return;
            }
            cargo = executable("cargo");
#ifdef _WIN32
            compiler = executable("g++");
#else
            compiler = executable("x86_64-w64-mingw32-g++");
            const auto config = read_json(config_path);
            if (options.wine.empty())
                options.wine =
                    mizuki_paths::configured_path(config_path, config.at("wine").get<std::string>());
            if (options.prefix.empty())
                options.prefix =
                    mizuki_paths::configured_path(config_path, config.at("prefix").get<std::string>());
            wine = fs::canonical(options.wine);
            options.prefix = fs::canonical(options.prefix);
            if (access(wine.c_str(), X_OK) || !fs::is_directory(options.prefix))
                throw std::runtime_error("");
#endif
            receipt = read_json(options.root / (path_for("config") + "/client-dll-receipt.json"));
            adapter = read_json(options.root / (path_for("config") + "/client-adapter.json"));
            source_hashes[(path_for("config") + "/client-dll-receipt.json")] =
                hash(options.root / (path_for("config") + "/client-dll-receipt.json"));
            source_hashes[(path_for("config") + "/client-adapter.json")] =
                hash(options.root / (path_for("config") + "/client-adapter.json"));
            source_hashes[(path_for("config") + "/client-runtime.json")] = config_hash;
            deployment.inspect(options.exe, receipt);
            target = deployment.target;
            target_hash = deployment.installed_sha;
            original = deployment.original;
            original_hash = hash(original);
            expected_exports = exports(mizuki_analysis::PeImage(original.string()));
            proxy_exports(expected_exports);
            inputs.update(Json{{"wine", wine.string()}, {"prefix", options.prefix.string()},
                               {"target", target.string()}, {"original", original.string()},
                               {"original_sha256", original_hash}});
            atomic_json(directory / "inputs.json", inputs);
        });
        step(2, [&] {
            const fs::path exports_path = (path_for("adapter") + "/astrolabe.exports");
            const std::set<fs::path> outputs = options.prepare ? std::set<fs::path>{}
                                                              : std::set<fs::path>{exports_path};
            for (const auto &subtree : {path_for("clientSource"), path_for("integration"), path_for("driver")})
                copy_update_sources(options.root, stage, subtree, outputs, source_hashes);
            if (!options.prepare) {
                if (path_for("adapter").rfind(path_for("clientSource") + "/", 0) != 0)
                    copy_update_sources(options.root, stage, path_for("adapter"), outputs, source_hashes);
                atomic_text(stage / exports_path, proxy_exports(expected_exports));
            }
            require_run({cmake.string(), "-S", (options.root / (path_for("integration"))).string(), "-B",
                         host_tools.string(), "-DCMAKE_BUILD_TYPE=Release"},
                        options.root, logs / "host-configure.log", monitor);
            require_run({cmake.string(), "--build", host_tools.string(), "--target",
                         "mizuki_ping_display_check", "-j", "4"},
                        options.root, logs / "host-build.log", monitor);
        });
        const auto cache = options.root / (path_for("output") + "/mizuki/metadata");
        const auto archive_literals = options.dump.parent_path() / "stringliteral.json";
        const auto generation = directory / "build/metadata";
        const auto client = stage / path_for("clientSource");
        const auto roles = client / "roles.json";
        const auto ping = host_tools / program("mizuki_ping_display_check");
        const auto archive_literals_hash = hash(archive_literals);
        const Json metadata_key{{"exe", exe_hash}, {"dump", dump_hash}, {"literals", archive_literals_hash},
                                {"roles", hash(roles)}, {"generator", hash(client / "tools.cpp")},
                                {"header", hash(client / "mizuki.hpp")},
                                {"project", hash(client / "CMakeLists.txt")}, {"ping", hash(ping)}};
        bool metadata_reused = false;
        step(3, [&] {
            metadata_reused = reuse_metadata(cache, metadata_key, generation);
            if (metadata_reused)
                return;
            require_run({ping.string(), options.exe.string()}, stage, logs / "resolve-ping.log", monitor);
            require_run({cmake.string(), "-S", client.string(), "-B", generation.string(),
                         "-DCMAKE_BUILD_TYPE=Release", "-DMIZUKI_DUMP=" + options.dump.string(),
                         "-DMIZUKI_EXE=" + options.exe.string()},
                        stage, logs / "metadata-configure.log", monitor);
            require_run({cmake.string(), "--build", generation.string(), "--target", "mizuki_generate", "-j", "4"},
                        stage, logs / "metadata-build.log", monitor);
        });
        step(4, [&] {
            const auto contracts = read_json(generation / "generated/bindings.contracts.json");
            for (const auto &binding : contracts.at("bindings"))
                if (binding.contains("seed_only"))
                    throw std::runtime_error("");
            const auto destination = mizuki_storage(stage) / "metadata/generated";
            for (const auto &file : generated_files()) {
                if (!fs::file_size(generation / file))
                    throw std::runtime_error("");
                atomic_copy(generation / file, destination / file.filename());
            }
            if (!fs::file_size(generation / archive_file))
                throw std::runtime_error("");
        });
        const auto verify_inputs = [&] {
            if (hash(options.exe) != exe_hash || hash(options.dump) != dump_hash)
                throw std::runtime_error("");
            if (hash(archive_literals) != archive_literals_hash ||
                hash(options.root / path_for("clientSource") / "roles.json") != metadata_key.at("roles"))
                throw std::runtime_error("");
        };
        if (options.prepare) {
            verify_inputs();
            if (!metadata_reused)
                save_metadata(cache, metadata_key, generation);
            monitor.finish("prepared");
            return 0;
        }
        const auto build = directory / "build", host_build = build / "host";
#ifdef _WIN32
        const auto windows_build = host_build;
#else
        const auto windows_build = build / "windows";
#endif
        step(5, [&] {
            require_run({cmake.string(), "-S", (stage / (path_for("integration"))).string(), "-B",
                         host_build.string(), "-DCMAKE_BUILD_TYPE=Release"},
                        stage, logs / "host-stage-configure.log", monitor);
            std::vector<std::string> build_host{cmake.string(), "--build", host_build.string(), "--target"};
            {
                build_host.push_back("mizuki");
#ifndef _WIN32
                build_host.push_back("mizuki_screen_preset");
#endif
            }
            build_host.insert(build_host.end(), {"-j", "4"});
            require_run(build_host, stage, logs / "host-stage-build.log", monitor);
#ifndef _WIN32
            require_run({cmake.string(), "-S", (stage / (path_for("integration"))).string(), "-B",
                         windows_build.string(), "-DCMAKE_SYSTEM_NAME=Windows", "-DCMAKE_BUILD_TYPE=Release",
                         "-DCMAKE_CXX_COMPILER=" + compiler.string()},
                        stage, logs / "windows-configure.log", monitor);
#endif
            std::vector<std::string> windows_targets{cmake.string(), "--build", windows_build.string(), "--target",
                                                     "mizuki_installation_test"};
            windows_targets.insert(windows_targets.end(), {"mizuki", "mizuki_dll", "mizuki_encounter_test"});
            windows_targets.insert(windows_targets.end(), {"-j", "4"});
            require_run(windows_targets, stage, logs / "windows-build.log", monitor);
        });
#ifdef _WIN32
        step(6, [&] {
            require_run({(windows_build / "mizuki_installation_test.exe").string(), options.exe.string()}, stage,
                        logs / "installation.log", monitor);
            require_run({(windows_build / "mizuki_encounter_test.exe").string()}, stage, logs / "encounter.log",
                        monitor);
        });
#else
        const std::map<std::string, std::string> wine_env{{"WINEPREFIX", options.prefix.string()},
                                                          {"WINEDEBUG", "-all"}};
        step(6, [&] {
            std::vector<std::string> command{wine.string(),
                                             (windows_build / "mizuki_installation_test.exe").string()};
            command.push_back(options.exe.string());
            require_run(command, stage, logs / "installation-wine.log", monitor, wine_env);
            require_run({wine.string(), (windows_build / "mizuki_encounter_test.exe").string()}, stage,
                        logs / "encounter-wine.log", monitor, wine_env);
        });
#endif
        const auto cargo_target = directory / "build/cargo", artifact = directory / "build/verified-adapter.dll";
        step(7, [&] {
            require_run({cargo.string(), "build", "--release", "--target", "x86_64-pc-windows-gnu", "--locked",
                         "--offline", "--jobs", "4", "--target-dir", cargo_target.string()},
                        stage / (path_for("adapter")), logs / "adapter-build.log", monitor,
                        {{"CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER", compiler.string()},
                         {"MIZUKI_TARGET_EXECUTABLE", options.exe.filename().string()},
                         {"MIZUKI_GENERATED_DIR", (mizuki_storage(stage) / "metadata/generated").string()}});
            atomic_copy(cargo_target / "x86_64-pc-windows-gnu/release/ext.dll", artifact);
        });
        std::string artifact_hash;
        step(8, [&] {
            const auto &selected = artifact;
            const auto actual = exports(mizuki_analysis::PeImage(selected.string()));
            for (const auto &name : expected_exports)
                if (!actual.count(name))
                    throw std::runtime_error("");
            artifact_hash = hash(selected);
            const auto retained = options.no_deploy ? directory / "artifacts/client-adapter.dll"
                                                    : options.root / (path_for("config") + "/client-adapter.dll");
            if (options.no_deploy) {
                fs::create_directories(retained.parent_path());
                atomic_copy(selected, retained);
            }
            atomic_json(directory / "verification.json", {{"scope", options.scope},
                                                          {"test_mode", "integration"},
                                                          {"artifact", retained.string()},
                                                          {"artifact_sha256", artifact_hash},
                                                          {"export_count", actual.size()},
                                                          {"integration_tests_passed", true},
                                                          {"game_behavior_verified", false},
                                                          {"game_ui_operated", false}});
        });
        Transaction transaction(directory / "transaction");
        step(9, [&] {
            for (const auto &[relative, expected] : source_hashes)
                if (!fs::exists(options.root / relative) || hash(options.root / relative) != expected)
                    throw std::runtime_error("");
            verify_inputs();
            if (hash(target) != target_hash || (original != target && hash(original) != original_hash))
                throw std::runtime_error("");
            if (!metadata_reused)
                save_metadata(cache, metadata_key, generation);
            if (!options.no_deploy) {
                for (const auto &file : generated_files())
                    transaction.add(mizuki_storage(stage) / "metadata/generated" / file.filename(),
                                    storage / "metadata/generated" / file.filename());
                transaction.add(generation / archive_file, storage / "live/metadata/beyond-archive-bindings.json");
#ifndef _WIN32
                transaction.add(host_build / "mizuki", options.root / (path_for("config") + "/runtime/mizuki-cli"));
                transaction.add(host_build / "mizuki_screen_preset", storage / "deployed/screen/screen-preset");
#endif
                transaction.add(windows_build / "mizuki.exe", storage / "deployed/screen/mizuki.exe");
                transaction.add(stage / (path_for("adapter") + "/astrolabe.exports"),
                                options.root / (path_for("adapter") + "/astrolabe.exports"));
                transaction.add(artifact, options.root / (path_for("config") + "/client-adapter.dll"));
                const auto staged = mizuki_paths::launch_directory(options.root, options.exe) /
                                    (options.exe.stem().string() + "_Data") / "Plugins/Astrolabe.dll";
                deployment.plan(transaction, artifact, staged, storage / "originals");
                auto inputs = read_json(directory / "inputs.json");
                inputs["original"] = deployment.backup.string();
                atomic_json(directory / "inputs.json", inputs);
                receipt["deployment"] = "installed";
                receipt["installations"][target.string()] = {{"before_sha256", original_hash},
                                                             {"installed_sha256", artifact_hash},
                                                             {"exe_sha256", exe_hash}};
                receipt["adapter_artifact"] = (path_for("config") + "/runtime/client-route-adapter.dll");
                auto config = read_json(options.root / (path_for("config") + "/client-runtime.json"));
                std::error_code game_error;
                if (!fs::equivalent(
                        options.exe.parent_path(),
                        mizuki_paths::configured_path(config_path, config.at("game").get<std::string>()),
                        game_error)) {
                    config["game"] = options.exe.parent_path().string();
                }
                config["mizuki_executable"] = options.exe.string();
                if (config != read_json(config_path)) {
                    atomic_json(directory / "client-runtime.json", config);
                    transaction.add(directory / "client-runtime.json",
                                    options.root / (path_for("config") + "/client-runtime.json"));
                }
                transaction.add(artifact,
                                options.root / (path_for("config") + "/runtime/client-route-adapter.dll"));
                transaction.add(directory / "inputs.json", client_inputs / "inputs.json");
                receipt["target"] = target.string();
                receipt["before_sha256"] = original_hash;
                receipt["installed_sha256"] = artifact_hash;
                receipt["update_inputs"] = client_inputs.string();
                adapter["sha256"] = artifact_hash;
                atomic_json(directory / "client-dll-receipt.json", receipt);
                atomic_json(directory / "client-adapter.json", adapter);
                transaction.add(directory / "client-dll-receipt.json",
                                options.root / (path_for("config") + "/client-dll-receipt.json"));
                transaction.add(directory / "client-adapter.json",
                                options.root / (path_for("config") + "/client-adapter.json"));
            }
            atomic_json(directory / "update-result.json",
                        {{"schema", "mizuki.update-result/1"},
                         {"scope", options.scope},
                         {"status", options.no_deploy ? "verified_not_deployed" : "ready"},
                         {"executable_sha256", exe_hash},
                         {"dump_sha256", dump_hash},
                         {"artifact_sha256", artifact_hash},
                         {"directory", directory.string()},
                         {"game_behavior_verified", false}});
        });
        if (!options.no_deploy) {
            atomic_json(pending, {{"directory", directory.string()}});
            if (mizuki_paths::game_running()) {
                auto result = read_json(directory / "update-result.json");
                result["status"] = "awaiting_exit";
                atomic_json(directory / "update-result.json", result);
                transaction.journal["status"] = "awaiting_exit";
                atomic_json(transaction.directory / "journal.json", transaction.journal);
                monitor.finish("awaiting_exit");
                return 0;
            }
        }
        step(10, [&] {
            if (options.no_deploy) {
                return;
            }
            transaction.commit();
            auto result = read_json(directory / "update-result.json");
            result["status"] = "complete";
            atomic_json(directory / "update-result.json", result);
            fs::remove(pending);
        });
        monitor.finish("complete");
        return 0;
    } catch (const Cancelled &) {
        monitor.finish("cancelled");
        return 130;
    } catch (const std::exception &) {
        monitor.finish("failed");
        return 1;
    }
}
}
int main(int argc, char **argv) {
    try {
        auto options = mizuki_update::arguments(argc, argv);
        return mizuki_update::execute(options);
    } catch (const std::exception &) {
        return 1;
    }
}

#else

#include <iomanip>
#include <set>

#include <thread>

namespace fs = std::filesystem;
using json = nlohmann::json;

namespace {

struct Options {
    std::vector<std::string> scopes;
    std::vector<std::string> mizuki_args;
    std::string rust_profile = "dev";
    std::string test_profile = "dev";
    std::string target_dir;
    bool dry_run = false;
    bool auto_detect = false;
    bool stamp_only = false;
    bool offline = true;
    int jobs = 0;
};

int run_process(const fs::path &cwd, const std::vector<std::string> &args,
                const std::map<std::string, std::string> &env, bool dry_run) {
    if (!dry_run) {
#ifdef _WIN32
        return astralia::build::launch(cwd, args, env, L"NUL");
#else
        return astralia::build::launch(cwd, args, env, "/dev/null");
#endif
    }
    for (const auto &[k, v] : env)
        std::cout << k << "=" << std::quoted(v) << " ";
    for (const auto &a : args)
        std::cout << std::quoted(a) << " ";

    std::cout << "\n";
    return 0;
}
std::vector<std::string> split_csv(const std::string &input) {
    std::vector<std::string> out;
    std::stringstream ss(input);
    std::string item;
    while (std::getline(ss, item, ',')) {
        if (!item.empty())
            out.push_back(item);
    }
    return out;
}

void collect_mtimes(const fs::path &base, const fs::path &dir, std::map<std::string, long long> &out) {
    if (!fs::exists(dir))
        return;
    std::error_code ec;
    if (fs::is_regular_file(dir, ec)) {
        auto rel = fs::relative(dir, base, ec).generic_string();
        auto t = fs::last_write_time(dir, ec).time_since_epoch().count();
        if (!ec)
            out[rel] = t;
        return;
    }
    for (auto it = fs::recursive_directory_iterator(dir, ec); it != fs::recursive_directory_iterator(); ++it) {
        const auto name = it->path().filename().string();
        if (it->is_directory(ec)) {
            if (name == "build" || name == "target" || name == ".git" || name == "CMakeFiles") {
                it.disable_recursion_pending();
            }
            continue;
        }
        if (name == ".DS_Store")
            continue;
        const auto ext = it->path().extension().string();
        if (ext != ".rs" && ext != ".toml" && ext != ".cpp" && ext != ".hpp" && ext != ".h" && ext != ".mm" &&
            ext != ".c" && name != "CMakeLists.txt" && name != "Cargo.lock" && name != "roles.json") {
            continue;
        }
        auto rel = fs::relative(it->path(), base, ec).generic_string();
        auto t = fs::last_write_time(it->path(), ec).time_since_epoch().count();
        if (!ec)
            out[rel] = t;
    }
}

std::vector<std::string> detect_auto_scopes(const fs::path &root, const fs::path &stamp_path,
                                            std::map<std::string, long long> &current_snapshot) {
    const auto server = astralia::build::serverInputs(root);
    current_snapshot = server;
    collect_mtimes(root, root / path_for("profiles"), current_snapshot);
    collect_mtimes(root, root / path_for("clientSource"), current_snapshot);
    collect_mtimes(root, root / (path_for("integration")), current_snapshot);
    collect_mtimes(root, root / (path_for("driver")), current_snapshot);

    std::map<std::string, long long> previous;
    if (fs::is_regular_file(stamp_path)) {
        std::ifstream f(stamp_path);
        json j = json::parse(f, nullptr, false);
        if (j.is_object()) {
            for (const auto &[k, v] : j.items()) {
                if (v.is_number_integer())
                    previous[k] = v.get<long long>();
            }
        }
    }

    std::set<std::string> scopes;
    const auto changed = [&](const std::string &rel) {
        if (rel == path_for("profiles") + "/bag.cpp")
            scopes.insert("launcher");
        if (rel == path_for("driver") + "/astralia_build.hpp" || rel == path_for("driver") + "/CMakeLists.txt") {
            scopes.insert("launcher");
            scopes.insert("official-start");
            scopes.insert("mizuki-tests");
        }
        if (rel.starts_with(path_for("profiles") + "/lua/") && rel.ends_with(".luac"))
            scopes.insert("update");
        if (server.contains(rel) || rel.starts_with((path_for("serverSource") + "/")) ||
            rel.starts_with((path_for("cargoConfig") + "/")) || rel.starts_with("Cargo.") ||
            rel == "rust-toolchain.toml" || rel == (path_for("driver") + "/astralia_build.hpp") ||
            (rel.starts_with(path_for("profiles") + "/lua/") && rel.ends_with(".luac"))) {
            scopes.insert("server-bin");
        } else if (rel.rfind((path_for("profiles") + "/"), 0) == 0) {
            scopes.insert("update");
        } else if (rel == path_for("driver") + "/official_start.cpp") {
            scopes.insert("official-start");
        } else if (rel == path_for("driver") + "/launcher.rs" ||
                   rel == path_for("driver") + "/Cargo.toml" || rel == path_for("driver") + "/Cargo.lock") {
            scopes.insert("launcher");
        } else if (rel.starts_with((path_for("clientSource") + "/")) ||
                   rel.starts_with((path_for("integration") + "/")) ||
                   rel.starts_with((path_for("driver") + "/"))) {
            scopes.insert("mizuki-tests");
        }
    };
    for (const auto &[rel, mtime] : current_snapshot) {
        auto it = previous.find(rel);
        if (it == previous.end() || it->second != mtime)
            changed(rel);
    }
    for (const auto &[rel, _] : previous)
        if (!current_snapshot.contains(rel))
            changed(rel);
    return std::vector<std::string>(scopes.begin(), scopes.end());
}

void save_stamp(const fs::path &stamp_path, const std::map<std::string, long long> &snapshot) {
    fs::create_directories(stamp_path.parent_path());
    json j = json::object();
    for (const auto &[k, v] : snapshot)
        j[k] = v;
    std::ofstream out(stamp_path);
    out << j.dump(2) << "\n";
}

int profile_tools(const fs::path &root, const Options &opt, const std::string &tools, bool ensure) {
    const auto src = root / path_for("profiles");
    const auto bin = root / (path_for("output") + "/update/bin");
    const auto compiler = bin / "astralia-update";
    auto stale = [&](const fs::path &executable, const fs::path &source) {
        auto binary = executable.parent_path() / program(executable.filename().string());
        return !fs::is_regular_file(binary) || !fs::is_regular_file(source) ||
               fs::last_write_time(source) > fs::last_write_time(binary);
    };
    bool rebuild = !ensure;
    std::map<std::string, fs::path> programs;
    const auto rozelle = root.parent_path() / "rozelle";
    const auto sophon = rozelle / "src/sophon";
    if (tools == "ldiff") {
        programs.emplace("ldiff-apply", sophon / "offline.cpp");
        for (auto file : {"CMakeLists.txt", "main.cpp", "asset_filter.hpp", "manifest.cpp", "sophon.hpp"})
            rebuild |= stale(bin / "ldiff-apply", sophon / file);
        for (const auto &entry : fs::recursive_directory_iterator(rozelle / "deps/hdiffpatch"))
            if (entry.is_regular_file())
                rebuild |= stale(bin / "ldiff-apply", entry.path());
    } else {
        for (auto file : {"CMakeLists.txt", "compiler.cpp", "common.hpp", "resources.cpp", "bag.cpp", "ugc.cpp"})
            rebuild |= stale(compiler, src / file);
        rebuild |= stale(compiler, root / path_for("driver") / "astralia_build.hpp");
    }
    if (tools == "profile")
        programs = {
            {"compile-avatars", src / "resources.cpp"},
            {"compile-combat-resources", src / "resources.cpp"},
            {"compile-energy-particles", src / "resources.cpp"},
        };
    if (tools == "profile" || tools == "protocol")
        programs.emplace("client-lua", src / "compiler.cpp");
    for (const auto &[name, path] : programs)
        rebuild |= stale(bin / name, root / path) || stale(bin / name, src / "CMakeLists.txt");
    if (tools == "profile") {
        for (auto name : {"compile-avatars", "compile-energy-particles", "compile-combat-resources"})
            for (auto header : {"common.hpp", "compiler.cpp"})
                rebuild |= stale(bin / name, src / header);
    }
    if (!rebuild)
        return 0;

    auto pattern = opt.dry_run ? (bin / ".profile-tools-XXXXXX").string()
                               : astralia::build::temporary(bin, ".profile-tools-").string();
    struct Cleanup {
        fs::path work;
        ~Cleanup() {
            if (work.empty())
                return;
            std::error_code error;
            fs::remove_all(work, error);
        }
    } cleanup{opt.dry_run ? fs::path{} : fs::path(pattern)};
    const std::map<std::string, std::string> env{
        {"CCACHE_DISABLE", "1"}, {"CMAKE_CXX_COMPILER_LAUNCHER", ""}, {"CMAKE_C_COMPILER_LAUNCHER", ""}};
    std::vector<std::string> configure{"cmake",
                                       "-S",
                                       src.string(),
                                       "-B",
                                       pattern,
                                       "-DCMAKE_BUILD_TYPE=Release",
                                       "-DASTRALIA_TOOLS=" + tools,
                                       "-DCMAKE_CXX_COMPILER_LAUNCHER=",
                                       "-DCMAKE_C_COMPILER_LAUNCHER="};
    if (!std::getenv("CMAKE_GENERATOR") && !mizuki_paths::executable_path(program("ninja")).empty())
        configure.insert(configure.end(), {"-G", "Ninja"});
    int rc = run_process(root, configure, env, opt.dry_run);
    if (rc)
        return rc;
    const auto jobs =
        opt.jobs > 0 ? static_cast<unsigned>(opt.jobs) : std::clamp(std::thread::hardware_concurrency(), 1u, 10u);
    rc = run_process(root,
                     {"cmake", "--build", pattern, "--parallel", std::to_string(jobs), "--target",
                      tools == "ldiff" ? "ldiff-apply" : "profile-tools"},
                     env, opt.dry_run);
    if (rc || opt.dry_run)
        return rc;
    std::vector<std::string> outputs;
    for (const auto &[name, _] : programs)
        outputs.push_back(name);
    if (tools != "ldiff")
        outputs.push_back("astralia-update");
    for (auto &name : outputs) {
        name = program(name);
        if (!fs::is_regular_file(cleanup.work / name))
            return 1;
    }
    for (const auto &file : outputs)
        fs::rename(cleanup.work / file, bin / file);
    return 0;
}

int build_cmake_target(const fs::path &root, const fs::path &src, const fs::path &build, const std::string &target,
                       const Options &opt) {
    std::ifstream cache(build / "CMakeCache.txt");
    const bool has_cache = cache.is_open();
    std::string home, directory;
    for (std::string line; std::getline(cache, line);) {
        if (line.starts_with("CMAKE_HOME_DIRECTORY:INTERNAL="))
            home = line.substr(line.find('=') + 1);
        if (line.starts_with("CMAKE_CACHEFILE_DIR:INTERNAL="))
            directory = line.substr(line.find('=') + 1);
    }
    cache.close();
    const auto relative = [&](const fs::path &path) {
        const auto name = path.lexically_relative(root);
        return (name.empty() ? path : name).string();
    };
    const auto location = [](const fs::path &path) {
        const auto name = path.generic_u8string();
        return std::string(name.begin(), name.end());
    };
    if (home != location(src) || directory != location(build)) {
        std::vector<std::string> configure{"cmake"};
        if (has_cache)
            configure.emplace_back("--fresh");
        configure.insert(configure.end(), {"-S", relative(src), "-B", relative(build), "-DCMAKE_BUILD_TYPE=Release"});
        if (int rc = run_process(root, configure, {}, opt.dry_run))
            return rc;
    }
    return run_process(root,
                       {"cmake", "--build", relative(build), "--target", target, "--parallel",
                        std::to_string(opt.jobs > 0 ? opt.jobs : 4)},
                       {}, opt.dry_run);
}

int execute_scope(const fs::path &root, const std::string &scope, const Options &opt) {
    std::map<std::string, std::string> env;
    if (!opt.target_dir.empty()) {
        env["CARGO_TARGET_DIR"] = fs::absolute(opt.target_dir).string();
    }

    int rc = 0;
    env.try_emplace("CARGO_TARGET_DIR", (root / path_for("output")).string());
    auto push_cargo_common = [&](std::vector<std::string> &cmd) {
        cmd.push_back("--locked");
        if (opt.offline)
            cmd.push_back("--offline");
        if (opt.jobs > 0) {
            cmd.push_back("-j");
            cmd.push_back(std::to_string(opt.jobs));
        }
    };
    auto push_cargo_profile = [](std::vector<std::string> &cmd, const std::string &profile) {
        if (profile != "dev")
            cmd.insert(cmd.end(), {"--profile", profile});
    };

    if (scope == "server-bin") {
        astralia::build::ServerBuild fresh(root, opt.dry_run);
        env.merge(fresh.environment());
        std::vector<std::string> cmd = {"cargo", "build"};
        push_cargo_common(cmd);
        push_cargo_profile(cmd, opt.rust_profile);
        cmd.insert(cmd.end(), {"-p", "astralia-server", "--bin", "astralia-server"});
        rc = run_process(root / path_for("serverSource"), cmd, env, opt.dry_run);
    } else if (scope.rfind("crate:", 0) == 0) {
        std::string crate = scope.substr(6);
        std::vector<std::string> cmd = {"cargo", "build"};
        push_cargo_common(cmd);
        push_cargo_profile(cmd, opt.rust_profile);
        cmd.insert(cmd.end(), {"-p", crate, "--lib"});
        rc = run_process(root / path_for("serverSource"), cmd, env, opt.dry_run);
    } else if (scope.rfind("check:", 0) == 0) {
        std::string crate = scope.substr(6);
        std::vector<std::string> cmd = {"cargo", "check"};
        push_cargo_common(cmd);
        cmd.insert(cmd.end(), {"-p", crate, "--lib"});
        rc = run_process(root / path_for("serverSource"), cmd, env, opt.dry_run);
    } else if (scope.rfind("test:", 0) == 0) {
        std::string rest = scope.substr(5);
        std::string crate = rest;
        std::string filter;
        if (auto colon = rest.find(':'); colon != std::string::npos) {
            crate = rest.substr(0, colon);
            filter = rest.substr(colon + 1);
        }
        std::vector<std::string> cmd = {"cargo", "test"};
        push_cargo_common(cmd);
        push_cargo_profile(cmd, opt.test_profile);
        cmd.insert(cmd.end(), {"-p", crate, "--tests"});
        if (!filter.empty()) {
            cmd.push_back("--");
            cmd.push_back(filter);
        }
        rc = run_process(root / path_for("serverSource"), cmd, env, opt.dry_run);
    } else if (scope == "launcher") {
#ifdef _WIN32
        const auto out = root / path_for("distributionOutput");
        if (!opt.dry_run)
            fs::create_directories(out);
        const auto *keys = std::getenv("ASTRALIA_DISTRIBUTION_INCLUDE");
        rc = run_process(root,
                         {"g++",
                          "-std=c++20",
                          "-O1",
                          "-s",
                          "-static",
                          "-municode",
                          "-DPROTECTED_DISTRIBUTION",
                          "-DSQLITE_HAS_CODEC",
                          "-I" + (keys && *keys ? std::string(keys) : out.string()),
                          path_for("launcher"),
                          "-o",
                          (out / "astralia-launcher.exe").string(),
                          "-lsqlcipher",
                          "-lcrypto",
                          "-lz",
                          "-lcomdlg32",
                          "-lshell32",
                          "-lwinhttp",
                          "-ladvapi32",
                          "-lbcrypt",
                          "-lws2_32",
                          "-liphlpapi",
                          "-lfwpuclnt",
                          "-lrpcrt4",
                          "-lole32",
                          "-lgdi32",
                          "-lcrypt32"},
                         {}, opt.dry_run);
#else
        rc = run_process(root, {"./" + path_for("start"), "--build-launcher"}, {}, opt.dry_run);
#endif
    } else if (scope == "ensure-ldiff" || scope == "update:ldiff-apply") {
        rc = profile_tools(root, opt, "ldiff", scope == "ensure-ldiff");
    } else if (scope == "official-start") {
        rc = build_cmake_target(root, root / path_for("driver"), root / path_for("output") / "commands",
                                "astralia-official-start", opt);
    } else if (scope == "wine-compat") {
#ifdef _WIN32
        rc = build_cmake_target(root, root / (path_for("integration")),
                                root / (path_for("output") + "/mizuki-integration"), "mizuki", opt);
#else
        std::vector<std::string> cmd = {"rustc",
                                        "--edition",
                                        "2024",
                                        "-O",
                                        "--crate-type",
                                        "cdylib",
                                        "--cfg",
                                        "wine_startup_network",
                                        (path_for("driver") + "/launcher.rs"),
                                        "-o",
                                        (path_for("output") + "/host-tools/astralia-wine-startup-network.dylib")};
        rc = run_process(root, cmd, {}, opt.dry_run);
#endif
    } else if (scope == "update" || scope == "update:astralia-update" || scope == "update:profile-tools" ||
               scope == "ensure-profile-tools" || scope == "ensure-protocol-tools" ||
               scope == "ensure-profile-compiler") {
        const auto tools = scope.ends_with("profile-tools")   ? "profile"
                           : scope == "ensure-protocol-tools" ? "protocol"
                                                              : "compiler";
        rc = profile_tools(root, opt, tools, scope.starts_with("ensure-"));
    } else if (scope.rfind("update:", 0) == 0) {
        rc = build_cmake_target(root, root / path_for("profiles"), root / (path_for("output") + "/update/cmake"),
                                scope.substr(7), opt);
    } else if (scope == "mizuki-tests" || scope == "mizuki-update" || scope.rfind("mizuki-tools:", 0) == 0) {
        const std::string target = scope == "mizuki-tests"    ? "mizuki_metadata_contracts_test"
                                   : scope == "mizuki-update" ? "mizuki_update"
                                                              : scope.substr(13);
        const fs::path build_dir = root / (path_for("output") + "/mizuki-integration");
        rc = build_cmake_target(root, root / (path_for("integration")), build_dir, target, opt);
        if (rc == 0 && scope == "mizuki-tests") {
            rc = run_process(root, {(build_dir / program(target)).string()}, {}, opt.dry_run);
        }
        if (rc == 0 && scope == "mizuki-update") {
            std::vector<std::string> command{(build_dir / program(target)).string()};
            command.insert(command.end(), opt.mizuki_args.begin(), opt.mizuki_args.end());
            rc = run_process(root, command, {}, opt.dry_run);
        }
    } else if (scope == "keygen") {
        std::vector<std::string> cmd = {"cargo", "build"};
        push_cargo_common(cmd);
        push_cargo_profile(cmd, opt.rust_profile);
        cmd.insert(cmd.end(), {"-p", "astralia-infra", "--bin", "astralia-keygen"});
        rc = run_process(root / path_for("serverSource"), cmd, env, opt.dry_run);
    } else if (scope == "windows-full") {
#ifdef _WIN32
        rc = run_process(root, {"wsl.exe", "--exec", "bash", path_for("packager"), "--compile-only"}, {}, opt.dry_run);
#else
        rc = run_process(root, {"bash", path_for("packager"), "--compile-only"}, {}, opt.dry_run);
#endif
    } else {
        rc = 2;
    }

    return rc;
}
}

int main(int argc, char **argv) try {
    if (argc < 2) return 1;
#ifdef _WIN32
    const auto *layout = _wgetenv(L"ASTRALIA_LAYOUT");
#else
    const auto *layout = std::getenv("ASTRALIA_LAYOUT");
#endif
    if (layout && *layout && fs::path(layout).is_absolute())
        fs::current_path(fs::path(layout).parent_path().parent_path());
    const auto root = fs::current_path();
    Options opt;
    const std::string_view mode(argv[1]);
    if (mode == "--prepare-update") {
        if (argc < 3) return 1;
        const std::string_view action(argv[2]);
        if (action == "profile-encounters" || action == "status" || action == "init-canonical")
            return profile_tools(root, opt, "compiler", true);
        bool resources = false;
        for (int i = 3; i < argc; ++i) {
            const std::string_view arg(argv[i]);
            if (arg == "--prepare-only") return profile_tools(root, opt, "compiler", true);
            if (arg == "--resources") resources = true;
        }
        return profile_tools(root, opt, resources ? "profile" : "protocol", true);
    }
    for (int i = mode == "--build" ? 2 : 1; i < argc; ++i) {
        std::string arg = argv[i];
        if (arg == "--" && !opt.scopes.empty() && opt.scopes.back() == "mizuki-update") {
            opt.mizuki_args.assign(argv + i + 1, argv + argc);
            break;
        } else if (arg == "--dry-run") {
            opt.dry_run = true;
        } else if (arg == "--auto") {
            opt.auto_detect = true;
        } else if (arg == "--stamp") {
            opt.stamp_only = true;
        } else if (arg == "--online") {
            opt.offline = false;
        } else if (arg == "--profile" && i + 1 < argc) {
            opt.rust_profile = argv[++i];
        } else if (arg == "--test-profile" && i + 1 < argc) {
            opt.test_profile = argv[++i];
        } else if (arg == "--target-dir" && i + 1 < argc) {
            opt.target_dir = argv[++i];
        } else if (arg == "--jobs" && i + 1 < argc) {
            opt.jobs = std::atoi(argv[++i]);
        } else if (arg == "--scope" && i + 1 < argc) {
            for (const auto &s : split_csv(argv[++i]))
                opt.scopes.push_back(s);
        } else if (!arg.empty() && arg[0] != '-') {
            for (const auto &s : split_csv(arg))
                opt.scopes.push_back(s);
        } else {
            return 2;
        }
    }

    if (opt.scopes.empty() && !opt.auto_detect && !opt.stamp_only)
        return 1;
    if (!opt.stamp_only && !opt.auto_detect && opt.scopes.size() == 1 && opt.scopes[0] == "build") {
        return build_cmake_target(root, root / path_for("driver"), root / path_for("output") / "commands", "all", opt);
    }
    const auto stamp_path = root / (path_for("output") + "/host-tools/astralia-tools-stamp.json");
    std::map<std::string, long long> snapshot;
    if (opt.stamp_only) {
        detect_auto_scopes(root, stamp_path, snapshot);
        save_stamp(stamp_path, snapshot);
        return 0;
    }
    if (opt.auto_detect) {
        auto detected = detect_auto_scopes(root, stamp_path, snapshot);
        if (detected.empty()) {
            return 0;
        }

        opt.scopes.insert(opt.scopes.end(), detected.begin(), detected.end());
    }

    if (opt.scopes.empty())
        return 1;

    std::vector<std::string> unique_scopes;
    std::set<std::string> seen;
    for (const auto &s : opt.scopes) {
        if (seen.insert(s).second)
            unique_scopes.push_back(s);
    }

    for (const auto &scope : unique_scopes) {
        if (int code = execute_scope(root, scope, opt))
            return code;
    }
    if (opt.auto_detect && !opt.dry_run)
        save_stamp(stamp_path, snapshot);
    return 0;
} catch (...) {
    return 1;
}
#endif
