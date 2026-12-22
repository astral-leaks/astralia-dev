#pragma once
#include <algorithm>
#include <cstdint>
#include <cctype>
#include <set>
#include <cstdio>
#include <filesystem>
#include <fstream>
#include <iterator>
#include <limits>
#include <memory>
#include <stdexcept>
#include <string>
#include <string_view>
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

    static std::vector<std::uint8_t> read_file(const std::string &filename) {
        std::vector<std::uint8_t> raw;
        std::unique_ptr<std::FILE, decltype(&std::fclose)> file(std::fopen(filename.c_str(), "rb"),
                                                                &std::fclose);
        if (!file)
            throw std::runtime_error("");
        const auto length = std::filesystem::file_size(filename);
        if (length > raw.max_size())
            throw std::runtime_error("");
        raw.resize(static_cast<std::size_t>(length));
        if (!raw.empty() && std::fread(raw.data(), 1, raw.size(), file.get()) != raw.size())
            throw std::runtime_error("");
        if (std::fgetc(file.get()) != EOF || std::ferror(file.get()))
            throw std::runtime_error("");
        return raw;
    }

    explicit PeImage(const std::string &filename) : PeImage(read_file(filename)) {}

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

namespace mizuki_update {
inline std::set<std::string> exports(const mizuki_analysis::PeImage &image) {
    auto number = [&](std::uint64_t at, unsigned width) {
        if (at > image.mapped.size() || width > image.mapped.size() - at)
            throw std::runtime_error("");
        std::uint64_t value = 0;
        for (unsigned i = 0; i < width; ++i)
            value |= std::uint64_t(image.mapped[at + i]) << (8 * i);
        return value;
    };
    const auto pe = image.le(0x3c, 4), directory = image.le(pe + 24 + 112, 4);
    if (!directory)
        return {};
    const auto count = number(directory + 24, 4), names = number(directory + 32, 4);
    if (count > 16384)
        throw std::runtime_error("");
    std::set<std::string> result;
    for (std::uint64_t i = 0; i < count; ++i) {
        auto at = number(names + 4 * i, 4);
        std::string name;
        for (unsigned n = 0; n < 1024; ++n) {
            const auto c = number(at++, 1);
            if (!c)
                break;
            if (n == 1023)
                throw std::runtime_error("");
            name += char(c);
        }
        if (name.empty() || !result.insert(name).second)
            throw std::runtime_error("");
    }
    return result;
}
inline std::string proxy_exports(const std::set<std::string> &names) {
    if (names.empty())
        throw std::runtime_error("");
    std::string text;
    for (const auto &name : names) {
        if (!std::isalpha(static_cast<unsigned char>(name[0])) && name[0] != '_')
            throw std::runtime_error("");
        for (unsigned char c : name)
            if (!std::isalnum(c) && c != '_')
                throw std::runtime_error("");
        text += name + "\n";
    }
    return text;
}
}

#ifndef ASTRALIA_METADATA_ONLY
#include <cstdlib>
#include <functional>
#include <sstream>
#include <map>
#include <chrono>
#include <csignal>
#include <iomanip>
#include <system_error>
#include <thread>
#ifdef _WIN32
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <tlhelp32.h>
#include <bcrypt.h>
#include <process.h>
#include <io.h>
#undef interface
#undef small
#else
#include <unistd.h>
#include <sys/wait.h>
#endif

namespace astralia::build {
namespace fs = std::filesystem;
inline const std::string &path_for(const std::string &key) {
    static const auto paths = [] {
        std::map<std::string, std::string> values;
#ifdef _WIN32
        const auto *file = _wgetenv(L"ASTRALIA_LAYOUT");
#else
        const auto *file = std::getenv("ASTRALIA_LAYOUT");
#endif
        const fs::path layout = file && *file ? fs::path(file) :
            fs::is_regular_file("commands/astralia.paths") ? fs::path("commands/astralia.paths") : fs::path("astralia.paths");
        std::ifstream input(layout);
        for (std::string line; std::getline(input, line);) {
            if (!line.empty() && line.back() == '\r')
                line.pop_back();
            const auto pos = line.find('=');
            if (pos == std::string::npos)
                continue;
            auto value = line.substr(pos + 1);
            const fs::path path = fs::path(value);
            if (value.empty() || path.has_root_path() || std::find(path.begin(), path.end(), "..") != path.end())
                throw std::runtime_error("");
            values.emplace(line.substr(0, pos), value);
        }
        return values;
    }();
    return paths.at(key);
}
inline std::string program(std::string name) {
#ifdef _WIN32
    if (fs::path(name).extension() != ".exe")
        name += ".exe";
#endif
    return name;
}
inline fs::path temporary(const fs::path &parent, const std::string &prefix) {
    fs::create_directories(parent);
    auto id = std::chrono::steady_clock::now().time_since_epoch().count();
    for (int i = 0; i < 100; ++i) {
        auto dir = parent / (prefix + std::to_string(id + i));
        if (fs::create_directory(dir))
            return dir;
    }
    throw std::runtime_error("");
}
inline volatile std::sig_atomic_t interrupted = 0;
#ifdef _WIN32
struct Handle {
    HANDLE value;
    explicit Handle(HANDLE value = nullptr) : value(value) {}
    Handle(const Handle &) = delete;
    ~Handle() {
        if (value && value != INVALID_HANDLE_VALUE)
            CloseHandle(value);
    }
};
inline std::wstring quote(const std::wstring &s) {
    std::wstring result = L"\"";
    size_t slashes = 0;
    for (auto c : s) {
        if (c == L'\\') {
            ++slashes;
            continue;
        }
        bool special = c == L'"';
        result.append(special ? slashes * 2 + 1 : slashes, L'\\');
        slashes = 0;
        result += c;
    }
    result.append(slashes * 2, L'\\');
    return result + L'"';
}
#endif
inline int launch(const fs::path &cwd, const std::vector<std::string> &args,
                  const std::map<std::string, std::string> &env, const fs::path &log = {}) {
    if (args.empty())
        return 2;
#ifdef _WIN32
    std::wstring command;
    for (const auto &arg : args) {
        if (!command.empty())
            command += L' ';
        command += quote(fs::path(arg).wstring());
    }
    auto less = [](const std::wstring &a, const std::wstring &b) { return _wcsicmp(a.c_str(), b.c_str()) < 0; };
    std::map<std::wstring, std::wstring, decltype(less)> vars(less);
    auto block = GetEnvironmentStringsW();
    if (!block)
        return 1;
    for (auto p = block; *p; p += wcslen(p) + 1) {
        std::wstring s(p);
        auto pos = s.find(L'=', 1);
        if (pos != s.npos)
            vars[s.substr(0, pos)] = s.substr(pos + 1);
    }
    FreeEnvironmentStringsW(block);
    for (const auto &[k, v] : env)
        vars[fs::path(k).wstring()] = fs::path(v).wstring();
    std::wstring environment;
    for (const auto &[k, v] : vars) {
        environment += k + L"=" + v;
        environment += L'\0';
    }
    environment += L'\0';
    STARTUPINFOW startup{};
    startup.cb = sizeof(startup);
    PROCESS_INFORMATION process{};
    SECURITY_ATTRIBUTES sa{sizeof(sa), nullptr, TRUE};
    Handle output;
    if (!log.empty()) {
        const bool discard = log == L"NUL";
        output.value = CreateFileW(log.c_str(), discard ? GENERIC_WRITE : FILE_APPEND_DATA,
                                   FILE_SHARE_READ | FILE_SHARE_WRITE, &sa, discard ? OPEN_EXISTING : OPEN_ALWAYS,
                                   FILE_ATTRIBUTE_NORMAL, nullptr);
        if (output.value == INVALID_HANDLE_VALUE)
            return 1;
        startup.dwFlags = STARTF_USESTDHANDLES;
        startup.hStdOutput = startup.hStdError = output.value;
        startup.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
    }
    Handle job(CreateJobObjectW(nullptr, nullptr));
    if (!job.value || !CreateProcessW(nullptr, command.data(), nullptr, nullptr, TRUE,
                                      CREATE_UNICODE_ENVIRONMENT | CREATE_SUSPENDED, environment.data(),
                                      cwd.c_str(), &startup, &process))
        return 127;
    Handle child(process.hProcess), thread(process.hThread);
    if (!AssignProcessToJobObject(job.value, child.value) || ResumeThread(thread.value) == DWORD(-1)) {
        TerminateProcess(child.value, 1);
        return 1;
    }
    while (WaitForSingleObject(child.value, 100) == WAIT_TIMEOUT) {
        if (interrupted) {
            TerminateJobObject(job.value, 130);
            WaitForSingleObject(child.value, INFINITE);
            return 130;
        }
    }
    DWORD result{};
    return GetExitCodeProcess(child.value, &result) ? int(result) : 1;
#else
    auto pid = fork();
    if (pid < 0)
        return 1;
    if (!pid) {
        if (chdir(cwd.c_str()))
            _exit(127);
        if (!log.empty()) {
            if (log != "/dev/null") setpgid(0, 0);
            if (!std::freopen(log.c_str(), "ab", stdout) || dup2(STDOUT_FILENO, STDERR_FILENO) < 0)
                _exit(127);
        }
        for (const auto &[k, v] : env)
            setenv(k.c_str(), v.c_str(), 1);
        std::vector<char *> argv;
        for (const auto &a : args)
            argv.push_back(const_cast<char *>(a.c_str()));
        argv.push_back(nullptr);
        execvp(argv[0], argv.data());
        _exit(127);
    }
    int status = 0, stopping = 0;
    for (;;) {
        auto result = waitpid(pid, &status, log.empty() ? 0 : WNOHANG);
        if (result == pid)
            break;
        if (result < 0 && errno != EINTR)
            return 1;
        if (!log.empty() && log != "/dev/null" && interrupted)
            kill(-pid, ++stopping > 20 ? SIGKILL : SIGTERM);
        std::this_thread::sleep_for(std::chrono::milliseconds(100));
    }
    return WIFEXITED(status) ? WEXITSTATUS(status) : 1;
#endif
}
}
using astralia::build::path_for;
using astralia::build::program;

namespace mizuki_paths {
namespace fs = std::filesystem;

#ifndef _WIN32
inline bool game_running() {
    FILE *stream = ::popen("/bin/ps -axo comm=", "r");
    if (!stream)
        throw std::runtime_error("");
    char row[4096];
    bool active = false;
    while (std::fgets(row, sizeof row, stream)) {
        const std::string process(row);
        if (process.find("GenshinImpact.exe") != std::string::npos ||
            process.find("YuanShen.exe") != std::string::npos)
            active = true;
    }
    if (::pclose(stream))
        throw std::runtime_error("");
    return active;
}
#else
inline bool game_running() {
    astralia::build::Handle snapshot(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0));
    PROCESSENTRY32W row{};
    row.dwSize = sizeof(row);
    if (!Process32FirstW(snapshot.value, &row))
        throw std::runtime_error("");
    do {
        if (!_wcsicmp(row.szExeFile, L"GenshinImpact.exe") || !_wcsicmp(row.szExeFile, L"YuanShen.exe"))
            return true;
    } while (Process32NextW(snapshot.value, &row));
    if (GetLastError() != ERROR_NO_MORE_FILES)
        throw std::runtime_error("");
    return false;
}
#endif

inline std::vector<fs::path> installed_clients(const fs::path &game) {
    std::vector<fs::path> result;
    for (const auto *name : {"GenshinImpact", "YuanShen"}) {
        const auto exe = game / (std::string(name) + ".exe");
        if (fs::is_regular_file(exe) && fs::is_directory(game / (std::string(name) + "_Data")))
            result.push_back(exe);
    }
    return result;
}

inline fs::path client_executable(const fs::path &game, const fs::path &deployed = {}) {
    const auto candidates = installed_clients(game);
    if (candidates.size() == 1)
        return candidates.front();
    if (candidates.empty())
        throw std::runtime_error("");
    for (const auto &exe : candidates) {
        std::error_code error;
        if (!deployed.empty() && fs::equivalent(exe, deployed, error))
            return exe;
    }
    throw std::runtime_error("");
}

inline fs::path launch_directory(const fs::path &root, const fs::path &exe) {
    const auto id = std::hash<std::string>{}(fs::canonical(exe.parent_path()).string());
    return root / (path_for("output") + "/launches") / (exe.stem().string() + "-" + std::to_string(id));
}

inline fs::path executable_path(const fs::path &program) {
    std::error_code error;
    if (fs::is_regular_file(program, error))
        return fs::canonical(program);
#ifdef _WIN32
    if (!program.has_extension()) {
        const auto exe = executable_path(fs::path(program).concat(L".exe"));
        if (!exe.empty())
            return exe;
    }
#endif
    if (program.has_parent_path())
        return {};
    const auto *path = std::getenv("PATH");
    std::istringstream entries(path ? path : "");
#ifdef _WIN32
    constexpr char separator = ';';
#else
    constexpr char separator = ':';
#endif
    for (std::string entry; std::getline(entries, entry, separator);) {
        if (entry.empty())
            continue;
#ifdef _WIN32
        if (entry.size() >= 2 && entry.front() == '"' && entry.back() == '"')
            entry = entry.substr(1, entry.size() - 2);
#endif
        const auto candidate = fs::path(entry) / program;
        if (fs::is_regular_file(candidate, error))
            return fs::canonical(candidate);
    }
    return {};
}

inline fs::path find_root(fs::path directory, const fs::path &marker) {
    for (; !directory.empty(); directory = directory.parent_path()) {
        if (fs::is_regular_file(directory / marker))
            return directory;
        if (directory == directory.root_path())
            break;
    }
    return {};
}

inline fs::path configured_path(const fs::path &config, const fs::path &value) {
    if (value.empty() || value.is_absolute())
        return value;
    return (config.parent_path() / value).lexically_normal();
}
}

namespace astralia::build {
inline std::map<std::string, long long> serverInputs(const std::filesystem::path &root) {
    namespace fs = std::filesystem;
    std::map<std::string, long long> inputs;
    const auto add = [&](const fs::path &path) {
        if (fs::is_regular_file(path))
            inputs.emplace(path.lexically_relative(root).generic_string(),
                           fs::last_write_time(path).time_since_epoch().count());
    };
    for (const auto &name :
         {(path_for("serverSource") + "/Cargo.toml"), (path_for("serverSource") + "/Cargo.lock"),
          (path_for("serverSource") + "/rust-toolchain.toml"), (path_for("cargoConfig") + "/config.toml"),
          (path_for("cargoConfig") + "/config"), (path_for("driver") + "/astralia_build.hpp")})
        add(root / name);
    for (const auto &crate : fs::directory_iterator(root / path_for("serverSource"))) {
        if (!fs::is_regular_file(crate.path() / "Cargo.toml"))
            continue;
        add(crate.path() / "Cargo.toml");
        add(crate.path() / "build.rs");
        if (fs::is_directory(crate.path() / "src"))
            for (const auto &file : fs::recursive_directory_iterator(crate.path() / "src"))
                if (file.path().filename() != ".DS_Store")
                    add(file.path());
    }
    const auto lua = root / path_for("profiles") / "lua";
    if (fs::is_directory(lua))
        for (const auto& file : fs::directory_iterator(lua))
            if (file.path().extension() == ".luac")
                add(file.path());
    return inputs;
}

class ServerBuild {
    std::filesystem::path work_;

  public:
    explicit ServerBuild(const std::filesystem::path &root, bool dry_run = false) {
        if (dry_run)
            return;
        work_ = temporary(root / path_for("output"), ".server-build-");
    }
    ServerBuild(const ServerBuild &) = delete;
    ServerBuild &operator=(const ServerBuild &) = delete;
    ~ServerBuild() {
        if (work_.empty())
            return;
        std::error_code ec;
        std::filesystem::remove_all(work_, ec);
    }
    std::map<std::string, std::string> environment() const {
        return {{"CARGO_BUILD_BUILD_DIR", work_.empty() ? "<tmp>" : work_.string()},
                {"CARGO_INCREMENTAL", "0"},
                {"RUSTC_WRAPPER", ""},
                {"RUSTC_WORKSPACE_WRAPPER", ""},
                {"CCACHE_DISABLE", "1"}};
    }
};
}

#ifndef _WIN32
namespace astralia::wine {
namespace fs = std::filesystem;

struct Runtime {
    fs::path wine, prefix;
    void configure() const {
        setenv("WINEPREFIX", prefix.c_str(), 1);
        setenv("WINELOADER", wine.c_str(), 1);
        setenv("WINESERVER", (wine.parent_path() / "wineserver").c_str(), 1);
        setenv("WINEDLLOVERRIDES", "", 1);
        setenv("WINEDEBUG", "-all", 1);
        setenv("WINEESYNC", "1", 1);
        setenv("WINEMSYNC", "0", 1);
        setenv("WINE_ENABLE_TIMEOUT_FIX", "1", 1);
    }
};

}

#endif
namespace mizuki_layout {
namespace fs = std::filesystem;

inline fs::path live_root(const fs::path &project) {
    return project / (path_for("config") + "/runtime/mizuki/live");
}

inline fs::path feature_state(const fs::path &project, const std::string &feature) {
    if (feature == "screen")
        return project / (path_for("config") + "/runtime/mizuki/deployed") / feature;
    return live_root(project) / feature / "private";
}

inline void prepare_live_layout(const fs::path &project) {
    for (const char *feature : {"menu", "mouse teleport", "screen"})
        fs::create_directories(feature_state(project, feature));
}
}

#if defined(ASTRALIA_MIZUKI_UPDATE) || defined(ASTRALIA_OFFICIAL_START)

#include <fcntl.h>
#include <iostream>
#include <nlohmann/json.hpp>
#ifndef _WIN32
#include <openssl/evp.h>
#include <sys/file.h>
#ifdef __APPLE__
#include <sys/clonefile.h>
#endif
#endif
namespace mizuki_update {
namespace fs = std::filesystem;
using Json = nlohmann::json;
using astralia::build::interrupted;
inline void interrupt(int) { interrupted = 1; }
struct Cancelled : std::runtime_error {
    Cancelled() : std::runtime_error("") {}
};
inline void check_cancelled() {
    if (interrupted)
        throw Cancelled();
}
#ifdef _WIN32
inline std::string file_digest(const fs::path &path, bool md5 = false) {
    std::ifstream in(path, std::ios::binary);
    struct Digest {
        BCRYPT_ALG_HANDLE provider{};
        BCRYPT_HASH_HANDLE hash{};
        ~Digest() {
            if (hash)
                BCryptDestroyHash(hash);
            if (provider)
                BCryptCloseAlgorithmProvider(provider, 0);
        }
    } d;
    if (!in ||
        BCryptOpenAlgorithmProvider(&d.provider, md5 ? BCRYPT_MD5_ALGORITHM : BCRYPT_SHA256_ALGORITHM, nullptr,
                                    0) ||
        BCryptCreateHash(d.provider, &d.hash, nullptr, 0, nullptr, 0, 0))
        throw std::runtime_error("");
    std::vector<unsigned char> data(1024 * 1024);
    while (in) {
        in.read(reinterpret_cast<char *>(data.data()), data.size());
        if (in.gcount() && BCryptHashData(d.hash, data.data(), ULONG(in.gcount()), 0))
            throw std::runtime_error("");
    }
    const unsigned size = md5 ? 16 : 32;
    if (!in.eof() || BCryptFinishHash(d.hash, data.data(), size, 0))
        throw std::runtime_error("");
    std::ostringstream result;
    for (unsigned i = 0; i < size; ++i)
        result << std::hex << std::setw(2) << std::setfill('0') << unsigned(data[i]);
    return result.str();
}
#else
inline std::string file_digest(const fs::path &path, bool md5 = false) {
    const auto *algorithm = md5 ? EVP_md5() : EVP_sha256();
    std::ifstream in(path, std::ios::binary);
    if (!in)
        throw std::runtime_error("");
    auto *ctx = EVP_MD_CTX_new();
    if (!ctx)
        throw std::runtime_error("");
    std::vector<char> buffer(1024 * 1024);
    unsigned char bytes[EVP_MAX_MD_SIZE];
    unsigned size = 0;
    bool ok = EVP_DigestInit_ex(ctx, algorithm, nullptr) == 1;
    while (ok && in) {
        in.read(buffer.data(), buffer.size());
        if (in.gcount())
            ok = EVP_DigestUpdate(ctx, buffer.data(), static_cast<std::size_t>(in.gcount())) == 1;
    }
    ok = ok && in.eof() && EVP_DigestFinal_ex(ctx, bytes, &size) == 1;
    EVP_MD_CTX_free(ctx);
    if (!ok)
        throw std::runtime_error("");
    std::ostringstream text;
    for (unsigned i = 0; i < size; ++i)
        text << std::hex << std::setw(2) << std::setfill('0') << unsigned(bytes[i]);
    return text.str();
}
#endif
inline std::string hash(const fs::path &path) { return file_digest(path); }
inline Json read_json(const fs::path &path) {
    std::ifstream in(path);
    if (!in)
        throw std::runtime_error("");
    return Json::parse(in);
}
inline std::string manifest_digest(const fs::path &game, const fs::path &target) {
    auto normalize = [](std::string text) {
        for (char &c : text)
            c = c == '\\' ? '/' : char(std::tolower(static_cast<unsigned char>(c)));
        return text;
    };
    const auto name = normalize(target.lexically_relative(game).generic_string());
    std::ifstream input(game / "pkg_version");
    if (!input)
        throw std::runtime_error("");
    std::string line, result;
    while (std::getline(input, line)) {
        if (line.find("remoteName") == std::string::npos)
            continue;
        const auto row = Json::parse(line);
        if (normalize(row.at("remoteName")) != name)
            continue;
        if (!result.empty())
            throw std::runtime_error("");
        result = normalize(row.at("md5"));
    }
    if (!input.eof() || result.size() != 32)
        throw std::runtime_error("");
    return result;
}

#ifdef ASTRALIA_MIZUKI_UPDATE
inline void atomic_text(const fs::path &path, const std::string &text) {
    fs::create_directories(path.parent_path());
    const auto temp = path.string() + ".tmp-" + std::to_string(getpid());
    {
        std::ofstream out(temp, std::ios::binary);
        if (!out || !(out << text))
            throw std::runtime_error("");
        out.flush();
        if (!out)
            throw std::runtime_error("");
    }
    fs::rename(temp, path);
}
inline void atomic_json(const fs::path &path, const Json &j) { atomic_text(path, j.dump(2) + "\n"); }
inline void snapshot_file(const fs::path &from, const fs::path &to) {
#ifdef __APPLE__
    if (::clonefile(from.c_str(), to.c_str(), 0) == 0)
        return;
#endif
    fs::copy_file(from, to);
}
inline void atomic_copy(const fs::path &from, const fs::path &to) {
    fs::create_directories(to.parent_path());
    const auto temp = to.string() + ".mizuki-tmp";
    fs::remove(temp);
    snapshot_file(fs::canonical(from), temp);
#ifdef _WIN32
    {
        astralia::build::Handle file(
            CreateFileW(fs::path(temp).c_str(), GENERIC_WRITE, 0, nullptr, OPEN_EXISTING, 0, nullptr));
        if (!FlushFileBuffers(file.value))
            throw std::runtime_error("");
    }
#else
    const int fd = ::open(temp.c_str(), O_RDONLY);
    if (fd < 0)
        throw std::runtime_error("");
    const bool synced = fsync(fd) == 0;
    close(fd);
    if (!synced) {
        fs::remove(temp);
        throw std::runtime_error("");
    }
#endif
    if (fs::exists(to))
        fs::permissions(temp, fs::status(to).permissions());
    fs::rename(temp, to);
}
struct Lock {
#ifdef _WIN32
    astralia::build::Handle handle;
    explicit Lock(const fs::path &path) {
        fs::create_directories(path.parent_path());
        handle.value = CreateFileW(path.c_str(), GENERIC_READ | GENERIC_WRITE, 0, nullptr, OPEN_ALWAYS, 0, nullptr);
        if (handle.value == INVALID_HANDLE_VALUE)
            throw std::runtime_error("");
    }
#else
    int fd = -1;
    explicit Lock(const fs::path &path) {
        fs::create_directories(path.parent_path());
        fd = ::open(path.c_str(), O_CREAT | O_RDWR, 0600);
        if (fd < 0 || flock(fd, LOCK_EX | LOCK_NB)) {
            if (fd >= 0)
                close(fd);
            fd = -1;
            throw std::runtime_error("");
        }
    }
    ~Lock() {
        if (fd >= 0) {
            flock(fd, LOCK_UN);
            close(fd);
        }
    }
#endif
};
struct Monitor {
    fs::path directory;
    Json state;
    explicit Monitor(fs::path dir, unsigned count) : directory(std::move(dir)) {
        state = {{"schema", "mizuki.update-progress/1"},
                 {"status", "running"},
                 {"phases", Json::array()},
                 {"game_ui_operated", false}};
        for (unsigned i = 0; i < count; ++i)
            state["phases"].push_back({{"status", "pending"}});
        save();
    }
    void save() { atomic_json(directory / "progress.json", state); }
    void begin(unsigned index) {
        check_cancelled();
        state["active_phase"] = index;
        state["phases"].at(index)["status"] = "running";
        save();
    }
    void done(unsigned index) {
        state["phases"].at(index)["status"] = "passed";
        save();
    }
    void finish(const std::string &status) {
        state["status"] = status;
        if (state.contains("active_phase")) {
            auto &phase = state["phases"].at(state.at("active_phase").get<unsigned>());
            if (phase["status"] == "running")
                phase["status"] = status;
        }
        save();
    }
};
inline int run(const std::vector<std::string> &args, const fs::path &cwd, const fs::path &log, Monitor * = nullptr,
               const std::map<std::string, std::string> &overrides = {}) {
    check_cancelled();
    fs::create_directories(log.parent_path());
    int status = astralia::build::launch(cwd, args, overrides, log);
    check_cancelled();
    return status;
}
inline void require_run(const std::vector<std::string> &args, const fs::path &cwd, const fs::path &log,
                        Monitor &monitor, const std::map<std::string, std::string> &env = {}) {
    if (run(args, cwd, log, &monitor, env) != 0)
        throw std::runtime_error("");
}
struct Transaction {
    fs::path directory;
    Json journal;
    explicit Transaction(fs::path dir)
        : directory(std::move(dir)),
          journal{{"schema", "mizuki.update-journal/2"}, {"status", "prepared"}, {"files", Json::array()}} {}
    void add(const fs::path &from, const fs::path &to) {
        if (fs::is_symlink(to))
            throw std::runtime_error("");
        if (!fs::is_regular_file(from))
            throw std::runtime_error("");
        for (const auto &r : journal["files"])
            if (r["target"] == to.string())
                throw std::runtime_error("");
        const bool exists = fs::exists(to);
        if (exists && !fs::is_regular_file(to))
            throw std::runtime_error("");
        const auto old_hash = exists ? hash(to) : "";
        const auto new_hash = hash(from);
        if (old_hash == new_hash)
            return;
        journal["files"].push_back({{"source", fs::absolute(from).string()},
                                    {"target", fs::absolute(to).string()},
                                    {"old_sha256", old_hash},
                                    {"new_sha256", new_hash}});
        atomic_json(directory / "journal.json", journal);
    }
    void redirect(const fs::path &link, const fs::path &previous, const fs::path &next, const std::string &digest) {
        if (!fs::is_symlink(link) || fs::read_symlink(link) != previous)
            throw std::runtime_error("");
        journal["files"].push_back({{"target", fs::absolute(link).string()},
                                    {"old_link", previous.string()},
                                    {"new_link", next.string()},
                                    {"new_sha256", digest}});
        atomic_json(directory / "journal.json", journal);
    }
    void rollback() {
        bool failed = false;
        for (auto i = journal["files"].rbegin(); i != journal["files"].rend(); ++i) {
            auto &r = *i;
            const fs::path target = r["target"].get<std::string>();
            if (!r["applied"].get<bool>())
                continue;
            try {
                if (fs::exists(target) && hash(target) != r["new_sha256"].get<std::string>() &&
                    hash(target) != r["old_sha256"].get<std::string>())
                    throw std::runtime_error("");
                if (r["existed"].get<bool>()) {
                    const fs::path backup = r["backup"].get<std::string>();
                    if (hash(backup) != r["old_sha256"].get<std::string>())
                        throw std::runtime_error("");
                    atomic_copy(backup, target);
                } else if (fs::exists(target))
                    fs::remove(target);
                r["applied"] = false;
            } catch (const std::exception &) {
                failed = true;
            }
        }
        journal["status"] = !failed ? "rolled_back" : "recovery_required";
        atomic_json(directory / "journal.json", journal);
        if (failed)
            throw std::runtime_error("");
    }
    void commit(const std::function<void(unsigned)> &after = {}) {
        const auto current_hash = [](const fs::path &path) {
            if (fs::is_symlink(path))
                throw std::runtime_error("");
            return fs::exists(path) ? hash(path) : std::string{};
        };
        const auto redirect_link = [](const Json &entry, const fs::path &link, bool apply) {
            const fs::path next = entry.at("new_link").get<std::string>();
            const auto current = fs::read_symlink(link);
            if (current != next && current.string() != entry.at("old_link").get<std::string>())
                throw std::runtime_error("");
            if (!apply)
                return;
            if (fs::is_symlink(next) || hash(next) != entry.at("new_sha256").get<std::string>())
                throw std::runtime_error("");
            if (current == next)
                return;
            const auto temp = link.string() + ".redirect-" + std::to_string(getpid());
            fs::create_symlink(next, temp);
            try {
                fs::rename(temp, link);
            } catch (...) {
                fs::remove(temp);
                throw;
            }
        };
        const auto validate = [](const Json &entry, const fs::path &target, const std::string &current) {
            if (current != entry.at("old_sha256").get<std::string>() &&
                current != entry.at("new_sha256").get<std::string>())
                throw std::runtime_error("");
            if (current != entry.at("new_sha256").get<std::string>()) {
                const fs::path source = entry.at("source").get<std::string>();
                if (hash(source) != entry.at("new_sha256").get<std::string>())
                    throw std::runtime_error("");
            }
        };
        for (const auto &entry : journal["files"]) {
            const fs::path target = entry.at("target").get<std::string>();
            if (entry.contains("new_link"))
                redirect_link(entry, target, false);
            else
                validate(entry, target, current_hash(target));
        }
        journal["status"] = "applying";
        atomic_json(directory / "journal.json", journal);
        unsigned index = 0;
        for (const auto &entry : journal["files"]) {
            check_cancelled();
            const fs::path target = entry.at("target").get<std::string>();
            if (entry.contains("new_link")) {
                redirect_link(entry, target, true);
                continue;
            }
            const auto current = current_hash(target);
            validate(entry, target, current);
            if (current == entry.at("new_sha256").get<std::string>())
                continue;
            atomic_copy(entry.at("source").get<std::string>(), target);
            if (hash(target) != entry.at("new_sha256").get<std::string>())
                throw std::runtime_error("");
            if (after)
                after(++index);
        }
        journal["status"] = "complete";
        atomic_json(directory / "journal.json", journal);
    }
};

inline fs::path select_executable(const fs::path &requested, const fs::path &configured, const Json &identity,
                                  const fs::path &deployed = {}) {
    const fs::path recorded = identity.value("executable_path", std::string{});
    const auto expected = identity.value("executable_sha256", std::string{});
    if (!requested.empty() && !fs::is_directory(requested))
        return requested;
    const fs::path game = requested.empty() ? configured : requested;
    if (requested.empty() && !recorded.empty() && fs::is_regular_file(recorded) &&
        fs::is_directory(recorded.parent_path() / (recorded.stem().string() + "_Data")) && !expected.empty() &&
        hash(recorded) == expected)
        return recorded;
    if (!fs::is_directory(game))
        return {};
    if (expected.empty()) {
        if (mizuki_paths::installed_clients(game).empty())
            return {};
        return mizuki_paths::client_executable(game, deployed);
    }
    fs::path match;
    for (const auto &exe : mizuki_paths::installed_clients(game)) {
        if (hash(exe) != expected)
            continue;
        if (!match.empty())
            throw std::runtime_error("");
        match = exe;
    }
    return match;
}

inline fs::path normalize_dump_input(const fs::path &selected) {
    if (fs::is_directory(selected)) {
        for (const auto &p : {selected / "metadata/dump.cs", selected / "dump.cs"})
            if (fs::is_regular_file(p))
                return fs::canonical(p);
        throw std::runtime_error("");
    }
    if (selected.extension() == ".json") {
        const auto adjacent = selected.parent_path() / "dump.cs";
        if (fs::is_regular_file(adjacent))
            return fs::canonical(adjacent);
        if (selected.filename() == "session.private.json")
            return normalize_dump_input(selected.parent_path());
        throw std::runtime_error("");
    }
    return fs::canonical(selected);
}
inline Json capture_identity(const fs::path &dump) {
    const auto receipt = dump.parent_path() / "receipt.json";
    if (fs::is_regular_file(receipt)) {
        const auto document = read_json(receipt);
        if (document.value("schema", std::string{}) == "rozelle.metadata-render/1") {
            if (!document.value("full_dump_complete", false) ||
                !document.value("artifact_consistency_passed", false))
                throw std::runtime_error("");
            const auto &executable = document.at("source_manifest").at("executable");
            const auto &artifact = document.at("artifact_manifest").at(dump.filename().string());
            return {{"executable_path", executable.at("path").get<std::string>()},
                    {"executable_sha256", executable.at("sha256").get<std::string>()},
                    {"dump_sha256", artifact.at("sha256").get<std::string>()}};
        }
    }
    for (auto directory = dump.parent_path(); !directory.empty();) {
        const auto session = directory / "session.private.json";
        if (fs::is_regular_file(session)) {
            auto document = read_json(session);
            const auto schema = document.value("schema", std::string{});
            if ((schema != "alpha-re.session/1" && schema != "rozelle.session/1") || !document.contains("identity"))
                throw std::runtime_error("");
            return document.at("identity");
        }
        auto parent = directory.parent_path();
        if (parent == directory)
            break;
        directory = parent;
    }
    return Json::object();
}
inline void verify_capture_identity(const Json &identity, const std::string &executable_hash,
                                    const std::string &dump_hash) {
    if (!identity.empty() && identity.at("executable_sha256").get<std::string>() != executable_hash)
        throw std::runtime_error("");
    if (identity.contains("dump_sha256") && identity.at("dump_sha256").get<std::string>() != dump_hash)
        throw std::runtime_error("");
}

inline void copy_update_sources(const fs::path &root, const fs::path &stage, const fs::path &subtree,
                                const std::set<fs::path> &outputs, std::map<fs::path, std::string> &source_hashes) {
    for (auto entry = fs::recursive_directory_iterator(root / subtree); entry != fs::recursive_directory_iterator();
         ++entry) {
        if (entry->is_symlink())
            continue;
        const auto path = entry->path();
        const auto name = path.filename().string();
        if (entry->is_directory()) {
            if (name.rfind("build", 0) == 0 || name.rfind("target-", 0) == 0 || name == "target" ||
                name == "private" || name == "evidence" || name == ".git" || name == "mizuki-dev")
                entry.disable_recursion_pending();
            continue;
        }
        if (!entry->is_regular_file())
            continue;
        const auto extension = path.extension();
        if (name == "dump.cs" || extension == ".dll" || extension == ".exe" || extension == ".dylib" ||
            extension == ".a" || extension == ".o")
            continue;
        const auto relative = path.lexically_relative(root);
        source_hashes[relative] = hash(path);
        const auto destination = stage / relative;
        fs::create_directories(destination.parent_path());
        if (!outputs.count(relative))
            snapshot_file(path, destination);
    }
}

inline fs::path mizuki_storage(const fs::path &root) { return root / (path_for("config") + "/runtime/mizuki"); }

inline bool needs_update_recovery(const fs::path &directory) {
    const auto journal = directory / "transaction/journal.json";
    if (!fs::exists(journal))
        return false;
    const auto status = read_json(journal).at("status").get<std::string>();
    return status == "applying" || status == "recovery_required" || status == "awaiting_exit";
}

inline void clean_update_scratch(const fs::path &directory) {
    if (needs_update_recovery(directory))
        return;
    for (const auto *folder : {"workspace", "build", "input"})
        fs::remove_all(directory / folder);
    fs::remove(directory / "original.dll");
    fs::remove_all(directory / "transaction");
}

inline void prune_update_runs(const fs::path &updates, fs::path keep = {}) {
    if (!fs::is_directory(updates))
        return;
    std::vector<fs::path> runs;
    for (const auto &entry : fs::directory_iterator(updates)) {
        const auto name = entry.path().filename().string();
        if (!entry.is_directory() || entry.is_symlink() || entry.path() == keep || name.empty() ||
            name.find_first_not_of("0123456789") != std::string::npos)
            continue;
        if (!needs_update_recovery(entry.path()))
            runs.push_back(entry.path());
    }
    for (const auto &run : runs)
        if (run != keep)
            fs::remove_all(run);
}

struct UpdateScratch {
    fs::path directory;
    ~UpdateScratch() {
        try {
            clean_update_scratch(directory);
        } catch (const std::exception &error) {
        }
    }
};

struct ClientDeployment {
    fs::path target, backup, original;
    std::string installed_sha, original_sha, backup_sha;
    void inspect(const fs::path &exe, const Json &receipt) {
        const auto game = exe.parent_path();
        target = game / (exe.stem().string() + "_Data") / "Plugins/Astrolabe.dll";
        backup = target.parent_path() / "Astrolabe_orig.dll";
        if (fs::is_symlink(target) || fs::is_symlink(backup) || !fs::is_regular_file(target) ||
            fs::canonical(target) != fs::canonical(game) / target.lexically_relative(game))
            throw std::runtime_error("");
        const auto expected = manifest_digest(game, target);
        installed_sha = hash(target);
        backup_sha = fs::exists(backup) ? hash(backup) : std::string{};
        const auto previous = receipt.value("installations", Json::object()).value(target.string(), Json::object());
        const bool same = receipt.value("target", std::string{}) == target.string();
        const auto known = [&](const char *key, const std::string &digest) {
            return !digest.empty() && ((same && receipt.value(key, std::string{}) == digest) ||
                                       previous.value(key, std::string{}) == digest);
        };
        if (file_digest(target, true) == expected) {
            original = target;
            if (!backup_sha.empty() && backup_sha != installed_sha && !known("before_sha256", backup_sha))
                throw std::runtime_error("");
        } else {
            if (!known("installed_sha256", installed_sha) || !known("before_sha256", backup_sha) ||
                file_digest(backup, true) != expected)
                throw std::runtime_error("");
            original = backup;
        }
        original_sha = hash(original);
    }
    void plan(Transaction &transaction, const fs::path &artifact, const fs::path &staged,
              const fs::path &history) const {
        if (fs::is_symlink(target) || fs::is_symlink(backup) || hash(target) != installed_sha ||
            (fs::exists(backup) ? hash(backup) : std::string{}) != backup_sha)
            throw std::runtime_error("");
        if (original == target) {
            if (!backup_sha.empty() && backup_sha != original_sha) {
                const auto saved = history / (backup_sha + ".dll");
                if (fs::exists(saved) && hash(saved) != backup_sha)
                    throw std::runtime_error("");
                transaction.add(backup, saved);
            }
            transaction.add(target, backup);
        }
        const auto link = staged.parent_path() / backup.filename();
        if (fs::is_symlink(link)) {
            if (fs::read_symlink(link) != backup)
                transaction.redirect(link, target, backup, original_sha);
        } else if (fs::exists(staged) || fs::exists(link)) {
            throw std::runtime_error("");
        }
        if (fs::exists(staged)) {
            if (fs::is_symlink(staged.parent_path()) || fs::is_symlink(staged.parent_path().parent_path()) ||
                fs::is_symlink(staged.parent_path().parent_path().parent_path()) || fs::equivalent(staged, target))
                throw std::runtime_error("");
            transaction.add(artifact, staged);
        }
        transaction.add(artifact, target);
    }
};
#endif
}

#endif
#endif
