#include "../commands/src/astralia_build.hpp"

namespace fs = std::filesystem;
extern "C" int startup_build(const fs::path::value_type *) noexcept;

int main(int argc, char **argv) try {
    if (argc > 1) {
        const auto dir = std::getenv("CARGO_BUILD_BUILD_DIR");
        const auto incremental = std::getenv("CARGO_INCREMENTAL");
        if (!dir || !incremental || std::string_view(incremental) != "1" ||
            std::string_view(argv[1]) != "build" || std::string_view(argv[argc - 2]) != "--target-dir" ||
            !fs::equivalent(dir, argv[argc - 1]) || !fs::equivalent(dir, "../target"))
            return 2;
        const auto marker = fs::path(dir) / "debug" / "deps";
        if (fs::exists("fail"))
            return 3;
        return fs::create_directories(marker) || fs::is_directory(marker) ? 0 : 4;
    }
    const auto root = astralia::build::temporary(fs::temp_directory_path(), "startup test ");
    struct Cleanup {
        fs::path root;
        ~Cleanup() {
            std::error_code ec;
            fs::remove_all(root, ec);
        }
    } cleanup{root};
    const auto target = root / "target";
    fs::create_directory(target);
    fs::create_directory(root / "server");
    fs::copy_file(fs::absolute(argv[0]), root / program("cargo"));
#ifdef _WIN32
    if (_wputenv_s(L"PATH", root.c_str()))
        return 5;
#else
    if (setenv("PATH", root.c_str(), 1))
        return 5;
#endif
    const auto marker = target / "debug/deps/cache";
    if (startup_build(root.c_str()) || !std::ofstream(marker))
        return 6;
    if (startup_build(root.c_str()) || !fs::is_regular_file(marker))
        return 7;
    fs::create_directory(root / "server/fail");
    if (startup_build(root.c_str()) != 3 || !fs::is_regular_file(marker))
        return 8;
    fs::path isolated;
    {
        astralia::build::ServerBuild release(target, "release");
        const auto env = release.environment();
        isolated = env.at("CARGO_BUILD_BUILD_DIR");
        if (env.at("CARGO_INCREMENTAL") != "0" || !fs::is_directory(isolated) ||
            isolated.parent_path() != target)
            return 9;
    }
    return fs::exists(isolated) || !fs::is_regular_file(marker) ? 10 : 0;
} catch (...) {
    return 1;
}
