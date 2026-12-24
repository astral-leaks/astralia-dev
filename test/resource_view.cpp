#include "profile_io.hpp"
#include "profile_json.hpp"
#include "profile_workspace.hpp"
#include <nlohmann/json.hpp>

using namespace astralia::update;
using J=nlohmann::json;

int main() {
    if (coordinate(J{{"_x",3}},"x")!=3 || coordinate(J{{"x",3}},"x")!=3 ||
        coordinate(J::object(),"x") || !coordinate(J{{"x",0}},"x")) return 8;
    try {
        coordinate(J{{"_x",3},{"x",4}},"x");
        return 9;
    } catch (const std::runtime_error&) {}
    struct Fixture {
        fs::path dir=temporary_directory(fs::temp_directory_path());
        ~Fixture() {std::error_code ec; fs::remove_all(dir,ec);}
    } root;
    const auto data=root.dir/"Data";
    fs::create_directory(data);
    const auto file=data/"a.json", bindings=root.dir/"b.json";
    const J schema={{"schema","nyxora.resource-bindings/1"},{"fields",{{"X","count"},{"Y","cost"}}},
        {"types",{{"Z","type"}}},{"tagged",{{"a",{{"T",{{"b",16}}}}}}},
        {"tagged_defaults",{{"a",{{"T",0}}}}},
        {"sequences",{{"a",{{"L",{{"field","items"},{"atoms",{{R"({"$type":"OP"})","ADD"}}}}}}}}},
        {"projections",{{"cost",{{"path",J::array({"n"})},{"dictionary",true}}}}}};
    std::ofstream(bindings)<<schema;
    const std::string bytes=R"({"X":{"a":{"$type":"T","b":7}},"$type":"Z","Y":{"k":{"n":9}},"v":"X"})";
    std::ofstream(file,std::ios::binary)<<bytes;
    {
        ResourceView view;
        view.open(data,bindings);
        if (J::parse(read_profile_bytes(ProfileInput(file),file))!=
            J{{"count",7},{"$type","type"},{"cost",{{"k",9}}},{"v","X"}}) return 1;
        if (read_input_bytes(ProfileInput(file),file)!=bytes ||
            ResourceView::project(root.dir/"a.json",bytes)!=bytes) return 2;
        const auto joined=data/"set.combined.json";
        const auto read=[&]{return read_resource_document(joined,[](const auto& s){return J::parse(s);});};
        if (!read().is_null()) return 10;
        fs::create_directory(data/"set");
        std::ofstream(data/"set"/"part.json")<<R"({"X":7})";
        if (read()!=J{{"part.json",{{"count",7}}}}) return 11;
        std::ofstream(joined)<<R"({"X":0})";
        if (read()!=J{{"count",0}}) return 12;
        const auto raw=R"({"X":{"a":{"$type":"T"}},"v":{"a":{"$type":"U"}}})";
        const auto sparse=J::parse(ResourceView::project(file,raw));
        if (sparse.at("count")!=0 || !sparse.at("v").is_object()) return 3;
        const auto series=R"({"a":{"$type":"L","items":[{"$type":"T","b":"x"},{"$type":"T","b":2},{"$type":"OP"}]}})";
        if (J::parse(ResourceView::project(file,series))!=J::array({"x",2,"ADD"})) return 6;
        const auto unknown=R"({"a":{"$type":"L","items":[{"$type":"T","b":1},{"$type":"U"}]}})";
        if (J::parse(ResourceView::project(file,unknown))!=J::parse(unknown)) return 7;
        try {
            ResourceView::project(file,R"({"X":1,"count":2})");
            return 4;
        } catch (const std::runtime_error&) {}
    }
    if (ResourceView::project(file,bytes)!=bytes) return 5;
}
