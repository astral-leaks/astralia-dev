#include "profile_workspace.hpp"
#include <fstream>

using namespace astralia::update;

static void check(bool ok) {
    if (!ok) throw std::runtime_error("");
}

static void put(const fs::path& file) {
    fs::create_directories(file.parent_path());
    std::ofstream stream(file);
    stream << 1;
    stream.close();
    check(bool(stream));
}

static void rejects(auto action) {
    try {
        action();
    } catch (const std::runtime_error&) {
        return;
    }
    check(false);
}

int main() try {
    struct Fixture {
        fs::path path = temporary_directory(fs::temp_directory_path());
        ~Fixture() { std::error_code ec; fs::remove_all(path, ec); }
    } fixture;
    const auto root = fixture.path / "a b";
    const auto input = root / "input" / "1";
    const auto output = root / "profiles/generated/1";
    const auto target = root / "target/update";
    put(input);
    put(output / "old");
    {
        ProfileWorkspace other(root);
        put(other.path / "progress.json");
        {
            ProfileWorkspace work(root);
            check(work.path != other.path && work.path.parent_path() == target);
            put(work.path / "protocol.log");
            put(work.path / "out/manifest.json");
            rejects([&] { work.check_output(work.path / "out"); });
            rejects([&] { work.check_output(target); });
            rejects([&] { work.check_output(output, {output / "old"}); });
            rejects([&] { work.publish(output, false, false); });
            rejects([&] { work.publish(output, true, true); });
            check(fs::exists(output / "old"));
            put(work.path / "out/resources/combat/1");
            work.publish(output, true, true);
            check(!fs::exists(work.path / "combat"));
        }
        check(fs::exists(other.path / "progress.json"));
        check(fs::exists(output / "resources/combat/1") && !fs::exists(output / "old"));
    }
    check(fs::is_empty(target));
    rejects([&] { ProfileWorkspace work(root, input.parent_path()); });
    rejects([&] {
        ProfileWorkspace work(root, target / "1");
        put(work.path / "progress.json");
        work.publish(output, true, false);
    });
    check(fs::is_empty(target) && fs::exists(output / "manifest.json") && fs::exists(input));
    {
        ProfileWorkspace work(root, target / "2");
        put(work.path / "input.json");
        work.keep();
    }
    check(fs::exists(target / "2/input.json"));
    return 0;
} catch (...) {
    return 1;
}
