#define ASTRALIA_OFFICIAL_START
#include "astralia_build.hpp"
#ifndef _WIN32
#include <arpa/inet.h>
#endif
using namespace std;
using J = nlohmann::json;
namespace fs = std::filesystem;
using mizuki_update::file_digest;
using mizuki_update::manifest_digest;
using mizuki_update::read_json;

#ifdef _WIN32
int wmain(int argc, wchar_t **argv) try {
    fs::path root, game;
    bool check = false;
    for (int i = 1; i < argc; ++i) {
        const wstring_view key(argv[i]);
        if (key == L"--help") return 0;
        if (key == L"--check") check = true;
        else if (key == L"--no-swap") continue;
        else if (key == L"--root" && i + 1 < argc) root = argv[++i];
        else if (key == L"--game" && i + 1 < argc) game = argv[++i];
        else return 2;
    }
    if (root.empty()) return 2;
    root = fs::canonical(root);
    if (fs::exists(root / "unique/official-swap.json")) return 2;
    if (game.empty()) {
        const auto config = root / "unique/client-runtime.json";
        const auto runtime = read_json(config);
        const auto &name = runtime.at("game").get_ref<const string &>();
        game = mizuki_paths::configured_path(config, fs::path(u8string(name.begin(), name.end())));
    }
    game = fs::canonical(game);
    const auto config = root / "unique/client-runtime.json";
    const auto runtime = read_json(config);
    const auto exe = mizuki_paths::client_executable(game,
        mizuki_paths::configured_path(config, runtime.value("mizuki_executable", string{})));
    const auto plugin = game / (exe.stem().wstring() + L"_Data") / "Plugins/Astrolabe.dll";
    for (const auto &file : {plugin, game / "MHYPBase.dll"})
        if (fs::is_symlink(file) || file_digest(file, true) != manifest_digest(game, file)) return 2;
    if (check) return 0;
    if (mizuki_paths::game_running()) return 2;
    STARTUPINFOW startup{};
    startup.cb = sizeof(startup);
    PROCESS_INFORMATION info{};
    auto command = astralia::build::quote(exe.wstring());
    if (!CreateProcessW(exe.c_str(), command.data(), nullptr, nullptr, FALSE, 0, nullptr,
                        game.c_str(), &startup, &info)) return 2;
    CloseHandle(info.hThread);
    CloseHandle(info.hProcess);
    return 0;
} catch (...) {
    return 2;
}
#else
string sha(const fs::path &p) { return file_digest(p); }

void atomicCopy(const fs::path &from, const fs::path &to) {
  fs::path temp = to.string() + ".official-tmp-" + to_string(getpid());
  if (fs::exists(temp))
    throw runtime_error("");
  try {
    fs::copy_file(from, temp);
    int fd = open(temp.c_str(), O_RDONLY);
    if (fd < 0)
      throw runtime_error("");
    int result = fsync(fd);
    close(fd);
    if (result)
      throw runtime_error("");
    if (sha(from) != sha(temp))
      throw runtime_error("");
    fs::rename(temp, to);
  } catch (...) {
    fs::remove(temp);
    throw;
  }
}
struct Swap {
  fs::path plugin, backup, journal;
  string localHash, originalHash;
  bool active = false;
  void restore() {
    if (!active)
      return;
    if (sha(backup) != localHash)
      throw runtime_error("");
    if (fs::is_symlink(plugin)) throw runtime_error("");
    const bool missing = !fs::exists(plugin);
    string current = missing ? string{} : sha(plugin);
    if (!missing && current != originalHash && current != localHash)
      throw runtime_error("");
    if (current != localHash)
      atomicCopy(backup, plugin);
    if (sha(plugin) != localHash)
      throw runtime_error("");
    fs::remove(journal);
    active = false;
  }
};
void ignoredSignal(int) {
}
int waitChild(pid_t pid) {
  int status;
  while (waitpid(pid, &status, 0) < 0)
    if (errno != EINTR)
      throw runtime_error("");
  return WIFEXITED(status) ? WEXITSTATUS(status) : 128 + WTERMSIG(status);
}
int main(int argc, char **argv) {
  Swap swap, mhypSwap;
  try {
    map<string, string> opt;
    bool check = false, recover = false, noSwap = false;
    for (int i = 1; i < argc; ++i) {
      string a = argv[i];
      if (a == "--check") {
        check = true;
        continue;
      }
      if (a == "--recover") {
        recover = true;
        continue;
      }
      if (a == "--no-swap") {
        noSwap = true;
        continue;
      }
      if (a == "--help") return 0;
      if (a == "--native-mhyp") {
        opt.emplace(a, "1");
        continue;
      }
      if (i + 1 >= argc)
        throw runtime_error("");
      opt[a] = argv[++i];
    }
    if ((noSwap || check) && recover) throw runtime_error("");
    if (!opt.count("--root"))
      throw runtime_error("");
    fs::path root = fs::canonical(opt["--root"]);
    J runtime = read_json(root / "unique/client-runtime.json"),
      receipt = read_json(root / "unique/client-dll-receipt.json");
    fs::path installed = receipt.at("target").get<string>();
    fs::path game = opt.count("--game")
                        ? fs::path(opt["--game"])
                        : (runtime.contains("game") &&
                                   runtime.at("game").is_string())
                              ? mizuki_paths::configured_path(root / "unique/client-runtime.json", runtime.at("game").get<string>())
                              : installed.parent_path().parent_path()
                                    .parent_path();
    const auto selected = mizuki_paths::client_executable(game,
        mizuki_paths::configured_path(root / "unique/client-runtime.json",
                                          runtime.value("mizuki_executable", string{})));
    const string exeName = selected.filename().string(), dataName = selected.stem().string() + "_Data";
    fs::path wine = opt.count("--wine")
                        ? fs::path(opt["--wine"])
                        : mizuki_paths::configured_path(root/"unique/client-runtime.json",runtime.at("wine").get<string>()),
             prefix = opt.count("--prefix")
                          ? fs::path(opt["--prefix"])
                          : mizuki_paths::configured_path(root/"unique/client-runtime.json",runtime.at("prefix").get<string>());
    if (exeName.empty() || !fs::is_directory(game / dataName) ||
        !fs::is_directory(prefix) || access(wine.c_str(), X_OK))
      throw runtime_error("");
    const fs::path exePath = game / exeName;
    swap.plugin = game / dataName / "Plugins/Astrolabe.dll";
    swap.journal = root / "unique/official-swap.json";
    fs::path original = swap.plugin.parent_path() / "Astrolabe_orig.dll",
             wineserver = wine.parent_path() / "wineserver";
    if (access(wineserver.c_str(), X_OK))
      throw runtime_error("");
    struct LockGuard { int fd = -1; ~LockGuard() { if (fd >= 0) close(fd); } } guard;
    if (!check) {
      fs::create_directories(root / "target");
      guard.fd = open((root / "target/official-start.lock").c_str(),
                      O_CREAT | O_RDWR | O_CLOEXEC, 0600);
      if (guard.fd < 0 || flock(guard.fd, recover ? LOCK_EX : LOCK_EX | LOCK_NB))
        throw runtime_error("");
    }
    if (!recover && mizuki_paths::game_running())
      throw runtime_error("");
    if (!recover && !fs::exists(swap.journal)) {
      const auto path = fs::canonical(swap.plugin).string();
      const auto records = receipt.value("installations",J::object());
      if (records.contains(path)) receipt = J(records.at(path));
      const auto digest = sha(swap.plugin);
      if (fs::exists(game/"pkg_version") && file_digest(swap.plugin, true)==manifest_digest(game, swap.plugin)) {
        noSwap = true;
      } else {
        if (noSwap || digest!=receipt.at("installed_sha256").get<string>())
          throw runtime_error("");
        if (fs::is_symlink(original)||fs::is_symlink(swap.plugin)||
            sha(original)!=receipt.at("before_sha256").get<string>()||
            (fs::exists(game/"pkg_version")&&file_digest(original, true)!=manifest_digest(game, swap.plugin)))
          throw runtime_error("");
      }
    } else if (fs::exists(swap.journal)) noSwap=false;
    if (check) {
      if (noSwap) return 0;
      if (fs::exists(swap.journal))
        throw runtime_error("");
      if (!fs::is_regular_file(original) ||
          sha(original) != receipt.at("before_sha256").get<string>())
        throw runtime_error("");
      return 0;
    }
    for (string key :
         {"MIZUKI_MODE", "MIZUKI_DISPATCH_URL", "MIZUKI_LOG",
          "ASTRALIA_DISPATCH_URL", "DYLD_INSERT_LIBRARIES", "LD_PRELOAD"})
      unsetenv(key.c_str());
    astralia::wine::Runtime{wine, prefix}.configure();
    auto waitWine = [&]() {
      pid_t p = fork();
      if (p < 0)
        throw runtime_error("");
      if (p == 0) {
        signal(SIGINT, SIG_DFL);
        signal(SIGTERM, SIG_DFL);
        execl(wineserver.c_str(), wineserver.c_str(), "-w", nullptr);
        _exit(127);
      }
      if (waitChild(p))
        throw runtime_error("");
    };
    signal(SIGINT, ignoredSignal);
    signal(SIGTERM, ignoredSignal);
    signal(SIGHUP, ignoredSignal);
    auto launch = [&]() {
      string path = exePath.string(), windows = "Z:";
      for (char c : path)
        windows += c == '/' ? '\\' : c;
      pid_t child = fork();
      if (child < 0)
        throw runtime_error("");
      if (child == 0) {
        signal(SIGINT, SIG_DFL);
        signal(SIGTERM, SIG_DFL);
        signal(SIGHUP, SIG_DFL);
        if (chdir(game.c_str()))
          _exit(126);
        execl(wine.c_str(), wine.c_str(), "C:\\windows\\system32\\steam.exe",
              windows.c_str(), nullptr);
        _exit(127);
      }
      return child;
    };
    if (noSwap) {
      if (runtime.contains("skip_startup_https")) {
        const auto endpoint = runtime.at("skip_startup_https").get<std::string>();
        in_addr parsed{};
        if (inet_pton(AF_INET, endpoint.c_str(), &parsed) != 1)
          throw runtime_error("");
        const auto shim = root / "target/host-tools/astralia-wine-startup-network.dylib";
        if (!fs::is_regular_file(shim)) throw runtime_error("");
        setenv("ASTRALIA_SKIP_STARTUP_HTTPS", endpoint.c_str(), 1);
        setenv("DYLD_INSERT_LIBRARIES", shim.c_str(), 1);
      }
      launch();
      return 0;
    }
    if (recover || fs::exists(swap.journal)) {
      if (!fs::exists(swap.journal)) return 0;
      J state = read_json(swap.journal);
      if (state.at("plugin") != swap.plugin.string())
        throw runtime_error("");
      swap.backup = state.at("backup").get<string>();
      swap.localHash = state.at("local_sha256");
      swap.originalHash = state.at("original_sha256");
      if(state.contains("mhyp")) {
        const auto &m=state.at("mhyp");
        mhypSwap.plugin=m.at("plugin").get<string>();
        if(mhypSwap.plugin!=game/"MHYPBase.dll") throw runtime_error("");
        mhypSwap.backup=m.at("backup").get<string>();
        mhypSwap.localHash=m.at("local_sha256"); mhypSwap.originalHash=m.at("original_sha256");
        mhypSwap.journal=root/"unique/official-mhyp-unused.json";
        mhypSwap.active=true;
      }
      waitWine();
      swap.active = true;
      mhypSwap.restore();
      swap.restore();

      return 0;
    }
    if (!fs::is_regular_file(original) ||
        sha(original) != receipt.at("before_sha256").get<string>())
      throw runtime_error("");
    fs::path mhyp = game / "MHYPBase.dll";
    if (!fs::is_regular_file(mhyp))
      throw runtime_error("");
    fs::path mhypOriginal=game.parent_path()/"mhypbase.dll";

    bool mhypNeedsSwap=false;
    if(fs::exists(game/"pkg_version")) {
      string expected=manifest_digest(game, mhyp);
      if(file_digest(original, true)!=manifest_digest(game, swap.plugin))
        throw runtime_error("");

      mhypNeedsSwap=opt.count("--native-mhyp") && file_digest(mhyp, true)!=expected;
      if(mhypNeedsSwap && (!fs::is_regular_file(mhypOriginal)||file_digest(mhypOriginal, true)!=expected))
        throw runtime_error("");
    }
    swap.localHash = sha(swap.plugin);
    swap.originalHash = sha(original);
    fs::path backups = root / "unique/official-backups";
    fs::create_directories(backups);
    swap.backup = backups / (swap.localHash + ".dll");
    if (fs::exists(swap.backup)) {
      if (sha(swap.backup) != swap.localHash)
        throw runtime_error("");
    } else
      atomicCopy(swap.plugin, swap.backup);
    J state = {{"plugin", swap.plugin.string()},
               {"backup", swap.backup.string()},
               {"local_sha256", swap.localHash},
               {"original_sha256", swap.originalHash}};
    if(mhypNeedsSwap) {
      mhypSwap.plugin=mhyp; mhypSwap.localHash=sha(mhyp); mhypSwap.originalHash=sha(mhypOriginal);
      mhypSwap.backup=backups/(mhypSwap.localHash+".dll");
      mhypSwap.journal=root/"unique/official-mhyp-unused.json";
      if(!fs::exists(mhypSwap.backup)) atomicCopy(mhyp,mhypSwap.backup);
      if(sha(mhypSwap.backup)!=mhypSwap.localHash) throw runtime_error("");
      state["mhyp"]={{"plugin",mhyp.string()},{"backup",mhypSwap.backup.string()},
                     {"local_sha256",mhypSwap.localHash},{"original_sha256",mhypSwap.originalHash}};
    }
    int journal = open(swap.journal.c_str(), O_CREAT | O_EXCL | O_WRONLY, 0600);
    if (journal < 0)
      throw runtime_error("");
    string payload = state.dump(2);
    size_t off = 0;
    while (off < payload.size()) {
      auto n = write(journal, payload.data() + off, payload.size() - off);
      if (n <= 0) {
        close(journal);
        throw runtime_error("");
      }
      off += n;
    }
    if (fsync(journal)) {
      close(journal);
      throw runtime_error("");
    }
    close(journal);
    swap.active = true;
    if(mhypNeedsSwap) { mhypSwap.active=true; atomicCopy(mhypOriginal,mhyp); }
    atomicCopy(original, swap.plugin);
    int result = waitChild(launch());
    waitWine();
    mhypSwap.restore();
    swap.restore();
    return result;
  } catch (...) {
    return 2;
  }
}
#endif
