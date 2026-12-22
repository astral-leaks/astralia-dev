#ifdef DISTRIBUTION_QUOTA_TEST
#include <windows.h>
extern BOOL simulate_working_set_quota(void *, SIZE_T);
#define VirtualLock(ptr, bytes) simulate_working_set_quota((ptr), (bytes))
#else
#include <windows.h>
#include <sqlite3.h>
#include <filesystem>
#include <stdexcept>
#include <string>

namespace fs = std::filesystem;
static unsigned attempts, denied, budget;

extern "C" BOOL simulate_working_set_quota(void *, SIZE_T) {
    ++attempts;
    if (denied >= budget)
        return TRUE;
    ++denied;
    SetLastError(ERROR_WORKING_SET_QUOTA);
    return FALSE;
}

static void require(bool ok) {
    if (!ok)
        throw std::runtime_error("");
}

struct Fixture {
    sqlite3 *db = nullptr;
    ~Fixture() {
        if (db)
            sqlite3_close(db);
    }
    void exec(const char *sql) { require(sqlite3_exec(db, sql, nullptr, nullptr, nullptr) == SQLITE_OK); }
    std::string scalar(const char *sql) {
        std::string result;
        auto row = [](void *p, int n, char **v, char **) {
            if (n == 1 && v[0])
                *static_cast<std::string *>(p) = v[0];
            return 0;
        };
        require(sqlite3_exec(db, sql, row, &result, nullptr) == SQLITE_OK);
        return result;
    }
    explicit Fixture(const char *name) {
        require(sqlite3_open(name, &db) == SQLITE_OK);
        exec("PRAGMA cipher_memory_security=ON; PRAGMA temp_store=MEMORY;");
        require(scalar("PRAGMA cipher_memory_security;") == "1");
    }
};

int main() {
    try {
        {
            Fixture test(":memory:");

            attempts = denied = 0;
            budget = 12;
            void *block = sqlite3_malloc(256);
            budget = 0;
            require(block != nullptr);
            sqlite3_free(block);
            require(attempts == 1 && denied == 1);
        }
        const char *file = "1.sqlite";
        require(!fs::exists(file));
        attempts = denied = 0;
        budget = 1000000;
        for (int cycle = 0; cycle < 3; ++cycle) {
            Fixture test(file);
            const std::string key = "1";
            require(sqlite3_key(test.db, key.data(), int(key.size())) == SQLITE_OK);
            if (!cycle)
                test.exec("CREATE TABLE launch(x INTEGER);");
            test.exec("INSERT INTO launch VALUES(1);");
            require(test.scalar("SELECT count(*) FROM launch;") == std::to_string(cycle + 1));
            require(test.scalar("PRAGMA integrity_check;") == "ok");
        }
        require(denied > 3 && attempts == denied && denied < budget);
        fs::remove(file);
    } catch (...) {
        return 1;
    }
}
#endif
