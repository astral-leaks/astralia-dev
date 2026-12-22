#ifndef CHECK_INSTALLATION
#define MIZUKI_TOOL
#endif
#include "../mizuki/mizuki.hpp"
#define ASTRALIA_METADATA_ONLY
#include "../commands/src/astralia_build.hpp"

#ifdef CHECK_INSTALLATION
extern "C" std::uintptr_t mizuki_boss_presentation_site(std::uintptr_t);
#endif

int main(int argc, char **argv) try {
    if (argc != 2)
        return 2;
    const mizuki_analysis::PeImage image(argv[1]);
#ifdef CHECK_INSTALLATION
    const auto base = reinterpret_cast<std::uintptr_t>(image.mapped.data());
    return mizuki_boss_presentation_site(base) == base + mizuki_boss::locations.gate ? 0 : 1;
#else
    const auto pe = image.le(0x3c, 4);
    const auto table = pe + 24 + image.le(pe + 20, 2);
    std::vector<mizuki_ping::Site> sites;
    std::vector<std::pair<std::size_t, std::size_t>> ranges;
    for (std::size_t index = 0; index < image.le(pe + 6, 2); ++index) {
        const auto section = table + index * 40;
        if (!(image.le(section + 36, 4) & 0x20000000u)) continue;
        const auto rva = image.le(section + 12, 4), size = image.le(section + 8, 4);
        if (rva > image.mapped.size() || size > image.mapped.size() - rva) return 1;
        ranges.emplace_back(rva, size);
        auto found = mizuki_ping::scan(image.mapped.data() + rva, size, rva);
        sites.insert(sites.end(), found.begin(), found.end());
    }
    const auto executable = [&](std::size_t rva) {
        return std::any_of(ranges.begin(), ranges.end(), [&](const auto& range) {
            return rva >= range.first && rva - range.first < range.second;
        });
    };
    return mizuki_ping::matching_pair(sites) &&
           executable(sites[0].formatter) && executable(sites[0].setter) ? 0 : 1;
#endif
} catch (...) {
    return 1;
}
