#include "astralia_build.hpp"

#ifdef __APPLE__
#include <CommonCrypto/CommonDigest.h>

extern "C" int startup_digest(int fd, unsigned char *digest) noexcept {
    CC_SHA256_CTX context;
    if (!CC_SHA256_Init(&context))
        return 0;
    unsigned char buffer[65536];
    for (;;) {
        const auto size = read(fd, buffer, sizeof(buffer));
        if (size == 0)
            return CC_SHA256_Final(digest, &context);
        if (size < 0 && errno == EINTR)
            continue;
        if (size < 0 || !CC_SHA256_Update(&context, buffer, static_cast<CC_LONG>(size)))
            return 0;
    }
}
#endif

namespace fs = std::filesystem;

extern "C" int startup_build(const fs::path::value_type *directory) noexcept try {
    const fs::path root(directory);
    const fs::path target = fs::path("..") / "target";
    astralia::build::ServerBuild build(target, "dev");
    return astralia::build::launch(root / "server",
        {"cargo", "build", "--locked", "-p", "astralia-server", "--bin", "astralia-server",
         "--target-dir", target.string()}, build.environment());
} catch (...) {
    return 1;
}

extern "C" void startup_stage(const char *name, int result, const char *profile) noexcept {
    using namespace std::chrono;
    static const auto start = steady_clock::now();
    const auto elapsed = duration<double>(steady_clock::now() - start).count();
    const auto no_color = std::getenv("NO_COLOR");
    const bool color = !no_color || !*no_color;
#ifdef _WIN32
    const auto handle = GetStdHandle(STD_ERROR_HANDLE);
    CONSOLE_SCREEN_BUFFER_INFO info{};
    if (!GetConsoleScreenBufferInfo(handle, &info))
        return;
    if (color)
        SetConsoleTextAttribute(handle, (info.wAttributes & 0xf0) | (result < 0 ? 11 : result ? 12 : 10));
#else
    if (!isatty(STDERR_FILENO))
        return;
    const auto term = std::getenv("TERM");
    const bool ansi = color && (!term || std::string_view(term) != "dumb");
    if (ansi)
        std::fputs(result < 0 ? "\033[36m" : result ? "\033[31m" : "\033[32m", stderr);
#endif
    std::fprintf(stderr, "[%7.2fs] %c %s", elapsed, result < 0 ? '>' : result ? '!' : '+', name);
    if (result > 0)
        std::fprintf(stderr, " (%d)", result);
#ifdef _WIN32
    if (color)
        SetConsoleTextAttribute(handle, info.wAttributes);
#else
    if (ansi)
        std::fputs("\033[0m", stderr);
#endif
    std::fputc('\n', stderr);
    if (result == 0 && profile && *profile)
        std::fprintf(stderr, "profile version : %s\n", profile);
    std::fflush(stderr);
}
