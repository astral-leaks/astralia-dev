#define DISTRIBUTION_BUILDER
#include "../share/src/release.hpp"

using namespace release_crypto;

int main() try {
    std::array<Byte, layers * key_size> key{};
    Wipe wipe(key);
    require(RAND_priv_bytes(key.data(), key.size()) == 1);
    const Bytes data{0, 1, 2, 255, 0};
    auto packed = seal(data, key.data(), "1.bin");
    const auto plain = open_asset(packed, key.data(), "1.bin");
    require(plain.size() == data.size() + 1 && plain.front() == 0);
    require(std::equal(data.begin(), data.end(), plain.begin() + 1));
    packed.back() ^= 1;
    try {
        open_asset(packed, key.data(), "1.bin");
    } catch (const std::runtime_error &) {
        return 0;
    }
    return 1;
} catch (...) {
    return 1;
}
