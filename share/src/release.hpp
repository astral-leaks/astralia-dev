#pragma once
#include <algorithm>
#include <array>
#include <climits>
#include <cstdio>
#include <chrono>
#include <string_view>
#include <cstdint>
#include <string>
#include <span>
#include <openssl/kdf.h>
#include <filesystem>
#include <fstream>
#include <memory>
#include <stdexcept>
#include <vector>
#include <openssl/crypto.h>
#include <openssl/evp.h>
#include <openssl/rand.h>
#ifdef _WIN32
#include <windows.h>
#endif
#ifndef _WIN32
#include <fcntl.h>
#include <unistd.h>
#endif

namespace release_crypto {
namespace fs = std::filesystem;
using Byte = unsigned char;
using Bytes = std::vector<Byte>;

template <class Buffer> struct Wipe {
    Buffer &buffer;
    explicit Wipe(Buffer &b) : buffer(b) {}
    Wipe(const Wipe &) = delete;
    Wipe &operator=(const Wipe &) = delete;
    ~Wipe() {
        if (!buffer.empty())
            OPENSSL_cleanse(buffer.data(), buffer.size() * sizeof(*buffer.data()));
    }
};
constexpr int layers = 3, key_size = 32, nonce_size = 12, tag_size = 16;
constexpr std::array<Byte, 8> magic{'A', 'S', 'T', 'R', 'A', 'G', 'M', '2'};

inline void require(bool ok) {
    if (!ok)
        throw std::runtime_error("");
}

inline void write_new(const fs::path &path, const Byte *data, size_t size) {
#ifdef _WIN32
    auto out = CreateFileW(path.c_str(), GENERIC_WRITE, 0, nullptr, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, nullptr);
    require(out != INVALID_HANDLE_VALUE);
    DWORD written = 0;
    bool ok = WriteFile(out, data, static_cast<DWORD>(size), &written, nullptr) && written == size &&
              FlushFileBuffers(out);
    if (!CloseHandle(out))
        ok = false;
#else
    const int fd = open(path.c_str(), O_WRONLY | O_CREAT | O_EXCL, 0600);
    auto *out = fd < 0 ? nullptr : fdopen(fd, "wb");
    if (fd >= 0 && !out) {
        close(fd);
        unlink(path.c_str());
    }
    require(out);
    bool ok = std::fwrite(data, 1, size, out) == size;
    ok = ok && std::fflush(out) == 0 && fsync(fd) == 0;
    if (std::fclose(out) != 0)
        ok = false;
#endif
    if (!ok) {
        fs::remove(path);
        throw std::runtime_error("");
    }
}

inline Bytes read_bytes(const fs::path &path) {
    const auto size = fs::file_size(path);
    require(size <= INT_MAX);
    Bytes data(size);
    std::ifstream in(path, std::ios::binary);
    require(in.read(reinterpret_cast<char *>(data.data()), size) && in.peek() == EOF && !in.bad());
    return data;
}

inline Bytes transform(const Bytes &input, const Byte *keys, int layer, bool encrypt, const std::string &name) {
    constexpr size_t prefix = magic.size() + nonce_size, overhead = prefix + tag_size;
    require(encrypt ? input.size() <= INT_MAX - overhead
                    : input.size() > overhead && std::equal(magic.begin(), magic.end(), input.begin()));
    const auto len = static_cast<int>(input.size() - (encrypt ? 0 : overhead));
    Bytes result(encrypt ? len + overhead : len);
    if (encrypt) {
        std::copy(magic.begin(), magic.end(), result.begin());
        require(RAND_bytes(result.data() + magic.size(), nonce_size) == 1);
    }
    const Byte *nonce = (encrypt ? result : input).data() + magic.size();
    const Byte *source = input.data() + (encrypt ? 0 : prefix);
    Byte *dest = result.data() + (encrypt ? prefix : 0);
    std::unique_ptr<EVP_CIPHER_CTX, decltype(&EVP_CIPHER_CTX_free)> ctx(EVP_CIPHER_CTX_new(),
                                                                        EVP_CIPHER_CTX_free);
    int n = 0;
    const Byte order = static_cast<Byte>(layer);
    require(ctx &&
            EVP_CipherInit_ex(ctx.get(), EVP_aes_256_gcm(), nullptr, keys + key_size * layer, nonce, encrypt) ==
                1 &&
            EVP_CipherUpdate(ctx.get(), nullptr, &n, magic.data(), magic.size()) == 1 &&
            EVP_CipherUpdate(ctx.get(), nullptr, &n, &order, 1) == 1 &&
            EVP_CipherUpdate(ctx.get(), nullptr, &n, reinterpret_cast<const Byte *>(name.data()),
                             static_cast<int>(name.size())) == 1);
    if (!encrypt) {
        std::array<Byte, tag_size> tag;
        std::copy_n(source + len, tag_size, tag.begin());
        require(EVP_CIPHER_CTX_ctrl(ctx.get(), EVP_CTRL_AEAD_SET_TAG, tag_size, tag.data()) == 1);
    }
    Byte final_block[EVP_MAX_BLOCK_LENGTH];
    if (EVP_CipherUpdate(ctx.get(), dest, &n, source, len) != 1 || n != len ||
        EVP_CipherFinal_ex(ctx.get(), final_block, &n) != 1 || n != 0) {
        OPENSSL_cleanse(result.data(), result.size());
        throw std::runtime_error("");
    }
    if (encrypt)
        require(EVP_CIPHER_CTX_ctrl(ctx.get(), EVP_CTRL_AEAD_GET_TAG, tag_size, dest + len) == 1);
    return result;
}

inline bool protected_data(const Bytes &bytes) {
    return bytes.size() >= magic.size() && std::equal(magic.begin(), magic.end(), bytes.begin());
}

inline Bytes seal(Bytes data, const Byte *keys, const std::string &name, bool compressed = false) {
    Wipe input(data);

    Bytes framed(data.size() + 1);
    Wipe plaintext(framed);
    framed[0] = compressed ? 1 : 0;
    std::copy(data.begin(), data.end(), framed.begin() + 1);
    auto encrypted = transform(framed, keys, 0, true, name);
    for (int layer = 1; layer < layers; ++layer)
        encrypted = transform(encrypted, keys, layer, true, name);
    return encrypted;
}

inline Bytes open_asset(Bytes data, const Byte *keys, const std::string &name) {
    for (int layer = layers - 1; layer >= 0; --layer)
        data = transform(data, keys, layer, false, name);
    return data;
}
}

namespace distribution {
using namespace release_crypto;
template <size_t N> struct Secret {
    std::array<Byte, N> bytes;
    ~Secret() { OPENSSL_cleanse(bytes.data(), bytes.size()); }
};

template <size_t N>
inline Secret<N> derive(std::span<const Byte> root, std::span<const Byte> salt, const std::string &domain) {
    std::unique_ptr<EVP_PKEY_CTX, decltype(&EVP_PKEY_CTX_free)> ctx(EVP_PKEY_CTX_new_id(EVP_PKEY_HKDF, nullptr),
                                                                    EVP_PKEY_CTX_free);
    Secret<N> result;
    size_t n = N;
    require(ctx && EVP_PKEY_derive_init(ctx.get()) > 0 &&
            EVP_PKEY_CTX_set_hkdf_md(ctx.get(), EVP_sha256()) > 0 &&
            EVP_PKEY_CTX_set1_hkdf_salt(ctx.get(), salt.data(), static_cast<int>(salt.size())) > 0 &&
            EVP_PKEY_CTX_set1_hkdf_key(ctx.get(), root.data(), static_cast<int>(root.size())) > 0 &&
            EVP_PKEY_CTX_add1_hkdf_info(ctx.get(), reinterpret_cast<const Byte *>(domain.data()),
                                        static_cast<int>(domain.size())) > 0 &&
            EVP_PKEY_derive(ctx.get(), result.bytes.data(), &n) > 0 && n == N);
    return result;
}

}

namespace distribution {

inline bool key_directory(const std::filesystem::path &path) {
    const auto it = path.begin();
    if (it == path.end())
        return false;
    auto top = it->string();
    for (auto &c : top)
        if (c >= 'A' && c <= 'Z')
            c = char(c - 'A' + 'a');
    return top == "keys";
}
inline std::string lower_filename(const std::filesystem::path &path) {
    auto file = path.filename().string();
    for (auto &c : file)
        if (c >= 'A' && c <= 'Z')
            c = char(c - 'A' + 'a');
    return file;
}
inline bool pack_only(const std::filesystem::path &path) {
    return lower_filename(path) == "boss-presentation-ids.txt";
}
inline bool excluded_document(const std::filesystem::path &path) {
    const auto file = lower_filename(path);
    return file == "diagnose-login.md" || file == "install-ja.txt" || file == "contract-report.md" ||
           file == "contract-report.json" || file == "client-symbols.json" || file == "resource-manifest.json" ||
           file == "weather-inputs.json" || file.ends_with(".proto") ||
           (path.parent_path().filename() == "lua-shells" && file.ends_with(".lua"));
}
}

namespace server_image {

inline constexpr std::uint64_t stack_reserve = 16ull * 1024 * 1024;

inline std::uint64_t read_reserve(const std::filesystem::path &path) {
    std::ifstream input(path, std::ios::binary);
    auto number = [&](std::uint64_t offset, unsigned count) {
        std::array<unsigned char, 8> bytes{};
        if (!input.seekg(offset).read(reinterpret_cast<char *>(bytes.data()), count))
            throw std::runtime_error("");
        std::uint64_t value = 0;
        for (unsigned i = 0; i < count; ++i)
            value |= std::uint64_t(bytes[i]) << (8 * i);
        return value;
    };
    const auto pe = number(0x3c, 4);
    const auto optional = pe + 24;
    if (number(0, 2) != 0x5a4d || number(pe, 4) != 0x4550 || number(pe + 4, 2) != 0x8664 ||
        number(pe + 20, 2) < 88 || number(optional, 2) != 0x20b)
        throw std::runtime_error("");
    return number(optional + 72, 8);
}

inline void verify(const std::filesystem::path &root) {
    if (read_reserve(root / "bin/server.exe") < stack_reserve)
        throw std::runtime_error("");
    if (std::filesystem::exists(root / "client/MHYPBase.dll"))
        throw std::runtime_error("");
}
}

namespace distribution {
inline constexpr int update_only = 3;
inline constexpr bool server_variable(std::string_view name) {
    return name == "GAME_SERVER_AQ_STAGE" || name == "GAME_SERVER_AQ_PROGRESS_DIRECTORY" ||
           name == "GAME_SERVER_APPEAR_ROUTE" || name == "GAME_SERVER_METATRON_7252_CALLBACKS" ||
           name == "GAME_SERVER_CLOCK_TEST_SPEED" || name == "GAME_SERVER_WEATHER_TEST_CLIMATE";
}
}

#ifndef _WIN32
#include <map>

namespace wish_assets {
namespace fs = std::filesystem;
inline const std::string web = "hk4e/event/e20190909gacha-v2/";
inline const std::string locale = "admin/mi18n/hk4e_cn/";

inline std::map<std::string, std::string> collect() {
    const fs::path root = "local/runtime/wish-web";
    std::map<std::string, std::string> files;
    bool japanese = false;
    for (auto &entry : fs::recursive_directory_iterator(root)) {
        if (entry.is_symlink() || !entry.is_regular_file())
            continue;
        const auto rel = entry.path().lexically_relative(root);
        const auto name = rel.generic_string();
        const auto ext = rel.extension().string();
        if (name != web + "index.html" &&
            !(name.starts_with(web) && (ext == ".js" || ext == ".css" || ext == ".png" || ext == ".jpg")) &&
            !(name.starts_with(locale) && ext == ".json") && !(rel.parent_path() == "icons" && ext == ".png"))
            continue;
        if (name.find_first_not_of("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_.@/") !=
                std::string::npos ||
            entry.file_size() == 0 || entry.file_size() > (ext == ".html" ? 128u * 1024 : 16u * 1024 * 1024))
            throw std::runtime_error("");
        std::ifstream input(entry.path(), std::ios::binary);
        std::string bytes(entry.file_size(), '\0');
        if (!input.read(bytes.data(), bytes.size()))
            throw std::runtime_error("");
        files.emplace(name, std::move(bytes));
        if (name.starts_with(locale) && name.ends_with("-ja-jp.json"))
            japanese = true;
    }
    const auto &html = files.at(web + "index.html");
    if (html.find("<head>") == html.npos || html.find("id=\"content\"") == html.npos || !japanese)
        throw std::runtime_error("");
    for (auto prefix : {"href=\"1_", "href=\"bundle_", "src=\"vendors_", "src=\"bundle_"}) {
        auto begin = html.find(prefix);
        if (begin == html.npos)
            throw std::runtime_error("");
        begin = html.find('"', begin) + 1;
        if (!files.contains(web + html.substr(begin, html.find('"', begin) - begin)))
            throw std::runtime_error("");
    }

    for (auto &[name, css] : files) {
        if (!name.ends_with(".css"))
            continue;
        for (size_t pos = 0; (pos = css.find("url(images/", pos)) != css.npos;) {
            auto end = css.find(')', pos);
            if (end == css.npos)
                throw std::runtime_error("");
            const auto asset = css.substr(pos + 4, end - pos - 4);
            if (files.contains(web + asset)) {
                pos = end + 1;
                continue;
            }
            if (asset.starts_with("images/btn-hover."))
                css.replace(pos, end - pos + 1, "linear-gradient(#867254,#675941)");
            else if (asset.starts_with("images/dia-bg."))
                css.replace(pos, end - pos + 1, "linear-gradient(#fffaf0,#efe5d2)");
            else
                throw std::runtime_error("");
        }
    }
    return files;
}
}
#include <set>

namespace release_checks {
using namespace release_crypto;
using Fingerprint = std::array<Byte, 32>;
using UsedKeys = std::set<Fingerprint>;

inline Fingerprint fingerprint(std::span<const Byte> key) {
    Fingerprint value{};
    unsigned n = 0;
    require(key.size() == value.size() &&
            std::any_of(key.begin(), key.end(), [first = key.front()](Byte b) { return b != first; }) &&
            EVP_Digest(key.data(), key.size(), value.data(), &n, EVP_sha256(), nullptr) == 1 &&
            n == value.size());
    return value;
}

inline void reserve_fingerprints(const fs::path &dir, const UsedKeys &fingerprints) {
    require(!fingerprints.empty());
    require(!fs::is_symlink(dir));
    fs::create_directory(dir);
    fs::permissions(dir, fs::perms::owner_all);
    constexpr char hex[] = "0123456789abcdef";
    for (const auto &digest : fingerprints) {
        std::string id;
        for (auto b : digest) {
            id += hex[b >> 4];
            id += hex[b & 15];
        }
        auto marker = dir / id;
        require(!fs::exists(marker));
        const Byte version = 1;
        write_new(marker, &version, 1);
    }
}

inline void add(UsedKeys &seen, std::span<const Byte> key) { require(seen.insert(fingerprint(key)).second); }

inline void reserve(const fs::path &dir, std::span<const Byte> material) {
    require(!material.empty() && material.size() % 32 == 0);
    UsedKeys fingerprints;
    while (!material.empty()) {
        add(fingerprints, material.first(32));
        material = material.subspan(32);
    }
    reserve_fingerprints(dir, fingerprints);
}
}

#include <sys/stat.h>
#include <iostream>

namespace key_writer {
using namespace release_crypto;

inline Bytes key_file(const fs::path &path, size_t size, bool create, const Bytes &suffix = {}) {
    require(!fs::is_symlink(path));
    if (!fs::exists(path)) {
        require(create);
        Bytes generated(size);
        require(RAND_priv_bytes(generated.data(), size - suffix.size()) == 1);
        std::copy(suffix.begin(), suffix.end(), generated.end() - suffix.size());
        write_new(path, generated.data(), generated.size());
        OPENSSL_cleanse(generated.data(), generated.size());
    }
    require(fs::is_regular_file(path) && fs::file_size(path) == size &&
            (fs::status(path).permissions() & (fs::perms::others_all | fs::perms::group_all)) ==
                fs::perms::none);
    return read_bytes(path);
}

inline void generate(const fs::path &legacy, const fs::path &output) {
    const auto dir = legacy.parent_path();
    require(!fs::is_symlink(dir));
    auto sign = dir / "signing-v2.bin", assets = dir / "resources-v2.bin", runtime = dir / "runtime-v2.bin";
    auto master = dir / "resources-v3.bin";
    const bool init = !fs::exists(sign) && !fs::exists(assets) && !fs::exists(runtime) && !fs::exists(master);
    auto old = key_file(legacy, 128, init);
    auto secret = key_file(sign, 32, init);
    std::unique_ptr<EVP_PKEY, decltype(&EVP_PKEY_free)> key(
        EVP_PKEY_new_raw_private_key(EVP_PKEY_ED25519, nullptr, secret.data(), secret.size()), EVP_PKEY_free);
    OPENSSL_cleanse(secret.data(), secret.size());
    Bytes pub(32);
    size_t n = pub.size();
    require(key && EVP_PKEY_get_raw_public_key(key.get(), pub.data(), &n) == 1 && n == 32);
    auto resource = key_file(assets, 128, init, pub);
    require(std::equal(pub.begin(), pub.end(), resource.begin() + 96));
    OPENSSL_cleanse(resource.data(), resource.size());
    auto current = key_file(runtime, 128, init);

    Bytes salt(32), data(96), metadata(96);
    Wipe clearData(data), clearMetadata(metadata);
    require(RAND_bytes(salt.data(), salt.size()) == 1);
    require(RAND_priv_bytes(data.data(), data.size()) == 1 &&
            RAND_priv_bytes(metadata.data(), metadata.size()) == 1 && data != metadata);
    const auto history = dir / "release-key-history";
    release_checks::reserve(history, salt);
    release_checks::reserve(history, data);
    release_checks::reserve(history, metadata);
    Bytes build(128);
    Wipe clearBuild(build);
    std::copy(data.begin(), data.end(), build.begin());
    std::copy(pub.begin(), pub.end(), build.begin() + 96);
    write_new(output.parent_path() / "package-key.bin", build.data(), build.size());
    OPENSSL_cleanse(build.data(), build.size());
    std::ofstream header;
    header.exceptions(std::ios::badbit | std::ios::failbit);
    header.open(output);
    header << "#pragma once\n";
    auto emit = [&](const char *name, Bytes &bytes) {
        header << "inline constexpr unsigned char " << name << "[]={";
        for (auto b : bytes)
            header << unsigned(b) << ',';
        header << "};\n";
        OPENSSL_cleanse(bytes.data(), bytes.size());
    };
    emit("distribution_key", old);
    emit("runtime_key_v2", current);
    emit("publisher_key", pub);
    emit("package_salt", salt);
    emit("metadata_key", metadata);
    header.close();

    header.open(output.parent_path() / "package_writer_key.hpp");
    header << "#pragma once\n#ifdef _WIN32\n#error\n#endif\n";
    emit("package_writer_key", data);
    header.close();
}
}
#endif

#ifndef DISTRIBUTION_BUILDER
#include "distribution_keys.hpp"

namespace distribution {
using namespace release_crypto;

inline constexpr std::string_view db_prefix = "ASD2";
inline constexpr std::string_view record_magic = "ASTRACF2";
inline constexpr std::string_view config_magic = "ASTRACF3";
inline bool starts(std::span<const Byte> data, std::string_view prefix) {
    return data.size() >= prefix.size() && std::equal(prefix.begin(), prefix.end(), data.begin());
}

inline std::string db_key(std::span<const Byte> salt) {
    require(salt.size() == 16);
    std::string key = "x'";
    key.reserve(99);
    auto append = [&](std::span<const Byte> data) {
        constexpr char hex[] = "0123456789abcdef";
        for (Byte b : data) {
            key += hex[b >> 4];
            key += hex[b & 15];
        }
    };
    if (starts(salt, db_prefix)) {
        auto derived = derive<32>({runtime_key_v2 + 96, 32}, salt, "Astralia/db/v2");
        append(derived.bytes);
        append(salt);
    } else
        append({distribution_key + 96, 32});
    key += '\'';
    return key;
}

inline Bytes encode_record(const std::string &filename, std::string_view text) {
    Bytes output(record_magic.begin(), record_magic.end());
    output.resize(40);
    require(RAND_bytes(output.data() + 8, 32) == 1);
    const auto name = "Astralia/config/v2/" + filename;
    auto keys = derive<96>({runtime_key_v2, 96}, {output.data() + 8, 32}, name);
    auto data = seal(Bytes(text.begin(), text.end()), keys.bytes.data(), name);
    output.insert(output.end(), data.begin(), data.end());
    return output;
}

inline std::string decode_record(const std::string &filename, Bytes data) {
    require(data.size() > 40 && starts(data, record_magic));
    const auto name = "Astralia/config/v2/" + filename;
    auto keys = derive<96>({runtime_key_v2, 96}, {data.data() + 8, 32}, name);
    data.erase(data.begin(), data.begin() + 40);
    data = open_asset(std::move(data), keys.bytes.data(), name);
    Wipe clear(data);
    require(!data.empty() && data.front() == 0);
    return {data.begin() + 1, data.end()};
}

inline constexpr size_t config_block = 4096, config_limit = 1024 * 1024;
inline Bytes padded_record(const std::string &filename, const std::string &text,
                           std::span<const Byte> material = {runtime_key_v2, 96}) {
    require(text.size() <= config_limit);
    const auto size = (text.size() + 4 + config_block - 1) / config_block * config_block;
    Bytes plain(size);
    Wipe clear(plain);
    for (int i = 0; i < 4; i++)
        plain[i] = static_cast<Byte>(text.size() >> (8 * i));
    std::copy(text.begin(), text.end(), plain.begin() + 4);
    const size_t tail = text.size() + 4;
    if (tail < size)
        require(RAND_bytes(plain.data() + tail, static_cast<int>(size - tail)) == 1);
    Bytes output(config_magic.begin(), config_magic.end());
    output.resize(40);
    require(RAND_bytes(output.data() + 8, 32) == 1);
    const auto domain = "Astralia/config/v3/" + filename;
    auto keys = derive<96>(material, {output.data() + 8, 32}, domain);
    auto encrypted = seal(std::move(plain), keys.bytes.data(), domain);
    output.insert(output.end(), encrypted.begin(), encrypted.end());
    return output;
}
inline std::string unpad_record(const std::string &filename, Bytes data,
                                std::span<const Byte> material = {runtime_key_v2, 96}) {
    require(data.size() > 40 && starts(data, config_magic));
    const auto domain = "Astralia/config/v3/" + filename;
    auto keys = derive<96>(material, {data.data() + 8, 32}, domain);
    data.erase(data.begin(), data.begin() + 40);
    auto plain = open_asset(std::move(data), keys.bytes.data(), domain);
    Wipe clear(plain);
    require(plain.size() >= 5 && plain[0] == 0 && (plain.size() - 1) % config_block == 0);
    size_t size = 0;
    for (int i = 0; i < 4; i++)
        size |= size_t(plain[i + 1]) << (8 * i);
    require(size <= config_limit && size <= plain.size() - 5 && plain.size() - 5 - size < config_block);
    return {plain.begin() + 5, plain.begin() + 5 + size};
}
inline std::string read_config(const fs::path &path) {
    require(fs::file_size(path) <= config_limit + config_block + 149);
    auto data = read_bytes(path);
    Wipe clear(data);
    auto name = path.filename().string();
    if (starts(data, config_magic))
        return unpad_record(name, std::move(data));
    if (starts(data, record_magic))
        return decode_record(name, std::move(data));
    if (protected_data(data)) {
        data = open_asset(std::move(data), distribution_key, name);
        require(!data.empty() && data.front() == 0);
        return {data.begin() + 1, data.end()};
    }
    require(name == "game.json" || name == "auto-login.json" || name == "game-path.json" ||
            name == "session-start.json");
    return {data.begin(), data.end()};
}

inline void replace_bytes(const fs::path &path, const Bytes &data) {
    auto tmp = path;

    std::array<Byte, 12> suffix;
    require(RAND_bytes(suffix.data(), suffix.size()) == 1);
    std::string extension = ".new-";
    constexpr char digits[] = "0123456789abcdef";
    for (auto c : suffix) {
        extension += digits[c >> 4];
        extension += digits[c & 15];
    }
    tmp += extension;
    write_new(tmp, data.data(), data.size());
#ifdef _WIN32
    if (!MoveFileExW(tmp.c_str(), path.c_str(), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)) {
        fs::remove(tmp);
        throw std::runtime_error("");
    }
#else
    try {
        fs::rename(tmp, path);
    } catch (...) {
        std::error_code ignored;
        fs::remove(tmp, ignored);
        throw;
    }
#endif
}

inline void write_config(const fs::path &path, const std::string &text) {
    auto data = padded_record(path.filename().string(), text);
    auto check = unpad_record(path.filename().string(), data);
    Wipe clear(check);
    require(check == text);
    replace_bytes(path, data);
}

inline constexpr auto meta_name = "release.asmeta";
struct Metadata {
    std::string environment, build;
};

inline Metadata read_metadata(const fs::path &root) {
    const auto path = root / meta_name;
    require(fs::file_size(path) <= config_limit + config_block + 149);
    auto text = unpad_record(meta_name, read_bytes(path), metadata_key);
    Wipe clear(text);
    const auto end = text.find('\0');
    require(end != std::string::npos && end && end + 1 < text.size() &&
            text.find('\0', end + 1) == std::string::npos);
    return {text.substr(0, end), text.substr(end + 1)};
}

#ifndef _WIN32
inline void write_metadata(const fs::path &root, const Metadata &values) {
    auto data = padded_record(meta_name, values.environment + '\0' + values.build, metadata_key);
    replace_bytes(root / meta_name, data);
    const auto check = read_metadata(root);
    require(check.environment == values.environment && check.build == values.build);
}
#endif
}

namespace distribution {
inline constexpr const char *native_files[] = {
    "bin/server.exe",         "bin/launcher.exe",    "bin/admin.exe",          "bin/keygen.exe",
    "bin/libgcc_s_seh-1.dll", "bin/libstdc++-6.dll", "bin/libwinpthread-1.dll"};

inline void verify_signature(std::span<const Byte> data, std::span<const Byte> signature) {
    std::unique_ptr<EVP_PKEY, decltype(&EVP_PKEY_free)> key(
        EVP_PKEY_new_raw_public_key(EVP_PKEY_ED25519, nullptr, publisher_key, sizeof publisher_key),
        EVP_PKEY_free);
    std::unique_ptr<EVP_MD_CTX, decltype(&EVP_MD_CTX_free)> ctx(EVP_MD_CTX_new(), EVP_MD_CTX_free);
    require(signature.size() == 64 && key && ctx &&
            EVP_DigestVerifyInit(ctx.get(), nullptr, nullptr, nullptr, key.get()) == 1 &&
            EVP_DigestVerify(ctx.get(), signature.data(), signature.size(), data.data(), data.size()) == 1);
}

inline Bytes inventory(const fs::path &root, bool old = false) {
    const std::string domain = old ? "Astralia/release/v2" : "Astralia/release/v4";
    Bytes result(domain.begin(), domain.end());
    auto add = [&](std::string name) {
        auto path = root / name;
        require(!fs::is_symlink(path) && fs::is_regular_file(path) && fs::file_size(path) <= 512 * 1024 * 1024);
        auto bytes = read_bytes(path);
        std::array<Byte, 32> digest;
        unsigned n = 0;
        require(EVP_Digest(bytes.data(), bytes.size(), digest.data(), &n, EVP_sha256(), nullptr) == 1 &&
                n == digest.size());
        result.insert(result.end(), name.begin(), name.end());
        result.push_back(0);
        result.insert(result.end(), digest.begin(), digest.end());
    };
    for (const auto *name : native_files) {
        std::string path(name);
        if (old && path.ends_with(".exe"))
            path.insert(4, "astralia-");
        add(path);
    }
    if (old) {
        add("mizuki/assets/quest-fallback.luac");
    }
    if (!old) {

        add("client/Astrolabe.dll");
        if (fs::is_regular_file(root / "bin/mizuki.exe"))
            add("bin/mizuki.exe");
    }
    for (const auto *name : {"resources.aspack", old ? "config/server-environment.json" : meta_name,
                             "start-game.cmd", "start-server.cmd", "diagnose-login.cmd", "setup.cmd"})
        add(name);
    return result;
}

inline void verify_inventory(const fs::path &root, bool old = false) {
    const auto file = root / "release.sig";
    require(fs::file_size(file) == 64);
    verify_signature(inventory(root, old), read_bytes(file));
    if (!old) {
        std::ifstream pack(root / "resources.aspack", std::ios::binary);
        std::array<Byte, 40> head;
        require(pack.read(reinterpret_cast<char *>(head.data()), head.size()) && starts(head, "ASTRAPK4") &&
                std::equal(head.begin() + 8, head.end(), package_salt));
    }
}
inline void verify_release(const fs::path &root, bool old = false) {
    verify_inventory(root, old);
    if (!old)
        read_metadata(root);
}
}
#include <openssl/hpke.h>

namespace distribution::log_envelope {
using Profile = Bytes (*)(const Bytes &, bool);
using Key = std::unique_ptr<EVP_PKEY, decltype(&EVP_PKEY_free)>;
using Context = std::unique_ptr<OSSL_HPKE_CTX, decltype(&OSSL_HPKE_CTX_free)>;
inline constexpr OSSL_HPKE_SUITE suite{OSSL_HPKE_KEM_ID_X25519, OSSL_HPKE_KDF_ID_HKDF_SHA256,
                                       OSSL_HPKE_AEAD_ID_CHACHA_POLY1305};
inline constexpr size_t public_size = 32, tag = 16, max_wrapped = 4096;
inline constexpr std::string_view version = "ASTRALG4";
inline constexpr size_t prefix = 16;
inline void append_le(Bytes &out, uint64_t value, unsigned width) {
    for (unsigned i = 0; i < width; ++i)
        out.push_back(static_cast<Byte>(value >> (8 * i)));
}
inline uint64_t load_le(std::span<const Byte> in) {
    uint64_t value = 0;
    for (size_t i = 0; i < in.size(); ++i)
        value |= uint64_t(in[i]) << (8 * i);
    return value;
}
inline Context context(int role) {
    Context ctx(OSSL_HPKE_CTX_new(OSSL_HPKE_MODE_BASE, suite, role, nullptr, nullptr), OSSL_HPKE_CTX_free);
    require(bool(ctx));
    return ctx;
}
inline std::span<const Byte> as_bytes(const std::string &s) {
    return {reinterpret_cast<const Byte *>(s.data()), s.size()};
}
class Recipient {
    std::array<Byte, public_size> pub{};
    Bytes header;

  public:
    Recipient(uint64_t start, Profile protect) : header(version.begin(), version.end()) {
        EVP_PKEY *raw = nullptr;
        size_t n = pub.size();
        int ok = OSSL_HPKE_keygen(suite, pub.data(), &n, &raw, nullptr, 0, nullptr, nullptr);
        Key key(raw, EVP_PKEY_free);
        require(ok == 1 && key && n == pub.size());
        Bytes secret(32);
        Wipe clear(secret);
        n = secret.size();
        require(EVP_PKEY_get_raw_private_key(key.get(), secret.data(), &n) == 1 && n == secret.size());
        auto wrapped = protect(secret, true);
        require(!wrapped.empty() && wrapped.size() <= max_wrapped);
        auto verified = protect(wrapped, false);
        Wipe check(verified);
        require(verified.size() == secret.size() && CRYPTO_memcmp(verified.data(), secret.data(), n) == 0);
        append_le(header, start, 8);
        append_le(header, wrapped.size(), 4);
        header.insert(header.end(), wrapped.begin(), wrapped.end());
    }

    Bytes frame(bool first, const std::string &domain, const Bytes &inner) const {
        auto ctx = context(OSSL_HPKE_ROLE_SENDER);
        auto info = as_bytes(domain);
        const size_t begin = first ? header.size() : prefix;
        Bytes out(begin + public_size + inner.size() + tag);
        std::copy_n(header.begin(), begin, out.begin());
        size_t n = public_size, m = inner.size() + tag;
        require(OSSL_HPKE_encap(ctx.get(), out.data() + begin, &n, pub.data(), pub.size(), info.data(),
                                info.size()) == 1 &&
                n == public_size &&
                OSSL_HPKE_seal(ctx.get(), out.data() + begin + n, &m, header.data(), header.size(),
                               inner.data(), inner.size()) == 1 &&
                m == inner.size() + tag);
        return out;
    }
};

class Reader {
    Bytes header;
    Key key{nullptr, EVP_PKEY_free};

  public:
    Bytes open(std::ifstream &in, uint64_t pos, const std::string &domain, std::span<const Byte> frame,
               Profile protect) {
        require(frame.size() >= prefix && starts(frame, version));
        auto start = load_le(frame.subspan(version.size(), 8));
        require(start <= pos);
        if (!key || !std::equal(frame.begin(), frame.begin() + prefix, header.begin())) {
            in.seekg(start);
            header.resize(prefix + 4);
            require(in.read(reinterpret_cast<char *>(header.data()), header.size()) &&
                    std::equal(frame.begin(), frame.begin() + prefix, header.begin()));
            size_t n = load_le(std::span(header).last(4));
            require(n > 0 && n <= max_wrapped);
            Bytes wrapped(n);
            require(bool(in.read(reinterpret_cast<char *>(wrapped.data()), n)));
            header.insert(header.end(), wrapped.begin(), wrapped.end());
            auto secret = protect(wrapped, false);
            Wipe clear(secret);
            require(secret.size() == 32);
            key.reset(EVP_PKEY_new_raw_private_key(EVP_PKEY_X25519, nullptr, secret.data(), secret.size()));
            require(bool(key));
        }
        const size_t begin = start == pos ? header.size() : prefix;
        require(frame.size() >= begin + public_size + tag + 149 &&
                frame.size() <= begin + public_size + tag + 149 + 16384 &&
                std::equal(header.begin(), header.begin() + begin, frame.begin()));
        auto ctx = context(OSSL_HPKE_ROLE_RECEIVER);
        auto info = as_bytes(domain);
        auto cipher = frame.subspan(begin + public_size);
        size_t n = cipher.size() - tag;
        Bytes inner(n);
        require(OSSL_HPKE_decap(ctx.get(), frame.data() + begin, public_size, key.get(), info.data(),
                                info.size()) == 1 &&
                OSSL_HPKE_open(ctx.get(), inner.data(), &n, header.data(), header.size(), cipher.data(),
                               cipher.size()) == 1 &&
                n == inner.size());
        return inner;
    }
};
}

namespace distribution {
inline constexpr const char *log_name = "server-runtime.alog";
inline std::string log_domain(uint64_t offset) { return std::string(log_name) + "/" + std::to_string(offset); }

class RuntimeLog {
    std::ofstream file;
    uint64_t offset;
    log_envelope::Recipient recipient;
    bool first = true;

  public:
    RuntimeLog(const fs::path &dir, log_envelope::Profile protect)
        : file(dir / log_name, std::ios::binary | std::ios::app), offset(fs::file_size(dir / log_name)),
          recipient(offset, protect) {
        file.exceptions(std::ios::badbit | std::ios::failbit);
    }
    void append(std::string_view fragment) {
        require(fragment.size() <= 16384);
        if (fragment.empty())
            return;
        const auto domain = "Astralia/log/v4/" + log_domain(offset);
        auto bytes = recipient.frame(first, domain, encode_record(domain, fragment));
        log_envelope::append_le(bytes, bytes.size(), 4);
        file.write(reinterpret_cast<const char *>(bytes.data()), bytes.size());
        file.flush();
        offset += bytes.size();
        first = false;
    }
};

inline std::string log_tail(const fs::path &dir, uint64_t start, log_envelope::Profile protect,
                            size_t limit = 1024 * 1024) {
    std::ifstream in(dir / log_name, std::ios::binary | std::ios::ate);
    if (!in)
        return {};
    const auto end = in.tellg();
    require(end >= 0);
    uint64_t pos = static_cast<uint64_t>(end);
    if (start > pos)
        start = 0;

    log_envelope::Reader reader;
    std::string result(limit, '\0');
    size_t unused = limit;
    try {
        while (pos > start && unused) {
            require(pos >= 4);
            in.seekg(pos - 4);
            std::array<Byte, 4> footer;
            require(bool(in.read(reinterpret_cast<char *>(footer.data()), 4)));
            uint64_t n = log_envelope::load_le(footer);
            constexpr auto largest = 16384 + 149 + log_envelope::prefix + 4 + log_envelope::max_wrapped +
                                     log_envelope::public_size + log_envelope::tag;
            require(n >= 149 && n <= largest && n <= pos - 4);
            pos -= 4 + n;
            if (pos < start)
                break;
            Bytes data(n);
            in.seekg(pos);
            require(bool(in.read(reinterpret_cast<char *>(data.data()), n)));
            auto domain = log_domain(pos);
            if (starts(data, log_envelope::version)) {
                domain = "Astralia/log/v4/" + domain;
                data = reader.open(in, pos, domain, data, protect);
            } else {
                require(starts(data, record_magic) && n <= 16384 + 149);
            }
            auto fragment = decode_record(domain, std::move(data));
            Wipe clear(fragment);
            const size_t count = std::min(unused, fragment.size());
            unused -= count;
            std::copy(fragment.end() - count, fragment.end(), result.begin() + unused);
        }
    } catch (...) {
        OPENSSL_cleanse(result.data(), result.size());
        throw;
    }
    if (unused) {
        std::string tail(result.data() + unused, limit - unused);
        OPENSSL_cleanse(result.data(), result.size());
        return tail;
    }
    return result;
}
}

namespace server_readiness {

template <class Listener, class Owns, class Healthy, class Wait>
bool ready(bool started, Listener listener, Owns owns, Healthy healthy, Wait wait) {
    using namespace std::chrono;
    const auto deadline = steady_clock::now() + seconds(45);
    do {
        const auto pid = listener();
        if (!pid && !started)
            return false;
        if (pid) {
            if (!owns(pid)) {
                if (listener() == pid)
                    throw std::runtime_error("");
            } else if (healthy() && listener() == pid && owns(pid)) {
                return true;
            }
        }
    } while (steady_clock::now() < deadline && wait());
    throw std::runtime_error("");
}
}

namespace package_status {

inline bool adapter_failed(const std::string &log) {
    for (auto code :
         {"patch_init_failed", "rsa_init_failed_hooks", "http_init_failed", "winhttp_init_failed",
          "autologin_unsupported_sdk", "autologin_callback_failed", "local_sdk_session_header_failed",
          "local_sdk_proxy_configuration_failed", "local_sdk_proxy_session_failed"})
        if (log.find(code) != std::string::npos)
            return true;
    return false;
}
inline std::string exchange_state(std::string_view log) {

    auto start = log.rfind("game transport connected");
    if (start != log.npos)
        log.remove_prefix(start);
    auto yes = log.rfind("game_auth_accepted"), no = log.rfind("game_auth_refused");
    if (yes == log.npos && no == log.npos)
        return "unobserved";
    return no == log.npos || (yes != log.npos && yes > no) ? "accepted" : "refused";
}
inline std::string login_stage(std::string_view log) {
    std::string result = "unobserved";
    size_t last = 0;
    for (auto marker :
         {"sdk_auth_password_accepted", "sdk_auth_token_accepted", "sdk_auth_combo_accepted",
          "sdk_auth_refused", "sdk_auth_unavailable", "sdk_login_http_error", "game transport connected",
          "game_auth_accepted", "game_auth_refused", "game_session_busy", "game_admission_unavailable",
          "game_admission_refused", "game_token_queued", "game_login_accepted"}) {
        const auto pos = log.rfind(marker);
        if (pos != log.npos && pos >= last) {
            last = pos;
            result = marker;
        }
    }
    return result;
}
struct Evidence {
    bool http = false, owner = false, installed = false, process = false, module = false,
         module_checked = false, fresh = false;
    std::string log;
};
inline std::vector<unsigned> classify(const Evidence &e) {
    std::vector<unsigned> out;
    if (!e.http)
        out.push_back(1);
    else if (!e.owner)
        out.push_back(2);
    if (!e.process)
        out.push_back(3);
    if (!e.installed)
        out.push_back(4);
    if (e.process && e.module_checked && !e.module)
        out.push_back(5);
    if (e.process && !e.module_checked)
        out.push_back(6);
    if (!e.fresh)
        out.push_back(7);
    if (e.fresh) {
        unsigned reason = 100;
        for (auto code :
             {"patch_init_failed", "http_init_failed", "winhttp_init_failed", "rsa_init_failed_hooks",
              "autologin_unsupported_sdk", "autologin_callback_failed", "local_sdk_session_header_failed",
              "local_sdk_proxy_configuration_failed", "local_sdk_proxy_session_failed"}) {
            if (e.log.find(code) != std::string::npos)
                out.push_back(reason);
            ++reason;
        }
        if (e.log.find("rsa_init_failed_marshaller") != std::string::npos ||
            e.log.find("sdk_rsa_hook_unavailable") != std::string::npos)
            out.push_back(8);
        if (e.log.find("local_route_hooks_initialized") == std::string::npos)
            out.push_back(9);
        else if (e.log.find("patch_hooks_initialized") == std::string::npos)
            out.push_back(10);
        else if (!adapter_failed(e.log))
            out.push_back(11);
        if (e.log.find("autologin_callback_delivered") != std::string::npos)
            out.push_back(12);
        else if (e.log.find("autologin_hook_ready") != std::string::npos)
            out.push_back(13);
        if (e.log.find("autologin_native_proxy_mode") != std::string::npos)
            out.push_back(14);
    }
    return out;
}
inline std::string safe_markers(const std::string &s) {
    std::string o;
    for (auto m : {"astrolabe_forwarding_ready",
                   "local_route_hooks_initialized",
                   "patch_hooks_initialized",
                   "rsa_sites action=true",
                   "sdk_rsa_hook_unavailable",
                   "winhttp_route_applied",
                   "http_route_applied",
                   "local_sdk_session_ready",
                   "local_sdk_proxy_session_ready",
                   "local_sdk_proxy_hooks_ready",
                   "local_sdk_session_attached",
                   "local_sdk_session_header_failed",
                   "local_sdk_proxy_configuration_failed",
                   "local_sdk_proxy_session_failed",
                   "autologin_native_proxy_mode",
                   "autologin_hook_ready",
                   "autologin_callback_delivered",
                   "autologin_unsupported_sdk",
                   "autologin_disabled",
                   "autologin_sdk_method_unrecognized"})
        o += std::string(m) + "=" + (s.find(m) != std::string::npos ? "yes" : "no") + "\n";
    return o;
}
}

#ifndef _WIN32

#include "package_writer_key.hpp"
#include <nlohmann/json.hpp>
#include <zlib.h>

namespace resource_pack {
using namespace release_crypto;
using namespace distribution;
using View = std::span<const Byte>;
constexpr std::string_view pack_magic = "ASTRAPK4";
constexpr size_t payload_overhead = layers * (magic.size() + nonce_size + tag_size) + 1 - magic.size();
constexpr size_t envelope_size = 32 + payload_overhead;
constexpr size_t block = 1024u * 1024;
constexpr size_t max_pack = 512u << 20, max_plain = 128u << 20, max_index = 8u << 20;
constexpr auto key_dir = "local/windows-release-keys";

inline Bytes sign(View content) {
    auto secret = read_bytes(fs::path(key_dir) / "signing-v2.bin");
    require(secret.size() == 32);
    std::unique_ptr<EVP_PKEY, decltype(&EVP_PKEY_free)> key(
        EVP_PKEY_new_raw_private_key(EVP_PKEY_ED25519, nullptr, secret.data(), secret.size()), EVP_PKEY_free);
    OPENSSL_cleanse(secret.data(), secret.size());
    std::unique_ptr<EVP_MD_CTX, decltype(&EVP_MD_CTX_free)> ctx(EVP_MD_CTX_new(), EVP_MD_CTX_free);
    Bytes signature(64);
    size_t n = signature.size();
    require(key && ctx && EVP_DigestSignInit(ctx.get(), nullptr, nullptr, nullptr, key.get()) == 1 &&
            EVP_DigestSign(ctx.get(), signature.data(), &n, content.data(), content.size()) == 1 && n == 64);
    verify_signature(content, signature);
    return signature;
}

inline Secret<96> resource_key(View salt, bool v2) {
    Secret<96> root;
    if (v2) {
        auto bytes = read_bytes(fs::path(key_dir) / "resources-v2.bin");
        Wipe clear(bytes);
        require(bytes.size() == 128 && std::equal(bytes.begin() + 96, bytes.end(), publisher_key));
        std::copy_n(bytes.begin(), 96, root.bytes.begin());
    } else {
        static_assert(sizeof(package_writer_key) == 96);
        require(salt.size() == sizeof(package_salt) && std::equal(salt.begin(), salt.end(), package_salt));
        std::copy_n(package_writer_key, 96, root.bytes.begin());
    }
    return root;
}

inline void put_size(Bytes &out, size_t value) {
    require(value <= UINT32_MAX);
    for (int i = 0; i < 32; i += 8)
        out.push_back(static_cast<Byte>(value >> i));
}
inline View take(View &view, size_t size) {
    require(view.size() >= size);
    auto slice = view.first(size);
    view = view.subspan(size);
    return slice;
}
inline size_t get_size(View &view) {
    auto bytes = take(view, 4);
    size_t size = 0;
    for (int i = 0; i < 4; i++)
        size |= size_t(bytes[i]) << (8 * i);
    return size;
}

inline Bytes expand(Bytes body, size_t limit) {
    Wipe clear(body);
    require(!body.empty() && body[0] <= 1);
    if (!body[0]) {
        require(body.size() - 1 <= limit);
        return {body.begin() + 1, body.end()};
    }
    size_t capacity = std::min(limit, std::max<size_t>(1024, body.size() * 3));
    for (;;) {
        Bytes plain(capacity);
        uLongf n = capacity;
        int rc = uncompress(plain.data(), &n, body.data() + 1, body.size() - 1);
        if (rc == Z_OK) {
            plain.resize(n);
            return plain;
        }
        OPENSSL_cleanse(plain.data(), plain.size());
        require(rc == Z_BUF_ERROR && capacity < limit);
        capacity = std::min(capacity * 2, limit);
    }
}

inline Bytes encode(View root, View salt, const std::string &path, const Bytes &plain) {
    require(plain.size() <= max_plain);

    const auto wrap = "Astralia/pack/v4/key/" + path;
    auto wrapping = derive<96>(root, salt, wrap);
    Bytes secret(32);
    Wipe clearSecret(secret);
    require(RAND_priv_bytes(secret.data(), secret.size()) == 1);
    const auto domain = "Astralia/pack/v4/data/" + path;
    auto keys = derive<96>(secret, salt, domain);
    auto envelope = seal(std::move(secret), wrapping.bytes.data(), wrap);
    require(envelope.size() == envelope_size + magic.size());
    Bytes packed;
    Wipe clearPacked(packed);
    if (plain.size() > 512 && path != "@index") {
        uLongf n = compressBound(plain.size());
        packed.resize(n);
        require(compress2(packed.data(), &n, plain.data(), plain.size(), Z_BEST_SPEED) == Z_OK);
        packed.resize(n);
    }
    bool zipped = !packed.empty() && packed.size() < plain.size();
    auto body = seal(zipped ? std::move(packed) : plain, keys.bytes.data(), domain, zipped);

    envelope.erase(envelope.begin(), envelope.begin() + magic.size());
    envelope.insert(envelope.end(), body.begin() + magic.size(), body.end());
    return envelope;
}

inline Bytes decode(View root, View salt, const std::string &path, View record, size_t limit, bool v2 = false,
                    release_checks::UsedKeys *seen = nullptr) {
    const auto overhead = payload_overhead + (v2 ? 0 : envelope_size);
    require(record.size() >= overhead && record.size() - overhead <= limit);
    Bytes secret;
    Wipe clearSecret(secret);
    if (!v2) {
        auto envelope = take(record, envelope_size);
        auto wrap = "Astralia/pack/v4/key/" + path;
        auto wrapping = derive<96>(root, salt, wrap);
        Bytes encoded(magic.begin(), magic.end());
        encoded.insert(encoded.end(), envelope.begin(), envelope.end());
        secret = open_asset(std::move(encoded), wrapping.bytes.data(), wrap);
        require(secret.size() == 33 && secret[0] == 0);
        root = View(secret).subspan(1);
        if (seen)
            release_checks::add(*seen, root);
    }
    auto domain = (v2 ? "Astralia/pack/v2/" : "Astralia/pack/v4/data/") + path;
    auto keys = derive<96>(root, salt, domain);
    Bytes body(magic.begin(), magic.end());
    body.insert(body.end(), record.begin(), record.end());
    return expand(open_asset(std::move(body), keys.bytes.data(), domain), limit);
}

using Sources = std::map<std::string, fs::path>;
inline Bytes distribution_manifest(const Bytes &source, bool verify) {
    auto input = nlohmann::json::parse(source);
    nlohmann::json manifest = nlohmann::json::object();
    for (const auto *key : {"schema", "client_build", "deployable", "resources_enabled", "artifacts"})
        if (input.contains(key))
            manifest[key] = std::move(input[key]);
    if (verify)
        require(input.size() == manifest.size());
    auto &artifacts = manifest.at("artifacts");
    require(artifacts.is_array());
    for (auto entry = artifacts.begin(); entry != artifacts.end();) {
        if (excluded_document(entry->get<std::string>())) {
            require(!verify);
            entry = artifacts.erase(entry);
        } else
            ++entry;
    }
    const auto text = manifest.dump(2) + "\n";
    return {text.begin(), text.end()};
}
inline Bytes distribution_profile(std::string_view name, const Bytes &source) {
    if (name == "protocol-profile/manifest.json")
        return distribution_manifest(source, false);
    if (name != "protocol-profile/wire-profile.json" && name != "protocol-profile/packet-catalog.json" &&
        name != "protocol-profile/world-placements.json")
        return {};
    auto doc = nlohmann::json::parse(source);
    if (name == "protocol-profile/wire-profile.json") {
        if (doc.contains("canonical_build")) {
            auto &build = doc.at("canonical_build").get_ref<std::string &>();
            const auto pos = build.find_first_of("0123456789");
            if (pos != std::string::npos)
                build.erase(0, pos);
        }
    } else if (name == "protocol-profile/packet-catalog.json") {
        for (auto &packet : doc.at("packets"))
            packet.erase("original_name");
    } else {
        doc.erase("source");
        doc.erase("selection_diagnostics");
    }
    const auto text = doc.dump();
    return {text.begin(), text.end()};
}
inline Bytes source(const fs::path &path, bool legacy) {
    auto data = read_bytes(path);
    if (legacy && path.extension() != ".md" && path.extension() != ".txt") {
        require(protected_data(data));
        return expand(open_asset(std::move(data), distribution_key, path.filename().string()), max_plain);
    }
    require(!protected_data(data));
    return data;
}
template <typename Verify>
inline size_t inspect(const fs::path &pack, bool v2, Verify verify, const fs::path &new_key_history = {}) {
    require(fs::file_size(pack) <= max_pack);
    auto data = read_bytes(pack);
    require(data.size() >= 108 && starts(data, v2 ? "ASTRAPK2" : pack_magic) &&
            (v2 || data.size() % block == 0));
    View body(data);
    auto signed_part = take(body, body.size() - 64);
    verify_signature(signed_part, body);
    body = signed_part.subspan(8);
    const auto salt = take(body, 32);
    require(v2 || std::equal(salt.begin(), salt.end(), package_salt));
    auto root = resource_key(salt, v2);
    size_t size = get_size(body);
    release_checks::UsedKeys seen;
    auto index = decode(root.bytes, salt, "@index", take(body, size), max_index, v2, &seen);
    Wipe clearIndex(index);
    View cursor(index);
    const size_t padding = v2 ? 0 : get_size(cursor);
    size_t count = 0;
    std::string prev;
    while (!cursor.empty()) {
        auto len = get_size(cursor);
        require(len > 0 && len <= 4096 && ++count <= 65536);
        auto raw = take(cursor, len);
        std::string path(raw.begin(), raw.end());
        require(path > prev &&
                (path.starts_with("keys/") || path.starts_with("protocol-profile/") ||
                 path.starts_with("server/scripts/") || path.starts_with("server/wish-web/")) &&
                path.find_first_of("\\:") == std::string::npos && path.find("/../") == std::string::npos);
        prev = path;
        size = get_size(cursor);
        auto plain = decode(root.bytes, salt, path, take(body, size), max_plain, v2, &seen);
        Wipe clearRecord(plain);
        if (!v2) {
            require(!excluded_document(path));
            if (path == "protocol-profile/manifest.json")
                distribution_manifest(plain, true);
        }
        verify(path, plain);
    }
    require(count && padding < block && body.size() == padding);
    require(v2 || seen.size() == count + 1);

    if (!new_key_history.empty()) {
        require(!v2);
        release_checks::reserve_fingerprints(new_key_history, seen);
    }
    return count;
}

inline size_t check(const fs::path &pack) {
    return inspect(pack, false, [](const std::string &, const Bytes &) {});
}

inline void sign_release(const fs::path &dir) {
    replace_bytes(dir / "release.sig", sign(inventory(dir)));
    verify_release(dir);
}

struct Writer {
    Secret<96> root = resource_key(package_salt, false);
    Bytes index = Bytes(4), body;
    std::map<std::string, std::array<Byte, 32>> expected;
    static std::array<Byte, 32> hash(const Bytes &data) {
        std::array<Byte, 32> sum;
        unsigned n = 0;
        require(EVP_Digest(data.data(), data.size(), sum.data(), &n, EVP_sha256(), nullptr) == 1 &&
                n == sum.size());
        return sum;
    }
    void add(const std::string &name, const Bytes &source) {
        if (excluded_document(name))
            return;
        auto filtered = distribution_profile(name, source);
        const Bytes &plain = filtered.empty() ? source : filtered;
        require(expected.emplace(name, hash(plain)).second);
        auto record = encode(root.bytes, package_salt, name, plain);
        put_size(index, name.size());
        index.insert(index.end(), name.begin(), name.end());
        put_size(index, record.size());
        require(body.size() + record.size() <= max_pack && index.size() <= max_index);
        body.insert(body.end(), record.begin(), record.end());
    }
    void finish(const fs::path &dir) {
        require(expected.contains("protocol-profile/manifest.json") &&
                expected.contains("server/scripts/slice.luau") && expected.contains("keys/SigningKey.der"));

        const size_t bytes = 44 + index.size() + payload_overhead + envelope_size + body.size() + 64;
        const size_t padding = (block - bytes % block) % block;
        require(bytes + padding <= max_pack);
        for (int i = 0; i < 4; i++)
            index[i] = static_cast<Byte>(padding >> (8 * i));
        auto table = encode(root.bytes, package_salt, "@index", index);
        require(table.size() == index.size() + payload_overhead + envelope_size);
        Bytes pack(pack_magic.begin(), pack_magic.end());
        pack.reserve(bytes + padding);
        pack.insert(pack.end(), std::begin(package_salt), std::end(package_salt));
        put_size(pack, table.size());
        pack.insert(pack.end(), table.begin(), table.end());
        pack.insert(pack.end(), body.begin(), body.end());
        const auto used = pack.size();
        pack.resize(used + padding);
        if (padding)
            require(RAND_bytes(pack.data() + used, padding) == 1);
        auto sig = sign(pack);
        pack.insert(pack.end(), sig.begin(), sig.end());
        auto file = dir / "resources.aspack";
        replace_bytes(file, pack);
        auto count = inspect(
            file, false,
            [&](const std::string &name, const Bytes &plain) { require(hash(plain) == expected.at(name)); },
            fs::path(key_dir) / "release-key-history");
        require(count == expected.size());
    }
};
inline void create(const fs::path &dir, const Sources &sources, bool legacy = false) {
    Writer writer;
    for (auto &[name, file] : sources) {
        auto plain = source(file, legacy);
        Wipe clear(plain);
        writer.add(name, plain);
    }
    writer.finish(dir);
}
}
#endif
#endif
