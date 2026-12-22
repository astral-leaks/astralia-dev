#define MIZUKI_TOOL
#include "../mizuki/mizuki.hpp"
#include <sstream>
#ifdef CHECK_METADATA
#include <nlohmann/json.hpp>
#endif

using namespace mizuki_boss;

struct Panel {
    using Id = NativePanel::Id;
    Id target{};
    float hp{}, charge{};
    unsigned starts{}, hides{};
    std::string title;

    Id page() { return 1; }
    Id panel(Id) { return target; }
    Id health(Id) { return 3; }
    Id activity(unsigned skill) { return skill == 1 ? 4 : 0; }
    void bind(Id, const Encounter &) { target = 2; }
    void hide(Id, Id) { ++hides; }
    void show(Id, Id) {}
    bool dormant(Id) { return false; }
    void name(Id, const std::string &value) { title = value; }
    void initialize(Id, float) { ++starts; }
    void update(Id, float value) { hp = value; }
    void progress(Id, float value) { charge = value; }
    bool legend_owner(const Encounter &) { return false; }
    void legend_title(Id) {}
};

int main(int, char **argv) try {
#ifdef CHECK_METADATA
    std::ifstream file(std::filesystem::absolute(argv[0]).parent_path() / "roles.json");
    const auto roles = nlohmann::json::parse(file);
    for (auto key : {"bindings.contracts.json", "fields.contracts.json", "hooks.contracts.json", "abi.contracts.json"})
        if (!roles.at(key).is_object() || roles.at(key).empty())
            return 1;
#endif
    const auto read = [](unsigned now) {
        std::istringstream data("1 1000 268435457 1 7500 1 2500\n1\n");
        return Encounter::read(data, now);
    };
    auto row = read(1100);
    if (!row || read(4001))
        return 1;
    Panel ui;
    NativePanel state;
    state.update(ui, &*row);
    if (!state.started || ui.hp != 0.75f || ui.charge != 0.25f || ui.title != row->title)
        return 1;
    row->hp = 5000;
    row->charge = 10000;
    state.update(ui, &*row);
    if (ui.starts != 1 || ui.hp != 0.5f || ui.charge != 1.f)
        return 1;
    state.update(ui, nullptr);
    return ui.hides == 1 && !state.owner ? 0 : 1;
} catch (...) {
    return 1;
}
